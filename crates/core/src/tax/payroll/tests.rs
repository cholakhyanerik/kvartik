//! Удержания с зарплаты — случаями, посчитанными руками по тексту законов
//! (НК, ст. 150, ч. 1 — 20 %; ՀՕ-244-Ն, ст. 6 — 5 %, 10 % минус 25 000 ֏,
//! предел — 15 × 75 000 = 1 125 000 ֏; ՀՕ-245-Ն, ст. 12 — 1 000 / 15 000 ֏,
//! ст. 11, ч. 2, п. 3 — без права проживания сбора нет; лумы отбрасываются —
//! НК, ст. 318, ч. 1; ՀՕ-459-Ն, ст. 46, ч. 9–9.3 — взнос медстраховки, шапки
//! его тестов), а не тем же кодом (Правило 2). Кто посчитал: агент
//! (Claude) вручную по тексту arlis 2026-12-08, рецензент reviewer-tax
//! пересчитал каждое число в тот же день; бухгалтер их не сверял (бухгалтера
//! у проекта нет — решение человека 2026-11-01).

use super::*;
use crate::model::date::Date;
use crate::model::payroll::{EmployeeData, Insured, Social};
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
    by(gross, social, None, 2026, 3)
}

/// Удержания по правилам программы у работника с такими ответами.
fn by(
    gross: i64,
    social: Option<Social>,
    insured: Option<Insured>,
    year: u16,
    month: u8,
) -> Withholding {
    let answers = Answers {
        social,
        insured,
        state_pays: false,
    };
    Withholding::by(rules::armenia(), gross, answers, year, month)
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
        // Ответа о медстраховке нет — и на руки «не посчитано»; а иностранца
        // без права проживания закон не страхует (ՀՕ-459-Ն, ст. 11, ч. 1,
        // п. 2), и ответа не нужно.
        let known = social == Foreigner;
        if got.health.is_some() != known || got.net() != known.then_some(net) {
            wrong.push(format!("{gross} {social:?}: взнос {:?}", got.health));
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
    let old = by(300_000, Some(Social::Graded), None, 2025, 6);
    assert_eq!(
        (
            old.income_tax,
            old.social,
            old.stamp,
            old.net_without_health()
        ),
        (Some(60_000), None, None, None)
    );
    let older = by(300_000, Some(Social::Graded), None, 2022, 12);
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
            social_later: Vec::new(),
            insured: None,
            state_pays_from: None,
        },
        at(now),
    )
    .expect("работник")
}

/// Взнос медстраховки работника — случаями, посчитанными руками по тексту
/// закона ՀՕ-459-Ն в редакции ՀՕ-500-Ն (arlis 235730; ст. 13, ч. 1; ст. 45,
/// ч. 1, п. 3, 4, 6 «ա»; ст. 46, ч. 9–9.3; агент 2026-12-29) и по ответу ՊԵԿ
/// ԿՊ//3-3/17289-2026, вопрос 4: сколько удержать, сколько за счёт
/// работодателя и сколько на руки. Все — со ступенью соцплатежа: от 200 000
/// подоходный 40 000, соцплатёж 10 000, сбор 1 000, остаётся 149 000.
#[test]
fn the_premium_follows_the_law_case_by_case() {
    let december = Insured::Since(day(2026, 12, 1));
    let february = Insured::Since(day(2027, 2, 1));
    // (год, месяц, зарплата, ответ, удержать, работодатель, на руки)
    let cases = [
        // Впервые, ч. 9.1, п. 1: до 200 000 включительно.
        (2026, 12, 200_000, december, 2_000, 4_400, 147_000),
        // На драм больше — п. 2: 40 000,2 и 10 000,05 — без лумов.
        (2026, 12, 200_001, december, 4_800, 0, 144_201),
        (2027, 3, 500_000, december, 4_800, 0, 369_200),
        // П. 3 — вся ставка: остаётся 374 001.
        (2027, 3, 500_001, december, 10_800, 0, 363_201),
        // Раньше: за декабрь 2026 года — ч. 9, с января 2027 — ч. 9.2, при любой
        // зарплате.
        (2026, 12, 200_000, Insured::Before, 4_800, 0, 144_200),
        (2026, 12, 500_001, Insured::Before, 10_800, 0, 363_201),
        (2027, 1, 200_000, Insured::Before, 10_800, 0, 138_200),
        // Принят в январе 2027 года: первый взнос — с февраля. От 100 000 —
        // 20 000, 5 000 и 1 000, остаётся 74 000.
        (2027, 1, 100_000, february, 0, 0, 74_000),
        (2027, 2, 100_000, february, 2_000, 4_400, 72_000),
        // Не хватает: от 3 000 остаётся 3 000 − 600 − 150 − 1 000 = 1 250 —
        // взнос целиком у работодателя (ст. 15, ч. 10, п. 1).
        (2027, 2, 3_000, december, 0, 6_400, 1_250),
        // От 4 000 — ровно 2 000: хватает.
        (2027, 2, 4_000, december, 2_000, 4_400, 0),
        // И вся ставка: от 15 000 остаётся 10 250 — меньше 10 800.
        (2027, 2, 15_000, Insured::Before, 0, 10_800, 10_250),
        // До декабря 2026 года тому, чей первый взнос с декабря, — ничего.
        (2026, 3, 100_000, december, 0, 0, 74_000),
    ];
    let mut wrong = Vec::new();
    for (year, month, gross, insured, withheld, employer, net) in cases {
        let got = by(gross, Some(Social::Graded), Some(insured), year, month);
        let want = Some(Premium { withheld, employer });
        if got.health != want || got.net() != Some(net) {
            wrong.push(format!(
                "{month:02}.{year} {gross} {insured:?}: {:?} и {:?}, а ждали {want:?} и {net}",
                got.health,
                got.net()
            ));
        }
    }
    // Застрахованному раньше взнос до декабря 2026 года программа не считает,
    // и без ответа — тоже: не ноль.
    for (insured, year, month) in [(Some(Insured::Before), 2026, 11), (None, 2027, 1)] {
        let got = by(300_000, Some(Social::Graded), insured, year, month);
        if got.health.is_some() || got.net().is_some() {
            wrong.push(format!("{month:02}.{year} {insured:?}: {:?}", got.health));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Зарплаты за месяц не было, а договор в силе — взнос платит работодатель:
/// впервые застрахованному — 2 000 + 4 400 (ст. 46, ч. 20.3, 9.1, п. 1),
/// раньше — 4 800 за декабрь 2026 года (ч. 20, ч. 9, п. 1) и вся ставка
/// с 2027 (ст. 15, ч. 10, п. 1); подсказка первого месяца взноса — по
/// ст. 45, ч. 1, п. 6 «ա».
#[test]
fn an_unpaid_month_and_the_first_premium_follow_the_law() {
    let mut wrong = Vec::new();
    let mut data = employee("Արամ", day(2026, 1, 1), Some(Social::Graded), 1)
        .data()
        .clone();
    let december = Insured::Since(day(2026, 12, 1));
    for (insured, year, month, want) in [
        (Some(december), 2026, 12, Some(6_400)),
        (Some(december), 2027, 5, Some(6_400)),
        (Some(Insured::Before), 2026, 12, Some(4_800)),
        (Some(Insured::Before), 2027, 5, Some(10_800)),
        (Some(Insured::Since(day(2027, 6, 1))), 2027, 5, Some(0)),
        (Some(Insured::Before), 2026, 11, None),
        (None, 2027, 5, None),
    ] {
        data.insured = insured;
        let got = unpaid_premium(&data, year, month);
        if got != want {
            wrong.push(format!(
                "{month:02}.{year} {insured:?}: {got:?}, а не {want:?}"
            ));
        }
    }
    // 65 лет исполнилось в мае 2027 года: за май взнос ещё есть, с июня платит
    // государство (ст. 12, ч. 4), и прежние месяцы — как были.
    data.insured = Some(Insured::Before);
    data.state_pays_from = Some(day(2027, 6, 1));
    let withheld = |month: u8| {
        Withholding::of(300_000, &data, 2027, month)
            .health
            .map(|health| health.withheld)
    };
    if (withheld(5), withheld(6)) != (Some(10_800), Some(0))
        || unpaid_premium(&data, 2027, 6) != Some(0)
    {
        wrong.push(format!(
            "65 лет в мае: {:?}, {:?}",
            withheld(5),
            withheld(6)
        ));
    }
    data.insured = None;
    if !Answers::on(&data, 2027, 5).uninsured() || Answers::on(&data, 2027, 6).uninsured() {
        wrong.push("ответ спрошен там, где взнос платит государство".to_owned());
    }
    for (hired, want) in [
        // Зарплата за ноябрь 2026 года есть — с декабря.
        (day(2026, 11, 30), day(2026, 12, 1)),
        // Принят позже: месяц после первого с зарплатой, а этот первый — не
        // раньше января 2027 года.
        (day(2026, 12, 1), day(2027, 2, 1)),
        (day(2027, 1, 15), day(2027, 2, 1)),
        (day(2027, 3, 10), day(2027, 4, 1)),
        (day(2027, 12, 31), day(2028, 1, 1)),
    ] {
        let got = first_premium(hired);
        if got != Some(want) {
            wrong.push(format!("принят {hired:?}: {got:?}, а не {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Месяц со взносами: январь 2027 года, 200 000 впервые и 500 001 раньше.
/// Удержать без взносов 51 000 + 126 000 = 177 000, взносов из зарплаты
/// 2 000 + 10 800, за счёт работодателя 4 400; перечислить 194 200 — это
/// и сумма срока. Числа расчёта: 1.14.2 — 6 400 и 10 800, 3.7 — 17 200. Без
/// ответа хоть у одного — сумма срока без взносов, и так и названа.
#[test]
fn a_month_with_premiums_is_whole() {
    let with = |name: &str, insured: Option<Insured>, now: i64| {
        let mut data = employee(name, day(2026, 1, 1), Some(Social::Graded), now)
            .data()
            .clone();
        data.insured = insured;
        Employee::create(data, at(now)).expect("работник")
    };
    let first = with("Արամ", Some(Insured::Since(day(2026, 12, 1))), 1_000);
    let before = with("Անի", Some(Insured::Before), 2_000);
    let unknown = with("Գոռ", None, 3_000);
    let salary = |who: &Employee, month: u8, year: u16, gross: i64| {
        Salary::set(None, who, year, month, gross, at(9_000))
            .expect("зарплата")
            .expect("новая")
    };
    let pay = [
        salary(&first, 1, 2027, 200_000),
        salary(&before, 1, 2027, 500_001),
        salary(&unknown, 1, 2027, 200_000),
        salary(&first, 12, 2026, 200_000),
    ];
    let staff = [first.clone(), before.clone()];
    let month = Month::of(&staff, &pay, 2027, 1);
    assert!(month.complete());
    assert_eq!(
        month.health(),
        Some(Premium {
            withheld: 12_800,
            employer: 4_400
        })
    );
    assert_eq!(month.withheld_without_health(), Some(177_000));
    assert_eq!(month.withheld(), Some(189_800));
    assert_eq!(month.to_pay(), Some(194_200));
    assert_eq!(
        month.due(),
        Due {
            counted: Some(194_200),
            with_health: true,
            complete: true
        }
    );
    let numbers = Numbers::of(&staff, &pay, 2027, 1).expect("форма есть");
    let mut rows: Vec<Option<i64>> = numbers.rows.iter().map(|row| row.health).collect();
    rows.sort_unstable();
    assert_eq!(rows, [Some(6_400), Some(10_800)]);
    assert_eq!(numbers.health(), Some(17_200));
    assert!(numbers.health_in_return, "с 2027 года взнос — в расчёте");
    let december = Numbers::of(&staff[..1], &pay, 2026, 12).expect("форма есть");
    assert_eq!(december.health(), Some(6_400));
    assert!(!december.health_in_return, "взнос 2026 года — вне расчёта");

    // Без ответа у третьего: 51 000 больше, а взносов в сумме нет.
    let staff = [first, before, unknown];
    let month = Month::of(&staff, &pay, 2027, 1);
    assert!(month.complete_without_health() && !month.complete());
    assert_eq!((month.health(), month.to_pay()), (None, None));
    assert_eq!(
        month.due(),
        Due {
            counted: Some(228_000),
            with_health: false,
            complete: true
        }
    );
    let numbers = Numbers::of(&staff, &pay, 2027, 1).expect("форма есть");
    assert_eq!(numbers.health(), None);
    assert!(numbers.stamp().is_some(), "остальное посчитано");
    // Месяц, в котором зарплаты нет ни у кого: взносов тоже нет — не ноль.
    let empty = Month::of(&staff, &[], 2027, 1);
    assert_eq!((empty.health(), empty.to_pay()), (None, None));
    let empty = empty.due();
    assert_eq!((empty.counted, empty.with_health), (None, false));
}

/// Ответ о соцплатеже переменился с мая 2027 года: апрель — со ступенью,
/// май — без неё. 600 000: 10 % − 25 000 = 35 000 и 5 % — 30 000.
#[test]
fn a_changed_answer_keeps_the_earlier_months() {
    let mut data = employee("Արամ", day(2026, 1, 1), Some(Social::Graded), 1)
        .data()
        .clone();
    data.answer_social(Social::Flat, Some(day(2027, 5, 17)))
        .expect("перемена");
    let social = |month: u8| Withholding::of(600_000, &data, 2027, month).social;
    assert_eq!((social(4), social(5)), (Some(35_000), Some(30_000)));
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

/// Числа месячного расчёта полями формы (задача 148, этап 5в), посчитанные
/// руками по тексту приказа N 300-Ն (приложение N 1; arlis 223829 и 234662,
/// сверено агентом 2026-12-10): в разделе I — строка на каждого, кто работал,
/// и без зарплаты тоже; иностранцы без статуса проживания — одной строкой
/// раздела II (НК, ст. 156, ч. 1); сводные данные — только у полных чисел.
#[test]
fn the_month_numbers_follow_the_form() {
    let director = employee("Արամ", day(2026, 1, 1), Some(Social::Graded), 1_000);
    let clerk = employee("Анна", day(2026, 3, 10), Some(Social::Flat), 2_000);
    let unanswered = employee("Ani", day(2026, 3, 1), None, 3_000);
    let john = employee("John", day(2026, 2, 1), Some(Social::Foreigner), 4_000);
    let li = employee("Li", day(2026, 3, 1), Some(Social::Foreigner), 5_000);
    let salary = |who: &Employee, month: u8, gross: i64, now: i64| {
        Salary::set(None, who, 2026, month, gross, at(now))
            .expect("зарплата")
            .expect("новая")
    };
    let mut wrong = Vec::new();

    // Март: у работника нет зарплаты, у другого нет ответа о соцплатеже.
    let pay = [
        salary(&director, 3, 300_000, 10_000),
        salary(&unanswered, 3, 100_000, 11_000),
        salary(&john, 3, 223_458, 12_000),
        salary(&li, 3, 123_458, 13_000),
    ];
    let staff = [
        director.clone(),
        clerk.clone(),
        unanswered.clone(),
        john.clone(),
        li.clone(),
    ];
    let march = Numbers::of(&staff, &pay, 2026, 3).expect("форма на март 2026 года есть");
    let rows: Vec<_> = march
        .rows
        .iter()
        .map(|row| {
            (
                row.employee,
                row.salary,
                row.income_tax,
                row.social,
                row.stamp,
                row.unanswered,
            )
        })
        .collect();
    let want = vec![
        // Раздел I по дню приёма: 300 000 — 60 000, 15 000 (5 %), 1 000.
        (
            director.id(),
            Some(300_000),
            Some(60_000),
            Some(15_000),
            Some(1_000),
            false,
        ),
        // Без ответа: подоходный налог есть, соцплатежа и сбора — нет.
        (
            unanswered.id(),
            Some(100_000),
            Some(20_000),
            None,
            None,
            true,
        ),
        // Работала, зарплата не внесена: строка есть, чисел нет.
        (clerk.id(), None, None, None, None, false),
    ];
    if rows != want {
        wrong.push(format!("раздел I: {rows:?}, а ждали {want:?}"));
    }
    // Раздел II: 223 458 + 123 458 = 346 916; налог — с каждого с отброшенными
    // лумами: 44 691,6 → 44 691 и 24 691,6 → 24 691, итого 69 382 (а не
    // 69 383,2 → 69 383 от общей суммы): ст. 156, ч. 1 — сводные данные
    // о налоге, удержанном с каждого.
    let foreigners = march.foreigners.map(|row| {
        (
            row.income,
            row.rate.map(rules::Percent::hundredths),
            row.count,
            row.tax,
        )
    });
    if foreigners != Some((Some(346_916), Some(2_000), Some(2), Some(69_382))) {
        wrong.push(format!("раздел II: {foreigners:?}"));
    }
    // Неполные числа — без сводных данных.
    let summary = (march.income_tax(), march.social(), march.stamp());
    if summary != (None, None, None) {
        wrong.push(format!("неполный март посчитан: {summary:?}"));
    }
    // Зарплата внесена у всех, а у одного нет ответа о соцплатеже: подоходный
    // налог каждого известен, но сводные данные — только у полного месяца.
    let answered_not = [pay[0].clone(), pay[1].clone()];
    let staff_two = [director.clone(), unanswered.clone()];
    let two = Numbers::of(&staff_two, &answered_not, 2026, 3).expect("форма есть");
    if two.income_tax().is_some() {
        wrong.push(format!(
            "без ответа о соцплатеже сводные посчитаны: {:?}",
            two.income_tax()
        ));
    }
    let form = march.form;
    if form.title != rules::PayrollTitle::Stamp || form.employee.health.is_some() {
        wrong.push(format!("март 2026 года — форма без медстраховки: {form:?}"));
    }

    // Внесли зарплату работнице, ответившего убрали из числа работников:
    // 100 000 по заявлению — 20 000, 5 000, 1 000.
    let pay = [
        pay[0].clone(),
        pay[2].clone(),
        pay[3].clone(),
        salary(&clerk, 3, 100_000, 14_000),
    ];
    let staff = [director.clone(), clerk.clone(), john.clone(), li.clone()];
    let full = Numbers::of(&staff, &pay, 2026, 3).expect("форма есть");
    // 3.1 = 60 000 + 20 000 + 69 382; 3.5 = 15 000 + 5 000; 3.6 = 1 000 + 1 000.
    let summary = (full.income_tax(), full.social(), full.stamp());
    if summary != (Some(149_382), Some(20_000), Some(2_000)) {
        wrong.push(format!("полный март: {summary:?}"));
    }

    // Иностранцы работали, а зарплата не внесена: строка раздела II есть,
    // а сумм у неё нет (ревью налога этапа 5в).
    let partial = Numbers::of(&staff, &pay[..1], 2026, 4).expect("форма есть");
    let line = partial
        .foreigners
        .map(|row| (row.income, row.count, row.tax));
    if partial.foreigners_missing != vec![john.id(), li.id()]
        || line != Some((None, None, None))
        || partial.income_tax().is_some()
    {
        wrong.push(format!("апрель без зарплаты иностранцев: {partial:?}"));
    }
    // Внесена только у одного: 223 458 и 44 691 — не вся строка, и сумм нет,
    // а не суммы одного.
    let one = [salary(&john, 4, 223_458, 15_000)];
    let april = Numbers::of(&staff, &one, 2026, 4).expect("форма есть");
    let line = april.foreigners.map(|row| (row.income, row.count, row.tax));
    if april.foreigners_missing != vec![li.id()] || line != Some((None, None, None)) {
        wrong.push(format!("апрель с зарплатой одного иностранца: {april:?}"));
    }

    // Ноябрь — та же редакция, декабрь — новая, с графой медстраховки
    // (приказ N 727-Ն, п. 2); до 2026 года записи формы нет.
    let edition = |month: u8| {
        Numbers::of(&staff, &[], 2026, month).map(|numbers| {
            (
                numbers.form.title,
                numbers.form.employee.health.clone(),
                numbers.form.summary.health.clone(),
            )
        })
    };
    if edition(11) != Some((rules::PayrollTitle::Stamp, None, None)) {
        wrong.push(format!("ноябрь: {:?}", edition(11)));
    }
    if edition(12)
        != Some((
            rules::PayrollTitle::Other,
            Some("1.14.2".to_owned()),
            Some("3.7".to_owned()),
        ))
    {
        wrong.push(format!("декабрь: {:?}", edition(12)));
    }
    if Numbers::of(&staff, &[], 2025, 12).is_some() {
        wrong.push("до 2026 года номеров граф программа не знает".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
