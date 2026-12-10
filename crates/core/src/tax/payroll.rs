//! Удержания с зарплаты работника за месяц (задача 131 — этап 4 задачи 148):
//! подоходный налог, соцплатёж и гербовый сбор, которые агент — ՍՊԸ или
//! ԱՁ, выплачивающие зарплату, — исчисляет, удерживает и до 20-го следующего
//! месяца отражает в месячном расчёте и перечисляет (файл правил:
//! `payroll_tax`, `payroll_social`, `minimum_wage`, `payroll_stamp`; по
//! закону, сверено по тексту arlis 2026-12-08 — шапки записей в
//! `tax::rules`).
//!
//! # Как считается
//!
//! - Подоходный налог — ставка с начисленной зарплаты (НК, ст. 150, ч. 1;
//!   ст. 152, ч. 1). Соцплатёж и гербовый сбор базу не уменьшают: такого
//!   вычета в ст. 147 НК нет.
//! - Соцплатёж — по ответу о работнике (`model::payroll::Social`): со
//!   ступенью или без, а с части зарплаты сверх `cap_wages` минимальных
//!   зарплат — ничего (ՀՕ-244-Ն, ст. 6, ч. 2, 3, 6, 7). Ответа нет — «не
//!   посчитан», а не ноль (Правило 6).
//! - Гербовый сбор — ступенью шкалы по зарплате месяца (ՀՕ-245-Ն, ст. 12,
//!   ч. 1, п. 1).
//! - Каждая сумма — целыми драмами, лумы отброшены: в налоговых расчётах
//!   единица — драм, «լումաներն անտեսվում են» (НК, ст. 318, ч. 1;
//!   `rules::Percent::of`).
//! - Иностранец без права проживания не платит ни соцплатежа, ни гербового
//!   сбора (ՀՕ-244-Ն, ст. 5, ч. 3; ՀՕ-245-Ն, ст. 11, ч. 2, п. 3).
//! - На руки — начисленное без всех удержаний, и только когда посчитаны все,
//!   медстраховка тоже ([`Withholding::net`]); без неё — отдельно
//!   ([`Withholding::net_without_health`]), и так и названо.
//!
//! # Чего здесь нет
//!
//! Взноса медстраховки работника. В 2026 году его платят только с зарплаты от
//! 200 001 ֏ у одного работодателя, 4 800 или 10 800 ֏, а начатый — 12 месяцев
//! и при меньшей зарплате, и в месячный расчёт он не идёт (ՀՕ-459-Ն, ст. 45,
//! ч. 1, п. 3–4; ст. 46, ч. 9, 11, 14); с 2027 года — 10 800 ֏ за каждого
//! работника через агента и в месячном расчёте (ст. 13, ч. 1; ст. 14, ч. 3;
//! ст. 15, ч. 1; ст. 45, ч. 1, п. 6, 8), а удерживается ли он из зарплаты,
//! закон прямо не говорит — слова «պահում» о нём нет (сверено по тексту
//! arlis 230432 2026-12-08). Как его считать, решает человек (отчёт этапа 4
//! задачи 148); до того [`Withholding::health`] — всегда «не посчитан»,
//! а с ним и «на руки», и полнота месяца: на руки без него — не на руки, если
//! взнос удерживается из зарплаты (ревью этапа 4, Правило 6). Предел базы
//! соцплатежа — у всех: отказ от него заявлением (ՀՕ-244-Ն, ст. 6, ч. 11)
//! программа пока не спрашивает. Отпусков, больничных, премий, расчёта при
//! увольнении нет вовсе (запись задачи 131, «Чего не делать»).

use super::rules::{self, Rule, Rules};
use crate::i18n::Key;
use crate::model::date::Date;
use crate::model::payroll::{Employee, Salary, Social};
use crate::model::record::RecordId;

/// Удержания с зарплаты одного работника за месяц. «Нет значения» — `None`:
/// правила на месяц нет или ответа о соцплатеже нет.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Withholding {
    /// Начислено за месяц, драмы.
    pub gross: i64,
    /// Подоходный налог.
    pub income_tax: Option<i64>,
    /// Соцплатёж; у того, кто его не платит, — `Some(0)`.
    pub social: Option<i64>,
    /// Гербовый сбор.
    pub stamp: Option<i64>,
    /// Взнос медстраховки — пока не считается (шапка модуля).
    pub health: Option<i64>,
}

impl Withholding {
    /// Удержания с зарплаты `gross` драмов за месяц `month` года `year`
    /// у работника, который платит соцплатёж так: `social` (`None` — не
    /// ответил). Правила — на первый день месяца: запись правил — о месяце
    /// зарплаты.
    pub fn of(gross: i64, social: Option<Social>, year: u16, month: u8) -> Self {
        Self::by(rules::armenia(), gross, social, year, month)
    }

    /// То же по правилам `all` — для тестов с правилами из текста.
    pub fn by(all: &Rules, gross: i64, answer: Option<Social>, year: u16, month: u8) -> Self {
        let day = Date::new(year, month, 1);
        let income_tax = on(all.payroll_tax(), day).map(|rule| rule.rate.of(gross));
        let social = answer.and_then(|social| match social {
            Social::Exempt | Social::Foreigner => Some(0),
            Social::Graded | Social::Flat => {
                let rule = on(all.payroll_social(), day)?;
                let minimum = on(all.minimum_wage(), day)?;
                // С части сверх предела соцплатёж не исчисляется (ч. 6), и
                // наибольший — от самого предела (ч. 7, п. 1, «գ»).
                let cap = minimum.monthly.checked_mul(i64::from(rule.cap_wages))?;
                let base = gross.min(cap);
                Some(match social {
                    Social::Graded if gross > rule.threshold => {
                        (rule.high_rate.of(base) - rule.high_minus).max(0)
                    }
                    Social::Graded => rule.rate.of(base),
                    Social::Flat | Social::Exempt | Social::Foreigner => rule.flat_rate.of(base),
                })
            }
        });
        // Без права проживания сбора нет (ՀՕ-245-Ն, ст. 11, ч. 2, п. 3), а без
        // ответа о работнике — не узнать, иностранец ли он.
        let stamp = match answer {
            Some(Social::Foreigner) => Some(0),
            Some(Social::Graded | Social::Flat | Social::Exempt) => {
                on(all.payroll_stamp(), day).and_then(|rule| rule.of(gross))
            }
            None => None,
        };
        Self {
            gross,
            income_tax,
            social,
            stamp,
            health: None,
        }
    }

    /// Удержания без взноса медстраховки — подоходный налог, соцплатёж
    /// и гербовый сбор; `None` — хоть одно не посчитано.
    pub fn withheld_without_health(&self) -> Option<i64> {
        Some(self.income_tax? + self.social? + self.stamp?)
    }

    /// На руки без взноса медстраховки (шапка модуля) — так и называть его
    /// в окне; `None` — удержания посчитаны не все.
    pub fn net_without_health(&self) -> Option<i64> {
        self.withheld_without_health()
            .map(|withheld| self.gross - withheld)
    }

    /// На руки — начисленное без всех удержаний; `None` — хоть одно не
    /// посчитано, взнос медстраховки тоже: пока его программа не считает,
    /// на руки — всегда «не посчитано» (Правило 6).
    pub fn net(&self) -> Option<i64> {
        let health = self.health?;
        self.withheld_without_health()
            .map(|withheld| self.gross - withheld - health)
    }
}

/// Как работник платит соцплатёж — словами (задача 148, этап 5б): экран
/// зарплаты и лист выгрузки говорят одно. Слова — предложение агента, решает
/// человек (запись задачи 148).
pub const fn social_key(social: Social) -> Key {
    match social {
        Social::Graded => Key::SocialGraded,
        Social::Flat => Key::SocialFlat,
        Social::Exempt => Key::SocialExempt,
        Social::Foreigner => Key::SocialForeigner,
    }
}

/// Запись правил на день `day`; `None` — дня нет (месяц не из календаря) или
/// правила на него нет.
fn on<R: Rule>(records: &[R], day: Option<Date>) -> Option<&R> {
    day.and_then(|day| rules::on(records, day))
}

/// Строка месяца — работник и его удержания.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Line {
    pub employee: RecordId,
    pub withholding: Withholding,
}

/// Зарплата всех работников за месяц — то, что идёт в месячный расчёт агента.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Month {
    pub year: u16,
    pub month: u8,
    /// Работники с зарплатой за месяц.
    pub lines: Vec<Line>,
    /// Работавшие в месяце хоть день, у кого зарплата за него не внесена:
    /// без неё расчёт месяца неполон — месяц без начисления бывает
    /// (неоплачиваемый отпуск), но программа этого не знает.
    pub missing: Vec<RecordId>,
}

impl Month {
    /// Месяц `month` года `year` по работникам `employees` и зарплатам
    /// `salaries` — всем, с убранными: убранные не считаются.
    pub fn of(employees: &[Employee], salaries: &[Salary], year: u16, month: u8) -> Self {
        let mut lines = Vec::new();
        let mut missing = Vec::new();
        for employee in employees.iter().filter(|employee| !employee.is_deleted()) {
            let data = employee.data();
            match Salary::current(salaries, employee.id(), year, month) {
                Some(salary) => lines.push(Line {
                    employee: employee.id(),
                    withholding: Withholding::of(salary.data().gross, data.social, year, month),
                }),
                None if data.employed_in(year, month) => missing.push(employee.id()),
                None => {}
            }
        }
        Self {
            year,
            month,
            lines,
            missing,
        }
    }

    /// Сумма поля `field` по строкам; `None` — у кого-то оно не посчитано.
    fn sum(&self, field: impl Fn(&Withholding) -> Option<i64>) -> Option<i64> {
        self.lines.iter().map(|line| field(&line.withholding)).sum()
    }

    /// Начислено всем за месяц.
    pub fn gross(&self) -> i64 {
        self.lines.iter().map(|line| line.withholding.gross).sum()
    }

    /// Подоходный налог всех; `None` — у кого-то не посчитан.
    pub fn income_tax(&self) -> Option<i64> {
        self.sum(|withholding| withholding.income_tax)
    }

    /// Соцплатёж всех; `None` — у кого-то не посчитан.
    pub fn social(&self) -> Option<i64> {
        self.sum(|withholding| withholding.social)
    }

    /// Гербовый сбор всех; `None` — у кого-то не посчитан.
    pub fn stamp(&self) -> Option<i64> {
        self.sum(|withholding| withholding.stamp)
    }

    /// Удержано у всех без взноса медстраховки — подоходный налог, соцплатёж
    /// и гербовый сбор; `None` — у кого-то хоть одно не посчитано.
    pub fn withheld_without_health(&self) -> Option<i64> {
        self.sum(Withholding::withheld_without_health)
    }

    /// Сумма того, что из удержаний без медстраховки посчитано, — для срока,
    /// когда посчитано не всё (личный календарь, `tax::calendar`); `None` —
    /// не посчитано ничего: ноль выглядел бы расчётом (Правило 6).
    pub fn withheld_counted(&self) -> Option<i64> {
        self.lines
            .iter()
            .flat_map(|line| {
                let withholding = line.withholding;
                [
                    withholding.income_tax,
                    withholding.social,
                    withholding.stamp,
                ]
            })
            .flatten()
            .reduce(|sum, part| sum.saturating_add(part))
    }

    /// Полон ли месяц: зарплата внесена у всех, кто работал, и все удержания
    /// посчитаны, медстраховка тоже — пока её программа не считает, месяц
    /// с зарплатой полон не бывает (шапка модуля).
    pub fn complete(&self) -> bool {
        self.missing.is_empty()
            && self
                .lines
                .iter()
                .all(|line| line.withholding.net().is_some())
    }

    /// То же без взноса медстраховки: зарплата внесена у всех, кто работал,
    /// и подоходный налог, соцплатёж и гербовый сбор посчитаны.
    pub fn complete_without_health(&self) -> bool {
        self.missing.is_empty()
            && self
                .lines
                .iter()
                .all(|line| line.withholding.withheld_without_health().is_some())
    }
}

/// Работник в разделе I месячного расчёта — строка на каждого, кто работал
/// в месяце, «независимо от того, получал ли он доход» (приказ N 300-Ն,
/// приложение N 1, п. 2 порядка), и на каждого с внесённой зарплатой.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Row {
    pub employee: RecordId,
    /// Зарплата месяца (1.6); `None` — не внесена.
    pub salary: Option<i64>,
    /// Подоходный налог (1.13).
    pub income_tax: Option<i64>,
    /// Соцплатёж (1.14) — его система заполнит сама, здесь он для сверки.
    pub social: Option<i64>,
    /// Гербовый сбор (1.14.1) — так же.
    pub stamp: Option<i64>,
    /// Ответа о соцплатеже нет: тогда не узнать и того, не иностранец ли он
    /// без статуса проживания — а тот идёт в раздел II, а не сюда.
    pub unanswered: bool,
}

/// Строка раздела II — зарплата иностранцев без статуса проживания одной
/// суммой (НК, ст. 156, ч. 1: о них — только сводные данные). Суммы — только
/// у полной строки: зарплата внесена у всех таких, кто работал; иначе —
/// `None`, а не неполная сумма: её скопировали бы в форму как расчёт
/// (Правило 6; ревью налога этапа 5в). Работник без ответа о соцплатеже
/// строку не делает неполной: у его строки раздела I окно говорит, что
/// иностранец ушёл бы сюда.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Foreigners {
    /// Общая сумма дохода (2.2).
    pub income: Option<i64>,
    /// Ставка (2.3) — подоходного налога на месяц; `None` — правила нет.
    pub rate: Option<rules::Percent>,
    /// Число получателей (2.4).
    pub count: Option<usize>,
    /// Подоходный налог (2.5) — сумма налогов каждого: лумы отброшены у
    /// каждого, как в его удержании.
    pub tax: Option<i64>,
}

/// Числа месячного расчёта агента полями формы ՊԵԿ (задача 148, этап 5в):
/// приложение N 1 приказа N 300-Ն, номера граф — запись файла правил
/// `payroll_form` на месяц. Что система заполняет сама — соцплатёж, сбор,
/// взнос медстраховки и сводные данные, — здесь для сверки; что агент
/// вписывает — зарплата и подоходный налог; чего программа не знает —
/// отработанных часов (1.15) и свободных рабочих мест (1.20), — окно так
/// и называет. Пособий, договоров подряда, пассивных доходов и дивидендов
/// программа не ведёт: их графы пусты.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Numbers {
    pub year: u16,
    pub month: u8,
    /// Номера граф редакции формы на месяц.
    pub form: &'static rules::PayrollForm,
    /// Раздел I — по дню приёма, потом по имени, как на экране зарплаты.
    pub rows: Vec<Row>,
    /// Раздел II, строка иностранцев без статуса проживания; `None` — таких
    /// в месяце нет: ни с зарплатой, ни работавших без неё.
    pub foreigners: Option<Foreigners>,
    /// Работавшие в месяце иностранцы без статуса проживания, у кого
    /// зарплата не внесена: строки в разделе I у них нет, а без зарплаты
    /// раздел II неполон.
    pub foreigners_missing: Vec<RecordId>,
}

impl Numbers {
    /// Числа месяца `month` года `year` по работникам `employees`
    /// и зарплатам `salaries` — всем, с убранными; `None` — записи формы на
    /// месяц нет (до 2026 года): номеров граф программа не знает.
    pub fn of(employees: &[Employee], salaries: &[Salary], year: u16, month: u8) -> Option<Self> {
        let form = on(rules::armenia().payroll_form(), Date::new(year, month, 1))?;
        Some(Self::with(form, employees, salaries, year, month))
    }

    /// То же по записи формы `form` — для тестов с правилами из текста.
    pub fn with(
        form: &'static rules::PayrollForm,
        employees: &[Employee],
        salaries: &[Salary],
        year: u16,
        month: u8,
    ) -> Self {
        let totals = Month::of(employees, salaries, year, month);
        let find = |id: RecordId| employees.iter().find(|employee| employee.id() == id);
        let mut rows = Vec::new();
        // Сумма дохода, число и налог иностранцев с зарплатой.
        let mut paid: Option<(i64, usize, Option<i64>)> = None;
        let mut foreigners_missing = Vec::new();
        for line in &totals.lines {
            let Some(employee) = find(line.employee) else {
                continue;
            };
            let social = employee.data().social;
            let withholding = line.withholding;
            if social == Some(Social::Foreigner) {
                let (income, count, tax) = paid.get_or_insert((0, 0, Some(0)));
                *income = income.saturating_add(withholding.gross);
                *count += 1;
                *tax = tax
                    .zip(withholding.income_tax)
                    .map(|(sum, tax)| sum.saturating_add(tax));
            } else {
                rows.push(Row {
                    employee: line.employee,
                    salary: Some(withholding.gross),
                    income_tax: withholding.income_tax,
                    social: withholding.social,
                    stamp: withholding.stamp,
                    unanswered: social.is_none(),
                });
            }
        }
        for id in &totals.missing {
            let Some(employee) = find(*id) else {
                continue;
            };
            let social = employee.data().social;
            if social == Some(Social::Foreigner) {
                foreigners_missing.push(*id);
            } else {
                rows.push(Row {
                    employee: *id,
                    salary: None,
                    income_tax: None,
                    social: None,
                    stamp: None,
                    unanswered: social.is_none(),
                });
            }
        }
        // Строка раздела II — когда иностранцы в месяце есть; суммы — только
        // у полной.
        let whole = foreigners_missing.is_empty();
        let foreigners = (paid.is_some() || !foreigners_missing.is_empty()).then(|| {
            let (income, count, tax) = paid.unwrap_or((0, 0, Some(0)));
            Foreigners {
                income: whole.then_some(income),
                rate: on(rules::armenia().payroll_tax(), Date::new(year, month, 1))
                    .map(|rule| rule.rate),
                count: whole.then_some(count),
                tax: tax.filter(|_| whole),
            }
        });
        // Как на экране зарплаты: по дню приёма, потом по имени.
        rows.sort_by_cached_key(|row| {
            find(row.employee).map(|employee| {
                let data = employee.data();
                (data.hired, data.name.as_str().to_owned())
            })
        });
        Self {
            year,
            month,
            form,
            rows,
            foreigners,
            foreigners_missing,
        }
    }

    /// Полны ли числа: зарплата внесена у всех, кто работал, ответ
    /// о соцплатеже есть у каждого и все суммы посчитаны. Без этого сводные
    /// данные — «не посчитано»: неполная сумма выглядела бы расчётом
    /// (Правило 6).
    fn complete(&self) -> bool {
        self.foreigners_missing.is_empty()
            && self.rows.iter().all(|row| {
                !row.unanswered
                    && row.salary.is_some()
                    && row.income_tax.is_some()
                    && row.social.is_some()
                    && row.stamp.is_some()
            })
            && self
                .foreigners
                .is_none_or(|foreigners| foreigners.tax.is_some())
    }

    /// Сумма графы `field` раздела I — только у полных чисел.
    fn sum(&self, field: impl Fn(&Row) -> Option<i64>) -> Option<i64> {
        if !self.complete() {
            return None;
        }
        self.rows.iter().map(field).sum()
    }

    /// Подоходный налог исчисленный и к уплате (3.1 и 3.4): раздела I
    /// и раздела II вместе.
    pub fn income_tax(&self) -> Option<i64> {
        let own = self.sum(|row| row.income_tax)?;
        let foreigners = self
            .foreigners
            .map_or(Some(0), |foreigners| foreigners.tax)?;
        Some(own.saturating_add(foreigners))
    }

    /// Соцплатёж к уплате (3.5).
    pub fn social(&self) -> Option<i64> {
        self.sum(|row| row.social)
    }

    /// Гербовый сбор к уплате (3.6).
    pub fn stamp(&self) -> Option<i64> {
        self.sum(|row| row.stamp)
    }
}

#[cfg(test)]
mod tests;
