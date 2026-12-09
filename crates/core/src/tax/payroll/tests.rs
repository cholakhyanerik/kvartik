//! Удержания с зарплаты — случаями, посчитанными руками по тексту законов
//! (НК, ст. 150, ч. 1 — 20 %; ՀՕ-244-Ն, ст. 6 — 5 %, 10 % минус 25 000 ֏,
//! предел — 15 × 75 000 = 1 125 000 ֏; ՀՕ-245-Ն, ст. 12 — 1 000 / 15 000 ֏,
//! ст. 11, ч. 2, п. 3 — без права проживания сбора нет; лумы отбрасываются —
//! НК, ст. 318, ч. 1), а не тем же кодом (Правило 2). Кто посчитал: агент
//! (Claude) вручную по тексту arlis 2026-12-08, рецензент reviewer-tax
//! пересчитал каждое число в тот же день; бухгалтер их не сверял (бухгалтера
//! у проекта нет — решение человека 2026-11-01).

use super::*;
use crate::model::date::Date;
use crate::model::payroll::{EmployeeData, Social};
use crate::model::record::Timestamp;
use crate::model::text::Line as Text;

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

/// Март 2026 года — правила всех трёх удержаний действуют.
fn march(gross: i64, social: Option<Social>) -> Withholding {
    Withholding::of(gross, social, 2026, 3)
}

/// Каждый случай — подоходный налог, соцплатёж, гербовый сбор и на руки,
/// посчитанные руками; провалы собираются, а не обрывают проверку.
#[test]
fn withholdings_follow_the_law_case_by_case() {
    use Social::{Exempt, Flat, Foreigner, Graded};
    // (зарплата, соцплатёж, подоходный, соцплатёж, сбор, на руки)
    let cases: [(i64, Social, i64, i64, i64, i64); 12] = [
        // Минимальная: 15 000 + 3 750 + 1 000, на руки 55 250.
        (75_000, Graded, 15_000, 3_750, 1_000, 55_250),
        // Лумы отбрасываются: 24 691,4 → 24 691; 6 172,85 → 6 172.
        (123_457, Graded, 24_691, 6_172, 1_000, 91_594),
        // Порог включительно — 5 %.
        (500_000, Graded, 100_000, 25_000, 1_000, 374_000),
        // На драм выше порога — 10 % минус 25 000: 50 000,1 → 50 000 − 25 000.
        (500_001, Graded, 100_000, 25_000, 1_000, 374_001),
        // Граница сбора включительно — 1 000 ֏.
        (1_000_000, Graded, 200_000, 75_000, 1_000, 724_000),
        // На драм выше — 15 000 ֏.
        (1_000_001, Graded, 200_000, 75_000, 15_000, 710_001),
        // Предел базы 1 125 000: 112 500 − 25 000 = 87 500.
        (1_125_000, Graded, 225_000, 87_500, 15_000, 797_500),
        // Сверх предела — тот же наибольший соцплатёж.
        (1_500_000, Graded, 300_000, 87_500, 15_000, 1_097_500),
        // По заявлению — 5 % без ступени.
        (600_000, Flat, 120_000, 30_000, 1_000, 449_000),
        // И с пределом: 5 % от 1 125 000 = 56 250.
        (2_000_000, Flat, 400_000, 56_250, 15_000, 1_528_750),
        // Не платит соцплатежа, а сбор платит.
        (300_000, Exempt, 60_000, 0, 1_000, 239_000),
        // Иностранец без права проживания — ни соцплатежа, ни сбора.
        (300_000, Foreigner, 60_000, 0, 0, 240_000),
    ];
    let mut wrong = Vec::new();
    for (gross, social, income, soc, stamp, net) in cases {
        let got = march(gross, Some(social));
        let want = (Some(income), Some(soc), Some(stamp), Some(net));
        let seen = (
            got.income_tax,
            got.social,
            got.stamp,
            got.net_without_health(),
        );
        if seen != want {
            wrong.push(format!("{gross} {social:?}: {seen:?}, а ждали {want:?}"));
        }
        // Медстраховку программа пока не считает — и на руки «не посчитано».
        if got.health.is_some() || got.net().is_some() {
            wrong.push(format!("{gross}: медстраховка или на руки посчитаны"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// «Нет значения» — не ноль (Правило 6): без ответа о работнике не
/// посчитаны ни соцплатёж, ни гербовый сбор — иностранец без права
/// проживания его не платит, — и на руки тоже; в 2025 году правил соцплатежа
/// и сбора в файле нет — их тоже нет, а подоходный налог (с 2023 года) есть;
/// до 2023 года нет ничего.
#[test]
fn what_is_unknown_stays_unknown() {
    let got = march(300_000, None);
    assert_eq!(
        (
            got.income_tax,
            got.social,
            got.stamp,
            got.net_without_health()
        ),
        (Some(60_000), None, None, None)
    );
    let old = Withholding::of(300_000, Some(Social::Graded), 2025, 6);
    assert_eq!(
        (
            old.income_tax,
            old.social,
            old.stamp,
            old.net_without_health()
        ),
        (Some(60_000), None, None, None)
    );
    let older = Withholding::of(300_000, Some(Social::Graded), 2022, 12);
    assert_eq!(
        (older.income_tax, older.withheld_without_health()),
        (None, None)
    );
}

fn employee(name: &str, hired: Date, social: Option<Social>, now: i64) -> Employee {
    Employee::create(
        EmployeeData {
            name: Text::new(name).expect("имя"),
            hired,
            left: None,
            social,
        },
        at(now),
    )
    .expect("работник")
}

/// Месяц агента: директор с зарплатой 300 000 ֏ и работник без внесённой
/// зарплаты — суммы по тем, у кого она есть, и месяц неполон; внесли —
/// полон; убранный работник не считается вовсе.
#[test]
fn a_month_sums_its_employees_and_names_who_is_missing() {
    let director = employee("Արամ", day(2026, 1, 1), Some(Social::Graded), 1_000);
    let clerk = employee("Анна", day(2026, 3, 10), Some(Social::Flat), 2_000);
    let gone = employee("Gone", day(2026, 1, 1), Some(Social::Graded), 3_000)
        .remove(at(4_000))
        .expect("убран");
    let salary = |who: &Employee, gross: i64, now: i64| {
        Salary::set(None, who, 2026, 3, gross, at(now))
            .expect("зарплата")
            .expect("новая")
    };
    let pay = [salary(&director, 300_000, 5_000)];
    let employees = [director.clone(), clerk.clone(), gone];
    let month = Month::of(&employees, &pay, 2026, 3);
    assert_eq!(month.lines.len(), 1);
    assert_eq!(month.missing, vec![clerk.id()]);
    assert!(!month.complete_without_health());
    assert_eq!(
        (
            month.gross(),
            month.income_tax(),
            month.social(),
            month.stamp()
        ),
        (300_000, Some(60_000), Some(15_000), Some(1_000))
    );

    // Работнику внесли 100 000 ֏: 20 000, 5 % — 5 000, сбор 1 000.
    let pay = [pay[0].clone(), salary(&clerk, 100_000, 6_000)];
    let month = Month::of(&employees, &pay, 2026, 3);
    assert!(month.complete_without_health());
    assert!(!month.complete(), "без медстраховки месяц полным не назван");
    assert_eq!(
        (
            month.gross(),
            month.income_tax(),
            month.social(),
            month.stamp()
        ),
        (400_000, Some(80_000), Some(20_000), Some(2_000))
    );
    // Удержано без медстраховки — 102 000; всё посчитано (этап 5б).
    assert_eq!(month.withheld_without_health(), Some(102_000));
    assert_eq!(month.withheld_counted(), Some(102_000));
    // Февраль: работник ещё не принят — его в месяце нет.
    let february = Month::of(&employees, &[], 2026, 2);
    assert_eq!(february.missing, vec![director.id()]);
    assert_eq!(
        february.withheld_counted(),
        None,
        "не посчитано ничего — не ноль"
    );

    // Без ответа о соцплатеже: целого нет, а посчитанное — подоходный налог
    // 20 000 и сбор директора: 60 000 + 15 000 + 1 000 + 20 000 = 96 000.
    let unknown = employee("Ani", day(2026, 3, 1), None, 7_000);
    let pay = [pay[0].clone(), salary(&unknown, 100_000, 8_000)];
    let month = Month::of(&[director, unknown], &pay, 2026, 3);
    assert_eq!(month.withheld_without_health(), None);
    assert_eq!(month.withheld_counted(), Some(96_000));
}
