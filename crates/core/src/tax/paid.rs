//! Отметка уплаты налога квартала (задача 140): день, когда человек заплатил
//! налог с оборота за квартал. Шаг 4 закрытия квартала (`tax::steps`), итог
//! закрытого квартала, сроки (`tax::deadlines`) и напоминание о неоплаченном
//! закрытом квартале держатся на ней.
//!
//! Уплаты программа не видит: платят в банке или в кабинете ՊԵԿ, а уплатой
//! считается день зачисления на единый счёт (НК, ст. 18, ч. 4). Поэтому
//! отметка — слово человека, как закрытие квартала — отметка поданного
//! расчёта, и окно говорит о ней «отмечен оплаченным», а не «оплачен».
//! Сумма не хранится: на единый налоговый счёт платят и вперёд, и разом за
//! несколько налогов, и сумма уплаты с налогом снимка может не совпасть —
//! отметка о факте, а не о сумме (реестр, задача 140, «Риски»).
//!
//! Своя запись на квартал, а не поле снимка закрытого квартала
//! (`tax::closing`): уплата — факт, который «Открыть снова» не отменяет —
//! уточнённый расчёт подают после уплаты, — и заплатить можно раньше, чем
//! подан расчёт. Снимок пишется только при закрытии и после не правится,
//! а отметку ставят и снимают, когда угодно.
//!
//! Меняется только командами: [`Paid::mark`] и [`Paid::unmark`] — снятая
//! отметка помечается удалённой, а не стирается (CLAUDE.md, «Записи не
//! стираются»), а новая отметка того же квартала — новая запись или правка
//! живой.
//!
//! В данных: `{"meta":{…},"data":{"year":2026,"quarter":3,"day":"2026-10-18"}}`.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

use super::turnover;
use crate::format::Stored;
use crate::model::date::{Date, Quarter};
use crate::model::record::{RecordId, RecordMeta, Timestamp};

/// Отметка уплаты, как её записали.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize)]
pub struct PaidData {
    /// Год квартала.
    pub year: u16,
    /// Номер квартала: от 1 до 4.
    pub quarter: u8,
    /// День уплаты — не раньше первого дня квартала.
    pub day: Date,
}

/// Поля отметки, как они лежат в данных, — до проверки.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaidDataFields {
    year: u16,
    quarter: u8,
    day: Date,
}

impl PaidData {
    /// Годна ли отметка: квартал из календаря и не раньше правил налога
    /// с оборота, день — не раньше начала квартала. Иное в данных — порча,
    /// как у снимка закрытого квартала (`ClosingData`): команда такого не
    /// пишет. «Не позже сегодня» здесь не проверить — «сегодня» у чтения
    /// нет, — это держит команда.
    fn check(&self) -> bool {
        Quarter::new(self.year, self.quarter).is_some_and(|quarter| {
            turnover::first_quarter().is_some_and(|first| quarter >= first)
                && self.day >= quarter.first_day()
        })
    }
}

/// Читается только то, что пропустил бы [`PaidData::check`].
impl<'de> Deserialize<'de> for PaidData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let PaidDataFields { year, quarter, day } = PaidDataFields::deserialize(deserializer)?;
        let data = Self { year, quarter, day };
        if !data.check() {
            return Err(de::Error::custom(
                "отметка уплаты, которой команда не пишет",
            ));
        }
        Ok(data)
    }
}

/// Почему отметка не поставлена.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaidError {
    /// День уплаты позже сегодняшнего: заплатить завтра — не отметка.
    Future,
    /// День уплаты раньше начала квартала.
    Early,
    /// Квартал раньше правил налога с оборота: налога за него программа не
    /// считает, и такую запись она не прочла бы ([`PaidData::check`]).
    Quarter,
}

/// Отметка уплаты налога квартала — запись.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paid {
    meta: RecordMeta,
    data: PaidData,
}

impl Stored for Paid {
    const KIND: &'static str = "paid";

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }
}

impl Paid {
    /// Команда «налог оплачен» за квартал `quarter` днём `day` в день
    /// `today`: правка живой отметки квартала, прочитанной в той же
    /// транзакции (`existing`, [`Self::current`]), или новая запись.
    /// `Ok(None)` — отмечен тот же день, и записывать нечего.
    pub fn mark(
        existing: Option<&Paid>,
        quarter: Quarter,
        day: Date,
        today: Date,
        now: Timestamp,
    ) -> Result<Option<Self>, PaidError> {
        if day > today {
            return Err(PaidError::Future);
        }
        if day < quarter.first_day() {
            return Err(PaidError::Early);
        }
        if turnover::first_quarter().is_none_or(|first| quarter < first) {
            return Err(PaidError::Quarter);
        }
        let data = PaidData {
            year: quarter.year(),
            quarter: quarter.number(),
            day,
        };
        Ok(match existing.filter(|paid| !paid.is_deleted()) {
            Some(paid) if paid.data == data => None,
            Some(paid) => {
                let mut changed = paid.clone();
                changed.meta.touch(now);
                changed.data = data;
                Some(changed)
            }
            None => Some(Self {
                meta: RecordMeta::new(now),
                data,
            }),
        })
    }

    /// Команда «снять отметку»: метка, а не стирание. `None` — отметка уже
    /// снята.
    pub fn unmark(&self, now: Timestamp) -> Option<Self> {
        if self.meta.is_deleted() {
            return None;
        }
        let mut paid = self.clone();
        paid.meta.delete(now);
        Some(paid)
    }

    /// Отметка квартала `quarter`: живая, изменённая последней. Живых бывает
    /// больше одной, когда уплату отметили на двух устройствах и слили копии
    /// (задача 41).
    pub fn current(paid: &[Paid], quarter: Quarter) -> Option<&Paid> {
        paid.iter()
            .filter(|paid| !paid.is_deleted() && paid.quarter() == quarter)
            .max_by_key(|paid| paid.modified())
    }

    /// Постоянный идентификатор.
    pub const fn id(&self) -> RecordId {
        self.meta.id()
    }

    /// Снята ли отметка.
    pub const fn is_deleted(&self) -> bool {
        self.meta.is_deleted()
    }

    /// Когда отметку меняли в последний раз.
    pub const fn modified(&self) -> Timestamp {
        self.meta.modified()
    }

    /// Квартал отметки. Он из календаря: это проверено при чтении и в
    /// команде.
    pub fn quarter(&self) -> Quarter {
        Quarter::new(self.data.year, self.data.quarter)
            .expect("квартал отметки проверен при чтении и в команде")
    }

    /// День уплаты.
    pub const fn day(&self) -> Date {
        self.data.day
    }
}

#[cfg(test)]
mod tests;
