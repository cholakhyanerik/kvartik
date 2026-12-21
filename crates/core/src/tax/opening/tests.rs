//! Тесты переноса с кварталов до программы. Образец записи выписан человеком,
//! а не записан кодом (Правило 2).

use super::*;

/// Перенос на начало III квартала 2026 года: прочая деятельность, 12 000 ֏.
const OPENING: &str = concat!(
    r#"{"meta":{"id":"7c1d2e3f-4a5b-4c6d-8e7f-0a1b2c3d4e5f","modified":1760000000000,"deleted":null},"#,
    r#""data":{"year":2026,"quarter":3,"carry":{"other":12000}}}"#
);

fn quarter(year: u16, number: u8) -> Quarter {
    Quarter::new(year, number).expect("в тесте — существующий квартал")
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn other(amount: i64) -> BTreeMap<IncomeKind, i64> {
    BTreeMap::from([(IncomeKind::Other, amount)])
}

/// Образец читается в ожидаемые значения, а его запись — слово в слово
/// образец. Поменялась запись — это новая версия формата (Правило 5).
#[test]
fn data_shape_is_pinned() {
    let opening: Opening = serde_json::from_str(OPENING).expect("запись читается");
    assert_eq!(opening.quarter(), quarter(2026, 3));
    assert_eq!(opening.carry(), &other(12_000));
    assert_eq!(
        serde_json::to_string(&opening).ok().as_deref(),
        Some(OPENING)
    );
}

/// Запись, которой команда не пишет, — порча: квартал не из календаря или
/// раньше правил налога, сумма не больше нуля, незнакомые поле и строка.
#[test]
fn data_rejects_what_save_never_writes() {
    let cases = [
        OPENING.replace(r#""quarter":3"#, r#""quarter":5"#),
        OPENING.replace(r#""year":2026"#, r#""year":2024"#),
        OPENING.replace(r#""year":2026"#, r#""year":1"#),
        OPENING.replace(r#""other":12000"#, r#""other":0"#),
        OPENING.replace(r#""other":12000"#, r#""other":-1"#),
        OPENING.replace(r#""other":12000"#, r#""barter":12000"#),
        OPENING.replace(r#"}}}"#, r#"},"note":1}}"#),
    ];
    let mut wrong = Vec::new();
    for text in cases {
        assert_ne!(text, OPENING, "образец поправлен");
        if let Ok(opening) = serde_json::from_str::<Opening>(&text) {
            wrong.push(format!("{text} прочитан как {opening:?}"));
        }
    }
    assert!(wrong.is_empty(), "прочитано запретное: {wrong:#?}");
}

/// Переноса не было — запись без сумм, и нули не хранятся: ответ «ничего»
/// отличается от «неизвестно». Что не изменилось, не записывается.
#[test]
fn saving_drops_zeros_and_skips_the_same() {
    let none = Opening::save(None, quarter(2026, 3), other(0), at(1))
        .expect("годно")
        .expect("новая");
    assert!(none.carry().is_empty());
    let saved = Opening::save(None, quarter(2026, 3), other(12_000), at(1))
        .expect("годно")
        .expect("новая");
    assert_eq!(saved.carry(), &other(12_000));
    let same = Opening::save(Some(saved.clone()), quarter(2026, 3), other(12_000), at(2));
    assert_eq!(same, Ok(None));

    let changed = Opening::save(Some(saved.clone()), quarter(2026, 3), other(5_000), at(2))
        .expect("годно")
        .expect("правка");
    assert_eq!((changed.id(), changed.modified()), (saved.id(), at(2)));
    assert_eq!(changed.carry(), &other(5_000));
}

/// Сумма меньше нуля — порча; строка без вычета переноса не знает, а из
/// расчётов до 2025 года он есть только у торговли (ՀՕ-285-Ն, ст. 16, ч. 3).
#[test]
fn saving_checks_the_rule_of_the_quarter() {
    let q = quarter(2026, 3);
    assert_eq!(
        Opening::save(None, q, other(-1), at(1)),
        Err(OpeningError::Negative)
    );
    let high_tech = BTreeMap::from([(IncomeKind::HighTech, 1_000)]);
    assert_eq!(
        Opening::save(None, q, high_tech, at(1)),
        Err(OpeningError::Kind(IncomeKind::HighTech))
    );

    let first = quarter(2025, 1);
    assert_eq!(
        Opening::save(None, first, other(1_000), at(1)),
        Err(OpeningError::Kind(IncomeKind::Other))
    );
    let trade = BTreeMap::from([(IncomeKind::Trade, 1_000)]);
    assert!(Opening::save(None, first, trade.clone(), at(1)).is_ok());
    assert!(Opening::save(None, quarter(2025, 2), other(1_000), at(1)).is_ok());
    assert!(Opening::save(None, quarter(2025, 2), trade, at(1)).is_ok());
}

/// Строки по правилам: на начало 2025 года — только торговля, дальше — все
/// строки с вычетом (НК, ст. 258, ч. 7); до правил налога строк нет.
#[test]
fn the_rule_names_the_kinds() {
    let all = [
        IncomeKind::Trade,
        IncomeKind::Production,
        IncomeKind::Catering,
        IncomeKind::Other,
    ];
    assert_eq!(kinds(quarter(2025, 1)), [IncomeKind::Trade]);
    assert_eq!(kinds(quarter(2025, 2)), all);
    assert_eq!(kinds(quarter(2026, 3)), all);
    assert_eq!(kinds(quarter(2024, 4)), []);
}

/// Запись квартала — его живая, изменённая последней; помеченная не
/// считается, а запись другого квартала — не его.
#[test]
fn the_latest_live_record_of_the_quarter_wins() {
    let q = quarter(2026, 3);
    let older = Opening::save(None, q, other(1_000), at(1))
        .expect("годно")
        .expect("новая");
    let newer = Opening::save(None, q, other(2_000), at(2))
        .expect("годно")
        .expect("новая");
    let elsewhere = Opening::save(None, quarter(2026, 2), other(3_000), at(3))
        .expect("годно")
        .expect("новая");
    let all = [older.clone(), newer.clone(), elsewhere.clone()];
    assert_eq!(Opening::current(&all, q).map(Opening::id), Some(newer.id()));
    assert_eq!(
        Opening::current(&all, quarter(2026, 2)).map(Opening::id),
        Some(elsewhere.id())
    );
    let mut gone = newer.clone();
    gone.meta.delete(at(3));
    let marked = [older.clone(), gone];
    assert_eq!(
        Opening::current(&marked, q).map(Opening::id),
        Some(older.id())
    );
    assert_eq!(Opening::current(&[], q), None);
}

/// Слова у «Закрыть квартал» и под кнопкой файла для формы 286, пока перенос
/// неизвестен (задача 178, вариант (а)): на квартале начала цепочки вписанный
/// в форму x.7 — тот перенос, что просит «Указать перенос», — «укажите его»;
/// позже начала форма открывается на начале цепочки, и слова называют
/// расчёт, из которого брать суммы, — за квартал перед началом (решение
/// агента по ревью налога 0.0.300). Строки выписаны руками, с названием
/// кнопки и кварталом, а не собраны из таблицы строк.
#[test]
fn the_words_before_closing_name_the_return_to_take_from() {
    let (third, fourth) = (quarter(2026, 3), quarter(2026, 4));
    let mut wrong = Vec::new();
    for (lang, on_start, later) in [
        (
            Lang::Ru,
            "Вписали перенос в форму\u{A0}— укажите его и в Kvartik кнопкой «Указать перенос» на экране налога до закрытия квартала: тогда он сохранится в числах закрытого квартала, и следующие кварталы посчитают перенос верно.",
            "Перенос с кварталов до Kvartik укажите и здесь кнопкой «Указать перенос» на экране налога до закрытия квартала: суммы\u{A0}— из расчёта за II\u{A0}квартал 2026, а не за прошлый квартал. Тогда закрытый квартал сохранит перенос, посчитанный от них, а не 0.",
        ),
        (
            Lang::En,
            "Entered the carry-over in the form? Enter it in Kvartik too with the “Enter the carry-over” button on the Tax screen before closing the quarter: then it's kept in the closed quarter's numbers, and the following quarters carry it over correctly.",
            "Enter the carry-over from before Kvartik here too, with the “Enter the carry-over” button on the Tax screen before closing the quarter: the amounts come from the return for Q2\u{A0}2026, not for the previous quarter. Then the closed quarter keeps the carry-over counted from them, not 0.",
        ),
        (
            Lang::Am,
            "Լրացրե՞լ եք փոխանցումը ձևում. նշեք այն նաև Kvartik-ում՝ «Նշել փոխանցումը» կոճակով հարկի էկրանին, մինչև եռամսյակը փակելը։ Այդ դեպքում այն կպահպանվի փակված եռամսյակի թվերում, և հաջորդ եռամսյակները փոխանցումը ճիշտ կհաշվեն։",
            "Kvartik-ից առաջվա եռամսյակներից փոխանցումը նշեք նաև այստեղ՝ «Նշել փոխանցումը» կոճակով հարկի էկրանին, մինչև եռամսյակը փակելը. գումարները վերցրեք հաշվարկից՝ II\u{A0}եռամսյակ 2026, ոչ թե նախորդ եռամսյակի հաշվարկից։ Այդ դեպքում փակված եռամսյակը կպահպանի դրանցից հաշվարկված փոխանցումը, ոչ թե 0։",
        ),
    ] {
        let got = before_closing(lang, third, third);
        if got != on_start {
            wrong.push(format!("{lang:?}, на начале цепочки: {got}"));
        }
        let got = before_closing(lang, fourth, third);
        if got != later {
            wrong.push(format!("{lang:?}, позже начала: {got}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Слова над полями «Указать перенос» (0.0.301, решение человека 2026-12-21):
/// у цепочки от I квартала 2025 года суммы — из расчёта за IV квартал 2024
/// года, поданного по форме до приказа 1430-Ն, и слова — по смыслу, без
/// подписи поля новой формы и без номеров. Со II квартала 2025 года прошлый
/// расчёт — за I квартал 2025, той же формы (`report::same_form_as_before`),
/// и с III — подпись поля, как в 0.0.300. Строки выписаны руками.
#[test]
fn the_form_quotes_the_field_only_after_the_same_form() {
    let mut wrong = Vec::new();
    for (lang, from_first, from_second, from_third) in [
        (
            Lang::Ru,
            "Возьмите сумму переноса вычета на следующие кварталы из расчёта за IV\u{A0}квартал 2024; в форме того времени у этой строки свои номер и название. Переноса не было\u{A0}— оставьте поле пустым и сохраните.",
            "Возьмите суммы из расчёта за I\u{A0}квартал 2025, из поля «Перенос на следующие кварталы». Переноса не было\u{A0}— оставьте поля пустыми и сохраните.",
            "Возьмите суммы из расчёта за II\u{A0}квартал 2025, из поля «Перенос на следующие кварталы». Переноса не было\u{A0}— оставьте поля пустыми и сохраните.",
        ),
        (
            Lang::En,
            "Take the amount of the deduction carried to later quarters from the return for Q4\u{A0}2024; the form of that time has its own number and name for this line. If there was none, leave the field empty and save.",
            "Take the amounts from the return for Q1\u{A0}2025, from the “Carried to later quarters” field. If there was none, leave the fields empty and save.",
            "Take the amounts from the return for Q2\u{A0}2025, from the “Carried to later quarters” field. If there was none, leave the fields empty and save.",
        ),
        (
            Lang::Am,
            "Հաջորդ եռամսյակներ փոխանցվող նվազեցման գումարը վերցրեք հաշվարկից՝ IV\u{A0}եռամսյակ 2024. այն ժամանակվա ձևում այդ տողն ունի իր համարը և անվանումը։ Եթե փոխանցում չի եղել, դաշտը թողեք դատարկ և պահպանեք։",
            "Գումարները վերցրեք հաշվարկից՝ I\u{A0}եռամսյակ 2025, «Հաջորդ եռամսյակներ փոխանցվող գումարը» դաշտից։ Եթե փոխանցում չի եղել, դաշտերը թողեք դատարկ և պահպանեք։",
            "Գումարները վերցրեք հաշվարկից՝ II\u{A0}եռամսյակ 2025, «Հաջորդ եռամսյակներ փոխանցվող գումարը» դաշտից։ Եթե փոխանցում չի եղել, դաշտերը թողեք դատարկ և պահպանեք։",
        ),
    ] {
        for (start, wanted) in [
            (quarter(2025, 1), from_first),
            (quarter(2025, 2), from_second),
            (quarter(2025, 3), from_third),
        ] {
            let got = about(lang, start);
            if got != wanted {
                wrong.push(format!("{lang:?}, цепочка от {start:?}: {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Слова по смыслу (`TaxOpeningAboutEarlier`) — в единственном числе
/// («сумму», «поле», «этой строки»): у квартала, чей прошлый расчёт другой
/// формы, поле одно — торговля (`kinds`). Новая запись `turnover_form` или
/// `turnover_carry`, после которой таких полей станет больше, — красный тест,
/// и слова правятся вместе с ней. И подписей в кавычках и номеров полей в
/// них нет ни на одном языке.
#[test]
fn an_older_form_asks_for_one_line() {
    let mut wrong = Vec::new();
    let mut older = Vec::new();
    let mut at = turnover::first_quarter();
    while let Some(q) = at.filter(|q| q.year() <= 2040) {
        if !report::same_form_as_before(q) && !kinds(q).is_empty() {
            older.push(q);
            if kinds(q).len() != 1 {
                wrong.push(format!("{q:?}: полей {}", kinds(q).len()));
            }
        }
        at = q.next();
    }
    if older.first() != Some(&quarter(2025, 1)) {
        wrong.push(format!("кварталы прежней формы: {older:?}"));
    }
    for lang in Lang::ALL {
        let words = t(lang, Key::TaxOpeningAboutEarlier);
        if words.contains(['«', '»', '“', '”', '"']) || words.contains(".11") {
            wrong.push(format!("{lang:?}: {words}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
