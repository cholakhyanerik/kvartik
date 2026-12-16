//! Поиск в меню программы (задача 169): клиенты, документы и суммы — одним
//! запросом с любого экрана, по Ctrl K (на Mac — Cmd K). Ищет по уже
//! прочитанным спискам окна, без чтения базы на каждый знак (Правило 1).
//!
//! - Клиенты — часть названия, как список клиентов ([`Client::find`]):
//!   без учёта регистра, «ё» и «և».
//! - Документы — часть номера или названия клиента, как поиск над списком
//!   документов ([`Document::matches`]); удалённые черновики — нет,
//!   аннулированные — да: это тоже документы, и их ищут.
//! - Суммы — итог документа: запрос разбирается по правилам языка окна, как
//!   поле суммы (`i18n::parse_money`; ловушка «Ввод суммы не угадывается»,
//!   `.claude/rules/pitfalls/core.md`), в валюте каждого документа: «1 250»
//!   находит и 1 250 ֏, и 1 250,00 $. Не разобралось ни в одной валюте —
//!   это не сумма, и группы сумм нет вовсе: «не сумма» — не 0 ֏ (Правило 6,
//!   «нет значения»).
//!
//! Порядок — как у списков: клиенты по алфавиту ([`Client::find`]),
//! документы — новые первыми (по дате документа, а при равной — по
//! идентификатору: порядок не меняется от чтения к чтению).

use super::client::Client;
use super::document::Document;
use super::money::{Currency, Money};
use crate::i18n::{Lang, parse_money};

/// Сколько находок группы показывает меню; остальные — числом. Колонка меню
/// узкая (17rem), и длинный список увёл бы разделы за край, а каждая строка —
/// работа на каждый знак (Правило 1, «Накопители ограничены»).
pub const SHOWN: usize = 5;

/// Находки запроса: все, по группам. Сколько показать — решает окно
/// ([`SHOWN`]).
#[derive(Debug, Default)]
pub struct Found<'a> {
    /// Живые клиенты с запросом в названии.
    pub clients: Vec<&'a Client>,
    /// Документы с запросом в номере или в названии клиента.
    pub documents: Vec<&'a Document>,
    /// Документы, итог которых — запрос суммой; `None` — запрос не сумма.
    pub amounts: Option<Vec<&'a Document>>,
}

impl Found<'_> {
    /// Ничего не найдено — ни в одной группе.
    pub fn is_empty(&self) -> bool {
        self.clients.is_empty()
            && self.documents.is_empty()
            && self.amounts.as_ref().is_none_or(Vec::is_empty)
    }
}

/// Найти `query` в клиентах и документах. `client_name` — название клиента
/// документа на языке окна, как его показывает список (у черновика оно ещё
/// в записи клиента, а не в документе). Пустой запрос — ничего: меню без
/// запроса показывает разделы, а не всех клиентов.
pub fn find<'a>(
    lang: Lang,
    query: &str,
    clients: &'a [Client],
    documents: &'a [Document],
    client_name: impl Fn(&Document) -> String,
) -> Found<'a> {
    let query = query.trim();
    if query.is_empty() {
        return Found::default();
    }
    let mut live: Vec<&Document> = documents.iter().filter(|d| !d.is_deleted()).collect();
    live.sort_by(|a, b| b.data().date.cmp(&a.data().date).then(a.id().cmp(&b.id())));
    let found_documents = live
        .iter()
        .copied()
        .filter(|document| document.matches(query, &client_name(document)))
        .collect();
    let amounts = amount(lang, query).map(|sum| {
        live.iter()
            .copied()
            .filter(|document| {
                let currency = document.data().currency;
                sum(currency).is_some_and(|sum| document.total().is_ok_and(|total| total == sum))
            })
            .collect()
    });
    Found {
        clients: Client::find(clients, query),
        documents: found_documents,
        amounts,
    }
}

/// Запрос суммой: в какой валюте как он читается — по правилам языка окна.
/// `None` — не читается суммой ни в одной валюте. Валюты — все, что знает
/// программа: `match` без `_` поймает новую.
fn amount(lang: Lang, query: &str) -> Option<impl Fn(Currency) -> Option<Money>> {
    let read = move |currency: Currency| -> Option<Money> {
        match currency {
            Currency::Amd | Currency::Usd | Currency::Eur => {
                parse_money(lang, query, currency).ok()
            }
        }
    };
    let parsed = [Currency::Amd, Currency::Usd, Currency::Eur].map(read);
    // Ноль и меньше — не итог документа: «0» в поиске — не сумма.
    parsed
        .iter()
        .flatten()
        .any(|sum| sum.minor() > 0)
        .then_some(move |currency: Currency| {
            let index = match currency {
                Currency::Amd => 0,
                Currency::Usd => 1,
                Currency::Eur => 2,
            };
            parsed[index].filter(|sum| sum.minor() > 0)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::client::ClientData;
    use crate::model::date::Date;
    use crate::model::document::{DocKind, DocumentData, Item};
    use crate::model::profile::ProfileData;
    use crate::model::record::Timestamp;
    use crate::model::text::{Line, Lines};

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_unix_millis(millis)
    }

    fn line(text: &str) -> Line {
        Line::new(text).expect("в тесте — годный текст")
    }

    fn client(name: &str) -> Client {
        let data = ClientData {
            name: line(name),
            country: None,
            address: Lines::default(),
            tin: None,
            tax_id: Line::default(),
            currency: Some(Currency::Amd),
            lang: Some(Lang::Ru),
            payment_days: None,
        };
        Client::create(data, at(1_000)).expect("годный клиент")
    }

    /// Черновик счёта клиенту на день `day` декабря 2026 года: одна строка
    /// `price` в младших единицах `currency`.
    fn draft(client: &Client, day: u8, price: i64, currency: Currency) -> Document {
        let date = Date::new(2026, 12, day).expect("день есть");
        let data = DocumentData {
            kind: DocKind::Invoice,
            client: client.id(),
            lang: Lang::Ru,
            currency,
            date,
            service_date: date,
            due: None,
            items: vec![Item {
                text: line("Услуги"),
                quantity_e3: 1_000,
                price,
            }],
            basis: None,
            recurring: None,
            rate: None,
            activity: None,
            income_kind: None,
            basis_issue: None,
        };
        Document::create(data, at(2_000)).expect("годный черновик")
    }

    fn issued(document: Document, client: &Client, documents: &[Document]) -> Document {
        let mut profile = ProfileData::default();
        profile.name.ru = line("ИП Арам Петросян");
        document
            .issue(documents, 0, Some(&profile), Some(None), client, at(3_000))
            .expect("выпускается")
    }

    /// Клиенты «Ёлка Studio», «Երևան Soft», «Acme» (удалён) и документы:
    /// [0] счёт № 2026-001 «Ёлке» 1 декабря — 1 250 ֏;
    /// [1] счёт № 2026-002 «Երևան Soft» 5 декабря — 1 250,00 $, аннулирован;
    /// [2] черновик «Ёлке» 10 декабря — 1,25 $;
    /// [3] черновик «Երևան Soft» 12 декабря — 99 ֏, удалён.
    fn base() -> (Vec<Client>, Vec<Document>) {
        let elka = client("Ёлка Studio");
        let yerevan = client("Երևան Soft");
        let gone = client("Acme").delete(at(4_000)).expect("удаляется");
        let first = issued(draft(&elka, 1, 1_250, Currency::Amd), &elka, &[]);
        let second = issued(
            draft(&yerevan, 5, 125_000, Currency::Usd),
            &yerevan,
            std::slice::from_ref(&first),
        )
        .annul(Date::new(2026, 12, 6).expect("день"), at(5_000))
        .expect("аннулируется")
        .expect("аннулирован");
        let third = draft(&elka, 10, 125, Currency::Usd);
        let fourth = draft(&yerevan, 12, 99, Currency::Amd)
            .delete(at(6_000))
            .expect("удаляется")
            .expect("удалён");
        (
            vec![elka, yerevan, gone],
            vec![first, second, third, fourth],
        )
    }

    fn names(found: &[&Client]) -> Vec<String> {
        found
            .iter()
            .map(|c| c.data().name.as_str().to_owned())
            .collect()
    }

    fn picked(found: &[&Document], documents: &[Document]) -> Vec<usize> {
        found
            .iter()
            .map(|d| {
                documents
                    .iter()
                    .position(|x| x.id() == d.id())
                    .expect("из базы")
            })
            .collect()
    }

    fn buyer(clients: &[Client]) -> impl Fn(&Document) -> String + '_ {
        move |document| {
            clients
                .iter()
                .find(|c| c.id() == document.data().client)
                .map(|c| c.data().name.as_str().to_owned())
                .unwrap_or_default()
        }
    }

    #[test]
    fn clients_documents_and_amounts_are_found_by_hand() {
        let (clients, documents) = base();
        let mut wrong = Vec::new();
        let mut case = |lang: Lang,
                        query: &str,
                        want_clients: &[&str],
                        want_documents: &[usize],
                        want_amounts: Option<&[usize]>| {
            let found = find(lang, query, &clients, &documents, buyer(&clients));
            let got = (
                names(&found.clients),
                picked(&found.documents, &documents),
                found.amounts.as_deref().map(|a| picked(a, &documents)),
            );
            let want = (
                want_clients
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect::<Vec<_>>(),
                want_documents.to_vec(),
                want_amounts.map(<[usize]>::to_vec),
            );
            if got != want {
                wrong.push(format!("{lang:?} «{query}»: {got:?}, ждали {want:?}"));
            }
        };
        // Пустой запрос — ничего.
        case(Lang::Ru, "  ", &[], &[], None);
        // Название — без регистра и «ё»; документы клиента — новые первыми,
        // удалённого черновика нет, аннулированный — есть.
        case(Lang::Ru, "елка", &["Ёлка Studio"], &[2, 0], None);
        // «և» — как «եւ», и в названии клиента, и в запросе.
        case(Lang::Am, "Երեւան", &["Երևան Soft"], &[1], None);
        // Удалённого клиента нет.
        case(Lang::En, "acme", &[], &[], None);
        // Часть номера — с дефисом это не сумма.
        case(Lang::Ru, "2026-00", &[], &[1, 0], None);
        // «1 250» — 1 250 ֏ и 1 250,00 $; по-английски — «1,250».
        case(Lang::Ru, "1 250", &[], &[], Some(&[1, 0]));
        case(Lang::En, "1,250", &[], &[], Some(&[1, 0]));
        // «1,25» по-русски — 1,25 $; в драмах сотых нет — не 125 ֏.
        case(Lang::Ru, "1,25", &[], &[], Some(&[2]));
        // Не сумма и ноль — группы сумм нет вовсе; «0» — часть номеров.
        case(Lang::Ru, "Studio", &["Ёлка Studio"], &[2, 0], None);
        case(Lang::Ru, "0", &[], &[1, 0], None);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn nothing_found_is_empty() {
        let (clients, documents) = base();
        assert!(
            find(
                Lang::Ru,
                "нет такого",
                &clients,
                &documents,
                buyer(&clients)
            )
            .is_empty()
        );
        assert!(!find(Lang::Ru, "1 250", &clients, &documents, buyer(&clients)).is_empty());
    }
}
