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
        Paid::mark(None, &[], third, day(2026, 10, 21), today, at(1)),
        Err(PaidError::Future)
    );
    assert_eq!(
        Paid::mark(None, &[], third, day(2026, 6, 30), today, at(1)),
        Err(PaidError::Early)
    );
    assert_eq!(
        Paid::mark(None, &[], quarter(2000, 1), day(2000, 1, 5), today, at(1)),
        Err(PaidError::Quarter)
    );
    let paid = Paid::mark(None, &[], third, today, today, at(1))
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
    let paid = Paid::mark(None, &[], third, day(2026, 10, 18), today, at(10))
        .expect("день годен")
        .expect("новая отметка");
    assert_eq!(
        Paid::mark(Some(&paid), &[], third, day(2026, 10, 18), today, at(20)),
        Ok(None)
    );
    let moved = Paid::mark(Some(&paid), &[], third, day(2026, 10, 19), today, at(20))
        .expect("день годен")
        .expect("день другой");
    assert_eq!(moved.id(), paid.id());
    assert_eq!(moved.day(), day(2026, 10, 19));
    assert!(moved.modified() > paid.modified());
    let removed = moved.unmark(at(30)).expect("отметка была");
    assert!(removed.is_deleted());
    assert_eq!(removed.unmark(at(40)), None, "снятую не снимают второй раз");
    let again = Paid::mark(Some(&removed), &[], third, day(2026, 10, 19), today, at(50))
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
        Paid::mark(None, &[], on, paid_on, today, at(now))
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

/// Снимок III квартала 2026 года с налогом `tax` ֏ (одна строка «прочей
/// деятельности» с тем же налогом: налог снимка — сумма строк), своим
/// идентификатором (`id` — последний знак) и моментом `moment`: живой
/// закрыт в этот момент, открытый снова (`reopened`) — открыт в него
/// (`RecordMeta::delete` ставит момент изменения и метку одним моментом).
fn closing(id: char, tax: i64, moment: i64, reopened: bool) -> Closing {
    let deleted = if reopened {
        moment.to_string()
    } else {
        "null".to_owned()
    };
    let text = concat!(
        r#"{"meta":{"id":"0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4ID","modified":MOMENT,"deleted":DELETED},"#,
        r#""data":{"year":2026,"quarter":3,"rules":"2026.2","lines":[{"kind":"other","income":1000000,"#,
        r#""rate":"10","gross":100000,"deduction":{"percent":"6","floor_percent":"4.5","attributed":0,"#,
        r#""shared":950000,"direct":0,"expenses":950000,"current":57000,"carry_in":0,"total":57000,"floor":45000,"#,
        r#""carry_out":2000},"tax":TAX}],"tax":TAX}}"#
    )
    .replace("ID", &id.to_string())
    .replace("MOMENT", &moment.to_string())
    .replace("DELETED", &deleted)
    .replace("TAX", &tax.to_string());
    serde_json::from_str(&text).expect("снимок читается")
}

/// Тот же снимок, каким его пишет окно после «Открыть снова» и «Вернуть»
/// (`Writes::update`, `format::fields::stamp`): закрыт в `closed`, метку
/// удаления правили в `moment` — открыт снова (`reopened`) или возвращён.
fn closing_edited(id: char, tax: i64, closed: i64, moment: i64, reopened: bool) -> Closing {
    let plain = serde_json::to_string(&closing(id, tax, moment, reopened)).expect("пишется");
    // Общие поля кончаются перед `,"data"`: моменты полей — последним полем.
    let edits =
        format!(r#","edits":{{"since":{closed},"fields":{{"meta.deleted":{moment}}}}}}},"data""#);
    let text = plain.replacen(r#"},"data""#, &edits, 1);
    let edited: Closing = serde_json::from_str(&text).expect("снимок с моментами читается");
    assert_eq!(edited.closed_at().map(Timestamp::unix_millis), Some(closed));
    edited
}

/// Отметка III квартала днём 06.10.2026 в момент `moment`.
fn marked_at(moment: i64) -> Paid {
    Paid::mark(
        None,
        &[],
        quarter(2026, 3),
        day(2026, 10, 6),
        day(2026, 10, 6),
        at(moment),
    )
    .expect("день годен")
    .expect("новая отметка")
}

/// Задача 149 (решение человека 2026-12-04): закрыт с налогом 45 000 ֏ →
/// уплата отмечена → «Открыть снова» → закрыт снова. С налогом больше
/// отметка не покрывает — «отметьте ещё раз», — с тем же и меньше —
/// покрывает. Отметка после повторного закрытия покрывает; отметка до
/// первого закрытия без «Открыть снова» — тоже, а с ним — нет (дня первого
/// закрытия снимок не хранит, осторожная сторона). Сравнение — со снимком,
/// живым в момент отметки, а не с самым большим из открытых: 45 000 →
/// 60 000 → 50 000 — разницу 5 000 ֏ к отмеченным 45 000 никто не платил.
/// Квартал открыт снова в момент отметки и закрыт после неё — сравнение
/// с последним снимком до неё: заплаченное тогда — его налог. Возвращённый
/// снимок — тот, что был при отметке, и «Открыть снова» с «Вернуть» после
/// отметки его не делают новым: момент закрытия — у чисел снимка (ревью
/// задачи 149). Два устройства: снимок другого, закрытый после отметки
/// с налогом больше, её не получает, а два, закрытых до неё, — сравнение
/// с меньшим (осторожная сторона). Квартал открыт — снимка нет, и отметка
/// покрывает. Отметка до первого закрытия с моментами полей — покрывает:
/// сравнивать не с чем. Провалы — списком в конце.
#[test]
fn a_mark_does_not_cover_a_reclosing_with_a_bigger_tax() {
    let third = quarter(2026, 3);
    let october_6 = day(2026, 10, 6);
    let mark = marked_at(200);
    let first = closing('1', 45_000, 100, false);
    let reopened = closing('1', 45_000, 300, true);
    let mut wrong = Vec::new();
    for (what, closings, mark, expected) in [
        (
            "закрыт → отметка",
            vec![first.clone()],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "закрыт снова с налогом больше",
            vec![reopened.clone(), closing('2', 60_000, 400, false)],
            &mark,
            Payment::Short(october_6),
        ),
        (
            "закрыт снова с тем же налогом",
            vec![reopened.clone(), closing('2', 45_000, 400, false)],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "закрыт снова с налогом меньше",
            vec![reopened.clone(), closing('2', 40_000, 400, false)],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "открыт снова и не закрыт",
            vec![reopened.clone()],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "открыт и закрыт снова до отметки",
            vec![
                closing('1', 45_000, 150, true),
                closing('2', 60_000, 160, false),
            ],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "отметка до первого закрытия",
            vec![first.clone()],
            &marked_at(50),
            Payment::Marked(october_6),
        ),
        (
            "отметка до первого закрытия, потом закрыт снова с налогом больше",
            vec![reopened.clone(), closing('2', 60_000, 400, false)],
            &marked_at(50),
            Payment::Short(october_6),
        ),
        (
            "45 000 → отметка → 60 000 → 50 000",
            vec![
                reopened.clone(),
                closing('2', 60_000, 500, true),
                closing('3', 50_000, 600, false),
            ],
            &mark,
            Payment::Short(october_6),
        ),
        (
            "45 000 → «Открыть снова» → отметка → 60 000",
            vec![
                closing('1', 45_000, 150, true),
                closing('2', 60_000, 400, false),
            ],
            &mark,
            Payment::Short(october_6),
        ),
        (
            "45 000 → «Открыть снова» → отметка → 45 000",
            vec![
                closing('1', 45_000, 150, true),
                closing('2', 45_000, 400, false),
            ],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "45 000 → «Открыть снова» → отметка → «Вернуть» 45 000",
            vec![closing('1', 45_000, 400, false)],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "отметка до первого закрытия, закрыт с любым налогом",
            vec![closing('1', 90_000, 400, false)],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "45 000 → 60 000 → отметка → «Открыть снова» и «Вернуть» 60 000",
            vec![
                closing_edited('1', 45_000, 100, 150, true),
                closing_edited('2', 60_000, 180, 600, false),
            ],
            &mark,
            Payment::Marked(october_6),
        ),
        (
            "два устройства: 45 000 → отметка, другое закрыло впервые 60 000",
            vec![
                closing('1', 45_000, 100, false),
                closing('2', 60_000, 300, false),
            ],
            &mark,
            Payment::Short(october_6),
        ),
        (
            "два устройства закрыли до отметки, 45 000 и 60 000",
            vec![
                closing('1', 45_000, 100, false),
                closing('2', 60_000, 150, false),
            ],
            &mark,
            Payment::Short(october_6),
        ),
        (
            "отметка → 45 000 → «Открыть снова» → 60 000, моменты полей есть",
            vec![
                closing_edited('1', 45_000, 100, 300, true),
                closing('2', 60_000, 400, false),
            ],
            &marked_at(50),
            Payment::Marked(october_6),
        ),
        (
            "45 000 → отметка → 60 000 → «Вернуть» 45 000",
            vec![
                closing('1', 45_000, 700, false),
                closing('2', 60_000, 500, true),
            ],
            &mark,
            Payment::Marked(october_6),
        ),
    ] {
        let got = Payment::of(std::slice::from_ref(mark), &closings, third);
        if got != expected {
            wrong.push(format!("{what}: {got:?}, а не {expected:?}"));
        }
    }
    if Payment::of(&[], &[first], third) != Payment::Unmarked {
        wrong.push("без отметки — не «не отмечена»".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// «Отметьте день ещё раз» (задача 149): отметка, которая не покрывает
/// квартал, закрытый снова с налогом больше, тем же днём правится — момент
/// сдвигается после повторного закрытия, та же запись, — и снова покрывает,
/// даже когда часы этого устройства отстают от закрывшего. Покрывающую тот
/// же день не правит: записывать нечего.
#[test]
fn marking_the_same_day_again_covers_the_reclosing() {
    let third = quarter(2026, 3);
    let october_6 = day(2026, 10, 6);
    let mark = marked_at(200);
    let closings = [
        closing('1', 45_000, 300, true),
        closing('2', 60_000, 400, false),
    ];
    assert_eq!(
        Payment::of(std::slice::from_ref(&mark), &closings, third),
        Payment::Short(october_6)
    );
    let again = Paid::mark(
        Some(&mark),
        &closings,
        third,
        october_6,
        day(2026, 10, 19),
        // Часы этого устройства отстают от закрывшего: «сейчас» — 350,
        // раньше снимка 400. Отметка всё равно ложится позже снимка
        // (Правило 6).
        at(350),
    )
    .expect("день годен")
    .expect("отметка не покрывала — правка");
    assert_eq!(again.id(), mark.id());
    assert_eq!(again.day(), october_6);
    assert!(again.modified() > at(400));
    assert_eq!(
        Payment::of(std::slice::from_ref(&again), &closings, third),
        Payment::Marked(october_6)
    );
    assert_eq!(
        Paid::mark(
            Some(&again),
            &closings,
            third,
            october_6,
            day(2026, 10, 19),
            at(600)
        ),
        Ok(None),
        "покрывающая отметка тем же днём — записывать нечего"
    );
    assert_eq!(Payment::Short(october_6).day(), Some(october_6));
    assert!(!Payment::Short(october_6).covered());
    assert_eq!(Payment::Unmarked.day(), None);
}

/// Квартал, закрытый до выкладки 0.0.239 (`MARKS_SINCE`), — закрыт до
/// отметок уплаты; в её минуту и позже — нет. «Вернуть» после неё — тоже
/// уже не «до»: возвращённый снимок правлен позже.
#[test]
fn closed_before_marks_is_before_the_release_of_marks() {
    let since = MARKS_SINCE.unix_millis();
    assert!(closed_before_marks(&closing('1', 45_000, since - 1, false)));
    assert!(!closed_before_marks(&closing('1', 45_000, since, false)));
    // 2026-12-04 02:10 UTC — минута после выкладки 0.0.239 (CI 47247169581).
    assert_eq!(since, 1_796_350_200_000);
}

/// Единый счёт (задача 163) — ровно тот номер, что называет ՊԵԿ и ставят сами
/// кабинет и приложение банка на снимках руководства уплаты: двенадцать
/// цифр счёта казначейства, и контрольная цифра по правилу ЦБ сходится —
/// опечатка в одной цифре увела бы платёж человека не туда.
#[test]
fn the_unified_account_is_the_treasury_account() {
    use crate::model::bank::BankAccount;
    assert_eq!(UNIFIED_ACCOUNT, "900008000490");
    assert!(
        UNIFIED_ACCOUNT.len() == 12 && UNIFIED_ACCOUNT.bytes().all(|b| b.is_ascii_digit()),
        "{UNIFIED_ACCOUNT}"
    );
    assert!(
        !BankAccount::mistyped(UNIFIED_ACCOUNT, None),
        "контрольная цифра {UNIFIED_ACCOUNT} не сходится"
    );
}

/// Совет платить заранее — «хотя бы за рабочий день до срока и днём, до …»
/// (решение человека 2026-12-11) — с часом кабинета на всех трёх языках,
/// и общий календарь говорит его теми же словами: шаблон без `{}` оставил бы
/// совет без часа, а с лишним — «{}» в словах.
#[test]
fn paying_early_names_the_hour() {
    assert_eq!(PAY_BEFORE, "17:00", "час кабинета сменился — снимок заново");
    let mut wrong = Vec::new();
    for lang in Lang::ALL {
        let words = pay_early(lang);
        if !words.contains(PAY_BEFORE) || words.contains("{}") {
            wrong.push(format!("{lang:?}: «{words}»"));
        }
        let calendar = crate::tax::calendar::public(lang).replace("\r\n ", "");
        // Текст события — по RFC 5545: запятая — с обратной чертой.
        if !calendar.contains(&words.replace(',', "\\,")) {
            wrong.push(format!("{lang:?}: в общем календаре нет совета с часом"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
