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
//! # Отметка и повторное закрытие (задача 149)
//!
//! Отметка — о факте, а не о сумме, но не любой: отметка уплаты не покрывает
//! снимок, если квартал после неё открыли снова и закрыли с налогом больше
//! (решение человека 2026-12-04, предложение агента из ревью 0.0.239). III
//! квартал закрыт с налогом 45 000 ֏, уплата отмечена, квартал открыт снова,
//! забытый акт внесён, и квартал закрыт с налогом 60 000 ֏ — 15 000 ֏ разницы
//! никто не платил, и «ни один срок не пропущен» было бы неправдой. Такая
//! отметка — [`Payment::Short`]: срок не сделан, о нём напоминают, а окно
//! просит отметить день ещё раз. Налог тот же или меньше — отметка
//! покрывает: заплачено не меньше. Новой версии формата не нужно: моменты
//! отметки и снимков уже в данных.
//!
//! С каким налогом сравнивать — со снимками, которые отметка застала:
//! закрытыми не позже неё (`Closing::closed_at`) и не открытыми снова до
//! неё. Нынешний снимок с налогом не больше самого малого из них — отметка
//! покрывает; одного застигнутого — его самого: «Вернуть» после «Открыть
//! снова» возвращает тот же снимок, а не закрывает квартал снова (ревью
//! задачи 149). Застигнутых два, когда квартал закрыли на двух устройствах
//! и слили копии, — тогда и снимок другого устройства, закрытый после
//! отметки с налогом больше, отметку не получает (`Closing::current` берёт
//! поздний). Не застала ни одного, а квартал до неё закрывали, — был открыт
//! снова, — сравнение с последним снимком до неё: закрыт 45 000 ֏,
//! «Открыть снова», уплата 45 000 ֏ отмечена, закрыт 60 000 ֏ — разницу
//! никто не платил (решение человека — «закрытый снова после неё с налогом
//! больше»; буквально предложение агента говорило только об «Открыть снова»
//! после отметки, и этот случай прошёл бы молча). Отметившему уже новую
//! сумму это стоит одного нажатия — отметить ещё раз. Квартал не закрывали
//! до отметки ни разу — сравнивать не с чем, и отметка покрывает. Момент
//! закрытия снимка, открытого снова до 0.0.171, не узнать — его считают
//! закрытым до отметки: осторожная сторона, просьба отметить ещё раз, а не
//! молчание.
//!
//! Отметить ещё раз тем же днём — правка: команда ставит момент отметки
//! позже нынешнего снимка ([`Paid::mark`]), и отметка снова покрывает, даже
//! если снимок пришёл с устройства, чьи часы спешат (Правило 6).
//!
//! # Кварталы, закрытые до отметки (до 0.0.239)
//!
//! Квартал, закрытый раньше, чем программа научилась отмечать уплату
//! ([`MARKS_SINCE`]), уплаты отмеченной не имеет, хотя человек, скорее всего,
//! заплатил в срок: «Срок прошёл» о нём — тревога без причины (решение
//! человека 2026-12-04). Такой квартал по-прежнему не сделан — уплата не
//! отмечена, — но напоминают о нём спокойно: «отметьте день уплаты»
//! (`deadlines::When::Unmarked`).
//!
//! В данных: `{"meta":{…},"data":{"year":2026,"quarter":3,"day":"2026-10-18"}}`.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

use super::closing::Closing;
use super::turnover;
use crate::format::Stored;
use crate::model::date::{Date, Quarter};
use crate::model::record::{RecordId, RecordMeta, Timestamp};

/// Момент, с которого программа умеет отмечать уплату: выкладка 0.0.239
/// (задача 140) кончилась 2026-12-04 в 02:09:35 UTC (прогон CI 47247169581),
/// и граница — следующая минута, 02:10 UTC. Квартал, закрытый раньше
/// (момент живого снимка до неё), закрыт программой без отметки уплаты, и о
/// нём не говорят «срок прошёл» ([`closed_before_marks`]). Момент — часов
/// устройства, а они могут врать (Правило 6): ошибка в любую сторону даёт
/// только другие слова напоминания, а не другой срок или налог.
pub const MARKS_SINCE: Timestamp = Timestamp::from_unix_millis(1_796_350_200_000);

/// Закрыт ли квартал снимком `closing` раньше, чем программа научилась
/// отмечать уплату ([`MARKS_SINCE`]). «Вернуть» после «Открыть снова» правит
/// снимок, и возвращённый позже — уже не «до»: его могли отметить.
pub fn closed_before_marks(closing: &Closing) -> bool {
    closing.modified() < MARKS_SINCE
}

/// Что с уплатой налога квартала — по отметке и снимкам закрытия.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Payment {
    /// Уплата не отмечена.
    Unmarked,
    /// Уплата отмечена этим днём и покрывает нынешний снимок — или квартал
    /// открыт, и снимка нет.
    Marked(Date),
    /// Уплата отмечена этим днём, но после неё квартал открыли снова и закрыли
    /// с налогом больше (задача 149): заплатили разницу — отметить день ещё
    /// раз. Срок не сделан.
    Short(Date),
}

impl Payment {
    /// Уплата квартала `quarter` по отметкам `paid` и снимкам `closings` —
    /// всем, со снятыми и открытыми снова.
    pub fn of(paid: &[Paid], closings: &[Closing], quarter: Quarter) -> Self {
        match Paid::current(paid, quarter) {
            None => Self::Unmarked,
            Some(mark) if mark.covers(closings) => Self::Marked(mark.day()),
            Some(mark) => Self::Short(mark.day()),
        }
    }

    /// Отметка покрывает налог квартала: срок, итог и сводка считают уплату
    /// сделанной.
    pub const fn covered(self) -> bool {
        matches!(self, Self::Marked(_))
    }

    /// День отметки — и той, что налога больше не покрывает; `None` — уплата
    /// не отмечена.
    pub const fn day(self) -> Option<Date> {
        match self {
            Self::Unmarked => None,
            Self::Marked(day) | Self::Short(day) => Some(day),
        }
    }
}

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
    /// `closings` — все снимки базы из той же транзакции: отметку, которая не
    /// покрывает квартал, закрытый снова с налогом больше ([`Payment::Short`]),
    /// тот же день правит (задача 149). Момент отметки — не раньше момента
    /// нынешнего снимка квартала: отмечают уплату того, что видят, а часы
    /// устройства, закрывшего его, могли спешать (Правило 6). `Ok(None)` —
    /// отмечен тот же день, отметка покрывает, и записывать нечего.
    pub fn mark(
        existing: Option<&Paid>,
        closings: &[Closing],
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
        let now = Closing::current(closings, quarter).map_or(now, |closing| {
            now.max(Timestamp::from_unix_millis(
                closing.modified().unix_millis().saturating_add(1),
            ))
        });
        Ok(match existing.filter(|paid| !paid.is_deleted()) {
            Some(paid) if paid.data == data && paid.covers(closings) => None,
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

    /// Покрывает ли отметка нынешний снимок своего квартала среди `closings`
    /// (задача 149): налог нынешнего — не больше, чем у снимков, которые
    /// отметка застала (самого малого из них), а не застала ни одного —
    /// чем у последнего, открытого снова до неё (шапка, «Отметка
    /// и повторное закрытие»). Квартал открыт — снимка нет — покрывает: шаг 4
    /// у открытого квартала говорит об отметке, а срок не сделан и так.
    fn covers(&self, closings: &[Closing]) -> bool {
        let quarter = self.quarter();
        let Some(now) = Closing::current(closings, quarter) else {
            return true;
        };
        let marked = self.modified();
        let ours = || {
            closings
                .iter()
                .filter(move |closing| closing.quarter() == quarter)
        };
        // Застала ли отметка снимок: закрыт не позже неё (момент закрытия не
        // узнать — да, осторожная сторона) и не открыт снова до неё.
        let seen = |closing: &&Closing| {
            closing.closed_at().is_none_or(|at| at <= marked)
                && closing.reopened().is_none_or(|at| at > marked)
        };
        let then = ours()
            .filter(seen)
            .map(|closing| closing.data().tax)
            .min()
            .or_else(|| {
                ours()
                    .filter_map(|closing| {
                        closing
                            .reopened()
                            .filter(|at| *at <= marked)
                            .map(|at| (at, closing.data().tax))
                    })
                    .max_by_key(|(at, _)| *at)
                    .map(|(_, tax)| tax)
            });
        then.is_none_or(|then| now.data().tax <= then)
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
