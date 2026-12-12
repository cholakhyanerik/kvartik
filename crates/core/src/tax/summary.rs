//! Сводка конторы (задача 38, этап 5): «кто что должен и когда» — у каждого
//! ИП ближайший срок, прошлый квартал — к уплате или «расчёт подан», с уплатой
//! или без её отметки (задача 140), — и
//! годовые платежи года ближайшего срока. Итога по всем ИП нет: каждый ИП
//! платит своё (решение человека 2026-11-05).
//!
//! Строка собирает то, что считают карточки главного экрана одного ИП:
//! просроченный квартал — [`deadlines::overdue`], сроки —
//! [`deadlines::between`], квартал — [`turnover::quarter`] и снимок
//! [`Closing`], годовые платежи — [`annual::year`] и [`Total`]. Второй расчёт
//! «для сводки» однажды разошёлся бы с первым (Архитектура: калькулятор
//! лендинга зовёт тот же `tax` по той же причине), поэтому здесь своего
//! расчёта нет. Окно считает строку каждого ИП по книгам его базы
//! (`ui/office.rs`), по одной.

use super::annual::{self, Status, Total};
use super::closing::Closing;
use super::deadlines::{self, AHEAD_DAYS, Deadline, When};
use super::paid::Payment;
use super::turnover::{self, Books, Regime};
use crate::model::date::{Date, Quarter};

/// Строка сводки одного ИП.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Row {
    /// Ближайший срок: прошлый квартал, срок которого прошёл, а расчёт не
    /// подан или уплата не отмечена (`deadlines::overdue`), — первым, иначе
    /// первый несделанный срок на год вперёд
    /// ([`AHEAD_DAYS`]). `None` — сроков нет.
    pub next: Option<Next>,
    /// Прошлый квартал; `None` — расчёта за него ИП не подаёт: ещё не был
    /// зарегистрирован, остановил деятельность на весь квартал или был
    /// микропредприятием. Общий режим весь год — [`Previous::Left`] с его
    /// начала, как у карточки налога.
    pub previous: Option<Previous>,
    /// Годовые платежи года, чей срок ближе всех (`annual::due_year`);
    /// `None` — платить в срок нечего, как и у карточки главного экрана:
    /// весь год общий режим (их считает бухгалтер), ИП в том году ещё не
    /// был или это ՍՊԸ — у него годовых платежей «за себя» нет
    /// (`annual::Annual::own`, задача 148, этап 2).
    pub annual: Option<Yearly>,
}

/// Ближайший срок.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Next {
    pub deadline: Deadline,
    /// Насколько он близок — словами напоминаний главного экрана:
    /// [`When::Overdue`] — срок прошёл, а расчёт не подан или уплата не
    /// отмечена (`deadlines::overdue`), [`When::Unmarked`] — так же у
    /// квартала, закрытого до отметок уплаты, иначе — сегодня, завтра или
    /// через столько дней, хоть бы и через полгода.
    pub when: When,
    /// День, к которому считается `when`, — как у напоминания главного
    /// экрана (`deadlines::remind_day`): у первого взноса помесячной
    /// медстраховки до 20 января — этот день, иначе — сам срок.
    pub day: Date,
}

/// Прошлый квартал.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Previous {
    /// Расчёт подан — квартал закрыт; налог — из снимка, как его подали,
    /// а `paid` — уплата отмечена и покрывает налог снимка (задача 149) или
    /// налог 0 ֏ (`Deadline::paid`, задача 140); `short` — отметка есть, но
    /// квартал после неё закрыт снова с налогом больше (`Payment::Short`):
    /// слова тогда — не «уплата не отмечена».
    Filed {
        quarter: Quarter,
        tax: i64,
        paid: bool,
        short: bool,
    },
    /// Расчёт не подан: налог по книге — сумма посчитанных строк, — всё ли
    /// посчитано (`QuarterTax::complete`) и срок с переносом.
    ToPay {
        quarter: Quarter,
        tax: i64,
        complete: bool,
        due: Deadline,
    },
    /// В квартале ИП ушёл с налога с оборота — с этого дня, а `micro` — с
    /// микропредпринимательства (задача 100): налог такого квартала считает
    /// бухгалтер (`turnover::Regime::Left`).
    Left {
        quarter: Quarter,
        from: Date,
        micro: bool,
    },
}

/// Годовые платежи года.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Yearly {
    pub year: u16,
    pub total: Total,
}

impl Row {
    /// Насколько строка просит внимания — порядок сводки конторы «по статусу
    /// квартала» («Kvartik Night», задача 168, этап 3, стр. 16): чем меньше,
    /// тем выше. 0 — срок прошёл, а расчёт не подан или уплата не отмечена
    /// (`When::Overdue`); 1 — прошлый квартал не закрыт, расчёт ждёт подачи;
    /// 2 — закрыт, а уплата не отмечена или отмечена до закрытия с налогом
    /// больше; 3 — ИП ушёл с режима, квартал — у бухгалтера; 4 — закрыт
    /// и оплачен; 5 — прошлого квартала нет. Слова у строк — прежние, это
    /// только порядок.
    pub fn urgency(&self) -> u8 {
        if self.next.is_some_and(|next| next.when == When::Overdue) {
            return 0;
        }
        match self.previous {
            Some(Previous::ToPay { .. }) => 1,
            Some(Previous::Filed { paid: false, .. }) => 2,
            Some(Previous::Left { .. }) => 3,
            Some(Previous::Filed { paid: true, .. }) => 4,
            None => 5,
        }
    }
}

/// Строка сводки ИП по его книге `books` в день `today`.
pub fn row(books: Books<'_>, today: Date) -> Row {
    let next = match deadlines::overdue(books, today) {
        Some(overdue) => Some(Next {
            deadline: overdue.deadline,
            when: overdue.when,
            day: overdue.day,
        }),
        None => today.add_days(AHEAD_DAYS).and_then(|until| {
            deadlines::between(books, today, until)
                .into_iter()
                .find(|deadline| !deadline.finished())
                .map(|deadline| {
                    let day = deadlines::remind_day(&deadline, today);
                    Next {
                        deadline,
                        when: match day.days_since(today) {
                            0 => When::Today,
                            1 => When::Tomorrow,
                            days => When::In(days),
                        },
                        day,
                    }
                })
        }),
    };
    let previous = today
        .quarter()
        .previous()
        .and_then(|quarter| previous(books, quarter));
    let year = annual::due_year(today, books.profile.map(|profile| &profile.person));
    let annual = annual::year(books, year);
    Row {
        next,
        previous,
        // Год микропредпринимательства — тоже: к сроку — гербовый сбор
        // (задача 100), как у карточки годовых платежей. У ՍՊԸ платежей нет.
        annual: (annual.own && matches!(annual.status, Status::Turnover | Status::Micro)).then(
            || Yearly {
                year,
                total: Total::of(&annual),
            },
        ),
    }
}

/// Прошлый квартал `quarter`: подан ли за него расчёт, что к уплате и не
/// ушёл ли ИП с налога с оборота.
fn previous(books: Books<'_>, quarter: Quarter) -> Option<Previous> {
    if let Some(closing) = Closing::current(books.closings, quarter) {
        let tax = closing.data().tax;
        let payment = Payment::of(books.paid, books.closings, quarter);
        return Some(Previous::Filed {
            quarter,
            tax,
            paid: tax == 0 || payment.covered(),
            short: matches!(payment, Payment::Short(_)),
        });
    }
    let tax = turnover::quarter(books, quarter);
    match tax.regime {
        // Расчёт за квартал на налоге с оборота подают не всегда: ИП ещё не
        // был зарегистрирован или весь квартал стоял — тогда и срока нет
        // (`deadlines::quarter_deadline`).
        Regime::Turnover => {
            deadlines::quarter_deadline(books, quarter).map(|due| Previous::ToPay {
                quarter,
                tax: tax.tax,
                complete: tax.complete(),
                due,
            })
        }
        Regime::Left { from, why } => Some(Previous::Left {
            quarter,
            from,
            micro: why.micro(),
        }),
        // Квартал микропредприятия расчёта не подаёт, и срока у него нет:
        // сюда он не доходит, а дойдёт — сказать о нём нечего (задача 100).
        Regime::Micro => None,
    }
}

#[cfg(test)]
mod tests;
