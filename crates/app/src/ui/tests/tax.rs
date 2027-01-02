//! Браузерные тесты налога (задача 19): всё окно в настоящем DOM
//! и настоящей IndexedDB. Профиль и записи книги кладутся в базу командами
//! ядра — их формы проверяют свои тесты; число налога посчитано вручную.

use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::activity::{ActivityCode, IncomeKind};
use kvartik_core::model::client::{Client, ClientData};
use kvartik_core::model::date::{Date, Quarter};
use kvartik_core::model::document::{DocKind, Document, DocumentData, Item};
use kvartik_core::model::ledger::{Flow, Nature, Operation, OperationData, Proof};
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::profile::{Profile, ProfileData, Residency, Stop};
use kvartik_core::model::record::Timestamp;
use kvartik_core::model::text::Line;
use kvartik_core::tax::closing::Closing;
use kvartik_core::tax::opening::Opening;
use kvartik_core::tax::paid::{Paid, Payment};
use kvartik_core::tax::rules::{self, Version};
use kvartik_core::tax::turnover::{self, Books};
use kvartik_core::tax::{deadlines, steps};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, HtmlInputElement};

use super::documents::{acme, commit, forget_device, profile, wait_until};
use super::{button, field, mount_at, sleep, stored_profile, type_into, wait_for};
use crate::platform::{clock, set_hash};
use crate::store::device::Device;
use crate::store::{Store, Writes};
use crate::ui::route::Screen;

fn drams(lang: Lang, drams: i64) -> String {
    i18n::money(lang, Money::new(drams, Currency::Amd))
}

/// Запись книги в драмах — как её кладёт форма.
fn operation(flow: Flow, date: Date, amount: i64) -> Operation {
    let expense = flow == Flow::Expense;
    Operation::create(
        OperationData {
            flow,
            date,
            paid: None,
            amount: Money::new(amount, Currency::Amd),
            rate: None,
            text: Line::new("Дизайн сайта").expect("текст"),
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

/// В базе — дизайнер (74.10.0), записи `before`, квартал `closed`, закрытый
/// по ним, записи `after`, внесённые уже после закрытия, и коды `codes`
/// в профиле — такие, какими они стали после него.
async fn closed_then_changed(
    closed: Quarter,
    before: &[Operation],
    after: &[Operation],
    codes: &[&str],
) {
    let today = clock::today().expect("часы с датой");
    let now = clock::now();
    let code = |text: &str| ActivityCode::parse(text).expect("код");
    let mut data: ProfileData = profile();
    data.activities = vec![code("74.10.0")];
    let books = Books {
        documents: &[],
        operations: before,
        profile: Some(&data),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let closing =
        Closing::close(&turnover::quarter(books, closed), today, now).expect("квартал кончился");
    data.activities = codes.iter().map(|text| code(text)).collect();
    let saved = Profile::save(None, data, now)
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&closing);
    for operation in before.iter().chain(after) {
        writes.insert(operation);
    }
    commit(writes).await;
}

/// Текст элемента окна; нет его — пустой.
fn text(host: &HtmlElement, selector: &str) -> String {
    host.query_selector(selector)
        .ok()
        .flatten()
        .and_then(|found| found.text_content())
        .unwrap_or_default()
}

/// Карточки налога на главном экране.
fn cards(host: &HtmlElement) -> Vec<HtmlElement> {
    host.query_selector_all("#home .hero-card")
        .map(|found| {
            (0..found.length())
                .filter_map(|at| found.item(at))
                .map(|node| node.unchecked_into::<HtmlElement>())
                .collect()
        })
        .unwrap_or_default()
}

/// Снимки закрытых кварталов из базы программы.
async fn closings() -> Vec<Closing> {
    let store = Store::open(|_| {}).await.expect("база открыта");
    let tx = store.read().expect("транзакция чтения");
    tx.list::<Closing>().await.expect("снимки читаются").records
}

/// Отметки уплаты из базы программы (задача 140).
async fn paid_marks() -> Vec<Paid> {
    let store = Store::open(|_| {}).await.expect("база открыта");
    let tx = store.read().expect("транзакция чтения");
    tx.list::<Paid>()
        .await
        .expect("отметки уплаты читаются")
        .records
}

/// Записи переноса из базы программы.
async fn openings() -> Vec<Opening> {
    let store = Store::open(|_| {}).await.expect("база открыта");
    let tx = store.read().expect("транзакция чтения");
    tx.list::<Opening>()
        .await
        .expect("перенос читается")
        .records
}

/// Текст карточки налога на главном экране; `None` — карточки нет.
fn card(host: &HtmlElement) -> Option<String> {
    host.query_selector("#home .hero-card")
        .ok()
        .flatten()
        .and_then(|card| card.text_content())
}

/// Отметка года `year` в «Годах микропредпринимательства» формы профиля.
fn micro_checkbox(host: &HtmlElement, year: u16) -> Option<HtmlInputElement> {
    let year = year.to_string();
    let labels = host.query_selector_all(".micro-years label").ok()?;
    (0..labels.length())
        .filter_map(|at| labels.item(at))
        .map(|node| node.unchecked_into::<HtmlElement>())
        .find(|label| label.text_content().is_some_and(|text| text.trim() == year))?
        .query_selector("input")
        .ok()
        .flatten()
        .map(|input| input.unchecked_into::<HtmlInputElement>())
}

/// Налог прошлого квартала: дизайнер (74.10.0) с доходом 1 000 000 ֏ — 10 %,
/// 100 000 ֏ (предел 4,5 % — 45 000). Главный экран показывает его «к
/// уплате», экран налога — с доходом и ставкой; квартал закрывается —
/// снимок ложится в базу, а карточка уходит: в текущем квартале сказать
/// нечего; «Открыть снова» снимает закрытие.
#[wasm_bindgen_test]
async fn the_quarter_tax_is_shown_closed_and_reopened() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let now = clock::now();
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data, now)
        .expect("годный профиль")
        .expect("новый");
    let income = Operation::create(
        OperationData {
            flow: Flow::Income,
            date: previous.first_day(),
            paid: None,
            amount: Money::new(1_000_000, Currency::Amd),
            rate: None,
            text: Line::new("Дизайн сайта").expect("текст"),
            client: None,
            supplier: Line::default(),
            proof: None,
            nature: None,
            cost: None,
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        now,
    )
    .expect("годная запись");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&income);
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    let tax = drams(lang, 100_000);
    if !wait_for(&host, t(lang, Key::TaxToPay)).await {
        wrong.push("на главном нет карточки налога к уплате".to_owned());
    }
    match card(&host) {
        Some(text) if text.contains(&tax) && text.contains(&i18n::quarter(lang, previous)) => {}
        other => wrong.push(format!("карточка: {other:?}")),
    }

    set_hash("#/tax");
    if !wait_for(&host, t(lang, Key::TaxTurnover)).await {
        wrong.push("экран налога не открылся".to_owned());
    }
    // Доля 20 % и больше в фирме — резиденте Армении — закрывает налог
    // с оборота при любом
    // обороте (задача 152): у квартала на налоге с оборота — словами.
    if !text(&host, "#tax").contains(t(lang, Key::RelatedShare)) {
        wrong.push("экран налога молчит о доле в фирме".to_owned());
    }
    let line = fill(
        t(lang, Key::TaxIncomeTimesRate),
        &[&drams(lang, 1_000_000), &i18n::percent(lang, 1_000)],
    );
    let screen = host
        .query_selector("#tax .hero-card")
        .ok()
        .flatten()
        .and_then(|card| card.text_content())
        .unwrap_or_default();
    if !screen.contains(&tax) || !screen.contains(&line) {
        wrong.push(format!("карточка экрана: «{screen}»"));
    }
    match button(&host, &[t(lang, Key::TaxClose)]) {
        Some(close) => close.click(),
        None => wrong.push("нет «Закрыть квартал»".to_owned()),
    }
    // О закрытии — одна строка, днём сверки правил словами лендинга, а не
    // номером версии и не вторым «Квартал закрыт.» над ней (задача 133).
    let checked = i18n::date(
        lang,
        rules::armenia()
            .checked()
            .expect("у правил есть день сверки"),
    );
    let closed_line = fill(t(lang, Key::TaxClosed), &[&checked]);
    if !wait_for(&host, &closed_line).await {
        wrong.push("квартал не закрылся или строка не о дне сверки".to_owned());
    }
    let said: Vec<String> = host
        .query_selector_all("#tax [role=\"status\"]")
        .map(|found| {
            (0..found.length())
                .filter_map(|at| found.item(at))
                .filter_map(|node| node.text_content())
                .collect()
        })
        .unwrap_or_default();
    if said != [closed_line.clone()] {
        wrong.push(format!("о закрытии сказано не одной строкой: {said:?}"));
    }
    // «Открыть снова» — после суммы и чисел, второстепенной, кнопкой самого
    // итога: над ней — отметка уплаты со своей кнопкой (задача 140).
    if text(
        &host,
        "#tax .tax-stats ~ .tax-close .quarter-done > button.secondary",
    ) != t(lang, Key::TaxReopen)
    {
        wrong.push("«Открыть снова» — не под карточкой налога".to_owned());
    }
    let bottom = fill(t(lang, Key::TaxRulesChecked), &[&checked]);
    if !text(&host, "#tax").contains(&bottom) {
        wrong.push("внизу экрана налога не день сверки правил".to_owned());
    }
    match closings().await.as_slice() {
        [closed]
            if !closed.is_deleted()
                && closed.quarter() == previous
                && closed.data().tax == 100_000 => {}
        other => wrong.push(format!("снимки после закрытия: {other:?}")),
    }
    set_hash("#/");
    sleep(100).await;
    if let Some(text) = card(&host) {
        wrong.push(format!("после закрытия карточка осталась: «{text}»"));
    }

    set_hash("#/tax");
    sleep(100).await;
    match button(&host, &[t(lang, Key::TaxReopen)]) {
        Some(reopen) => reopen.click(),
        None => wrong.push("нет «Открыть снова»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxReopenedNotice)).await {
        wrong.push("квартал не открылся снова".to_owned());
    }
    match closings().await.as_slice() {
        [reopened] if reopened.is_deleted() => {}
        other => wrong.push(format!("снимки после «Открыть снова»: {other:?}")),
    }
    // Слова о сделанном — у кнопки, где нажимали, а не над карточкой.
    if !text(&host, "#tax .tax-stats ~ .tax-close .notice-row")
        .contains(t(lang, Key::TaxReopenedNotice))
    {
        wrong.push("«Квартал открыт снова» — не у кнопок закрытия".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "налог квартала: {wrong:#?}");
}

/// Квартал, закрытый по прежним правилам (задача 133): дня их сверки
/// в программе нет — файл правил в сборке один, нынешний, — и строка называет
/// их прежними, с версией снимка, а не днём нынешних. Числа те же, и
/// расхождения нет.
#[wasm_bindgen_test]
async fn a_quarter_closed_under_earlier_rules_says_so() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let closed = today.quarter().previous().expect("прошлый квартал есть");
    let now = clock::now();
    let mut data: ProfileData = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let income = [operation(Flow::Income, closed.first_day(), 1_000_000)];
    let books = Books {
        documents: &[],
        operations: &income,
        profile: Some(&data),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let earlier = Version::parse("2025.1").expect("версия правил");
    let mut tax = turnover::quarter(books, closed);
    tax.rules = earlier;
    let closing = Closing::close(&tax, today, now).expect("квартал кончился");
    let saved = Profile::save(None, data, now)
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&closing);
    writes.insert(&income[0]);
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    // Прошлый квартал закрыт — экран встаёт на текущем, как карточка
    // главного; к закрытому — стрелкой назад.
    let now_name = i18n::quarter(lang, today.quarter());
    if !wait_until(|| text(&host, "#tax .quarter-name") == now_name).await {
        wrong.push("экран налога не встал на текущем квартале".to_owned());
    }
    let back = format!(
        "#tax .quarter-bar button[aria-label=\"{}\"]",
        t(lang, Key::LedgerPrevQuarter)
    );
    match host.query_selector(&back).ok().flatten() {
        Some(button) => button.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("нет стрелки к прошлому кварталу".to_owned()),
    }
    let line = fill(t(lang, Key::TaxClosedEarlier), &[&earlier.to_string()]);
    if !wait_for(&host, &line).await {
        wrong.push("строка закрытого квартала не о прежних правилах".to_owned());
    }
    let shown = text(&host, "#tax .tax-closed");
    let today_rules = rules::armenia()
        .checked()
        .expect("у правил есть день сверки");
    if shown.contains(&i18n::date(lang, today_rules)) {
        wrong.push(format!("у прежних правил — день нынешних: «{shown}»"));
    }
    if text(&host, "#tax").contains(t(lang, Key::TaxClosedNow)) {
        wrong.push("числа те же, а окно говорит о расхождении".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "квартал прежних правил: {wrong:#?}");
}

/// Текущий квартал на главном (задачи 132 и 168): «пока», а срок расчёта
/// и уплаты, тем же днём, что на экране налога, — на соседней карточке
/// «До срока», с днём, что за срок и через сколько дней; под карточкой
/// налога — ссылка на числа для расчёта того же квартала. Дизайнер (74.10.0)
/// с доходом 500 000 ֏ в этом квартале — 10 %, 50 000 ֏; прошлый пуст,
/// и карточка — о текущем.
#[wasm_bindgen_test]
async fn the_current_quarter_card_has_its_deadline_and_numbers() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let quarter = today.quarter();
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&operation(Flow::Income, quarter.first_day(), 500_000));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::TaxSoFar)).await {
        wrong.push("на главном нет карточки налога квартала".to_owned());
    }
    let day = kvartik_core::tax::deadlines::turnover(quarter)
        .expect("срок квартала есть")
        .day;
    match card(&host) {
        Some(text)
            if text.contains(&drams(lang, 50_000))
                && text.contains(&i18n::quarter(lang, quarter))
                && !text.contains(&i18n::day_month(lang, day)) => {}
        other => wrong.push(format!("карточка налога: {other:?}")),
    }
    let left = day.days_since(today);
    let days = fill(
        i18n::plural(
            lang,
            u64::from(left.unsigned_abs()),
            Key::DaysOne,
            Key::DaysFew,
            Key::DaysMany,
        ),
        &[&i18n::integer(lang, i64::from(left))],
    );
    let what = deadlines::what(lang, deadlines::Kind::Turnover(quarter));
    let mut stat = String::new();
    for _ in 0..100 {
        stat = text(&host, "#home .deadline-stat");
        if !stat.is_empty() {
            break;
        }
        sleep(20).await;
    }
    if !(stat.contains(&i18n::day_month(lang, day)) && stat.contains(&days) && stat.contains(&what))
    {
        wrong.push(format!(
            "карточка «До срока» без «{days}», «{}» и «{what}»: {stat}",
            i18n::day_month(lang, day)
        ));
    }
    let numbers: Option<HtmlElement> = host
        .query_selector("#home .hero-card + a.hero-numbers")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into);
    match numbers {
        Some(link)
            if link.text_content().as_deref().map(str::trim) == Some(t(lang, Key::ReportTitle)) =>
        {
            link.click();
            let mut there = false;
            for _ in 0..50 {
                there = crate::platform::hash() == Screen::Report.href();
                if there {
                    break;
                }
                sleep(20).await;
            }
            if !there {
                wrong.push(format!(
                    "ссылка ведёт не на числа: {}",
                    crate::platform::hash()
                ));
            }
        }
        other => wrong.push(format!(
            "под карточкой нет ссылки на числа: {:?}",
            other.and_then(|link| link.text_content())
        )),
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "карточка текущего квартала: {wrong:#?}");
}

/// Срок квартала к уплате — одной карточкой (задача 141): прошлый квартал
/// не закрыт, карточка налога — «к уплате», а о его сроке говорит соседняя
/// карточка «До срока» (задача 168) — днём и тем, насколько он близок:
/// «Срок прошёл», «Сегодня последний день», «Завтра последний день» или
/// сколько дней, — а строки о нём в напоминании над ними нет. Что сказать,
/// зависит от дня прогона: тест считает это сам, по сроку квартала из ядра.
#[wasm_bindgen_test]
async fn the_due_quarter_deadline_is_said_once() {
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
    writes.insert(&operation(Flow::Income, previous.first_day(), 1_000_000));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    let day = deadlines::turnover(previous)
        .expect("срок квартала есть")
        .day;
    if !wait_for(&host, t(lang, Key::TaxToPay)).await {
        wrong.push(format!("на главном нет «{}»", t(lang, Key::TaxToPay)));
    }
    let left = day.days_since(today);
    let expected = match left {
        ..0 => t(lang, Key::TaxDueOverdue).to_owned(),
        0 => t(lang, Key::RemindToday).to_owned(),
        1 => t(lang, Key::RemindTomorrow).to_owned(),
        _ => fill(
            i18n::plural(
                lang,
                u64::from(left.unsigned_abs()),
                Key::DaysOne,
                Key::DaysFew,
                Key::DaysMany,
            ),
            &[&i18n::integer(lang, i64::from(left))],
        ),
    };
    let mut stat = String::new();
    for _ in 0..100 {
        stat = text(&host, "#home .deadline-stat");
        if !stat.is_empty() {
            break;
        }
        sleep(20).await;
    }
    if !(stat.contains(&expected) && stat.contains(&i18n::day_month(lang, day))) {
        wrong.push(format!("карточка «До срока» без «{expected}»: {stat}"));
    }
    let shown = card(&host).unwrap_or_default();
    if shown.contains(&i18n::date(lang, day)) || shown.contains(&expected) {
        wrong.push(format!("срок и на карточке налога: {shown}"));
    }
    let quarter_row = deadlines::what(lang, deadlines::Kind::Turnover(previous));
    let reminder = text(&host, "#home .deadline-reminder");
    if reminder.contains(&quarter_row) {
        wrong.push(format!("срок квартала и в напоминании: {reminder}"));
    }

    drop(mounted);
    host.remove();
    forget_device();
    assert!(
        wrong.is_empty(),
        "срок квартала к уплате ({left} дн.): {wrong:#?}"
    );
}

/// Оборот года у порога (задача 141, решение человека 2026-12-02 — с 80 %):
/// дизайнер с доходом 95 000 000 ֏ в этом квартале — 82 % порога
/// 115 000 000 ֏. На главном — строка о пороге на карточке налога, на
/// экране налога — предупреждение со словами о том, что за порогом, вместо
/// спокойной доли порога.
#[wasm_bindgen_test]
async fn a_turnover_near_the_threshold_is_warned() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&operation(
        Flow::Income,
        today.quarter().first_day(),
        95_000_000,
    ));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    let (share, threshold) = (i18n::percent(lang, 8_200), drams(lang, 115_000_000));
    let short = fill(t(lang, Key::TaxThresholdNearShort), &[&share, &threshold]);
    if !wait_for(&host, &short).await {
        wrong.push(format!(
            "на карточке главного нет «{short}»: {:?}",
            card(&host)
        ));
    }

    set_hash("#/tax");
    let year = today.year().to_string();
    let turnover = drams(lang, 95_000_000);
    let long = fill(
        t(lang, Key::TaxThresholdNear),
        &[&year, &turnover, &share, &threshold],
    );
    if !wait_for(&host, &long).await {
        wrong.push(format!("на экране налога нет «{long}»"));
    }
    let warning = text(&host, "#tax p.warning");
    if warning != long {
        wrong.push(format!("предупреждение не то: «{warning}»"));
    }
    let calm = fill(
        t(lang, Key::TaxThreshold),
        &[&year, &turnover, &share, &threshold],
    );
    if text(&host, "#tax").contains(&calm) {
        wrong.push("рядом с предупреждением — и спокойная доля порога".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "оборот у порога: {wrong:#?}");
}

/// Забытый доход в закрытом квартале. Позапрошлый закрыт с налогом
/// 1 000 000 × 10 % = 100 000, потом внесли ещё 200 000: сейчас 120 000.
/// Прошлый не закрыт: 500 000 × 10 % = 50 000 к уплате. Экран налога сразу на
/// закрытом — с числами снимка и обеими суммами; на главном экране — карточка
/// расхождения над обычной, и каждая ведёт на свой квартал; «Открыть снова»
/// показывает пересчёт, а «Вернуть» — снова снимок.
#[wasm_bindgen_test]
async fn a_closed_quarter_that_changed_comes_first() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let closed = previous.previous().expect("позапрошлый квартал есть");
    closed_then_changed(
        closed,
        &[operation(Flow::Income, closed.first_day(), 1_000_000)],
        &[
            operation(Flow::Income, closed.last_day(), 200_000),
            operation(Flow::Income, previous.first_day(), 500_000),
        ],
        &["74.10.0"],
    )
    .await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    let (now, before) = (drams(lang, 120_000), drams(lang, 100_000));
    let changed = fill(t(lang, Key::TaxChangedAfterClose), &[&now, &before]);
    let snapshot = fill(
        t(lang, Key::TaxIncomeTimesRate),
        &[&drams(lang, 1_000_000), &i18n::percent(lang, 1_000)],
    );
    if !wait_for(&host, &changed).await {
        wrong
            .push("экран налога не открылся на закрытом квартале, чей расчёт разошёлся".to_owned());
    }
    let name = text(&host, "#tax .quarter-name");
    if name != i18n::quarter(lang, closed) {
        wrong.push(format!("квартал экрана: «{name}»"));
    }
    let hero = text(&host, "#tax .hero-card");
    if !hero.contains(&before) || !hero.contains(&snapshot) || hero.contains(&now) {
        wrong.push(format!("у закрытого квартала не числа снимка: «{hero}»"));
    }
    let screen = text(&host, "#tax");
    if screen.contains(t(lang, Key::TaxByMonth)) {
        wrong.push("месяцы пересчёта рядом с числами снимка".to_owned());
    }
    if !screen.contains(t(lang, Key::TaxClosedNow)) {
        wrong.push("данные сейчас не отделены от числа снимка".to_owned());
    }

    set_hash("#/");
    if !wait_for(&host, t(lang, Key::TaxDrift)).await {
        wrong.push("на главном нет карточки расхождения".to_owned());
    }
    match cards(&host).as_slice() {
        [drift, due] => {
            let (first, second) = (
                drift.text_content().unwrap_or_default(),
                due.text_content().unwrap_or_default(),
            );
            let was = fill(t(lang, Key::TaxDriftBefore), &[&before]);
            if !first.contains(&i18n::quarter(lang, closed))
                || !first.contains(&now)
                || !first.contains(&was)
            {
                wrong.push(format!("карточка расхождения: «{first}»"));
            }
            if !second.contains(&i18n::quarter(lang, previous))
                || !second.contains(&drams(lang, 50_000))
            {
                wrong.push(format!("карточка к уплате: «{second}»"));
            }
            due.click();
            sleep(100).await;
            let name = text(&host, "#tax .quarter-name");
            if name != i18n::quarter(lang, previous) {
                wrong.push(format!("карточка к уплате открыла квартал «{name}»"));
            }
            set_hash("#/");
            sleep(100).await;
            drift.click();
            sleep(100).await;
            let name = text(&host, "#tax .quarter-name");
            if name != i18n::quarter(lang, closed) {
                wrong.push(format!("карточка расхождения открыла квартал «{name}»"));
            }
        }
        other => wrong.push(format!("карточек на главном: {}", other.len())),
    }

    match button(&host, &[t(lang, Key::TaxReopen)]) {
        Some(reopen) => reopen.click(),
        None => wrong.push("нет «Открыть снова»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxReopenedNotice)).await {
        wrong.push("квартал не открылся снова".to_owned());
    }
    let hero = text(&host, "#tax .hero-card");
    if !hero.contains(&now) {
        wrong.push(format!("у открытого квартала не пересчёт: «{hero}»"));
    }
    match button(&host, &[t(lang, Key::DocUnannul)]) {
        Some(undo) => undo.click(),
        None => wrong.push("нет «Вернуть»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxRestoredNotice)).await {
        wrong.push("снимок не вернулся".to_owned());
    }
    match closings().await.as_slice() {
        [restored] if !restored.is_deleted() && restored.data().tax == 100_000 => {}
        other => wrong.push(format!("снимки после «Вернуть»: {other:?}")),
    }
    let hero = text(&host, "#tax .hero-card");
    if !hero.contains(&before) || !text(&host, "#tax").contains(&changed) {
        wrong.push(format!("после «Вернуть» экран не на снимке: «{hero}»"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(
        wrong.is_empty(),
        "расхождение закрытого квартала: {wrong:#?}"
    );
}

/// Налог упёрся в нижний предел: доход 100 000 — предел 4 500, — а забытый
/// расход поменял только перенос. Две одинаковые суммы ничего бы не сказали,
/// и окно говорит, что налог тот же.
#[wasm_bindgen_test]
async fn a_change_of_lines_alone_says_the_tax_is_the_same() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let closed = today.quarter().previous().expect("прошлый квартал есть");
    closed_then_changed(
        closed,
        &[
            operation(Flow::Income, closed.first_day(), 100_000),
            operation(Flow::Expense, closed.first_day(), 2_000_000),
        ],
        &[operation(Flow::Expense, closed.last_day(), 100_000)],
        &["74.10.0"],
    )
    .await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::TaxDriftSameTax)).await {
        wrong.push("карточка не сказала, что налог тот же".to_owned());
    }
    set_hash("#/tax");
    if !wait_for(
        &host,
        &fill(t(lang, Key::TaxChangedSameTax), &[&drams(lang, 4_500)]),
    )
    .await
    {
        wrong.push("экран не сказал, что налог тот же".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "расчёт с тем же налогом: {wrong:#?}");
}

/// Квартал закрыт пустым, а потом внесли забытый доход: 300 000 × 10 % =
/// 30 000. Подпись — о закрытом расчёте: «в этом квартале дохода нет» было
/// бы неправдой.
#[wasm_bindgen_test]
async fn a_quarter_closed_empty_speaks_of_the_return() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let closed = today.quarter().previous().expect("прошлый квартал есть");
    closed_then_changed(
        closed,
        &[],
        &[operation(Flow::Income, closed.first_day(), 300_000)],
        &["74.10.0"],
    )
    .await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    let changed = fill(
        t(lang, Key::TaxChangedAfterClose),
        &[&drams(lang, 30_000), &drams(lang, 0)],
    );
    if !wait_for(&host, &changed).await {
        wrong.push("экран не открылся на квартале с расхождением".to_owned());
    }
    let hero = text(&host, "#tax .hero-card");
    if !hero.contains(t(lang, Key::TaxFiledNoIncome)) || hero.contains(t(lang, Key::TaxNoIncome)) {
        wrong.push(format!("подпись карточки: «{hero}»"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "квартал, закрытый пустым: {wrong:#?}");
}

/// Перенос с кварталов до программы. Прошлый квартал — первый с записями:
/// 1 000 000 × 10 % = 100 000, и окно спрашивает о переносе. Указали 12 000 —
/// налог 88 000, вопроса больше нет, запись в базе, и экран показывает её.
/// Убрали сумму — налог снова 100 000: «переноса не было» — тоже ответ.
#[wasm_bindgen_test]
async fn the_carry_from_before_the_program_is_entered() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let quarter = today.quarter().previous().expect("прошлый квартал есть");
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&operation(Flow::Income, quarter.first_day(), 1_000_000));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::TaxOpeningAsk)).await {
        wrong.push("окно не спросило о переносе".to_owned());
    }
    if !text(&host, "#tax").contains(t(lang, Key::TaxCarryUnknown)) {
        wrong.push("нет слов о неизвестном переносе".to_owned());
    }
    match button(&host, &[t(lang, Key::TaxOpeningAsk)]) {
        Some(ask) => ask.click(),
        None => wrong.push("нет «Указать перенос»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxOpeningSave)).await {
        wrong.push("форма не открылась".to_owned());
    }
    let field = |host: &HtmlElement| -> Option<HtmlInputElement> {
        let inputs = host
            .query_selector_all("#tax .tax-opening label input")
            .ok()?;
        (0..inputs.length())
            .filter_map(|at| inputs.item(at))
            .map(|node| node.unchecked_into::<HtmlInputElement>())
            .next_back()
    };
    match field(&host) {
        Some(input) => type_into(
            &input,
            &i18n::amount(lang, Money::new(12_000, Currency::Amd)),
        ),
        None => wrong.push("нет поля переноса".to_owned()),
    }
    match button(&host, &[t(lang, Key::TaxOpeningSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить перенос»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxOpeningSaved)).await {
        wrong.push("перенос не сохранился".to_owned());
    }
    sleep(100).await;
    let hero = text(&host, "#tax .hero-card");
    if !hero.contains(&drams(lang, 88_000)) {
        wrong.push(format!("налог с переносом: «{hero}»"));
    }
    let screen = text(&host, "#tax");
    if screen.contains(t(lang, Key::TaxCarryUnknown))
        || !screen.contains(t(lang, Key::TaxOpeningShown))
    {
        wrong.push(format!("экран с переносом: «{screen}»"));
    }
    match openings().await.as_slice() {
        [opening] if opening.quarter() == quarter && opening.carry().values().eq([&12_000]) => {}
        other => wrong.push(format!("записи переноса: {other:?}")),
    }

    match button(&host, &[t(lang, Key::TaxOpeningChange)]) {
        Some(change) => change.click(),
        None => wrong.push("нет «Изменить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxOpeningSave)).await {
        wrong.push("форма не открылась снова".to_owned());
    }
    match field(&host) {
        Some(input) if input.value() == i18n::amount(lang, Money::new(12_000, Currency::Amd)) => {
            type_into(&input, "")
        }
        other => wrong.push(format!(
            "поле не заполнено сохранённым: {:?}",
            other.map(|input| input.value())
        )),
    }
    match button(&host, &[t(lang, Key::TaxOpeningSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить перенос»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxOpeningNone)).await {
        wrong.push("окно не сказало, что переноса не было".to_owned());
    }
    sleep(100).await;
    if !text(&host, "#tax .hero-card").contains(&drams(lang, 100_000)) {
        wrong.push(format!(
            "налог без переноса: «{}»",
            text(&host, "#tax .hero-card")
        ));
    }
    match openings().await.as_slice() {
        [opening] if opening.carry().is_empty() => {}
        other => wrong.push(format!("записи после правки: {other:?}")),
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "перенос до программы: {wrong:#?}");
}

/// Слова над полями открытой формы «Указать перенос».
const OPENING_HINT: &str = "#tax fieldset.tax-opening > p.hint";

/// Открыть форму «Указать перенос», прочитать слова над полями и закрыть её
/// «Отменой» формы. `None` — форма не открылась или не закрылась.
async fn opening_hint(host: &HtmlElement, lang: Lang) -> Option<String> {
    const FORM: &str = "#tax fieldset.tax-opening";
    let open = || host.query_selector(FORM).ok().flatten().is_some();
    button(host, &[t(lang, Key::TaxOpeningAsk)])?.click();
    if !wait_until(open).await {
        return None;
    }
    let hint = text(host, OPENING_HINT);
    host.query_selector(&format!("{FORM} .actions button.secondary"))
        .ok()
        .flatten()?
        .unchecked_into::<HtmlElement>()
        .click();
    wait_until(|| !open()).await.then_some(hint)
}

/// Поле суммы переноса в открытой форме «Указать перенос» (последнее).
fn opening_field(host: &HtmlElement) -> Option<HtmlInputElement> {
    let inputs = host
        .query_selector_all("#tax .tax-opening label input")
        .ok()?;
    (0..inputs.length())
        .filter_map(|at| inputs.item(at))
        .map(|node| node.unchecked_into::<HtmlInputElement>())
        .next_back()
}

/// Задача 178, вариант (а): пока перенос с кварталов до программы
/// неизвестен, у «Закрыть квартал» — слова, что вписанный в форму перенос
/// указывают и здесь кнопкой «Указать перенос» до закрытия. Указали
/// 12 000 — слов больше нет, а «Закрыть квартал» закрывает одним нажатием,
/// ничего нового не спрашивая, и снимок — с указанным переносом: 1 000 000 ×
/// 10 % = 100 000, минус 12 000 — 88 000. В 2026 году прошлый расчёт —
/// той же формы, и слова о переносе называют x.11.
#[wasm_bindgen_test]
async fn closing_names_the_carry_until_it_is_entered() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let quarter = today.quarter().previous().expect("прошлый квартал есть");
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&operation(Flow::Income, quarter.first_day(), 1_000_000));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    let words = fill(
        t(lang, Key::TaxCarryBeforeClosing),
        &[t(lang, Key::TaxOpeningAsk)],
    );
    if !wait_for(&host, t(lang, Key::TaxOpeningAsk)).await {
        wrong.push("окно не спросило о переносе".to_owned());
    }
    let close = text(&host, "#tax .tax-close");
    if !close.contains(t(lang, Key::TaxClose)) || !close.contains(&words) {
        wrong.push(format!(
            "у «Закрыть квартал» нет слов о переносе: «{close}»"
        ));
    }
    let screen = text(&host, "#tax");
    if !screen.contains(t(lang, Key::TaxCarryUnknown))
        || screen.contains(t(lang, Key::TaxCarryUnknownEarlier))
    {
        wrong.push(format!("слова о переносе без x.11 в 2026 году: «{screen}»"));
    }
    match button(&host, &[t(lang, Key::TaxOpeningAsk)]) {
        Some(ask) => ask.click(),
        None => wrong.push("нет «Указать перенос»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxOpeningSave)).await {
        wrong.push("форма не открылась".to_owned());
    }
    // Расчёт перед началом цепочки — той же формы: над полями — подпись поля,
    // как в 0.0.300.
    let about = fill(
        t(lang, Key::TaxOpeningAbout),
        &[&i18n::quarter(
            lang,
            quarter.previous().expect("квартал перед прошлым есть"),
        )],
    );
    let hint = text(&host, OPENING_HINT);
    if hint != about || !hint.contains(t(lang, Key::ReportCarryOut)) {
        wrong.push(format!("над полями переноса в 2026 году: «{hint}»"));
    }
    match opening_field(&host) {
        Some(input) => type_into(
            &input,
            &i18n::amount(lang, Money::new(12_000, Currency::Amd)),
        ),
        None => wrong.push("нет поля переноса".to_owned()),
    }
    match button(&host, &[t(lang, Key::TaxOpeningSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить перенос»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxOpeningSaved)).await {
        wrong.push("перенос не сохранился".to_owned());
    }
    if !wait_until(|| !text(&host, "#tax").contains(&words)).await {
        wrong.push("слова о переносе у «Закрыть квартал» остались после ответа".to_owned());
    }
    match button(&host, &[t(lang, Key::TaxClose)]) {
        Some(close) => close.click(),
        None => wrong.push("нет «Закрыть квартал»".to_owned()),
    }
    let done = fill(t(lang, Key::TaxDoneTitle), &[&i18n::quarter(lang, quarter)]);
    if !wait_for(&host, &done).await {
        wrong.push("квартал не закрылся одним нажатием".to_owned());
    }
    match closings().await.as_slice() {
        [closing] if closing.quarter() == quarter && closing.data().tax == 88_000 => {}
        other => wrong.push(format!("снимки: {other:?}")),
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(
        wrong.is_empty(),
        "закрытие при неизвестном переносе: {wrong:#?}"
    );
}

/// Задача 178: цепочка от I квартала 2025 года — прошлый расчёт до
/// программы (за IV квартал 2024 года) подан по форме до приказа 1430-Ն,
/// её номеров у программы нет, и экран о неизвестном переносе x.11 не
/// называет — ни в I квартале, ни во II. Торговля (47.91.0; перенос из
/// расчётов до 2025 года мог быть только у неё), по 2 000 000 ֏ в I и II
/// квартале; кварталы — стрелками, как их листает человек. У «Закрыть
/// квартал» в I квартале, начале цепочки, — «укажите его», а во II — что
/// суммы для «Указать перенос» из расчёта за IV квартал 2024 года, а не за
/// прошлый квартал: форма открывается на начале цепочки (решение агента по
/// ревью налога 0.0.300). И сама форма «Указать перенос» — с обоих кварталов
/// — над полями не цитирует подписи поля новой формы и не называет номеров
/// (0.0.301).
#[wasm_bindgen_test]
async fn the_first_quarter_of_2025_names_no_x_11() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let first = Quarter::new(2025, 1).expect("квартал есть");
    let second = Quarter::new(2025, 2).expect("квартал есть");
    let trade = ActivityCode::parse("47.91.0").expect("код");
    let mut data = profile();
    data.activities = vec![trade];
    data.kinds.insert(trade, IncomeKind::Trade);
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    for day in [(2025, 2, 10), (2025, 5, 10)] {
        writes.insert(&operation(
            Flow::Income,
            Date::new(day.0, day.1, day.2).expect("день есть"),
            2_000_000,
        ));
    }
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    let label = |host: &HtmlElement| text(host, "#tax .quarter-name");
    if !wait_until(|| !label(&host).is_empty()).await {
        wrong.push("нет квартала на экране".to_owned());
    }
    let ask = t(lang, Key::TaxOpeningAsk);
    let earlier = fill(
        t(lang, Key::TaxOpeningAboutEarlier),
        &[&i18n::quarter(
            lang,
            Quarter::new(2024, 4).expect("квартал есть"),
        )],
    );
    let words = [
        (
            second,
            fill(
                t(lang, Key::TaxCarryBeforeClosingFrom),
                &[
                    ask,
                    &i18n::quarter(lang, Quarter::new(2024, 4).expect("квартал есть")),
                ],
            ),
        ),
        (first, fill(t(lang, Key::TaxCarryBeforeClosing), &[ask])),
    ];
    for (quarter, close) in words {
        let wanted = i18n::quarter(lang, quarter);
        for _ in 0..12 {
            let shown = label(&host);
            if shown == wanted {
                break;
            }
            match host
                .query_selector(&format!(
                    "#tax .quarter-bar button[aria-label=\"{}\"]",
                    t(lang, Key::LedgerPrevQuarter)
                ))
                .ok()
                .flatten()
            {
                Some(back) => back.unchecked_into::<HtmlElement>().click(),
                None => {
                    wrong.push("нет кнопки прошлого квартала".to_owned());
                    break;
                }
            }
            if !wait_until(|| label(&host) != shown).await {
                wrong.push(format!("квартал не сменился с «{shown}»"));
                break;
            }
        }
        if !wait_for(&host, t(lang, Key::TaxCarryUnknownEarlier)).await {
            wrong.push(format!("{wanted}: нет слов о переносе без x.11"));
        }
        let screen = text(&host, "#tax");
        if screen.contains("5.11") || screen.contains(t(lang, Key::TaxCarryUnknown)) {
            wrong.push(format!("{wanted} называет x.11: «{screen}»"));
        }
        if !wait_until(|| text(&host, "#tax .tax-close").contains(&close)).await {
            wrong.push(format!(
                "{wanted}: у «Закрыть квартал» не те слова о переносе: «{}»",
                text(&host, "#tax .tax-close")
            ));
        }
        // Форма «Указать перенос» — на начале цепочки, I квартале, и с экрана
        // II тоже: суммы — из расчёта за IV квартал 2024 года прежней формы,
        // и слова над полями — по смыслу, без подписи поля новой формы
        // и номеров (0.0.301, решение человека 2026-12-21).
        match opening_hint(&host, lang).await {
            Some(hint) if hint == earlier && !hint.contains(t(lang, Key::ReportCarryOut)) => {}
            other => wrong.push(format!("{wanted}: над полями переноса — {other:?}")),
        }
    }
    // Числа того же квартала (I 2025): у 5.7 — те же слова без x.11, и только
    // там: над числами они не повторяются.
    match host.query_selector("#tax a.report-open").ok().flatten() {
        Some(link) => link.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("нет кнопки к числам для расчёта".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ReportCopyAll)).await {
        wrong.push("экран чисел не открылся".to_owned());
    }
    let numbers = text(&host, "#report");
    let said = numbers
        .matches(t(lang, Key::TaxCarryUnknownEarlier))
        .count();
    if said != 1 || numbers.contains(t(lang, Key::TaxCarryUnknown)) {
        wrong.push(format!(
            "числа I квартала 2025 года: слова о переносе без x.11 — {said} раз"
        ));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "кварталы 2025 года: {wrong:#?}");
}

/// Общепит и аренда в одном квартале: экран налога спрашивает о заявлении об
/// общепите, называя строку 7, а квартал 2025 года с общепитом говорит, что
/// посчитан по правилам Еревана. Числа те же: это слова, а не другой расчёт.
#[wasm_bindgen_test]
async fn catering_quarters_say_what_the_app_does_not_know() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let now = clock::now();
    let code = ActivityCode::parse("56.10.1").expect("код");
    let mut data: ProfileData = profile();
    data.activities = vec![code];
    data.kinds.insert(code, IncomeKind::Catering);
    let meal = operation(Flow::Income, today.quarter().first_day(), 1_000_000);
    let rent = Operation::create(
        OperationData {
            income_kind: Some(IncomeKind::Rent),
            ..meal.data().clone()
        },
        now,
    )
    .expect("годная запись");
    let saved = Profile::save(None, data.clone(), now)
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&meal);
    writes.insert(&rent);
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    let declared = fill(
        t(lang, Key::TaxCateringDeclared),
        &[t(lang, Key::KindCateringOther)],
    );
    if !wait_for(&host, &declared).await {
        wrong.push("экран не спросил о заявлении об общепите".to_owned());
    }
    if text(&host, "#tax").contains(t(lang, Key::TaxCateringPlace)) {
        wrong.push("о месте деятельности говорит квартал не 2025 года".to_owned());
    }

    let q = Quarter::new(2025, 2).expect("квартал есть");
    let books = [operation(Flow::Income, q.first_day(), 1_000_000)];
    let tax = turnover::quarter(
        Books {
            documents: &[],
            operations: &books,
            profile: Some(&data),
            closings: &[],
            openings: &[],
            paid: &[],
            employees: &[],
            salaries: &[],
            payroll_unreadable: 0,
            unreadable: 0,
        },
        q,
    );
    if !crate::ui::tax::alerts(&tax, None)
        .iter()
        .any(|alert| alert.text(lang) == t(lang, Key::TaxCateringPlace))
    {
        wrong.push("квартал 2025 года не сказал о месте деятельности".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "слова об общепите: {wrong:#?}");
}

/// Второй код другой строки налога в профиле: доход без вида стал ничьим,
/// и расчёт не посчитан, хотя поданное верно. Карточки расхождения нет,
/// а экран квартала говорит словами, без нуля, и показывает снимок.
#[wasm_bindgen_test]
async fn an_uncounted_quarter_is_no_alarm_and_no_zero() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let closed = today.quarter().previous().expect("прошлый квартал есть");
    closed_then_changed(
        closed,
        &[operation(Flow::Income, closed.first_day(), 1_000_000)],
        &[],
        &["74.10.0", "62.01.0"],
    )
    .await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    // Карточки главного загрузились: годовые платежи всегда есть с профилем.
    sleep(500).await;
    if text(&host, "#home").contains(t(lang, Key::TaxDrift)) {
        wrong.push("тревога там, где поданное верно".to_owned());
    }
    set_hash("#/tax");
    if !wait_for(&host, t(lang, Key::TaxTurnover)).await {
        wrong.push("экран налога не открылся".to_owned());
    }
    // Расхождения нет — экран на текущем квартале, а закрытый перед ним.
    match host
        .query_selector("#tax .quarter-bar button")
        .ok()
        .flatten()
    {
        Some(back) => back.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("нет стрелки квартала".to_owned()),
    }
    let before = drams(lang, 100_000);
    let said = fill(t(lang, Key::TaxChangedNotCounted), &[&before]);
    if !wait_for(&host, &said).await {
        wrong.push(format!("экран не сказал: «{said}»"));
    }
    let hero = text(&host, "#tax .hero-card");
    if !hero.contains(&before) {
        wrong.push(format!("нет числа снимка: «{hero}»"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "не посчитанный квартал: {wrong:#?}");
}

/// Год микропредпринимательства (задача 100) — отметкой в форме профиля:
/// отмеченные годы ложатся в профиль, карточка главного экрана — оборот года
/// и «налогов нет» вместо налога квартала, экран налога — без строк налога,
/// с порогом своего режима (24 млн ֏ до 2027 года, с него — 50: НК, ст. 267,
/// ч. 3 в редакции ՀՕ-545-Ն, KV-188), а у кончившегося квартала — без
/// «Закрыть квартал». Год, отмеченный раньше и вне окна формы (прошлый, этот
/// и следующий), снятый ошибкой, остаётся в списке, и отметку можно вернуть
/// (ревью задачи 100). Прошлый год отмечен тоже: прошлый квартал в январе —
/// его. О доле 20 % и больше в фирме (задача 153) и форма у годов, и экран
/// налога говорят словами микропредпринимательства, а не налога с оборота.
#[wasm_bindgen_test]
async fn a_micro_year_is_marked_in_the_profile_and_shows_no_tax() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let year = today.year();
    let old = year - 3;
    let limit = |year: u16| {
        if year < 2027 { 24_000_000 } else { 50_000_000 }
    };
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("90.01.0").expect("код")];
    data.micro.insert(old);
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&operation(
        Flow::Income,
        today.quarter().first_day(),
        3_600_000,
    ));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/profile");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::ProfileEdit)).await {
        wrong.push("профиль не прочитан".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileEdit)]) {
        Some(edit) => edit.click(),
        None => wrong.push("нет «Изменить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileMicroYears)).await {
        wrong.push("в форме нет годов микропредпринимательства".to_owned());
    }
    // Доля 20 % и больше в фирме — резиденте Армении — закрывает налог
    // с оборота
    // (задача 152): в форме профиля — словами, в группе режима.
    if !text(&host, "#profile").contains(t(lang, Key::RelatedShare)) {
        wrong.push("форма профиля молчит о доле в фирме".to_owned());
    }
    // Доля закрывает и микропредпринимательство (НК, ст. 267, ч. 5, п. 6;
    // задача 153): у годов микропредпринимательства — своими словами.
    if !text(&host, "#profile .micro-years").contains(t(lang, Key::MicroRelatedShare)) {
        wrong.push("годы микропредпринимательства молчат о доле в фирме".to_owned());
    }
    // Акт ՊԵԿ о некоторых нарушениях закрывает оба режима (запись
    // `regime_bans`, KV-188): слова — последними, с днём записи, пока она
    // действует; раньше неё годы молчат.
    let bans = rules::on(rules::armenia().regime_bans(), today);
    let last = text(&host, "#profile .micro-years > .hint:last-child");
    let said = bans.map(|rule| fill(t(lang, Key::RegimeBans), &[&i18n::date(lang, rule.from)]));
    if said.as_ref().is_some_and(|said| *said != last) {
        wrong.push(format!("об актах ՊԵԿ: «{last}», а не {said:?}"));
    }
    if bans.is_none() != (year < 2027) {
        wrong.push(format!("запись об актах ՊԵԿ в {year} году: {bans:?}"));
    }
    // Порог показанного года, если он не тот, что у этого, назван (KV-188): в
    // 2027-м у 2026 года — прежние 24 млн. Правила есть с 2025 года.
    let years = text(&host, "#profile .micro-years");
    for shown in [old, year - 1, year, year + 1] {
        let words = fill(
            t(lang, Key::ProfileMicroOtherThreshold),
            &[&shown.to_string(), &drams(lang, limit(shown))],
        );
        let wanted = shown >= 2025 && limit(shown) != limit(year);
        if years.contains(&words) != wanted {
            wrong.push(format!("порог {shown} года: «{years}»"));
        }
    }
    // Снять отметку года вне окна и вернуть её: строка года не пропадает.
    for (step, wanted) in [("снять", false), ("вернуть", true)] {
        match micro_checkbox(&host, old) {
            Some(input) => {
                input.click();
                if input.checked() != wanted {
                    wrong.push(format!("{step} {old}: отметка {}", input.checked()));
                }
            }
            None => wrong.push(format!("{step} {old}: строки года нет")),
        }
        // Перерисовка Leptos — микрозадачей после нажатия.
        leptos::task::tick().await;
    }
    for marked in [year - 1, year] {
        match micro_checkbox(&host, marked) {
            Some(input) => input.click(),
            None => wrong.push(format!("нет отметки {marked} года")),
        }
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить»".to_owned()),
    }
    let mut marked = false;
    for _ in 0..100 {
        if let Ok(Some(profile)) = super::stored_profile().await
            && profile.data().micro_in(year)
        {
            marked = true;
            if !profile.data().micro_in(old) || !profile.data().micro_in(year - 1) {
                wrong.push(format!("в профиле годы {:?}", profile.data().micro));
            }
            break;
        }
        sleep(50).await;
    }
    if !marked {
        wrong.push(format!("отметка {year} года не легла в профиль"));
    }

    set_hash("#/");
    if !wait_for(&host, t(lang, Key::TaxMicroTurnover)).await {
        wrong.push("на главном нет карточки микропредприятия".to_owned());
    }
    // Квартал — текущий: прошлый квартал микропредприятия к уплате не бывает,
    // и «подали расчёт — закройте» о нём было бы неправдой.
    let shown = card(&host).unwrap_or_default();
    if !shown.contains(&i18n::quarter(lang, today.quarter()))
        || !shown.contains(&drams(lang, 3_600_000))
        || !shown.contains(t(lang, Key::TaxMicroNone))
        || shown.contains(t(lang, Key::TaxCloseReminder))
    {
        wrong.push(format!("карточка: «{shown}»"));
    }

    set_hash("#/tax");
    if !wait_for(&host, t(lang, Key::TaxMicroAbout)).await {
        wrong.push("экран налога не сказал о микропредпринимательстве".to_owned());
    }
    let screen = text(&host, "#tax");
    // Слова о доле в фирме у налога с оборота (задача 152) у квартала
    // микропредпринимательства не стоят — у него свои (задача 153).
    if screen.contains(t(lang, Key::TaxTurnover))
        || screen.contains(t(lang, Key::RelatedShare))
        || !screen.contains(t(lang, Key::MicroRelatedShare))
        || !screen.contains(&drams(lang, limit(year)))
    {
        wrong.push(format!("экран налога — как у налога с оборота: «{screen}»"));
    }
    // Прошлый квартал кончился, а закрывать его не нужно.
    let previous = today.quarter().previous().expect("прошлый квартал");
    let back = format!(
        "#tax button[aria-label=\"{}\"]",
        t(lang, Key::LedgerPrevQuarter)
    );
    match host.query_selector(&back).ok().flatten() {
        Some(arrow) => arrow.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("нет стрелки к прошлому кварталу".to_owned()),
    }
    let name = i18n::quarter(lang, previous);
    for _ in 0..100 {
        if text(&host, "#tax .quarter-name").contains(&name)
            && text(&host, "#tax").contains(t(lang, Key::TaxCannotCloseMicro))
        {
            break;
        }
        sleep(20).await;
    }
    let screen = text(&host, "#tax");
    if !screen.contains(t(lang, Key::TaxCannotCloseMicro))
        || screen.contains(t(lang, Key::TaxClose))
    {
        wrong.push(format!("{name}: «{screen}»"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "год микропредпринимательства: {wrong:#?}");
}

/// Слова о доле в фирме у микропредпринимательства (задача 153) — пока
/// квартал в режиме: у квартала, где оборот года перешёл порог и ИП ушёл
/// с режима, их нет, как нет и слов о налоге с оборота (так и у задачи 152 —
/// не после ухода). Доход — больше порога микропредпринимательства любого
/// года правил, а прошлого года нет: уход — с первого дня квартала.
#[wasm_bindgen_test]
async fn a_quarter_after_leaving_micro_does_not_name_the_share() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let start = today.quarter().first_day();
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("90.01.0").expect("код")];
    data.micro.insert(today.year());
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&operation(Flow::Income, start, 60_000_000));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    let left = fill(t(lang, Key::TaxLeftMicroShort), &[&i18n::date(lang, start)]);
    if !wait_for(&host, &left).await {
        wrong.push(format!("экран налога не сказал «{left}»"));
    }
    let screen = text(&host, "#tax");
    if !screen.contains(t(lang, Key::TaxMicroAbout))
        || screen.contains(t(lang, Key::MicroRelatedShare))
        || screen.contains(t(lang, Key::RelatedShare))
    {
        wrong.push(format!("экран налога: «{screen}»"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "квартал ухода с режима: {wrong:#?}");
}

/// Код, похожий на вид, которому кодекс словами закрывает
/// микропредпринимательство (69 — юридические и бухгалтерские, ст. 267, ч. 5,
/// п. 2; задача 101): в отмеченном году экран налога предупреждает, а режим
/// идёт — налогов с деятельности нет; форма профиля говорит то же у самого
/// кода. Код 90.01 — без предупреждения.
#[wasm_bindgen_test]
async fn a_code_like_a_closed_kind_warns_in_a_micro_year() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let like = ActivityCode::parse("69.20.0").expect("код");
    let plain = ActivityCode::parse("90.01.0").expect("код");
    let mut data = profile();
    data.activities = vec![plain, like];
    data.micro.insert(today.year());
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&operation(
        Flow::Income,
        today.quarter().first_day(),
        1_000_000,
    ));
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::TaxMicroAbout)).await {
        wrong.push("экран налога не сказал о микропредпринимательстве".to_owned());
    }
    let warned = fill(t(lang, Key::MicroDoubtful), &[&like.to_string()]);
    let not_warned = fill(t(lang, Key::MicroDoubtful), &[&plain.to_string()]);
    let screen = text(&host, "#tax");
    if !screen.contains(&warned)
        || screen.contains(&not_warned)
        || !screen.contains(t(lang, Key::TaxMicroNone))
    {
        wrong.push(format!("экран налога: «{screen}»"));
    }

    set_hash("#/profile");
    if !wait_for(&host, t(lang, Key::ProfileEdit)).await {
        wrong.push("профиль не прочитан".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileEdit)]) {
        Some(edit) => edit.click(),
        None => wrong.push("нет «Изменить»".to_owned()),
    }
    let mut shown = Vec::new();
    for _ in 0..100 {
        shown = host
            .query_selector_all(".micro-doubt")
            .ok()
            .map(|list| {
                (0..list.length())
                    .filter_map(|at| list.item(at))
                    .filter_map(|node| node.text_content())
                    .collect()
            })
            .unwrap_or_default();
        if !shown.is_empty() {
            break;
        }
        sleep(50).await;
    }
    if shown != [warned] {
        wrong.push(format!("в форме профиля: {shown:?}"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(
        wrong.is_empty(),
        "похожий код в году микропредпринимательства: {wrong:#?}"
    );
}

/// Закрытие квартала по шагам (задача 136): у кончившегося открытого
/// квартала над «Закрыть квартал» — три шага. Шаг 1 называет черновик
/// и документ без отметки ՊԵԿ и стоит текущим; кнопка к числам — одна, в шаге
/// 2, а его флажок помнит устройство. Закрытый квартал — итог у «Открыть
/// снова»: доход и налог снимка, «в срок» и «заплатите до» — только когда
/// это правда по данным, — и что сейчас не так с документами, а шагов нет.
/// «Открыть снова» возвращает шаги, и шаг 2 по-прежнему отмечен.
#[wasm_bindgen_test]
async fn closing_goes_by_steps_and_ends_in_a_summary() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let now = clock::now();
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data.clone(), now)
        .expect("годный профиль")
        .expect("новый");
    let client = Client::create(
        ClientData {
            currency: Some(Currency::Amd),
            ..acme()
        },
        now,
    )
    .expect("годный клиент");
    let invoice = |service: Date| DocumentData {
        kind: DocKind::Invoice,
        client: client.id(),
        lang: Lang::Ru,
        currency: Currency::Amd,
        date: service,
        service_date: service,
        due: None,
        items: vec![Item {
            text: Line::new("Дизайн сайта").expect("текст"),
            quantity_e3: 1_000,
            price: 1_000_000,
        }],
        basis: None,
        recurring: None,
        rate: None,
        activity: None,
        income_kind: None,
        basis_issue: None,
    };
    // Выпущен без отметки ՊԵԿ — и черновик того же квартала.
    let issued = Document::create(invoice(previous.first_day()), now)
        .expect("черновик")
        .issue(&[], 0, Some(&data), Some(None), &client, now)
        .expect("выпущен");
    let draft = Document::create(invoice(previous.last_day()), now).expect("черновик");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&client);
    writes.insert(&issued);
    writes.insert(&draft);
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::TaxStepsTitle)).await {
        wrong.push("над «Закрыть квартал» нет шагов".to_owned());
    }
    let one = fill(t(lang, Key::DocumentsOne), &[&i18n::integer(lang, 1)]);
    let draft_line = fill(t(lang, Key::TaxStepDrafts), &[&one]);
    let steps_text = text(&host, "#tax .quarter-steps");
    for expected in [
        draft_line.clone(),
        fill(t(lang, Key::TaxStepUnsettled), &[&one]),
    ] {
        if !steps_text.contains(&expected) {
            wrong.push(format!("в шаге 1 нет «{expected}»"));
        }
    }
    if text(&host, "#tax .quarter-steps li[aria-current=\"step\"] h3").trim()
        != t(lang, Key::DocsTitle)
    {
        wrong.push("текущий шаг — не «Счета и акты»".to_owned());
    }
    // Кнопка к числам — одна, в шаге 2: под карточкой её нет.
    let links = host
        .query_selector_all("#tax a.report-open")
        .map(|found| found.length())
        .unwrap_or(0);
    let in_step = host
        .query_selector("#tax .quarter-steps a.report-open")
        .ok()
        .flatten()
        .is_some();
    if links != 1 || !in_step {
        wrong.push(format!("кнопок к числам — {links}, в шаге 2 — {in_step}"));
    }
    // В шаге 3 — руководство подачи на сайте своего языка, новой вкладкой
    // (задача 156): адрес — тот, где его пишет сборка (`landing::Guide::File`).
    let guide = host
        .query_selector(&format!(
            "#tax .quarter-steps li:nth-child(3) a[href=\"{}\"][target=\"_blank\"]",
            kvartik_core::release::filing_path(lang)
        ))
        .ok()
        .flatten();
    if guide
        .and_then(|link| link.text_content())
        .is_none_or(|text| text.trim() != t(lang, Key::GuideFileLink))
    {
        wrong.push("в шаге 3 нет ссылки «Как подать расчёт самому»".to_owned());
    }
    // Флажок шага 2 — запись устройства, и шаг — сделанным.
    match host
        .query_selector("#tax .quarter-steps input[type=\"checkbox\"]")
        .ok()
        .flatten()
    {
        Some(flag) => flag.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("в шаге 2 нет флажка".to_owned()),
    }
    let handed = || {
        Device::new()
            .numbers_handed(crate::store::DB_NAME)
            .contains(&previous)
    };
    if !wait_until(handed).await {
        wrong.push("флажок шага 2 не запомнился".to_owned());
    }
    let second_done = || {
        host.query_selector("#tax .quarter-steps li.done:nth-child(2)")
            .ok()
            .flatten()
            .is_some()
    };
    if !wait_until(second_done).await {
        wrong.push("шаг 2 не отмечен сделанным".to_owned());
    }

    match button(&host, &[t(lang, Key::TaxClose)]) {
        Some(close) => close.click(),
        None => wrong.push("нет «Закрыть квартал»".to_owned()),
    }
    let title = fill(
        t(lang, Key::TaxDoneTitle),
        &[&i18n::quarter(lang, previous)],
    );
    if !wait_for(&host, &title).await {
        wrong.push("у закрытого квартала нет итога".to_owned());
    }
    let done = text(&host, "#tax .quarter-done");
    for expected in [
        drams(lang, 1_000_000),
        drams(lang, 100_000),
        t(lang, Key::TaxDoneNow).to_owned(),
        draft_line,
    ] {
        if !done.contains(&expected) {
            wrong.push(format!("в итоге нет «{expected}»"));
        }
    }
    if text(&host, "#tax").contains(t(lang, Key::TaxStepsTitle)) {
        wrong.push("у закрытого квартала остались шаги".to_owned());
    }
    // «В срок» и «заплатите до» — только когда это правда: день теста
    // любой, поэтому ждём то, что говорит срок квартала из файла правил.
    let closed = closings().await;
    match closed.first() {
        Some(closing) => {
            let documents = [issued, draft];
            let books = Books {
                documents: &documents,
                operations: &[],
                profile: Some(&data),
                closings: &closed,
                openings: &[],
                paid: &[],
                employees: &[],
                salaries: &[],
                payroll_unreadable: 0,
                unreadable: 0,
            };
            match deadlines::quarter_deadline(books, previous) {
                Some(deadline) => {
                    let on_time = fill(
                        t(lang, Key::TaxDoneOnTime),
                        &[&i18n::date(lang, deadline.by_law)],
                    );
                    if done.contains(&on_time) != steps::on_time(closing, deadline.by_law) {
                        wrong.push(format!("«в срок» — не по сроку: «{done}»"));
                    }
                    let pay = fill(t(lang, Key::TaxDonePay), &[&i18n::date(lang, deadline.day)]);
                    if done.contains(&pay) != (today <= deadline.day) {
                        wrong.push(format!("«заплатите до» — не по сроку: «{done}»"));
                    }
                }
                None => wrong.push("у квартала нет срока".to_owned()),
            }
        }
        None => wrong.push("снимка нет".to_owned()),
    }

    match button(&host, &[t(lang, Key::TaxReopen)]) {
        Some(reopen) => reopen.click(),
        None => wrong.push("нет «Открыть снова»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxStepsTitle)).await {
        wrong.push("после «Открыть снова» шагов нет".to_owned());
    }
    if !wait_until(second_done).await {
        wrong.push("после «Открыть снова» шаг 2 не отмечен".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "шаги закрытия квартала: {wrong:#?}");
}

/// Квартал целиком в остановке (НК 53(8)): расчёт за него не подают —
/// срока у него нет, — и шагов «подача расчёта» нет; закрывают его, как до
/// задачи 136, кнопкой «Закрыть квартал» (ревью задачи 136).
#[wasm_bindgen_test]
async fn a_stopped_quarter_has_no_steps_but_closes() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let now = clock::now();
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    data.person.stops = vec![Stop::new(previous.first_day(), None).expect("период годен")];
    let saved = Profile::save(None, data, now)
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    commit(writes).await;

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    // Без дохода экран открывается на текущем квартале — к прошлому стрелкой.
    let back = format!(
        "#tax button[aria-label=\"{}\"]",
        t(lang, Key::LedgerPrevQuarter)
    );
    let arrow = || host.query_selector(&back).ok().flatten();
    if !wait_until(|| arrow().is_some()).await {
        wrong.push("нет стрелки прошлого квартала".to_owned());
    }
    let now_shown = i18n::quarter(lang, today.quarter());
    if wait_until(|| text(&host, "#tax .quarter-name").contains(&now_shown)).await
        && let Some(arrow) = arrow()
    {
        arrow.unchecked_into::<HtmlElement>().click();
    }
    if !wait_for(&host, t(lang, Key::TaxCloseHint)).await {
        wrong.push("у квартала в остановке нет «Закрыть квартал»".to_owned());
    }
    if text(&host, "#tax").contains(t(lang, Key::TaxStepsTitle)) {
        wrong.push("у квартала в остановке — шаги с подачей расчёта".to_owned());
    }
    match button(&host, &[t(lang, Key::TaxClose)]) {
        Some(close) => close.click(),
        None => wrong.push("нет кнопки «Закрыть квартал»".to_owned()),
    }
    let title = fill(
        t(lang, Key::TaxDoneTitle),
        &[&i18n::quarter(lang, previous)],
    );
    if !wait_for(&host, &title).await {
        wrong.push("квартал в остановке не закрылся".to_owned());
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "квартал в остановке: {wrong:#?}");
}

/// Уплата налога квартала (задача 140). Прошлый квартал закрыт с налогом,
/// а уплата не отмечена: на главном — напоминание о его сроке со словами
/// «отметьте уплату», когда о сроке пора напомнить (пора ли — решает ядро:
/// день теста любой). Под итогом на экране налога — поле дня и «Налог
/// оплачен»: отметка ложится записью с этим днём, итог называет её, а «ни
/// один срок не пропущен» — только когда так говорит ядро; «Вернуть» снимает
/// отметку меткой и возвращает поле. «Открыть снова» — шаг 4 у открытого
/// квартала, и отметка в нём делает шаг сделанным. Потом в квартале — ещё
/// счёт, и «Закрыть квартал» закрывает его с налогом больше: отметка,
/// сделанная до этого закрытия, его не покрывает (задача 149) — окно
/// называет её день и просит отметить ещё раз, а «Налог оплачен» тем же днём
/// правит ту же отметку, и она снова покрывает.
#[wasm_bindgen_test]
async fn the_tax_payment_is_marked_and_unmarked() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let now = clock::now();
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data.clone(), now)
        .expect("годный профиль")
        .expect("новый");
    let client = Client::create(
        ClientData {
            currency: Some(Currency::Amd),
            ..acme()
        },
        now,
    )
    .expect("годный клиент");
    let invoice = |service: Date| DocumentData {
        kind: DocKind::Invoice,
        client: client.id(),
        lang: Lang::Ru,
        currency: Currency::Amd,
        date: service,
        service_date: service,
        due: None,
        items: vec![Item {
            text: Line::new("Дизайн сайта").expect("текст"),
            quantity_e3: 1_000,
            price: 1_000_000,
        }],
        basis: None,
        recurring: None,
        rate: None,
        activity: None,
        income_kind: None,
        basis_issue: None,
    };
    let issue = |service: Date| {
        Document::create(invoice(service), now)
            .expect("черновик")
            .issue(&[], 0, Some(&data), Some(None), &client, now)
            .expect("выпущен")
    };
    // Доход и в этом квартале — у главного есть карточка налога.
    let documents = [issue(previous.first_day()), issue(today)];
    let open = Books {
        documents: &documents,
        operations: &[],
        profile: Some(&data),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let closing = Closing::close(&turnover::quarter(open, previous), today, now)
        .expect("прошлый квартал закрывается");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&client);
    for document in &documents {
        writes.insert(document);
    }
    writes.insert(&closing);
    commit(writes).await;
    let closings = [closing];
    let closed = Books {
        closings: &closings,
        ..open
    };
    let deadline = deadlines::quarter_deadline(closed, previous).expect("у квартала есть срок");
    let reminded = deadlines::reminders(closed, today).iter().any(|reminder| {
        reminder.deadline.kind == deadlines::Kind::Turnover(previous)
            && reminder.deadline.done
            && !reminder.deadline.paid
    });

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let mut wrong = Vec::new();
    let (host, mounted) = mount_at("#/");
    if !wait_until(|| card(&host).is_some()).await {
        wrong.push("на главном нет карточки налога".to_owned());
    }
    let pay_reminder = t(lang, Key::TaxPayReminder);
    if reminded && !wait_for(&host, pay_reminder).await {
        wrong.push("нет напоминания отметить уплату".to_owned());
    }
    if !reminded && text(&host, ".deadline-reminder").contains(pay_reminder) {
        wrong.push("напоминание об уплате, хотя срок не близок".to_owned());
    }
    drop(mounted);
    host.remove();

    let (host, mounted) = mount_at("#/tax");
    let back = format!(
        "#tax button[aria-label=\"{}\"]",
        t(lang, Key::LedgerPrevQuarter)
    );
    let arrow = || host.query_selector(&back).ok().flatten();
    let now_shown = i18n::quarter(lang, today.quarter());
    if wait_until(|| text(&host, "#tax .quarter-name").contains(&now_shown)).await
        && let Some(arrow) = arrow()
    {
        arrow.unchecked_into::<HtmlElement>().click();
    }
    let title = fill(
        t(lang, Key::TaxDoneTitle),
        &[&i18n::quarter(lang, previous)],
    );
    if !wait_for(&host, &title).await {
        wrong.push("у закрытого квартала нет итога".to_owned());
    }
    // Как уплатить — руководство сайта своего языка, новой вкладкой (задача
    // 163; адрес — тот, где его пишет сборка, `landing::Guide::Pay`): под
    // итогом и в шаге 4, пока уплата не отмечена.
    let pay_guide = format!(
        "a[href=\"{}\"][target=\"_blank\"]",
        kvartik_core::release::paying_path(lang)
    );
    let guide_in = |at: &str| {
        host.query_selector(&format!("{at} .pay-mark {pay_guide}"))
            .ok()
            .flatten()
            .and_then(|link| link.text_content())
            .is_some_and(|text| text.trim() == t(lang, Key::GuidePayLink))
    };
    if !guide_in("#tax .quarter-done") {
        wrong.push("под итогом нет ссылки «Как уплатить налог с оборота»".to_owned());
    }
    let marked = fill(t(lang, Key::TaxPaidMarked), &[&i18n::date(lang, today)]);
    match button(&host, &[t(lang, Key::TaxPaidMark)]) {
        Some(mark) => mark.click(),
        None => wrong.push("под итогом нет «Налог оплачен»".to_owned()),
    }
    if !wait_for(&host, &marked).await {
        wrong.push("отмеченный день не назван".to_owned());
    }
    if guide_in("#tax .quarter-done") {
        wrong.push("ссылка на руководство уплаты и после отметки".to_owned());
    }
    let marks = paid_marks().await;
    match Paid::current(&marks, previous) {
        Some(paid) if paid.day() == today && marks.len() == 1 => {}
        other => wrong.push(format!(
            "в базе не та отметка: {other:?}, всего {}",
            marks.len()
        )),
    }
    let all_on_time = steps::Outcome::of(
        &closings[0],
        &steps::Paperwork::default(),
        Some(&deadline),
        Payment::of(&marks, &closings, previous),
    )
    .all_on_time;
    let said = fill(
        t(lang, Key::TaxDoneAllOnTime),
        &[&i18n::date(lang, deadline.by_law)],
    );
    if text(&host, "#tax .quarter-done").contains(&said) != all_on_time {
        wrong.push(format!(
            "«ни один срок не пропущен» — не по ядру ({all_on_time})"
        ));
    }

    match host.query_selector("#tax .pay-mark button").ok().flatten() {
        Some(undo) => undo.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("у отметки нет «Вернуть»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ApplyUnmarked)).await {
        wrong.push("о снятой отметке не сказано".to_owned());
    }
    let marks = paid_marks().await;
    if Paid::current(&marks, previous).is_some() || !marks.iter().all(Paid::is_deleted) {
        wrong.push(format!("отметка не снята меткой: {marks:?}"));
    }
    if button(&host, &[t(lang, Key::TaxPaidMark)]).is_none() {
        wrong.push("после «Вернуть» нет поля и «Налог оплачен»".to_owned());
    }

    match button(&host, &[t(lang, Key::TaxReopen)]) {
        Some(reopen) => reopen.click(),
        None => wrong.push("нет «Открыть снова»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxStepsTitle)).await {
        wrong.push("после «Открыть снова» шагов нет".to_owned());
    }
    if !text(&host, "#tax .quarter-steps").contains(t(lang, Key::TaxStepPaid)) {
        wrong.push("нет шага 4 «Уплата налога»".to_owned());
    }
    if !guide_in("#tax .quarter-steps li:nth-child(4)") {
        wrong.push("в шаге 4 нет ссылки «Как уплатить налог с оборота»".to_owned());
    }
    match button(&host, &[t(lang, Key::TaxPaidMark)]) {
        Some(mark) => mark.click(),
        None => wrong.push("в шаге 4 нет «Налог оплачен»".to_owned()),
    }
    let fourth_done = || {
        host.query_selector("#tax .quarter-steps li.done:nth-child(4)")
            .ok()
            .flatten()
            .is_some()
    };
    if !wait_until(fourth_done).await {
        wrong.push("отмеченный шаг 4 не сделан".to_owned());
    }
    drop(mounted);
    host.remove();

    // Задача 149: ещё счёт в квартале, открытом снова, — налог больше.
    let more = Document::create(invoice(previous.first_day()), now)
        .expect("черновик")
        .issue(&documents, 0, Some(&data), Some(None), &client, now)
        .expect("выпущен");
    let mut writes = Writes::default();
    writes.insert(&more);
    commit(writes).await;
    let (host, mounted) = mount_at("#/tax");
    let arrow = || host.query_selector(&back).ok().flatten();
    if wait_until(|| text(&host, "#tax .quarter-name").contains(&now_shown)).await
        && let Some(arrow) = arrow()
    {
        arrow.unchecked_into::<HtmlElement>().click();
    }
    if !wait_for(&host, t(lang, Key::TaxStepsTitle)).await {
        wrong.push("открытый снова квартал — без шагов".to_owned());
    }
    match button(&host, &[t(lang, Key::TaxClose)]) {
        Some(close) => close.click(),
        None => wrong.push("нет «Закрыть квартал»".to_owned()),
    }
    let short = fill(t(lang, Key::TaxPaidShort), &[&i18n::date(lang, today)]);
    if !wait_for(&host, &short).await {
        wrong.push("о налоге больше отмеченного не сказано".to_owned());
    }
    let before = paid_marks().await;
    let snapshots = self::closings().await;
    let tax_now = Closing::current(&snapshots, previous).map(|closing| closing.data().tax);
    let tax_was = snapshots
        .iter()
        .filter(|closing| closing.is_deleted())
        .map(|closing| closing.data().tax)
        .max();
    if tax_now <= tax_was {
        wrong.push(format!(
            "закрыт не с налогом больше: {tax_now:?} и {tax_was:?}"
        ));
    }
    if Payment::of(&before, &snapshots, previous) != Payment::Short(today) {
        wrong.push(format!(
            "ядро не говорит «отметить ещё раз»: {:?}",
            Payment::of(&before, &snapshots, previous)
        ));
    }
    match button(&host, &[t(lang, Key::TaxPaidMark)]) {
        Some(mark) => mark.click(),
        None => wrong.push("у квартала, закрытого снова, нет «Налог оплачен»".to_owned()),
    }
    if !wait_until(|| !text(&host, "#tax .quarter-done").contains(&short)).await
        || !text(&host, "#tax .quarter-done").contains(&marked)
    {
        wrong.push("отметка тем же днём не покрыла квартал в окне".to_owned());
    }
    let after = paid_marks().await;
    let (was, now_marked) = (
        Paid::current(&before, previous),
        Paid::current(&after, previous),
    );
    if was.map(Paid::id) != now_marked.map(Paid::id)
        || Payment::of(&after, &snapshots, previous) != Payment::Marked(today)
    {
        wrong.push(format!("отметка тем же днём — не правка той же: {after:?}"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "уплата налога квартала: {wrong:#?}");
}

/// Квартал, закрытый до отметок уплаты (до 0.0.239, `paid::MARKS_SINCE`),
/// после срока — без «Срок прошёл»: на главном и на экране сроков —
/// «отметьте день уплаты», а на главном ещё и почему отметки нет (решение
/// человека 2026-12-04). Прошёл ли срок прошлого квартала, решает ядро
/// (`deadlines::overdue`): день теста любой, и до срока слова — обычные.
#[wasm_bindgen_test]
async fn a_quarter_closed_before_marks_is_reminded_calmly() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let previous = today.quarter().previous().expect("прошлый квартал есть");
    let now = clock::now();
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let saved = Profile::save(None, data.clone(), now)
        .expect("годный профиль")
        .expect("новый");
    let client = Client::create(
        ClientData {
            currency: Some(Currency::Amd),
            ..acme()
        },
        now,
    )
    .expect("годный клиент");
    let issue = |service: Date, issued: &[Document]| {
        Document::create(
            DocumentData {
                kind: DocKind::Invoice,
                client: client.id(),
                lang: Lang::Ru,
                currency: Currency::Amd,
                date: service,
                service_date: service,
                due: None,
                items: vec![Item {
                    text: Line::new("Дизайн сайта").expect("текст"),
                    quantity_e3: 1_000,
                    price: 1_000_000,
                }],
                basis: None,
                recurring: None,
                rate: None,
                activity: None,
                income_kind: None,
                basis_issue: None,
            },
            now,
        )
        .expect("черновик")
        .issue(issued, 0, Some(&data), Some(None), &client, now)
        .expect("выпущен")
    };
    // Доход и в этом квартале — у главного есть карточка налога: по ней
    // видно, что главный нарисован, и когда напоминания нет.
    let first = issue(previous.first_day(), &[]);
    let second = issue(today, std::slice::from_ref(&first));
    let documents = [first, second];
    let open = Books {
        documents: &documents,
        operations: &[],
        profile: Some(&data),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    // Закрыт минутой раньше выкладки 0.0.239.
    let before_marks =
        Timestamp::from_unix_millis(kvartik_core::tax::paid::MARKS_SINCE.unix_millis() - 60_000);
    let closing = Closing::close(&turnover::quarter(open, previous), today, before_marks)
        .expect("прошлый квартал закрывается");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&client);
    for document in &documents {
        writes.insert(document);
    }
    writes.insert(&closing);
    commit(writes).await;
    let closings = [closing];
    let closed = Books {
        closings: &closings,
        ..open
    };
    let overdue = deadlines::overdue(closed, today);

    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let mut wrong = Vec::new();
    let calm = t(lang, Key::RemindUnmarked);
    let why = t(lang, Key::TaxPayReminderEarlier);
    let (host, mounted) = mount_at("#/");
    match overdue.map(|reminder| reminder.when) {
        Some(deadlines::When::Unmarked) => {
            if !wait_for(&host, why).await {
                wrong.push("на главном не сказано, почему уплата не отмечена".to_owned());
            }
            let reminder = text(&host, ".deadline-reminder");
            let late = fill(
                t(lang, Key::RemindOverdue),
                &[&i18n::date(
                    lang,
                    overdue.map_or(today, |reminder| reminder.day),
                )],
            );
            if !reminder.contains(calm) || reminder.contains(&late) {
                wrong.push(format!("напоминание не спокойное: «{reminder}»"));
            }
        }
        other => {
            if wait_until(|| card(&host).is_some()).await
                && text(&host, ".deadline-reminder").contains(why)
            {
                wrong.push(format!("спокойные слова, хотя ядро говорит {other:?}"));
            }
        }
    }
    drop(mounted);
    host.remove();

    // Экран сроков — сам его список: спрятанный главный в той же странице
    // говорит те же слова.
    let (host, mounted) = mount_at("#/deadlines");
    if overdue.is_some_and(|reminder| reminder.when == deadlines::When::Unmarked) {
        let unpaid = t(lang, Key::DeadlineFiledUnpaid);
        let list = || text(&host, "#deadlines ul.deadlines");
        if !wait_until(|| list().contains(unpaid)).await {
            wrong.push("на экране сроков не сказано, что уплата не отмечена".to_owned());
        }
        let late = fill(
            t(lang, Key::RemindOverdue),
            &[&i18n::date(
                lang,
                overdue.map_or(today, |reminder| reminder.day),
            )],
        );
        if !list().contains(calm) || list().contains(&late) {
            wrong.push(format!("на экране сроков не спокойно: «{}»", list()));
        }
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "закрытый до отметок уплаты: {wrong:#?}");
}

/// Доход по коду 69, закрывающему налог с оборота (НК, ст. 254, ч. 3,
/// п. 3.1), 20 февраля 2026 года — в году микропредпринимательства, до ухода
/// с него 10 августа по порогу и заявлению в срок (задача 151): III квартал
/// говорит своими словами — день ухода, код и статья, — а не «С 10.08.2026 —
/// доход по коду» (в тот день дохода по нему не было), и о переходе на налог
/// с оборота не говорит. Тот же доход 5 октября, после перехода, — прежними
/// словами ухода с налога с оборота. Провалы — списком в конце.
#[wasm_bindgen_test]
fn a_closing_code_before_joining_is_named() {
    let code = |code: &str| ActivityCode::parse(code).expect("код");
    let day = |month, day| Date::new(2026, month, day).expect("день есть");
    let mut data = profile();
    data.activities = vec![code("90.01.0"), code("69.10.0")];
    data.micro.insert(2026);
    data.turnover_after_micro.insert(2026, day(8, 20));
    let coded = |date, drams, activity: &str| {
        Operation::create(
            OperationData {
                activity: Some(code(activity)),
                ..operation(Flow::Income, date, drams).data().clone()
            },
            clock::now(),
        )
        .expect("годная запись")
    };
    let words = |books: &[Operation], number| {
        let quarter = Quarter::new(2026, number).expect("квартал есть");
        let tax = turnover::quarter(
            Books {
                documents: &[],
                operations: books,
                profile: Some(&data),
                closings: &[],
                openings: &[],
                paid: &[],
                employees: &[],
                salaries: &[],
                payroll_unreadable: 0,
                unreadable: 0,
            },
            quarter,
        );
        crate::ui::tax::alerts(&tax, None)
            .iter()
            .map(|alert| alert.text(Lang::Ru))
            .collect::<Vec<_>>()
    };
    let mut wrong = Vec::new();
    let before = [
        coded(day(2, 20), 1_000_000, "69.10.0"),
        coded(day(3, 1), 19_000_000, "90.01.0"),
        coded(day(8, 10), 5_000_000, "90.01.0"),
    ];
    let blocked = fill(
        t(Lang::Ru, Key::TaxJoinedCode),
        &[&i18n::date(Lang::Ru, day(8, 10)), "69.10.0"],
    );
    let third = words(&before, 3);
    if !third.contains(&blocked) {
        wrong.push(format!("код до ухода: {third:#?}"));
    }
    let after = [
        coded(day(2, 20), 1_000_000, "90.01.0"),
        coded(day(3, 1), 19_000_000, "90.01.0"),
        coded(day(8, 10), 5_000_000, "90.01.0"),
        coded(day(10, 5), 500_000, "69.10.0"),
    ];
    let left = fill(
        t(Lang::Ru, Key::TaxLeftCode),
        &[&i18n::date(Lang::Ru, day(10, 5)), "69.10.0"],
    );
    let fourth = words(&after, 4);
    if !fourth.contains(&left) || fourth.contains(&blocked) {
        wrong.push(format!("код после ухода: {fourth:#?}"));
    }
    assert!(wrong.is_empty(), "код и переход: {wrong:#?}");
}

/// День заявления после ухода с микропредпринимательства в базе.
async fn applied_after_micro(year: u16) -> Option<Date> {
    stored_profile()
        .await
        .ok()
        .flatten()
        .and_then(|profile| profile.data().turnover_after_micro_in(year))
}

/// ИП с 2022 года, чей 2026 год — микропредпринимательства, а код облагается по
/// 10 %; `registered` — его день регистрации. И его записи книги.
async fn micro_ie(registered: Date, operations: &[Operation], closings: &[Closing]) {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let mut writes = Writes::default();
    writes.insert(
        &Profile::save(None, micro_profile(registered), clock::now())
            .expect("годный профиль")
            .expect("новый"),
    );
    for operation in operations {
        writes.insert(operation);
    }
    for closing in closings {
        writes.insert(closing);
    }
    commit(writes).await;
}

fn micro_profile(registered: Date) -> ProfileData {
    let mut data = profile();
    data.activities = vec![ActivityCode::parse("90.01.0").expect("код")];
    data.micro.insert(2026);
    data.person.registered = Some(registered);
    data.person.residency = Some(Residency::Citizen);
    data.person.birth_year = Some(1990);
    data
}

/// Поле дня, «Подано» — и слова `said` после них.
async fn mark_applied(host: &HtmlElement, lang: Lang, day: &str, said: &str) -> bool {
    let Some(input) = field(host, t(lang, Key::ApplyDay), 0) else {
        return false;
    };
    type_into(&input, day);
    let Some(mark) = button(host, &[t(lang, Key::ApplyMark)]) else {
        return false;
    };
    mark.click();
    wait_until(|| text(host, "#deadlines").contains(said)).await
}

/// Заявление о налоге с оборота, поданное в срок, а отмеченное уже после него
/// (KV-182): ИП ушёл с микропредпринимательства 10 августа 2026 года (20 и 5 млн,
/// больше 24 млн), подал заявление 20 августа, а программу открыл 5 января 2027-го.
///
/// На главном о прошедшем сроке ничего. На экране сроков — строка со спокойными
/// словами, без «Срок прошёл 31 августа», и пустым полем дня: сегодняшний день
/// отметил бы заявление опоздавшим. Без дня «Подано» просит его, а с 20 августа —
/// кварталы те же, что при отметке в срок: IV — 2 000 000 × 10 % = 200 000, III —
/// 5 000 000 × 10 % = 500 000, и срок расчёта за IV квартал — в списке. «Вернуть» и
/// 5 сентября: день записан, строка говорит, что он позже срока, и ведёт на экран
/// налога — на IV квартал 2026 года, хоть он и стоял на III, — а тот говорит, что с
/// 10 августа — к бухгалтеру, как и раньше. 5 августа — до ухода: такое заявление не
/// учитывается, и строка это называет, а не «подано», — и до срока тоже, 12 августа,
/// когда новое ещё можно подать: оттуда она ведёт на идущий III квартал.
#[wasm_bindgen_test]
async fn an_application_after_micro_is_marked_after_its_deadline() {
    let day = |year, month, day| Date::new(year, month, day).expect("день есть");
    let (left, filed, late) = (day(2026, 8, 10), day(2026, 8, 20), day(2026, 9, 5));
    micro_ie(
        day(2022, 5, 12),
        &[
            operation(Flow::Income, day(2026, 3, 1), 20_000_000),
            operation(Flow::Income, left, 5_000_000),
            operation(Flow::Income, day(2026, 11, 1), 2_000_000),
        ],
        &[],
    )
    .await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    clock::pretend_today(Some(day(2027, 1, 5)));
    let mut wrong = Vec::new();
    let what = deadlines::what(lang, deadlines::Kind::Application(2026));
    let passed = t(lang, Key::ApplyPassed);
    let (host, mounted) = mount_at("#/");
    if !wait_until(|| card(&host).is_some()).await {
        wrong.push("на главном нет карточки налога".to_owned());
    }
    let home = text(&host, "#home");
    if home.contains(&what) || home.contains(passed) {
        wrong.push(format!("прошедший срок на главном: «{home}»"));
    }

    set_hash("#/deadlines");
    let list = || text(&host, "#deadlines ul.deadlines");
    if !wait_until(|| list().contains(passed) && list().contains(&what)).await {
        wrong.push(format!("нет строки заявления после срока: «{}»", list()));
    }
    let scary = fill(
        t(lang, Key::RemindOverdue),
        &[&i18n::date(lang, day(2026, 8, 31))],
    );
    let fourth = deadlines::what(
        lang,
        deadlines::Kind::Turnover(Quarter::new(2026, 4).expect("квартал есть")),
    );
    if list().contains(&scary) || list().contains(&fourth) {
        wrong.push(format!("до отметки: «{}»", list()));
    }
    match field(&host, t(lang, Key::ApplyDay), 0) {
        Some(input) if input.value().is_empty() => {}
        Some(input) => wrong.push(format!("поле дня не пустое: «{}»", input.value())),
        None => wrong.push("нет поля дня".to_owned()),
    }
    if let Some(mark) = button(&host, &[t(lang, Key::ApplyMark)]) {
        mark.click();
    }
    if !wait_until(|| list().contains(t(lang, Key::DocDateMissing))).await
        || applied_after_micro(2026).await.is_some()
    {
        wrong.push("без дня «Подано» не просит его".to_owned());
    }
    let on_time = fill(t(lang, Key::DeadlineAppliedOn), &[&i18n::date(lang, filed)]);
    if !mark_applied(&host, lang, &filed.iso(), &on_time).await
        || applied_after_micro(2026).await != Some(filed)
    {
        wrong.push(format!(
            "день в срок не отмечен: {:?}",
            applied_after_micro(2026).await
        ));
    }
    if !wait_until(|| list().contains(&fourth)).await || list().contains(passed) {
        wrong.push(format!("после отметки: «{}»", list()));
    }

    set_hash("#/tax");
    let joined = fill(
        t(lang, Key::TaxJoined),
        &[&i18n::date(lang, left), &i18n::date(lang, filed)],
    );
    let hero = || text(&host, "#tax .hero-card");
    if !wait_for(&host, &joined).await || !hero().contains(&drams(lang, 200_000)) {
        wrong.push(format!("IV квартал не посчитан: «{}»", hero()));
    }
    let previous = format!(
        "#tax button[aria-label=\"{}\"]",
        t(lang, Key::LedgerPrevQuarter)
    );
    match host.query_selector(&previous).ok().flatten() {
        Some(back) => back.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("нет «Прошлый квартал»".to_owned()),
    }
    if !wait_until(|| hero().contains(&drams(lang, 500_000))).await {
        wrong.push(format!("III квартал не посчитан: «{}»", hero()));
    }

    set_hash("#/deadlines");
    match button(&host, &[t(lang, Key::DocUnannul)]) {
        Some(undo) => undo.click(),
        None => wrong.push("нет «Вернуть» у отметки".to_owned()),
    }
    if !wait_until(|| list().contains(passed)).await || applied_after_micro(2026).await.is_some() {
        wrong.push("«Вернуть» не сняло отметку".to_owned());
    }
    let too_late = fill(
        t(lang, Key::DeadlineAppliedLate),
        &[&i18n::date(lang, late)],
    );
    if !mark_applied(&host, lang, &late.iso(), &too_late).await
        || applied_after_micro(2026).await != Some(late)
    {
        wrong.push(format!("поздний день: «{}»", list()));
    }
    if list().contains(&fourth) {
        wrong.push("с поздним днём — сроки налога с оборота".to_owned());
    }
    match host
        .query_selector("#deadlines .filed-mark a")
        .ok()
        .flatten()
    {
        Some(why) => why.unchecked_into::<HtmlElement>().click(),
        None => wrong.push("поздний день не ведёт на экран налога".to_owned()),
    }
    let last = Quarter::new(2026, 4).expect("квартал есть");
    if !wait_until(|| text(&host, "#tax .quarter-name") == i18n::quarter(lang, last)).await {
        wrong.push(format!(
            "экран налога на квартале «{}»",
            text(&host, "#tax .quarter-name")
        ));
    }
    let outside = fill(
        t(lang, Key::TaxLeftMicroOutside),
        &[
            &i18n::date(lang, left),
            &drams(lang, 24_000_000),
            &i18n::date(lang, late),
        ],
    );
    if !wait_for(&host, &outside).await {
        wrong.push(format!(
            "экран налога о позднем дне: «{}»",
            text(&host, "#tax")
        ));
    }

    set_hash("#/deadlines");
    if let Some(undo) = button(&host, &[t(lang, Key::DocUnannul)]) {
        undo.click();
    }
    let early = day(2026, 8, 5);
    let too_early = fill(
        t(lang, Key::DeadlineAppliedEarly),
        &[&i18n::date(lang, early)],
    );
    if !wait_until(|| list().contains(passed)).await
        || !mark_applied(&host, lang, &early.iso(), &too_early).await
        || applied_after_micro(2026).await != Some(early)
    {
        wrong.push(format!("день до ухода: «{}»", list()));
    }
    drop(mounted);
    host.remove();

    clock::pretend_today(Some(day(2026, 8, 12)));
    let (host, mounted) = mount_at("#/deadlines");
    let why = || {
        host.query_selector("#deadlines .filed-mark a")
            .ok()
            .flatten()
            .map(|link| link.unchecked_into::<HtmlElement>())
    };
    if !wait_until(|| why().is_some_and(|link| link.inner_text() == too_early)).await {
        wrong.push(format!(
            "день до ухода, пока срок идёт: «{}»",
            text(&host, "#deadlines ul.deadlines")
        ));
    }
    if let Some(link) = why() {
        link.click();
    }
    let third = i18n::quarter(lang, Quarter::new(2026, 3).expect("квартал есть"));
    if !wait_until(|| text(&host, "#tax .quarter-name") == third).await {
        wrong.push(format!(
            "в августе экран налога на квартале «{}»",
            text(&host, "#tax .quarter-name")
        ));
    }

    drop(mounted);
    host.remove();
    clock::pretend_today(None);
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "заявление после срока: {wrong:#?}");
}

/// Вернувшийся на налог с оборота ещё в I квартале 2026 года отмечает день
/// заявления в апреле 2027-го (KV-182): числа — из теста ядра
/// `a_mark_after_the_deadline_leaves_closed_quarters_alone`. I квартал 2027 открыт —
/// налог 500 000 становится 225 000, и экран, открытый заново, говорит о прежнем
/// переносе (`TaxCarryKept`). Закрыт до отметки — снимок с 500 000 остаётся, а о новом
/// числе экран говорит, как о любой правке после закрытия.
#[wasm_bindgen_test]
async fn an_old_carry_is_named_once_the_application_is_marked_in_2027() {
    let day = |year, month, day| Date::new(year, month, day).expect("день есть");
    let today = day(2027, 4, 10);
    let registered = day(2025, 10, 1);
    let first = Quarter::new(2027, 1).expect("квартал есть");
    let operations = [
        operation(Flow::Income, day(2025, 10, 1), 1_200_000),
        operation(Flow::Expense, day(2025, 10, 2), 34_750_000),
        operation(Flow::Income, day(2026, 3, 10), 30_000_000),
        operation(Flow::Income, day(2027, 1, 15), 5_000_000),
    ];
    let unmarked = micro_profile(registered);
    let books = Books {
        documents: &[],
        operations: &operations,
        profile: Some(&unmarked),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let closing = Closing::close(&turnover::quarter(books, first), today, clock::now())
        .expect("I квартал кончился");
    let lang = Lang::Ru;
    let kept = t(lang, Key::TaxCarryKept);
    let (before, after) = (drams(lang, 500_000), drams(lang, 225_000));
    let on_time = fill(
        t(lang, Key::DeadlineAppliedOn),
        &[&i18n::date(lang, day(2026, 3, 20))],
    );
    let mut wrong = Vec::new();
    for (name, snapshots) in [
        ("открыт", &[][..]),
        ("закрыт", std::slice::from_ref(&closing)),
    ] {
        micro_ie(registered, &operations, snapshots).await;
        Device::new().set_ui_lang(lang);
        clock::pretend_today(Some(today));
        let (host, mounted) = mount_at("#/tax");
        // Закрытый I квартал экран не открывает: первым стоит идущий, II-й.
        let (quarter, due) = if snapshots.is_empty() {
            (first, 500_000)
        } else {
            (today.quarter(), 0)
        };
        let shown = || {
            text(&host, "#tax .quarter-name") == i18n::quarter(lang, quarter)
                && text(&host, "#tax .hero-card").contains(&drams(lang, due))
        };
        if !wait_until(shown).await || text(&host, "#tax").contains(kept) {
            wrong.push(format!("{name}, до отметки: «{}»", text(&host, "#tax")));
        }
        set_hash("#/deadlines");
        if !wait_until(|| text(&host, "#deadlines").contains(t(lang, Key::ApplyPassed))).await
            || !mark_applied(&host, lang, "2026-03-20", &on_time).await
        {
            wrong.push(format!("{name}: день не отмечен"));
        }
        drop(mounted);
        host.remove();

        let (host, mounted) = mount_at("#/tax");
        let hero = || text(&host, "#tax .hero-card");
        if !wait_for(&host, kept).await {
            wrong.push(format!("{name}: о прежнем переносе не сказано"));
        }
        let changed = fill(t(lang, Key::TaxChangedAfterClose), &[&after, &before]);
        let (sum, drift) = if snapshots.is_empty() {
            (&after, false)
        } else {
            (&before, true)
        };
        if !hero().contains(sum) || text(&host, "#tax").contains(&changed) != drift {
            wrong.push(format!("{name}, после отметки: «{}»", text(&host, "#tax")));
        }
        let stored: Vec<(bool, i64)> = closings()
            .await
            .iter()
            .map(|closing| (closing.is_deleted(), closing.data().tax))
            .collect();
        if stored != vec![(false, 500_000); snapshots.len()] {
            wrong.push(format!("{name}, снимки: {stored:?}"));
        }
        drop(mounted);
        host.remove();
        set_hash("");
    }
    clock::pretend_today(None);
    forget_device();
    assert!(wrong.is_empty(), "отметка в 2027 году: {wrong:#?}");
}
