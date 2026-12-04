//! Тесты отметки уплаты. Образец записи выписан человеком, а не записан кодом
//! (Правило 2).

use super::*;

/// Отметка III квартала 2026 года: налог заплачен 18 октября.
const PAID: &str = concat!(
    r#"{"meta":{"id":"5a6b7c8d-9e0f-4a1b-8c2d-3e4f5a6b7c8d","modified":1792300000000,"deleted":null},"#,
    r#""data":{"year":2026,"quarter":3,"day":"2026-10-18"}}"#
);

fn quarter(year: u16, number: u8) -> Quarter {
    Quarter::new(year, number).expect("в тесте — квартал из календаря")
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — день из календаря")
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

/// Образец читается в ожидаемые значения, а его запись — слово в слово
/// образец. Поменялась запись — это новая версия формата (Правило 5).
#[test]
fn data_shape_is_pinned() {
    let paid: Paid = serde_json::from_str(PAID).expect("отметка читается");
    assert_eq!(paid.quarter(), quarter(2026, 3));
    assert_eq!(paid.day(), day(2026, 10, 18));
    assert!(!paid.is_deleted());
    assert_eq!(serde_json::to_string(&paid).ok().as_deref(), Some(PAID));
}

/// Чего команда не пишет, то и не читается: квартала нет в календаре, он
/// раньше правил налога с оборота, день раньше квартала, лишнее поле.
/// Провалы — списком в конце, а не первым (Правило 2).
#[test]
fn data_rejects_what_mark_never_writes() {
    let mut wrong = Vec::new();
    for (what, broken) in [
        (
            "квартал 5",
            PAID.replace(r#""quarter":3"#, r#""quarter":5"#),
        ),
        (
            "квартал 0",
            PAID.replace(r#""quarter":3"#, r#""quarter":0"#),
        ),
        ("первый год", PAID.replace(r#""year":2026"#, r#""year":1"#)),
        (
            "день раньше квартала",
            PAID.replace("2026-10-18", "2026-06-30"),
        ),
        (
            "лишнее поле",
            PAID.replace(r#""day":"#, r#""sum":45000,"day":"#),
        ),
        ("без дня", PAID.replace(r#","day":"2026-10-18""#, "")),
    ] {
        assert_ne!(broken, PAID, "{what}: образец поправлен");
        if serde_json::from_str::<Paid>(&broken).is_ok() {
            wrong.push(what);
        }
    }
    assert!(
        wrong.is_empty(),
        "прочитано то, чего команда не пишет: {wrong:?}"
    );
    // Первый день квартала — годен: заплатить можно и вперёд.
    let first = PAID.replace("2026-10-18", "2026-07-01");
    assert!(serde_json::from_str::<Paid>(&first).is_ok());
}

/// Команда пишет только то, что прочтёт: день не позже сегодня и не раньше
/// квартала, квартал — не раньше правил. Записанное читается обратно.
#[test]
fn marking_checks_the_day_and_the_quarter() {
    let third = quarter(2026, 3);
    let today = day(2026, 10, 20);
    assert_eq!(
        Paid::mark(None, third, day(2026, 10, 21), today, at(1)),
        Err(PaidError::Future)
    );
    assert_eq!(
        Paid::mark(None, third, day(2026, 6, 30), today, at(1)),
        Err(PaidError::Early)
    );
    assert_eq!(
        Paid::mark(None, quarter(2000, 1), day(2000, 1, 5), today, at(1)),
        Err(PaidError::Quarter)
    );
    let paid = Paid::mark(None, third, today, today, at(1))
        .expect("день годен")
        .expect("новая отметка");
    assert_eq!((paid.quarter(), paid.day()), (third, today));
    let written = serde_json::to_string(&paid).expect("пишется");
    assert_eq!(serde_json::from_str::<Paid>(&written).ok(), Some(paid));
}

/// Тот же день — записывать нечего; другой день — правка той же записи,
/// с моментом позже; снятая отметка не правится, а новая — новая запись.
#[test]
fn marking_again_edits_the_live_mark() {
    let third = quarter(2026, 3);
    let today = day(2026, 11, 1);
    let paid = Paid::mark(None, third, day(2026, 10, 18), today, at(10))
        .expect("день годен")
        .expect("новая отметка");
    assert_eq!(
        Paid::mark(Some(&paid), third, day(2026, 10, 18), today, at(20)),
        Ok(None)
    );
    let moved = Paid::mark(Some(&paid), third, day(2026, 10, 19), today, at(20))
        .expect("день годен")
        .expect("день другой");
    assert_eq!(moved.id(), paid.id());
    assert_eq!(moved.day(), day(2026, 10, 19));
    assert!(moved.modified() > paid.modified());
    let removed = moved.unmark(at(30)).expect("отметка была");
    assert!(removed.is_deleted());
    assert_eq!(removed.unmark(at(40)), None, "снятую не снимают второй раз");
    let again = Paid::mark(Some(&removed), third, day(2026, 10, 19), today, at(50))
        .expect("день годен")
        .expect("снятая — не отметка");
    assert_ne!(again.id(), removed.id());
    assert!(!again.is_deleted());
}

/// Отметка квартала — живая, изменённая последней: две с двух устройств,
/// снятая и чужой квартал не путаются.
#[test]
fn the_latest_live_mark_of_the_quarter_wins() {
    let third = quarter(2026, 3);
    let today = day(2026, 11, 1);
    let mark = |on: Quarter, paid_on: Date, now: i64| {
        Paid::mark(None, on, paid_on, today, at(now))
            .expect("день годен")
            .expect("новая")
    };
    let phone = mark(third, day(2026, 10, 18), 100);
    let laptop = mark(third, day(2026, 10, 17), 200);
    let removed = mark(third, day(2026, 10, 16), 300)
        .unmark(at(310))
        .expect("отметка была");
    let fourth = mark(quarter(2026, 4), day(2026, 11, 1), 400);
    let all = [phone, laptop.clone(), removed, fourth];
    assert_eq!(Paid::current(&all, third), Some(&laptop));
    assert_eq!(Paid::current(&all, quarter(2026, 2)), None);
}
