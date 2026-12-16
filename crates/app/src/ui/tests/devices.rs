//! Слияние двух устройств без потерь в окне (задача 174): то, что слияние
//! оставило — два выпуска одного черновика, два живых снимка квартала, два
//! живых повтора одного счёта, акты больше счёта, файлов больше предела
//! формы, — лежит в настоящей IndexedDB, как его положило бы слияние, а окно
//! называет это словами и не делает лишнего. Само слияние путём копии и кода
//! передачи держат тесты ядра (`format::backup::devices`).

use kvartik_core::format::{decode, encode};
use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::activity::ActivityCode;
use kvartik_core::model::attachment::FileKind;
use kvartik_core::model::client::Client;
use kvartik_core::model::date::Date;
use kvartik_core::model::document::{DocKind, Document, DocumentData, IssuePrint, Item};
use kvartik_core::model::ledger::{Cost, Flow, Nature, Operation, OperationData, Proof};
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::profile::Profile;
use kvartik_core::model::record::RecordId;
use kvartik_core::model::recurring::Recurring;
use kvartik_core::model::text::Line;
use kvartik_core::tax::closing::Closing;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

use super::documents::{commit, forget_device, fresh_base_with_client, line, profile};
use super::{button, mount_at, wait_for};
use crate::platform::{clock, set_hash};
use crate::store::device::Device;
use crate::store::{Store, Writes};
use crate::ui::route::Screen;

/// Текст раздела `selector` окна.
fn text(host: &HtmlElement, selector: &str) -> String {
    host.query_selector(selector)
        .ok()
        .flatten()
        .and_then(|found| found.text_content())
        .unwrap_or_default()
}

/// Текст открытой карточки документа: шапка `.doc-card` и слова рядом
/// с ней — у них один родитель.
fn card_text(host: &HtmlElement) -> String {
    host.query_selector(".doc-card")
        .ok()
        .flatten()
        .and_then(|card| card.parent_element())
        .and_then(|pane| pane.text_content())
        .unwrap_or_default()
}

/// Есть ли в окне ссылка на карточку документа `id`.
fn links_to(host: &HtmlElement, id: RecordId) -> bool {
    host.query_selector(&format!(r#"a[href="{}"]"#, Screen::Document(id).href()))
        .ok()
        .flatten()
        .is_some()
}

fn invoice_data(client: &Client, date: Date, price: i64) -> DocumentData {
    DocumentData {
        kind: DocKind::Invoice,
        client: client.id(),
        lang: Lang::Ru,
        currency: Currency::Amd,
        date,
        service_date: date,
        due: None,
        items: vec![Item {
            text: line("Консультация"),
            quantity_e3: 1_000,
            price,
        }],
        basis: None,
        recurring: None,
        rate: None,
        activity: None,
        income_kind: None,
        basis_issue: None,
    }
}

/// Выпущенный документ из данных `data` — номер по `documents`, как его дал
/// бы выпуск на своём устройстве.
fn issued(data: DocumentData, documents: &[Document], client: &Client) -> Document {
    let now = clock::now();
    Document::create(data, now)
        .expect("черновик")
        .issue(documents, 0, Some(&profile()), Some(None), client, now)
        .expect("выпущен")
}

/// Развилка `second` черновика `first` — так её кладёт слияние
/// (`Document::forked`): тот же выпуск под другим идентификатором со ссылкой
/// на черновик.
fn forked(second: &Document, first: &Document) -> Document {
    let text = encode(second);
    let text = text.replacen(
        &format!(r#""id":"{}""#, second.id()),
        &format!(r#""id":"{}""#, RecordId::random()),
        1,
    );
    let text = format!(
        r#"{},"twin":"{}"}}}}"#,
        text.strip_suffix("}}").expect("запись в конверте"),
        first.id()
    );
    decode(&text).expect("развилка читается")
}

fn named(lang: Lang, document: &Document) -> String {
    let number = document.number().map(|n| n.to_string()).unwrap_or_default();
    fill(
        t(lang, Key::DocNumbered),
        &[t(lang, Key::KindInvoice), &number],
    )
}

/// Один черновик, выпущенный на двух устройствах (задача 174, п. 1): над
/// списком — «выпущен дважды» со ссылками на оба выпуска; в карточке
/// каждого — слова и ссылка на другой; в карточке акта по такому счёту —
/// что счёт-основание выпущен дважды, со ссылками на оба (решение человека
/// 2026-12-14: основание не переносится, а называется). Это — у актов
/// прежних версий, без записи о выпуске; акт, который помнит свой выпуск
/// (задача 177), на нём — без слов, а не на нём (его выпуск сюда ещё не
/// пришёл) — с теми же словами. Лишний аннулирован — слов нет.
#[wasm_bindgen_test]
async fn two_issues_of_one_draft_are_named_with_their_cards() {
    let client = fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let today = clock::today().expect("часы с датой");
    let first = issued(invoice_data(&client, today, 100_000), &[], &client);
    let second = forked(
        &issued(invoice_data(&client, today, 200_000), &[], &client),
        &first,
    );
    // Акты прежних версий — без записи о выпуске (до 0.0.294).
    let mut act_data = first.act_data(today).expect("акт по счёту");
    act_data.items[0].price = 40_000;
    act_data.basis_issue = None;
    let act = issued(act_data, &[first.clone(), second.clone()], &client);
    // Акт по развилке — так его кладёт слияние, перенося акт, пришедший
    // только со стороны второго выпуска (решение человека 2026-12-15).
    let mut fork_act_data = second.act_data(today).expect("акт по развилке");
    fork_act_data.items[0].price = 50_000;
    fork_act_data.basis_issue = None;
    let fork_act = issued(
        fork_act_data,
        &[first.clone(), second.clone(), act.clone()],
        &client,
    );
    // Акты, которые помнят свой выпуск: на нём и не на нём.
    let mut exact_data = first.act_data(today).expect("акт по счёту");
    exact_data.items[0].price = 30_000;
    let exact = issued(
        exact_data,
        &[first.clone(), second.clone(), act.clone(), fork_act.clone()],
        &client,
    );
    let mut astray_data = first.act_data(today).expect("акт по счёту");
    astray_data.items[0].price = 20_000;
    astray_data.basis_issue = Some(IssuePrint([7; 32]));
    let astray = issued(
        astray_data,
        &[
            first.clone(),
            second.clone(),
            act.clone(),
            fork_act.clone(),
            exact.clone(),
        ],
        &client,
    );
    let mut writes = Writes::default();
    writes.insert(&first);
    writes.insert(&second);
    writes.insert(&act);
    writes.insert(&fork_act);
    writes.insert(&exact);
    writes.insert(&astray);
    commit(writes).await;

    let mut wrong = Vec::new();
    let (host, mounted) = mount_at("#/documents");
    let twice = fill(t(lang, Key::DocsIssuedTwice), &[&named(lang, &first)]);
    if !wait_for(&host, &twice).await {
        wrong.push(format!("нет «{twice}»"));
    }
    if !links_to(&host, first.id()) || !links_to(&host, second.id()) {
        wrong.push("над списком нет ссылок на оба выпуска".to_owned());
    }
    set_hash(&Screen::Document(second.id()).href());
    if !wait_for(&host, t(lang, Key::DocTwinHere)).await {
        wrong.push("в карточке развилки нет слов о втором выпуске".to_owned());
    }
    set_hash(&Screen::Document(act.id()).href());
    if !wait_for(&host, t(lang, Key::DocBasisTwice)).await {
        wrong.push("в карточке акта нет слов о счёте-основании".to_owned());
    }
    // Акт по развилке связан со своим выпуском: слова — о нём, а не «мог
    // быть сделан по другому».
    set_hash(&Screen::Document(fork_act.id()).href());
    if !wait_for(&host, t(lang, Key::DocBasisFork)).await {
        wrong.push("в карточке акта по развилке нет слов о его выпуске".to_owned());
    }
    let twice_gone = super::documents::wait_until(|| {
        !text(&host, "#documents").contains(t(lang, Key::DocBasisTwice))
    })
    .await;
    if !twice_gone {
        wrong.push("в карточке акта по развилке — «мог быть сделан по другому»".to_owned());
    }
    // Акт на своём выпуске (задача 177) — без осторожных слов, а не на своём —
    // с ними: карточка сверяет отпечаток выпуска под основанием.
    let act_title = |act: &Document| {
        let number = act.number().map(|n| n.to_string()).unwrap_or_default();
        fill(t(lang, Key::DocNumbered), &[t(lang, Key::KindAct), &number])
    };
    set_hash(&Screen::Document(exact.id()).href());
    let quiet = super::documents::wait_until(|| {
        let card = card_text(&host);
        card.contains(&act_title(&exact))
            && !card.contains(t(lang, Key::DocBasisTwice))
            && !card.contains(t(lang, Key::DocBasisFork))
    })
    .await;
    if !quiet {
        wrong.push(format!(
            "акт на своём выпуске — с осторожными словами: «{}»",
            card_text(&host)
        ));
    }
    set_hash(&Screen::Document(astray.id()).href());
    let warned = super::documents::wait_until(|| {
        let card = card_text(&host);
        card.contains(&act_title(&astray)) && card.contains(t(lang, Key::DocBasisTwice))
    })
    .await;
    if !warned {
        wrong.push(format!(
            "акт не на своём выпуске — без слов: «{}»",
            card_text(&host)
        ));
    }
    // И на экране налога квартала выпусков — там, где виден доход: квартал
    // «Дальше», пока не встанут слова (экран открывается кварталом к уплате).
    set_hash("#/tax");
    let mut said = false;
    for _ in 0..3 {
        said = super::documents::wait_until(|| text(&host, "#tax").contains(&twice)).await;
        if said {
            break;
        }
        let next = host
            .query_selector(&format!(
                r#"#tax button[aria-label="{}"]"#,
                t(lang, Key::LedgerNextQuarter)
            ))
            .ok()
            .flatten();
        match next {
            Some(next) => wasm_bindgen::JsCast::unchecked_into::<HtmlElement>(next).click(),
            None => break,
        }
    }
    if !said {
        wrong.push(format!(
            "экран налога молчит о двух выпусках: «{}»",
            text(&host, "#tax")
        ));
    }
    drop(mounted);
    host.remove();

    // Лишний аннулирован — пары больше нет.
    let annulled = second
        .annul(today, clock::now())
        .expect("аннулируется")
        .expect("аннулирован");
    let mut writes = Writes::default();
    writes.put(&annulled);
    commit(writes).await;
    let (host, mounted) = mount_at("#/documents");
    if !wait_for(&host, &named(lang, &first)).await {
        wrong.push("список не открылся".to_owned());
    }
    if text(&host, "#documents").contains(&twice) {
        wrong.push("слова о двух выпусках остались после аннулирования".to_owned());
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "два выпуска: {wrong:#?}");
}

/// Повтор одного счёта, запущенный на двух устройствах (задача 174, п. 4):
/// черновик месяца при открытии — один, а «Остановить» останавливает оба.
#[wasm_bindgen_test]
async fn two_live_repeats_make_one_draft_and_stop_together() {
    let client = fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let today = clock::today().expect("часы с датой");
    let date = today.add_days(-40).expect("дата есть");
    let source = issued(invoice_data(&client, date, 100_000), &[], &client);
    let now = clock::now();
    let laptop = Recurring::start(None, &source, date, now)
        .expect("годится")
        .expect("новый");
    let phone = Recurring::start(None, &source, date, now)
        .expect("годится")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&source);
    writes.insert(&laptop);
    writes.insert(&phone);
    commit(writes).await;

    let mut wrong = Vec::new();
    let (host, mounted) = mount_at("#/documents");
    let created = fill(t(lang, Key::RecurCreated), &["1"]);
    if !wait_for(&host, &created).await {
        wrong.push(format!("нет «{created}»: {}", text(&host, "#documents")));
    }
    drop(mounted);
    host.remove();
    let store = Store::open(|_| {}).await.expect("база открыта");
    let documents = store
        .read()
        .expect("чтение")
        .list::<Document>()
        .await
        .expect("документы")
        .records;
    let drafts = documents
        .iter()
        .filter(|document| document.data().recurring.is_some())
        .count();
    if drafts != 1 {
        wrong.push(format!("черновиков месяца: {drafts}"));
    }

    // «Остановить» в карточке счёта — оба живых повтора.
    let card = Screen::Document(source.id()).href();
    let (host, mounted) = mount_at(&card);
    if !wait_for(&host, &named(lang, &source)).await {
        wrong.push("карточка счёта не открылась".to_owned());
    }
    match button(&host, &[t(lang, Key::RecurStop)]) {
        Some(stop) => stop.click(),
        None => wrong.push("нет «Остановить»".to_owned()),
    }
    let stopped =
        super::documents::wait_until(|| button(&host, &[t(lang, Key::RecurStart)]).is_some()).await;
    if !stopped {
        wrong.push("повтор не остановился".to_owned());
    }
    drop(mounted);
    host.remove();
    let recurrings = store
        .read()
        .expect("чтение")
        .list::<Recurring>()
        .await
        .expect("повторы")
        .records;
    if recurrings.iter().any(|recurring| !recurring.is_stopped()) {
        wrong.push("второй повтор остался живым".to_owned());
    }
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "два повтора: {wrong:#?}");
}

/// Акты больше счёта после слияния (задача 174, п. 5): счёт 100 000 ֏,
/// акты 70 000 и 60 000 — каждый выпущен на своём устройстве. Окно говорит
/// это и там, где виден доход: в списке документов и на экране налога
/// квартала актов.
#[wasm_bindgen_test]
async fn acts_over_the_invoice_are_named_where_income_is() {
    let client = fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let today = clock::today().expect("часы с датой");
    let invoice = issued(invoice_data(&client, today, 100_000), &[], &client);
    let act = |price: i64| {
        let mut data = invoice.act_data(today).expect("акт по счёту");
        data.items[0].price = price;
        issued(data, std::slice::from_ref(&invoice), &client)
    };
    let mut writes = Writes::default();
    writes.insert(&invoice);
    writes.insert(&act(70_000));
    writes.insert(&act(60_000));
    commit(writes).await;

    let mut wrong = Vec::new();
    let over = fill(
        t(lang, Key::ActsOverInvoice),
        &[
            &named(lang, &invoice),
            &i18n::money(lang, Money::new(30_000, Currency::Amd)),
        ],
    );
    let (host, mounted) = mount_at("#/documents");
    if !wait_for(&host, &over).await {
        wrong.push("в списке документов не названы акты больше счёта".to_owned());
    }
    set_hash("#/tax");
    if !super::documents::wait_until(|| text(&host, "#tax").contains(&over)).await {
        wrong.push(format!(
            "на экране налога не названы: «{}»",
            text(&host, "#tax")
        ));
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "акты больше счёта: {wrong:#?}");
}

/// Квартал, закрытый на двух устройствах разными расчётами (задача 174,
/// п. 3): экран налога называет оба налога; «Открыть снова» открывает
/// квартал с первого нажатия — помечает оба снимка, — а «Вернуть» возвращает
/// тот, что был на экране.
#[wasm_bindgen_test]
async fn a_quarter_closed_on_two_devices_opens_with_one_press() {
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
    let mut wrong = Vec::new();
    let (host, mounted) = mount_at("#/tax");
    if !wait_for(&host, t(lang, Key::TaxClose)).await {
        wrong.push("нет «Закрыть квартал»".to_owned());
    }
    match button(&host, &[t(lang, Key::TaxClose)]) {
        Some(close) => close.click(),
        None => wrong.push("нет кнопки закрытия".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxReopen)).await {
        wrong.push("квартал не закрылся".to_owned());
    }
    drop(mounted);
    host.remove();

    // Второе устройство закрыло тот же квартал другим расчётом — позже.
    let store = Store::open(|_| {}).await.expect("база открыта");
    let closings = store
        .read()
        .expect("чтение")
        .list::<Closing>()
        .await
        .expect("снимки")
        .records;
    let laptop = closings.first().expect("снимок ноутбука").clone();
    let text_of = encode(&laptop);
    let later = clock::now().unix_millis() + 1_000;
    let phone: Closing = decode(
        &text_of
            .replacen(&laptop.id().to_string(), &RecordId::random().to_string(), 1)
            .replacen(
                &format!(r#""modified":{}"#, laptop.modified().unix_millis()),
                &format!(r#""modified":{later}"#),
                1,
            )
            // Налог снимка — сумма строк: и в строке, и в итоге.
            .replace(r#""tax":100000"#, r#""tax":100500"#),
    )
    .expect("снимок телефона читается");
    let mut writes = Writes::default();
    writes.insert(&phone);
    commit(writes).await;

    let (host, mounted) = mount_at("#/tax");
    let joined = format!(
        "{}, {}",
        i18n::money(lang, Money::new(laptop.data().tax, Currency::Amd)),
        i18n::money(lang, Money::new(phone.data().tax, Currency::Amd))
    );
    let twice = fill(t(lang, Key::TaxClosedTwice), &[&joined]);
    if !wait_for(&host, &twice).await {
        wrong.push(format!("нет «{twice}»: {}", text(&host, "#tax")));
    }
    match button(&host, &[t(lang, Key::TaxReopen)]) {
        Some(reopen) => reopen.click(),
        None => wrong.push("нет «Открыть снова»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxClose)).await {
        wrong.push("квартал не открылся с первого нажатия".to_owned());
    }
    let live = |closings: &[Closing]| {
        closings
            .iter()
            .filter(|closing| !closing.is_deleted())
            .map(Closing::id)
            .collect::<Vec<_>>()
    };
    let after = store
        .read()
        .expect("чтение")
        .list::<Closing>()
        .await
        .expect("снимки")
        .records;
    if !live(&after).is_empty() {
        wrong.push(format!(
            "живые снимки после «Открыть снова»: {:?}",
            live(&after)
        ));
    }
    match button(&host, &[t(lang, Key::DocUnannul)]) {
        Some(undo) => undo.click(),
        None => wrong.push("нет «Вернуть»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::TaxReopen)).await {
        wrong.push("«Вернуть» не закрыло квартал".to_owned());
    }
    let back = store
        .read()
        .expect("чтение")
        .list::<Closing>()
        .await
        .expect("снимки")
        .records;
    if live(&back) != [phone.id()] {
        wrong.push(format!("вернулся не снимок с экрана: {:?}", live(&back)));
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "квартал на двух устройствах: {wrong:#?}");
}

/// Запись книги с файлами больше предела формы — после слияния двух
/// устройств (задача 174): форма называет это словами и новый файл не
/// кладёт, пока лишние не убраны.
#[wasm_bindgen_test]
async fn a_merged_entry_with_eleven_files_says_so() {
    fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let today = clock::today().expect("часы с датой");
    let files: Vec<String> = (0..11)
        .map(|n| {
            format!(
                r#"{{"id":"{}","name":"чек-{n}.pdf","kind":"pdf","size":100}}"#,
                RecordId::random()
            )
        })
        .collect();
    let operation = Operation::create(
        OperationData {
            flow: Flow::Expense,
            date: today,
            paid: None,
            amount: Money::new(80_000, Currency::Amd),
            rate: None,
            text: Line::new("Хостинг").expect("текст"),
            client: None,
            supplier: Line::new("«Վեբ» ՍՊԸ").expect("текст"),
            proof: Some(Proof::TaxInvoice),
            nature: Some(Nature::Ordinary),
            cost: None,
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        clock::now(),
    )
    .expect("годная запись");
    let merged = encode(&operation).replacen(
        r#""attachments":[]"#,
        &format!(r#""attachments":[{}]"#, files.join(",")),
        1,
    );
    let merged: Operation = decode(&merged).expect("слитая запись читается");
    assert_eq!(merged.data().attachments.len(), 11);
    assert!(
        merged
            .data()
            .attachments
            .iter()
            .all(|file| file.kind == FileKind::Pdf)
    );
    let mut writes = Writes::default();
    writes.insert(&merged);
    commit(writes).await;

    let mut wrong = Vec::new();
    let (host, mounted) = mount_at("#/ledger");
    if !wait_for(&host, "Хостинг").await {
        wrong.push("записи нет в книге".to_owned());
    }
    let entry = super::documents::row_with(&host, "ul.ledger", "Хостинг")
        .and_then(|row| row.query_selector("button.entry").ok().flatten());
    match entry {
        Some(entry) => wasm_bindgen::JsCast::unchecked_into::<HtmlElement>(entry).click(),
        None => wrong.push("строки записи нет".to_owned()),
    }
    let said = fill(
        t(lang, Key::OpFilesMerged),
        &[&i18n::integer(lang, 11), &i18n::integer(lang, 10)],
    );
    if !wait_for(&host, &said).await {
        wrong.push(format!("форма молчит о файлах: {}", text(&host, "#ledger")));
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "одиннадцать файлов: {wrong:#?}");
}

/// Файл, которого нет на этом устройстве (код изменений без кода файлов):
/// форма говорит у него, что убранный здесь, он может вернуться при обмене
/// с устройства, где он есть, — а убрать его можно: файл, который не придёт
/// никогда, иначе остался бы в записи навсегда (ревью задачи 174).
#[wasm_bindgen_test]
async fn a_file_not_here_is_named_and_can_be_removed() {
    fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let today = clock::today().expect("часы с датой");
    let missing = RecordId::random();
    let operation = Operation::create(
        OperationData {
            flow: Flow::Expense,
            date: today,
            paid: None,
            amount: Money::new(80_000, Currency::Amd),
            rate: None,
            text: Line::new("Хостинг").expect("текст"),
            client: None,
            supplier: Line::new("«Վեբ» ՍՊԸ").expect("текст"),
            proof: Some(Proof::TaxInvoice),
            nature: Some(Nature::Ordinary),
            cost: Some(Cost::Overhead),
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        clock::now(),
    )
    .expect("годная запись");
    let listed = encode(&operation).replacen(
        r#""attachments":[]"#,
        &format!(
            r#""attachments":[{{"id":"{missing}","name":"чек.pdf","kind":"pdf","size":100}}]"#
        ),
        1,
    );
    let listed: Operation = decode(&listed).expect("запись с файлом читается");
    let mut writes = Writes::default();
    writes.insert(&listed);
    commit(writes).await;

    let mut wrong = Vec::new();
    let (host, mounted) = mount_at("#/ledger");
    if !wait_for(&host, "Хостинг").await {
        wrong.push("записи нет в книге".to_owned());
    }
    let entry = super::documents::row_with(&host, "ul.ledger", "Хостинг")
        .and_then(|row| row.query_selector("button.entry").ok().flatten());
    match entry {
        Some(entry) => wasm_bindgen::JsCast::unchecked_into::<HtmlElement>(entry).click(),
        None => wrong.push("строки записи нет".to_owned()),
    }
    if !wait_for(&host, "чек.pdf").await {
        wrong.push("в форме нет файла".to_owned());
    }
    if !wait_for(&host, t(lang, Key::OpFileNotHere)).await {
        wrong.push("у файла нет слов, что его здесь нет".to_owned());
    }
    let remove = super::documents::row_with(&host, "ul.file-list", "чек.pdf")
        .and_then(|row| row.query_selector("button").ok().flatten());
    match remove {
        Some(remove) => wasm_bindgen::JsCast::unchecked_into::<HtmlElement>(remove).click(),
        None => wrong.push("у файла нет «Убрать»".to_owned()),
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить»".to_owned()),
    }
    let closed = super::documents::wait_until(|| {
        host.query_selector("fieldset.files")
            .ok()
            .flatten()
            .is_none()
    })
    .await;
    if !closed {
        wrong.push(format!("форма не сохранилась: {}", text(&host, "#ledger")));
    }
    drop(mounted);
    host.remove();
    let store = Store::open(|_| {}).await.expect("база открыта");
    let stored = store
        .read()
        .expect("чтение")
        .list::<Operation>()
        .await
        .expect("записи")
        .records;
    if stored.first().map(|op| op.data().attachments.len()) != Some(0) {
        wrong.push("файл не ушёл из записи".to_owned());
    }
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "файл не здесь: {wrong:#?}");
}
