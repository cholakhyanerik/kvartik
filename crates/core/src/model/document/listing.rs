//! Как показать список счетов и актов (задача 168, этап 3; стр. 13 дизайна
//! «Kvartik Night»): вид — все, счета, акты, черновики — со счётчиками,
//! статус, период и порядок, и выбор, который помнит устройство. Здесь — что
//! проверяется без браузера; поиск — по-прежнему `Document::matches`.
//!
//! Период — по дате документа, как и месяцы списка: квартал налога считается
//! по дню услуги, но список — это документы, а не доход (`ledger`).
//! «Все», «Счета», «Акты» и «Черновики» не пересекаются (стр. 13: «Все 12 ·
//! Счета 7 · Акты 4 · Черновики 1»): счёт — выпущенный, черновик — свой вид.

use std::cmp::Reverse;

use super::{DocKind, Document, Status};
use crate::model::date::{Date, Quarter};
use crate::model::text::fold;

/// Вид документов списка.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    All,
    /// Выпущенные счета.
    Invoices,
    /// Выпущенные акты.
    Acts,
    /// Черновики обоих видов.
    Drafts,
}

impl View {
    /// По порядку на экране.
    pub const ALL: [View; 4] = [View::All, View::Invoices, View::Acts, View::Drafts];

    /// Документ этого вида.
    pub fn holds(self, document: &Document) -> bool {
        let issued = document.issued().is_some();
        match self {
            View::All => true,
            View::Invoices => issued && document.data().kind == DocKind::Invoice,
            View::Acts => issued && document.data().kind == DocKind::Act,
            View::Drafts => !issued,
        }
    }
}

/// Какие статусы показать.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wanted {
    Any,
    /// Не оплачены целиком: не оплачен, оплачен частично, просрочен — как
    /// «Ждут оплаты» на главном (`Document::awaiting`).
    Awaiting,
    Overdue,
    Paid,
    Annulled,
}

impl Wanted {
    pub const ALL: [Wanted; 5] = [
        Wanted::Any,
        Wanted::Awaiting,
        Wanted::Overdue,
        Wanted::Paid,
        Wanted::Annulled,
    ];

    /// Документ в этом статусе на день `today`.
    pub fn holds(self, document: &Document, today: Date) -> bool {
        let status = document.status(today);
        match self {
            Wanted::Any => true,
            Wanted::Awaiting => matches!(
                status,
                Status::Unpaid | Status::PartlyPaid | Status::Overdue
            ),
            Wanted::Overdue => status == Status::Overdue,
            Wanted::Paid => status == Status::Paid,
            Wanted::Annulled => status == Status::Annulled,
        }
    }
}

/// Период списка — по дате документа.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Period {
    /// Без границ — как список до этапа 3.
    All,
    ThisQuarter,
    LastQuarter,
    ThisYear,
    /// Свой период: первый и последний день, оба входят.
    Between(Date, Date),
}

impl Period {
    /// Первый и последний день на день `today`; `None` — без границ или
    /// часы без даты (тогда «этот квартал» не узнать, и список — целиком,
    /// а не пустой).
    pub fn span(self, today: Option<Date>) -> Option<(Date, Date)> {
        let quarter = |quarter: Quarter| (quarter.first_day(), quarter.last_day());
        match self {
            Period::All => None,
            Period::ThisQuarter => today.map(|today| quarter(today.quarter())),
            Period::LastQuarter => today
                .and_then(|today| today.quarter().previous())
                .map(quarter),
            Period::ThisYear => today.and_then(|today| {
                let year = today.year();
                Some((Date::new(year, 1, 1)?, Date::new(year, 12, 31)?))
            }),
            Period::Between(from, until) => Some((from.min(until), from.max(until))),
        }
    }

    /// Документ в периоде.
    pub fn holds(self, document: &Document, today: Option<Date>) -> bool {
        self.span(today).is_none_or(|(from, until)| {
            let date = document.data().date;
            from <= date && date <= until
        })
    }
}

/// Порядок списка.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    /// Свежие сверху — как список до этапа 3 (`Document::by_date`).
    Newest,
    Oldest,
    /// Итог в драмах по курсу документа: документ в валюте без курса — в
    /// конце, его в драмах не сравнить.
    AmountDown,
    AmountUp,
    /// По клиенту, А–Я, без учёта регистра, «ё» и «և».
    Client,
    /// Срок оплаты ближе — выше; без срока — в конце.
    Due,
}

impl Sort {
    pub const ALL: [Sort; 6] = [
        Sort::Newest,
        Sort::Oldest,
        Sort::AmountDown,
        Sort::AmountUp,
        Sort::Client,
        Sort::Due,
    ];

    /// Код в записи устройства — навсегда.
    const fn code(self) -> &'static str {
        match self {
            Sort::Newest => "new",
            Sort::Oldest => "old",
            Sort::AmountDown => "sum-down",
            Sort::AmountUp => "sum-up",
            Sort::Client => "client",
            Sort::Due => "due",
        }
    }
}

/// Что показать: вид, статус, период — и сегодня. Поиск — отдельно
/// (`Document::matches`): название клиента знает окно.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Filter {
    pub view: View,
    pub wanted: Wanted,
    pub period: Period,
    /// Сегодня; часы без даты — статус по дате самого документа, как
    /// в строке списка, а «этот квартал» — без границ.
    pub today: Option<Date>,
}

impl Filter {
    /// Документ проходит всё, кроме вида.
    fn holds_besides_view(&self, document: &Document) -> bool {
        let today = self.today.unwrap_or(document.data().date);
        self.wanted.holds(document, today) && self.period.holds(document, self.today)
    }

    /// Документ проходит фильтр.
    pub fn holds(&self, document: &Document) -> bool {
        self.view.holds(document) && self.holds_besides_view(document)
    }

    /// Сколько живых документов каждого вида [`View::ALL`] прошло статус
    /// и период — счётчики у видов (стр. 13); `extra` — ещё условие окна
    /// (поиск).
    pub fn counts<'a>(
        &self,
        documents: impl IntoIterator<Item = &'a Document>,
        extra: impl Fn(&Document) -> bool,
    ) -> [usize; 4] {
        let mut counts = [0; 4];
        for document in documents {
            if document.is_deleted() || !self.holds_besides_view(document) || !extra(document) {
                continue;
            }
            for (at, view) in View::ALL.iter().enumerate() {
                if view.holds(document) {
                    counts[at] += 1;
                }
            }
        }
        counts
    }
}

/// Живые документы по порядку `sort`; при равенстве — свежие сверху, как
/// `Document::by_date`. `client` — название клиента документа на языке окна.
pub fn sorted(
    documents: &[Document],
    sort: Sort,
    client: impl Fn(&Document) -> String,
) -> Vec<&Document> {
    let mut listed = Document::by_date(documents);
    match sort {
        Sort::Newest => {}
        Sort::Oldest => listed.reverse(),
        // Сортировка устойчива: внутри равных остаётся порядок «свежие сверху».
        Sort::AmountDown => listed.sort_by_key(|document| {
            let amd = document.data().total_lumas().ok();
            (amd.is_none(), amd.map(Reverse))
        }),
        Sort::AmountUp => listed.sort_by_key(|document| {
            let amd = document.data().total_lumas().ok();
            (amd.is_none(), amd)
        }),
        Sort::Client => listed.sort_by_cached_key(|document| fold(&client(document))),
        Sort::Due => listed.sort_by_key(|document| {
            let due = document.data().due;
            (due.is_none(), due)
        }),
    }
    listed
}

/// Документы по месяцам их даты, порядок внутри месяца — тот же. Месяцы —
/// свежие сверху, а у «сначала старые» — старые сверху.
pub fn by_month<'a>(listed: &[&'a Document], sort: Sort) -> Vec<((u16, u8), Vec<&'a Document>)> {
    let mut months: Vec<((u16, u8), Vec<&'a Document>)> = Vec::new();
    for &document in listed {
        let date = document.data().date;
        let month = (date.year(), date.month());
        match months.iter_mut().find(|(known, _)| *known == month) {
            Some((_, list)) => list.push(document),
            None => months.push((month, vec![document])),
        }
    }
    if sort == Sort::Oldest {
        months.sort_by_key(|(month, _)| *month);
    } else {
        months.sort_by_key(|(month, _)| Reverse(*month));
    }
    months
}

/// Как устройство видит список (стр. 13: «выбор — запись устройства»):
/// период, порядок и по месяцам ли. Вид и статус — нет: это вопрос
/// на минуту, и список, открытый уже суженным, прятал бы документы.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Look {
    pub period: Period,
    pub sort: Sort,
    pub by_month: bool,
}

impl Default for Look {
    /// Как список до этапа 3: всё, свежие сверху, по месяцам.
    fn default() -> Self {
        Self {
            period: Period::All,
            sort: Sort::Newest,
            by_month: true,
        }
    }
}

impl Look {
    /// Из записи устройства: слова через пробел, незнакомые — мимо
    /// (запись прежней или будущей версии не ломает список).
    pub fn read(record: &str) -> Self {
        let mut look = Self::default();
        for word in record.split(' ') {
            if let Some(sort) = Sort::ALL.into_iter().find(|sort| sort.code() == word) {
                look.sort = sort;
                continue;
            }
            look.period = match word {
                "all" => Period::All,
                "quarter" => Period::ThisQuarter,
                "last-quarter" => Period::LastQuarter,
                "year" => Period::ThisYear,
                "flat" => {
                    look.by_month = false;
                    continue;
                }
                "months" => {
                    look.by_month = true;
                    continue;
                }
                _ => match between(word) {
                    Some(period) => period,
                    None => continue,
                },
            };
        }
        look
    }

    /// Запись устройства.
    pub fn write(&self) -> String {
        let period = match self.period {
            Period::All => "all".to_owned(),
            Period::ThisQuarter => "quarter".to_owned(),
            Period::LastQuarter => "last-quarter".to_owned(),
            Period::ThisYear => "year".to_owned(),
            Period::Between(from, until) => format!("between:{}:{}", from.iso(), until.iso()),
        };
        let grouping = if self.by_month { "months" } else { "flat" };
        format!("{period} {} {grouping}", self.sort.code())
    }
}

/// «between:2026-10-01:2026-12-31» — свой период.
fn between(word: &str) -> Option<Period> {
    let mut parts = word.strip_prefix("between:")?.split(':');
    let from = Date::from_iso(parts.next()?)?;
    let until = Date::from_iso(parts.next()?)?;
    parts
        .next()
        .is_none()
        .then_some(Period::Between(from, until))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::model::client::{Client, ClientData};
    use crate::model::document::{DocumentData, Item, Payment};
    use crate::model::money::{Currency, ExchangeRate, RateSource};
    use crate::model::profile::ProfileData;
    use crate::model::record::Timestamp;
    use crate::model::text::{Line, Lines};

    fn day(year: u16, month: u8, day: u8) -> Date {
        Date::new(year, month, day).expect("в тесте — существующая дата")
    }

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_unix_millis(millis)
    }

    fn line(text: &str) -> Line {
        Line::new(text).expect("в тесте — годный текст")
    }

    fn client() -> Client {
        let data = ClientData {
            name: line("Acme"),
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

    fn profile() -> ProfileData {
        let mut data = ProfileData::default();
        data.name.ru = line("ИП Арам Петросян");
        data
    }

    /// Черновик вида `kind` на день `date`: одна строка `price` в младших
    /// единицах `currency`, срок `due`.
    fn draft(
        client: &Client,
        kind: DocKind,
        date: Date,
        price: i64,
        currency: Currency,
        due: Option<Date>,
    ) -> Document {
        let data = DocumentData {
            kind,
            client: client.id(),
            lang: Lang::Ru,
            currency,
            date,
            service_date: date,
            due,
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

    fn issue(document: Document, client: &Client, documents: &[Document]) -> Document {
        document
            .issue(
                documents,
                0,
                Some(&profile()),
                Some(None),
                client,
                at(3_000),
            )
            .expect("выпускается")
    }

    /// Пять документов осени 2026 года, сегодня — 15 декабря:
    /// [0] счёт 1 октября, 100 000 ֏, срок 10 октября, не оплачен — просрочен;
    /// [1] счёт 20 ноября, 50 000 ֏, срок 30 декабря, оплачен целиком;
    /// [2] акт 30 ноября, 300 000 ֏;
    /// [3] черновик счёта 12 декабря, 20 000 ֏;
    /// [4] счёт 5 декабря, 1 000,00 $ без курса, срок 20 декабря, аннулирован 6-го.
    fn autumn() -> Vec<Document> {
        let client = client();
        let client = &client;
        let mut documents = Vec::new();
        let first = issue(
            draft(
                client,
                DocKind::Invoice,
                day(2026, 10, 1),
                100_000,
                Currency::Amd,
                Some(day(2026, 10, 10)),
            ),
            client,
            &documents,
        );
        documents.push(first);
        let paid = issue(
            draft(
                client,
                DocKind::Invoice,
                day(2026, 11, 20),
                50_000,
                Currency::Amd,
                Some(day(2026, 12, 30)),
            ),
            client,
            &documents,
        )
        .add_payment(
            Payment {
                date: day(2026, 11, 25),
                amount: 50_000,
            },
            at(4_000),
        )
        .expect("оплата");
        documents.push(paid);
        let act = issue(
            draft(
                client,
                DocKind::Act,
                day(2026, 11, 30),
                300_000,
                Currency::Amd,
                None,
            ),
            client,
            &documents,
        );
        documents.push(act);
        documents.push(draft(
            client,
            DocKind::Invoice,
            day(2026, 12, 12),
            20_000,
            Currency::Amd,
            None,
        ));
        let dollars = issue(
            draft(
                client,
                DocKind::Invoice,
                day(2026, 12, 5),
                100_000,
                Currency::Usd,
                Some(day(2026, 12, 20)),
            ),
            client,
            &documents,
        )
        .annul(day(2026, 12, 6), at(5_000))
        .expect("аннулируется")
        .expect("был действующим");
        documents.push(dollars);
        documents
    }

    const TODAY: Option<Date> = Date::new(2026, 12, 15);

    fn picked(documents: &[Document], filter: Filter) -> Vec<usize> {
        documents
            .iter()
            .enumerate()
            .filter(|(_, document)| filter.holds(document))
            .map(|(at, _)| at)
            .collect()
    }

    fn filter(view: View, wanted: Wanted, period: Period) -> Filter {
        Filter {
            view,
            wanted,
            period,
            today: TODAY,
        }
    }

    /// Виды не пересекаются, статусы — словами главного, период — по дате
    /// документа. Ожидаемое выписано по описанию [`autumn`] руками.
    #[test]
    fn views_statuses_and_periods_pick_by_hand() {
        let documents = autumn();
        let mut wrong = Vec::new();
        let cases = [
            (
                filter(View::All, Wanted::Any, Period::All),
                vec![0, 1, 2, 3, 4],
            ),
            (
                filter(View::Invoices, Wanted::Any, Period::All),
                vec![0, 1, 4],
            ),
            (filter(View::Acts, Wanted::Any, Period::All), vec![2]),
            (filter(View::Drafts, Wanted::Any, Period::All), vec![3]),
            (filter(View::All, Wanted::Awaiting, Period::All), vec![0]),
            (filter(View::All, Wanted::Overdue, Period::All), vec![0]),
            (filter(View::All, Wanted::Paid, Period::All), vec![1]),
            (filter(View::All, Wanted::Annulled, Period::All), vec![4]),
            (
                filter(View::All, Wanted::Any, Period::ThisQuarter),
                vec![0, 1, 2, 3, 4],
            ),
            (filter(View::All, Wanted::Any, Period::LastQuarter), vec![]),
            (
                filter(View::All, Wanted::Any, Period::ThisYear),
                vec![0, 1, 2, 3, 4],
            ),
            (
                filter(
                    View::All,
                    Wanted::Any,
                    Period::Between(day(2026, 11, 20), day(2026, 11, 30)),
                ),
                vec![1, 2],
            ),
            // Свой период, введённый задом наперёд, — тот же период.
            (
                filter(
                    View::All,
                    Wanted::Any,
                    Period::Between(day(2026, 12, 31), day(2026, 12, 5)),
                ),
                vec![3, 4],
            ),
        ];
        for (filter, expected) in cases {
            let got = picked(&documents, filter);
            if got != expected {
                wrong.push(format!("{filter:?}: {got:?}, а ждали {expected:?}"));
            }
        }
        // Счётчики — по виду, при статусе и периоде; удалённый не считается.
        let mut with_deleted = documents.clone();
        let gone = draft(
            &client(),
            DocKind::Act,
            day(2026, 12, 1),
            1,
            Currency::Amd,
            None,
        )
        .delete(at(6_000))
        .expect("черновик удаляется")
        .expect("был живым");
        with_deleted.push(gone);
        let counts = filter(View::Drafts, Wanted::Any, Period::All).counts(&with_deleted, |_| true);
        if counts != [5, 3, 1, 1] {
            wrong.push(format!("счётчики: {counts:?}, а ждали [5, 3, 1, 1]"));
        }
        let counts = filter(
            View::All,
            Wanted::Any,
            Period::Between(day(2026, 11, 1), day(2026, 11, 30)),
        )
        .counts(&documents, |_| true);
        if counts != [2, 1, 1, 0] {
            wrong.push(format!("счётчики ноября: {counts:?}, а ждали [2, 1, 1, 0]"));
        }
        // Часы без даты: «этот квартал» — без границ, а не пустой список.
        let blind = Filter {
            today: None,
            ..filter(View::All, Wanted::Any, Period::ThisQuarter)
        };
        if picked(&documents, blind).len() != 5 {
            wrong.push("часы без даты спрятали документы".to_owned());
        }
        assert!(wrong.is_empty(), "фильтр списка: {wrong:#?}");
    }

    /// Порядки — выписаны руками по описанию [`autumn`]; у суммы документ
    /// в долларах без курса — в конце, а с курсом встаёт по драмам.
    #[test]
    fn sorts_order_by_hand() {
        let mut documents = autumn();
        let names = ["Бета", "альфа", "Гамма", "Ёлка", "Вега"];
        let label = |documents: &[Document]| {
            let ids: Vec<_> = documents.iter().map(Document::id).collect();
            move |document: &Document| {
                let at = ids.iter().position(|id| *id == document.id()).unwrap_or(0);
                names[at].to_owned()
            }
        };
        let order = |documents: &[Document], sort: Sort| {
            let ids: Vec<_> = documents.iter().map(Document::id).collect();
            sorted(documents, sort, label(documents))
                .iter()
                .map(|document| ids.iter().position(|id| *id == document.id()).unwrap_or(99))
                .collect::<Vec<_>>()
        };
        let mut wrong = Vec::new();
        let cases = [
            (Sort::Newest, vec![3, 4, 2, 1, 0]),
            (Sort::Oldest, vec![0, 1, 2, 4, 3]),
            (Sort::AmountDown, vec![2, 0, 1, 3, 4]),
            (Sort::AmountUp, vec![3, 1, 0, 2, 4]),
            // альфа, Бета, Вега, Гамма, Ёлка: «ё» — как «е», после «Г».
            (Sort::Client, vec![1, 0, 4, 2, 3]),
            // 10.10, 20.12, 30.12, потом без срока — свежие сверху.
            (Sort::Due, vec![0, 4, 1, 3, 2]),
        ];
        for (sort, expected) in cases {
            let got = order(&documents, sort);
            if got != expected {
                wrong.push(format!("{sort:?}: {got:?}, а ждали {expected:?}"));
            }
        }
        // Курс 400,0000 ֏ за доллар: 1 000,00 $ — 400 000 ֏, больше акта.
        // Черновик с курсом на месте документа в долларах без курса.
        let rate = ExchangeRate::new(
            Currency::Usd,
            4_000_000,
            day(2026, 12, 5),
            RateSource::Manual,
        )
        .expect("курс");
        let mut data = documents[4].data().clone();
        data.rate = Some(rate);
        documents[4] = Document::create(data, at(7_000)).expect("годный черновик");
        let got = order(&documents, Sort::AmountDown);
        if got != vec![4, 2, 0, 1, 3] {
            wrong.push(format!("сумма с курсом: {got:?}, а ждали [4, 2, 0, 1, 3]"));
        }
        assert!(wrong.is_empty(), "порядок списка: {wrong:#?}");
    }

    /// Месяцы — свежие сверху, у «сначала старые» — старые; порядок внутри
    /// месяца — порядок списка.
    #[test]
    fn months_keep_the_order_inside() {
        let documents = autumn();
        let listed = sorted(&documents, Sort::AmountDown, |_| String::new());
        let months: Vec<_> = by_month(&listed, Sort::AmountDown)
            .into_iter()
            .map(|(month, list)| (month, list.len()))
            .collect();
        assert_eq!(
            months,
            vec![((2026, 12), 2), ((2026, 11), 2), ((2026, 10), 1)]
        );
        let listed = sorted(&documents, Sort::Oldest, |_| String::new());
        let first = by_month(&listed, Sort::Oldest)
            .first()
            .map(|(month, _)| *month);
        assert_eq!(first, Some((2026, 10)));
    }

    /// Запись устройства читается тем же, чем пишется; незнакомое слово —
    /// мимо, пустая запись — как список до этапа 3.
    #[test]
    fn the_look_round_trips() {
        let looks = [
            Look::default(),
            Look {
                period: Period::LastQuarter,
                sort: Sort::Due,
                by_month: false,
            },
            Look {
                period: Period::Between(day(2026, 10, 1), day(2026, 12, 31)),
                sort: Sort::AmountUp,
                by_month: true,
            },
        ];
        for look in looks {
            assert_eq!(Look::read(&look.write()), look, "{}", look.write());
        }
        assert_eq!(Look::read(""), Look::default());
        assert_eq!(
            Look::read("year someday client between:2026-13-01:2026-12-31 flat"),
            Look {
                period: Period::ThisYear,
                sort: Sort::Client,
                by_month: false,
            }
        );
    }
}
