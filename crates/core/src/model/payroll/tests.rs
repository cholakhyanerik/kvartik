//! Тесты работника и зарплаты. Образцы записей выписаны руками, а не собраны
//! кодом (Правило 2).

use super::*;

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn line(text: &str) -> Line {
    Line::new(text).expect("в тесте — годный текст")
}

fn director() -> EmployeeData {
    EmployeeData {
        name: line("Արամ Պետրոսյան"),
        hired: day(2026, 1, 15),
        left: None,
        social: Some(Social::Graded),
    }
}

/// Работник и зарплата в данных — слово в слово образцы шапки модуля.
/// Поменялась запись — это новая версия формата (Правило 5), а не правка
/// образца.
#[test]
fn data_shape_is_pinned() {
    const EMPLOYEE: &str =
        r#"{"name":"Արամ Պետրոսյան","hired":"2026-01-15","left":null,"social":"graded"}"#;
    let employee: EmployeeData = serde_json::from_str(EMPLOYEE).expect("работник читается");
    assert_eq!(employee, director());
    assert_eq!(
        serde_json::to_string(&employee).ok().as_deref(),
        Some(EMPLOYEE)
    );

    const SALARY: &str = r#"{"employee":"7c9e6679-7425-40de-944b-e07fc1f90ae7","year":2026,"month":1,"gross":300000}"#;
    let salary = SALARY.to_owned();
    let data: SalaryData = serde_json::from_str(&salary).expect("зарплата читается");
    assert_eq!((data.year, data.month, data.gross), (2026, 1, 300_000));
    assert_eq!(serde_json::to_string(&data).ok(), Some(salary));
}

/// Чего команда не пишет, то при чтении — порча, а не тихо пропущенное:
/// работник без имени и уволенный раньше приёма, зарплата не больше нуля,
/// сверх предела и за месяц не из календаря.
#[test]
fn what_commands_never_write_is_damage() {
    let damaged = [
        r#"{"name":"","hired":"2026-01-15","left":null,"social":null}"#,
        r#"{"name":"Ա","hired":"2026-01-15","left":"2026-01-14","social":null}"#,
        r#"{"name":"Ա","hired":"2026-01-15","left":null,"social":"half"}"#,
        r#"{"name":"Ա","hired":"2026-01-15","left":null,"social":null,"passport":"AB1"}"#,
    ];
    for text in damaged {
        assert!(
            serde_json::from_str::<EmployeeData>(text).is_err(),
            "прочитан: {text}"
        );
    }
    let id = r#""00000000-0000-4000-8000-000000000001""#;
    let salaries = [
        format!(r#"{{"employee":{id},"year":2026,"month":1,"gross":0}}"#),
        format!(r#"{{"employee":{id},"year":2026,"month":1,"gross":-5}}"#),
        format!(r#"{{"employee":{id},"year":2026,"month":13,"gross":100}}"#),
        format!(r#"{{"employee":{id},"year":2026,"month":1,"gross":1000000000001}}"#),
    ];
    for text in &salaries {
        assert!(
            serde_json::from_str::<SalaryData>(text).is_err(),
            "прочитана: {text}"
        );
    }
    assert!(
        serde_json::from_str::<SalaryData>(&format!(
            r#"{{"employee":{id},"year":2026,"month":1,"gross":1000000000000}}"#
        ))
        .is_ok(),
        "предел — включительно"
    );
}

/// Работник: новый, правка, та же правка — писать нечего, убрать — меткой,
/// второй раз — нечего; без имени и уволенный до приёма — отказ.
#[test]
fn an_employee_is_created_edited_and_removed() {
    let employee = Employee::create(director(), at(1_000)).expect("работник");
    let mut changed = director();
    changed.left = Some(day(2026, 6, 30));
    let edited = employee
        .edit(changed.clone(), at(2_000))
        .expect("правка")
        .expect("изменился");
    assert_eq!(edited.id(), employee.id());
    assert_eq!(edited.data().left, Some(day(2026, 6, 30)));
    assert_eq!(edited.edit(changed, at(3_000)), Ok(None));
    let removed = edited.remove(at(4_000)).expect("убран");
    assert!(removed.is_deleted());
    assert_eq!(removed.remove(at(5_000)), None);
    assert_eq!(
        removed.edit(director(), at(6_000)),
        Err(EmployeeError::Removed),
        "правка убранного — отказ, а не запись, которая так и останется убранной"
    );
    // Вернуть — своей командой: метка снята, данные те же, момент позже
    // убранного; живого вернуть нечего.
    let restored = removed.restore(at(7_000)).expect("возвращён");
    assert!(!restored.is_deleted());
    assert_eq!(restored.id(), employee.id());
    assert_eq!(restored.data(), removed.data());
    assert!(restored.meta().modified() > removed.meta().modified());
    assert_eq!(restored.restore(at(8_000)), None);
    assert!(
        restored
            .edit(director(), at(9_000))
            .is_ok_and(|done| done.is_some()),
        "возвращённого снова можно править"
    );

    let mut nameless = director();
    nameless.name = Line::default();
    assert_eq!(
        Employee::create(nameless, at(1_000)),
        Err(EmployeeError::NoName)
    );
    let mut backwards = director();
    backwards.left = Some(day(2026, 1, 14));
    assert_eq!(
        Employee::create(backwards, at(1_000)),
        Err(EmployeeError::Backwards)
    );
}

/// Работал ли в месяце: принят 15 января — январь да, декабрь нет; уволен
/// 1 июня — июнь да, июль нет.
#[test]
fn employment_is_by_days() {
    let mut data = director();
    data.left = Some(day(2026, 6, 1));
    let cases = [
        (2025, 12, false),
        (2026, 1, true),
        (2026, 6, true),
        (2026, 7, false),
        (2026, 13, false),
    ];
    let mut wrong = Vec::new();
    for (year, month, want) in cases {
        if data.employed_in(year, month) != want {
            wrong.push(format!("{year}-{month}: ждали {want}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Зарплата за месяц: новая, правка той же записи, та же сумма — писать
/// нечего; месяц до приёма, нулевая сумма, убранный работник — отказ;
/// живая — изменённая последней, убранная не считается.
#[test]
fn a_salary_is_set_per_month() {
    let employee = Employee::create(director(), at(1_000)).expect("работник");
    let first = Salary::set(None, &employee, 2026, 1, 300_000, at(2_000))
        .expect("зарплата")
        .expect("новая");
    let changed = Salary::set(Some(&first), &employee, 2026, 1, 350_000, at(3_000))
        .expect("правка")
        .expect("изменилась");
    assert_eq!(changed.id(), first.id());
    assert_eq!(changed.data().gross, 350_000);
    assert_eq!(
        Salary::set(Some(&changed), &employee, 2026, 1, 350_000, at(4_000)),
        Ok(None)
    );
    let mut wrong = Vec::new();
    for (year, month, gross, want) in [
        (2025, 12, 300_000, SalaryError::NotEmployed),
        (2026, 2, 0, SalaryError::NotPositive),
        (2026, 13, 300_000, SalaryError::Month),
    ] {
        let got = Salary::set(None, &employee, year, month, gross, at(5_000));
        if got != Err(want) {
            wrong.push(format!("{year}-{month} {gross}: {got:?}"));
        }
    }
    let removed = employee.remove(at(6_000)).expect("убран");
    let got = Salary::set(None, &removed, 2026, 2, 300_000, at(7_000));
    if got != Err(SalaryError::Removed) {
        wrong.push(format!("убранный: {got:?}"));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");

    let other = Salary::set(None, &employee, 2026, 1, 400_000, at(3_500))
        .expect("вторая")
        .expect("новая");
    let all = [first.clone(), changed.clone(), other.clone()];
    assert_eq!(
        Salary::current(&all, employee.id(), 2026, 1).map(Salary::id),
        Some(other.id()),
        "живая — изменённая последней"
    );
    let gone = other.remove(at(8_000)).expect("убрана");
    let all = [first, changed.clone(), gone];
    assert_eq!(
        Salary::current(&all, employee.id(), 2026, 1).map(Salary::id),
        Some(changed.id()),
        "убранная не считается"
    );
    assert!(Salary::current(&all, employee.id(), 2026, 2).is_none());
}
