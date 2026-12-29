//! Работник и его зарплата за месяц (задача 131 — этап 4 задачи 148): то,
//! с чего агент удерживает подоходный налог, соцплатёж и гербовый сбор
//! (`tax::payroll`). Первый случай — директор ՍՊԸ, тот же расчёт годится ԱՁ
//! с работником (решение человека 2026-12-07).
//!
//! # Что хранится
//!
//! О работнике — только имя, день приёма, день увольнения, как он платит
//! соцплатёж ([`Social`]) и с каких пор застрахован ([`Insured`]). Это
//! персональные данные третьего лица, и их ровно столько, сколько нужно
//! расчёту: ни номера соцкарты (ՀԾՀ), ни паспорта, ни года рождения — год
//! рождения решает соцплатёж (закон ՀՕ-244-Ն, ст. 5, ч. 1), но вместо него
//! человек отвечает, какой соцплатёж у работника, и этот ответ программа не
//! вычисляет (запись задачи 131, «Риски»). Ответ о соцплатеже меняется —
//! пенсионный возраст, заявление, вид на жительство, — и новый действует
//! с зарплаты за свой месяц ([`SocialChange`]), а прежние месяцы остаются
//! с прежним (формат 36). Зарплата — сумма, начисленная за месяц, в драмах: зарплату
//! в Армении начисляют в драмах, а агент удерживает с начисленной (НК,
//! ст. 142, ч. 1, п. 1 — метод начисления).
//!
//! # Пока людям не видно
//!
//! Заводит их экран зарплаты окна (`ui/payroll.rs`, задача 148, этап 5б,
//! 0.0.264), а он открыт только браузерным тестам: людям зарплату откроет
//! KV-192, поэтому у людей этих записей нет. Виды `employee` и `salary` — в `format::backup::KINDS`
//! и названы форматом 32 (0.0.263, шапка `format::FORMAT_VERSION`): копия
//! и код передачи берут их, а прежние версии назовут такую копию новее себя.
//!
//! Меняется только командами: запись не стирается, а помечается удалённой
//! (CLAUDE.md, «Записи не стираются»).
//!
//! В данных: работник — `{"name":"Արամ Պետրոսյան","hired":"2026-01-15",
//! "left":null,"social":"graded","social_later":[{"from":"2027-05-01",
//! "social":"flat"}],"insured":{"since":"2026-12-01"},"state_pays_from":null}`,
//! зарплата —
//! `{"employee":"<uuid>","year":2026,"month":1,"gross":300000}`.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

use super::date::Date;
use super::record::{RecordId, RecordMeta, Timestamp};
use super::text::Line;
use crate::format::Stored;

/// Как работник платит соцплатёж (закон ՀՕ-244-Ն; по закону, сверено по
/// тексту arlis 224823 2026-12-08). Ответ человека: год рождения и заявление
/// программа не спрашивает. Расширяется, а смысл вариантов не меняется
/// (Правило 2); `match` — без `_`. В данных — `"graded"`, `"flat"`, `"exempt"`,
/// `"foreigner"`.
///
/// Предел базы (ст. 6, ч. 6) программа применяет ко всем: работник может
/// заявлением от него отказаться (ст. 6, ч. 11), и тогда соцплатёж с большой
/// зарплаты больше, — этого ответа программа пока не спрашивает (решает
/// человек на этапе 5 задачи 148; ревью этапа 4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Social {
    /// Обязательный участник накопительной пенсии — родившийся
    /// с 1974-01-01, до пенсионного возраста (ст. 5, ч. 1, п. 1): 5 %,
    /// а с зарплаты больше порога — 10 % минус вычет (ст. 6, ч. 2, п. 1).
    Graded,
    /// Вступил по заявлению (родившийся раньше, ст. 5, ч. 1, п. 2) или
    /// достиг пенсионного возраста: 5 % без второй ступени (ст. 6, ч. 3, п. 1).
    Flat,
    /// Соцплатежа не платит: родился до 1974 года и заявления не подавал.
    /// Гербовый сбор платит, как все (ՀՕ-245-Ն, ст. 11, ч. 1, п. 1).
    Exempt,
    /// Иностранец или лицо без гражданства без права проживания (статуса)
    /// в Армении: ни соцплатежа (ՀՕ-244-Ն, ст. 5, ч. 3), ни гербового сбора
    /// (ՀՕ-245-Ն, ст. 11, ч. 2, п. 3; сверено по тексту arlis 230046
    /// 2026-12-08). Отдельно от [`Self::Exempt`]: у того сбор есть, и из
    /// одного ответа его было бы не узнать (ревью этапа 4).
    Foreigner,
}

/// Перемена ответа о соцплатеже: с зарплаты за месяц дня `from` работник
/// платит так — `social`. День — первый день месяца: соцплатёж считается за
/// месяц (ՀՕ-244-Ն, ст. 6, ч. 2). С версии формата 36.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocialChange {
    pub from: Date,
    pub social: Social,
}

/// С каких пор работник застрахован — от этого, а не только от зарплаты,
/// зависит, сколько взноса медстраховки удерживают (закон ՀՕ-459-Ն
/// в редакции ՀՕ-500-Ն, ст. 45, ч. 1, п. 3, 4, 6 «ա»; ст. 46, ч. 9–9.3; по
/// закону, сверено по тексту arlis 235730 2026-12-29). Ответ человека:
/// зарплаты у прежних работодателей программа не знает. Расширяется, а смысл
/// вариантов не меняется (rule 4); `match` — без `_`. В данных — `"before"`,
/// `{"since":"2026-12-01"}`. С версии формата 36. С какого месяца взнос платит
/// государство — не вариант, а свой день (`EmployeeData::state_pays_from`):
/// прежний ответ о месяцах до него остаётся.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Insured {
    /// До декабря 2026 года: за ноябрь 2025 года или за любой месяц с января
    /// по ноябрь 2026 года зарплата у одного работодателя была от 200 001 ֏
    /// (ст. 45, ч. 1, п. 3, 4).
    Before,
    /// Впервые — с зарплаты за месяц, первый день которого здесь (ст. 45,
    /// ч. 1, п. 6 «ա»): до него взноса нет. Так же — у гражданина до 18 лет:
    /// ст. 46, ч. 9–9.3 детей не называет, и первый взнос — с месяца после
    /// 18-летия.
    Since(Date),
}

/// Работник, как его заполнил человек.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize)]
pub struct EmployeeData {
    /// Имя — как его пишет человек; не пустое.
    pub name: Line,
    /// День приёма на работу.
    pub hired: Date,
    /// День увольнения — последний день работы; `None` — работает.
    pub left: Option<Date>,
    /// Как платит соцплатёж — до первой перемены ([`Self::social_later`]);
    /// `None` — не ответил, и соцплатёж не посчитан, а не ноль (Правило 6).
    /// Ответ на месяц — [`Self::social_in`].
    pub social: Option<Social>,
    /// Перемены ответа о соцплатеже по порядку дней, не больше
    /// [`EmployeeData::MAX_SOCIAL_CHANGES`]. С версии формата 36.
    pub social_later: Vec<SocialChange>,
    /// С каких пор застрахован; `None` — не ответил, и взнос медстраховки не
    /// посчитан, а не ноль. С версии формата 36.
    pub insured: Option<Insured>,
    /// С зарплаты за месяц этого первого дня взнос медстраховки платит
    /// государство: гражданин Армении и резидент 65 лет и старше — с месяца
    /// после того, как это записано о нём (закон ՀՕ-459-Ն, ст. 11, ч. 2, п. 2;
    /// ст. 12, ч. 4; ст. 14, ч. 2); `None` — не платит. Другие группы, за
    /// которые платит государство, у работодателя взнос всё равно платят,
    /// а Фонд возвращает его по заявлению (ст. 46, ч. 9.1, 9.2, 16). С версии
    /// формата 36.
    pub state_pays_from: Option<Date>,
}

/// Поля работника, как они лежат в данных, — до проверки.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmployeeFields {
    name: Line,
    hired: Date,
    left: Option<Date>,
    social: Option<Social>,
    /// С версии формата 36 (KV-148): у работника прежних версий ответ один
    /// на все месяцы.
    #[serde(default)]
    social_later: Vec<SocialChange>,
    /// С версии формата 36: у работника прежних версий ответа нет.
    #[serde(default)]
    insured: Option<Insured>,
    #[serde(default)]
    state_pays_from: Option<Date>,
}

/// Почему работник не записан.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EmployeeError {
    /// Имени нет.
    NoName,
    /// День увольнения раньше дня приёма.
    Backwards,
    /// Перемены ответа о соцплатеже не по порядку месяцев: новая — не позже
    /// прежней ([`EmployeeData::answer_social`]) — или их больше предела.
    SocialOrder,
    /// День перемены, первого взноса или взноса за счёт государства — не первый
    /// день месяца: так пишет только чужой файл.
    NotMonth,
    /// Работник убран: правка убранного легла бы в запись, которая так
    /// и осталась бы убранной (ревью этапа 4).
    Removed,
}

/// Первый день месяца дня `day` — так дни ответов лежат в данных.
pub fn month_of(day: Date) -> Date {
    Date::new(day.year(), day.month(), 1).unwrap_or(day)
}

impl EmployeeData {
    /// Перемен ответа о соцплатеже — с запасом на годы работы, а чужая
    /// копия не положит в окно миллион строк (rule 9).
    pub const MAX_SOCIAL_CHANGES: usize = 24;

    /// Годен ли работник: имя есть, увольнение не раньше приёма, перемены
    /// ответа о соцплатеже — по порядку месяцев и не больше предела, а месяцы
    /// — первыми днями.
    pub fn check(&self) -> Result<(), EmployeeError> {
        if self.name.is_empty() {
            return Err(EmployeeError::NoName);
        }
        if self.left.is_some_and(|left| left < self.hired) {
            return Err(EmployeeError::Backwards);
        }
        if self.social_later.len() > Self::MAX_SOCIAL_CHANGES
            || self
                .social_later
                .windows(2)
                .any(|pair| pair[0].from >= pair[1].from)
        {
            return Err(EmployeeError::SocialOrder);
        }
        let first = |day: Date| day.day() == 1;
        let insured = match self.insured {
            Some(Insured::Since(since)) => first(since),
            Some(Insured::Before) | None => true,
        };
        if !insured
            || !self.state_pays_from.is_none_or(first)
            || !self.social_later.iter().all(|change| first(change.from))
        {
            return Err(EmployeeError::NotMonth);
        }
        Ok(())
    }

    /// Как работник платит соцплатёж с зарплаты за месяц `month` года `year`:
    /// последняя перемена не позже этого месяца, а без неё — первый ответ.
    pub fn social_in(&self, year: u16, month: u8) -> Option<Social> {
        let day = Date::new(year, month, 1)?;
        self.social_later
            .iter()
            .rev()
            .find(|change| change.from <= day)
            .map_or(self.social, |change| Some(change.social))
    }

    /// Последний ответ о соцплатеже — его показывает и меняет форма.
    pub fn social_now(&self) -> Option<Social> {
        self.social_later
            .last()
            .map_or(self.social, |change| Some(change.social))
    }

    /// Новый ответ о соцплатеже. С днём `from` — перемена: он действует
    /// с зарплаты за месяц этого дня, а прежние месяцы остаются с прежним
    /// ответом. Без дня — прежний ответ был ошибкой и заменяется вместе
    /// с месяцами, о которых он был. Первого ответа ещё нет — дня не нужно:
    /// новый — обо всех месяцах. Тот же ответ, что сейчас, — ничего.
    pub fn answer_social(
        &mut self,
        social: Social,
        from: Option<Date>,
    ) -> Result<(), EmployeeError> {
        let now = self.social_now();
        if now == Some(social) {
            return Ok(());
        }
        let Some(from) = from.filter(|_| now.is_some()).map(month_of) else {
            match self.social_later.last_mut() {
                Some(change) => change.social = social,
                None => self.social = Some(social),
            }
            // Исправленный ответ сравнялся с прежним — перемены не было.
            self.forget_same();
            return Ok(());
        };
        if self
            .social_later
            .last()
            .is_some_and(|change| change.from >= from)
            || self.social_later.len() >= Self::MAX_SOCIAL_CHANGES
        {
            return Err(EmployeeError::SocialOrder);
        }
        self.social_later.push(SocialChange { from, social });
        Ok(())
    }

    /// Платит ли взнос медстраховки с зарплаты за месяц `month` года `year`
    /// государство ([`Self::state_pays_from`]).
    pub fn state_pays_in(&self, year: u16, month: u8) -> bool {
        self.state_pays_from
            .zip(Date::new(year, month, 1))
            .is_some_and(|(from, day)| from <= day)
    }

    /// Убрать последнюю перемену ответа о соцплатеже: снова действует прежний.
    pub fn undo_social(&mut self) {
        self.social_later.pop();
    }

    /// Убрать последнюю перемену, если она ничего не меняет.
    fn forget_same(&mut self) {
        let Some(last) = self.social_later.last().copied() else {
            return;
        };
        let before = match self.social_later.len() {
            1 => self.social,
            many => self.social_later.get(many - 2).map(|change| change.social),
        };
        if before == Some(last.social) {
            self.social_later.pop();
        }
    }

    /// Работал ли в месяце `month` года `year` хоть день: принят не позже
    /// его последнего дня и уволен не раньше первого.
    pub fn employed_in(&self, year: u16, month: u8) -> bool {
        let Some(first) = Date::new(year, month, 1) else {
            return false;
        };
        self.hired <= first.last_of_month() && self.left.is_none_or(|left| left >= first)
    }
}

/// Читается только то, что пропустил бы [`EmployeeData::check`]: иное —
/// порча, команда такого не пишет.
impl<'de> Deserialize<'de> for EmployeeData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let EmployeeFields {
            name,
            hired,
            left,
            social,
            social_later,
            insured,
            state_pays_from,
        } = EmployeeFields::deserialize(deserializer)?;
        let data = Self {
            name,
            hired,
            left,
            social,
            social_later,
            insured,
            state_pays_from,
        };
        data.check()
            .map_err(|error| de::Error::custom(format!("работник не годится: {error:?}")))?;
        Ok(data)
    }
}

/// Работник — запись.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Employee {
    meta: RecordMeta,
    data: EmployeeData,
}

impl Stored for Employee {
    const KIND: &'static str = "employee";

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }
}

impl Employee {
    /// Команда «новый работник».
    pub fn create(data: EmployeeData, now: Timestamp) -> Result<Self, EmployeeError> {
        data.check()?;
        Ok(Self {
            meta: RecordMeta::new(now),
            data,
        })
    }

    /// Команда «сохранить работника»: те же данные — `Ok(None)`, писать
    /// нечего.
    pub fn edit(&self, data: EmployeeData, now: Timestamp) -> Result<Option<Self>, EmployeeError> {
        if self.meta.is_deleted() {
            return Err(EmployeeError::Removed);
        }
        data.check()?;
        if data == self.data {
            return Ok(None);
        }
        let mut employee = self.clone();
        employee.meta.touch(now);
        employee.data = data;
        Ok(Some(employee))
    }

    /// Команда «убрать работника»: метка, а не стирание. `None` — уже убран.
    pub fn remove(&self, now: Timestamp) -> Option<Self> {
        if self.meta.is_deleted() {
            return None;
        }
        let mut employee = self.clone();
        employee.meta.delete(now);
        Some(employee)
    }

    /// Команда «вернуть убранного работника» — своя, а не правка: правка
    /// убранного — отказ ([`EmployeeError::Removed`], ревью этапа 4 задачи
    /// 148). Данные те же, что были, а его зарплаты месяцев не убирались
    /// и снова в расчёте. `None` — работник и так не убран.
    pub fn restore(&self, now: Timestamp) -> Option<Self> {
        if !self.meta.is_deleted() {
            return None;
        }
        let mut employee = self.clone();
        employee.meta.restore(now);
        Some(employee)
    }

    /// Постоянный идентификатор.
    pub const fn id(&self) -> RecordId {
        self.meta.id()
    }

    /// Убран ли.
    pub const fn is_deleted(&self) -> bool {
        self.meta.is_deleted()
    }

    /// Данные работника.
    pub const fn data(&self) -> &EmployeeData {
        &self.data
    }
}

/// Зарплата работника, начисленная за месяц.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize)]
pub struct SalaryData {
    /// Работник — идентификатор его записи.
    pub employee: RecordId,
    pub year: u16,
    /// Месяц: от 1 до 12.
    pub month: u8,
    /// Начислено за месяц, драмы; больше нуля.
    pub gross: i64,
}

/// Поля зарплаты, как они лежат в данных, — до проверки.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SalaryFields {
    employee: RecordId,
    year: u16,
    month: u8,
    gross: i64,
}

/// Почему зарплата не записана.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SalaryError {
    /// Сумма не больше нуля: месяц без зарплаты — без записи.
    NotPositive,
    /// Месяца нет в календаре.
    Month,
    /// В этом месяце работник не работал ни дня — уволен раньше или принят
    /// позже.
    NotEmployed,
    /// Работник убран.
    Removed,
}

impl SalaryData {
    /// Самая большая сумма за месяц: с запасом на любую зарплату, а подоходный
    /// налог и соцплатёж с неё помещаются в `i64` с лумами (Правило 13: чужая
    /// копия не положит переполнение в расчёт).
    pub const MAX_GROSS: i64 = 1_000_000_000_000;

    /// Годна ли зарплата сама по себе: сумма в пределах, месяц из календаря.
    fn check(&self) -> Result<(), SalaryError> {
        if self.gross <= 0 || self.gross > Self::MAX_GROSS {
            return Err(SalaryError::NotPositive);
        }
        if Date::new(self.year, self.month, 1).is_none() {
            return Err(SalaryError::Month);
        }
        Ok(())
    }
}

/// Читается только то, что пропустил бы [`SalaryData::check`].
impl<'de> Deserialize<'de> for SalaryData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let SalaryFields {
            employee,
            year,
            month,
            gross,
        } = SalaryFields::deserialize(deserializer)?;
        let data = Self {
            employee,
            year,
            month,
            gross,
        };
        data.check()
            .map_err(|error| de::Error::custom(format!("зарплата не годится: {error:?}")))?;
        Ok(data)
    }
}

/// Зарплата за месяц — запись.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Salary {
    meta: RecordMeta,
    data: SalaryData,
}

impl Stored for Salary {
    const KIND: &'static str = "salary";

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }
}

impl Salary {
    /// Команда «зарплата за месяц»: `gross` драмов работнику `employee` за
    /// месяц `month` года `year` — правка живой записи этого месяца,
    /// прочитанной в той же транзакции (`existing`, [`Self::current`]), или
    /// новая. Работник должен работать в этом месяце хоть день. `Ok(None)` —
    /// та же сумма, писать нечего.
    pub fn set(
        existing: Option<&Salary>,
        employee: &Employee,
        year: u16,
        month: u8,
        gross: i64,
        now: Timestamp,
    ) -> Result<Option<Self>, SalaryError> {
        if employee.is_deleted() {
            return Err(SalaryError::Removed);
        }
        let data = SalaryData {
            employee: employee.id(),
            year,
            month,
            gross,
        };
        data.check()?;
        if !employee.data().employed_in(year, month) {
            return Err(SalaryError::NotEmployed);
        }
        Ok(match existing.filter(|salary| !salary.is_deleted()) {
            Some(salary) if salary.data == data => None,
            Some(salary) => {
                let mut changed = salary.clone();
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

    /// Команда «убрать зарплату за месяц»: метка, а не стирание. `None` — уже
    /// убрана.
    pub fn remove(&self, now: Timestamp) -> Option<Self> {
        if self.meta.is_deleted() {
            return None;
        }
        let mut salary = self.clone();
        salary.meta.delete(now);
        Some(salary)
    }

    /// Зарплата работника `employee` за месяц: живая, изменённая последней.
    /// Живых бывает больше одной, когда зарплату записали на двух
    /// устройствах и слили копии (задача 41).
    pub fn current(
        salaries: &[Salary],
        employee: RecordId,
        year: u16,
        month: u8,
    ) -> Option<&Salary> {
        salaries
            .iter()
            .filter(|salary| {
                !salary.is_deleted()
                    && salary.data.employee == employee
                    && salary.data.year == year
                    && salary.data.month == month
            })
            .max_by_key(|salary| salary.meta.modified())
    }

    /// Постоянный идентификатор.
    pub const fn id(&self) -> RecordId {
        self.meta.id()
    }

    /// Убрана ли.
    pub const fn is_deleted(&self) -> bool {
        self.meta.is_deleted()
    }

    /// Данные зарплаты.
    pub const fn data(&self) -> &SalaryData {
        &self.data
    }
}

#[cfg(test)]
mod tests;
