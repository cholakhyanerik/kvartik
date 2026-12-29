//! Браузерные тесты окна: всё окно (`App`) в настоящем DOM headless-браузера
//! (`wasm-bindgen-test`). Как запускать — Правило 2 в CLAUDE.md.
//!
//! Окно открывает базу программы (`store::DB_NAME`), а не пробную: в браузере
//! тестов она своя и после прогона пропадает вместе с профилем браузера.
//! Поэтому тесты не рассчитывают на пустую базу — профиль, сохранённый одним
//! тестом, другой может застать.

use js_sys::Promise;
use kvartik_core::format::Stored;
use kvartik_core::i18n::{ALL_KEYS, Key, Lang, fill, t};
use kvartik_core::model::client::{Client, ClientData};
use kvartik_core::model::country::Country;
use kvartik_core::model::money::Currency;
use kvartik_core::model::profile::{Person, Profile, ProfileData, Residency};
use kvartik_core::model::record::Timestamp;
use kvartik_core::model::text::{Line, Lines};
use kvartik_core::model::tin::Tin;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{Document, Element, HtmlElement, HtmlInputElement, HtmlSelectElement};

use super::App;
use super::route::Screen;
use crate::store::device::Device;
use crate::store::{Store, StoreError, Writes};

mod annual;
mod assistant;
mod devices;
mod documents;
mod install;
mod ledger;
pub(super) mod license;
mod llc;
mod motion;
mod office;
mod onboarding;
mod payroll;
mod report;
mod search;
mod settings;
mod share;
mod sync;
mod tax;
mod update;

wasm_bindgen_test_configure!(run_in_browser);

fn document() -> Document {
    web_sys::window()
        .and_then(|window| window.document())
        .expect("есть документ")
}

/// Подождать `ms` миллисекунд: перерисовка Leptos идёт не сразу после
/// изменения сигнала, а следующей задачей.
async fn sleep(ms: i32) {
    let promise = Promise::new(&mut |resolve, _| {
        web_sys::window()
            .expect("окно есть")
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .expect("таймер поставлен");
    });
    promise.await.expect("таймер срабатывает");
}

/// Окно в своём `<div>`: снять его — бросить ручку (`UnmountHandle`)
/// и убрать `<div>`. Адрес — с начала: экран, открытый прошлым тестом, не
/// переходит в следующий.
fn mount() -> (HtmlElement, impl Sized) {
    mount_at("")
}

/// Окно, открытое по адресу `hash`, — как после перезагрузки вкладки: у тестов
/// вкладка одна на весь прогон, и без этого первое окно в прогоне — какое
/// придётся — открылось бы как запуск, а с кончившимся сроком ушло бы на
/// экран лицензии (`ui/license.rs`, `open_on_license`). Запуск — [`launch_at`].
fn mount_at(hash: &str) -> (HtmlElement, impl Sized) {
    crate::store::device::pretend_launch(false);
    mount_in(hash)
}

/// Окно, открытое по адресу `hash` запуском программы: вкладка открывает её
/// впервые.
fn launch_at(hash: &str) -> (HtmlElement, impl Sized) {
    crate::store::device::pretend_launch(true);
    mount_in(hash)
}

/// Окно по адресу `hash`; как вкладка открывалась раньше — решает тот, кто
/// зовёт.
fn mount_in(hash: &str) -> (HtmlElement, impl Sized) {
    crate::platform::set_hash(hash);
    let document = document();
    let host: HtmlElement = document
        .create_element("div")
        .expect("создаётся")
        .unchecked_into();
    document
        .body()
        .expect("есть <body>")
        .append_child(&host)
        .expect("вставляется");
    let mounted = leptos::mount::mount_to(host.clone(), App);
    (host, mounted)
}

/// Показать экраны по очереди и вернуться на главный. Счета, книга, клиенты
/// и профиль рисуются с первого показа (`split::screen`, задача 61),
/// а показанный однажды остаётся в странице спрятанным — с полями
/// и кнопками, которые тест потом нажимает. В тестах часть не грузится,
/// а зовётся (`ui/split.rs`): экран виден — его содержимое уже нарисовано.
async fn visit(host: &HtmlElement, screens: &[Screen]) {
    for screen in screens.iter().chain([&Screen::Home]) {
        crate::platform::set_hash(&screen.href());
        for _ in 0..100 {
            if shown_screens(host) == [screen.id()] {
                break;
            }
            sleep(10).await;
        }
    }
    sleep(50).await;
}

/// Подождать, пока в окне появится текст; `false` — не дождались за пять
/// секунд.
async fn wait_for(host: &HtmlElement, text: &str) -> bool {
    for _ in 0..100 {
        if host
            .text_content()
            .is_some_and(|content| content.contains(text))
        {
            return true;
        }
        sleep(50).await;
    }
    false
}

/// Подождать, пока база откроется и разделы прочитаются: тогда под экраном
/// копии встают слова о хранении (`ui/storage.rs`) — в главном wasm, на каком
/// бы экране окно ни стояло. До задачи 91 тем же признаком было поле файла
/// копии, а теперь экран копии рисуется с первого показа.
async fn opened(host: &HtmlElement, lang: Lang) -> bool {
    wait_for(host, t(lang, Key::StorageTitle)).await
}

/// Открыть экран копии и дождаться поля выбора файла копии: экран рисуется
/// с первого показа (`split::screen`, задача 91), а переход по адресу
/// приходит событием `hashchange` своей задачей. `None` — не дождались за
/// пять секунд.
async fn backup_file(host: &HtmlElement) -> Option<HtmlInputElement> {
    crate::platform::set_hash(&Screen::Backup.href());
    for _ in 0..100 {
        let input = host
            .query_selector(r#"input[type="file"][accept=".json,application/json"]"#)
            .ok()
            .flatten();
        if let Some(input) = input {
            return Some(input.unchecked_into());
        }
        sleep(50).await;
    }
    None
}

/// Кнопка с одной из этих подписей.
fn button(host: &HtmlElement, labels: &[&str]) -> Option<HtmlElement> {
    let buttons = host.query_selector_all("button").ok()?;
    (0..buttons.length())
        .filter_map(|at| buttons.item(at))
        .map(|node| node.unchecked_into::<HtmlElement>())
        .find(|button| {
            let text = button.text_content().unwrap_or_default();
            labels.contains(&text.trim())
        })
}

/// Поле ввода внутри подписи `label` — `nth`-е такое, считая с нуля.
/// Подпись сравнивается целиком, по первому узлу текста: «Банк» — начало
/// и «Банк-корреспондент», а у подписи списка выбора в тексте ещё и все
/// варианты.
fn field(host: &HtmlElement, label: &str, nth: usize) -> Option<HtmlInputElement> {
    let labels = host.query_selector_all("label").ok()?;
    (0..labels.length())
        .filter_map(|at| labels.item(at))
        .map(|node| node.unchecked_into::<Element>())
        .filter(|element| {
            element
                .first_child()
                .and_then(|text| text.text_content())
                .is_some_and(|text| text.trim() == label)
        })
        .nth(nth)?
        .query_selector("input")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into)
}

/// Ввести текст, как человек: значение и событие `input`, которое слушает
/// привязка Leptos.
fn type_into(input: &HtmlInputElement, text: &str) {
    input.set_value(text);
    let event = web_sys::Event::new("input").expect("событие создаётся");
    input.dispatch_event(&event).expect("событие отправлено");
}

/// Список выбора внутри подписи `label` — `nth`-й такой, считая с нуля.
fn select(host: &HtmlElement, label: &str, nth: usize) -> Option<HtmlSelectElement> {
    let labels = host.query_selector_all("label").ok()?;
    (0..labels.length())
        .filter_map(|at| labels.item(at))
        .map(|node| node.unchecked_into::<Element>())
        .filter(|element| {
            element
                .first_child()
                .and_then(|text| text.text_content())
                .is_some_and(|text| text.trim() == label)
        })
        .nth(nth)?
        .query_selector("select")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into)
}

/// Выбрать вариант, как человек: значение и событие `change`.
fn pick(select: &HtmlSelectElement, value: &str) {
    select.set_value(value);
    let event = web_sys::Event::new("change").expect("событие создаётся");
    select.dispatch_event(&event).expect("событие отправлено");
}

/// Карточка выбора формы по шагам — `nth`-я, считая с нуля: «В Армении»,
/// «В другой стране». Нажатие на неё выбирает её переключатель.
fn choice_card(host: &HtmlElement, nth: u32) -> Option<HtmlElement> {
    host.query_selector_all("label.choice-card")
        .ok()?
        .item(nth)
        .map(JsCast::unchecked_into)
}

/// Текст карточки выбора, чей переключатель отмечен.
fn checked_card(host: &HtmlElement) -> Option<String> {
    host.query_selector("label.choice-card input:checked")
        .ok()
        .flatten()?
        .parent_element()?
        .text_content()
}

/// Какой шаг формы `form` (CSS) виден — номер с единицы; `None` — видно не
/// по одному шагу.
fn shown_step(host: &HtmlElement, form: &str) -> Option<u32> {
    let steps = host
        .query_selector_all(&format!("{form} > fieldset"))
        .ok()?;
    let shown: Vec<u32> = (0..steps.length())
        .filter(|at| {
            steps
                .item(*at)
                .is_some_and(|step| !step.unchecked_ref::<Element>().has_attribute("hidden"))
        })
        .map(|at| at + 1)
        .collect();
    match shown.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// Выбрать клиента `name` в первом шаге нового документа — строкой.
fn pick_client(host: &HtmlElement, name: &str) -> bool {
    let Ok(rows) = host.query_selector_all("ul.pick button.entry") else {
        return false;
    };
    let row = (0..rows.length())
        .filter_map(|at| rows.item(at))
        .map(|node| node.unchecked_into::<HtmlElement>())
        .find(|row| {
            row.query_selector(".entry-title")
                .ok()
                .flatten()
                .and_then(|title| title.text_content())
                .as_deref()
                == Some(name)
        });
    row.map(|row| row.click()).is_some()
}

/// Строки других языков, оставшиеся в тексте окна на языке `lang`: строка,
/// собранная один раз, при смене языка остаётся прежней (Правило 4).
/// Шаблон сверяется кусками между `{}`, и только длинными: короткий кусок
/// найдётся где угодно.
fn leftovers(text: &str, lang: Lang) -> Vec<String> {
    let mut found = Vec::new();
    for (key, name) in ALL_KEYS {
        for other in Lang::ALL {
            let theirs = t(other, *key);
            if other == lang || theirs == t(lang, *key) {
                continue;
            }
            let leftover = theirs
                .split("{}")
                .filter(|piece| piece.trim().chars().count() >= 6 || !theirs.contains("{}"))
                .any(|piece| text.contains(piece));
            if leftover {
                found.push(format!("{name} ({other:?})"));
            }
        }
    }
    found
}

/// Текст окна без вставок, помеченных своим языком (`lang` у элемента не
/// язык окна): названия актов и номера писем ՊԵԿ на экране «О программе»
/// стоят по-армянски в окне любого языка нарочно (`ui/about.rs`), и их слова
/// — не строки, оставшиеся от прежнего языка. Найдено на этапе 4 задачи 148:
/// новый акт «Նվազագույն ամսական աշխատավարձի մասին» совпал куском
/// «ամսական » с армянским шаблоном `CalcHealthMonthly`.
fn own_language_text(host: &HtmlElement, lang: Lang) -> String {
    let mut text = host.text_content().unwrap_or_default();
    let selector = format!("[lang]:not([lang=\"{}\"])", lang.code());
    if let Ok(marked) = host.query_selector_all(&selector) {
        for at in 0..marked.length() {
            if let Some(piece) = marked.item(at).and_then(|node| node.text_content()) {
                text = text.replacen(&piece, "", 1);
            }
        }
    }
    text
}

/// Смена языка переводит всё окно сразу, без перезагрузки: после выбора не
/// остаётся ни строки на прежнем языке, `lang` у страницы — новый,
/// и выбор запомнен на устройстве, а введённое в поле остаётся в нём. Окно
/// открывается языком, выбранным раньше. Форма профиля открыта, и в каждом
/// её списке есть строка: их подписи тоже должны перевестись. Форма
/// клиента открыта тоже, с фирмой другой страны: список стран — на языке
/// окна и по его алфавиту. И форма нового счёта — с выбранным клиентом,
/// строкой услуги и подсказками.
#[wasm_bindgen_test]
async fn choosing_a_language_translates_the_whole_window() {
    let document = document();
    let html = document.document_element().expect("есть <html>");
    let page_lang = html.get_attribute("lang");
    let device = Device::new();
    device.set_ui_lang(Lang::Am);
    // Счёт выписывают живому клиенту: без него кнопка нового счёта
    // выключена. Армянская фирма — чтобы форма показала и слова о чеке кассы.
    let client = Client::create(
        ClientData {
            country: Some(Country::ARMENIA),
            ..ClientData {
                name: Line::new("Proba LLC").expect("годное название"),
                country: None,
                address: Lines::default(),
                tin: None,
                tax_id: Line::default(),
                currency: None,
                lang: None,
                payment_days: None,
            }
        },
        crate::platform::clock::now(),
    )
    .expect("годный клиент");
    // Профиль с данными человека: на экране годовых платежей — карточки
    // платежей со всеми их словами (задача 20).
    let mut data = documents::profile();
    data.person = Person {
        birth_year: Some(1990),
        pension_joined: None,
        pension_applied: None,
        residency: Some(Residency::ForeignWithStatus),
        resident: None,
        registered: None,
        turnover_applied: None,
        stops: Vec::new(),
    };
    let profile = Profile::save(None, data, crate::platform::clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&client);
    writes.insert(&profile);
    Store::open(|_| {})
        .await
        .expect("база открыта")
        .write()
        .expect("транзакция записи")
        .commit(writes)
        .await
        .expect("клиент записан");
    let (host, mounted) = mount();

    let mut wrong = Vec::new();
    // Разделы о данных появляются, когда открылась база; заголовок экрана
    // копии виден и раньше.
    if !opened(&host, Lang::Am).await {
        wrong.push("база не открылась".to_owned());
    }
    visit(
        &host,
        &[
            Screen::Documents,
            Screen::Clients,
            Screen::Tax,
            Screen::Annual,
            Screen::Deadlines,
            Screen::Report,
            Screen::Assistant,
            Screen::Profile,
            Screen::Backup,
            Screen::About,
        ],
    )
    .await;
    if !wait_for(&host, t(Lang::Am, Key::BackupChooseFile)).await {
        wrong.push("раздел копии не появился".to_owned());
    }
    // «О программе» — письма ՊԵԿ под актами правил (задача 138): оба ответа
    // на запросы автора программы, по разу, и слова, что это не закон.
    for shown in [
        "ԿՊ//3-3/16168-2026",
        "ԿՊ//3-3/15942-2026",
        t(Lang::Am, Key::AboutLettersHint),
    ] {
        if !wait_for(&host, shown).await {
            wrong.push(format!("в «О программе» нет «{shown}»"));
        }
    }
    let about = host
        .query_selector("#about")
        .ok()
        .flatten()
        .and_then(|about| about.text_content())
        .unwrap_or_default();
    if about.matches("ԿՊ//3-3/16168-2026").count() != 1 {
        wrong.push("письмо 16168 в «О программе» — не по разу".to_owned());
    }
    if !wait_for(&host, t(Lang::Am, Key::AnnualSumOf)).await {
        wrong.push("экран годовых платежей не показал платежей".to_owned());
    }
    match button(
        &host,
        &[t(Lang::Am, Key::ProfileFill), t(Lang::Am, Key::ProfileEdit)],
    ) {
        Some(open) => open.click(),
        None => wrong.push("нет кнопки профиля".to_owned()),
    }
    sleep(50).await;
    for add in [
        Key::AccountAdd,
        Key::ActivityAdd,
        Key::StopAdd,
        Key::ClientAdd,
        Key::DocNewInvoice,
    ] {
        match button(&host, &[t(Lang::Am, add)]) {
            Some(add) => add.click(),
            None => wrong.push(format!("нет кнопки {add:?}")),
        }
    }
    sleep(50).await;
    match choice_card(&host, 1) {
        Some(abroad) => abroad.click(),
        None => wrong.push("в форме клиента нет «В другой стране»".to_owned()),
    }
    if !pick_client(&host, client.data().name.as_str()) {
        wrong.push("нет клиента в выборе формы счёта".to_owned());
    }
    sleep(50).await;
    // Экран книги рисуется с первого показа (`ui/ledger.rs`): открыть его
    // и форму расхода в долларах — с подсказками о курсе и документе.
    crate::platform::set_hash("#/ledger");
    if !wait_for(&host, t(Lang::Am, Key::LedgerAddExpense)).await {
        wrong.push("экран книги не открылся".to_owned());
    }
    match button(&host, &[t(Lang::Am, Key::LedgerAddExpense)]) {
        Some(add) => add.click(),
        None => wrong.push("нет кнопки нового расхода".to_owned()),
    }
    sleep(50).await;
    match host.query_selector("form.operation select").ok().flatten() {
        Some(currency) => pick(currency.unchecked_ref(), "USD"),
        None => wrong.push("нет выбора валюты расхода".to_owned()),
    }
    sleep(50).await;

    let typed: Option<HtmlInputElement> = host
        .query_selector("input[type=password]")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into);
    if let Some(input) = &typed {
        input.set_value("пароль на полпути");
    }
    let mut steps = vec![format!("открылось: lang={:?}", html.get_attribute("lang"))];
    if html.get_attribute("lang").as_deref() != Some("hy") {
        wrong.push("запомненный армянский не открылся".to_owned());
    }
    for lang in [Lang::Ru, Lang::En, Lang::Am] {
        let button: Option<Element> = host
            .query_selector(&format!(".langs button[lang=\"{}\"]", lang.code()))
            .ok()
            .flatten();
        let Some(button) = button else {
            wrong.push(format!("{lang:?}: нет кнопки"));
            continue;
        };
        button.unchecked_ref::<HtmlElement>().click();
        sleep(50).await;
        let text = host.text_content().unwrap_or_default();
        steps.push(format!("{lang:?}: {} знаков", text.chars().count()));
        for key in [
            Key::BackupTitle,
            Key::ProfileAccounts,
            Key::StopFrom,
            Key::ClientCountry,
            Key::DocServiceDate,
            Key::DocWhatHint,
            Key::DocCashReceipt,
            Key::ClientInArmeniaHint,
            Key::RateHint,
            Key::ProofHint,
            Key::NatureHint,
            Key::NatureUpkeepHint,
            Key::ActivityKindHint,
            Key::TaxTurnover,
            Key::TaxByMonth,
            Key::TaxCheck,
            Key::AnnualSumOf,
            Key::AnnualProfitLaw,
            Key::AnnualHealth,
            Key::DeadlinesShiftRule,
            Key::ReportAbout,
            Key::ReportTurnover,
            Key::AboutDisclaimer,
            Key::AboutLicensesText,
            Key::AboutLicensesOpen,
        ] {
            if !text.contains(t(lang, key)) {
                wrong.push(format!("{lang:?}: нет {key:?} на этом языке"));
            }
        }
        match select(&host, t(lang, Key::ClientCountry), 0)
            .and_then(|countries| countries.query_selector_all("option").ok())
        {
            Some(options) => {
                // Первый вариант — «не выбрано».
                let shown: Vec<String> = (1..options.length())
                    .filter_map(|at| options.item(at))
                    .filter_map(|option| option.text_content())
                    .collect();
                let expected: Vec<&str> = Country::by_name(lang).map(|c| c.name(lang)).collect();
                if shown != expected {
                    wrong.push(format!(
                        "{lang:?}: список стран не тот: {:?}…",
                        shown.iter().take(3).collect::<Vec<_>>()
                    ));
                }
            }
            None => wrong.push(format!("{lang:?}: нет списка стран")),
        }
        let left = leftovers(&own_language_text(&host, lang), lang);
        if !left.is_empty() {
            wrong.push(format!("{lang:?}: остались {left:?}"));
        }
        if html.get_attribute("lang").as_deref() != Some(lang.code()) {
            wrong.push(format!(
                "{lang:?}: lang страницы {:?}",
                html.get_attribute("lang")
            ));
        }
        if button.get_attribute("aria-pressed").as_deref() != Some("true") {
            wrong.push(format!("{lang:?}: кнопка не нажата"));
        }
        if device.ui_lang() != Some(lang) {
            wrong.push(format!("{lang:?}: не запомнен, {:?}", device.ui_lang()));
        }
    }

    match &typed {
        Some(input) if input.is_connected() && input.value() == "пароль на полпути" =>
            {}
        Some(_) => wrong.push("введённое в поле пропало".to_owned()),
        None => wrong.push("нет поля пароля".to_owned()),
    }

    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.lang");
    }
    match page_lang {
        Some(code) => html.set_attribute("lang", &code).expect("ставится"),
        None => html.remove_attribute("lang").expect("снимается"),
    }
    assert!(
        wrong.is_empty(),
        "смена языка: {wrong:#?}\nшаги: {steps:#?}"
    );
}

/// Забыть выбранный язык окна: окно откроется первым запуском.
fn forget_lang() {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.lang");
    }
}

/// Отмеченный язык на экране первого запуска — код из `lang` его пилюли.
fn welcome_choice(host: &HtmlElement) -> Option<String> {
    host.query_selector(".welcome input:checked")
        .ok()
        .flatten()?
        .parent_element()?
        .get_attribute("lang")
}

/// Первый запуск: пока язык окна не выбран, окно открывается экраном
/// первого запуска на языке браузера, а само спрятано под ним; выбор языка
/// сразу переводит экран — и строку о том, что после пробного периода, —
/// и запоминается; «Продолжить» убирает экран,
/// и при новом открытии его нет. «У меня есть копия» запоминает язык
/// и ведёт к копии, где в пустой базе восстановление стоит первым.
#[wasm_bindgen_test]
async fn first_launch_asks_for_the_language() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    forget_lang();
    let mut wrong = Vec::new();
    let preferred = Lang::preferred(crate::platform::languages().iter().map(String::as_str));
    let (host, mounted) = mount();
    let app_hidden = |host: &HtmlElement| {
        host.query_selector(".app")
            .ok()
            .flatten()
            .is_some_and(|app| app.has_attribute("hidden"))
    };
    let welcome = |host: &HtmlElement| host.query_selector(".welcome").ok().flatten().is_some();
    if !welcome(&host) || !app_hidden(&host) {
        wrong.push(format!(
            "первый запуск: экран — {}, окно спрятано — {}",
            welcome(&host),
            app_hidden(&host)
        ));
    }
    if welcome_choice(&host).as_deref() != Some(preferred.code()) {
        wrong.push(format!(
            "предложен не язык браузера {preferred:?}: {:?}",
            welcome_choice(&host)
        ));
    }
    match host
        .query_selector(".welcome label[lang=\"ru\"]")
        .ok()
        .flatten()
    {
        Some(russian) => russian.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("нет русского среди языков".to_owned()),
    }
    sleep(50).await;
    let text = host.text_content().unwrap_or_default();
    if !text.contains(t(Lang::Ru, Key::WelcomeHeadline))
        || welcome_choice(&host).as_deref() != Some("ru")
    {
        wrong.push(format!(
            "выбор русского не перевёл экран: {:?}",
            welcome_choice(&host)
        ));
    }
    // За пробным ключом — что без ключа (задачи 98 и 113): в той же строке
    // и на выбранном языке.
    let hint = host
        .query_selector(".welcome-first .hint")
        .ok()
        .flatten()
        .and_then(|hint| hint.text_content())
        .unwrap_or_default();
    if !hint.ends_with(t(Lang::Ru, Key::WelcomeWithoutKey)) {
        wrong.push(format!(
            "за пробным ключом нет того, что без ключа: {hint:?}"
        ));
    }
    if Device::new().ui_lang() != Some(Lang::Ru) {
        wrong.push(format!("выбор не запомнен: {:?}", Device::new().ui_lang()));
    }
    match button(&host, &[t(Lang::Ru, Key::WelcomeContinue)]) {
        Some(next) => next.click(),
        None => wrong.push("нет «Продолжить»".to_owned()),
    }
    sleep(50).await;
    if welcome(&host) || app_hidden(&host) {
        wrong.push("«Продолжить» не открыло окно".to_owned());
    }
    drop(mounted);
    host.remove();
    let (host, mounted) = mount();
    if welcome(&host) || app_hidden(&host) {
        wrong.push("язык выбран, а первый запуск снова".to_owned());
    }
    drop(mounted);
    host.remove();

    // «У меня есть копия» — к восстановлению, и язык браузера запомнен.
    forget_lang();
    let (host, mounted) = mount();
    match button(&host, &[t(preferred, Key::WelcomeHaveBackup)]) {
        Some(backup) => backup.click(),
        None => wrong.push("нет «У меня есть копия»".to_owned()),
    }
    sleep(50).await;
    if welcome(&host) || crate::platform::hash() != "#/backup" {
        wrong.push(format!(
            "«У меня есть копия» не повело к копии: {}",
            crate::platform::hash()
        ));
    }
    if Device::new().ui_lang() != Some(preferred) {
        wrong.push(format!(
            "язык браузера не запомнен: {:?}",
            Device::new().ui_lang()
        ));
    }
    if !wait_for(&host, t(preferred, Key::BackupChooseFile)).await {
        wrong.push("на экране копии нет восстановления".to_owned());
    }
    let restore = host.query_selector("#backup p.restore").ok().flatten();
    let make = host.query_selector("#backup form.backup").ok().flatten();
    match (restore, make) {
        (Some(restore), Some(make))
            if restore.compare_document_position(&make)
                & web_sys::Node::DOCUMENT_POSITION_FOLLOWING
                != 0 => {}
        _ => wrong.push("в пустой базе восстановление не первым".to_owned()),
    }
    drop(mounted);
    host.remove();
    forget_lang();
    assert!(wrong.is_empty(), "первый запуск: {wrong:#?}");
}

/// `id` видимых экранов окна.
fn shown_screens(host: &HtmlElement) -> Vec<String> {
    let Ok(sections) = host.query_selector_all("section.screen") else {
        return Vec::new();
    };
    (0..sections.length())
        .filter_map(|at| sections.item(at))
        .map(|node| node.unchecked_into::<Element>())
        .filter(|section| !section.has_attribute("hidden"))
        .map(|section| section.id())
        .collect()
}

/// Адреса пунктов бокового меню, отмеченных открытыми (`aria-current`).
fn current_tabs(host: &HtmlElement) -> Vec<String> {
    let Ok(tabs) = host.query_selector_all(r#".app > .nav a[aria-current="page"]"#) else {
        return Vec::new();
    };
    (0..tabs.length())
        .filter_map(|at| tabs.item(at))
        .filter_map(|tab| tab.unchecked_into::<Element>().get_attribute("href"))
        .collect()
}

/// Сколько раз по 20 мс `look` ждёт экрана: две секунды. Переход по адресу
/// и «Назад» браузера приходят событием `hashchange` своей задачей, а не
/// в самом нажатии, и на занятой машине — позже, чем кажется: в CI «Назад»
/// пришёл после 200 мс ожидания и перекрыл следующее нажатие вкладки
/// (Chrome, 2026-11-06). Поэтому тест ждёт состояния, а не времени.
const LOOK_TRIES: usize = 100;

/// Подождать, пока окно покажет один экран `screen` с открытым пунктом
/// меню `tab`, но не дольше `LOOK_TRIES` раз по 20 мс, — и записать
/// в `wrong`, что видно, если не дождались.
async fn look(host: &HtmlElement, step: &str, screen: &str, tab: &str, wrong: &mut Vec<String>) {
    let mut seen = (Vec::new(), Vec::new());
    for _ in 0..LOOK_TRIES {
        seen = (shown_screens(host), current_tabs(host));
        if seen.0 == [screen] && seen.1 == [tab] {
            return;
        }
        sleep(20).await;
    }
    let (shown, current) = seen;
    wrong.push(format!(
        "{step}: видны {shown:?}, открыт пункт меню {current:?}"
    ));
}

/// Экран — по адресу: окно, открытое с `#/clients`, показывает клиентов,
/// а остальные экраны прячет; в боковом меню (задача 168) клиенты —
/// пунктом группы «Документы», она раскрыта и пункт открыт, а «назад» ведёт
/// к счетам (задача 137); в меню — пункт каждого экрана с адресом, а пункта
/// конторы при одном ИП нет; пункт меню открывает свой экран и отмечен
/// открытым; «Назад» браузера возвращает прежний экран, а не уводит из
/// программы; копия — пунктом группы «Данные»; чужой адрес — главный экран.
#[wasm_bindgen_test]
async fn screens_follow_the_address() {
    use crate::platform::{hash, set_hash};

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/clients");
    let mut wrong = Vec::new();
    look(&host, "с #/clients", "clients", "#/clients", &mut wrong).await;
    let links: Vec<String> = host
        .query_selector_all(".app > .nav a[href^=\"#/\"]")
        .map(|links| {
            (0..links.length())
                .filter_map(|at| links.item(at))
                .filter_map(|link| link.unchecked_into::<Element>().get_attribute("href"))
                .collect()
        })
        .unwrap_or_default();
    for screen in Screen::PLAIN {
        let href = screen.href();
        let listed = links.contains(&href);
        // Контора — пунктом, только когда ИП больше одного (стр. 11).
        if listed == (screen == Screen::Office) {
            wrong.push(format!("в меню {href}: {listed}"));
        }
    }
    match host
        .query_selector("#nav-documents")
        .ok()
        .flatten()
        .map(|list| list.has_attribute("hidden"))
    {
        Some(false) => {}
        other => wrong.push(format!(
            "группа «Документы» на клиентах не раскрыта: {other:?}"
        )),
    }

    match host
        .query_selector(r##"#clients > a.back[href="#/documents"]"##)
        .ok()
        .flatten()
    {
        Some(back) => back.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("у клиентов нет «назад» к счетам".to_owned()),
    }
    look(
        &host,
        "«назад» клиентов",
        "documents",
        "#/documents",
        &mut wrong,
    )
    .await;
    if hash() != "#/documents" {
        wrong.push(format!("адрес после «назад» клиентов — {}", hash()));
    }

    if let Some(window) = web_sys::window() {
        let _ = window.history().map(|history| history.back());
    }
    look(&host, "«Назад»", "clients", "#/clients", &mut wrong).await;

    match host
        .query_selector(r##".app > .nav a[href="#/ledger"]"##)
        .ok()
        .flatten()
    {
        Some(link) => link.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("нет пункта книги".to_owned()),
    }
    look(&host, "пункт книги", "ledger", "#/ledger", &mut wrong).await;

    set_hash("#/backup");
    look(&host, "копия", "backup", "#/backup", &mut wrong).await;

    set_hash("#/nothing");
    look(&host, "чужой адрес", "home", "#/", &mut wrong).await;

    drop(mounted);
    host.remove();
    set_hash("");
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.lang");
        let _ = storage.remove_item("kvartik.nav_open");
    }
    assert!(wrong.is_empty(), "экраны: {wrong:#?}");
}

/// Элемент окна по селектору.
fn element(host: &HtmlElement, selector: &str) -> Option<HtmlElement> {
    host.query_selector(selector)
        .ok()
        .flatten()
        .map(JsCast::unchecked_into)
}

/// Подождать, пока выдвижное меню станет открытым или закрытым (`open`) —
/// и экран под ним неактивным или нет, — не дольше двух секунд.
async fn drawer_is(host: &HtmlElement, open: bool) -> bool {
    for _ in 0..LOOK_TRIES {
        let nav = element(host, ".app > .nav").is_some_and(|nav| nav.class_list().contains("open"));
        let inert = element(host, ".app > main").is_some_and(|main| main.has_attribute("inert"));
        if nav == open && inert == open {
            return true;
        }
        sleep(20).await;
    }
    false
}

/// Отпустить клавишу `key` на окне.
fn press_key(key: &str) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_bubbles(true);
    if let (Some(window), Ok(event)) = (
        web_sys::window(),
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init),
    ) {
        let _ = window.dispatch_event(&event);
    }
}

/// Палец по меню: лёг в `from`, поднялся в `to`.
fn swipe(nav: &HtmlElement, from: (i32, i32), to: (i32, i32)) {
    for (kind, (x, y)) in [("pointerdown", from), ("pointerup", to)] {
        let init = web_sys::PointerEventInit::new();
        init.set_bubbles(true);
        init.set_pointer_type("touch");
        init.set_client_x(x);
        init.set_client_y(y);
        if let Ok(event) = web_sys::PointerEvent::new_with_event_init_dict(kind, &init) {
            let _ = nav.dispatch_event(&event);
        }
    }
}

/// Выдвижное меню телефона (задача 168, стр. 10): ☰ открывает его, экран под
/// ним неактивен (`inert`), фокус — на ✕; закрывают ✕, Esc, нажатие на
/// затемнение, свайп влево и переход по пункту, и фокус после закрытия — на
/// ☰, а после перехода — на заголовке нового экрана. Свайп вниз меню не
/// закрывает. Ширина окна тесту не нужна: состояние меню — разметкой. База
/// — пустая и открытая: данные прошлого теста будили бы окно посреди шагов
/// (в общем прогоне фокус после ✕ уходил на заголовок главного).
#[wasm_bindgen_test]
async fn the_drawer_opens_and_closes() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount();
    let mut wrong = Vec::new();
    look(&host, "главный", "home", "#/", &mut wrong).await;
    if !opened(&host, lang).await {
        wrong.push("база не открылась".to_owned());
    }
    let opener = element(&host, ".topbar .menu-open");
    let open = || {
        if let Some(button) = &opener {
            button.click();
        }
    };
    let focused = |selector: &str| {
        document()
            .active_element()
            .is_some_and(|active| active.matches(selector).unwrap_or(false))
    };

    open();
    if !drawer_is(&host, true).await {
        wrong.push("☰ не открыл меню".to_owned());
    }
    for _ in 0..LOOK_TRIES {
        if focused(".nav-close") {
            break;
        }
        sleep(20).await;
    }
    if !focused(".nav-close") {
        wrong.push("открытое меню — фокус не на ✕".to_owned());
    }
    if let Some(close) = element(&host, ".nav-close") {
        close.click();
    }
    if !drawer_is(&host, false).await {
        wrong.push("✕ не закрыл меню".to_owned());
    }
    for _ in 0..LOOK_TRIES {
        if focused(".menu-open") {
            break;
        }
        sleep(20).await;
    }
    if !focused(".menu-open") {
        let active = document()
            .active_element()
            .map(|active| active.outer_html().chars().take(120).collect::<String>());
        wrong.push(format!("меню закрыто ✕ — фокус не на ☰, а на {active:?}"));
    }

    open();
    drawer_is(&host, true).await;
    press_key("Escape");
    if !drawer_is(&host, false).await {
        wrong.push("Esc не закрыл меню".to_owned());
    }

    open();
    drawer_is(&host, true).await;
    if let Some(scrim) = element(&host, ".scrim") {
        scrim.click();
    }
    if !drawer_is(&host, false).await {
        wrong.push("затемнение не закрыло меню".to_owned());
    }

    open();
    drawer_is(&host, true).await;
    if let Some(nav) = element(&host, ".app > .nav") {
        swipe(&nav, (200, 300), (190, 420));
        sleep(100).await;
        if !nav.class_list().contains("open") {
            wrong.push("свайп вниз закрыл меню".to_owned());
        }
        swipe(&nav, (220, 300), (60, 310));
    }
    if !drawer_is(&host, false).await {
        wrong.push("свайп влево не закрыл меню".to_owned());
    }

    open();
    drawer_is(&host, true).await;
    if let Some(link) = element(&host, r##".app > .nav a[href="#/ledger"]"##) {
        link.click();
    }
    look(
        &host,
        "пункт из выдвижного меню",
        "ledger",
        "#/ledger",
        &mut wrong,
    )
    .await;
    if !drawer_is(&host, false).await {
        wrong.push("переход по пункту не закрыл меню".to_owned());
    }

    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "выдвижное меню: {wrong:#?}");
}

/// Раскрытые группы меню — запись устройства (стр. 11 и 21 дизайна): группа,
/// раскрытая нажатием, раскрыта и в окне, открытом заново, а свёрнутая —
/// свёрнута; запись прежней или будущей версии с незнакомым кодом меню не
/// ломает.
#[wasm_bindgen_test]
async fn open_groups_stay_open() {
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    Device::new().set_nav_open("ledger");
    let (host, mounted) = mount();
    let mut wrong = Vec::new();
    look(&host, "главный", "home", "#/", &mut wrong).await;
    let expanded = |host: &HtmlElement| {
        element(host, r#"button[aria-controls="nav-taxes"]"#)
            .and_then(|button| button.get_attribute("aria-expanded"))
    };
    if expanded(&host).as_deref() != Some("false") {
        wrong.push(format!(
            "«Налоги» раскрыты без нажатия: {:?}",
            expanded(&host)
        ));
    }
    if let Some(button) = element(&host, r#"button[aria-controls="nav-taxes"]"#) {
        button.click();
    }
    for _ in 0..LOOK_TRIES {
        if expanded(&host).as_deref() == Some("true") {
            break;
        }
        sleep(20).await;
    }
    if Device::new().nav_open().as_deref() != Some("taxes") {
        wrong.push(format!("запись: {:?}", Device::new().nav_open()));
    }
    drop(mounted);
    host.remove();

    let (host, mounted) = mount();
    look(&host, "открыто заново", "home", "#/", &mut wrong).await;
    if expanded(&host).as_deref() != Some("true") {
        wrong.push("«Налоги» не раскрыты в окне, открытом заново".to_owned());
    }
    match element(&host, "#nav-taxes a[href=\"#/annual\"]") {
        Some(link) if link.get_bounding_client_rect().height() > 0.0 => {}
        _ => wrong.push("в раскрытых «Налогах» не виден пункт годовых платежей".to_owned()),
    }
    drop(mounted);
    host.remove();
    documents::forget_device();
    assert!(wrong.is_empty(), "раскрытые группы: {wrong:#?}");
}

/// Пора сделать копию — метка о ней стоит под заголовком каждого экрана,
/// кроме главного (там карточка) и самого экрана копии: напоминать обязано
/// каждое открытие, на каком бы экране оно ни было (CLAUDE.md, Правило 2).
/// Экран лицензии с 0.0.60 по 0.0.76 её не показывал.
#[wasm_bindgen_test]
async fn backup_label_stands_on_every_screen_when_due() {
    documents::fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    // Копии на этом устройстве не было: в базе есть данные — пора.
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.last_backup");
    }
    let (host, mounted) = mount();
    let mut wrong = Vec::new();
    if !opened(&host, lang).await {
        wrong.push("база не открылась".to_owned());
    }
    // На главном — карточка со словами, а метка её не повторяет (задача 132).
    let home_chip = format!("#home a.chip.nudge[href=\"{}\"]", Screen::Backup.href());
    if !wait_for(&host, t(lang, Key::BackupDueNone)).await {
        wrong.push("на главном нет карточки «пора сделать копию»".to_owned());
    }
    if host.query_selector(&home_chip).ok().flatten().is_some() {
        wrong.push("на главном рядом с карточкой копии — ещё и метка".to_owned());
    }
    // В меню — счётчик у копии словом (задача 168): «нет» — копии не было.
    let mut counted = None;
    for _ in 0..100 {
        counted = host
            .query_selector(r##".app > .nav a[href="#/backup"] .count.due"##)
            .ok()
            .flatten()
            .and_then(|count| count.text_content());
        if counted.is_some() {
            break;
        }
        sleep(20).await;
    }
    if counted.as_deref() != Some(t(lang, Key::NavNone)) {
        wrong.push(format!("счётчик копии в меню: {counted:?}"));
    }
    for screen in Screen::PLAIN {
        if matches!(screen, Screen::Home | Screen::Backup) {
            continue;
        }
        crate::platform::set_hash(&screen.href());
        // По адресу метки: рядом бывает и метка срока лицензии (задача 92).
        let label = format!(
            "#{} a.chip.nudge[href=\"{}\"]",
            screen.id(),
            Screen::Backup.href()
        );
        let mut seen = false;
        for _ in 0..100 {
            if shown_screens(&host) == [screen.id()]
                && host.query_selector(&label).ok().flatten().is_some()
            {
                seen = true;
                break;
            }
            sleep(20).await;
        }
        if !seen {
            wrong.push(format!("{screen:?}: нет метки копии под заголовком"));
        }
    }
    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "метка копии: {wrong:#?}");
}

/// Главная (задачи 132 и 168): заголовок — сам день, под ним метка
/// последней копии, пока не пора её делать, а «Новый счёт» на телефоне — «+»
/// верхней строки с подписью для диктора, и он открывает форму счёта.
#[wasm_bindgen_test]
async fn home_shows_the_day_the_backup_and_a_new_invoice_on_top() {
    documents::fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    Device::new().set_last_backup(crate::platform::clock::now());
    let today = crate::platform::clock::today().expect("часы с датой");
    let (host, mounted) = mount();
    let mut wrong = Vec::new();
    if !opened(&host, lang).await {
        wrong.push("база не открылась".to_owned());
    }
    let day = kvartik_core::i18n::day_long(lang, today);
    match host
        .query_selector("#home h1")
        .ok()
        .flatten()
        .and_then(|h1| h1.text_content())
    {
        Some(text) if text == day => {}
        other => wrong.push(format!("заголовок главного — не день «{day}»: {other:?}")),
    }
    let chip = format!("#home a.chip.nudge[href=\"{}\"]", Screen::Backup.href());
    let mut seen = None;
    for _ in 0..100 {
        seen = host
            .query_selector(&chip)
            .ok()
            .flatten()
            .and_then(|chip| chip.text_content());
        if seen.is_some() {
            break;
        }
        sleep(20).await;
    }
    if seen.as_deref().map(str::trim) != Some(t(lang, Key::BackupChipToday)) {
        wrong.push(format!("метка копии на главном: {seen:?}"));
    }
    if host
        .text_content()
        .is_some_and(|text| text.contains(t(lang, Key::BackupDueNone)))
    {
        wrong.push("копия сегодня, а на главном карточка «пора»".to_owned());
    }
    let plus = format!(
        ".app > .topbar button.new-top[aria-label=\"{}\"]",
        t(lang, Key::DocNewInvoice)
    );
    if host
        .query_selector("#home button.fab")
        .ok()
        .flatten()
        .is_some()
    {
        wrong.push("на главном осталась круглая кнопка: «+» — в верхней строке".to_owned());
    }
    match host.query_selector(&plus).ok().flatten() {
        Some(button) => {
            button.unchecked_into::<HtmlElement>().click();
            if !wait_for(&host, t(lang, Key::DocWhoInvoice)).await {
                wrong.push("«+» не открыл форму счёта".to_owned());
            }
            if crate::platform::hash() != Screen::Documents.href() {
                wrong.push(format!(
                    "«+» ведёт не к счетам: {}",
                    crate::platform::hash()
                ));
            }
        }
        None => wrong.push("в верхней строке нет «+» — «Новый счёт»".to_owned()),
    }
    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "главная: {wrong:#?}");
}

/// Текст раздела `#id` окна; нет раздела — пусто.
fn section_text(host: &HtmlElement, id: &str) -> String {
    host.query_selector(&format!("#{id}"))
        .ok()
        .flatten()
        .and_then(|section| section.text_content())
        .unwrap_or_default()
}

/// Счета, клиенты, профиль и копия рисуются с первого показа
/// (`split::screen`, задачи 61 и 91): до него в странице только заголовок
/// экрана, а показанный однажды экран остаётся в ней спрятанным — с тем, что
/// начато в его поле. Данные разделов прочитаны и без показа: главный экран
/// знает профиль.
#[wasm_bindgen_test]
async fn hidden_screens_are_drawn_on_first_show() {
    let client = documents::fresh_base_with_client().await;
    let name = client.data().name.as_str().to_owned();
    let profile = documents::profile().name.ru.as_str().to_owned();
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount();
    let mut wrong = Vec::new();
    if !opened(&host, lang).await {
        wrong.push("база не открылась".to_owned());
    }
    if section_text(&host, "home").contains(t(lang, Key::StepsFillRequisites)) {
        wrong.push("главный экран не знает профиля, пока экран профиля не показан".to_owned());
    }
    // И копия (задача 91): до показа на её экране только заголовок и слова
    // о хранении.
    let drawn = |host: &HtmlElement, wrong: &mut Vec<String>, step: &str, expected: [bool; 4]| {
        let shown = [
            section_text(host, "documents").contains(t(lang, Key::DocsAbout)),
            section_text(host, "clients").contains(&name),
            section_text(host, "profile").contains(&profile),
            section_text(host, "backup").contains(t(lang, Key::BackupHeadline)),
        ];
        if shown != expected {
            wrong.push(format!(
                "{step}: нарисованы счета, клиенты, профиль, копия — {shown:?}, а не {expected:?}"
            ));
        }
    };
    drawn(&host, &mut wrong, "до показа", [false, false, false, false]);

    crate::platform::set_hash(&Screen::Clients.href());
    if !wait_for(&host, &name).await {
        wrong.push("экран клиентов не нарисовался при показе".to_owned());
    }
    let search: Option<HtmlInputElement> = host
        .query_selector("#clients input[type=search]")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into);
    match &search {
        Some(input) => type_into(input, "Ac"),
        None => wrong.push("у клиентов нет поиска".to_owned()),
    }
    visit(&host, &[]).await;
    drawn(
        &host,
        &mut wrong,
        "после клиентов",
        [false, true, false, false],
    );
    match &search {
        Some(input) if input.is_connected() && input.value() == "Ac" => {}
        Some(_) => wrong.push("начатое в поиске клиентов пропало при уходе с экрана".to_owned()),
        None => {}
    }

    visit(&host, &[Screen::Documents, Screen::Profile, Screen::Backup]).await;
    drawn(&host, &mut wrong, "после всех", [true, true, true, true]);

    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "экраны с первого показа: {wrong:#?}");
}

/// Положить файл в поле выбора файла, как будто его выбрал человек.
/// Выбрать в поле несколько файлов разом (задача 124): имя и текст каждого.
fn choose_files(input: &HtmlInputElement, files: &[(&str, &str)]) {
    let transfer = web_sys::DataTransfer::new().expect("DataTransfer есть");
    for (name, text) in files {
        let file = web_sys::File::new_with_str_sequence(&js_sys::Array::of1(&(*text).into()), name)
            .expect("файл собран");
        transfer.items().add_with_file(&file).expect("файл положен");
    }
    input.set_files(transfer.files().as_ref());
    let event = web_sys::Event::new("change").expect("событие создаётся");
    input.dispatch_event(&event).expect("событие отправлено");
}

fn choose_file(input: &HtmlInputElement, name: &str, text: &str) {
    let file = web_sys::File::new_with_str_sequence(&js_sys::Array::of1(&text.into()), name)
        .expect("файл собран");
    let transfer = web_sys::DataTransfer::new().expect("DataTransfer есть");
    transfer.items().add_with_file(&file).expect("файл положен");
    input.set_files(transfer.files().as_ref());
    let event = web_sys::Event::new("change").expect("событие создаётся");
    input.dispatch_event(&event).expect("событие отправлено");
}

/// Восстановление из копии меняет базу в обход разделов окна, и раздел
/// профиля обязан перечитать её: иначе на новом устройстве после
/// восстановления окно просит «заполнить профиль», который уже в базе,
/// и второй профиль появляется рядом с первым. Копия — образец версии 0.0.12
/// с профилем и логотипом. Пароль копии устройство без своего берёт себе —
/// со своей солью, а не солью файла (ревью задачи 124): файл бывает
/// автокопией другого компьютера, и его соль — соль ключа, который тот
/// держит на диске.
#[wasm_bindgen_test]
async fn restoring_a_backup_shows_its_profile() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.backup_key");
    }
    let lang = Lang::Ru;
    let device = Device::new();
    device.set_ui_lang(lang);
    let (host, mounted) = mount();
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::StepsFillRequisites)).await {
        wrong.push("пустая база — а профиль не предлагают заполнить".to_owned());
    }
    // Раздел копии появляется позже профиля: после ответа браузера
    // о постоянном хранении, а он в CI бывает небыстрым.
    match backup_file(&host).await {
        Some(input) => choose_file(
            &input,
            "kvartik-2026-10-12.json",
            include_str!("../../../core/tests/backups/v2/kvartik-2026-10-12.json"),
        ),
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::BackupFilePassword)).await {
        wrong.push("копия не открылась".to_owned());
    }
    match field(&host, t(lang, Key::BackupFilePassword), 0) {
        Some(password) => type_into(&password, "Պահուստ копия sample 0.0.12"),
        None => wrong.push("нет поля пароля копии".to_owned()),
    }
    match button(&host, &[t(lang, Key::BackupRestore)]) {
        Some(restore) => restore.click(),
        None => wrong.push("нет кнопки «Восстановить»".to_owned()),
    }
    let done = t(lang, Key::BackupRestored)
        .split("{}")
        .next()
        .unwrap_or_default();
    if !wait_for(&host, done).await {
        wrong.push("восстановление не завершилось".to_owned());
    }
    // Экран профиля ещё ни разу не показан (`split::screen`), а главный
    // экран обязан узнать профиль копии и без него.
    let missing = t(lang, Key::StepsFillRequisites);
    for _ in 0..100 {
        if !section_text(&host, "home").contains(missing) {
            break;
        }
        sleep(50).await;
    }
    if section_text(&host, "home").contains(missing) {
        wrong.push("после восстановления главный экран всё просит заполнить профиль".to_owned());
    }
    visit(&host, &[Screen::Profile]).await;
    if !wait_for(&host, "ИП Арам Петросян").await {
        wrong.push("после восстановления раздел профиля не показал профиль копии".to_owned());
    }
    let sample = include_str!("../../../core/tests/backups/v2/kvartik-2026-10-12.json");
    let file_salt = kvartik_core::format::backup::open(sample)
        .ok()
        .map(|sealed| sealed.lock().salt().to_vec());
    match Device::new().backup_key() {
        Some(own) => {
            if Some(own.salt().to_vec()) == file_salt {
                wrong.push("пароль копий устройства — с солью файла копии".to_owned());
            }
            let typed = crate::platform::crypto::normalize("Պահուստ копия sample 0.0.12");
            let key = crate::platform::crypto::derive(&typed, own.salt(), own.iterations()).await;
            if !key.is_ok_and(|key| own.accepts(key.check())) {
                wrong.push("пароль копий устройства — не пароль копии".to_owned());
            }
        }
        None => wrong.push("пароль копии устройство себе не взяло".to_owned()),
    }
    drop(mounted);
    host.remove();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        // И день данных: образец копии приносит прошедшие дни пробного
        // периода, и устройство их помнит (задача 99) — следующим тестам
        // нужен свой пробный период.
        for name in [
            "kvartik.lang",
            "kvartik.backup_key",
            "kvartik.last_backup",
            "kvartik.trial_data",
        ] {
            let _ = storage.remove_item(name);
        }
    }
    // База с записями образца — тоже: по их моментам пробный период
    // следующих тестов кончился бы (задача 99).
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "восстановление: {wrong:#?}");
}

/// Выбрать образец копии 0.0.12 и нажать «Восстановить» с его паролем,
/// как человек.
async fn restore_sample_0_0_12(host: &HtmlElement, lang: Lang, wrong: &mut Vec<String>) {
    match backup_file(host).await {
        Some(input) => choose_file(
            &input,
            "kvartik-2026-10-12.json",
            include_str!("../../../core/tests/backups/v2/kvartik-2026-10-12.json"),
        ),
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    if !wait_for(host, t(lang, Key::BackupFilePassword)).await {
        wrong.push("копия не открылась".to_owned());
    }
    match field(host, t(lang, Key::BackupFilePassword), 0) {
        Some(password) => type_into(&password, "Պահուստ копия sample 0.0.12"),
        None => wrong.push("нет поля пароля копии".to_owned()),
    }
    match button(host, &[t(lang, Key::BackupRestore)]) {
        Some(restore) => restore.click(),
        None => wrong.push("нет кнопки «Восстановить»".to_owned()),
    }
}

/// Кнопка в карточке вопроса о копии другого ИП.
fn other_ie_button(host: &HtmlElement, lang: Lang, label: &str) -> Option<HtmlElement> {
    let notices = host.query_selector_all(".notice").ok()?;
    (0..notices.length())
        .filter_map(|at| notices.item(at))
        .map(|node| node.unchecked_into::<HtmlElement>())
        .find(|notice| {
            notice
                .text_content()
                .is_some_and(|text| text.contains(t(lang, Key::BackupOtherIe)))
        })
        .and_then(|notice| button(&notice, &[label]))
}

/// Записей профиля в базе программы — живых и удалённых.
async fn stored_profiles() -> Result<usize, StoreError> {
    let store = Store::open(|_| {}).await?;
    Ok(store.read()?.all::<Profile>().await?.len())
}

/// Копия другого ИП в программу с профилем молча не ложится (задача 38,
/// этап 1): окно называет обоих — имя и ՀՎՀՀ, — «Отмена» не пишет ничего,
/// а «Всё равно слить» сливает. В программе — «ИП Анна Акопян» с ՀՎՀՀ,
/// которого у образца 0.0.12 («ИП Арам Петросян») нет.
#[wasm_bindgen_test]
async fn a_backup_of_another_ie_asks_before_merging() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    // Копий на этом устройстве ещё не было: копия другого ИП, слитая по
    // ответу, копией данных программы не станет.
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.last_backup");
    }
    let mut data = ProfileData::default();
    data.name.ru = Line::new("ИП Анна Акопян").expect("годное имя");
    data.tin = Some(Tin::parse("99999990").expect("годный ՀՎՀՀ"));
    let anna = Profile::save(None, data, Timestamp::from_unix_millis(1_700_000_000_000))
        .expect("годный профиль")
        .expect("новый профиль");
    let store = Store::open(|_| {}).await.expect("база открыта");
    let mut writes = Writes::default();
    writes.insert(&anna);
    store
        .write()
        .expect("транзакция записи")
        .commit(writes)
        .await
        .expect("профиль сохранён");
    drop(store);
    let (host, mounted) = mount();
    let mut wrong = Vec::new();

    restore_sample_0_0_12(&host, lang, &mut wrong).await;
    if !wait_for(&host, t(lang, Key::BackupOtherIe)).await {
        wrong.push("о копии другого ИП не спросили".to_owned());
    }
    let tin = fill(t(lang, Key::TinShort), &["99999990"]);
    let ours = fill(
        t(lang, Key::BackupOtherIeOurs),
        &[&format!("ИП Анна Акопян, {tin}")],
    );
    let theirs = fill(t(lang, Key::BackupOtherIeTheirs), &["ИП Арам Петросян"]);
    for line in [&ours, &theirs] {
        if !wait_for(&host, line).await {
            wrong.push(format!("в вопросе нет «{line}»"));
        }
    }
    match other_ie_button(&host, lang, t(lang, Key::Cancel)) {
        Some(cancel) => cancel.click(),
        None => wrong.push("у вопроса нет «Отмены»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::BackupChooseFile)).await
        || host
            .text_content()
            .unwrap_or_default()
            .contains(t(lang, Key::BackupOtherIe))
    {
        wrong.push("после «Отмены» вопрос остался".to_owned());
    }
    if stored_profiles().await != Ok(1) {
        wrong.push(format!(
            "после «Отмены» профилей в базе {:?}, а не 1",
            stored_profiles().await
        ));
    }

    restore_sample_0_0_12(&host, lang, &mut wrong).await;
    if !wait_for(&host, t(lang, Key::BackupOtherIe)).await {
        wrong.push("второй раз о копии другого ИП не спросили".to_owned());
    }
    match other_ie_button(&host, lang, t(lang, Key::BackupOtherIeMerge)) {
        Some(merge) => merge.click(),
        None => wrong.push("у вопроса нет «Всё равно слить»".to_owned()),
    }
    let done = t(lang, Key::BackupRestored)
        .split("{}")
        .next()
        .unwrap_or_default();
    if !wait_for(&host, done).await {
        wrong.push("после «Всё равно слить» восстановление не завершилось".to_owned());
    }
    if stored_profiles().await != Ok(2) {
        wrong.push(format!(
            "после «Всё равно слить» профилей {:?}, а не 2",
            stored_profiles().await
        ));
    }
    if let Some(day) = Device::new().last_backup() {
        wrong.push(format!(
            "копия другого ИП стала днём последней копии: {day:?}"
        ));
    }
    drop(mounted);
    host.remove();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        // И день данных: образец копии приносит прошедшие дни пробного
        // периода, и устройство их помнит (задача 99) — следующим тестам
        // нужен свой пробный период.
        for name in [
            "kvartik.lang",
            "kvartik.backup_key",
            "kvartik.last_backup",
            "kvartik.trial_data",
        ] {
            let _ = storage.remove_item(name);
        }
    }
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "копия другого ИП: {wrong:#?}");
}

/// Профиль из базы программы — тот, что окно показывает.
async fn stored_profile() -> Result<Option<Profile>, StoreError> {
    let store = Store::open(|_| {}).await?;
    let profiles = store.read()?.all::<Profile>().await?;
    Ok(Profile::current(profiles))
}

/// Профиль сохраняется одной командой и читается обратно: ошибочный ՀՎՀՀ
/// не даёт сохранить и говорит об этом у поля, код, закрывающий налог
/// с оборота, и опечатка в номере счёта предупреждают сразу при вводе,
/// но сохранить не мешают, о пенсии спрашивают по году рождения,
/// а сохранённое лежит в базе и видно в окне после нового открытия.
#[wasm_bindgen_test]
async fn profile_is_saved_and_read_back() {
    // С пустой базы: профиль, оставленный другим тестом, принёс бы свои
    // строки списков.
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    let device = Device::new();
    device.set_ui_lang(lang);
    let (host, mounted) = mount_at("#/profile");
    let mut wrong = Vec::new();
    // Заголовок экрана профиля виден сразу, а кнопка — когда база прочитана.
    if !wait_for(&host, t(lang, Key::ProfileFill)).await {
        wrong.push("пустая база — а профиль не предлагают заполнить".to_owned());
    }
    match button(
        &host,
        &[t(lang, Key::ProfileFill), t(lang, Key::ProfileEdit)],
    ) {
        Some(open) => open.click(),
        None => wrong.push("нет кнопки профиля".to_owned()),
    }
    sleep(50).await;

    let name = format!("ИП Проба {}", js_sys::Date::now());
    match field(&host, t(lang, Key::ProfileNameRu), 0) {
        Some(input) => type_into(&input, &name),
        None => wrong.push("нет поля имени".to_owned()),
    }
    let tin = field(&host, t(lang, Key::ProfileTin), 0);
    if let Some(input) = &tin {
        type_into(input, "0005432");
    } else {
        wrong.push("нет поля ՀՎՀՀ".to_owned());
    }
    // Ровно один код в форме: строк могло остаться от прошлого прогона.
    let codes = (0..10)
        .filter_map(|nth| field(&host, t(lang, Key::ActivityCode), nth))
        .count();
    if codes == 0 {
        if let Some(add) = button(&host, &[t(lang, Key::ActivityAdd)]) {
            add.click();
        }
        sleep(50).await;
    }
    match field(&host, t(lang, Key::ActivityCode), 0) {
        // Раздел 70 — буква M: буква впереди читается, если она своя.
        Some(input) => type_into(&input, "M70.22.0"),
        None => wrong.push("нет поля кода".to_owned()),
    }
    sleep(50).await;
    let warning = t(lang, Key::ActivityExcluded)
        .split("{}")
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    if !host
        .text_content()
        .is_some_and(|text| text.contains(warning.trim()))
    {
        wrong.push("код 70.22.0 не предупредил до сохранения".to_owned());
    }
    // Опечатка в номере счёта — предупреждение сразу, а сохранить не мешает.
    if let Some(add) = button(&host, &[t(lang, Key::AccountAdd)]) {
        add.click();
    }
    sleep(50).await;
    let typo = t(lang, Key::AccountNumberTypo);
    match field(&host, t(lang, Key::AccountNumber), 0) {
        Some(input) => {
            type_into(&input, "1270 2748 2877");
            sleep(50).await;
            if host.text_content().is_some_and(|text| text.contains(typo)) {
                wrong.push("верный номер 127027482877 назван опечаткой".to_owned());
            }
            type_into(&input, "127027482878");
            sleep(50).await;
            if !host.text_content().is_some_and(|text| text.contains(typo)) {
                wrong.push("номер 127027482878 не предупредил до сохранения".to_owned());
            }
        }
        None => wrong.push("нет поля номера счёта".to_owned()),
    }
    // О накопительной пенсии спрашивают только родившихся до 1974 года —
    // по правилу файла правил на сегодня (`tax::annual`).
    let pension = t(lang, Key::PensionJoined);
    match field(&host, t(lang, Key::BirthYear), 0) {
        Some(input) => {
            type_into(&input, "1990");
            sleep(50).await;
            if host
                .text_content()
                .is_some_and(|text| text.contains(pension))
            {
                wrong.push("родившегося в 1990 году спрашивают о пенсии".to_owned());
            }
            type_into(&input, "1960");
            sleep(50).await;
            if !host
                .text_content()
                .is_some_and(|text| text.contains(pension))
            {
                wrong.push("родившегося в 1960 году не спрашивают о пенсии".to_owned());
            }
            type_into(&input, "");
        }
        None => wrong.push("нет поля года рождения".to_owned()),
    }
    // День регистрации ИП — полем даты; с его месяца годовые платежи
    // (задача 20).
    match field(&host, t(lang, Key::RegisteredDay), 0) {
        Some(input) => type_into(&input, "2022-05-12"),
        None => wrong.push("нет поля даты регистрации".to_owned()),
    }

    let save = button(&host, &[t(lang, Key::ProfileSave)]);
    if let Some(save) = &save {
        save.click();
    } else {
        wrong.push("нет кнопки «Сохранить»".to_owned());
    }
    sleep(100).await;
    let text = host.text_content().unwrap_or_default();
    if !text.contains(t(lang, Key::TinInvalid)) || !text.contains(t(lang, Key::ProfileFix)) {
        wrong.push("семь цифр ՀՎՀՀ сохранились без слова".to_owned());
    }
    if let Some(input) = &tin {
        type_into(input, "00054321");
    }
    if let Some(save) = &save {
        save.click();
    }
    if !wait_for(&host, t(lang, Key::ProfileSaved)).await {
        wrong.push("сохранение не подтвердилось".to_owned());
    }
    let text = host.text_content().unwrap_or_default();
    for shown in [name.as_str(), "00054321", "70.22.0"] {
        if !text.contains(shown) {
            wrong.push(format!("в итоге нет «{shown}»"));
        }
    }
    // Строка итога открывает форму — на своей группе полей.
    let row = host
        .query_selector_all("#profile button.entry")
        .ok()
        .and_then(|rows| {
            (0..rows.length())
                .filter_map(|at| rows.item(at))
                .map(JsCast::unchecked_into::<HtmlElement>)
                .find(|row| {
                    row.text_content()
                        .unwrap_or_default()
                        .contains(t(lang, Key::ProfileActivities))
                })
        });
    match row {
        Some(row) => row.click(),
        None => wrong.push("в итоге нет строки видов деятельности".to_owned()),
    }
    sleep(100).await;
    if host
        .query_selector("#profile-activities")
        .ok()
        .flatten()
        .is_none()
        || button(&host, &[t(lang, Key::ProfileSave)]).is_none()
    {
        wrong.push("строка итога не открыла форму".to_owned());
    }
    if button(&host, &[t(lang, Key::Cancel)]).is_none() {
        wrong.push("в форме нет «Отмены»".to_owned());
    }
    // Сохранить открытую снова форму: что сохранено раньше — день
    // регистрации тоже, — форма приносит обратно, а не стирает.
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("в открытой снова форме нет «Сохранить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSaved)).await {
        wrong.push("повторное сохранение не подтвердилось".to_owned());
    }

    match stored_profile().await {
        Ok(Some(profile)) => {
            let data = profile.data();
            if data.name.ru.as_str() != name
                || data.tin.as_ref().map(|tin| tin.as_str()) != Some("00054321")
                || data
                    .activities
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    != ["70.22.0"]
                || data
                    .accounts
                    .iter()
                    .map(|account| account.number().as_str())
                    .collect::<Vec<_>>()
                    != ["127027482878"]
                || data.person.registered.map(|day| day.iso()).as_deref() != Some("2022-05-12")
            {
                wrong.push(format!("в базе не то: {data:?}"));
            }
            if profile.meta().is_deleted() {
                wrong.push("профиль в базе удалён".to_owned());
            }
        }
        other => wrong.push(format!("в базе профиля нет: {other:?}")),
    }

    drop(mounted);
    host.remove();
    let (host, mounted) = mount_at("#/profile");
    if !wait_for(&host, &name).await {
        wrong.push("после нового открытия профиля не видно".to_owned());
    }
    drop(mounted);
    host.remove();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.lang");
    }
    assert!(wrong.is_empty(), "профиль: {wrong:#?}");
}

/// Профиль ՍՊԸ (задача 148, этап 1), положенный в базу копией или кодом
/// другого устройства, форма профиля окна не портит: сохранённая с правкой
/// телефона, она оставляет правовую форму (`ProfileData::keep_unshown`),
/// название и директора как были, а не делает ՍՊԸ ԱՁ без директора. С этапа
/// 5а директора правит сама форма, и имя его обязательно на трёх языках.
#[wasm_bindgen_test]
async fn an_llc_profile_keeps_its_form_through_the_profile_form() {
    use kvartik_core::model::profile::LegalForm;
    crate::store::delete_database(crate::store::DB_NAME).await;
    let line = |text: &str| Line::new(text).expect("в тесте — годный текст");
    let mut data = ProfileData {
        form: LegalForm::Llc,
        ..ProfileData::default()
    };
    data.name.hy = line("Օրինակ");
    data.name.ru = line("Пример");
    data.name.en = line("Example");
    data.tin = Some(Tin::parse("02345678").expect("в тесте — годный ՀՎՀՀ"));
    data.director.name.hy = line("Աննա Հակոբյան");
    data.director.name.ru = line("Анна Акопян");
    data.director.name.en = line("Anna Hakobyan");
    data.director.position.ru = line("Директор");
    let saved = Profile::save(None, data.clone(), crate::platform::clock::now())
        .expect("годный профиль")
        .expect("новый профиль");
    let mut writes = Writes::default();
    writes.insert(&saved);
    documents::commit(writes).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/profile");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::ProfileEdit)).await {
        wrong.push("экран профиля не открылся".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileEdit)]) {
        Some(open) => open.click(),
        None => wrong.push("нет «Изменить профиль»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSave)).await {
        wrong.push("форма профиля не открылась".to_owned());
    }
    match field(&host, t(lang, Key::ProfilePhone), 0) {
        Some(input) => type_into(&input, "+374 10 000000"),
        None => wrong.push("в форме нет поля телефона".to_owned()),
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("в форме нет «Сохранить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSaved)).await {
        wrong.push("сохранение не подтвердилось".to_owned());
    }
    match stored_profile().await {
        Ok(Some(profile))
            if profile.data().phone.as_str() == "+374 10 000000"
                && profile.data().form == LegalForm::Llc
                && profile.data().director == data.director
                && profile.data().name == data.name => {}
        other => wrong.push(format!("форма профиля переделала ՍՊԸ: {other:?}")),
    }
    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "профиль ՍՊԸ в форме окна: {wrong:#?}");
}

/// Названия живых клиентов в списке — по порядку.
fn client_names(host: &HtmlElement) -> Vec<String> {
    let Ok(names) = host.query_selector_all("ul.clients:not(.deleted) .client-name") else {
        return Vec::new();
    };
    (0..names.length())
        .filter_map(|at| names.item(at))
        .filter_map(|name| name.text_content())
        .collect()
}

/// Строка клиента `name` в списке `list` (CSS).
fn client_row(host: &HtmlElement, list: &str, name: &str) -> Option<HtmlElement> {
    let items = host.query_selector_all(&format!("{list} li")).ok()?;
    (0..items.length())
        .filter_map(|at| items.item(at))
        .map(|node| node.unchecked_into::<HtmlElement>())
        .find(|item| {
            item.query_selector(".client-name")
                .ok()
                .flatten()
                .and_then(|title| title.text_content())
                .as_deref()
                == Some(name)
        })
}

/// Кнопка `label` у клиента `name` в списке `list` (CSS).
fn row_button(host: &HtmlElement, list: &str, name: &str, label: &str) -> Option<HtmlElement> {
    button(&client_row(host, list, name)?, &[label])
}

/// Строка живого клиента `name` — кнопка, которая открывает его форму.
fn client_entry(host: &HtmlElement, name: &str) -> Option<HtmlElement> {
    client_row(host, "ul.clients:not(.deleted)", name)?
        .query_selector("button.entry")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into)
}

/// Клиенты: новый — по шагам; первый шаг не пускает дальше без названия
/// и с неверным ՀՎՀՀ, второй не сохраняет срок больше года, и форма
/// говорит об этом у поля; «назад» возвращает к первому шагу с введённым;
/// ՀՎՀՀ спрашивается только у армянской фирмы, а страна — только у фирмы
/// другой страны; сохранённое видно в списке и лежит в базе; поиск
/// находит по части названия без учёта «ё»; удалённый уходит из списка
/// и возвращается — из сообщения об удалении и из списка удалённых; после
/// нового открытия клиенты на месте.
#[wasm_bindgen_test]
async fn clients_are_added_found_deleted_and_restored() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/clients");
    let mut wrong = Vec::new();
    let press = |label: &str, wrong: &mut Vec<String>| match button(&host, &[label]) {
        Some(button) => button.click(),
        None => wrong.push(format!("нет кнопки «{label}»")),
    };
    if !wait_for(&host, t(lang, Key::ClientsAbout)).await {
        wrong.push("пустая база — а о клиентах ни слова".to_owned());
    }
    press(t(lang, Key::ClientAdd), &mut wrong);
    sleep(50).await;
    if shown_step(&host, "form.client") != Some(1) {
        wrong.push(format!(
            "новый клиент — не с первого шага: {:?}",
            shown_step(&host, "form.client")
        ));
    }
    press(t(lang, Key::ClientNextDefaults), &mut wrong);
    sleep(50).await;
    let text = host.text_content().unwrap_or_default();
    // Шаг ничего не сохраняет — и «не сохранено» не говорит.
    if !text.contains(t(lang, Key::ClientNameMissing))
        || !text.contains(t(lang, Key::StepFix))
        || text.contains(t(lang, Key::ProfileFix))
    {
        wrong.push("клиент без названия прошёл дальше без слова".to_owned());
    }
    if shown_step(&host, "form.client") != Some(1) {
        wrong.push("клиент без названия прошёл ко второму шагу".to_owned());
    }
    if field(&host, t(lang, Key::ProfileTin), 0).is_some()
        || select(&host, t(lang, Key::ClientCountry), 0).is_some()
    {
        wrong.push("ՀՎՀՀ или страна спрошены, когда не выбрано, где фирма".to_owned());
    }

    let name = "ООО Семён и партнёры";
    match field(&host, t(lang, Key::ClientName), 0) {
        Some(input) => type_into(&input, name),
        None => wrong.push("нет поля названия".to_owned()),
    }
    match choice_card(&host, 0) {
        Some(armenia) => armenia.click(),
        None => wrong.push("нет карточки «В Армении»".to_owned()),
    }
    sleep(50).await;
    // Выбор — настоящим переключателем: отмечен тот, что в нажатой карточке.
    if !checked_card(&host).is_some_and(|text| text.contains(t(lang, Key::ClientInArmenia))) {
        wrong.push(format!(
            "отмечена не «В Армении»: {:?}",
            checked_card(&host)
        ));
    }
    if select(&host, t(lang, Key::ClientCountry), 0).is_some() {
        wrong.push("у армянской фирмы спрошена страна".to_owned());
    }
    let tin = field(&host, t(lang, Key::ProfileTin), 0);
    match &tin {
        Some(input) => type_into(input, "0005432"),
        None => wrong.push("у армянской фирмы не спрошен ՀՎՀՀ".to_owned()),
    }
    press(t(lang, Key::ClientNextDefaults), &mut wrong);
    sleep(50).await;
    if !host
        .text_content()
        .unwrap_or_default()
        .contains(t(lang, Key::TinInvalid))
        || shown_step(&host, "form.client") != Some(1)
    {
        wrong.push("семь цифр ՀՎՀՀ прошли ко второму шагу без слова".to_owned());
    }
    if let Some(input) = &tin {
        type_into(input, "00054321");
    }
    press(t(lang, Key::ClientNextDefaults), &mut wrong);
    sleep(50).await;
    if shown_step(&host, "form.client") != Some(2) {
        wrong.push("верный первый шаг не пустил ко второму".to_owned());
    }
    // Фирма из Армении: на втором шаге драмы и армянский уже выбраны
    // (полный прогон 2026-11-10, п. 18), а сменить их можно ниже.
    let chosen = |label: Key| select(&host, t(lang, label), 0).map(|select| select.value());
    if (chosen(Key::ClientCurrency), chosen(Key::ClientLang))
        != (Some("AMD".to_owned()), Some("hy".to_owned()))
    {
        wrong.push(format!(
            "у армянской фирмы не выбраны драмы и армянский: {:?} {:?}",
            chosen(Key::ClientCurrency),
            chosen(Key::ClientLang)
        ));
    }
    // «Назад» — к первому шагу, и введённое на месте.
    match host
        .query_selector("form.client .wizard-head button.round")
        .ok()
        .flatten()
    {
        Some(back) => back.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("у формы клиента нет «назад»".to_owned()),
    }
    sleep(50).await;
    match field(&host, t(lang, Key::ClientName), 0) {
        Some(input) if shown_step(&host, "form.client") == Some(1) && input.value() == name => {}
        other => wrong.push(format!(
            "«назад» не вернул первый шаг с названием: шаг {:?}, {:?}",
            shown_step(&host, "form.client"),
            other.map(|input| input.value())
        )),
    }
    press(t(lang, Key::ClientNextDefaults), &mut wrong);
    sleep(50).await;
    match select(&host, t(lang, Key::ClientCurrency), 0) {
        Some(currencies) => pick(&currencies, "USD"),
        None => wrong.push("нет списка валют".to_owned()),
    }
    match select(&host, t(lang, Key::ClientLang), 0) {
        Some(langs) => pick(&langs, "en"),
        None => wrong.push("нет списка языков".to_owned()),
    }
    let days = field(&host, t(lang, Key::ClientPaymentDays), 0);
    match &days {
        Some(input) => type_into(input, "400"),
        None => wrong.push("нет поля срока оплаты".to_owned()),
    }
    press(t(lang, Key::ProfileSave), &mut wrong);
    sleep(50).await;
    let text = host.text_content().unwrap_or_default();
    let days_problem = t(lang, Key::PaymentDaysInvalid)
        .split("{}")
        .next()
        .unwrap_or_default();
    if !text.contains(days_problem) {
        wrong.push("срок 400 дней сохранился без слова".to_owned());
    }
    if let Some(input) = &days {
        type_into(input, "15");
    }
    press(t(lang, Key::ProfileSave), &mut wrong);
    if !wait_for(&host, t(lang, Key::ClientSaved)).await {
        wrong.push("сохранение не подтвердилось".to_owned());
    }
    let text = host.text_content().unwrap_or_default();
    for shown in [
        name.to_owned(),
        "Армения".to_owned(),
        fill(t(lang, Key::TinShort), &["00054321"]),
        "USD".to_owned(),
        "English".to_owned(),
        fill(t(lang, Key::ClientPaymentTerm), &["15\u{A0}дней"]),
    ] {
        if !text.contains(&shown) {
            wrong.push(format!("в списке нет «{shown}»"));
        }
    }

    press(t(lang, Key::ClientAdd), &mut wrong);
    sleep(50).await;
    if let Some(input) = field(&host, t(lang, Key::ClientName), 0) {
        type_into(&input, "Acme Inc.");
    }
    match choice_card(&host, 1) {
        Some(abroad) => abroad.click(),
        None => wrong.push("нет карточки «В другой стране»".to_owned()),
    }
    sleep(50).await;
    // Армения из списка стран — армянская фирма: отмечается «В Армении».
    if let Some(countries) = select(&host, t(lang, Key::ClientCountry), 0) {
        pick(&countries, "AM");
    }
    sleep(50).await;
    if !checked_card(&host).is_some_and(|text| text.contains(t(lang, Key::ClientInArmenia))) {
        wrong.push(format!(
            "Армения из списка не отметила «В Армении»: {:?}",
            checked_card(&host)
        ));
    }
    if let Some(abroad) = choice_card(&host, 1) {
        abroad.click();
    }
    sleep(50).await;
    match select(&host, t(lang, Key::ClientCountry), 0) {
        Some(countries) => pick(&countries, "US"),
        None => wrong.push("у фирмы другой страны не спрошена страна".to_owned()),
    }
    sleep(50).await;
    if field(&host, t(lang, Key::ProfileTin), 0).is_some() {
        wrong.push("у американской фирмы спрошен ՀՎՀՀ".to_owned());
    }
    match field(&host, t(lang, Key::ClientTaxId), 0) {
        Some(input) => type_into(&input, "EIN 12-3456789"),
        None => wrong.push("у американской фирмы не спрошен налоговый номер".to_owned()),
    }
    press(t(lang, Key::ClientNextDefaults), &mut wrong);
    sleep(50).await;
    press(t(lang, Key::ProfileSave), &mut wrong);
    if !wait_for(&host, "Acme Inc.").await {
        wrong.push("второй клиент не появился".to_owned());
    }
    if !wait_for(&host, &fill(t(lang, Key::TaxIdShort), &["EIN 12-3456789"])).await {
        wrong.push("налогового номера нет в списке".to_owned());
    }
    let both = vec!["Acme Inc.".to_owned(), name.to_owned()];
    if client_names(&host) != both {
        wrong.push(format!("порядок списка: {:?}", client_names(&host)));
    }

    let search = field(&host, t(lang, Key::ClientSearch), 0);
    for (query, expected) in [
        ("семен", vec![name.to_owned()]),
        ("zzz", Vec::new()),
        ("", both.clone()),
    ] {
        match &search {
            Some(input) => type_into(input, query),
            None => wrong.push("нет поиска".to_owned()),
        }
        sleep(50).await;
        if client_names(&host) != expected {
            wrong.push(format!("поиск «{query}»: {:?}", client_names(&host)));
        }
        let none = host
            .text_content()
            .unwrap_or_default()
            .contains(t(lang, Key::ClientsNotFound));
        if none != expected.is_empty() {
            wrong.push(format!("поиск «{query}»: «никого не нашлось» — {none}"));
        }
    }

    // Удаляют из формы клиента: строка списка открывает её.
    match client_entry(&host, "Acme Inc.") {
        Some(entry) => entry.click(),
        None => wrong.push("нет строки Acme Inc.".to_owned()),
    }
    sleep(50).await;
    press(t(lang, Key::ClientDelete), &mut wrong);
    if !wait_for(&host, &fill(t(lang, Key::ClientDeleted), &["Acme Inc."])).await {
        wrong.push("удаление не подтвердилось".to_owned());
    }
    if client_names(&host) != [name] {
        wrong.push(format!("удалённый в списке: {:?}", client_names(&host)));
    }
    press(t(lang, Key::ClientRestore), &mut wrong);
    if !wait_for(&host, &fill(t(lang, Key::ClientRestored), &["Acme Inc."])).await {
        wrong.push("восстановление из сообщения не подтвердилось".to_owned());
    }
    if client_names(&host) != both {
        wrong.push(format!("после восстановления: {:?}", client_names(&host)));
    }
    if let Some(entry) = client_entry(&host, "Acme Inc.") {
        entry.click();
    }
    sleep(50).await;
    press(t(lang, Key::ClientDelete), &mut wrong);
    let toggle = fill(t(lang, Key::ClientsDeleted), &["1"]);
    if !wait_for(&host, &toggle).await {
        wrong.push("нет кнопки удалённых".to_owned());
    }
    press(&toggle, &mut wrong);
    sleep(50).await;
    match row_button(
        &host,
        "ul.clients.deleted",
        "Acme Inc.",
        t(lang, Key::ClientRestore),
    ) {
        Some(restore) => restore.click(),
        None => wrong.push("удалённого нет в списке удалённых".to_owned()),
    }
    // Список меняется, когда запись легла на диск (`durability: "strict"`):
    // ждать слова о восстановлении, а не паузы — на диске CI 100 мс не
    // хватило (2026-10-15).
    if !wait_for(&host, &fill(t(lang, Key::ClientRestored), &["Acme Inc."])).await {
        wrong.push("восстановление из списка удалённых не подтвердилось".to_owned());
    }
    if client_names(&host) != both {
        wrong.push(format!(
            "после восстановления из списка: {:?}",
            client_names(&host)
        ));
    }

    match client_entry(&host, name) {
        Some(entry) => entry.click(),
        None => wrong.push(format!("нет строки «{name}»")),
    }
    sleep(50).await;
    match field(&host, t(lang, Key::ClientName), 0) {
        Some(input) if input.value() == name => {}
        other => wrong.push(format!(
            "форма правки без названия: {:?}",
            other.map(|i| i.value())
        )),
    }
    if let Some(input) = field(&host, t(lang, Key::ClientPaymentDays), 0) {
        type_into(&input, "30");
    }
    press(t(lang, Key::ProfileSave), &mut wrong);
    if !wait_for(
        &host,
        &fill(t(lang, Key::ClientPaymentTerm), &["30\u{A0}дней"]),
    )
    .await
    {
        wrong.push("правка не видна в списке".to_owned());
    }

    match stored_clients().await {
        Ok(clients) => {
            let alive: Vec<&Client> = clients.iter().filter(|c| !c.is_deleted()).collect();
            let semyon = alive.iter().find(|c| c.data().name.as_str() == name);
            match semyon.map(|c| c.data()) {
                Some(data)
                    if alive.len() == 2
                        && data.country == Some(Country::ARMENIA)
                        && data.tin.as_ref().map(|tin| tin.as_str()) == Some("00054321")
                        && data.currency == Some(Currency::Usd)
                        && data.lang == Some(Lang::En)
                        && data.payment_days == Some(30)
                        && data.tax_id.is_empty() => {}
                other => wrong.push(format!("в базе не то: живых {}, {other:?}", alive.len())),
            }
            let acme = alive.iter().find(|c| c.data().name.as_str() == "Acme Inc.");
            match acme.map(|c| (c.data().tin.is_none(), c.data().tax_id.as_str())) {
                Some((true, "EIN 12-3456789")) => {}
                other => wrong.push(format!("Acme в базе: {other:?}")),
            }
        }
        Err(error) => wrong.push(format!("клиенты не читаются: {error:?}")),
    }

    drop(mounted);
    host.remove();
    let (host, mounted) = mount_at("#/clients");
    if !wait_for(&host, name).await || !wait_for(&host, "Acme Inc.").await {
        wrong.push("после нового открытия клиентов не видно".to_owned());
    }
    drop(mounted);
    host.remove();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.lang");
    }
    assert!(wrong.is_empty(), "клиенты: {wrong:#?}");
}

/// Восстановление из копии меняет базу в обход разделов окна, и раздел
/// клиентов обязан перечитать её, как профиль: иначе после восстановления
/// на новом устройстве окно показывает пустой список. Копия — образец версии
/// 0.0.14: два живых клиента и один удалённый.
#[wasm_bindgen_test]
async fn restoring_a_backup_shows_its_clients() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/clients");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::ClientsAbout)).await {
        wrong.push("пустая база — а о клиентах ни слова".to_owned());
    }
    // Экран клиентов уже нарисован — восстановление идёт с экрана копии.
    match backup_file(&host).await {
        Some(input) => choose_file(
            &input,
            "kvartik-2026-10-13.json",
            include_str!("../../../core/tests/backups/v3/kvartik-2026-10-13.json"),
        ),
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::BackupFilePassword)).await {
        wrong.push("копия не открылась".to_owned());
    }
    match field(&host, t(lang, Key::BackupFilePassword), 0) {
        Some(password) => type_into(&password, "Պահուստ копия sample 0.0.14"),
        None => wrong.push("нет поля пароля копии".to_owned()),
    }
    match button(&host, &[t(lang, Key::BackupRestore)]) {
        Some(restore) => restore.click(),
        None => wrong.push("нет кнопки «Восстановить»".to_owned()),
    }
    let done = t(lang, Key::BackupRestored)
        .split("{}")
        .next()
        .unwrap_or_default();
    if !wait_for(&host, done).await {
        wrong.push("восстановление не завершилось".to_owned());
    }
    if !wait_for(&host, "Acme Inc.").await {
        wrong.push("после восстановления раздел клиентов не показал клиентов копии".to_owned());
    }
    let alive = vec!["Acme Inc.".to_owned(), "«Արարատ» ՍՊԸ".to_owned()];
    if client_names(&host) != alive {
        wrong.push(format!("живые клиенты копии: {:?}", client_names(&host)));
    }
    if !host
        .text_content()
        .is_some_and(|text| text.contains(&fill(t(lang, Key::ClientsDeleted), &["1"])))
    {
        wrong.push("удалённый клиент копии не в удалённых".to_owned());
    }
    drop(mounted);
    host.remove();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        // И день данных: образец копии приносит прошедшие дни пробного
        // периода, и устройство их помнит (задача 99) — следующим тестам
        // нужен свой пробный период.
        for name in [
            "kvartik.lang",
            "kvartik.backup_key",
            "kvartik.last_backup",
            "kvartik.trial_data",
        ] {
            let _ = storage.remove_item(name);
        }
    }
    // База с записями образца — тоже: по их моментам пробный период
    // следующих тестов кончился бы (задача 99).
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "восстановление клиентов: {wrong:#?}");
}

/// Клиенты из базы программы, включая удалённых.
async fn stored_clients() -> Result<Vec<Client>, StoreError> {
    let store = Store::open(|_| {}).await?;
    Ok(store.read()?.list::<Client>().await?.records)
}

/// Видна ли кнопка с подписью `label`.
fn shown_button(host: &HtmlElement, label: &str) -> bool {
    button(host, &[label]).is_some_and(|found| found.offset_width() > 0)
}

/// Сколько весят файлы книги в последней копии (задача 64): строка под днём
/// последней копии — мегабайты по правилам языка, вся копия, в скольких она
/// файлах, когда их больше одного (задача 117), и убранные из записей.
/// Предупреждения у тяжёлой копии больше нет: тупика у неё нет, она делится
/// на части. Без файлов строки нет.
#[wasm_bindgen_test]
async fn the_backup_screen_names_the_weight_of_ledger_files() {
    use kvartik_core::format::backup::Files;
    use kvartik_core::i18n;
    documents::fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let device = Device::new();
    let mut wrong = Vec::new();
    assert!(device.set_last_size(
        200 << 20,
        Files {
            bytes: 137 << 20,
            removed: 12 << 20
        },
        3
    ));
    let (host, mounted) = mount_at("#/backup");
    let mb = |n: i64| i18n::integer(lang, n);
    let words = fill(t(lang, Key::BackupFiles), &[&mb(137), &mb(200)]);
    if !wait_for(&host, &words).await {
        wrong.push(format!("нет «{words}»"));
    }
    let parts = fill(t(lang, Key::BackupFilesParts), &[&mb(3), "128"]);
    if !wait_for(&host, &parts).await {
        wrong.push(format!("нет «{parts}»"));
    }
    let removed = fill(t(lang, Key::BackupFilesRemoved), &[&mb(12)]);
    if !wait_for(&host, &removed).await {
        wrong.push(format!("нет «{removed}»"));
    }
    let warned = host
        .query_selector("p.backup-files")
        .ok()
        .flatten()
        .is_some_and(|line| line.class_list().contains("warning"));
    if warned {
        wrong.push("копия частями — предупреждением, а тупика нет".to_owned());
    }
    drop(mounted);
    host.remove();

    // Копия одним файлом — без слов о частях.
    assert!(device.set_last_size(
        100 << 20,
        Files {
            bytes: 37 << 20,
            removed: 0
        },
        1
    ));
    let (host, mounted) = mount_at("#/backup");
    let words = fill(t(lang, Key::BackupFiles), &[&mb(37), &mb(100)]);
    if !wait_for(&host, &words).await {
        wrong.push(format!("нет «{words}»"));
    }
    let said = host.text_content().unwrap_or_default();
    let parts_head = t(lang, Key::BackupFilesParts)
        .split("{}")
        .next()
        .unwrap_or_default();
    let removed_head = t(lang, Key::BackupFilesRemoved)
        .split("{}")
        .next()
        .unwrap_or_default();
    if said.contains(parts_head) || said.contains(removed_head) {
        wrong.push("у копии одним файлом без убранных — слова о частях или убранных".to_owned());
    }
    drop(mounted);
    host.remove();

    // Без файлов книги — ни слова о них.
    assert!(device.set_last_size(1 << 20, Files::default(), 1));
    let (host, mounted) = mount_at("#/backup");
    if !wait_for(&host, t(lang, Key::BackupChooseFile)).await {
        wrong.push("раздела копии нет".to_owned());
    }
    sleep(300).await;
    if host
        .query_selector("p.backup-files")
        .ok()
        .flatten()
        .is_some()
    {
        wrong.push("файлов в копии нет — а строка о них есть".to_owned());
    }
    drop(mounted);
    host.remove();
    device.forget_last_size();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "файлы книги на экране копии: {wrong:#?}");
}

/// Копия больше файла — частями (задача 117): у каждой части своя ссылка
/// с номером в имени файла и слова, что их несколько; отданная часть — ещё
/// не копия: день последней копии сдвигается, когда отданы все, и тогда же
/// запоминается, в скольких она файлах. Части ложатся по одной в пустую
/// программу: у первой — пароль и слова, какая это часть, следующая той же
/// копии — без пароля. После части окно называет, каких не хватает, — частью
/// и меткой файла, а не голым номером (задача 123), — а когда легли все,
/// говорит, что копия восстановлена целиком, и только тогда спрашивает, где
/// выпускать. Легшие части помнит устройство: и после ухода с экрана, и после
/// перезагрузки. Ключ прошлой части окно забывает, когда человек ушёл с экрана
/// копии и когда легли все части (ревью задачи 117): тогда пароль снова
/// спрашивается. Предел части тест ставит мелкий (`backup::PART_LIMIT`), чтобы
/// не собирать сотню мегабайт.
#[wasm_bindgen_test]
async fn a_backup_over_the_limit_is_saved_in_parts() {
    use crate::ui::backup::PART_LIMIT;
    use kvartik_core::i18n;
    documents::fresh_base_with_client().await;
    let mut writes = Writes::default();
    for name in ["Beispiel GmbH", "Example LLC"] {
        let data = ClientData {
            name: Line::new(name).expect("имя"),
            ..documents::acme()
        };
        writes.insert(&Client::create(data, crate::platform::clock::now()).expect("годный клиент"));
    }
    documents::commit(writes).await;
    let device = Device::new();
    for forget in ["last_backup", "backup_key", "last_size"] {
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            let _ = storage.remove_item(&format!("kvartik.{forget}"));
        }
    }
    let lang = Lang::Ru;
    device.set_ui_lang(lang);
    // Копия под другим паролем — для цепочки, где пароль её не подходит.
    let other = sealed_sheets(
        "другой пароль копии задачи 124",
        kvartik_core::format::backup::PART_PLAIN_BYTES,
    )
    .await
    .concat();
    // Каждая запись, кроме профиля, — своей частью: три клиента — три файла.
    PART_LIMIT.with(|limit| limit.set(1));
    let (host, mounted) = mount_at("#/backup");
    // Ссылки на файлы человек нажимает сам, а скачивать в тесте нечего:
    // у ссылок на файлы действие браузера снято, обработчик окна — нет.
    let prevent =
        wasm_bindgen::closure::Closure::<dyn Fn(web_sys::Event)>::new(|event: web_sys::Event| {
            let link = event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
                .and_then(|element| element.closest("a[download]").ok().flatten());
            if link.is_some() {
                event.prevent_default();
            }
        });
    host.add_event_listener_with_callback_and_bool("click", prevent.as_ref().unchecked_ref(), true)
        .expect("слушатель поставлен");
    let mut wrong = Vec::new();
    let password = "Пароль копии задачи 117 частями";
    let mut make = None;
    for _ in 0..100 {
        make = button(&host, &[t(lang, Key::BackupMake)]);
        if make.is_some() {
            break;
        }
        sleep(50).await;
    }
    match make {
        Some(make) => {
            for label in [Key::BackupNewPassword, Key::BackupRepeatPassword] {
                match field(&host, t(lang, label), 0) {
                    Some(input) => type_into(&input, password),
                    None => wrong.push(format!("нет поля {label:?}")),
                }
            }
            make.click();
        }
        None => wrong.push("нет «Сделать копию»".to_owned()),
    }
    let words = fill(t(lang, Key::BackupParts), &["128", "3"]);
    if !wait_for(&host, &words).await {
        let said = host.text_content().unwrap_or_default();
        let at = said.find(t(lang, Key::BackupHeadline)).unwrap_or(0);
        wrong.push(format!("нет «{words}»: {}", &said[at..]));
    }
    let links: Vec<HtmlElement> = host
        .query_selector_all("a[download]")
        .map(|found| {
            (0..found.length())
                .filter_map(|index| found.item(index))
                .filter_map(|node| node.dyn_into::<HtmlElement>().ok())
                .collect()
        })
        .unwrap_or_default();
    let names: Vec<String> = links
        .iter()
        .filter_map(|link| link.get_attribute("download"))
        .collect();
    let today = crate::platform::clock::today().expect("часы с датой");
    let expected: Vec<String> = (1..=3)
        .map(|n| format!("kvartik-{}-{n}of3.json", today.iso()))
        .collect();
    if names != expected {
        wrong.push(format!("файлы {names:?}, а не {expected:?}"));
    }
    // Готовая копия — вместо формы (задача 124): одна главная кнопка, а
    // менеджер паролей видит, что форма отправлена.
    if shown_button(&host, t(lang, Key::BackupMake)) {
        wrong.push("копия готова — а форма пароля на экране".to_owned());
    }
    if let Some(first) = links.first() {
        first.click();
        let handed = fill(t(lang, Key::BackupPartsHanded), &["1", "3"]);
        if !wait_for(&host, &handed).await {
            wrong.push(format!("нет «{handed}»"));
        }
        if device.last_backup().is_some() {
            wrong.push("отдана одна часть из трёх — а день копии сдвинулся".to_owned());
        }
        // Та же часть второй раз — по-прежнему одна.
        first.click();
        sleep(100).await;
        if device.last_backup().is_some() {
            wrong.push("одна часть дважды засчитана двумя".to_owned());
        }
    }
    for link in links.iter().skip(1) {
        link.click();
    }
    if !wait_for(&host, t(lang, Key::BackupPartsSaved)).await {
        wrong.push("отданы все части — а слов нет".to_owned());
    }
    if device.last_backup().is_none() {
        wrong.push("отданы все части — а копия не засчитана".to_owned());
    }
    match device.last_size() {
        Some((_, _, 3)) => {}
        other => wrong.push(format!("размер последней копии: {other:?}")),
    }

    // Части — обратно, по одной.
    let mut parts = Vec::new();
    for link in &links {
        let text = match link.get_attribute("href") {
            Some(url) => documents::blob_text(&url).await,
            None => None,
        };
        match text {
            Some(text) => parts.push(text),
            None => wrong.push("часть не читается по своей ссылке".to_owned()),
        }
    }
    // «Сделать копию заново» возвращает форму.
    match button(&host, &[t(lang, Key::BackupMakeAgain)]) {
        Some(again) => {
            again.click();
            let mut back = false;
            for _ in 0..100 {
                back = shown_button(&host, t(lang, Key::BackupMake));
                if back {
                    break;
                }
                sleep(20).await;
            }
            if !back {
                wrong.push("«Сделать копию заново» не вернула форму".to_owned());
            }
        }
        None => wrong.push("у готовой копии нет «Сделать копию заново»".to_owned()),
    }
    PART_LIMIT.with(|limit| limit.set(kvartik_core::format::backup::PART_PLAIN_BYTES));
    let _ = host.remove_event_listener_with_callback_and_bool(
        "click",
        prevent.as_ref().unchecked_ref(),
        true,
    );
    drop(mounted);
    host.remove();

    // Части ложатся в пустую программу (задача 123): так заводят второе
    // устройство, и где выпускать, окно спрашивает, только когда легли все, —
    // а легшие помнит устройство: и после ухода с экрана, и после перезагрузки.
    let forget = |names: &[&str]| {
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            for name in names {
                let _ = storage.remove_item(&format!("kvartik.{name}"));
            }
        }
    };
    crate::store::delete_database(crate::store::DB_NAME).await;
    forget(&["parts_laid"]);
    let n = |number: u16| i18n::integer(lang, i64::from(number));
    let asked = |number: u16| fill(t(lang, Key::BackupFilePart), &[&n(number), &n(3)]);
    let mark = |number: u16| {
        fill(
            t(lang, Key::BackupPartMark),
            &[&kvartik_core::format::backup::part_mark(number, 3)],
        )
    };
    let left_one = |number: u16| {
        fill(
            t(lang, Key::BackupPartsLeftOne),
            &[&n(number), &mark(number)],
        )
    };
    let left = |numbers: &[u16]| {
        let marks: Vec<String> = numbers.iter().map(|&number| mark(number)).collect();
        fill(
            t(lang, Key::BackupPartsLeft),
            &[&n(numbers.len() as u16), &n(3), &marks.join(", ")],
        )
    };
    let all = fill(t(lang, Key::BackupPartsAll), &[&n(3), &n(3)]);
    // Итог части — со словом «часть», а не «Готово»: его человек принимал
    // за всю копию.
    let part_done = |number: u16| {
        let words = fill(t(lang, Key::BackupPartRestored), &[&n(number), &n(3)]);
        words.split("{}").next().unwrap_or_default().to_owned()
    };
    let ask = t(lang, Key::BackupIssuerAsk);
    // Положить часть `number`; `typed` — её спросят паролем. Поле выбора
    // файла окно рисует заново после каждого восстановления — брать новое.
    let lay = async |host: &HtmlElement, number: u16, typed: bool, wrong: &mut Vec<String>| {
        let at = usize::from(number) - 1;
        let Some(text) = parts.get(at) else {
            return;
        };
        let Some(input) = backup_file(host).await else {
            wrong.push("нет поля выбора копии".to_owned());
            return;
        };
        choose_file(&input, &expected[at], text);
        if !typed {
            return;
        }
        if !wait_for(host, &asked(number)).await {
            wrong.push(format!(
                "у части {number} не спросили пароль со словами о части"
            ));
            return;
        }
        match field(host, t(lang, Key::BackupFilePassword), 0) {
            Some(input) => type_into(&input, password),
            None => wrong.push("нет поля пароля копии".to_owned()),
        }
        match button(host, &[t(lang, Key::BackupRestore)]) {
            Some(restore) => restore.click(),
            None => wrong.push("нет «Восстановить»".to_owned()),
        }
    };
    // После части — слова `words`; `asks` — и вопрос, где выпускать.
    let said =
        async |host: &HtmlElement, words: &str, asks: bool, what: &str, wrong: &mut Vec<String>| {
            if !wait_for(host, words).await {
                let text = host.text_content().unwrap_or_default();
                let at = text.find(t(lang, Key::BackupHeadline)).unwrap_or(0);
                wrong.push(format!("{what}: нет «{words}» в «{}»", &text[at..]));
                return;
            }
            if host.text_content().unwrap_or_default().contains(ask) != asks {
                wrong.push(format!(
                    "{what}: вопрос, где выпускать, {}",
                    if asks {
                        "не задан"
                    } else {
                        "задан, а спрашивать не о чем"
                    }
                ));
            }
        };
    let (host, mounted) = mount_at("#/backup");
    // Вторая часть первой: «Готово» нет, остальные названы частью и файлом.
    lay(&host, 3, true, &mut wrong).await;
    said(&host, &left(&[1, 2]), false, "часть 3 первой", &mut wrong).await;
    if !host
        .text_content()
        .unwrap_or_default()
        .contains(&part_done(3))
    {
        wrong.push(format!("после части 3 нет «{}»", part_done(3)));
    }
    // Следующая той же копии — без пароля.
    lay(&host, 1, false, &mut wrong).await;
    said(
        &host,
        &left_one(2),
        false,
        "часть 1 ключом части 3",
        &mut wrong,
    )
    .await;
    // Ушли с экрана копии — ключ забыт, а легшие части — нет.
    visit(&host, &[]).await;
    lay(&host, 2, true, &mut wrong).await;
    said(
        &host,
        &all,
        true,
        "часть 2 после ухода с экрана",
        &mut wrong,
    )
    .await;
    // Легли все — ключ забыт, и та же часть снова спрашивает пароль, а где
    // выпускать — нет: ответ уже был, и «Выпускать здесь» включило бы выпуск
    // у всех ИП (ревью задачи 123).
    lay(&host, 1, true, &mut wrong).await;
    said(&host, &all, false, "часть 1 после всех", &mut wrong).await;
    drop(mounted);
    host.remove();

    // То же с перезагрузкой между частями: пустой программа была до первой.
    // Базу стёрли, а запись устройства о целой копии осталась (Правило 6):
    // в пустую программу прежних частей не ложилось, и счёт — заново.
    crate::store::delete_database(crate::store::DB_NAME).await;
    let (host, mounted) = mount_at("#/backup");
    lay(&host, 2, true, &mut wrong).await;
    said(&host, &left(&[1, 3]), false, "часть 2 первой", &mut wrong).await;
    drop(mounted);
    host.remove();
    let (host, mounted) = mount_at("#/backup");
    lay(&host, 1, true, &mut wrong).await;
    said(
        &host,
        &left_one(3),
        false,
        "часть 1 после перезагрузки",
        &mut wrong,
    )
    .await;
    drop(mounted);
    host.remove();
    let (host, mounted) = mount_at("#/backup");
    lay(&host, 3, true, &mut wrong).await;
    said(
        &host,
        &all,
        true,
        "часть 3 после второй перезагрузки",
        &mut wrong,
    )
    .await;
    drop(mounted);
    host.remove();

    // Все части разом (задача 124): одним выбором и не по порядку — цепочка
    // кладёт их по номеру (`backup::chain_order`, 0.0.200), пароль спрошен
    // один раз, у части 1, остальные легли ключом первой. Четвёртый файл —
    // та же часть 1 ещё раз, под именем без метки части, и цепочка его не
    // двигает: копия уже целая, ключ прошлой части забыт, а пароль, введённый
    // в цепочке, подходит — второй раз его не спрашивают (задача 124, A2).
    // Где выпускать — спрошено в итоге, хотя целой копию сделал третий файл,
    // а не последний.
    // Спрошен ли пароль файла — есть ли его поле: слова «Файл 4 из 4.» видно
    // и на шаге «Восстанавливаем…», до формы (CLAUDE.md, «браузерный тест
    // ждёт состояния»).
    let password_asked = async |host: &HtmlElement| {
        for _ in 0..100 {
            if field(host, t(lang, Key::BackupFilePassword), 0).is_some() {
                return true;
            }
            sleep(50).await;
        }
        false
    };
    let enter = |host: &HtmlElement, wrong: &mut Vec<String>| {
        match field(host, t(lang, Key::BackupFilePassword), 0) {
            Some(input) => type_into(&input, password),
            None => wrong.push("нет поля пароля копии".to_owned()),
        }
        match button(host, &[t(lang, Key::BackupRestore)]) {
            Some(restore) => restore.click(),
            None => wrong.push("нет «Восстановить»".to_owned()),
        }
    };
    let files = |order: &[usize]| -> Vec<(String, String)> {
        order
            .iter()
            .filter_map(|&at| Some((expected.get(at)?.clone(), parts.get(at)?.clone())))
            .collect()
    };
    crate::store::delete_database(crate::store::DB_NAME).await;
    forget(&["parts_laid"]);
    let (host, mounted) = mount_at("#/backup");
    match backup_file(&host).await {
        Some(input) => {
            let chosen = files(&[1, 2, 0, 0]);
            let mut chosen: Vec<(&str, &str)> = chosen
                .iter()
                .map(|(name, text)| (name.as_str(), text.as_str()))
                .collect();
            if let Some(again) = chosen.last_mut() {
                again.0 = "kvartik-ещё-раз.json";
            }
            choose_files(&input, &chosen);
            if !wait_for(&host, &asked(1)).await {
                wrong.push("у выбранных разом не спросили пароль первой".to_owned());
            }
            enter(&host, &mut wrong);
            said(&host, &all, true, "все части разом", &mut wrong).await;
            if field(&host, t(lang, Key::BackupFilePassword), 0).is_some() {
                wrong.push("пароль цепочки не подошёл четвёртому файлу — спрошен снова".to_owned());
            }
        }
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    drop(mounted);
    host.remove();

    // Те же три и четвёртый файл под другим паролем: пароль цепочки к нему
    // не подошёл, и его спрошено — со словами, какой это из выбранных
    // файлов, без «не тот пароль»; «Отмена» (ревью задачи 124): что легло до
    // неё, и вопрос, где выпускать, остаются на экране — повтор у целой копии
    // его уже не задал бы.
    crate::store::delete_database(crate::store::DB_NAME).await;
    forget(&["parts_laid"]);
    let (host, mounted) = mount_at("#/backup");
    match backup_file(&host).await {
        Some(input) => {
            let chosen = files(&[1, 2, 0]);
            let mut chosen: Vec<(&str, &str)> = chosen
                .iter()
                .map(|(name, text)| (name.as_str(), text.as_str()))
                .collect();
            chosen.push(("kvartik-other.json", other.as_str()));
            choose_files(&input, &chosen);
            if wait_for(&host, &asked(1)).await {
                enter(&host, &mut wrong);
            }
            let fourth = fill(t(lang, Key::BackupChainAt), &[&n(4), &n(4)]);
            if !wait_for(&host, &fourth).await || !password_asked(&host).await {
                wrong.push("отмена: нет пароля четвёртого файла".to_owned());
            }
            if section_text(&host, "backup").contains(t(lang, Key::BackupWrongFilePassword)) {
                wrong.push("пароль цепочки, пробованный сам, назван «не тем»".to_owned());
            }
            match button(&host, &[t(lang, Key::Cancel)]) {
                Some(cancel) => cancel.click(),
                None => wrong.push("отмена: у пароля нет «Отмены»".to_owned()),
            }
            said(&host, &all, true, "отмена посреди цепочки", &mut wrong).await;
            // Итог — по видам (задача 124, п. 21): три клиента и профиль
            // легли, а профиль в двух следующих частях уже был. Слова — из
            // ключей таблицы строк, а не функцией окна, которую тест проверяет.
            let kinds = format!(
                "{} {}",
                fill(
                    t(lang, Key::BackupRestored),
                    &[&format!(
                        "{}, {}",
                        fill(t(lang, Key::TallyClients), &["3"]),
                        fill(t(lang, Key::TallyOther), &["1"])
                    )],
                ),
                fill(t(lang, Key::BackupRestoredSame), &["2"]),
            );
            if !wait_for(&host, &kinds).await {
                wrong.push(format!(
                    "итог цепочки не по видам: нет «{kinds}» в «{}»",
                    section_text(&host, "backup")
                ));
            }
        }
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    drop(mounted);
    host.remove();

    // Битый файл посреди цепочки (ревью задачи 124): назван, следующие не
    // тронуты, а что легло до него — с частями, которые остались. Часть 3 —
    // под именем без метки части: иначе цепочка поставила бы её рядом
    // с частью 2, до битого файла.
    crate::store::delete_database(crate::store::DB_NAME).await;
    forget(&["parts_laid"]);
    let (host, mounted) = mount_at("#/backup");
    match backup_file(&host).await {
        Some(input) => {
            let good = files(&[1, 2]);
            let chosen = [
                (good[0].0.as_str(), good[0].1.as_str()),
                ("broken.json", "{}"),
                ("kvartik-часть-три.json", good[1].1.as_str()),
            ];
            choose_files(&input, &chosen);
            if wait_for(&host, &asked(2)).await {
                enter(&host, &mut wrong);
            }
            let failed = fill(t(lang, Key::BackupChainFailed), &["broken.json"]);
            let remain = left(&[1, 3]);
            for words in [
                failed.as_str(),
                t(lang, Key::BackupChainRest),
                remain.as_str(),
            ] {
                if !wait_for(&host, words).await {
                    wrong.push(format!(
                        "битый файл: нет «{words}» в «{}»",
                        section_text(&host, "backup")
                    ));
                }
            }
        }
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    drop(mounted);
    host.remove();

    // Брошенные на экран копии (задача 124, компьютер): окно берёт их само,
    // а браузер файла не открывает.
    crate::store::delete_database(crate::store::DB_NAME).await;
    forget(&["parts_laid"]);
    let (host, mounted) = mount_at("#/backup");
    if backup_file(&host).await.is_none() {
        wrong.push("нет поля выбора копии перед броском".to_owned());
    }
    let transfer = web_sys::DataTransfer::new().expect("DataTransfer есть");
    for (name, text) in files(&[2, 0, 1]) {
        let file = web_sys::File::new_with_str_sequence(&js_sys::Array::of1(&text.into()), &name)
            .expect("файл собран");
        transfer.items().add_with_file(&file).expect("файл положен");
    }
    let init = web_sys::EventInit::new();
    init.set_cancelable(true);
    let thrown =
        web_sys::Event::new_with_event_init_dict("drop", &init).expect("событие создаётся");
    js_sys::Reflect::set(&thrown, &"dataTransfer".into(), &transfer)
        .expect("файлы положены в событие");
    web_sys::window()
        .expect("окно есть")
        .dispatch_event(&thrown)
        .expect("событие отправлено");
    if !thrown.default_prevented() {
        wrong.push("брошенные файлы браузер открыл бы сам".to_owned());
    }
    // Брошены 3, 1, 2 — ложатся по номеру, пароль спрошен у части 1.
    if wait_for(&host, &asked(1)).await {
        enter(&host, &mut wrong);
        said(&host, &all, true, "брошенные на экран", &mut wrong).await;
    } else {
        wrong.push(format!(
            "брошенные файлы не взяты: «{}»",
            section_text(&host, "backup")
        ));
    }
    drop(mounted);
    host.remove();
    forget(&[
        "last_backup",
        "backup_key",
        "last_size",
        "parts_laid",
        "trial_data",
    ]);
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "копия частями: {wrong:#?}");
}

/// Восстановление не путается с новой копией (полный прогон 2026-11-10,
/// п. 12): в пустой базе на экране копии — только восстановление, без
/// «Сделать копию»; с данными она есть, а пока выбран файл копии и спрошен
/// его пароль — снова нет: два набора паролей подряд путали пароль копии
/// с паролем копий. «Отмена» её возвращает.
#[wasm_bindgen_test]
async fn a_chosen_backup_hides_making_one() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let make = t(lang, Key::BackupMake);
    let mut wrong = Vec::new();

    let (host, mounted) = mount_at("#/backup");
    if !wait_for(&host, t(lang, Key::BackupChooseFile)).await {
        wrong.push("раздела копии нет".to_owned());
    }
    sleep(300).await;
    if shown_button(&host, make) {
        wrong.push("в пустой базе — «Сделать копию»".to_owned());
    }
    // И путь без файла (задача 124): новое устройство заводят и кодом.
    let instead = host
        .query_selector("#backup a.sync-instead")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into::<HtmlElement>);
    match instead {
        Some(link)
            if link.offset_width() > 0
                && link.get_attribute("href").as_deref() == Some(Screen::Sync.href().as_str()) => {}
        Some(link) => wrong.push(format!(
            "ссылка на «Другое устройство»: видна {}, {:?}",
            link.offset_width() > 0,
            link.get_attribute("href")
        )),
        None => wrong.push("в пустой базе нет ссылки на «Другое устройство»".to_owned()),
    }
    drop(mounted);
    host.remove();

    documents::fresh_base_with_client().await;
    let (host, mounted) = mount_at("#/backup");
    for _ in 0..100 {
        if shown_button(&host, make) {
            break;
        }
        sleep(50).await;
    }
    if !shown_button(&host, make) {
        wrong.push("с данными нет «Сделать копию»".to_owned());
    }
    if host
        .query_selector("#backup a.sync-instead")
        .ok()
        .flatten()
        .is_some()
    {
        wrong.push("с данными — ссылка «Новое устройство?»".to_owned());
    }
    let input: Option<HtmlInputElement> = host
        .query_selector(r#"input[type="file"][accept=".json,application/json"]"#)
        .ok()
        .flatten()
        .map(JsCast::unchecked_into);
    match &input {
        Some(input) => choose_file(
            input,
            "kvartik-2026-10-12.json",
            include_str!("../../../core/tests/backups/v2/kvartik-2026-10-12.json"),
        ),
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::BackupRestore)).await {
        wrong.push("копия не открылась".to_owned());
    }
    sleep(100).await;
    if shown_button(&host, make) {
        wrong.push("пока выбран файл копии — «Сделать копию»".to_owned());
    }
    // Видимый текст: спрятанная форма остаётся в разметке.
    if host.inner_text().contains(t(lang, Key::BackupNewPassword)) {
        wrong.push("пока выбран файл копии — «Придумайте пароль копий»".to_owned());
    }
    // Пароль файла — с логином для менеджера паролей (задача 124). Форма —
    // та, где поле пароля копии: у «Сделать копию» логин свой.
    let restore_form = async |host: &HtmlElement| {
        for _ in 0..100 {
            if let Some(form) = field(host, t(lang, Key::BackupFilePassword), 0)
                .and_then(|input| input.closest("form").ok().flatten())
            {
                return Some(form);
            }
            sleep(50).await;
        }
        None
    };
    let login = r#"input[autocomplete="username"][hidden]"#;
    match restore_form(&host).await {
        Some(form) if form.query_selector(login).ok().flatten().is_some() => {}
        Some(_) => wrong.push("у пароля копии нет логина для менеджера паролей".to_owned()),
        None => wrong.push("нет формы пароля копии".to_owned()),
    }
    match button(&host, &[t(lang, Key::Cancel)]) {
        Some(cancel) => cancel.click(),
        None => wrong.push("нет «Отмены» у пароля копии".to_owned()),
    }
    // А у копии для клиента — без него (ревью задачи 124): её пароль разовый,
    // и менеджер предложил бы записать его поверх пароля копий.
    sleep(100).await;
    match backup_file(&host).await {
        Some(input) => {
            choose_file(
                &input,
                "kvartik-07654321-2026-10-12 (1).json",
                include_str!("../../../core/tests/backups/v2/kvartik-2026-10-12.json"),
            );
            match restore_form(&host).await {
                Some(form) if form.query_selector(login).ok().flatten().is_some() => {
                    wrong.push(
                        "у пароля копии для клиента — логин для менеджера паролей".to_owned(),
                    );
                }
                Some(_) => {}
                None => wrong.push("копия для клиента не открылась".to_owned()),
            }
            match button(&host, &[t(lang, Key::Cancel)]) {
                Some(cancel) => cancel.click(),
                None => wrong.push("нет «Отмены» у пароля копии для клиента".to_owned()),
            }
        }
        None => wrong.push("нет поля выбора копии после «Отмены»".to_owned()),
    }
    sleep(200).await;
    if !shown_button(&host, make) {
        wrong.push("после «Отмены» «Сделать копию» не вернулась".to_owned());
    }
    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "восстановление и новая копия: {wrong:#?}");
}

/// Номер клиента в его строке — отдельным элементом `.tax-number`, который
/// стили не переносят (полный прогон 2026-11-10, п. 19): налоговый номер
/// «12-3456789» на телефоне рвался после дефиса. Подпись — рядом, по шаблону
/// языка.
#[wasm_bindgen_test]
async fn a_client_number_is_kept_whole() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let mut data = documents::acme();
    data.tax_id = documents::line("12-3456789");
    let client = Client::create(data, crate::platform::clock::now()).expect("годный клиент");
    let mut writes = Writes::default();
    writes.insert(&client);
    documents::commit(writes).await;
    let (host, mounted) = mount_at("#/clients");
    let mut wrong = Vec::new();
    if !wait_for(&host, "Acme Inc.").await {
        wrong.push("клиента нет в списке".to_owned());
    }
    match host.query_selector("#clients .tax-number").ok().flatten() {
        Some(number) if number.text_content().as_deref() == Some("12-3456789") => {
            let fact = number
                .parent_element()
                .and_then(|fact| fact.text_content())
                .unwrap_or_default();
            if fact != fill(t(lang, Key::TaxIdShort), &["12-3456789"]) {
                wrong.push(format!("сведение о номере: «{fact}»"));
            }
        }
        other => wrong.push(format!(
            "номер не отдельным элементом: {:?}",
            other.and_then(|e| e.text_content())
        )),
    }
    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "номер клиента: {wrong:#?}");
}

/// «К содержимому» (полный прогон 2026-11-10, п. 23): первая нажимаемая
/// ссылка окна — раньше десяти пунктов меню; нажатая, она ставит фокус на
/// заголовок открытого экрана, а адрес — экран — не меняет.
#[wasm_bindgen_test]
async fn the_skip_link_leads_past_the_menu() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/clients");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::ClientsAbout)).await {
        wrong.push("экран клиентов не открылся".to_owned());
    }
    match host
        .query_selector(".app a[href], .app button")
        .ok()
        .flatten()
    {
        Some(first)
            if first.text_content().as_deref().map(str::trim)
                == Some(t(lang, Key::SkipToContent)) =>
        {
            first.unchecked_into::<HtmlElement>().click();
        }
        other => wrong.push(format!(
            "первое нажимаемое — не «К содержимому»: {:?}",
            other.and_then(|element| element.text_content())
        )),
    }
    let mut focused = false;
    for _ in 0..40 {
        focused = document().active_element().is_some_and(|element| {
            element.tag_name() == "H1" && element.closest("#clients").ok().flatten().is_some()
        });
        if focused {
            break;
        }
        sleep(50).await;
    }
    if !focused {
        wrong.push("фокус не на заголовке экрана клиентов".to_owned());
    }
    if crate::platform::hash() != "#/clients" {
        wrong.push(format!("адрес сменился: {}", crate::platform::hash()));
    }
    drop(mounted);
    host.remove();
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "«К содержимому»: {wrong:#?}");
}

/// Копия базы программы, как её пишет автокопия, — тексты файлов: одним или
/// частями по `limit` открытого текста.
async fn sealed_sheets(password: &str, limit: usize) -> Vec<String> {
    use crate::platform::crypto;
    use kvartik_core::format::backup::{Header, KDF_ITERATIONS, KINDS, SALT_BYTES};
    let store = crate::store::Store::open(|_| {})
        .await
        .expect("база открыта");
    let salt = crypto::random(SALT_BYTES).expect("соль");
    let key = crypto::derive(&crypto::normalize(password), &salt, KDF_ITERATIONS)
        .await
        .expect("ключ");
    let header = Header::new(env!("CARGO_PKG_VERSION"), crate::platform::clock::now());
    let sealing = crate::store::backup::Sealing {
        header: &header,
        key: &key,
        salt: &salt,
        iterations: KDF_ITERATIONS,
        limit,
    };
    let made = crate::store::backup::probe::make(&store, KINDS, &sealing).await;
    made.map(|made| made.sheets.into_iter().map(|sheet| sheet.text).collect())
        .unwrap_or_default()
}

/// База программы с нуля: профиль и клиенты `clients`.
async fn seed_clients(profile: &Profile, clients: &[&Client]) {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let mut writes = Writes::default();
    writes.insert(profile);
    for client in clients {
        writes.insert(*client);
    }
    documents::commit(writes).await;
}

/// Положить поделённое в кэш, как его кладёт `sw.js` (задача 124, часть D),
/// и метку — в адрес: `entries` — адрес в кэше и текст. Имя кэша и адреса —
/// буквами, а не постоянными окна: они договор с `sw.js`, и постоянная,
/// сменённая в окне, иначе сменилась бы и здесь (ревью 0.0.199).
pub(super) async fn share_in(mark: &str, entries: &[(&str, &str)]) {
    let put = js_sys::Function::new_with_args(
        "name, entries",
        "return caches.open(name).then((cache) => Promise.all(entries.map(([key, text]) => cache.put(key, new Response(text)))));",
    );
    let list = js_sys::Array::new();
    for (key, text) in entries {
        list.push(&js_sys::Array::of2(&(*key).into(), &(*text).into()));
    }
    let done = put
        .call2(&wasm_bindgen::JsValue::NULL, &"kvartik.share".into(), &list)
        .expect("кэш");
    let _ = js_sys::Promise::from(done).await;
    if let Some(window) = web_sys::window() {
        let path = window.location().pathname().unwrap_or_default();
        let _ = window.history().expect("история").replace_state_with_url(
            &wasm_bindgen::JsValue::NULL,
            "",
            Some(&format!("{path}?share={mark}")),
        );
    }
}

/// Осталось ли что-то в кэше поделённого и метка в адресе.
pub(super) async fn share_left() -> (bool, bool) {
    let has = js_sys::Function::new_with_args("name", "return caches.has(name);");
    let left = match has.call1(&wasm_bindgen::JsValue::NULL, &"kvartik.share".into()) {
        Ok(promise) => js_sys::Promise::from(promise)
            .await
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(true),
        Err(_) => true,
    };
    let marked = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|search| search.contains("share="));
    (left, marked)
}

/// «Поделиться → Kvartik» на Android (задача 124, часть D): файл копии,
/// поделённый из мессенджера, `sw.js` кладёт в свой кэш и открывает экран
/// копии с меткой в адресе; окно берёт файл в цепочку восстановления — спрошен
/// пароль, копия легла, — а кэш и метку стирает. Файл лежит по адресу
/// прежнего `sw.js` (0.0.196–0.0.198): окно читает и его (ревью 0.0.199).
#[wasm_bindgen_test]
async fn a_backup_shared_from_a_messenger_is_restored() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item("kvartik.backup_key");
    }
    let mut wrong = Vec::new();
    let sample = include_str!("../../../core/tests/backups/v2/kvartik-2026-10-12.json");
    // Адреса прежнего `sw.js` (0.0.196–0.0.198), без номера: окно 0.0.199
    // читает и их — поделённое могло дождаться окна новой версии (ревью
    // 0.0.199).
    share_in(
        "file",
        &[
            ("shared-file", sample),
            ("shared-name", "kvartik-2026-10-12.json"),
        ],
    )
    .await;
    let (host, mounted) = mount_at("#/backup");
    if !wait_for(&host, t(lang, Key::BackupFilePassword)).await {
        wrong.push(format!(
            "поделённая копия не открыта: «{}»",
            section_text(&host, "backup")
        ));
    }
    match field(&host, t(lang, Key::BackupFilePassword), 0) {
        Some(password) => type_into(&password, "Պահուստ копия sample 0.0.12"),
        None => wrong.push("нет поля пароля копии".to_owned()),
    }
    match button(&host, &[t(lang, Key::BackupRestore)]) {
        Some(restore) => restore.click(),
        None => wrong.push("нет «Восстановить»".to_owned()),
    }
    let done = t(lang, Key::BackupRestored)
        .split("{}")
        .next()
        .unwrap_or_default();
    if !wait_for(&host, done).await {
        wrong.push(format!(
            "поделённая копия не легла: «{}»",
            section_text(&host, "backup")
        ));
    }
    let (left, marked) = share_left().await;
    if left || marked {
        wrong.push(format!("поделённое не стёрто: кэш {left}, метка {marked}"));
    }
    drop(mounted);
    host.remove();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        for name in [
            "kvartik.lang",
            "kvartik.backup_key",
            "kvartik.last_backup",
            "kvartik.trial_data",
        ] {
            let _ = storage.remove_item(name);
        }
    }
    crate::store::delete_database(crate::store::DB_NAME).await;
    crate::platform::set_hash("");
    assert!(wrong.is_empty(), "поделённая копия: {wrong:#?}");
}

/// Части одной копии, поделённые из мессенджера разом (доделка задачи 124,
/// 0.0.199): `sw.js` кладёт в кэш поделённого все файлы, и окно берёт их все
/// одной цепочкой — пароль спрошен один раз, вторая часть легла ключом первой,
/// и копия восстановлена целиком, а кэш и метка стёрты. До 0.0.199 окно
/// брало только первый файл, и вторая часть пропадала молча.
#[wasm_bindgen_test]
async fn the_parts_of_a_backup_shared_at_once_land_as_one_chain() {
    use kvartik_core::i18n;
    let lang = Lang::Ru;
    let password = "Пароль копий задачи 124 для частей из мессенджера";
    let forget = || {
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            for name in [
                "lang",
                "backup_key",
                "last_backup",
                "last_size",
                "parts_laid",
                "trial_data",
            ] {
                let _ = storage.remove_item(&format!("kvartik.{name}"));
            }
        }
    };
    forget();
    let mut wrong = Vec::new();
    // Копия частями — по клиенту на часть: два клиента — две части.
    let now = crate::platform::clock::now();
    let profile = Profile::save(None, documents::profile(), now)
        .expect("годный профиль")
        .expect("новый");
    let named = |name: &str| {
        let data = ClientData {
            name: Line::new(name).expect("имя"),
            ..documents::acme()
        };
        Client::create(data, now).expect("годный клиент")
    };
    seed_clients(&profile, &[&named("Beispiel GmbH"), &named("Example LLC")]).await;
    let parts = sealed_sheets(password, 1).await;
    if parts.len() != 2 {
        wrong.push(format!("частей не две, а {}", parts.len()));
    }
    crate::store::delete_database(crate::store::DB_NAME).await;
    Device::new().set_ui_lang(lang);
    let of = parts.len();
    let mut entries = Vec::new();
    for (at, part) in parts.iter().enumerate() {
        let number = at + 1;
        entries.push((format!("shared-file-{number}"), part.clone()));
        entries.push((
            format!("shared-name-{number}"),
            format!("kvartik-2026-11-25-{number}of{of}.json"),
        ));
    }
    let entries: Vec<(&str, &str)> = entries
        .iter()
        .map(|(key, text)| (key.as_str(), text.as_str()))
        .collect();
    share_in("file", &entries).await;
    let (host, mounted) = mount_at("#/backup");
    let mut asked = None;
    for _ in 0..200 {
        asked = field(&host, t(lang, Key::BackupFilePassword), 0);
        if asked.is_some() {
            break;
        }
        sleep(50).await;
    }
    match asked {
        Some(input) => {
            type_into(&input, password);
            match button(&host, &[t(lang, Key::BackupRestore)]) {
                Some(restore) => restore.click(),
                None => wrong.push("нет «Восстановить»".to_owned()),
            }
        }
        None => wrong.push(format!(
            "поделённые части не открыты: «{}»",
            section_text(&host, "backup")
        )),
    }
    // Целиком — только когда легли обе: вторая спросила бы пароль снова или
    // не пришла бы вовсе — и слов «целиком» не было бы.
    let n = |number: usize| i18n::integer(lang, number as i64);
    let all = fill(t(lang, Key::BackupPartsAll), &[&n(of), &n(of)]);
    if !wait_for(&host, &all).await {
        wrong.push(format!(
            "части не легли одной цепочкой: нет «{all}» в «{}»",
            section_text(&host, "backup")
        ));
    }
    if field(&host, t(lang, Key::BackupFilePassword), 0).is_some() {
        wrong.push("пароль спрошен второй раз".to_owned());
    }
    let (left, marked) = share_left().await;
    if left || marked {
        wrong.push(format!("поделённое не стёрто: кэш {left}, метка {marked}"));
    }
    drop(mounted);
    host.remove();
    forget();
    crate::store::delete_database(crate::store::DB_NAME).await;
    crate::platform::set_hash("");
    assert!(wrong.is_empty(), "поделённые части: {wrong:#?}");
}

/// Части двух копий, выбранные разом вперемешку (ревью 0.0.199): цепочка
/// кладёт части одной копии рядом и по номеру (`backup::chain_order`), и обе
/// копии легли целиком, пароль спрошен один раз, а вопрос, где выпускать,
/// у копии в пустую программу задан. Вперемешку часть одной копии стирала
/// запись о легших частях другой: итог называл недостающей уже легшую часть,
/// а вопроса не было.
#[wasm_bindgen_test]
async fn parts_of_two_copies_chosen_mixed_land_whole() {
    use kvartik_core::i18n;
    let lang = Lang::Ru;
    let password = "Пароль копий задачи 124 двух копий вперемешку";
    let forget = || {
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            for name in [
                "lang",
                "backup_key",
                "last_backup",
                "last_size",
                "parts_laid",
                "trial_data",
            ] {
                let _ = storage.remove_item(&format!("kvartik.{name}"));
            }
        }
    };
    forget();
    let mut wrong = Vec::new();
    // Две копии одного ИП частями — по клиенту на часть.
    let now = crate::platform::clock::now();
    let profile = Profile::save(None, documents::profile(), now)
        .expect("годный профиль")
        .expect("новый");
    let named = |name: &str| {
        let data = ClientData {
            name: Line::new(name).expect("имя"),
            ..documents::acme()
        };
        Client::create(data, now).expect("годный клиент")
    };
    seed_clients(&profile, &[&named("Beispiel GmbH"), &named("Example LLC")]).await;
    let first = sealed_sheets(password, 1).await;
    seed_clients(
        &profile,
        &[&named("Third Device Ltd"), &named("Fourth Device Ltd")],
    )
    .await;
    let second = sealed_sheets(password, 1).await;
    if first.len() != 2 || second.len() != 2 {
        wrong.push(format!(
            "частей не по две, а {} и {}",
            first.len(),
            second.len()
        ));
    }
    crate::store::delete_database(crate::store::DB_NAME).await;
    Device::new().set_ui_lang(lang);
    let part = |copy: &[String], at: usize| copy.get(at).cloned().unwrap_or_default();
    let chosen = [
        ("kvartik-2026-11-20-1of2.json".to_owned(), part(&first, 0)),
        ("kvartik-2026-11-21-1of2.json".to_owned(), part(&second, 0)),
        ("kvartik-2026-11-20-2of2.json".to_owned(), part(&first, 1)),
        ("kvartik-2026-11-21-2of2.json".to_owned(), part(&second, 1)),
    ];
    let chosen: Vec<(&str, &str)> = chosen
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    let (host, mounted) = mount_at("#/backup");
    match backup_file(&host).await {
        Some(input) => choose_files(&input, &chosen),
        None => wrong.push("нет поля выбора копии".to_owned()),
    }
    let mut asked = None;
    for _ in 0..200 {
        asked = field(&host, t(lang, Key::BackupFilePassword), 0);
        if asked.is_some() {
            break;
        }
        sleep(50).await;
    }
    match asked {
        Some(input) => {
            type_into(&input, password);
            match button(&host, &[t(lang, Key::BackupRestore)]) {
                Some(restore) => restore.click(),
                None => wrong.push("нет «Восстановить»".to_owned()),
            }
        }
        None => wrong.push(format!(
            "копии не открыты: «{}»",
            section_text(&host, "backup")
        )),
    }
    let n = |number: i64| i18n::integer(lang, number);
    let all = fill(t(lang, Key::BackupPartsAll), &[&n(2), &n(2)]);
    if !wait_for(&host, &all).await {
        wrong.push(format!(
            "копии не легли целиком: нет «{all}» в «{}»",
            section_text(&host, "backup")
        ));
    }
    if !host
        .text_content()
        .unwrap_or_default()
        .contains(t(lang, Key::BackupIssuerAsk))
    {
        wrong.push("вопрос, где выпускать, не задан".to_owned());
    }
    if field(&host, t(lang, Key::BackupFilePassword), 0).is_some() {
        wrong.push("пароль спрошен второй раз".to_owned());
    }
    drop(mounted);
    host.remove();
    forget();
    crate::store::delete_database(crate::store::DB_NAME).await;
    crate::platform::set_hash("");
    assert!(wrong.is_empty(), "две копии вперемешку: {wrong:#?}");
}

/// Копия в одно нажатие (задача 124, часть C; решение человека 2026-11-25):
/// после копии с паролем «Сделать копию» — одна кнопка без поля пароля,
/// а ключ пароля копий в базе устройства не извлекается. Через 30 дней без
/// пароля — снова форма с паролем (та же мерка, что у автокопии), по «Забыли
/// пароль?» — форма нового пароля, а сменённый пароль устройства делает
/// запомненный ключ негодным — и он забыт.
#[wasm_bindgen_test]
async fn a_backup_takes_one_tap_after_the_password() {
    documents::fresh_base_with_client().await;
    let lang = Lang::Ru;
    let device = Device::new();
    device.set_ui_lang(lang);
    for name in ["backup_key", "password_entered", "last_backup", "last_size"] {
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            let _ = storage.remove_item(&format!("kvartik.{name}"));
        }
    }
    let _ = crate::store::autobackup::forget_copy().await;
    let password = "Пароль копий в одно нажатие 124";
    let mut wrong = Vec::new();
    let password_field = |host: &HtmlElement| {
        host.query_selector_all("#backup form.backup input[type=password]")
            .ok()
            .map(|found| {
                (0..found.length())
                    .filter_map(|at| found.item(at))
                    .any(|node| node.unchecked_into::<HtmlElement>().offset_width() > 0)
            })
            .unwrap_or(false)
    };
    let ready = |host: &HtmlElement| {
        let words = t(lang, Key::BackupReady)
            .split("{}")
            .next()
            .unwrap_or_default()
            .to_owned();
        section_text(host, "backup").contains(&words)
            && host
                .query_selector("#backup a[download]")
                .ok()
                .flatten()
                .is_some()
    };
    let wait = async |host: &HtmlElement, what: &dyn Fn(&HtmlElement) -> bool| {
        for _ in 0..200 {
            if what(host) {
                return true;
            }
            sleep(50).await;
        }
        false
    };

    // Первая копия — новым паролем с повтором.
    let (host, mounted) = mount_at("#/backup");
    if !wait(&host, &|host: &HtmlElement| {
        shown_button(host, t(lang, Key::BackupMake))
    })
    .await
    {
        wrong.push("нет «Сделать копию»".to_owned());
    }
    for label in [Key::BackupNewPassword, Key::BackupRepeatPassword] {
        match field(&host, t(lang, label), 0) {
            Some(input) => type_into(&input, password),
            None => wrong.push(format!("нет поля {label:?}")),
        }
    }
    if let Some(make) = button(&host, &[t(lang, Key::BackupMake)]) {
        make.click();
    }
    if !wait(&host, &ready).await {
        wrong.push(format!(
            "первая копия не готова: «{}»",
            section_text(&host, "backup")
        ));
    }
    // Вторая — одной кнопкой, без пароля.
    match button(&host, &[t(lang, Key::BackupMakeAgain)]) {
        Some(again) => again.click(),
        None => wrong.push("нет «Сделать копию заново»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::BackupOneTap)).await {
        wrong.push(format!(
            "после копии с паролем — не одна кнопка: «{}»",
            section_text(&host, "backup")
        ));
    }
    if password_field(&host) {
        wrong.push("копия в одно нажатие — а поле пароля на экране".to_owned());
    }
    match button(&host, &[t(lang, Key::BackupMake)]) {
        Some(make) if make.offset_width() > 0 => make.click(),
        _ => wrong.push("нет видимой «Сделать копию» в одно нажатие".to_owned()),
    }
    if !wait(&host, &ready).await {
        wrong.push(format!(
            "копия в одно нажатие не готова: «{}»",
            section_text(&host, "backup")
        ));
    }
    // Ключ в базе устройства — неизвлекаемый.
    match crate::store::autobackup::load_copy().await {
        Ok(Some(copy)) => {
            let export = js_sys::Function::new_with_args(
                "key",
                "return crypto.subtle.exportKey('raw', key).then(() => 'выгружен', (error) => error.name);",
            );
            let answer = match export.call1(&wasm_bindgen::JsValue::NULL, &copy.key) {
                Ok(promise) => js_sys::Promise::from(promise)
                    .await
                    .ok()
                    .and_then(|value| value.as_string()),
                Err(_) => None,
            };
            if answer.as_deref() != Some("InvalidAccessError") {
                wrong.push(format!("ключ копии выгружается: {answer:?}"));
            }
            if Some(&copy.device) != device.backup_key().as_ref() {
                wrong.push("ключ копии запомнен не под паролем устройства".to_owned());
            }
            if Some(copy.lock.salt()) == device.backup_key().as_ref().map(|key| key.salt()) {
                wrong.push("у ключа копии — соль устройства, а не своя".to_owned());
            }
        }
        other => wrong.push(format!(
            "ключ копии не запомнен: {:?}",
            other.map(|copy| copy.is_some())
        )),
    }
    drop(mounted);
    host.remove();

    // Через 30 дней без пароля — форма с паролем.
    let long_ago = kvartik_core::model::record::Timestamp::from_unix_millis(
        clock_now_millis() - 31 * 86_400_000,
    );
    device.set_password_entered(long_ago);
    let (host, mounted) = mount_at("#/backup");
    if !wait(&host, &password_field).await {
        wrong.push(format!(
            "через 30 дней пароль не спрошен: «{}»",
            section_text(&host, "backup")
        ));
    }
    drop(mounted);
    host.remove();

    // Пароль ввели — снова одна кнопка, а «Забыли пароль?» даёт форму нового.
    device.set_password_entered(crate::platform::clock::now());
    let (host, mounted) = mount_at("#/backup");
    if !wait_for(&host, t(lang, Key::BackupOneTap)).await {
        wrong.push("с недавним паролем — не одна кнопка".to_owned());
    }
    match button(&host, &[t(lang, Key::BackupForgot)]) {
        Some(forgot) if forgot.offset_width() > 0 => forgot.click(),
        _ => wrong.push("у одной кнопки нет «Забыли пароль?»".to_owned()),
    }
    if !wait(&host, &|host: &HtmlElement| {
        field(host, t(lang, Key::BackupNewPassword), 0).is_some()
    })
    .await
    {
        wrong.push("«Забыли пароль?» не дало формы нового пароля".to_owned());
    }
    drop(mounted);
    host.remove();

    // Пароль устройства сменился — ключ не годится и забыт: форма.
    let other = kvartik_core::format::backup::DeviceKey::new(
        kvartik_core::format::backup::KDF_ITERATIONS,
        vec![9; 16],
        vec![9; 32],
    )
    .expect("пароль устройства");
    device.set_backup_key(&other);
    let (host, mounted) = mount_at("#/backup");
    if !wait(&host, &password_field).await {
        wrong.push("пароль сменён — а пароль копии не спрошен".to_owned());
    }
    // Поле пароля видно и до ответа базы, а забывает ключ окно своей задачей
    // после него: ждём её (в Firefox 2026-12-29 чтение её обогнало).
    let mut kept = true;
    for _ in 0..100 {
        kept = matches!(crate::store::autobackup::load_copy().await, Ok(Some(_)));
        if !kept {
            break;
        }
        sleep(50).await;
    }
    if kept {
        wrong.push("пароль сменён — а ключ копии не забыт".to_owned());
    }
    drop(mounted);
    host.remove();

    let _ = crate::store::autobackup::forget_copy().await;
    for name in ["backup_key", "password_entered", "last_backup", "last_size"] {
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            let _ = storage.remove_item(&format!("kvartik.{name}"));
        }
    }
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "копия в одно нажатие: {wrong:#?}");
}

/// «Сейчас» в миллисекундах — для дней в прошлом.
fn clock_now_millis() -> i64 {
    crate::platform::clock::now().unix_millis()
}

/// Восстановить из папки автокопий (задача 124, п. 20). Окна выбора папки
/// в headless-браузере нет, поэтому выбор отдаёт личную файловую систему
/// сайта (OPFS) — настоящую папку браузера. Папка без автокопий — словами;
/// из «Kvartik» внутри выбранной ложится самая свежая копия каждого
/// устройства (решение человека 2026-11-25) — свежая по моменту файла, а не
/// по дню в имени, — всеми частями одной цепочкой, с паролем один раз: копию
/// другого компьютера открывает пароль, уже введённый в цепочке. Итог
/// называет копии обоих устройств.
#[wasm_bindgen_test]
async fn the_newest_auto_backup_lands_from_its_folder() {
    use crate::platform::autobackup as folders;
    let lang = Lang::Ru;
    let password = "Пароль автокопий задачи 124 из папки";
    let window = web_sys::window().expect("окно");
    let root: web_sys::FileSystemDirectoryHandle = window
        .navigator()
        .storage()
        .get_directory()
        .await
        .expect("папка сайта")
        .unchecked_into();
    let clear = |root: web_sys::FileSystemDirectoryHandle| async move {
        let options = web_sys::FileSystemRemoveOptions::new();
        options.set_recursive(true);
        let _ = root.remove_entry_with_options("Kvartik", &options).await;
    };
    clear(root.clone()).await;
    let picker = js_sys::Function::new_no_args("return navigator.storage.getDirectory();");
    js_sys::Reflect::set(&window, &"showDirectoryPicker".into(), &picker)
        .expect("выбор папки подменён");
    let mut wrong = Vec::new();

    // Копия второго компьютера, записанная раньше, — с клиентом, которого
    // в свежей нет; свежая — частями, по клиенту на часть.
    let now = crate::platform::clock::now();
    let profile = Profile::save(None, documents::profile(), now)
        .expect("годный профиль")
        .expect("новый");
    let named = |name: &str| {
        let data = ClientData {
            name: Line::new(name).expect("имя"),
            ..documents::acme()
        };
        Client::create(data, now).expect("годный клиент")
    };
    let (old_client, first, second) = (
        named("Old Client Ltd"),
        named("Beispiel GmbH"),
        named("Example LLC"),
    );
    let third_clients = (named("Third Device Ltd"), named("Fourth Device Ltd"));
    seed_clients(&profile, &[&old_client]).await;
    let old = sealed_sheets(password, kvartik_core::format::backup::PART_PLAIN_BYTES).await;
    seed_clients(&profile, &[&first, &second]).await;
    let fresh = sealed_sheets(password, 1).await;
    // Третье устройство: в папке — только часть 1 его копии (облако не
    // скачало остальные, ревью задачи 124).
    seed_clients(&profile, &[&third_clients.0, &third_clients.1]).await;
    let third = sealed_sheets(password, 1).await;
    if old.len() != 1 || fresh.len() < 2 || third.len() < 2 {
        wrong.push(format!(
            "копии не те: {}, {} и {} файлов",
            old.len(),
            fresh.len(),
            third.len()
        ));
    }
    crate::store::delete_database(crate::store::DB_NAME).await;
    let device = Device::new();
    device.set_ui_lang(lang);

    let (host, mounted) = mount_at("#/backup");
    let mut from_folder = None;
    for _ in 0..100 {
        from_folder = button(&host, &[t(lang, Key::BackupFromFolder)]);
        if from_folder.is_some() {
            break;
        }
        sleep(50).await;
    }
    match &from_folder {
        Some(button) => button.click(),
        None => wrong.push("нет «Из папки автокопий»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::BackupFolderEmpty)).await {
        wrong.push(format!(
            "о папке без автокопий — молча: «{}»",
            section_text(&host, "backup")
        ));
    }

    // Копия второго компьютера записана раньше, хотя день в её имени позже.
    match folders::subfolder(&root, "Kvartik").await {
        Ok(kvartik) => {
            let mut written = folders::write(
                &kvartik,
                "kvartik-auto-2026-11-03-1a2b.json",
                old.concat().as_bytes(),
            )
            .await
            .is_ok();
            sleep(30).await;
            for (at, text) in fresh.iter().enumerate().rev() {
                let name = format!(
                    "kvartik-auto-2026-11-02-00ff-{}of{}.json",
                    at + 1,
                    fresh.len()
                );
                written &= folders::write(&kvartik, &name, text.as_bytes())
                    .await
                    .is_ok();
            }
            if let Some(part) = third.first() {
                let name = format!("kvartik-auto-2026-11-01-c0de-1of{}.json", third.len());
                written &= folders::write(&kvartik, &name, part.as_bytes())
                    .await
                    .is_ok();
            }
            if !written {
                wrong.push("файлы автокопий не записались".to_owned());
            }
        }
        Err(error) => wrong.push(format!("папки «Kvartik» нет: {error:?}")),
    }
    if let Some(button) = button(&host, &[t(lang, Key::BackupFromFolder)]) {
        button.click();
    }
    let mut asked = None;
    for _ in 0..200 {
        asked = field(&host, t(lang, Key::BackupFilePassword), 0);
        if asked.is_some() {
            break;
        }
        sleep(50).await;
    }
    match asked {
        Some(input) => {
            type_into(&input, password);
            match button(&host, &[t(lang, Key::BackupRestore)]) {
                Some(restore) => restore.click(),
                None => wrong.push("нет «Восстановить»".to_owned()),
            }
        }
        None => wrong.push(format!(
            "пароль копии не спрошен: «{}»",
            section_text(&host, "backup")
        )),
    }
    let day = |iso: &str| {
        kvartik_core::i18n::date(
            lang,
            kvartik_core::model::date::Date::from_iso(iso).expect("день"),
        )
    };
    // Целые копии — свежей первой, неполная — после них.
    let copies = fill(
        t(lang, Key::BackupFolderCopies),
        &[
            "3",
            &[
                fill(
                    t(lang, Key::BackupFolderOther),
                    &["00ff", &day("2026-11-02")],
                ),
                fill(
                    t(lang, Key::BackupFolderOther),
                    &["1a2b", &day("2026-11-03")],
                ),
                fill(
                    t(lang, Key::BackupFolderOther),
                    &["c0de", &day("2026-11-01")],
                ),
            ]
            .join(", "),
        ],
    );
    if !wait_for(&host, &copies).await {
        wrong.push(format!(
            "нет слов о копиях трёх устройств «{copies}»: «{}»",
            section_text(&host, "backup")
        ));
    }
    if field(&host, t(lang, Key::BackupFilePassword), 0).is_some() {
        wrong.push("копия другого компьютера спросила пароль снова".to_owned());
    }
    let missing: Vec<String> = (2..=third.len()).map(|number| number.to_string()).collect();
    let partial = fill(
        t(lang, Key::BackupFolderMissing),
        &["c0de", &missing.join(", "), &third.len().to_string()],
    );
    if !section_text(&host, "backup").contains(&partial) {
        wrong.push(format!(
            "о неполной копии молчит «{partial}»: «{}»",
            section_text(&host, "backup")
        ));
    }
    match stored_clients().await {
        Ok(clients) => {
            let has = |client: &Client| clients.iter().any(|known| known.id() == client.id());
            if !has(&first) || !has(&second) {
                wrong.push("свежая копия легла не вся".to_owned());
            }
            if !has(&old_client) {
                wrong.push("не легла копия второго компьютера".to_owned());
            }
            if !has(&third_clients.0) && !has(&third_clients.1) {
                wrong.push("не легла часть копии третьего устройства".to_owned());
            }
        }
        Err(error) => wrong.push(format!("клиенты не читаются: {error:?}")),
    }
    drop(mounted);
    host.remove();
    let _ = js_sys::Reflect::delete_property(&window, &"showDirectoryPicker".into());
    clear(root).await;
    crate::store::delete_database(crate::store::DB_NAME).await;
    crate::platform::set_hash("");
    documents::forget_device();
    assert!(wrong.is_empty(), "из папки автокопий: {wrong:#?}");
}
