//! Браузерные тесты чисел для расчёта (задача 24): всё окно в настоящем
//! DOM и настоящей IndexedDB. Профиль и записи книги кладутся в базу
//! командами ядра; числа посчитаны вручную, номера полей — из приказа
//! 299-Ն (раскладку проверяют тесты ядра, `tax/report/tests.rs`).
//!
//! Буфер обмена — заглушкой: от `click()` из теста браузер нажатия не
//! видит и в настоящий буфер писать не даёт (`platform::clipboard`), а
//! заглушка запоминает, что окно в него положило.

use js_sys::{Function, Object, Reflect};
use kvartik_core::format::form286;
use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::activity::ActivityCode;
use kvartik_core::model::date::Date;
use kvartik_core::model::ledger::{Flow, Nature, Operation, OperationData, Proof};
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::profile::Profile;
use kvartik_core::model::text::Line;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

use super::documents::{blob_text, commit, forget_device, profile, wait_until};
use super::{mount_at, sleep, wait_for};
use crate::platform::{clock, set_hash};
use crate::store::Writes;
use crate::store::device::Device;

fn drams(lang: Lang, drams: i64) -> String {
    i18n::money(lang, Money::new(drams, Currency::Amd))
}

/// Запись книги дня `date` на `drams` драмов: доход или общий расход по
/// «հաշիվ վավերագիր».
fn entry(flow: Flow, date: Date, drams: i64) -> Operation {
    let expense = flow == Flow::Expense;
    Operation::create(
        OperationData {
            flow,
            date,
            paid: None,
            amount: Money::new(drams, Currency::Amd),
            rate: None,
            text: Line::new(if expense {
                "Аренда"
            } else {
                "Дизайн сайта"
            })
            .expect("текст"),
            client: None,
            supplier: Line::default(),
            proof: expense.then_some(Proof::SettlementInvoice),
            nature: expense.then_some(Nature::Ordinary),
            cost: None,
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        clock::now(),
    )
    .expect("годная запись")
}

/// Куда заглушка буфера кладёт скопированное.
const COPIED: &str = "__kvartikCopied";

/// Подменить `navigator.clipboard`: `writeText` запоминает текст и отвечает
/// успехом, а при `refuse` — отказом `NotAllowedError`, как браузер без
/// нажатия. Своё свойство у `navigator` закрывает настоящее, а
/// [`unstub_clipboard`] его снимает.
pub(super) fn stub_clipboard(refuse: bool) {
    let answer = if refuse {
        "return Promise.reject(new DOMException('отказ', 'NotAllowedError'));"
    } else {
        "return Promise.resolve();"
    };
    let write = Function::new_with_args("text", &format!("window.{COPIED} = text; {answer}"));
    let board = Object::new();
    Reflect::set(&board, &"writeText".into(), &write).expect("ставится");
    let descriptor = Object::new();
    Reflect::set(&descriptor, &"value".into(), &board).expect("ставится");
    Reflect::set(&descriptor, &"configurable".into(), &true.into()).expect("ставится");
    let navigator = web_sys::window().expect("окно есть").navigator();
    Object::define_property(navigator.as_ref(), &"clipboard".into(), &descriptor);
}

/// Вернуть настоящий `navigator.clipboard` и забыть скопированное.
pub(super) fn unstub_clipboard() {
    let window = web_sys::window().expect("окно есть");
    let _ = Reflect::delete_property(window.navigator().as_ref(), &"clipboard".into());
    let _ = Reflect::delete_property(window.as_ref(), &COPIED.into());
}

/// Что окно положило в буфер последним; `None` — ничего.
pub(super) fn copied() -> Option<String> {
    let window = web_sys::window()?;
    Reflect::get(window.as_ref(), &COPIED.into())
        .ok()?
        .as_string()
}

/// Текст того, что нашёл `selector`; не нашёл — пусто.
fn text_of(host: &HtmlElement, selector: &str) -> String {
    host.query_selector(selector)
        .ok()
        .flatten()
        .and_then(|node| node.text_content())
        .unwrap_or_default()
}

/// Тексты полей экрана чисел: номер поля и весь текст строки.
fn fields(host: &HtmlElement) -> Vec<(String, String)> {
    let Ok(items) = host.query_selector_all("#report .report-field") else {
        return Vec::new();
    };
    (0..items.length())
        .filter_map(|at| items.item(at))
        .filter_map(|item| item.dyn_into::<HtmlElement>().ok())
        .map(|item| {
            let number = item
                .query_selector(".report-no")
                .ok()
                .flatten()
                .and_then(|node| node.text_content())
                .unwrap_or_default();
            (number, item.text_content().unwrap_or_default())
        })
        .collect()
}

/// Текст поля с этим номером; `None` — такого поля нет или их больше
/// одного.
fn field(host: &HtmlElement, number: &str) -> Option<String> {
    let mut found = fields(host).into_iter().filter(|(own, _)| own == number);
    match (found.next(), found.next()) {
        (Some((_, text)), None) => Some(text),
        _ => None,
    }
}

/// Кнопка экрана чисел с этой подписью для диктора: такие же стрелки
/// квартала есть и на спрятанном экране налога.
fn labelled(host: &HtmlElement, label: &str) -> Option<HtmlElement> {
    host.query_selector(&format!("#report button[aria-label=\"{label}\"]"))
        .ok()
        .flatten()
        .map(JsCast::unchecked_into)
}

/// Подождать, пока у поля `number` появится слово `key`; `false` — не
/// дождались за пять секунд.
async fn said_at(host: &HtmlElement, number: &str, key: Key, lang: Lang) -> bool {
    for _ in 0..50 {
        if field(host, number).is_some_and(|text| text.contains(t(lang, key))) {
            return true;
        }
        sleep(100).await;
    }
    false
}

/// Дизайнер (74.10.0) в прошлом квартале: доход 1 000 000 ֏ и общий
/// расход 950 000 ֏ — налог 10 % упёрся в предел 45 000, вычет 57 000,
/// перенос 2 000. На экране налога — кнопка к числам; на экране чисел —
/// поля раздела 9 и строк 21, 22, 27 с числами, а 9.4.1 и 9.4.2 не заполнены:
/// о расходе не сказано, прямой ли он (задача 79). «Скопировать» у поля
/// кладёт в буфер число цифрами и говорит
/// «скопировано» у этого поля и ни у какого другого, отказ буфера — тоже
/// у него; «Скопировать всё» кладёт все поля текстом. Квартал — общий
/// с экраном налога.
#[wasm_bindgen_test]
async fn the_numbers_follow_the_form() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&entry(Flow::Income, previous.first_day(), 1_000_000));
    writes.insert(&entry(Flow::Expense, previous.first_day(), 950_000));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    // Подпись кнопки — название экрана чисел (задача 133).
    let open = || {
        host.query_selector("#tax a.report-open")
            .ok()
            .flatten()
            .and_then(|link| link.text_content())
            .is_some_and(|text| text.trim() == t(lang, Key::ReportTitle))
    };
    if !wait_until(open).await {
        wrong.push("на экране налога нет кнопки к числам для расчёта".to_owned());
    }
    match host.query_selector("#tax a.report-open").ok().flatten() {
        Some(link) => link.unchecked_ref::<HtmlElement>().click(),
        None => wrong.push("кнопка к числам — не ссылка".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ReportCopyAll)).await {
        wrong.push("экран чисел не открылся".to_owned());
    }
    let screen = text_of(&host, "#report");
    if !screen.contains(&i18n::quarter(lang, previous)) {
        wrong.push("экран чисел — не на квартале экрана налога".to_owned());
    }
    // Как вписать числа в кабинете — руководство подачи сайта своего языка,
    // новой вкладкой (задача 156).
    if host
        .query_selector(&format!(
            "#report a[href=\"{}\"][target=\"_blank\"]",
            kvartik_core::release::filing_path(lang)
        ))
        .ok()
        .flatten()
        .and_then(|link| link.text_content())
        .is_none_or(|text| text.trim() != t(lang, Key::GuideFileLink))
    {
        wrong.push("на экране чисел нет ссылки «Как подать расчёт самому»".to_owned());
    }
    for (number, amount) in [
        ("9.1", 1_000_000),
        ("9.3", 100_000),
        ("9.4", 950_000),
        ("9.6", 57_000),
        ("9.9", 45_000),
        ("9.10", 45_000),
        ("9.11", 2_000),
        ("27", 1_000_000),
    ] {
        if !field(&host, number).is_some_and(|text| text.contains(&drams(lang, amount))) {
            wrong.push(format!("нет поля {number} с {}", drams(lang, amount)));
        }
    }
    for number in ["9.4.1", "9.4.2"] {
        if !field(&host, number)
            .is_some_and(|text| text.contains(t(lang, Key::ReportSplitYourself)))
        {
            wrong.push(format!("у {number} не сказано «разделите сами»"));
        }
    }
    for heading in [
        fill(t(lang, Key::ReportHeading), &["9", t(lang, Key::KindOther)]),
        fill(
            t(lang, Key::ReportHeading),
            &["21", t(lang, Key::KindOther)],
        ),
        fill(
            t(lang, Key::ReportHeading),
            &["22", t(lang, Key::ReportTotal)],
        ),
        t(lang, Key::ReportCrossed).to_owned(),
        t(lang, Key::ReportAuto).to_owned(),
    ] {
        if !screen.contains(&heading) {
            wrong.push(format!("нет «{heading}»"));
        }
    }

    let copy = fill(
        t(lang, Key::ReportCopyField),
        &[&fill(
            t(lang, Key::ReportHeading),
            &["9.10", t(lang, Key::ReportTax)],
        )],
    );
    stub_clipboard(false);
    match labelled(&host, &copy) {
        Some(button) => button.click(),
        None => wrong.push(format!("нет кнопки «{copy}»")),
    }
    if !said_at(&host, "9.10", Key::ReportCopied, lang).await {
        wrong.push("у 9.10 не сказано «скопировано»".to_owned());
    }
    if copied().as_deref() != Some("45000") {
        wrong.push(format!("в буфере не 45000 цифрами, а {:?}", copied()));
    }
    let elsewhere: Vec<String> = fields(&host)
        .into_iter()
        .filter(|(number, text)| number != "9.10" && text.contains(t(lang, Key::ReportCopied)))
        .map(|(number, _)| number)
        .collect();
    if !elsewhere.is_empty() {
        wrong.push(format!("«скопировано» и у других полей: {elsewhere:?}"));
    }

    stub_clipboard(true);
    match labelled(&host, &copy) {
        Some(button) => button.click(),
        None => wrong.push(format!("нет кнопки «{copy}» во второй раз")),
    }
    if !said_at(&host, "9.10", Key::ReportCopyFailed, lang).await {
        wrong.push("отказ буфера у 9.10 не сказан словами".to_owned());
    }

    stub_clipboard(false);
    match host
        .query_selector("#report .report-all button")
        .ok()
        .flatten()
    {
        Some(button) => button.unchecked_ref::<HtmlElement>().click(),
        None => wrong.push("нет «Скопировать всё»".to_owned()),
    }
    sleep(200).await;
    let all = copied().unwrap_or_default();
    for line in [
        "9.10 Налог к уплате: 45000",
        "9.4.1 Прямые расходы: разделите сами",
        "22 Налог [Գ]: 45000",
    ] {
        if !all.lines().any(|own| own == line) {
            wrong.push(format!("в тексте «Скопировать всё» нет «{line}»"));
        }
    }
    if !text_of(&host, "#report .report-all").contains(t(lang, Key::ReportCopied)) {
        wrong.push("у «Скопировать всё» не сказано «скопировано»".to_owned());
    }
    // Файла для формы 286 нет: 9.4.1 и 9.4.2 не разделены (задача 157), —
    // вместо ссылки слова, что вписать руками.
    if !text_of(&host, "#report").contains(t(lang, Key::ReportFileSplit))
        || host
            .query_selector("#report a[download]")
            .ok()
            .flatten()
            .is_some()
    {
        wrong.push("у неразделённых расходов не сказано, что файла нет".to_owned());
    }
    // «Скопировать всё» — шаг 2 закрытия квартала (задача 136): устройство
    // помнит, что числа этого квартала скопированы.
    if !Device::new()
        .numbers_handed(crate::store::DB_NAME)
        .contains(&previous)
    {
        wrong.push("«Скопировать всё» не отметило шаг 2 закрытия квартала".to_owned());
    }
    unstub_clipboard();

    // Квартал — один на оба экрана.
    match labelled(&host, t(lang, Key::LedgerNextQuarter)) {
        Some(next) => next.click(),
        None => wrong.push("нет стрелки следующего квартала".to_owned()),
    }
    sleep(100).await;
    let next = i18n::quarter(lang, previous.next().expect("следующий квартал есть"));
    if !text_of(&host, "#tax .quarter-name").contains(&next) {
        wrong.push(format!("экран налога не перешёл на {next}"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "числа для расчёта: {wrong:#?}");
}

/// Файл для формы 286 (задача 157): IT по списку высоких технологий
/// (62.01.0) в прошлом квартале, доход 1 234 567 ֏ — рядом со «Скопировать
/// всё» ссылка на файл с именем года и квартала, под ней — где его загрузить
/// и что после загрузки сверить числа и только потом «Գրանցել». Нажатие
/// собирает файл: год, код квартала, строка 19 цифрами и таблица из кода
/// профиля (раскладку проверяют тесты ядра, `format/form286/tests.rs`), —
/// и отмечает шаг 2 закрытия квартала, как «Скопировать всё».
#[wasm_bindgen_test]
async fn the_file_for_form_286_has_the_numbers() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("62.01.0").expect("код")];
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&entry(Flow::Income, previous.first_day(), 1_234_567));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    let open = || {
        host.query_selector("#tax a.report-open")
            .ok()
            .flatten()
            .is_some()
    };
    if !wait_until(open).await {
        wrong.push("на экране налога нет кнопки к числам для расчёта".to_owned());
    }
    if let Some(link) = host.query_selector("#tax a.report-open").ok().flatten() {
        link.unchecked_ref::<HtmlElement>().click();
    }
    if !wait_for(&host, t(lang, Key::ReportFile)).await {
        wrong.push("на экране чисел нет ссылки на файл для формы 286".to_owned());
    }
    let screen = text_of(&host, "#report");
    for key in [Key::ReportFileAbout, Key::ReportFileCheck] {
        if !screen.contains(t(lang, key)) {
            wrong.push(format!("у файла нет слов {key:?}"));
        }
    }
    match host.query_selector("#report a[download]").ok().flatten() {
        Some(link) => {
            let link: HtmlElement = link.unchecked_into();
            let name = form286::file_name(previous);
            if link.get_attribute("download").as_deref() != Some(name.as_str()) {
                wrong.push(format!("имя файла: {:?}", link.get_attribute("download")));
            }
            // Нажатие — без скачивания: свой слушатель отменяет переход,
            // а обработчик окна выше по дереву всё равно ставит адрес.
            let stop = Closure::<dyn Fn(web_sys::Event)>::new(|event: web_sys::Event| {
                event.prevent_default()
            });
            link.add_event_listener_with_callback("click", stop.as_ref().unchecked_ref())
                .expect("слушатель");
            link.click();
            let _ =
                link.remove_event_listener_with_callback("click", stop.as_ref().unchecked_ref());
            let href = link.get_attribute("href").unwrap_or_default();
            if href.starts_with("blob:") {
                let text = blob_text(&href).await.unwrap_or_default();
                for part in [
                    format!("<taxYear>{}</taxYear>", previous.year()),
                    format!("<quarter>{}</quarter>", 20 + previous.number()),
                    "<Field_19>1234567</Field_19>".to_owned(),
                    "<Field_9_1></Field_9_1>".to_owned(),
                    "<Section>J</Section>".to_owned(),
                    "<Weight>100</Weight>".to_owned(),
                ] {
                    if !text.contains(&part) {
                        wrong.push(format!("в файле нет {part}"));
                    }
                }
            } else {
                wrong.push(format!("после нажатия адрес не файла: {href}"));
            }
        }
        None => wrong.push("нет ссылки a[download] на экране чисел".to_owned()),
    }
    if !Device::new()
        .numbers_handed(crate::store::DB_NAME)
        .contains(&previous)
    {
        wrong.push("файл не отметил шаг 2 закрытия квартала".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "файл для формы 286: {wrong:#?}");
}

/// Открыть экран чисел с экрана налога, как человек: дождаться кнопки к ним
/// и нажать. Чего не нашлось — в `wrong`.
async fn open_report(host: &HtmlElement, lang: Lang, wrong: &mut Vec<String>) {
    let open = || {
        host.query_selector("#tax a.report-open")
            .ok()
            .flatten()
            .is_some()
    };
    if !wait_until(open).await {
        wrong.push("на экране налога нет кнопки к числам для расчёта".to_owned());
    }
    if let Some(link) = host.query_selector("#tax a.report-open").ok().flatten() {
        link.unchecked_ref::<HtmlElement>().click();
    }
    if !wait_for(host, t(lang, Key::ReportCopyAll)).await {
        wrong.push("экран чисел не открылся".to_owned());
    }
}

/// Нажать ссылку файла для формы 286 без скачивания и прочесть файл; ссылки
/// нет или адрес не файла — `None`.
async fn file_text(host: &HtmlElement) -> Option<String> {
    let link: HtmlElement = host
        .query_selector("#report a[download]")
        .ok()
        .flatten()?
        .unchecked_into();
    // Свой слушатель отменяет переход, а обработчик окна выше по дереву всё
    // равно ставит адрес.
    let stop =
        Closure::<dyn Fn(web_sys::Event)>::new(|event: web_sys::Event| event.prevent_default());
    link.add_event_listener_with_callback("click", stop.as_ref().unchecked_ref())
        .expect("слушатель");
    link.click();
    let _ = link.remove_event_listener_with_callback("click", stop.as_ref().unchecked_ref());
    let href = link.get_attribute("href").unwrap_or_default();
    if !href.starts_with("blob:") {
        return None;
    }
    blob_text(&href).await
}

/// Перенос из расчётов до программы неизвестен (дизайнер 74.10.0 без дня
/// регистрации, доход 1 000 000 ֏ в прошлом квартале): экран, как прежде,
/// пишет у 9.7 ноль со словами `TaxCarryUnknown`, а файл оставляет 9.7
/// пустым, и строка под кнопкой говорит вписать его из прошлого расчёта,
/// где он — 9.11 (решение человека 2026-12-20), а следом — что вписанный
/// перенос указывают и в программе кнопкой «Указать перенос» до закрытия
/// квартала (задача 178).
#[wasm_bindgen_test]
async fn the_file_for_form_286_leaves_an_unknown_carry_blank() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&entry(Flow::Income, previous.first_day(), 1_000_000));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    open_report(&host, lang, &mut wrong).await;
    if !wait_for(&host, t(lang, Key::ReportFile)).await {
        wrong.push("на экране чисел нет ссылки на файл для формы 286".to_owned());
    }
    let note = format!(
        "{} {}",
        fill(t(lang, Key::ReportFileCarry), &["9.7", "9.11"]),
        fill(
            t(lang, Key::TaxCarryBeforeClosing),
            &[t(lang, Key::TaxOpeningAsk)]
        )
    );
    let screen = text_of(&host, "#report");
    if !screen.contains(&note) {
        wrong.push(format!(
            "под кнопкой файла нет строки о пустом 9.7 и «Указать перенос»: «{screen}»"
        ));
    }
    if !field(&host, "9.7").is_some_and(|text| {
        text.contains(&drams(lang, 0)) && text.contains(t(lang, Key::TaxCarryUnknown))
    }) {
        wrong.push("у 9.7 на экране — не 0 со словами о переносе".to_owned());
    }
    match file_text(&host).await {
        Some(text) => {
            for part in [
                "<Field_9_7></Field_9_7>",
                "<Field_9_1>1000000</Field_9_1>",
                "<Section>M</Section>",
            ] {
                if !text.contains(part) {
                    wrong.push(format!("в файле нет {part}"));
                }
            }
        }
        None => wrong.push("файла нет".to_owned()),
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "неизвестный перенос в файле: {wrong:#?}");
}

/// Квартал без дохода (решение человека 2026-12-20): при одном коде профиля
/// (62.01.0) файл есть — поля пустые, в таблице этот код с долей 100, а под
/// кнопкой строки о переносе нет; при двух кодах файла нет, а слова говорят,
/// что код выбирает человек.
#[wasm_bindgen_test]
async fn the_file_for_form_286_of_a_quarter_without_income() {
    let lang = Lang::Ru;
    let mut wrong = Vec::new();
    for codes in [&["62.01.0"][..], &["62.01.0", "74.10.0"][..]] {
        crate::store::delete_database(crate::store::DB_NAME).await;
        let mut data = profile();
        data.activities = codes
            .iter()
            .map(|code| ActivityCode::parse(code).expect("код"))
            .collect();
        let saved = Profile::save(None, data, clock::now())
            .expect("годный профиль")
            .expect("новый");
        let mut writes = Writes::default();
        writes.insert(&saved);
        commit(writes).await;
        Device::new().set_ui_lang(lang);
        let (host, mounted) = mount_at("#/tax");
        open_report(&host, lang, &mut wrong).await;
        if codes.len() == 1 {
            if !wait_for(&host, t(lang, Key::ReportFile)).await {
                wrong.push("один код: нет ссылки на файл".to_owned());
            }
            // Начало строки о переносе — до первого места подстановки.
            let carry = t(lang, Key::ReportFileCarry)
                .split("{}")
                .next()
                .unwrap_or_default();
            if !carry.is_empty() && text_of(&host, "#report").contains(carry) {
                wrong.push("один код: строка о переносе без строк с вычетом".to_owned());
            }
            if text_of(&host, "#report").contains(t(lang, Key::TaxOpeningAsk)) {
                wrong.push("один код: «Указать перенос» без строк с вычетом".to_owned());
            }
            match file_text(&host).await {
                Some(text) => {
                    for part in [
                        "<Field_19></Field_19>",
                        "<Field_9_1></Field_9_1>",
                        "<Section>J</Section>",
                        "<Weight>100</Weight>",
                    ] {
                        if !text.contains(part) {
                            wrong.push(format!("один код: в файле нет {part}"));
                        }
                    }
                }
                None => wrong.push("один код: файла нет".to_owned()),
            }
        } else {
            if !wait_for(&host, t(lang, Key::ReportFileNoIncome)).await {
                wrong.push("два кода: нет слов, что код выбирает человек".to_owned());
            }
            if host
                .query_selector("#report a[download]")
                .ok()
                .flatten()
                .is_some()
            {
                wrong.push("два кода: есть ссылка на файл".to_owned());
            }
        }
        drop(mounted);
        host.remove();
        set_hash("");
        forget_device();
    }
    assert!(wrong.is_empty(), "квартал без дохода: {wrong:#?}");
}
