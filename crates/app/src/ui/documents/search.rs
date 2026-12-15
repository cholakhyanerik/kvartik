//! Находки поиска в меню (задача 169): клиенты, документы и суммы — из части
//! книги, где окно читает документы и клиентов (`ledger::BookView::Search`):
//! в главном wasm — только поле меню и Ctrl K (`ui/nav.rs`), а разбор суммы,
//! сравнение и строки находок — здесь (Правило 1). Ищет ядро
//! (`kvartik_core::model::search`) по уже прочитанным спискам, без чтения
//! базы на каждый знак. Пока списки читаются — «Загрузка…», а не «ничего не
//! найдено»; не прочитались — словами хранилища, как экраны, а не
//! «Загрузкой…» без конца (0.0.292).
//!
//! Выбор открывает клиента (его форму на экране клиентов) или документ:
//! выпущенный — карточкой по его адресу `#/documents/<id>`, черновик — формой
//! на экране документов, как строка списка. Запрос после выбора очищается,
//! а меню на телефоне закрывает переход по ссылке (`ui/nav.rs`).

use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::client::Client;
use kvartik_core::model::date::Date;
use kvartik_core::model::document::Document;
use kvartik_core::model::search::{self, SHOWN};
use leptos::prelude::*;

use super::{Documents, row_title, status_look};
use crate::platform::clock;
use crate::ui::clients::Clients;
use crate::ui::route::Screen;
use crate::ui::storage::error_key;
use crate::ui::tr;

/// Что нужно находкам: запрос из поля меню, само поле и прочитанные списки.
#[derive(Clone, Copy)]
pub struct Search {
    pub lang: ReadSignal<Lang>,
    pub query: RwSignal<String>,
    pub documents: Documents,
    pub clients: Clients,
}

impl Search {
    /// Очистить запрос и поле — после выбора находки и «Отмены» части.
    pub fn clear(self) {
        self.query.set(String::new());
        // Запрос в поле не привязан (`ui/nav.rs`): поле — по его `id`.
        if let Some(input) = crate::ui::nav::search_field() {
            input.set_value("");
        }
    }
}

/// Находки под полем меню; пустой запрос — ничего.
pub fn results(search: Search) -> AnyView {
    let Search {
        lang,
        query,
        documents,
        clients,
        ..
    } = search;
    // Статус документа — на сегодня; часов с датой нет — без статуса.
    let today = clock::today();
    let done = move || search.clear();
    view! {
        <div class="menu-found" aria-live="polite">
            {move || {
                let text = query.get();
                if text.trim().is_empty() {
                    return ().into_any();
                }
                if let Some(error) = documents.failure().or_else(|| clients.failure()) {
                    return view! { <p role="alert">{tr(lang, error_key(error))}</p> }.into_any();
                }
                if !documents.ready() || !clients.ready() {
                    return view! { <p role="status">{tr(lang, Key::PartLoading)}</p> }.into_any();
                }
                let lang_now = lang.get();
                clients.with(|all_clients, _| {
                    documents.with(|all_documents, _, _| {
                        let name = |document: &Document| buyer(lang_now, document, all_clients);
                        let found = search::find(lang_now, &text, all_clients, all_documents, name);
                        if found.is_empty() {
                            return Some(view! { <p class="hint">{t(lang_now, Key::MenuSearchNothing)}</p> }.into_any());
                        }
                        let client_rows = found.clients.iter().take(SHOWN).map(|client| {
                            client_row(client, clients, done)
                        }).collect_view();
                        let document_rows = |list: &[&Document]| list.iter().take(SHOWN).map(|document| {
                            document_row(lang_now, document, &name(document), today, documents, done)
                        }).collect_view();
                        view! {
                            {group(lang_now, Key::ClientsTitle, found.clients.len(), client_rows)}
                            {group(lang_now, Key::NavDocumentsGroup, found.documents.len(), document_rows(&found.documents))}
                            {found.amounts.as_ref().map(|amounts| {
                                group(lang_now, Key::MenuSearchAmounts, amounts.len(), document_rows(amounts))
                            })}
                        }
                        .into_any()
                        .into()
                    })
                })
                .unwrap_or_else(|| ().into_any())
            }}
        </div>
    }
    .into_any()
}

/// Группа находок с заголовком; пустой нет, а сверх [`SHOWN`] — числом.
fn group(lang: Lang, title: Key, count: usize, rows: impl IntoView + 'static) -> AnyView {
    if count == 0 {
        return ().into_any();
    }
    let more = count.saturating_sub(SHOWN);
    view! {
        <section>
            <h2>{t(lang, title)}</h2>
            <ul>{rows}</ul>
            {(more > 0).then(|| view! {
                <p class="hint">{fill(t(lang, Key::MenuSearchMore), &[&i18n::integer(lang, more as i64)])}</p>
            })}
        </section>
    }
    .into_any()
}

/// Клиент — открыть его форму на экране клиентов.
fn client_row(client: &Client, clients: Clients, done: impl Fn() + Copy + 'static) -> AnyView {
    let id = client.id();
    view! {
        <li>
            <a
                class="entry"
                href=Screen::Clients.href()
                on:click=move |_| {
                    clients.open(id);
                    done();
                }
            >
                <span class="entry-title">{client.data().name.as_str().to_owned()}</span>
            </a>
        </li>
    }
    .into_any()
}

/// Документ — карточкой по адресу, черновик — формой.
fn document_row(
    lang: Lang,
    document: &Document,
    buyer: &str,
    today: Option<Date>,
    documents: Documents,
    done: impl Fn() + Copy + 'static,
) -> AnyView {
    let id = document.id();
    let issued = document.number().is_some();
    let href = if issued {
        Screen::Document(id).href()
    } else {
        Screen::Documents.href()
    };
    let total = document
        .total()
        .ok()
        .map(|sum| i18n::money(lang, sum))
        .unwrap_or_default();
    let status = today.map(|today| status_look(document.status(today)));
    view! {
        <li>
            <a
                class="entry"
                href=href
                on:click=move |_| {
                    if !issued {
                        documents.edit_draft(id);
                    }
                    done();
                }
            >
                <span class="entry-main">
                    <span class="entry-title">{row_title(lang, document)}</span>
                    <span class="entry-meta">{buyer.to_owned()}</span>
                </span>
                <span class="entry-side">
                    <span>{total}</span>
                    {status.map(|(key, class)| view! { <span class=class>{t(lang, key)}</span> })}
                </span>
            </a>
        </li>
    }
    .into_any()
}

/// Клиент документа на языке окна: у выпущенного — из копии реквизитов,
/// у черновика — из записи клиента (как строка списка, `client_label`).
fn buyer(lang: Lang, document: &Document, clients: &[Client]) -> String {
    if let Some(issued) = document.issued() {
        return issued.buyer().name.as_str().to_owned();
    }
    match clients
        .iter()
        .find(|client| client.id() == document.data().client)
    {
        Some(client) if client.is_deleted() => {
            fill(t(lang, Key::ClientGoneMark), &[client.data().name.as_str()])
        }
        Some(client) => client.data().name.as_str().to_owned(),
        None => String::new(),
    }
}
