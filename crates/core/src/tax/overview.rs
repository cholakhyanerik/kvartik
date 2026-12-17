//! Числа главной программы (задача 168, этап 2; дизайн «Kvartik Night»,
//! стр. 12): доход и расход книги по месяцам года и с начала года по день,
//! изменение к прошлому периоду, налог по кварталам года, счета, которые
//! ждут оплаты, — сколько, сколько просрочено и на какие суммы по валютам, —
//! и шкала графика.
//!
//! Окно деньги не считает (таблица слоёв): суммы — здесь, и теми же
//! функциями, что у книги (`ledger::between`, `ledger::totals`: доход — по дню
//! оказания услуги, в драмах с лумами по курсу строки), налога
//! (`turnover::quarter`, снимок закрытого квартала) и списка «Ждут оплаты»
//! (`Document::awaiting`, `Document::left`). Второй расчёт «для главной»
//! однажды разошёлся бы с экраном книги или налога — по той же причине
//! калькулятор лендинга зовёт тот же `tax` (Архитектура).
//!
//! «Нет значения» — не ноль (Правило 6): строка в валюте без курса в сумму не
//! входит, а считается (`Totals::unrated`), изменение к прошлому периоду без
//! дохода в прошлом — `None`, а не «+100 %», квартал, налог которого считает
//! бухгалтер, — [`Bar::Left`] без суммы.

use super::closing::Closing;
use super::turnover::{self, Books, Regime};
use crate::model::date::{Date, Quarter};
use crate::model::document::{Document, Status};
use crate::model::ledger::{self, Operation, Totals};
use crate::model::money::{Lumas, Money, MoneyError};

/// Доход и расход книги с дня `from` по день `until` включительно — как итог
/// квартала на экране книги (`ledger::totals`).
pub fn between(
    documents: &[Document],
    operations: &[Operation],
    from: Date,
    until: Date,
) -> Result<Totals, MoneyError> {
    ledger::totals(&ledger::between(documents, operations, from, until))
}

/// Доход и расход книги за квартал — карточка «Доход квартала» главной
/// и столбец сводки конторы (`tax::summary`, задача 172).
pub fn quarter(
    documents: &[Document],
    operations: &[Operation],
    quarter: Quarter,
) -> Result<Totals, MoneyError> {
    between(
        documents,
        operations,
        quarter.first_day(),
        quarter.last_day(),
    )
}

/// Доход и расход книги за месяц `month` года `year`. Месяца нет (0 или 13)
/// — пустой итог.
pub fn month(
    documents: &[Document],
    operations: &[Operation],
    year: u16,
    month: u8,
) -> Result<Totals, MoneyError> {
    match Date::new(year, month, 1) {
        Some(first) => between(documents, operations, first, first.last_of_month()),
        None => Ok(EMPTY),
    }
}

/// Пустой итог: ни дохода, ни расхода, ни строк без курса.
const EMPTY: Totals = Totals {
    income: Lumas::ZERO,
    expense: Lumas::ZERO,
    unrated: 0,
};

/// Доход и расход книги по месяцам года `year` — двенадцать итогов, январь
/// первым. Строки книги разбираются один раз, а не на каждый месяц.
pub fn months(
    documents: &[Document],
    operations: &[Operation],
    year: u16,
) -> Result<[Totals; 12], MoneyError> {
    let (Some(first), Some(last)) = (Date::new(year, 1, 1), Date::new(year, 12, 31)) else {
        return Ok([EMPTY; 12]);
    };
    let rows = ledger::between(documents, operations, first, last);
    let mut out = [EMPTY; 12];
    for (at, slot) in out.iter_mut().enumerate() {
        let month = u8::try_from(at + 1).unwrap_or(12);
        let of_month: Vec<_> = rows
            .iter()
            .filter(|row| row.date.month() == month)
            .copied()
            .collect();
        *slot = ledger::totals(&of_month)?;
    }
    Ok(out)
}

/// Год самой ранней строки книги — с него выбор года графика; `None` —
/// в книге ничего нет. Строки — те же, что у книги (`ledger::between`):
/// документы дохода и живые записи.
pub fn first_year(documents: &[Document], operations: &[Operation]) -> Option<u16> {
    ledger::income_documents(documents)
        .iter()
        .map(|document| document.data().service_date.year())
        .chain(
            operations
                .iter()
                .filter(|operation| !operation.is_deleted())
                .map(|operation| operation.data().date.year()),
        )
        .min()
}

/// Доход года на графике и его изменение к прошлому году.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct YearIncome {
    /// Доход года — у идущего года по день, у прошедшего — целиком.
    pub income: Lumas,
    /// Строк в валюте без курса за тот же срок: в доход они не вошли.
    pub unrated: usize,
    /// К прошлому году за тот же срок; `None` — тогда дохода не было.
    pub change: Option<Change>,
    /// Последний день у идущего года — «по 12 декабря»; у прошедшего — `None`.
    pub until: Option<Date>,
}

/// Доход года `year` на день `today` ([`YearIncome`]): идущий год — с 1 января
/// по `today`, и прошлый — с 1 января по тот же день (29 февраля — по 28-е:
/// в прошлом году его не было); прошедший — целиком, и год до него целиком.
/// Год после `today` — пусто: дохода в будущем книга не знает.
pub fn year_income(
    documents: &[Document],
    operations: &[Operation],
    year: u16,
    today: Date,
) -> Result<YearIncome, MoneyError> {
    let empty = YearIncome {
        income: Lumas::ZERO,
        unrated: 0,
        change: None,
        until: None,
    };
    let (Some(first), Some(before)) = (Date::new(year, 1, 1), year.checked_sub(1)) else {
        return Ok(empty);
    };
    let Some(before_first) = Date::new(before, 1, 1) else {
        return Ok(empty);
    };
    let (until, before_until) = if year == today.year() {
        let back = Date::new(before, today.month(), today.day())
            .or_else(|| Date::new(before, today.month(), 28));
        (Some(today), back)
    } else if year < today.year() {
        (None, Date::new(before, 12, 31))
    } else {
        return Ok(empty);
    };
    let (Some(last), Some(before_last)) = (until.or_else(|| Date::new(year, 12, 31)), before_until)
    else {
        return Ok(empty);
    };
    let now = between(documents, operations, first, last)?;
    let past = between(documents, operations, before_first, before_last)?;
    Ok(YearIncome {
        income: now.income,
        unrated: now.unrated,
        change: change(now.income, past.income),
        until,
    })
}

/// Изменение к прошлому периоду: выросло ли и на сколько десятых процента —
/// «↗ 10,7 %», «↘ 3,1 %».
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Change {
    /// Выросло — или упало; без изменения — `true` и ноль.
    pub up: bool,
    /// Десятые доли процента, округлённые до ближайшей (половина — от нуля).
    pub tenths: u64,
}

impl Change {
    /// Сотые доли процента — для записи процента (`i18n::percent`).
    pub fn hundredths(self) -> i64 {
        i64::try_from(self.tenths.saturating_mul(10)).unwrap_or(i64::MAX)
    }
}

/// Изменение `now` к `before`. В прошлом ничего не было (`before` не больше
/// нуля) — `None`: рост «с нуля» процентом не назвать, а «+100 %» было бы
/// неправдой (Правило 6).
pub fn change(now: Lumas, before: Lumas) -> Option<Change> {
    let (now, before) = (i128::from(now.get()), i128::from(before.get()));
    if before <= 0 {
        return None;
    }
    // Десятые процента — с округлением половины от нуля: |разница| × 1000
    // плюс половина делителя, целочисленно.
    let diff = now - before;
    let tenths = (diff.abs() * 1000 + before / 2) / before;
    Some(Change {
        up: diff >= 0,
        tenths: u64::try_from(tenths).unwrap_or(u64::MAX),
    })
}

/// Налог квартала на графике «Налог по кварталам».
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bar {
    /// Квартал закрыт: налог снимка, как его подали.
    Filed(i64),
    /// Не закрыт: налог по книге — сумма посчитанных строк — и всё ли
    /// посчитано (`QuarterTax::complete`): неполный — часть суммы, и окно
    /// говорит это словами.
    Counted { tax: i64, complete: bool },
    /// В квартале ИП ушёл с налога с оборота: налог считает бухгалтер, суммы
    /// нет.
    Left,
}

impl Bar {
    /// Сумма столбца; `None` — у квартала с уходом с режима.
    pub const fn tax(self) -> Option<i64> {
        match self {
            Self::Filed(tax) | Self::Counted { tax, .. } => Some(tax),
            Self::Left => None,
        }
    }
}

/// Налог кварталов года `year` на день `today`: квартал после текущего,
/// квартал до регистрации ИП (`turnover::NotYet`) и квартал года
/// микропредпринимательства — `None`: налога за них нет. Закрытый квартал —
/// налог снимка, как у карточки и экрана налога, иначе — расчёт по книге
/// (`turnover::quarter`).
pub fn quarters(books: Books<'_>, year: u16, today: Date) -> [Option<Bar>; 4] {
    let mut out = [None; 4];
    for (at, slot) in out.iter_mut().enumerate() {
        let number = u8::try_from(at + 1).unwrap_or(4);
        let Some(quarter) = Quarter::new(year, number) else {
            continue;
        };
        if quarter > today.quarter() {
            continue;
        }
        *slot = bar(books, quarter);
    }
    out
}

/// Налог одного квартала ([`quarters`]).
fn bar(books: Books<'_>, quarter: Quarter) -> Option<Bar> {
    if let Some(closing) = Closing::current(books.closings, quarter) {
        return Some(Bar::Filed(closing.data().tax));
    }
    let tax = turnover::quarter(books, quarter);
    if tax.not_yet.is_some() {
        return None;
    }
    match tax.regime {
        Regime::Turnover => Some(Bar::Counted {
            tax: tax.tax,
            complete: tax.complete(),
        }),
        Regime::Left { .. } => Some(Bar::Left),
        // Год микропредпринимательства: налогов с деятельности нет (НК 269(1)),
        // и столбец «0 ֏» выглядел бы расчётом.
        Regime::Micro => None,
    }
}

/// Итог столбцов года: сумма известных и все ли известны и полны.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Year {
    /// Сумма налога кварталов, у которых она есть.
    pub tax: i64,
    /// Все столбцы года — закрытые или посчитанные целиком: иначе итог —
    /// «посчитано не всё».
    pub complete: bool,
    /// Есть ли хоть один столбец.
    pub any: bool,
}

/// Итог столбцов [`quarters`].
pub fn year(bars: &[Option<Bar>; 4]) -> Year {
    let mut out = Year {
        tax: 0,
        complete: true,
        any: false,
    };
    for bar in bars.iter().flatten() {
        out.any = true;
        match *bar {
            Bar::Filed(tax) => out.tax = out.tax.saturating_add(tax),
            Bar::Counted { tax, complete } => {
                out.tax = out.tax.saturating_add(tax);
                out.complete &= complete;
            }
            Bar::Left => out.complete = false,
        }
    }
    out
}

/// Счета, которые ждут оплаты на день: сколько, сколько из них просрочено
/// и неоплаченный остаток по валютам — в порядке списка «Ждут оплаты»
/// (`Document::awaiting`: по сроку). В драмы не переводится: курса на сегодня
/// у программы нет, а курс счёта — его дня (НК 16).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Unpaid {
    pub count: usize,
    pub overdue: usize,
    pub sums: Vec<Money>,
}

/// Счета, которые ждут оплаты на день `today` ([`Unpaid`]). Остаток, который
/// не читается (испорченная запись), в суммы не идёт — счёт всё равно
/// считается.
pub fn unpaid(documents: &[Document], today: Date) -> Unpaid {
    let awaiting = Document::awaiting(documents, today);
    let overdue = awaiting
        .iter()
        .filter(|document| document.status(today) == Status::Overdue)
        .count();
    let mut sums: Vec<Money> = Vec::new();
    for left in awaiting.iter().filter_map(|document| document.left().ok()) {
        match sums
            .iter_mut()
            .find(|sum| sum.currency() == left.currency())
        {
            Some(sum) => {
                if let Ok(added) = sum.try_add(left) {
                    *sum = added;
                }
            }
            None => sums.push(left),
        }
    }
    Unpaid {
        count: awaiting.len(),
        overdue,
        sums,
    }
}

/// Шкала графика: шаг делений и верх оси, драмы. Делений — [`STEPS`], шаг —
/// круглое число ряда 1, 2, 2,5, 3, 4, 5 × 10ⁿ, наименьшее, при котором верх
/// не ниже наибольшего значения: подписи оси — «400 тыс.», «1,2 млн», а не
/// «317 384». Без 3 и 4 верх бывал почти вдвое выше значения: 1,34 млн ֏ —
/// ось до 2 млн.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Scale {
    pub step: i64,
    pub top: i64,
}

/// Делений на оси графика, не считая нуля.
pub const STEPS: i64 = 4;

/// Шкала для наибольшего значения `max` в драмах. Ноль и меньше — шкала
/// от нуля до 400 ֏: пустой график не делится на ноль.
pub fn scale(max: i64) -> Scale {
    const NICE: [i64; 6] = [10, 20, 25, 30, 40, 50];
    let mut magnitude: i64 = 100;
    loop {
        for nice in NICE {
            let step = nice.saturating_mul(magnitude) / 10;
            if step.saturating_mul(STEPS) >= max || step >= i64::MAX / 100 {
                return Scale {
                    step,
                    top: step.saturating_mul(STEPS),
                };
            }
        }
        magnitude = magnitude.saturating_mul(10);
    }
}

#[cfg(test)]
mod tests;
