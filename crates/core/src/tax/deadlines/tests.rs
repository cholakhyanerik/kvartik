//! Тесты сроков. Ожидаемые дни посчитаны вручную по тексту законов
//! (разведка задачи 21, 2026-10-20: НК 254(1), 259(1), 261(1), 262(1),
//! 53(8), 156(4.1); ՀՕ-324-Ն 10(3); ՀՕ-180-Ն 32(4); закон о праздниках;
//! решение 109-Ն) и по календарю: дни недели сверены отдельно,
//! стандартной библиотекой Python, а не кодом программы — код, записавший
//! себе эталон, проверял бы сам себя (Правило 2).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::model::document::Document;
use crate::model::ledger::Operation;
use crate::model::profile::{ProfileData, Stop};
use crate::model::record::Timestamp;
use crate::tax::paid::Paid;
use crate::tax::turnover;

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn quarter(year: u16, number: u8) -> Quarter {
    Quarter::new(year, number).expect("в тесте — существующий квартал")
}

/// Источник, который проходит проверку разбора.
fn source() -> Value {
    json!({
        "law": "ՀՕ-180-Ն «Նորմատիվ իրավական ակտերի մասին»",
        "article": "հոդված 32, մաս 4",
        "url": "https://www.arlis.am/hy/acts/218697",
        "checked": "2026-10-20"
    })
}

/// Правила переноса для теста: выходные — суббота и воскресенье;
/// праздники — 1, 2 и 6 января и 31 декабря; решение о 2026 годе —
/// 4 мая нерабочий, а суббота 18 апреля — рабочая.
fn shift_rules() -> Rules {
    let text = json!({
        "version": "2026.1",
        "turnover_exclusions": [],
        "funded_pension": [],
        "turnover_rates": [],
        "high_tech": [],
        "turnover_threshold": [],
        "micro_threshold": [],
        "micro_exclusions": [],
        "micro_doubts": [],
        "regime_bans": [],
        "micro_application": [],
        "micro_report": [],
        "profit_return": [],
        "payroll_tax": [],
        "payroll_social": [],
        "minimum_wage": [],
        "payroll_stamp": [],
        "payroll_health": [],
        "payroll_form": [],
        "turnover_expenses": [],
        "turnover_carry": [],
        "turnover_place": [],
        "turnover_form": [],
        "profit_tax": [],
        "social_payment": [],
        "stamp_duty": [],
        "health_insurance": [],
        "turnover_due": [],
        "turnover_application": [],
        "income_declaration": [],
        "settlement_due": [],
        "deadline_shift": [
            {"weekend": [6, 7], "from": "2025-01-01", "until": null, "source": source()}
        ],
        "holidays": [{
            "days": [{"month": 1, "day": 1}, {"month": 1, "day": 2}, {"month": 1, "day": 6}, {"month": 12, "day": 31}],
            "from": "2025-01-01",
            "until": null,
            "source": source()
        }],
        "days_off": [{
            "off": ["2026-05-04"],
            "work": ["2026-04-18"],
            "from": "2026-01-01",
            "until": "2026-12-31",
            "source": source()
        }],
        "rate_day": []
    });
    Rules::parse(&text.to_string()).unwrap_or_else(|error| panic!("правила теста: {error:?}"))
}

/// Последний день — рабочий: он и остаётся; выходной, праздник или день,
/// объявленный нерабочим, — следующий рабочий, через сколько бы нерабочих
/// подряд; суббота, объявленная рабочей, — рабочий день. Раньше правил
/// переноса — без переноса: переносить не по чему.
#[test]
fn the_last_day_moves_to_the_next_working_day() {
    let rules = shift_rules();
    let cases = [
        // Вторник.
        (day(2026, 10, 20), day(2026, 10, 20)),
        // Воскресенье — понедельник.
        (day(2025, 4, 20), day(2025, 4, 21)),
        // Суббота — понедельник.
        (day(2026, 6, 20), day(2026, 6, 22)),
        // 31 декабря, 1 и 2 января — праздники, 2 и 3 января 2027 года —
        // суббота и воскресенье: понедельник, 4 января.
        (day(2026, 12, 31), day(2027, 1, 4)),
        // Суббота, объявленная рабочей.
        (day(2026, 4, 18), day(2026, 4, 18)),
        // Понедельник, объявленный нерабочим, — вторник.
        (day(2026, 5, 4), day(2026, 5, 5)),
        // Раньше правил переноса — суббота 2024 года остаётся собой.
        (day(2024, 4, 20), day(2024, 4, 20)),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|&(by_law, expected)| {
            let got = shifted(&rules, by_law);
            (got != expected).then(|| format!("{by_law:?}: {got:?} вместо {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "перенос: {wrong:#?}");
}

/// Предыдущий рабочий день (курс ЦБ, задача 43) — по тому же календарю, что
/// перенос: выходные, праздники и решение правительства — суббота,
/// объявленная рабочей, рабочая, а понедельник, объявленный нерабочим, —
/// нет. Случаи посчитаны вручную по правилам теста.
#[test]
fn the_previous_working_day_follows_the_same_calendar() {
    let rules = shift_rules();
    let cases = [
        // Среда — вторник.
        (day(2026, 10, 21), day(2026, 10, 20)),
        // Понедельник — пятница.
        (day(2026, 10, 19), day(2026, 10, 16)),
        // Понедельник 20 апреля 2026 — суббота 18-го, объявленная рабочей.
        (day(2026, 4, 20), day(2026, 4, 18)),
        // Вторник 5 мая — 4-е нерабочее, 2–3-е выходные: пятница, 1 мая.
        (day(2026, 5, 5), day(2026, 5, 1)),
        // 5 января 2027 — 1, 2 января праздники, 3-е воскресенье, 4-е
        // понедельник: 4 января.
        (day(2027, 1, 5), day(2027, 1, 4)),
        // 4 января 2027 — 31 декабря, 1, 2 января праздники, 3-е
        // воскресенье: среда, 30 декабря.
        (day(2027, 1, 4), day(2026, 12, 30)),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|&(supply, expected)| {
            let got = previous_working(&rules, supply);
            (got != Some(expected)).then(|| format!("{supply:?}: {got:?} вместо {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "предыдущий рабочий: {wrong:#?}");
}

/// Встроенный файл правил: праздники 2025 года — без 27 января, с 21 января
/// 2026 года — с ним (ՀՕ-1-Ն); решение 109-Ն — 18 апреля 2026 рабочий,
/// 4 мая нерабочий; праздник на выходном не переносится.
#[test]
fn the_built_in_calendar_shifts_by_the_law() {
    let cases = [
        // 31 декабря 2025 — 2 января 2026 — праздники, 3–4 января —
        // выходные: понедельник, 5 января.
        (day(2025, 12, 31), day(2026, 1, 5)),
        // 27 января 2025 года — рабочий понедельник.
        (day(2025, 1, 27), day(2025, 1, 27)),
        // 27 и 28 января 2026 года — нерабочие: четверг, 29-е.
        (day(2026, 1, 27), day(2026, 1, 29)),
        (day(2026, 4, 18), day(2026, 4, 18)),
        (day(2026, 5, 4), day(2026, 5, 5)),
        // 1 мая 2027 года — суббота и праздник, 2-е — воскресенье.
        (day(2027, 5, 1), day(2027, 5, 3)),
        // Всеобщая декларация за 2025 год: 1 ноября 2026 — воскресенье.
        (day(2026, 11, 1), day(2026, 11, 2)),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|&(by_law, expected)| {
            let got = last_day(by_law);
            (got != expected).then(|| format!("{by_law:?}: {got:?} вместо {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "встроенный календарь: {wrong:#?}");
}

/// Источники дня срока (задача 126) — те записи файла правил, из которых
/// день берут: квартал — `turnover_due` месяца после него, заявления —
/// своей записью года, гербовый сбор микропредприятия — шкалой года,
/// медстраховка и декларация — записью года, а годовые платежи — три
/// записи: налог на прибыль, соцплатёж и гербовый сбор года. Нет правила —
/// нет ни дня, ни источника.
#[test]
fn every_deadline_names_the_records_it_comes_from() {
    let all = rules::armenia();
    let one = |source: Option<&'static Source>| source.into_iter().collect::<Vec<_>>();
    let cases: [(Kind, Vec<&Source>); 13] = [
        (
            Kind::Turnover(quarter(2026, 4)),
            one(rules::on(all.turnover_due(), day(2027, 1, 1)).map(Rule::source)),
        ),
        (Kind::Turnover(quarter(2024, 3)), Vec::new()),
        (
            Kind::Application(2027),
            one(rules::on(all.turnover_application(), day(2027, 1, 1)).map(Rule::source)),
        ),
        (
            Kind::MicroApplication(2027),
            one(rules::on(all.micro_application(), day(2027, 1, 1)).map(Rule::source)),
        ),
        (
            Kind::MicroReport(2026),
            one(rules::for_year(all.micro_report(), 2026).map(Rule::source)),
        ),
        (
            Kind::Annual(2026),
            [
                rules::for_year(all.profit_tax(), 2026).map(Rule::source),
                rules::for_year(all.social_payment(), 2026).map(Rule::source),
                rules::for_year(all.stamp_duty(), 2026).map(Rule::source),
            ]
            .into_iter()
            .flatten()
            .collect(),
        ),
        (
            Kind::MicroAnnual(2026),
            one(rules::for_year(all.stamp_duty(), 2026).map(Rule::source)),
        ),
        (
            Kind::HealthYear(2026),
            one(rules::for_year(all.health_insurance(), 2026).map(Rule::source)),
        ),
        (
            Kind::HealthMonth {
                year: 2027,
                month: 3,
            },
            one(rules::for_year(all.health_insurance(), 2027).map(Rule::source)),
        ),
        (
            Kind::Declaration(2025),
            one(rules::for_year(all.income_declaration(), 2025).map(Rule::source)),
        ),
        (
            Kind::Declaration(2026),
            one(rules::for_year(all.income_declaration(), 2026).map(Rule::source)),
        ),
        (Kind::Application(2024), Vec::new()),
        (Kind::Annual(2024), Vec::new()),
    ];
    let mut wrong = Vec::new();
    for (kind, expected) in cases {
        let got = sources(kind);
        let same = got.len() == expected.len()
            && got.iter().zip(&expected).all(|(a, b)| std::ptr::eq(*a, *b));
        if !same {
            let laws = |list: &[&Source]| {
                list.iter()
                    .map(|source| source.law.clone())
                    .collect::<Vec<_>>()
            };
            wrong.push(format!(
                "{kind:?}: {:?} вместо {:?}",
                laws(&got),
                laws(&expected)
            ));
        }
    }
    // У годовых платежей источника три, и все разные: соцплатёж и гербовый
    // сбор — не налог на прибыль, а у медстраховки 2026 и 2027 годов —
    // разные записи: источник не «первый попавшийся».
    let annual = sources(Kind::Annual(2026));
    if annual.len() != 3 || std::ptr::eq(annual[0], annual[1]) || std::ptr::eq(annual[1], annual[2])
    {
        wrong.push(format!("годовые платежи: {} источника", annual.len()));
    }
    let health = |year| {
        sources(Kind::HealthYear(year))
            .first()
            .map(|source| *source as *const Source)
    };
    if health(2026) == health(2027) {
        wrong.push("медстраховка 2026 и 2027 — один источник".to_owned());
    }
    // Каждый срок общего календаря — со своим источником.
    for deadline in general(day(2025, 1, 1), day(2027, 12, 31)) {
        if sources(deadline.kind).is_empty() {
            wrong.push(format!("{:?}: срок без источника", deadline.kind));
        }
    }
    assert!(wrong.is_empty(), "источники сроков: {wrong:#?}");
}

/// Откуда перенос (задача 126): запись переноса и выходных, а нерабочий
/// праздник или день решения правительства — и их записи, по разу. Рабочий
/// день — без источников.
#[test]
fn a_moved_day_names_why() {
    let all = rules::armenia();
    let shift = all.deadline_shift()[0].source();
    let (old_holidays, holidays) = (all.holidays()[0].source(), all.holidays()[1].source());
    let decision = all.days_off()[0].source();
    let cases: [(Date, Vec<&Source>); 6] = [
        // Суббота.
        (day(2027, 2, 20), vec![shift]),
        // Вторник.
        (day(2027, 4, 20), vec![]),
        // 31 декабря — 2 января — праздники записи 2025 года, 3–4 января — выходные.
        (day(2025, 12, 31), vec![shift, old_holidays]),
        // 27 и 28 января 2026 года — праздники записи с 21 января 2026 года.
        (day(2026, 1, 27), vec![shift, holidays]),
        // 4 мая 2026 года — нерабочий по решению 109-Ն.
        (day(2026, 5, 4), vec![shift, decision]),
        // 1 мая 2027 года — суббота и праздник, 2-е — воскресенье.
        (day(2027, 5, 1), vec![shift, holidays]),
    ];
    let mut wrong = Vec::new();
    for (by_law, expected) in cases {
        let got = moved_sources(by_law);
        let same = got.len() == expected.len()
            && got.iter().zip(&expected).all(|(a, b)| std::ptr::eq(*a, *b));
        if !same {
            let laws = |list: &[&Source]| {
                list.iter()
                    .map(|source| source.law.clone())
                    .collect::<Vec<_>>()
            };
            wrong.push(format!(
                "{by_law:?}: {:?} вместо {:?}",
                laws(&got),
                laws(&expected)
            ));
        }
    }
    assert!(wrong.is_empty(), "источники переноса: {wrong:#?}");
}

/// Перенесённый срок подачи — без оговорки: так переносит и ՊԵԿ. Где к сроку
/// платят — что заплатить надёжнее до дня по закону: перенос уплаты ՊԵԿ не
/// подтверждал («Перенос»). У рабочего дня слов нет. 1 ноября 2026 года —
/// воскресенье, 20 февраля 2027 года — суббота, 20 апреля 2027 года —
/// вторник (дни недели сверены стандартной библиотекой Python).
#[test]
fn a_moved_day_warns_only_where_paid() {
    let (sunday, saturday, tuesday) = (day(2026, 11, 1), day(2027, 2, 20), day(2027, 4, 20));
    let cases = [
        (Kind::Declaration(2025), sunday, Some(false)),
        (Kind::Application(2027), saturday, Some(false)),
        (Kind::Turnover(quarter(2027, 1)), saturday, Some(true)),
        (Kind::Annual(2026), saturday, Some(true)),
        (Kind::HealthYear(2026), sunday, Some(true)),
        (
            Kind::HealthMonth {
                year: 2026,
                month: 10,
            },
            sunday,
            Some(true),
        ),
        (Kind::Annual(2026), tuesday, None),
        (Kind::Application(2027), tuesday, None),
    ];
    let mut wrong = Vec::new();
    for lang in [Lang::Am, Lang::Ru, Lang::En] {
        for (kind, by_law, pays) in cases {
            let key = match pays {
                Some(true) => Some(Key::DeadlineShiftedPay),
                Some(false) => Some(Key::DeadlineShifted),
                None => None,
            };
            let expected = key.map(|key| fill(t(lang, key), &[&i18n::date(lang, by_law)]));
            let got = moved(lang, kind, by_law);
            if got != expected {
                wrong.push(format!(
                    "{lang:?} {kind:?} {by_law:?}: {got:?} вместо {expected:?}"
                ));
            }
        }
        // Оговорка — только у уплаты: слова о ней есть в одной строке из двух.
        let warns = |key| {
            ["надёжнее", "safer", "ապահով"]
                .iter()
                .any(|word| t(lang, key).contains(word))
        };
        if warns(Key::DeadlineShifted) || !warns(Key::DeadlineShiftedPay) {
            wrong.push(format!("{lang:?}: оговорка не у той строки"));
        }
    }
    assert!(wrong.is_empty(), "слова о переносе: {wrong:#?}");
}

/// Срок квартала — 20-е число месяца после него (НК 261(1), 262(1)),
/// а выходной — понедельник; до правила — срока нет.
#[test]
fn quarters_are_due_on_the_twentieth() {
    let cases = [
        (quarter(2024, 4), Some((day(2025, 1, 20), day(2025, 1, 20)))),
        (quarter(2025, 1), Some((day(2025, 4, 20), day(2025, 4, 21)))),
        (quarter(2025, 2), Some((day(2025, 7, 20), day(2025, 7, 21)))),
        (
            quarter(2025, 3),
            Some((day(2025, 10, 20), day(2025, 10, 20))),
        ),
        (quarter(2025, 4), Some((day(2026, 1, 20), day(2026, 1, 20)))),
        (
            quarter(2026, 3),
            Some((day(2026, 10, 20), day(2026, 10, 20))),
        ),
        (quarter(2026, 4), Some((day(2027, 1, 20), day(2027, 1, 20)))),
        (quarter(2024, 3), None),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|&(quarter, expected)| {
            let got = turnover(quarter).map(|deadline| (deadline.by_law, deadline.day));
            (got != expected).then(|| format!("{quarter:?}: {got:?} вместо {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "кварталы: {wrong:#?}");
}

/// Гражданин 1990 года рождения, ИП с 2022 года.
fn citizen() -> ProfileData {
    ProfileData {
        person: Person {
            birth_year: Some(1990),
            pension_joined: None,
            pension_applied: None,
            resident: None,
            residency: Some(Residency::Citizen),
            registered: Some(day(2022, 5, 12)),
            turnover_applied: None,
            stops: Vec::new(),
        },
        ..ProfileData::default()
    }
}

fn books<'a>(profile: Option<&'a ProfileData>, closings: &'a [Closing]) -> Books<'a> {
    let documents: &[Document] = &[];
    let operations: &[Operation] = &[];
    Books {
        documents,
        operations,
        profile,
        closings,
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    }
}

/// Сроки как пары «день, что» — для сравнения со списком, выписанным
/// руками.
fn listed(deadlines: &[Deadline]) -> Vec<(Date, Kind)> {
    deadlines
        .iter()
        .map(|deadline| (deadline.day, deadline.kind))
        .collect()
}

/// Год сроков гражданина-ИП на налоге с оборота: квартальные, декларация
/// за 2025 год 1 ноября (воскресенье — 2 ноября), заявление 20 февраля
/// 2027 (суббота — 22-е), годовые платежи 20 апреля, медстраховка
/// помесячно с 2027 года — 20-го следующего месяца, а выходной —
/// понедельник, кроме взноса за январь: он — 20.02.2027, по прочтению, без
/// переноса (`safe`); в один день — квартал, заявление, годовые,
/// медстраховка, декларация.
#[test]
fn a_year_of_deadlines() {
    let profile = citizen();
    let got = listed(&between(
        books(Some(&profile), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    ));
    let month = |month| Kind::HealthMonth { year: 2027, month };
    let expected = vec![
        (day(2026, 10, 20), Kind::Turnover(quarter(2026, 3))),
        (day(2026, 11, 2), Kind::Declaration(2025)),
        (day(2027, 1, 20), Kind::Turnover(quarter(2026, 4))),
        // Взнос за январь — по прочтению, без переноса (`safe`).
        (day(2027, 2, 20), month(1)),
        (day(2027, 2, 22), Kind::Application(2027)),
        (day(2027, 3, 22), month(2)),
        (day(2027, 4, 20), Kind::Turnover(quarter(2027, 1))),
        (day(2027, 4, 20), Kind::Annual(2026)),
        (day(2027, 4, 20), month(3)),
        (day(2027, 5, 20), month(4)),
        (day(2027, 6, 21), month(5)),
        (day(2027, 7, 1), Kind::Declaration(2026)),
        (day(2027, 7, 20), Kind::Turnover(quarter(2027, 2))),
        (day(2027, 7, 20), month(6)),
        (day(2027, 8, 20), month(7)),
        (day(2027, 9, 20), month(8)),
        (day(2027, 10, 20), Kind::Turnover(quarter(2027, 3))),
        (day(2027, 10, 20), month(9)),
    ];
    assert_eq!(got, expected);
}

/// Декларация — только у гражданина: у иностранца со статусом её нет.
#[test]
fn the_declaration_is_for_citizens() {
    let mut profile = citizen();
    profile.person.residency = Some(Residency::ForeignWithStatus);
    let got = between(
        books(Some(&profile), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    );
    let declarations: Vec<&Deadline> = got
        .iter()
        .filter(|deadline| matches!(deadline.kind, Kind::Declaration(_)))
        .collect();
    assert!(
        declarations.is_empty(),
        "декларация у иностранца: {declarations:?}"
    );
    assert!(
        got.iter()
            .any(|deadline| deadline.kind == Kind::Turnover(quarter(2026, 3))),
        "без декларации пропали и кварталы: {got:?}"
    );
}

/// Квартал целиком внутри остановки — расчёта нет (НК 53(8)), неполный —
/// есть; остановлен по 20 февраля и не возобновил — заявления пока нет,
/// возобновил 10 марта — заявление через 20 дней, 30 марта (254(1)(5)).
#[test]
fn a_stop_moves_or_removes_deadlines() {
    let kinds = |profile: &ProfileData| -> Vec<Kind> {
        between(
            books(Some(profile), &[]),
            day(2026, 10, 20),
            day(2027, 6, 30),
        )
        .into_iter()
        .map(|deadline| deadline.kind)
        .filter(|kind| matches!(kind, Kind::Turnover(_) | Kind::Application(_)))
        .collect()
    };
    let mut stopped = citizen();
    stopped.person.stops = vec![Stop::new(day(2026, 12, 15), None).expect("годный период")];
    assert_eq!(
        kinds(&stopped),
        [
            Kind::Turnover(quarter(2026, 3)),
            Kind::Turnover(quarter(2026, 4))
        ],
        "остановлен с 15 декабря и не возобновил"
    );
    let mut resumed = citizen();
    resumed.person.stops =
        vec![Stop::new(day(2026, 12, 15), Some(day(2027, 3, 10))).expect("годный период")];
    let got = between(
        books(Some(&resumed), &[]),
        day(2026, 10, 20),
        day(2027, 6, 30),
    );
    let application: Vec<(Date, Date)> = got
        .iter()
        .filter(|deadline| deadline.kind == Kind::Application(2027))
        .map(|deadline| (deadline.by_law, deadline.day))
        .collect();
    assert_eq!(
        application,
        [(day(2027, 3, 30), day(2027, 3, 30))],
        "возобновил 10 марта"
    );
    assert!(
        got.iter()
            .any(|deadline| deadline.kind == Kind::Turnover(quarter(2027, 1))),
        "I квартал 2027 года остановлен не целиком: {got:?}"
    );
}

/// Новый ИП — заявление через 20 дней после дня учёта (254(1)(2)), а
/// кварталов до регистрации нет.
#[test]
fn a_new_ie_applies_within_twenty_days() {
    let mut profile = citizen();
    profile.person.registered = Some(day(2027, 2, 5));
    let got = listed(&between(
        books(Some(&profile), &[]),
        day(2026, 10, 20),
        day(2027, 4, 30),
    ));
    assert!(
        got.contains(&(day(2027, 2, 25), Kind::Application(2027))),
        "заявление нового ИП: {got:?}"
    );
    assert!(
        !got.iter()
            .any(|(_, kind)| *kind == Kind::Turnover(quarter(2026, 4))),
        "квартал до регистрации: {got:?}"
    );
    assert!(
        got.contains(&(day(2027, 4, 20), Kind::Turnover(quarter(2027, 1)))),
        "квартал регистрации: {got:?}"
    );
}

/// Заявление нового ИП (254(1)(2), 59(1)(2); полный прогон 2026-11-10, п. 7):
/// учтён в пятницу 6 ноября 2026 — срок 26 ноября, четверг, рабочий. Карточка
/// — с дня учёта, не за 7 дней; после срока — «пропущено» до конца года
/// учёта, в 2027 — ничего; до дня учёта — ничего. Учтён в воскресенье
/// 8 ноября — срок 28 ноября, суббота, переносится на понедельник 30-е. Учтён
/// 20 декабря — срок 9 января 2027, суббота, — 11 января; после него о
/// пропуске не говорится: год учёта кончился. Давно работающему и тому, кто
/// отметил день подачи, сказать нечего. Дни недели сверены стандартной
/// библиотекой Python.
#[test]
fn a_new_ie_hears_of_the_application_from_registration() {
    let registered_on = |on: Date| {
        let mut profile = citizen();
        profile.person.registered = Some(on);
        profile
    };
    let new_ie = registered_on(day(2026, 11, 6));
    let due = Deadline {
        kind: Kind::Application(2026),
        by_law: day(2026, 11, 26),
        day: day(2026, 11, 26),
        done: false,
        paid: false,
    };
    let on_sunday = registered_on(day(2026, 11, 8));
    let shifted = Deadline {
        by_law: day(2026, 11, 28),
        day: day(2026, 11, 30),
        ..due
    };
    let in_december = registered_on(day(2026, 12, 20));
    let next_year = Deadline {
        by_law: day(2027, 1, 9),
        day: day(2027, 1, 11),
        ..due
    };
    let mut filed = registered_on(day(2026, 11, 6));
    filed.person.turnover_applied = Some(day(2026, 11, 20));
    let old = citizen();
    let cases: [(&ProfileData, Date, Option<Applying>); 14] = [
        (&new_ie, day(2026, 11, 5), None),
        (&new_ie, day(2026, 11, 6), Some(Applying::Due(due))),
        (&new_ie, day(2026, 11, 10), Some(Applying::Due(due))),
        (&new_ie, day(2026, 11, 26), Some(Applying::Due(due))),
        (&new_ie, day(2026, 11, 27), Some(Applying::Missed(due))),
        (&new_ie, day(2026, 12, 31), Some(Applying::Missed(due))),
        (&new_ie, day(2027, 1, 1), None),
        (&on_sunday, day(2026, 11, 29), Some(Applying::Due(shifted))),
        (
            &on_sunday,
            day(2026, 12, 1),
            Some(Applying::Missed(shifted)),
        ),
        (
            &in_december,
            day(2027, 1, 11),
            Some(Applying::Due(next_year)),
        ),
        (&in_december, day(2027, 1, 12), None),
        (&filed, day(2026, 11, 10), None),
        (&filed, day(2026, 11, 27), None),
        (&old, day(2026, 11, 10), None),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(profile, today, expected)| {
            let got = applying(books(Some(profile), &[]), *today);
            (got != *expected).then(|| format!("{today:?}: {got:?} вместо {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "карточка заявления: {wrong:#?}");
}

/// Заявление нового ИП — своей карточкой, а не строкой напоминаний за неделю;
/// в списке сроков оно есть, а отмеченное днём подачи — сделанным. Заявление
/// следующих лет отметка не делает сделанным: она — только о годе учёта.
#[test]
fn the_new_ie_application_is_its_own_card() {
    let mut profile = citizen();
    profile.person.registered = Some(day(2026, 11, 6));
    let reminded: Vec<Kind> = reminders(books(Some(&profile), &[]), day(2026, 11, 20))
        .into_iter()
        .map(|reminder| reminder.deadline.kind)
        .collect();
    assert!(
        !reminded.contains(&Kind::Application(2026)),
        "строкой напоминаний: {reminded:?}"
    );
    let listed = |profile: &ProfileData| -> Vec<(Kind, bool)> {
        between(
            books(Some(profile), &[]),
            day(2026, 11, 10),
            day(2027, 3, 1),
        )
        .into_iter()
        .filter(|deadline| matches!(deadline.kind, Kind::Application(_)))
        .map(|deadline| (deadline.kind, deadline.done))
        .collect()
    };
    assert_eq!(
        listed(&profile),
        [
            (Kind::Application(2026), false),
            (Kind::Application(2027), false)
        ]
    );
    profile.person.turnover_applied = Some(day(2026, 11, 20));
    assert_eq!(
        listed(&profile),
        [
            (Kind::Application(2026), true),
            (Kind::Application(2027), false)
        ]
    );
    // Давно работающему отметка не делает сделанным общий срок 20 февраля.
    let mut old = citizen();
    old.person.turnover_applied = Some(day(2022, 5, 30));
    let old_listed: Vec<(Kind, bool)> =
        between(books(Some(&old), &[]), day(2027, 1, 1), day(2027, 3, 1))
            .into_iter()
            .filter(|deadline| matches!(deadline.kind, Kind::Application(_)))
            .map(|deadline| (deadline.kind, deadline.done))
            .collect();
    assert_eq!(old_listed, [(Kind::Application(2027), false)]);
    // Последний день для формы профиля — тот же, что у карточки.
    assert_eq!(new_ie_due(day(2026, 11, 8)), Some(day(2026, 11, 30)));
}

/// Прошлый квартал, срок которого прошёл, а квартал не закрыт, —
/// просрочен; в день срока — ещё нет; закрытый — нет.
#[test]
fn an_unclosed_quarter_is_overdue_after_its_day() {
    let profile = citizen();
    assert_eq!(
        overdue(books(Some(&profile), &[]), day(2026, 10, 25))
            .map(|reminder| (reminder.deadline.kind, reminder.when)),
        Some((Kind::Turnover(quarter(2026, 3)), When::Overdue))
    );
    assert_eq!(overdue(books(Some(&profile), &[]), day(2026, 10, 20)), None);
    let tax = turnover::quarter(books(Some(&profile), &[]), quarter(2026, 3));
    let closing = Closing::close(
        &tax,
        day(2026, 10, 15),
        Timestamp::from_unix_millis(1_760_000_000_000),
    )
    .expect("пустой квартал закрывается");
    let closed = books(Some(&profile), std::slice::from_ref(&closing));
    assert_eq!(overdue(closed, day(2026, 10, 25)), None);
    // Закрытый квартал в списке — сделанным, а в напоминаниях его нет.
    let listed: Vec<(Kind, bool)> = between(closed, day(2026, 10, 14), day(2026, 10, 20))
        .into_iter()
        .map(|deadline| (deadline.kind, deadline.done))
        .collect();
    assert_eq!(listed, [(Kind::Turnover(quarter(2026, 3)), true)]);
    assert_eq!(reminders(closed, day(2026, 10, 19)), []);
}

/// Книга с кодом услуг — у дохода без кода налог был бы посчитан не весь —
/// со снимками `closings` и отметками уплаты `paid`.
fn coded<'a>(
    profile: &'a ProfileData,
    operations: &'a [Operation],
    closings: &'a [Closing],
    paid: &'a [Paid],
) -> Books<'a> {
    Books {
        documents: &[],
        operations,
        profile: Some(profile),
        closings,
        openings: &[],
        paid,
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    }
}

/// Закрытый квартал с налогом, а уплата не отмечена (задача 140): срок
/// подан, но не сделан целиком — за неделю о нём напоминают, а после дня он
/// просрочен; уплата отмечена — сделан. Заплатили, а квартал не закрыт, —
/// по-прежнему просрочен: расчёт не подан. Провалы — списком в конце.
#[test]
fn a_closed_quarter_without_payment_is_not_finished() {
    use crate::model::activity::ActivityCode;
    let mut profile = citizen();
    profile.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let operations = [income(day(2026, 8, 5), 1_000_000)];
    let q3 = quarter(2026, 3);
    // Момент после выкладки 0.0.239 (`paid::MARKS_SINCE`): квартал закрыт
    // программой, которая уже умеет отмечать уплату, — после срока он
    // «срок прошёл», а не спокойное «отметьте день» (задача 149).
    let at = Timestamp::from_unix_millis(1_796_400_000_000);
    let tax = turnover::quarter(coded(&profile, &operations, &[], &[]), q3);
    assert!(tax.tax > 0, "у квартала есть налог: {}", tax.tax);
    let closing = Closing::close(&tax, day(2026, 10, 15), at).expect("квартал закрывается");
    let paid = Paid::mark(None, &[], q3, day(2026, 10, 18), day(2026, 10, 18), at)
        .expect("день годен")
        .expect("новая отметка");
    let closings = std::slice::from_ref(&closing);
    let marks = std::slice::from_ref(&paid);
    let closed = coded(&profile, &operations, closings, &[]);
    let settled = coded(&profile, &operations, closings, marks);
    let paid_open = coded(&profile, &operations, &[], marks);
    let state = |reminder: Reminder| {
        let deadline = reminder.deadline;
        (deadline.kind, deadline.done, deadline.paid)
    };
    let kinds = |books, today| -> Vec<(Kind, When)> {
        reminders(books, today)
            .into_iter()
            .map(|reminder| (reminder.deadline.kind, reminder.when))
            .collect()
    };
    let turnover_q3 = Kind::Turnover(q3);
    let mut wrong = Vec::new();
    let late = day(2026, 10, 25);
    for (what, got, expected) in [
        (
            "закрыт без уплаты",
            overdue(closed, late).map(state),
            Some((turnover_q3, true, false)),
        ),
        ("закрыт и оплачен", overdue(settled, late).map(state), None),
        (
            "оплачен, не закрыт",
            overdue(paid_open, late).map(state),
            Some((turnover_q3, false, true)),
        ),
    ] {
        if got != expected {
            wrong.push(format!("просрочен ли — {what}: {got:?}, а не {expected:?}"));
        }
    }
    let soon = day(2026, 10, 19);
    for (what, got, expected) in [
        (
            "закрыт без уплаты",
            kinds(closed, soon),
            vec![(turnover_q3, When::Tomorrow)],
        ),
        ("закрыт и оплачен", kinds(settled, soon), vec![]),
        (
            "после срока",
            kinds(closed, late),
            vec![(turnover_q3, When::Overdue)],
        ),
    ] {
        if got != expected {
            wrong.push(format!("напоминания — {what}: {got:?}, а не {expected:?}"));
        }
    }
    let finished = |books| -> Vec<bool> {
        between(books, day(2026, 10, 14), day(2026, 10, 20))
            .iter()
            .map(Deadline::finished)
            .collect()
    };
    if (finished(closed), finished(settled)) != (vec![false], vec![true]) {
        wrong.push(format!(
            "сделан ли: без уплаты {:?}, с уплатой {:?}",
            finished(closed),
            finished(settled)
        ));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Задача 149 (решение человека 2026-12-04), командами ядра: IV квартал
/// 2026 года закрыт 05.01.2027, уплата отмечена 06.01, «Открыть снова»,
/// в книге — другой доход, квартал закрыт снова 09.01. С налогом больше
/// отметка не покрывает:
/// срок не сделан, напоминание за неделю и после срока возвращается (после —
/// «срок прошёл»: квартал закрыт программой с отметками), событие личного
/// календаря тоже, а итог не говорит «ни один срок не пропущен». С тем же
/// налогом и с меньшим — сделан. Провалы — списком в конце.
#[test]
fn a_reclosing_with_a_bigger_tax_is_not_paid() {
    use crate::model::activity::ActivityCode;
    use crate::tax::paid::Payment;
    use crate::tax::steps::{Outcome, Paperwork};
    let mut profile = citizen();
    profile.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let q4 = quarter(2026, 4);
    // 05.01.2027 02:10 UTC и минуты после: после выкладки 0.0.239
    // (`paid::MARKS_SINCE`) и до 20.01.2027 — последнего дня по закону.
    let moment = |minutes: i64| Timestamp::from_unix_millis(1_799_115_000_000 + minutes * 60_000);
    let was = [income(day(2026, 11, 5), 1_000_000)];
    let first_tax = turnover::quarter(coded(&profile, &was, &[], &[]), q4);
    let first = Closing::close(&first_tax, day(2027, 1, 5), moment(0)).expect("закрывается");
    let mark = Paid::mark(
        None,
        std::slice::from_ref(&first),
        q4,
        day(2027, 1, 6),
        day(2027, 1, 6),
        moment(1_440),
    )
    .expect("день годен")
    .expect("новая отметка");
    let reopened = first.reopen(moment(5_760)).expect("квартал был закрыт");
    let soon = day(2027, 1, 19);
    let late = day(2027, 1, 25);
    let mut wrong = Vec::new();
    for (what, drams, covered) in [
        ("налог больше", 1_500_000, false),
        ("налог тот же", 1_000_000, true),
        ("налог меньше", 800_000, true),
    ] {
        let now = [income(day(2026, 11, 5), drams)];
        let tax = turnover::quarter(
            coded(&profile, &now, std::slice::from_ref(&reopened), &[]),
            q4,
        );
        let expected_order = match drams {
            1_500_000 => tax.tax > first_tax.tax,
            1_000_000 => tax.tax == first_tax.tax,
            _ => tax.tax < first_tax.tax,
        };
        if !expected_order {
            wrong.push(format!(
                "{what}: налог {} против {}",
                tax.tax, first_tax.tax
            ));
        }
        let again = Closing::close(&tax, day(2027, 1, 9), moment(5_800)).expect("закрывается");
        let closings = [reopened.clone(), again.clone()];
        let books = coded(&profile, &now, &closings, std::slice::from_ref(&mark));
        let payment = Payment::of(books.paid, books.closings, q4);
        if payment.covered() != covered {
            wrong.push(format!("{what}: уплата {payment:?}"));
        }
        let Some(deadline) = quarter_deadline(books, q4) else {
            wrong.push(format!("{what}: срока нет"));
            continue;
        };
        if (deadline.done, deadline.paid, deadline.finished()) != (true, covered, covered) {
            wrong.push(format!("{what}: срок {deadline:?}"));
        }
        // Взнос медстраховки за январь 2027 года напоминает о себе тоже
        // (`deadlines::safe`) — здесь только квартал.
        let reminded: Vec<When> = reminders(books, soon)
            .into_iter()
            .filter(|reminder| reminder.deadline.kind == Kind::Turnover(q4))
            .map(|reminder| reminder.when)
            .collect();
        let expected: Vec<When> = if covered {
            vec![]
        } else {
            vec![When::Tomorrow]
        };
        if reminded != expected {
            wrong.push(format!("{what}: напоминания {reminded:?}"));
        }
        let overdue_when = overdue(books, late).map(|reminder| reminder.when);
        if overdue_when != (!covered).then_some(When::Overdue) {
            wrong.push(format!("{what}: после срока {overdue_when:?}"));
        }
        let in_calendar = between(books, soon, day(2027, 1, 31))
            .iter()
            .any(|deadline| deadline.kind == Kind::Turnover(q4) && !deadline.finished());
        if in_calendar == covered {
            wrong.push(format!("{what}: в календаре — {in_calendar}"));
        }
        // Сводка конторы: не «уплата не отмечена», а «закрыт снова».
        match crate::tax::summary::row(books, late).previous {
            Some(crate::tax::summary::Previous::Filed { paid, short, .. })
                if (paid, short) == (covered, !covered) => {}
            other => wrong.push(format!("{what}: сводка конторы {other:?}")),
        }
        let outcome = Outcome::of(&again, &Paperwork::default(), Some(&deadline), payment);
        if outcome.all_on_time != covered {
            wrong.push(format!(
                "{what}: «ни один срок не пропущен» — {}",
                outcome.all_on_time
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Квартал, закрытый до отметок уплаты (до 0.0.239, `paid::MARKS_SINCE`),
/// без отметки после срока — не «срок прошёл», а спокойное «отметьте день
/// уплаты» (`When::Unmarked`, решение человека 2026-12-04): он не сделан,
/// и о нём напоминают. До срока — как у всех, за неделю; с отметкой —
/// ничего; незакрытый и закрытый после выкладки — «срок прошёл».
#[test]
fn a_quarter_closed_before_marks_is_reminded_calmly() {
    use crate::model::activity::ActivityCode;
    let mut profile = citizen();
    profile.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    let q3 = quarter(2026, 3);
    let operations = [income(day(2026, 8, 5), 1_000_000)];
    let tax = turnover::quarter(coded(&profile, &operations, &[], &[]), q3);
    let since = crate::tax::paid::MARKS_SINCE.unix_millis();
    let close = |moment: i64| {
        Closing::close(&tax, day(2026, 10, 15), Timestamp::from_unix_millis(moment))
            .expect("закрывается")
    };
    let before = close(since - 1);
    let after = close(since);
    let mark = Paid::mark(
        None,
        std::slice::from_ref(&before),
        q3,
        day(2026, 10, 18),
        day(2026, 10, 18),
        Timestamp::from_unix_millis(since + 10),
    )
    .expect("день годен")
    .expect("новая отметка");
    let late = day(2026, 10, 25);
    let state = |books| {
        overdue(books, late).map(|reminder| {
            (
                reminder.deadline.kind,
                reminder.deadline.done,
                reminder.when,
                reminder.day,
            )
        })
    };
    let due = day(2026, 10, 20);
    let mut wrong = Vec::new();
    for (what, got, expected) in [
        (
            "закрыт до отметок, уплата не отмечена",
            state(coded(
                &profile,
                &operations,
                std::slice::from_ref(&before),
                &[],
            )),
            Some((Kind::Turnover(q3), true, When::Unmarked, due)),
        ),
        (
            "закрыт до отметок, уплата отмечена",
            state(coded(
                &profile,
                &operations,
                std::slice::from_ref(&before),
                std::slice::from_ref(&mark),
            )),
            None,
        ),
        (
            "закрыт после выкладки, уплата не отмечена",
            state(coded(
                &profile,
                &operations,
                std::slice::from_ref(&after),
                &[],
            )),
            Some((Kind::Turnover(q3), true, When::Overdue, due)),
        ),
        (
            "не закрыт",
            state(coded(&profile, &operations, &[], &[])),
            Some((Kind::Turnover(q3), false, When::Overdue, due)),
        ),
    ] {
        if got != expected {
            wrong.push(format!("{what}: {got:?}, а не {expected:?}"));
        }
    }
    let calm: Vec<When> = reminders(
        coded(&profile, &operations, std::slice::from_ref(&before), &[]),
        late,
    )
    .into_iter()
    .filter(|reminder| reminder.deadline.kind == Kind::Turnover(q3))
    .map(|reminder| reminder.when)
    .collect();
    if calm != [When::Unmarked] {
        wrong.push(format!("напоминание на главном: {calm:?}"));
    }
    let soon: Vec<When> = reminders(
        coded(&profile, &operations, std::slice::from_ref(&before), &[]),
        day(2026, 10, 19),
    )
    .into_iter()
    .filter(|reminder| reminder.deadline.kind == Kind::Turnover(q3))
    .map(|reminder| reminder.when)
    .collect();
    if soon != [When::Tomorrow] {
        wrong.push(format!("до срока: {soon:?}"));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Первый взнос помесячной медстраховки — за январь 2027 года (ՀՕ-459-Ն,
/// ст. 45, ч. 1, п. 6): закон не говорит, за какой месяц каждый платёж
/// (ст. 14, ч. 4), поэтому его срок — день по прочтению Kvartik, 20.02.2027,
/// без переноса с субботы на 22.02.2027, а заплатить советуем до 20.01.2027:
/// ст. 46, ч. 12 в редакции ՀՕ-500-Ն можно прочесть и так (правки человека
/// 2026-11-26 и 2026-12-28: сайт, программа и календарь говорят одно). В феврале он стоит раньше заявления, перенесённого
/// на 22.02.2027. Взнос за февраль — как все: 20.03.2027 — суббота, срок
/// 22.03.2027. За январь 2028 года и за 2026 год (годовая ставка) такого
/// дня нет.
#[test]
fn the_first_monthly_premium_is_safe_in_january() {
    let mut wrong = Vec::new();
    let year = general(day(2027, 1, 1), day(2027, 12, 31));
    let find = |kind: Kind| year.iter().position(|deadline| deadline.kind == kind);
    let january = Kind::HealthMonth {
        year: 2027,
        month: 1,
    };
    let february = Kind::HealthMonth {
        year: 2027,
        month: 2,
    };
    match find(january).map(|at| year[at]) {
        Some(deadline)
            if (deadline.by_law, deadline.day) == (day(2027, 2, 20), day(2027, 2, 20)) => {}
        other => wrong.push(format!("взнос за январь: {other:?}")),
    }
    match find(february).map(|at| year[at]) {
        Some(deadline)
            if (deadline.by_law, deadline.day) == (day(2027, 3, 20), day(2027, 3, 22)) => {}
        other => wrong.push(format!("взнос за февраль: {other:?}")),
    }
    if !matches!((find(january), find(Kind::Application(2027))), (Some(premium), Some(application)) if premium < application)
    {
        wrong.push("взнос за январь — не раньше заявления".to_owned());
    }
    for (kind, expected) in [
        (january, Some(day(2027, 1, 20))),
        (february, None),
        (
            Kind::HealthMonth {
                year: 2028,
                month: 1,
            },
            None,
        ),
        (Kind::HealthYear(2026), None),
    ] {
        if safe(kind) != expected {
            wrong.push(format!(
                "{kind:?}: день с безопасной стороны {:?}, а не {expected:?}",
                safe(kind)
            ));
        }
    }
    for (lang, kind, by_law, expected) in [
        (
            Lang::Ru,
            january,
            day(2027, 2, 20),
            "Заплатите до 20.01.2027, чтобы не опоздать при любом прочтении закона",
        ),
        (
            Lang::En,
            january,
            day(2027, 2, 20),
            "Pay by Jan 20, 2027 to be in time under any reading of the law",
        ),
        (
            Lang::Am,
            january,
            day(2027, 2, 20),
            "Վճարեք մինչև 20.01.2027, որպեսզի օրենքի ցանկացած ընթերցման դեպքում չուշանաք",
        ),
        (
            Lang::Ru,
            february,
            day(2027, 3, 20),
            "Перенесено с 20.03.2027\u{a0}— нерабочего дня; заплатить надёжнее до него",
        ),
    ] {
        let got = moved(lang, kind, by_law);
        if got.as_deref() != Some(expected) {
            wrong.push(format!("{lang:?} {kind:?}: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "первый взнос: {wrong:#?}");
}

/// Строки под взносом за январь 2027 года (решения человека 2026-11-26,
/// ревью 0.0.209, и 2026-12-28, задача 185): до 20.01.2027 включительно —
/// «заплатите до 20.01.2027»; после — заплатившему в январе не пропускать
/// февральский платёж, до 20.02.2027; у календаря и сайта, которым дня не
/// знать, — обе; и всегда — заплатившему годовую ставку за 2026 год уточнить
/// у бухгалтера (исключения для него закон не называет: ст. 45, ч. 1, п. 6).
/// Под списком — оба дня по закону и что срок указан без переноса. У взноса
/// за февраль — только перенос, как раньше.
#[test]
fn the_first_monthly_premium_says_what_to_do_by_the_day() {
    let mut wrong = Vec::new();
    let january = Kind::HealthMonth {
        year: 2027,
        month: 1,
    };
    let by_law = day(2027, 2, 20);
    let safe = "Заплатите до 20.01.2027, чтобы не опоздать при любом прочтении закона";
    let paid = "Если вы уже заплатили в январе, февральский платёж не пропускайте: по одному из прочтений закона до 20.02.2027 \
                платят уже за февраль";
    let annual = "Если вы заплатили годовую ставку за 2026 год, исключения для вас закон не называет (ст.\u{a0}45, ч.\u{a0}1, \
                  п.\u{a0}6): уточните у бухгалтера, нужен ли вам взнос за январь";
    for (today, expected) in [
        (Some(day(2027, 1, 10)), vec![safe, annual]),
        (Some(day(2027, 1, 20)), vec![safe, annual]),
        (Some(day(2027, 1, 21)), vec![paid, annual]),
        (None, vec![safe, paid, annual]),
    ] {
        let got = notes(Lang::Ru, january, by_law, today);
        if got != expected {
            wrong.push(format!("{today:?}: {got:#?}"));
        }
    }
    let english = notes(Lang::En, january, by_law, Some(day(2027, 1, 21)));
    if english
        != [
            "If you already paid in January, don't skip the February payment: under one reading of the law, the payment due \
             by Feb 20, 2027 is already for February",
            "If you paid the annual rate for 2026, the law names no exception for you (Art.\u{a0}45(1)(6)): check with your \
             accountant whether you need the January premium",
        ]
    {
        wrong.push(format!("En: {english:#?}"));
    }
    let armenian = notes(Lang::Am, january, by_law, Some(day(2027, 1, 21)));
    if armenian
        != [
            "Եթե հունվարին արդեն վճարել եք, փետրվարի վճարումը բաց մի՛ թողեք. օրենքի ընթերցումներից մեկով մինչև 20.02.2027 \
             վճարում են արդեն փետրվարի համար",
            "Եթե վճարել եք 2026 թվականի տարեկան դրույքաչափը, օրենքը ձեզ համար բացառություն չի նախատեսում (հոդված\u{a0}45, \
             մաս\u{a0}1, կետ\u{a0}6). ճշտեք հաշվապահի հետ՝ արդյոք ձեզ անհրաժեշտ է հունվար ամսվա ապահովագրավճարը",
        ]
    {
        wrong.push(format!("Am: {armenian:#?}"));
    }
    let february = notes(
        Lang::Ru,
        Kind::HealthMonth {
            year: 2027,
            month: 2,
        },
        day(2027, 3, 20),
        Some(day(2027, 1, 21)),
    );
    if february != ["Перенесено с 20.03.2027\u{a0}— нерабочего дня; заплатить надёжнее до него"]
    {
        wrong.push(format!("февраль: {february:#?}"));
    }
    match no_shift(Lang::Ru, january) {
        Some(line)
            if line
                == "У первого взноса медстраховки 2027 года две даты: закон ՀՕ-459-Ն можно прочесть как «до 20 января» \
                    (ст.\u{a0}46, ч.\u{a0}12) и как «до 20 февраля» (ст.\u{a0}14, ч.\u{a0}4). Здесь стоит более \
                    поздняя, без переноса с нерабочего дня, а заплатить лучше до более ранней. Ответ ՊԵԿ на запрос автора программы, \
                    ԿՊ//3-3/16168-2026 от 01.12.2026, дан до поправок к закону." =>
            {}
        other => wrong.push(format!("под списком: {other:?}")),
    }
    if no_shift(
        Lang::Ru,
        Kind::HealthMonth {
            year: 2027,
            month: 2,
        },
    )
    .is_some()
    {
        wrong.push("под списком — и у взноса за февраль".to_owned());
    }
    assert!(wrong.is_empty(), "строки под взносом за январь: {wrong:#?}");
}

/// Слова о дне уплаты взноса медстраховки (ՀՕ-459-Ն, ст. 15, ч. 7; решение
/// человека 2026-12-29) — у взноса, годового и месячного, и ни у какого
/// другого срока; и среди строк под каждым сроком ([`notes`]) их нет: на экране
/// сроков они стоят один раз под списком.
#[test]
fn only_a_premium_says_when_it_counts_as_paid() {
    let mut wrong = Vec::new();
    let year = general(day(2026, 1, 1), day(2027, 12, 31));
    let mut premiums = 0;
    for deadline in &year {
        let health = matches!(
            deadline.kind,
            Kind::HealthYear(_) | Kind::HealthMonth { .. }
        );
        premiums += usize::from(health);
        for lang in Lang::ALL {
            let words = premium_early(lang, deadline.kind);
            if words.is_some() != health {
                wrong.push(format!("{lang:?} {:?}: {words:?}", deadline.kind));
            }
            for today in [None, Some(day(2027, 1, 15)), Some(day(2027, 1, 25))] {
                let lines = notes(lang, deadline.kind, deadline.by_law, today);
                if words.is_some_and(|words| lines.iter().any(|line| line.contains(words))) {
                    wrong.push(format!(
                        "{lang:?} {:?} {today:?}: под каждым сроком: {lines:#?}",
                        deadline.kind
                    ));
                }
            }
        }
    }
    // Годовой 2026 года и одиннадцать месячных 2027-го: за декабрь — уже
    // в 2028-м.
    if premiums != 12 || year.len() <= premiums {
        wrong.push(format!("взносов {premiums} из {} сроков", year.len()));
    }
    assert!(wrong.is_empty(), "день уплаты взноса: {wrong:#?}");
}

/// Пока до срока взноса есть рабочий день, напоминание советует заплатить «за
/// рабочий день до срока», а в сам день срока и в выходные прямо перед ним —
/// «заплатите сегодня» (решение человека 2026-12-29, KV-195). День срока — тот,
/// к которому считается напоминание: у первого взноса — 20.01.2027, среда, а
/// потом 20.02.2027, суббота; у взноса за август — 20.09.2027, понедельник.
/// Слова — рукой, на трёх языках.
#[test]
fn on_the_last_day_a_premium_is_to_be_paid_today() {
    let profile = citizen();
    let words = [
        (
            Lang::Ru,
            "Взнос медстраховки считается уплаченным в день, когда деньги поступили в бюджет (закон ՀՕ-459-Ն, ст.\u{a0}15, \
             ч.\u{a0}7): платите хотя бы за рабочий день до срока.",
            "Взнос медстраховки считается уплаченным в день, когда деньги поступили в бюджет (закон ՀՕ-459-Ն, ст.\u{a0}15, \
             ч.\u{a0}7): заплатите сегодня.",
        ),
        (
            Lang::En,
            "The health insurance premium counts as paid on the day the money reaches the budget (Law ՀՕ-459-Ն, \
             Art.\u{a0}15(7)): pay at least one working day before the deadline.",
            "The health insurance premium counts as paid on the day the money reaches the budget (Law ՀՕ-459-Ն, \
             Art.\u{a0}15(7)): pay today.",
        ),
        (
            Lang::Am,
            "Առողջության ապահովագրավճարը վճարված է համարվում այն օրը, երբ գումարը մուտքագրվել է բյուջե (ՀՕ-459-Ն օրենք, \
             հոդված\u{a0}15, մաս\u{a0}7). վճարեք ժամկետից առնվազն մեկ աշխատանքային օր առաջ։",
            "Առողջության ապահովագրավճարը վճարված է համարվում այն օրը, երբ գումարը մուտքագրվել է բյուջե (ՀՕ-459-Ն օրենք, \
             հոդված\u{a0}15, մաս\u{a0}7). վճարեք այսօր։",
        ),
    ];
    let mut wrong = Vec::new();
    for (today, late) in [
        (day(2027, 1, 13), false),
        (day(2027, 1, 19), false),
        (day(2027, 1, 20), true),
        // Второй день первого взноса — суббота: пятница — ещё «за рабочий день».
        (day(2027, 2, 19), false),
        (day(2027, 2, 20), true),
        (day(2027, 9, 17), false),
        (day(2027, 9, 18), true),
        (day(2027, 9, 19), true),
        (day(2027, 9, 20), true),
    ] {
        let premiums: Vec<Reminder> = reminders(books(Some(&profile), &[]), today)
            .into_iter()
            .filter(|reminder| matches!(reminder.deadline.kind, Kind::HealthMonth { .. }))
            .collect();
        let [premium] = premiums[..] else {
            wrong.push(format!("{today:?}: напоминаний о взносе {premiums:?}"));
            continue;
        };
        for (lang, early, now) in words {
            let want = if late { now } else { early };
            let got = premium_remind(lang, premium.deadline.kind, premium.day, today);
            if got != Some(want) {
                wrong.push(format!("{lang:?} {today:?}: {got:?}"));
            }
        }
    }
    // У других сроков этих слов нет ни в какой день, в сам срок тоже.
    for deadline in general(day(2026, 1, 1), day(2027, 12, 31)) {
        let health = matches!(
            deadline.kind,
            Kind::HealthYear(_) | Kind::HealthMonth { .. }
        );
        let said = premium_remind(Lang::Ru, deadline.kind, deadline.day, deadline.day);
        if said.is_some() != health {
            wrong.push(format!("{:?}: {said:?}", deadline.kind));
        }
    }
    assert!(wrong.is_empty(), "последний день взноса: {wrong:#?}");
}

/// Напоминание о взносе за январь 2027 года — к 20.01.2027, дню
/// с безопасной стороны: с 13 января, «через 7 дней», — о 20 января; после
/// него — к самому сроку, 20.02.2027, за неделю, как у всех; между ними —
/// нет. Взнос за февраль — к своему сроку с переносом.
#[test]
fn the_first_monthly_premium_is_reminded_in_january() {
    let profile = citizen();
    let mut wrong = Vec::new();
    let january = Kind::HealthMonth {
        year: 2027,
        month: 1,
    };
    for (today, expected) in [
        (day(2027, 1, 12), None),
        // Первый день недели: срок 20.02 — ровно на запас окна дальше её
        // конца (`SAFE_AHEAD_DAYS`).
        (day(2027, 1, 13), Some((When::In(7), day(2027, 1, 20)))),
        (day(2027, 1, 14), Some((When::In(6), day(2027, 1, 20)))),
        (day(2027, 1, 20), Some((When::Today, day(2027, 1, 20)))),
        (day(2027, 1, 21), None),
        (day(2027, 2, 15), Some((When::In(5), day(2027, 2, 20)))),
        (day(2027, 2, 20), Some((When::Today, day(2027, 2, 20)))),
    ] {
        let got = reminders(books(Some(&profile), &[]), today)
            .into_iter()
            .find(|reminder| reminder.deadline.kind == january)
            .map(|reminder| (reminder.when, reminder.day));
        if got != expected {
            wrong.push(format!("{today:?}: {got:?} вместо {expected:?}"));
        }
    }
    let february = reminders(books(Some(&profile), &[]), day(2027, 3, 16))
        .into_iter()
        .find(|reminder| {
            reminder.deadline.kind
                == Kind::HealthMonth {
                    year: 2027,
                    month: 2,
                }
        })
        .map(|reminder| (reminder.when, reminder.day));
    if february != Some((When::In(6), day(2027, 3, 22))) {
        wrong.push(format!("взнос за февраль 16.03.2027: {february:?}"));
    }
    assert!(
        wrong.is_empty(),
        "напоминание о взносе за январь: {wrong:#?}"
    );
}

/// Напоминание — за 7 дней и ближе, и о просроченном квартале.
#[test]
fn reminders_come_a_week_ahead() {
    let profile = citizen();
    let when = |today| -> Vec<(Kind, When)> {
        reminders(books(Some(&profile), &[]), today)
            .into_iter()
            .map(|reminder| (reminder.deadline.kind, reminder.when))
            .collect()
    };
    let q3 = Kind::Turnover(quarter(2026, 3));
    assert_eq!(when(day(2026, 10, 12)), []);
    assert_eq!(when(day(2026, 10, 14)), [(q3, When::In(6))]);
    assert_eq!(when(day(2026, 10, 19)), [(q3, When::Tomorrow)]);
    assert_eq!(when(day(2026, 10, 20)), [(q3, When::Today)]);
    // Квартал не закрыт, а до декларации за 2025 год — 7 дней.
    assert_eq!(
        when(day(2026, 10, 26)),
        [(q3, When::Overdue), (Kind::Declaration(2025), When::In(7))]
    );
}

/// Доход в драмах в день `date`.
fn income(date: Date, drams: i64) -> Operation {
    use crate::model::ledger::{Flow, OperationData};
    use crate::model::money::{Currency, Money};
    use crate::model::text::Line;
    Operation::create(
        OperationData {
            flow: Flow::Income,
            date,
            paid: None,
            amount: Money::new(drams, Currency::Amd),
            rate: None,
            text: Line::new("Услуга").expect("текст"),
            client: None,
            supplier: Line::default(),
            proof: None,
            nature: None,
            cost: None,
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        Timestamp::from_unix_millis(1_760_000_000_000),
    )
    .expect("в тесте — годная запись")
}

/// Ревью задачи 21: остановка с 1 февраля — январь работал, и заявление —
/// к 20 февраля (п. 1), а не после возобновления; медстраховки за год до
/// регистрации нет; квартал ухода с режима не просрочен; срок квартала для
/// окна — только если расчёт за квартал подают; год годовых платежей и
/// «откладывать» — по дню с переносом. Чего не хватает профилю, список
/// называет.
#[test]
fn review_cases() {
    let mut wrong = Vec::new();

    let mut later_stop = citizen();
    later_stop.person.stops =
        vec![Stop::new(day(2027, 2, 1), Some(day(2027, 3, 10))).expect("годный период")];
    let application: Vec<(Date, Date)> = between(
        books(Some(&later_stop), &[]),
        day(2027, 1, 1),
        day(2027, 6, 30),
    )
    .into_iter()
    .filter(|deadline| deadline.kind == Kind::Application(2027))
    .map(|deadline| (deadline.by_law, deadline.day))
    .collect();
    if application != [(day(2027, 2, 20), day(2027, 2, 22))] {
        wrong.push(format!("остановка с 1 февраля: {application:?}"));
    }

    let mut new_ie = citizen();
    new_ie.person.registered = Some(day(2028, 1, 10));
    let health: Vec<Kind> = between(
        books(Some(&new_ie), &[]),
        day(2027, 12, 1),
        day(2028, 2, 28),
    )
    .into_iter()
    .map(|deadline| deadline.kind)
    .filter(|kind| {
        matches!(
            kind,
            Kind::HealthMonth { year: 2027, .. } | Kind::HealthYear(2027)
        )
    })
    .collect();
    if !health.is_empty() {
        wrong.push(format!("медстраховка до регистрации: {health:?}"));
    }

    // Доход по коду 70 — с 5 августа 2026 года не налог с оборота.
    let coded = ProfileData {
        activities: vec![crate::model::activity::ActivityCode::parse("70.22.0").expect("код")],
        ..citizen()
    };
    let operations = [income(day(2026, 8, 5), 1_000_000)];
    let left = Books {
        documents: &[],
        operations: &operations,
        profile: Some(&coded),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    if let Some(deadline) = overdue(left, day(2026, 10, 25)) {
        wrong.push(format!("квартал ухода с режима просрочен: {deadline:?}"));
    }
    if overdue(books(Some(&citizen()), &[]), day(2026, 10, 25)).is_none() {
        wrong.push("обычный незакрытый квартал не просрочен".to_owned());
    }

    if let Some(deadline) = quarter_deadline(books(Some(&new_ie), &[]), quarter(2027, 4)) {
        wrong.push(format!("срок квартала до регистрации: {deadline:?}"));
    }
    let mut stopped = citizen();
    stopped.person.stops = vec![Stop::new(day(2026, 12, 15), None).expect("годный период")];
    if let Some(deadline) = quarter_deadline(books(Some(&stopped), &[]), quarter(2027, 1)) {
        wrong.push(format!("срок квартала в остановке: {deadline:?}"));
    }
    if quarter_deadline(books(Some(&citizen()), &[]), quarter(2027, 1)).map(|deadline| deadline.day)
        != Some(day(2027, 4, 20))
    {
        wrong.push("нет срока обычного квартала".to_owned());
    }

    // 20 апреля 2030 года — суббота: платежи за 2029 год — до 22 апреля.
    let person = citizen().person;
    for (today, year) in [
        (day(2030, 4, 21), 2029),
        (day(2030, 4, 22), 2029),
        (day(2030, 4, 23), 2030),
    ] {
        let got = annual::due_year(today, Some(&person));
        if got != year {
            wrong.push(format!(
                "год годовых платежей {today:?}: {got} вместо {year}"
            ));
        }
    }

    let mut bare = citizen();
    bare.person.registered = None;
    bare.person.residency = None;
    let got = gaps(
        books(Some(&bare), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    );
    let expected = Gaps {
        registered: true,
        residency: true,
        health: false,
        payroll: false,
    };
    if got != expected {
        wrong.push(format!("пробелы профиля: {got:?}"));
    }
    let mut unborn = citizen();
    unborn.person.birth_year = None;
    let got = gaps(
        books(Some(&unborn), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    );
    if got
        != (Gaps {
            health: true,
            ..Gaps::default()
        })
    {
        wrong.push(format!("без года рождения: {got:?}"));
    }
    if gaps(
        books(Some(&citizen()), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    ) != Gaps::default()
    {
        wrong.push("у полного профиля пробелы".to_owned());
    }
    assert!(wrong.is_empty(), "ревью сроков: {wrong:#?}");
}

/// Год микропредпринимательства (задача 100): вместо кварталов и заявления
/// о налоге с оборота — заявление о микропредпринимательстве (НК, ст. 267,
/// ч. 1: 20 февраля 2027 года — суббота, 22-е), отчёт об обороте за год до
/// 1 февраля следующего (ст. 270, ч. 1: 1 февраля 2028 года — вторник)
/// и гербовый сбор 20 апреля следующего (четверг 2028 года). Прошлый год —
/// налог с оборота, как был; медстраховка и декларация — как у любого ИП.
#[test]
fn a_micro_year_has_its_own_deadlines() {
    let mut profile = citizen();
    profile.micro.insert(2027);
    let got = listed(&between(
        books(Some(&profile), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    ));
    let month = |month| Kind::HealthMonth { year: 2027, month };
    let expected = vec![
        (day(2026, 10, 20), Kind::Turnover(quarter(2026, 3))),
        (day(2026, 11, 2), Kind::Declaration(2025)),
        (day(2027, 1, 20), Kind::Turnover(quarter(2026, 4))),
        // Взнос за январь — по прочтению, без переноса (`safe`).
        (day(2027, 2, 20), month(1)),
        (day(2027, 2, 22), Kind::MicroApplication(2027)),
        (day(2027, 3, 22), month(2)),
        (day(2027, 4, 20), Kind::Annual(2026)),
        (day(2027, 4, 20), month(3)),
        (day(2027, 5, 20), month(4)),
        (day(2027, 6, 21), month(5)),
        (day(2027, 7, 1), Kind::Declaration(2026)),
        (day(2027, 7, 20), month(6)),
        (day(2027, 8, 20), month(7)),
        (day(2027, 9, 20), month(8)),
        (day(2027, 10, 20), month(9)),
    ];
    assert_eq!(got, expected);
    let later = listed(&between(
        books(Some(&profile), &[]),
        day(2028, 1, 1),
        day(2028, 4, 30),
    ));
    let mut wrong = Vec::new();
    for item in [
        (day(2028, 2, 1), Kind::MicroReport(2027)),
        (day(2028, 4, 20), Kind::MicroAnnual(2027)),
    ] {
        if !later.contains(&item) {
            wrong.push(format!("нет {item:?}"));
        }
    }
    if later
        .iter()
        .any(|(_, kind)| *kind == Kind::Annual(2027) || *kind == Kind::Turnover(quarter(2027, 4)))
    {
        wrong.push(format!("налог с оборота за 2027 год: {later:?}"));
    }
    assert!(
        wrong.is_empty(),
        "сроки после года микропредпринимательства: {wrong:#?}"
    );
}

/// Перешедший порог микропредпринимательства — с 2027 года 50 млн (KV-188) —
/// 10 августа 2027 года (вторник):
/// плательщик налога с оборота с этого дня, если до 30 августа включительно
/// (20-й день после него, понедельник) подаст о нём заявление (НК, ст. 254,
/// ч. 1, п. 3), иначе НДС. Срок заявления — на экране сроков; сроков
/// микропредпринимательства за этот год нет: налоги после ухода — у
/// бухгалтера. Ушедшему по закрывающему коду заявления нет: тот же код
/// закрывает и налог с оборота (ст. 254, ч. 3, п. 3.1).
#[test]
fn leaving_micro_over_the_threshold_has_a_turnover_application() {
    let with = |profile: &ProfileData, operations: &[Operation]| -> Vec<(Date, Kind)> {
        let books = Books {
            documents: &[],
            operations,
            profile: Some(profile),
            closings: &[],
            openings: &[],
            paid: &[],
            employees: &[],
            salaries: &[],
            payroll_unreadable: 0,
            unreadable: 0,
        };
        listed(&between(books, day(2027, 1, 1), day(2027, 12, 31)))
    };
    let mut profile = citizen();
    profile.micro.insert(2027);
    let got = with(
        &profile,
        &[
            income(day(2027, 3, 1), 46_000_000),
            income(day(2027, 8, 10), 5_000_000),
        ],
    );
    let mut wrong = Vec::new();
    if !got.contains(&(day(2027, 8, 30), Kind::Application(2027))) {
        wrong.push(format!("нет заявления 30 августа: {got:?}"));
    }
    if got
        .iter()
        .any(|(_, kind)| matches!(kind, Kind::MicroApplication(_) | Kind::MicroAnnual(_)))
    {
        wrong.push(format!("сроки микропредприятия у ушедшего: {got:?}"));
    }
    // Единственный код 70.22.0 — доход по нему 10 августа кончает режим.
    let coded = ProfileData {
        activities: vec![crate::model::activity::ActivityCode::parse("70.22.0").expect("код")],
        ..profile.clone()
    };
    let got = with(&coded, &[income(day(2027, 8, 10), 100_000)]);
    if got.iter().any(|(_, kind)| *kind == Kind::Application(2027)) {
        wrong.push(format!("заявление у ушедшего по коду: {got:?}"));
    }
    // ИП, учтённый в том же году, — напоминание на главном: карточки
    // заявления нового ИП у года не на налоге с оборота нет (опровергатель
    // ревью задачи 100).
    let mut new_ie = profile.clone();
    new_ie.person.registered = Some(day(2027, 2, 1));
    let over = [
        income(day(2027, 3, 1), 46_000_000),
        income(day(2027, 8, 10), 5_000_000),
    ];
    let books = Books {
        documents: &[],
        operations: &over,
        profile: Some(&new_ie),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let reminded: Vec<Kind> = reminders(books, day(2027, 8, 25))
        .iter()
        .map(|reminder| reminder.deadline.kind)
        .collect();
    if !reminded.contains(&Kind::Application(2027)) || applying(books, day(2027, 8, 25)).is_some() {
        wrong.push(format!("новый ИП после ухода: {reminded:?}"));
    }
    assert!(
        wrong.is_empty(),
        "уход с микропредпринимательства: {wrong:#?}"
    );
}

/// «Подано» с днём (задача 139): заявление о микропредпринимательстве на год
/// и заявление о налоге с оборота после ухода с него по порогу, отмеченные
/// днём подачи, — сделаны: напоминаний о них нет. День года без отметки
/// микропредпринимательства не читается, а день одного года не отмечает
/// заявление другого.
#[test]
fn filed_micro_applications_are_done() {
    let mut wrong = Vec::new();
    let mut profile = citizen();
    profile.micro.insert(2027);
    let marked = |profile: &ProfileData, operations: &[Operation], today: Date| {
        let books = Books {
            documents: &[],
            operations,
            profile: Some(profile),
            closings: &[],
            openings: &[],
            paid: &[],
            employees: &[],
            salaries: &[],
            payroll_unreadable: 0,
            unreadable: 0,
        };
        let done: Vec<(Kind, bool)> = between(books, day(2027, 1, 1), day(2027, 12, 31))
            .iter()
            .filter(|deadline| {
                matches!(
                    deadline.kind,
                    Kind::MicroApplication(_) | Kind::Application(_)
                )
            })
            .map(|deadline| (deadline.kind, deadline.finished()))
            .collect();
        let reminded: Vec<Kind> = reminders(books, today)
            .iter()
            .map(|reminder| reminder.deadline.kind)
            .collect();
        (done, reminded)
    };
    // За неделю до 22 февраля 2027 года напоминание — пока не подано.
    let (done, reminded) = marked(&profile, &[], day(2027, 2, 18));
    if done != [(Kind::MicroApplication(2027), false)]
        || !reminded.contains(&Kind::MicroApplication(2027))
    {
        wrong.push(format!("не подано: {done:?}, {reminded:?}"));
    }
    profile.micro_applied.insert(2027, day(2027, 2, 10));
    let (done, reminded) = marked(&profile, &[], day(2027, 2, 18));
    if done != [(Kind::MicroApplication(2027), true)]
        || reminded.contains(&Kind::MicroApplication(2027))
    {
        wrong.push(format!("подано: {done:?}, {reminded:?}"));
    }
    // День года без отметки — не отметка.
    let mut unmarked = profile.clone();
    unmarked.micro.remove(&2027);
    unmarked.micro.insert(2028);
    unmarked.micro_applied = BTreeMap::from([(2027, day(2027, 2, 10))]);
    let books = Books {
        documents: &[],
        operations: &[],
        profile: Some(&unmarked),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    if between(books, day(2028, 1, 1), day(2028, 3, 1))
        .iter()
        .any(|deadline| deadline.kind == Kind::MicroApplication(2028) && deadline.done)
    {
        wrong.push("день 2027 года отметил заявление на 2028".to_owned());
    }
    // Ушёл по порогу 10 августа: заявление о налоге с оборота до 30 августа.
    let over = [
        income(day(2027, 3, 1), 46_000_000),
        income(day(2027, 8, 10), 5_000_000),
    ];
    let (done, reminded) = marked(&profile, &over, day(2027, 8, 25));
    if !done.contains(&(Kind::Application(2027), false))
        || !reminded.contains(&Kind::Application(2027))
    {
        wrong.push(format!("после ухода не подано: {done:?}, {reminded:?}"));
    }
    profile.turnover_after_micro.insert(2027, day(2027, 8, 20));
    let (done, reminded) = marked(&profile, &over, day(2027, 8, 25));
    if !done.contains(&(Kind::Application(2027), true))
        || reminded.contains(&Kind::Application(2027))
    {
        wrong.push(format!("после ухода подано: {done:?}, {reminded:?}"));
    }
    assert!(wrong.is_empty(), "«Подано» у заявлений: {wrong:#?}");
}

/// Ушедший с микропредпринимательства 10 августа 2027 года (вторник) по
/// порогу — 46 и 5 млн, больше 50 млн 2027 года (KV-188) — и подавший заявление 25 августа — на налоге с оборота с этого дня
/// (задача 139): срок заявления — 30 августа (понедельник), сделан; расчёты
/// за III и IV кварталы — 20 октября 2027 (среда) и 20 января 2028 (четверг);
/// годовые платежи — 20 апреля 2028 (четверг), как и I квартал 2028 года, а
/// заявление на 2028 год — 20 февраля, воскресенье, с переносом на 21-е.
/// Заявления 20 февраля 2027 года и сбора микропредпринимательства за этот
/// год нет, а отчёт об обороте (ст. 270, ч. 1) — 1 февраля 2028 (вторник):
/// подаёт ли его ушедший посреди года, закон прямо не говорит, и срок
/// показывается (ревью задачи 139). Дни недели — по
/// календарю Python, не этим кодом.
#[test]
fn a_year_joined_after_micro_has_turnover_deadlines() {
    let mut profile = citizen();
    profile.micro.insert(2027);
    profile.turnover_after_micro.insert(2027, day(2027, 8, 25));
    let over = [
        income(day(2027, 3, 1), 46_000_000),
        income(day(2027, 8, 10), 5_000_000),
    ];
    let books = Books {
        documents: &[],
        operations: &over,
        profile: Some(&profile),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let got: Vec<(Date, Kind, bool)> = between(books, day(2027, 8, 1), day(2028, 4, 30))
        .iter()
        .filter(|deadline| {
            !matches!(
                deadline.kind,
                Kind::HealthMonth { .. } | Kind::HealthYear(_) | Kind::Declaration(_)
            )
        })
        .map(|deadline| (deadline.day, deadline.kind, deadline.done))
        .collect();
    let expected = vec![
        (day(2027, 8, 30), Kind::Application(2027), true),
        (day(2027, 10, 20), Kind::Turnover(quarter(2027, 3)), false),
        (day(2028, 1, 20), Kind::Turnover(quarter(2027, 4)), false),
        (day(2028, 2, 1), Kind::MicroReport(2027), false),
        (day(2028, 2, 21), Kind::Application(2028), false),
        (day(2028, 4, 20), Kind::Turnover(quarter(2028, 1)), false),
        (day(2028, 4, 20), Kind::Annual(2027), false),
    ];
    assert_eq!(got, expected);
    if applying(books, day(2027, 8, 12)).is_some() {
        panic!("карточка нового ИП у года микропредпринимательства");
    }
}

/// Тот же уход 10 августа 2027 года с заявлением 25 августа, но 20 февраля —
/// доход по коду 69, закрывающему налог с оборота (НК, ст. 254, ч. 3,
/// п. 3.1): налога с оборота с дня ухода нет (решение человека 2026-12-04,
/// задача 151), и сроков расчётов за III и IV кварталы и годовых платежей
/// 2027 года тоже — их считает бухгалтер. Заявление 2027 года сделано, отчёт
/// об обороте показывается, как у перешедшего; 2028 год — снова налог
/// с оборота.
#[test]
fn a_closing_code_before_leaving_micro_has_no_turnover_deadlines() {
    use crate::model::activity::ActivityCode;
    use crate::model::ledger::OperationData;
    let code = |code: &str| ActivityCode::parse(code).expect("код");
    let mut profile = citizen();
    profile.activities = vec![code("90.01.0"), code("69.10.0")];
    profile.micro.insert(2027);
    profile.turnover_after_micro.insert(2027, day(2027, 8, 25));
    let coded = |date, drams, activity: &str| {
        Operation::create(
            OperationData {
                activity: Some(code(activity)),
                ..income(date, drams).data().clone()
            },
            Timestamp::from_unix_millis(1_760_000_000_000),
        )
        .expect("в тесте — годная запись")
    };
    let over = [
        coded(day(2027, 2, 20), 1_000_000, "69.10.0"),
        coded(day(2027, 3, 1), 45_000_000, "90.01.0"),
        coded(day(2027, 8, 10), 5_000_000, "90.01.0"),
    ];
    let books = Books {
        documents: &[],
        operations: &over,
        profile: Some(&profile),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let got: Vec<(Date, Kind, bool)> = between(books, day(2027, 8, 1), day(2028, 4, 30))
        .iter()
        .filter(|deadline| {
            !matches!(
                deadline.kind,
                Kind::HealthMonth { .. } | Kind::HealthYear(_) | Kind::Declaration(_)
            )
        })
        .map(|deadline| (deadline.day, deadline.kind, deadline.done))
        .collect();
    let expected = vec![
        (day(2027, 8, 30), Kind::Application(2027), true),
        (day(2028, 2, 1), Kind::MicroReport(2027), false),
        (day(2028, 2, 21), Kind::Application(2028), false),
        (day(2028, 4, 20), Kind::Turnover(quarter(2028, 1)), false),
    ];
    assert_eq!(got, expected);
}

/// Заявление о налоге с оборота после ухода с микропредпринимательства, чей срок
/// прошёл (KV-182): строка остаётся на экране сроков до конца года после года
/// ухода — поданное отмечают и поправляют и тогда.
///
/// Ушёл 10 августа 2026 года: 20 и 5 млн, больше 24 млн. 20-й день после — 30
/// августа, воскресенье, срок — понедельник 31-го: в сам этот день заявление — в
/// списке сроков, с 1 сентября — здесь, по 31 декабря 2027 года, а с 1 января
/// 2028-го его нет. Отмеченное 20 и 31 августа сделано; 1 сентября — поздно, 5
/// августа — до ухода, и такое не учитывается (НК, ст. 254, ч. 1, п. 4): не
/// сделано, но строка есть — день можно поправить.
///
/// Ушёл 21 декабря: 10 января 2027 года — воскресенье, срок — 11-е, а год строки —
/// год ухода. Ушёл и в 2026-м, и в 2027-м (46 и 5 млн, больше 50 млн) — строк две,
/// по годам. Не ушёл, ушёл по закрывающему коду (заявления у такого нет) или
/// снял отметку года — ни одной. Дни недели — по календарю Python.
#[test]
fn an_application_after_micro_is_marked_until_the_end_of_the_next_year() {
    let rows = |profile: &ProfileData, operations: &[Operation], today: Date| {
        let books = Books {
            operations,
            ..books(Some(profile), &[])
        };
        after_micro_passed(books, today)
            .iter()
            .map(|deadline| (deadline.kind, deadline.by_law, deadline.day, deadline.done))
            .collect::<Vec<_>>()
    };
    let row = |done| {
        vec![(
            Kind::Application(2026),
            day(2026, 8, 30),
            day(2026, 8, 31),
            done,
        )]
    };
    let over = [
        income(day(2026, 3, 1), 20_000_000),
        income(day(2026, 8, 10), 5_000_000),
    ];
    let mut wrong = Vec::new();
    let mut profile = citizen();
    profile.micro.insert(2026);
    for (filed, done) in [
        (None, false),
        (Some(day(2026, 8, 20)), true),
        (Some(day(2026, 8, 31)), true),
        (Some(day(2026, 9, 1)), false),
        (Some(day(2026, 8, 5)), false),
    ] {
        profile.turnover_after_micro = filed.map(|day| (2026, day)).into_iter().collect();
        for (today, want) in [
            (day(2026, 8, 31), Vec::new()),
            (day(2026, 9, 1), row(done)),
            (day(2026, 12, 31), row(done)),
            (day(2027, 1, 5), row(done)),
            (day(2027, 12, 31), row(done)),
            (day(2028, 1, 1), Vec::new()),
        ] {
            let got = rows(&profile, &over, today);
            if got != want {
                wrong.push(format!("подано {filed:?}, сегодня {today:?}: {got:?}"));
            }
        }
    }
    profile.turnover_after_micro.clear();
    let december = [
        income(day(2026, 3, 1), 20_000_000),
        income(day(2026, 12, 21), 5_000_000),
    ];
    let late = vec![(
        Kind::Application(2026),
        day(2027, 1, 10),
        day(2027, 1, 11),
        false,
    )];
    for (today, want) in [
        (day(2027, 1, 11), Vec::new()),
        (day(2027, 1, 12), late.clone()),
        (day(2027, 12, 31), late),
        (day(2028, 1, 1), Vec::new()),
    ] {
        let got = rows(&profile, &december, today);
        if got != want {
            wrong.push(format!("ушёл в декабре, сегодня {today:?}: {got:?}"));
        }
    }
    let mut twice = profile.clone();
    twice.micro.insert(2027);
    let both: Vec<Operation> = over
        .iter()
        .cloned()
        .chain([
            income(day(2027, 3, 1), 46_000_000),
            income(day(2027, 8, 10), 5_000_000),
        ])
        .collect();
    let got: Vec<(Kind, Date)> = after_micro_passed(
        Books {
            operations: &both,
            ..books(Some(&twice), &[])
        },
        day(2027, 9, 1),
    )
    .iter()
    .map(|deadline| (deadline.kind, deadline.day))
    .collect();
    if got
        != [
            (Kind::Application(2026), day(2026, 8, 31)),
            (Kind::Application(2027), day(2027, 8, 30)),
        ]
    {
        wrong.push(format!("ушёл в двух годах: {got:?}"));
    }
    let coded = ProfileData {
        activities: vec![crate::model::activity::ActivityCode::parse("70.22.0").expect("код")],
        ..profile.clone()
    };
    let unmarked = citizen();
    for (name, profile, operations) in [
        ("не ушёл", &profile, &over[..1]),
        ("ушёл по коду", &coded, &over[..1]),
        ("год не отмечен", &unmarked, &over[..]),
    ] {
        let got = rows(profile, operations, day(2027, 1, 5));
        if !got.is_empty() {
            wrong.push(format!("{name}: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "заявление после срока: {wrong:#?}");
}

/// Прошедший срок этого заявления — только на экране сроков (KV-182): ни в
/// списке сроков вперёд, ни в напоминаниях главного экрана, ни в сводке конторы,
/// ни в файле календаря его нет — с отметкой, без неё и с поздним днём. А до
/// срока, 28 августа 2026 года, неотмеченное — везде, как и было.
#[test]
fn a_passed_application_after_micro_is_only_on_the_deadlines_screen() {
    use crate::tax::{calendar, summary};
    let over = [
        income(day(2026, 3, 1), 20_000_000),
        income(day(2026, 8, 10), 5_000_000),
    ];
    let application = Kind::Application(2026);
    let lang = Lang::Ru;
    let seen = |profile: &ProfileData, today: Date| {
        let books = Books {
            operations: &over,
            ..books(Some(profile), &[])
        };
        let until = today.add_days(AHEAD_DAYS).expect("день есть");
        // Длинные строки файла сложены (RFC 5545, 3.1).
        let file = calendar::personal(books, today, lang, calendar::APP_URL)
            .expect("сроки впереди есть")
            .replace("\r\n ", "");
        [
            between(books, today, until)
                .iter()
                .any(|deadline| deadline.kind == application),
            reminders(books, today)
                .iter()
                .any(|reminder| reminder.deadline.kind == application),
            summary::row(books, today)
                .next
                .is_some_and(|next| next.deadline.kind == application),
            file.contains(&what(lang, application)),
        ]
    };
    let mut wrong = Vec::new();
    let mut profile = citizen();
    profile.micro.insert(2026);
    let before = seen(&profile, day(2026, 8, 28));
    if before != [true; 4] {
        wrong.push(format!("до срока: {before:?}"));
    }
    for filed in [None, Some(day(2026, 8, 20)), Some(day(2026, 9, 1))] {
        profile.turnover_after_micro = filed.map(|day| (2026, day)).into_iter().collect();
        for today in [day(2026, 9, 1), day(2027, 1, 5), day(2027, 12, 31)] {
            let after = seen(&profile, today);
            if after != [false; 4] {
                wrong.push(format!("подано {filed:?}, сегодня {today:?}: {after:?}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "список, напоминание, сводка, календарь: {wrong:#?}"
    );
}

/// ՍՊԸ с давней регистрацией и ответом «взаимосвязанных лиц нет» (задача
/// 148, этап 2): о человеке в профиле ничего.
fn llc() -> ProfileData {
    ProfileData {
        form: crate::model::profile::LegalForm::Llc,
        related: Some(crate::model::profile::Related::No),
        person: Person {
            registered: Some(day(2022, 5, 12)),
            ..Person::default()
        },
        ..ProfileData::default()
    }
}

/// Сроки ՍՊԸ на налоге с оборота — кварталы и заявление 20 февраля
/// (суббота — 22-е), как у ԱՁ, а годовых платежей, медстраховки и декларации
/// нет: у организации их не бывает (задача 148, этап 2). Без проживания
/// в профиле список не «неполон». Годового расчёта налога на прибыль за год
/// на налоге с оборота нет: такое ՍՊԸ — не плательщик этого налога (НК,
/// ст. 253, ч. 2; ответ ՊԵԿ ԿՊ//3-3/17289-2026 от 26.12.2026, вопрос 1).
#[test]
fn an_llc_has_quarters_and_the_application_only() {
    let profile = llc();
    let got = listed(&between(
        books(Some(&profile), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    ));
    let expected = vec![
        (day(2026, 10, 20), Kind::Turnover(quarter(2026, 3))),
        (day(2027, 1, 20), Kind::Turnover(quarter(2026, 4))),
        (day(2027, 2, 22), Kind::Application(2027)),
        (day(2027, 4, 20), Kind::Turnover(quarter(2027, 1))),
        (day(2027, 7, 20), Kind::Turnover(quarter(2027, 2))),
        (day(2027, 10, 20), Kind::Turnover(quarter(2027, 3))),
    ];
    assert_eq!(got, expected);
    let gaps = gaps(
        books(Some(&profile), &[]),
        day(2026, 10, 20),
        day(2027, 10, 20),
    );
    assert_eq!(gaps, Gaps::default(), "у ՍՊԸ нечего спрашивать о человеке");
}

/// Остановка у ՍՊԸ — как у ԱՁ: за квартал целиком внутри неё расчёта нет
/// (НК, ст. 53, ч. 8: «հարկ վճարողը» — любой плательщик); новая
/// организация подаёт заявление о налоге с оборота до 20-го дня после дня
/// госрегистрации (ст. 254, ч. 1, п. 2): 1 декабря 2026 года — 21 декабря,
/// понедельник; взаимосвязанные лица с 5 октября 2026 года — расчёты
/// III и IV кварталов остаются (в октябре до 5-го — налог с оборота), а
/// с 2027 года сроков налога с оборота нет вовсе (ст. 255, ч. 1, п. 3;
/// ст. 254, ч. 3, п. 5); с 1 октября — нет и IV квартала. Годовой расчёт
/// налога на прибыль за 2026 год — только у двух со связью: с её дня они
/// плательщики налога на прибыль (ст. 103, ч. 1, п. 1), а у остановленного —
/// нет; со связью с 1 января 2026 года — ни кварталов, ни расчёта: год на
/// налоге с оборота не был ни дня, и его налоги считает бухгалтер. Задача 148, этапы 2–3; дни недели — по Python.
#[test]
fn an_llc_stops_applies_and_closes_like_the_law_says() {
    let kinds = |profile: &ProfileData| -> Vec<Kind> {
        between(
            books(Some(profile), &[]),
            day(2026, 10, 20),
            day(2027, 6, 30),
        )
        .into_iter()
        .map(|deadline| deadline.kind)
        .collect()
    };
    let mut wrong = Vec::new();
    let mut stopped = llc();
    stopped.person.stops = vec![Stop::new(day(2026, 12, 15), None).expect("годный период")];
    let got = kinds(&stopped);
    if got
        != [
            Kind::Turnover(quarter(2026, 3)),
            Kind::Turnover(quarter(2026, 4)),
        ]
    {
        wrong.push(format!("остановлен с 15 декабря: {got:?}"));
    }
    let mut new = llc();
    new.person.registered = Some(day(2026, 12, 1));
    match applying(books(Some(&new), &[]), day(2026, 12, 5)) {
        Some(Applying::Due(deadline))
            if deadline.by_law == day(2026, 12, 21) && deadline.day == day(2026, 12, 21) => {}
        other => wrong.push(format!("новая организация: {other:?}")),
    }
    let mut related = llc();
    related.related = Some(crate::model::profile::Related::Since(day(2026, 10, 5)));
    let got = kinds(&related);
    if got
        != [
            Kind::Turnover(quarter(2026, 3)),
            Kind::Turnover(quarter(2026, 4)),
            Kind::ProfitReturn {
                year: 2026,
                payer: day(2026, 10, 5),
            },
        ]
    {
        wrong.push(format!("связь с 5 октября: {got:?}"));
    }
    related.related = Some(crate::model::profile::Related::Since(day(2026, 10, 1)));
    let got = kinds(&related);
    if got
        != [
            Kind::Turnover(quarter(2026, 3)),
            Kind::ProfitReturn {
                year: 2026,
                payer: day(2026, 10, 1),
            },
        ]
    {
        wrong.push(format!("связь с 1 октября: {got:?}"));
    }
    related.related = Some(crate::model::profile::Related::Since(day(2026, 1, 1)));
    let got = kinds(&related);
    if !got.is_empty() {
        wrong.push(format!("связь с 1 января: {got:?}"));
    }
    assert!(wrong.is_empty(), "сроки ՍՊԸ: {wrong:#?}");
}

/// Годовой расчёт налога на прибыль ՍՊԸ — только за год, в котором оно ушло
/// с налога с оборота: срок — 20 апреля следующего года по записи
/// `profit_return` (НК, ст. 134, ч. 1; 20.04.2027 — вторник, по Python),
/// источник — она же, с ответом ՊԵԿ, а под днём на каждом языке — с какого дня
/// ООО плательщик налога на прибыль. За год целиком на налоге с оборота, у ԱՁ
/// (налог на прибыль — твёрдой суммой, ст. 125, ч. 3) и в общем календаре всех
/// ИП его нет.
#[test]
fn an_llc_files_the_profit_return_only_after_leaving() {
    let mut wrong = Vec::new();
    let year = |profile: &ProfileData| {
        between(
            books(Some(profile), &[]),
            day(2027, 1, 1),
            day(2027, 12, 31),
        )
    };
    let whole = llc();
    let mut related = llc();
    related.related = Some(crate::model::profile::Related::Since(day(2026, 10, 5)));
    match year(&related)
        .iter()
        .find(|deadline| matches!(deadline.kind, Kind::ProfitReturn { year: 2026, .. }))
    {
        Some(deadline)
            if deadline.by_law == day(2027, 4, 20) && deadline.day == day(2027, 4, 20) =>
        {
            for lang in Lang::ALL {
                let lines = notes(lang, deadline.kind, deadline.by_law, None);
                let want = fill(
                    t(lang, Key::DeadlineProfitReturnPayer),
                    &[&i18n::date(lang, day(2026, 10, 5))],
                );
                if lines != [want] {
                    wrong.push(format!("{lang:?}: под сроком {lines:?}"));
                }
                if !what(lang, deadline.kind).contains("2026") {
                    wrong.push(format!("{lang:?}: в словах нет года"));
                }
            }
            let sources = sources(deadline.kind);
            if sources.len() != 1
                || !sources[0].article.contains("134")
                || sources[0].letters.len() != 1
            {
                wrong.push(format!("источник: {sources:?}"));
            }
        }
        other => wrong.push(format!("ՍՊԸ, ушедшее с режима: {other:?}")),
    }
    // Экран годовых платежей говорит «не подаёт» только о годе целиком на
    // налоге с оборота.
    let says_none =
        |profile: &ProfileData| annual::year(books(Some(profile), &[]), 2026).no_profit_return();
    if !says_none(&whole) || says_none(&related) {
        wrong.push("«годового расчёта нет» — не о том годе".to_owned());
    }
    let ie = ProfileData {
        person: Person {
            registered: Some(day(2022, 5, 12)),
            ..Person::default()
        },
        ..ProfileData::default()
    };
    let all = year(&whole)
        .into_iter()
        .chain(year(&ie))
        .chain(general(day(2026, 1, 1), day(2028, 12, 31)));
    for deadline in all {
        if matches!(deadline.kind, Kind::ProfitReturn { .. }) {
            wrong.push(format!("лишний срок: {deadline:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Первый год без связи (НК, ст. 254, ч. 1, п. 1): связь с 1 марта по
/// 1 сентября 2026 года, 2027 год — первый без неё, срок — 20 февраля 2027
/// года, суббота, с переносом 22-е, понедельник (по Python). Отметка «подано»
/// в срок — сделано; 23 февраля — поздно; без отметки — неизвестно; после
/// срока строка ещё есть, чтобы отметить или поправить день; год дня без
/// связи и ԱՁ — ничего; день прежнего ответа не читается.
#[test]
fn the_first_year_without_the_link_has_its_application() {
    use crate::model::profile::{Link, Related};
    let mut profile = llc();
    profile.related = Some(Related::Ended(Link {
        since: day(2026, 3, 1),
        until: day(2026, 9, 1),
    }));
    let done = |profile: &ProfileData| {
        between(
            books(Some(profile), &[]),
            day(2027, 1, 10),
            day(2027, 12, 31),
        )
        .into_iter()
        .find(|deadline| deadline.kind == Kind::Application(2027))
        .map(|deadline| (deadline.day, deadline.done))
    };
    let mut wrong = Vec::new();
    for (filed, want) in [
        (None, AfterRelated::Unmarked),
        (
            Some(day(2027, 2, 22)),
            AfterRelated::OnTime(day(2027, 2, 22)),
        ),
        (
            Some(day(2027, 2, 23)),
            AfterRelated::Late {
                filed: day(2027, 2, 23),
                due: day(2027, 2, 22),
            },
        ),
    ] {
        profile.turnover_after_related = filed.map(|day| (2027, day)).into_iter().collect();
        profile.check().expect("годный профиль");
        let on_time = matches!(want, AfterRelated::OnTime(_));
        if after_related(&profile, 2027) != Some(want) {
            wrong.push(format!("{filed:?}: {:?}", after_related(&profile, 2027)));
        }
        // Поданное позже срока — год без налога с оборота: сроков его в списке
        // нет, и годового расчёта на прибыль «не подают» экран не говорит.
        let late = matches!(want, AfterRelated::Late { .. });
        let listed = (!late).then_some((day(2027, 2, 22), on_time));
        let year = annual::year(books(Some(&profile), &[]), 2027);
        if year.no_profit_return() == late {
            wrong.push(format!("{filed:?}: годовой расчёт — {:?}", year.status));
        }
        if done(&profile) != listed {
            wrong.push(format!("{filed:?}: в списке {:?}", done(&profile)));
        }
        let passed = after_related_passed(&profile, day(2027, 2, 23))
            .map(|(year, deadline)| (year, deadline.day, deadline.done));
        if passed != Some((2027, day(2027, 2, 22), on_time)) {
            wrong.push(format!("{filed:?}: после срока {passed:?}"));
        }
    }
    if after_related_passed(&profile, day(2027, 2, 22)).is_some() {
        wrong.push("в сам день срока строка — в списке, а не второй".to_owned());
    }
    // И в январе следующего года, пока закрывают IV квартал, — до его срока,
    // 20 января 2028 года, четверга; потом строки нет.
    let january = |on: u8| after_related_passed(&profile, day(2028, 1, on)).map(|(year, _)| year);
    if (january(20), january(21)) != (Some(2027), None) {
        wrong.push(format!("январь: {:?} {:?}", january(20), january(21)));
    }
    if after_related(&profile, 2028).is_some() || after_related(&llc(), 2027).is_some() {
        wrong.push("заявление у года, который не первый без связи".to_owned());
    }
    profile.related = Some(Related::No);
    if profile.turnover_after_related_in(2027).is_some() {
        wrong.push("день прежнего ответа прочитан".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Месячный расчёт агента (задача 131): за каждый месяц, в котором работник
/// работал хоть день, — до 20-го следующего с переносом. Принят 15.11.2026,
/// уволен 10.02.2027: ноябрь — 20.12.2026, воскресенье, — 21.12; декабрь —
/// 20.01.2027, среда; январь — 20.02.2027, суббота, — 22.02; февраль —
/// 20.03.2027, суббота, — 22.03; марта нет (дни недели — по Python).
/// Срок — с уплатой: под перенесённым — что заплатить надёжнее до дня по
/// закону. Убранный работник сроков не даёт.
#[test]
fn payroll_months_are_due_by_the_20th() {
    use crate::model::payroll::{Employee, EmployeeData, Social};
    use crate::model::text::Line;
    let employee = Employee::create(
        EmployeeData {
            name: Line::new("Արամ").expect("имя"),
            hired: day(2026, 11, 15),
            left: Some(day(2027, 2, 10)),
            social: Some(Social::Graded),
            social_later: Vec::new(),
            insured: None,
            state_pays_from: None,
        },
        Timestamp::from_unix_millis(1_000),
    )
    .expect("работник");
    let got: Vec<(Date, Date, Kind)> = payroll(
        std::slice::from_ref(&employee),
        day(2026, 12, 1),
        day(2027, 12, 31),
    )
    .into_iter()
    .map(|deadline| (deadline.by_law, deadline.day, deadline.kind))
    .collect();
    let payroll_of = |year, month| Kind::Payroll { year, month };
    assert_eq!(
        got,
        vec![
            (day(2026, 12, 20), day(2026, 12, 21), payroll_of(2026, 11)),
            (day(2027, 1, 20), day(2027, 1, 20), payroll_of(2026, 12)),
            (day(2027, 2, 20), day(2027, 2, 22), payroll_of(2027, 1)),
            (day(2027, 3, 20), day(2027, 3, 22), payroll_of(2027, 2)),
        ]
    );
    for lang in Lang::ALL {
        let lines = notes(lang, payroll_of(2026, 11), day(2026, 12, 20), None);
        let want = fill(
            t(lang, Key::DeadlineShiftedPay),
            &[&i18n::date(lang, day(2026, 12, 20))],
        );
        assert_eq!(lines, [want], "{lang:?}");
    }
    assert_eq!(sources(payroll_of(2026, 11)).len(), 3);
    let removed = employee
        .remove(Timestamp::from_unix_millis(2_000))
        .expect("убран");
    assert!(payroll(&[removed], day(2026, 12, 1), day(2027, 12, 31)).is_empty());
}

/// Срок месячного расчёта зовётся официальным названием формы своего месяца
/// (задача 148, этап 5в): по ноябрь 2026 года — «…և դրոշմանիշային
/// վճարների…», с декабря — «…և պարտադիր այլ վճարների…» (приказ N 727-Ն,
/// п. 1, пп. 2; п. 2 — на отношения после 1 декабря 2026 года).
#[test]
fn the_payroll_deadline_is_named_by_the_edition_of_its_month() {
    let mut wrong = Vec::new();
    for lang in Lang::ALL {
        for (year, month, key) in [
            (2026, 1, Key::DeadlinePayroll),
            (2026, 11, Key::DeadlinePayroll),
            (2026, 12, Key::DeadlinePayrollOther),
            (2027, 6, Key::DeadlinePayrollOther),
            // До 2026 года записи формы нет — название формы 2026 года.
            (2025, 12, Key::DeadlinePayroll),
        ] {
            let got = what(lang, Kind::Payroll { year, month });
            let heading = i18n::month_heading(lang, year, month, 0).replace(" г.", "\u{a0}г.");
            let want = fill(t(lang, key), &[&heading]);
            if got != want {
                wrong.push(format!(
                    "{lang:?} {year}-{month}: «{got}», а ждали «{want}»"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_ne!(
        t(Lang::Am, Key::DeadlinePayroll),
        t(Lang::Am, Key::DeadlinePayrollOther)
    );
}

/// Срок месячного расчёта — в общем списке сроков и в напоминании (задача
/// 148, этап 5б), у ИП с работником: принят 1 октября 2026 года — расчёт за
/// октябрь 20 ноября (пятница), в напоминании 15 ноября — через 5 дней; за
/// ноябрь — 20.12.2026, воскресенье, — 21 декабря. Без работников этих сроков
/// нет, а с убранным — тоже.
#[test]
fn payroll_deadlines_are_in_the_list_and_the_reminders() {
    use crate::model::payroll::{Employee, EmployeeData, Social};
    use crate::model::text::Line;
    let profile = citizen();
    let employee = Employee::create(
        EmployeeData {
            name: Line::new("Արամ").expect("имя"),
            hired: day(2026, 10, 1),
            left: None,
            social: Some(Social::Graded),
            social_later: Vec::new(),
            insured: None,
            state_pays_from: None,
        },
        Timestamp::from_unix_millis(1_000),
    )
    .expect("работник");
    let staff = [employee.clone()];
    let with = Books {
        employees: &staff,
        ..books(Some(&profile), &[])
    };
    let payroll_of = |year, month| Kind::Payroll { year, month };
    let listed_payroll = |books: Books<'_>| -> Vec<(Date, Kind)> {
        listed(&between(books, day(2026, 11, 1), day(2026, 12, 31)))
            .into_iter()
            .filter(|(_, kind)| matches!(kind, Kind::Payroll { .. }))
            .collect()
    };
    assert_eq!(
        listed_payroll(with),
        vec![
            (day(2026, 11, 20), payroll_of(2026, 10)),
            (day(2026, 12, 21), payroll_of(2026, 11)),
        ]
    );
    assert!(listed_payroll(books(Some(&profile), &[])).is_empty());
    let removed = [employee
        .remove(Timestamp::from_unix_millis(2_000))
        .expect("убран")];
    assert!(
        listed_payroll(Books {
            employees: &removed,
            ..books(Some(&profile), &[])
        })
        .is_empty()
    );
    let soon: Vec<(Kind, When)> = reminders(with, day(2026, 11, 15))
        .into_iter()
        .map(|reminder| (reminder.deadline.kind, reminder.when))
        .filter(|(kind, _)| matches!(kind, Kind::Payroll { .. }))
        .collect();
    assert_eq!(soon, vec![(payroll_of(2026, 10), When::In(5))]);
    assert_eq!(
        payroll_month(2026, 11).map(|deadline| (deadline.by_law, deadline.day)),
        Some((day(2026, 12, 20), day(2026, 12, 21)))
    );
}

/// Ревью налога 0.0.264: зарплата за март внесена, потом день приёма сдвинули
/// на апрель — срок мартовского расчёта (20.04.2026, понедельник) остаётся;
/// а нечитаемые записи работников список называет (`Gaps::payroll`).
#[test]
fn a_paid_month_keeps_its_deadline_and_unreadable_staff_is_named() {
    use crate::model::payroll::{Employee, EmployeeData, Salary, Social};
    use crate::model::text::Line;
    let at = Timestamp::from_unix_millis;
    let data = EmployeeData {
        name: Line::new("Արամ").expect("имя"),
        hired: day(2026, 3, 10),
        left: None,
        social: Some(Social::Graded),
        social_later: Vec::new(),
        insured: None,
        state_pays_from: None,
    };
    let employee = Employee::create(data.clone(), at(1_000)).expect("работник");
    let march = Salary::set(None, &employee, 2026, 3, 300_000, at(2_000))
        .expect("зарплата")
        .expect("новая");
    let moved = employee
        .edit(
            EmployeeData {
                hired: day(2026, 4, 1),
                ..data
            },
            at(3_000),
        )
        .expect("правка")
        .expect("изменился");
    let profile = citizen();
    let staff = [moved];
    let pay = [march];
    let with = Books {
        employees: &staff,
        salaries: &pay,
        ..books(Some(&profile), &[])
    };
    let listed: Vec<(Date, Kind)> = listed(&between(with, day(2026, 4, 1), day(2026, 5, 31)))
        .into_iter()
        .filter(|(_, kind)| matches!(kind, Kind::Payroll { .. }))
        .collect();
    assert_eq!(
        listed,
        vec![
            (
                day(2026, 4, 20),
                Kind::Payroll {
                    year: 2026,
                    month: 3
                }
            ),
            (
                day(2026, 5, 20),
                Kind::Payroll {
                    year: 2026,
                    month: 4
                }
            ),
        ]
    );
    assert!(!gaps(with, day(2026, 4, 1), day(2026, 5, 31)).payroll);
    let broken = Books {
        payroll_unreadable: 1,
        ..with
    };
    assert!(gaps(broken, day(2026, 4, 1), day(2026, 5, 31)).payroll);
}
