//! Поиск в меню (задача 169): Ctrl K ставит фокус в поле с любого экрана,
//! Esc снимает его; клиент, номер и сумма находятся группами, ничего — так
//! и сказано, а выбор открывает клиента, карточку выпущенного документа или
//! форму черновика и очищает поле. Что ищет поиск, держат случаи ядра
//! (`model::search`); здесь — окно: поле, сочетание и переходы.

use kvartik_core::i18n::{Key, Lang, t};
use kvartik_core::model::client::Client;
use kvartik_core::model::document::{DocKind, Document, DocumentData, Item};
use kvartik_core::model::money::Currency;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, HtmlInputElement};

use super::documents::{commit, forget_device, fresh_base_with_client, line, profile, wait_until};
use super::{mount_at, opened, wait_for};
use crate::platform::{clock, set_hash};
use crate::store::device::Device;
use crate::store::{StoreError, Writes};
use crate::ui::clients::Clients;
use crate::ui::documents::Documents;
use crate::ui::documents::search::{Search, results};
use crate::ui::storage::error_key;

/// Счёт клиенту `client` на 1 250,00 $ (или черновик того же клиента на
/// 99,00 $): цена — в центах.
fn invoice(client: &Client, price: i64) -> DocumentData {
    let today = clock::today().expect("часы с датой");
    DocumentData {
        kind: DocKind::Invoice,
        client: client.id(),
        lang: Lang::Ru,
        currency: Currency::Usd,
        date: today,
        service_date: today,
        due: None,
        items: vec![Item {
            text: line("Разработка"),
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

fn document() -> web_sys::Document {
    web_sys::window()
        .and_then(|window| window.document())
        .expect("документ")
}

fn field() -> Option<HtmlInputElement> {
    document()
        .get_element_by_id("menu-search")
        .and_then(|element| element.dyn_into().ok())
}

/// Ввести в поле поиска, как человек: значение и событие `input`.
fn type_query(text: &str) {
    if let Some(input) = field() {
        input.set_value(text);
        let _ = input.dispatch_event(&web_sys::Event::new("input").expect("событие"));
    }
}

/// Клавиша на окне или на поле: `ctrl` — с Ctrl, `code` — физическая
/// клавиша (`KeyK` и в русской раскладке).
fn key(target: &web_sys::EventTarget, key: &str, code: &str, ctrl: bool) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_code(code);
    init.set_ctrl_key(ctrl);
    init.set_bubbles(true);
    init.set_cancelable(true);
    if let Ok(event) = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init) {
        let _ = target.dispatch_event(&event);
    }
}

fn found_text() -> String {
    document()
        .query_selector(".menu-found")
        .ok()
        .flatten()
        .and_then(|found| found.text_content())
        .unwrap_or_default()
}

/// Ссылка находки с текстом `text`.
fn found_link(text: &str) -> Option<HtmlElement> {
    let links = document().query_selector_all(".menu-found a").ok()?;
    (0..links.length())
        .filter_map(|at| links.item(at))
        .map(|node| node.unchecked_into::<HtmlElement>())
        .find(|link| {
            link.text_content()
                .is_some_and(|content| content.contains(text))
        })
}

#[wasm_bindgen_test]
async fn the_menu_search_finds_and_opens() {
    let client = fresh_base_with_client().await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let now = clock::now();
    let issued = Document::create(invoice(&client, 125_000), now)
        .expect("черновик")
        .issue(&[], 0, Some(&profile()), Some(None), &client, now)
        .expect("выпущен");
    let draft = Document::create(invoice(&client, 9_900), now).expect("черновик");
    let mut writes = Writes::default();
    writes.insert(&issued);
    writes.insert(&draft);
    commit(writes).await;
    let number = issued.number().expect("номер").to_string();

    let (host, mounted) = mount_at("#/ledger");
    let mut wrong = Vec::new();
    if !opened(&host, lang).await {
        wrong.push("база не открылась".to_owned());
    }

    // Ctrl K — фокус в поле с любого экрана (здесь — с книги).
    let window: web_sys::EventTarget = web_sys::window().expect("окно").into();
    key(&window, "k", "KeyK", true);
    let focused = || {
        document()
            .active_element()
            .is_some_and(|active| active.id() == "menu-search")
    };
    if !wait_until(focused).await {
        wrong.push("Ctrl K не поставил фокус в поиск".to_owned());
    }

    // Клиент — по части названия, без регистра; его документы — тоже.
    type_query("acme");
    let clients_title = t(lang, Key::ClientsTitle);
    if !wait_until(|| found_text().contains(clients_title) && found_text().contains("Acme Inc."))
        .await
    {
        wrong.push(format!("клиент не нашёлся: «{}»", found_text()));
    }
    if !found_text().contains(&number) {
        wrong.push(format!("документ клиента не нашёлся: «{}»", found_text()));
    }
    // Сумма — по правилам языка окна: «1 250» — 1 250,00 $.
    type_query("1 250");
    let amounts = t(lang, Key::MenuSearchAmounts);
    if !wait_until(|| found_text().contains(amounts) && found_text().contains(&number)).await {
        wrong.push(format!("сумма не нашлась: «{}»", found_text()));
    }
    // Ничего — словами.
    type_query("нет такого");
    if !wait_until(|| found_text().contains(t(lang, Key::MenuSearchNothing))).await {
        wrong.push(format!(
            "«ничего не найдено» не сказано: «{}»",
            found_text()
        ));
    }

    // Esc в поле снимает фокус.
    if let Some(input) = field() {
        key(&input.into(), "Escape", "Escape", false);
    }
    if !wait_until(|| !focused()).await {
        wrong.push("Esc не снял фокус с поиска".to_owned());
    }

    // Выбор клиента — его форма на экране клиентов, поле — пустое.
    type_query("Acme");
    let _ = wait_until(|| found_link("Acme Inc.").is_some()).await;
    match found_link("Acme Inc.") {
        Some(link) => link.click(),
        None => wrong.push("нет ссылки на клиента".to_owned()),
    }
    let client_form = || {
        document()
            .query_selector_all("#clients input")
            .ok()
            .is_some_and(|inputs| {
                (0..inputs.length()).any(|at| {
                    inputs
                        .item(at)
                        .and_then(|node| node.dyn_into::<HtmlInputElement>().ok())
                        .is_some_and(|input| input.value() == "Acme Inc.")
                })
            })
    };
    if !wait_until(client_form).await {
        wrong.push("выбор клиента не открыл его форму".to_owned());
    }
    if field().is_some_and(|input| !input.value().is_empty()) {
        wrong.push("после выбора поле поиска не очистилось".to_owned());
    }

    // Выбор выпущенного — его карточка по адресу.
    type_query(&number);
    let _ = wait_until(|| found_link(&number).is_some()).await;
    match found_link(&number) {
        Some(link) => link.click(),
        None => wrong.push("нет ссылки на счёт".to_owned()),
    }
    let card = format!("#/documents/{}", issued.id());
    let at_card = || {
        web_sys::window()
            .and_then(|window| window.location().hash().ok())
            .is_some_and(|hash| hash == card)
    };
    if !wait_until(at_card).await {
        wrong.push("выбор счёта не открыл его карточку".to_owned());
    }

    // Выбор черновика — его форма. Ждать — его строку: прежние находки
    // стоят, пока окно не перерисовало новые.
    type_query("99");
    let _ = wait_until(|| found_link("99,00").is_some()).await;
    match found_link("99,00") {
        Some(link) => link.click(),
        None => wrong.push(format!("нет ссылки на черновик: «{}»", found_text())),
    }
    if !wait_for(&host, t(lang, Key::DocSaveDraft)).await {
        wrong.push("выбор черновика не открыл его форму".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "поиск в меню: {wrong:#?}");
}

/// Документы не прочитались (сбой хранилища): находки говорят это словами
/// хранилища, как экраны, а не «Загрузкой…» без конца (0.0.292; до неё
/// поиск ждал прочитанных списков вечно). Находки — сами по себе, без окна:
/// настоящая IndexedDB так не отказывает, и сбой ставит тест (`Documents::fail`).
#[wasm_bindgen_test]
async fn the_menu_search_names_a_read_failure() {
    let lang = Lang::Ru;
    let host: HtmlElement = document()
        .create_element("div")
        .expect("создаётся")
        .unchecked_into();
    document()
        .body()
        .expect("есть <body>")
        .append_child(&host)
        .expect("вставляется");
    let documents = Documents::new();
    let clients = Clients::new();
    documents.fail(StoreError::Unavailable);
    let mounted = leptos::mount::mount_to(host.clone(), move || {
        let (lang, _) = leptos::prelude::signal(lang);
        let query = leptos::prelude::RwSignal::new("acme".to_owned());
        results(Search {
            lang,
            query,
            documents,
            clients,
        })
    });
    let said = wait_for(&host, t(lang, error_key(StoreError::Unavailable))).await;
    let loading = host
        .text_content()
        .is_some_and(|content| content.contains(t(lang, Key::PartLoading)));
    drop(mounted);
    host.remove();
    assert!(
        said && !loading,
        "сбой чтения — не словами хранилища, а «Загрузкой…» или ничем"
    );
}
