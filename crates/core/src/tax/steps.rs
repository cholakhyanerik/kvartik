//! Шаги закрытия квартала (задача 136): что сделать до «Закрыть квартал»
//! и что сказать, когда квартал закрыт.
//!
//! Шагов четыре, и галочка у каждого — по данным или по отметке человека:
//!
//! 1. счета и акты квартала выпущены и отмечены, у строк в валюте есть
//!    курс — по данным ([`Paperwork`]);
//! 2. числа для расчёта скопированы или отданы бухгалтеру — отметкой на
//!    устройстве (окно, `store/device.rs`): это памятка себе, а не данные
//!    ИП, и новой версии формата она не стоит;
//! 3. расчёт подан — это и есть закрытие квартала (`tax::closing`);
//! 4. налог оплачен — отметкой уплаты в данных (`tax::paid`, задача 140,
//!    формат 28) или платить нечего ([`nothing_to_pay`]). Заплатить можно и
//!    до подачи, поэтому шаг 4 ставится и у открытого квартала, а «Открыть
//!    снова» его не снимает. Но квартал, закрытый после отметки снова
//!    с налогом больше, отметка не покрывает (`paid::Payment::Short`,
//!    задача 149): шаг 4 просит отметить день ещё раз.
//!
//! Шаги не запрещают закрыть квартал и не запирают его: закрывает человек,
//! когда подал расчёт, а не даёт закрыть только неполный расчёт
//! (`QuarterTax::closable`). Шаги — по данным сейчас, а закрытый квартал —
//! снимок: сняли отметку ՊԵԿ после закрытия — снимок прежний, а шаг 1 это
//! видит, и окно говорит словами (`Paperwork` и у закрытого).
//!
//! У закрытого квартала — итог ([`Outcome`]): документы дохода квартала,
//! доход и налог снимка и «расчёт отмечен поданным в срок» — только если это
//! правда по данным: день закрытия не позже последнего дня по закону. Подачи
//! программа не видит — видит отметку человека, закрытие, — поэтому слова —
//! об отметке, а не о подаче (ревью задачи 136). Перенос срока
//! с нерабочего дня ՊԵԿ подтверждал для подачи (новость src.am № 1816), но
//! «в срок» — слова о законе, и сравнение — с днём по закону
//! (`Deadline::by_law`): осторожнее не сказать, чем сказать неправду.
//! «Ни один срок не пропущен» — только когда и закрытие, и отмеченный день
//! уплаты не позже дня по закону (или платить нечего): перенос уплаты ՊԵԿ не
//! подтверждал вовсе (`tax::deadlines`, «Перенос»). О штрафах итог не
//! говорит ничего, и об уплате позже срока — тоже: только день отметки.

use crate::model::date::{Date, Quarter};
use crate::model::document::Document;
use crate::model::ledger;

use super::closing::Closing;
use super::deadlines::Deadline;
use super::paid::Payment;
use super::settlement;
use super::turnover::QuarterTax;

/// Шаг 1 — счета и акты квартала: сколько их и что с ними не так.
/// Квартал документа — по дню оказания услуги, как у дохода (Правило 2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Paperwork {
    /// Документов дохода квартала (`ledger::income_documents`): выпущенных
    /// действующих актов и счетов без акта.
    pub documents: usize,
    /// Черновиков квартала: их выпускают или удаляют, а доход черновика
    /// в налог не идёт.
    pub drafts: usize,
    /// Документов дохода квартала без отметки расчётного документа ՊԵԿ
    /// или чека ККМ (`settlement::pending`). Выпущенный до 0.0.55 сюда не
    /// входит: выписан ли его документ, программа не знает (Правило 6).
    pub unsettled: usize,
    /// Строк квартала в валюте без курса ЦБ (`Gaps::unrated`) — документов
    /// и записей книги.
    pub unrated: usize,
    /// Записей документов и книги, которые не читаются (`Gaps::unreadable`):
    /// какие в них документы и отметки, неизвестно, и шаг «сделан» был бы
    /// утверждением о неизвестном (Правило 6; ревью задачи 136).
    pub unreadable: usize,
}

impl Paperwork {
    /// Шаг 1 квартала расчёта `tax` по документам `documents`.
    pub fn of(documents: &[Document], tax: &QuarterTax) -> Self {
        let quarter = tax.quarter;
        let inside = |document: &Document| document.data().service_date.quarter() == quarter;
        Self {
            documents: ledger::income_documents(documents)
                .into_iter()
                .filter(|document| inside(document))
                .count(),
            drafts: documents
                .iter()
                .filter(|document| {
                    document.issued().is_none() && !document.is_deleted() && inside(document)
                })
                .count(),
            unsettled: settlement::pending(documents)
                .iter()
                .filter(|pending| inside(pending.document))
                .count(),
            unrated: tax.gaps.unrated,
            unreadable: tax.gaps.unreadable,
        }
    }

    /// Шаг сделан: черновиков, документов без отметки, строк без курса
    /// и нечитаемых записей нет. Квартал без единого документа — тоже
    /// сделан: доход мог прийти записями книги.
    pub const fn done(&self) -> bool {
        self.drafts == 0 && self.unsettled == 0 && self.unrated == 0 && self.unreadable == 0
    }
}

/// Итог закрытого квартала.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Outcome {
    /// Документов дохода квартала — по данным сейчас ([`Paperwork`]).
    pub documents: usize,
    /// Доход снимка — сумма строк расчёта, драмы.
    pub income: i64,
    /// Налог снимка, драмы.
    pub tax: i64,
    /// Расчёт подан в срок — правда по данным ([`on_time`]).
    pub on_time: bool,
    /// День уплаты, если она отмечена и покрывает налог снимка (`tax::paid`,
    /// задачи 140 и 149): отметка до повторного закрытия с налогом больше —
    /// `None`, о ней говорит шаг 4.
    pub paid: Option<Date>,
    /// Ни один срок не пропущен: расчёт отмечен поданным в срок, и налог
    /// отмечен уплаченным не позже дня по закону — или его нет (`tax` = 0).
    pub all_on_time: bool,
}

impl Outcome {
    /// Итог квартала, закрытого снимком `closing`, — со сроком квартала
    /// `deadline` (`deadlines::quarter_deadline`; `None` — срока не узнать),
    /// шагом 1 по данным `paperwork` и уплатой `payment` (`Payment::of`):
    /// отметка, после которой квартал закрыли снова с налогом больше, «ни
    /// один срок не пропущен» не даёт (задача 149).
    pub fn of(
        closing: &Closing,
        paperwork: &Paperwork,
        deadline: Option<&Deadline>,
        payment: Payment,
    ) -> Self {
        let data = closing.data();
        let on_time = deadline.is_some_and(|deadline| on_time(closing, deadline.by_law));
        let paid = match payment {
            Payment::Marked(day) => Some(day),
            Payment::Unmarked | Payment::Short(_) => None,
        };
        let paid_in_time = data.tax == 0
            || paid
                .zip(deadline)
                .is_some_and(|(day, deadline)| day <= deadline.by_law);
        Self {
            documents: paperwork.documents,
            // Строк не больше видов дохода, а доход строки снимка не меньше
            // нуля (`ClosingData::check`): сумма не переполняется, а если бы —
            // край, а не паника.
            income: data
                .lines
                .iter()
                .fold(0_i64, |sum, line| sum.saturating_add(line.income)),
            tax: data.tax,
            on_time,
            paid,
            all_on_time: on_time && paid_in_time,
        }
    }
}

/// Нечего ли платить за квартал расчёта `tax`: расчёт полон, на налоге
/// с оборота, и налог — 0 ֏ (`QuarterTax::known`). Тогда шаг 4 сделан без
/// отметки, а неполный расчёт — «нет значения», а не ноль (Правило 6).
pub fn nothing_to_pay(tax: &QuarterTax) -> bool {
    tax.known() == Some(0)
}

/// Закрыт ли квартал не позже дня `by_law`. День закрытия — момента
/// последней правки снимка по самому позднему поясу
/// (`Timestamp::latest_day`): где бы его ни закрыли, местный день не позже,
/// и «в срок» не скажется о закрытом позже. «Вернуть» после «Открыть снова»
/// тоже правит снимок, и вернувший после срока «в срок» уже не услышит —
/// осторожная ошибка: день, когда квартал закрыли впервые, снимок не хранит.
/// Закрыть квартал до его конца нельзя (`Closing::close`), поэтому день
/// закрытия не позже последнего дня квартала — ошибка часов, а не «в срок»
/// (Правило 6, «Часы устройства могут врать»; ревью задачи 136). Часы,
/// отставшие на дни уже после конца квартала, так не узнать.
pub fn on_time(closing: &Closing, by_law: Date) -> bool {
    let quarter_end = closing.quarter().last_day();
    closing
        .modified()
        .latest_day()
        .is_some_and(|day| quarter_end < day && day <= by_law)
}

/// Квартал ли это, который закрывают шагами: кончился к `today`, не раньше
/// регистрации ИП, весь — на налоге с оборота, и расчёт за него подают —
/// у него есть срок `deadline` (`deadlines::quarter_deadline`). Квартал года
/// микропредпринимательства не закрывают вовсе, а с уходом с режима —
/// у бухгалтера (`QuarterTax::closable`); за квартал целиком в остановке
/// расчёт не подают (НК 53(8), `deadlines::files`), и шаг «подача расчёта»
/// говорил бы обратное экрану сроков (ревью задачи 136). У них шагов нет.
pub fn applies(tax: &QuarterTax, today: Date, deadline: Option<&Deadline>) -> bool {
    ended(tax.quarter, today)
        && tax.not_yet.is_none()
        && tax.regime == super::turnover::Regime::Turnover
        && deadline.is_some()
}

/// Кончился ли квартал `quarter` к дню `today`.
fn ended(quarter: Quarter, today: Date) -> bool {
    quarter.last_day() < today
}

#[cfg(test)]
mod tests;
