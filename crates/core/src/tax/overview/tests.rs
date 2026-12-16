//! Тесты чисел главной. Суммы и проценты посчитаны вручную и выписаны
//! числами, а налог кварталов сверяется с теми же функциями, что у карточки
//! и экрана налога (`turnover::quarter`, снимок закрытого квартала): своего
//! расчёта налога здесь нет, и разойтись с ними — дефект главной (Правило 2:
//! код, записавший себе эталон, проверял бы сам себя).

use super::*;
use crate::i18n::Lang;
use crate::model::activity::ActivityCode;
use crate::model::client::{Client, ClientData};
use crate::model::country::Country;
use crate::model::document::{DocKind, DocumentData, Item, Payment};
use crate::model::ledger::{Flow, Nature, OperationData, Proof};
use crate::model::money::{Currency, ExchangeRate, RateSource};
use crate::model::profile::{Person, ProfileData, Residency};
use crate::model::record::Timestamp;
use crate::model::text::{Line, Lines};
use crate::model::tin::Tin;
use crate::tax::opening::Opening;

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn quarter(year: u16, number: u8) -> Quarter {
    Quarter::new(year, number).expect("в тесте — существующий квартал")
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn line(text: &str) -> Line {
    Line::new(text).expect("в тесте — годный текст")
}

fn drams(drams: i64) -> Lumas {
    Lumas::from_drams(drams).expect("в тесте — сумма в пределах")
}

/// Запись книги: доход или расход `amount` в день `date`, с курсом или без.
/// У расхода — документ продавца и вид: без них записи расхода нет.
fn operation(flow: Flow, date: Date, amount: Money, rate: Option<ExchangeRate>) -> Operation {
    let expense = flow == Flow::Expense;
    Operation::create(
        OperationData {
            flow,
            date,
            paid: None,
            amount,
            rate,
            text: line("Услуга"),
            client: None,
            supplier: Line::default(),
            proof: expense.then_some(Proof::SettlementInvoice),
            nature: expense.then_some(Nature::Ordinary),
            cost: None,
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        at(1_760_000_000_000),
    )
    .expect("в тесте — годная запись")
}

fn amd(drams: i64) -> Money {
    Money::new(drams, Currency::Amd)
}

/// Месяцы — по дню оказания услуги или получения, в драмах с лумами по курсу
/// строки, как итог квартала в книге; строка в валюте без курса не входит,
/// а считается; запись другого года в месяцы года не входит. Числа — вручную:
/// январь 100 000 + 50 000 = 150 000 ֏; февраль — расход 30 000 ֏; март —
/// 100 $ по 388,00 = 38 800 ֏ и 50 $ без курса; декабрь 2025 — 70 000 ֏.
#[test]
fn months_sum_the_book_by_month() {
    let rate = ExchangeRate::new(
        Currency::Usd,
        3_880_000,
        day(2026, 3, 9),
        RateSource::Manual,
    )
    .expect("курс");
    let operations = [
        operation(Flow::Income, day(2026, 1, 15), amd(100_000), None),
        operation(Flow::Income, day(2026, 1, 31), amd(50_000), None),
        operation(Flow::Expense, day(2026, 2, 1), amd(30_000), None),
        operation(
            Flow::Income,
            day(2026, 3, 10),
            Money::new(10_000, Currency::Usd),
            Some(rate),
        ),
        operation(
            Flow::Income,
            day(2026, 3, 11),
            Money::new(5_000, Currency::Usd),
            None,
        ),
        operation(Flow::Income, day(2025, 12, 31), amd(70_000), None),
    ];
    let months = months(&[], &operations, 2026).expect("суммы");
    let mut wrong = Vec::new();
    let expected = [
        (0, drams(150_000), Lumas::ZERO, 0),
        (1, Lumas::ZERO, drams(30_000), 0),
        (2, drams(38_800), Lumas::ZERO, 1),
        (11, Lumas::ZERO, Lumas::ZERO, 0),
    ];
    for (at, income, expense, unrated) in expected {
        let got = months[at];
        if (got.income, got.expense, got.unrated) != (income, expense, unrated) {
            wrong.push(format!("месяц {}: {got:?}", at + 1));
        }
    }
    let december = month(&[], &operations, 2025, 12).expect("сумма");
    if december.income != drams(70_000) {
        wrong.push(format!("декабрь 2025: {december:?}"));
    }
    let span = between(&[], &operations, day(2025, 12, 1), day(2026, 1, 31)).expect("сумма");
    if span.income != drams(220_000) {
        wrong.push(format!("декабрь — январь: {span:?}"));
    }
    if month(&[], &operations, 2026, 13) != Ok(EMPTY) {
        wrong.push("месяца 13 нет, а итог не пуст".to_owned());
    }
    assert!(wrong.is_empty(), "суммы по месяцам: {wrong:#?}");
}

/// Доход года и изменение к прошлому — за тот же срок: идущий год по
/// сегодня против прошлого по тот же день, прошедший — целиком против года до
/// него; 29 февраля — против 28 февраля. Вручную: 2024 год (високосный) —
/// 100 000 ֏ 10 января и 50 000 ֏ 1 марта; 2023 — 80 000 ֏ 15 января
/// и 70 000 ֏ 28 февраля. На 29.02.2024: 100 000 к 150 000 (по 28.02.2023)
/// — −33,3 %. 2023 год целиком против пустого 2022 — нет значения. Первый год
/// книги — 2023.
#[test]
fn a_year_is_compared_over_the_same_days() {
    let operations = [
        operation(Flow::Income, day(2024, 1, 10), amd(100_000), None),
        operation(Flow::Income, day(2024, 3, 1), amd(50_000), None),
        operation(Flow::Income, day(2023, 1, 15), amd(80_000), None),
        operation(Flow::Income, day(2023, 2, 28), amd(70_000), None),
    ];
    let leap = year_income(&[], &operations, 2024, day(2024, 2, 29)).expect("сумма");
    assert_eq!(
        leap,
        YearIncome {
            income: drams(100_000),
            unrated: 0,
            change: Some(Change {
                up: false,
                tenths: 333,
            }),
            until: Some(day(2024, 2, 29)),
        }
    );
    let past = year_income(&[], &operations, 2023, day(2024, 2, 29)).expect("сумма");
    assert_eq!(
        past,
        YearIncome {
            income: drams(150_000),
            unrated: 0,
            change: None,
            until: None,
        }
    );
    let ahead = year_income(&[], &operations, 2025, day(2024, 2, 29)).expect("сумма");
    assert_eq!(ahead.income, Lumas::ZERO);
    assert_eq!(first_year(&[], &operations), Some(2023));
    assert_eq!(first_year(&[], &[]), None);
}

/// Изменение — десятыми процента, половина — от нуля; без прошлого — «нет
/// значения». Вручную: 1 340 000 к 1 210 000 — +10,74 %, то есть 10,7;
/// 3 000 к 3 100 — −3,23 %, 3,2; 2 001 к 2 000 — +0,05 %, половина — 0,1;
/// поровну — 0 и «выросло».
#[test]
fn a_change_is_in_tenths_and_none_without_a_past() {
    let mut wrong = Vec::new();
    for (now, before, expected) in [
        (1_340_000, 1_210_000, Some((true, 107))),
        (3_000, 3_100, Some((false, 32))),
        (2_001, 2_000, Some((true, 1))),
        (5_000, 5_000, Some((true, 0))),
        (5_000, 0, None),
    ] {
        let got = change(drams(now), drams(before)).map(|change| (change.up, change.tenths));
        if got != expected {
            wrong.push(format!("{now} к {before}: {got:?}"));
        }
    }
    if change(drams(1_340_000), drams(1_210_000)).map(Change::hundredths) != Some(1_070) {
        wrong.push("10,7 % — не 1 070 сотых".to_owned());
    }
    assert!(wrong.is_empty(), "изменение: {wrong:#?}");
}

/// Шкала — круглым шагом на четыре деления, наименьшим, что вмещает
/// наибольшее: 1 340 000 — шаг 400 000 (300 000 × 4 = 1 200 000 мало),
/// 1 200 000 — ровно 300 000, 401 — 200 (100 × 4 = 400 мало), ноль — 100.
#[test]
fn the_scale_is_round() {
    let mut wrong = Vec::new();
    for (max, step) in [
        (1_340_000, 400_000),
        (1_200_000, 300_000),
        (12_665_000, 4_000_000),
        (401, 200),
        (1, 100),
        (0, 100),
        (-5, 100),
    ] {
        let got = scale(max);
        if got
            != (Scale {
                step,
                top: step * STEPS,
            })
        {
            wrong.push(format!("{max}: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "шкала: {wrong:#?}");
}

/// Гражданин с кодом услуг, зарегистрированный ИП в день `registered`.
fn citizen(registered: Date) -> ProfileData {
    ProfileData {
        person: Person {
            birth_year: Some(1990),
            pension_joined: None,
            pension_applied: None,
            resident: None,
            residency: Some(Residency::Citizen),
            registered: Some(registered),
            turnover_applied: None,
            stops: Vec::new(),
        },
        activities: vec![ActivityCode::parse("74.10.0").expect("код")],
        ..ProfileData::default()
    }
}

fn books<'a>(
    profile: &'a ProfileData,
    operations: &'a [Operation],
    closings: &'a [Closing],
) -> Books<'a> {
    let documents: &[Document] = &[];
    let openings: &[Opening] = &[];
    Books {
        documents,
        operations,
        profile: Some(profile),
        closings,
        openings,
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    }
}

/// Столбцы налога: закрытый квартал — налог снимка, открытый — расчёт по
/// книге, тот же, что у экрана налога; квартал после сегодняшнего — нет;
/// квартал до регистрации ИП — нет. Итог — сумма столбцов.
#[test]
fn quarters_take_the_snapshot_or_the_book() {
    let profile = citizen(day(2022, 5, 12));
    let operations = [
        operation(Flow::Income, day(2026, 2, 10), amd(1_000_000), None),
        operation(Flow::Income, day(2026, 5, 10), amd(2_000_000), None),
        operation(Flow::Income, day(2026, 8, 5), amd(500_000), None),
    ];
    let open = books(&profile, &operations, &[]);
    let first = turnover::quarter(open, quarter(2026, 1));
    let closing = Closing::close(&first, day(2026, 4, 15), at(1_776_000_000_000))
        .expect("квартал закрывается");
    // После закрытия доход I квартала вырос — столбец всё равно из снимка.
    let later = [
        operation(Flow::Income, day(2026, 2, 10), amd(1_000_000), None),
        operation(Flow::Income, day(2026, 3, 1), amd(900_000), None),
        operation(Flow::Income, day(2026, 5, 10), amd(2_000_000), None),
        operation(Flow::Income, day(2026, 8, 5), amd(500_000), None),
    ];
    let closed = books(&profile, &later, std::slice::from_ref(&closing));
    let second = turnover::quarter(closed, quarter(2026, 2));
    let third = turnover::quarter(closed, quarter(2026, 3));
    assert!(
        first.complete() && first.tax > 0 && second.complete() && third.complete(),
        "в примере налог посчитан не весь"
    );
    let bars = quarters(closed, 2026, day(2026, 8, 20));
    let expected = [
        Some(Bar::Filed(first.tax)),
        Some(Bar::Counted {
            tax: second.tax,
            complete: true,
        }),
        Some(Bar::Counted {
            tax: third.tax,
            complete: true,
        }),
        None,
    ];
    let mut wrong = Vec::new();
    if bars != expected {
        wrong.push(format!("столбцы {bars:?}, а не {expected:?}"));
    }
    let total = year(&bars);
    if total
        != (Year {
            tax: first.tax + second.tax + third.tax,
            complete: true,
            any: true,
        })
    {
        wrong.push(format!("итог года {total:?}"));
    }
    // Зарегистрирован 2 апреля 2026 года: I квартала у него нет.
    let late = citizen(day(2026, 4, 2));
    let bars = quarters(books(&late, &operations, &[]), 2026, day(2026, 8, 20));
    if bars[0].is_some() || bars[1].is_none() {
        wrong.push(format!("квартал до регистрации: {bars:?}"));
    }
    assert!(wrong.is_empty(), "налог по кварталам: {wrong:#?}");
}

/// Итог неполного года — «посчитано не всё»: неполный расчёт и квартал
/// у бухгалтера; без столбцов — пусто.
#[test]
fn a_year_with_gaps_is_not_complete() {
    let bars = [
        Some(Bar::Filed(100)),
        Some(Bar::Counted {
            tax: 50,
            complete: false,
        }),
        Some(Bar::Left),
        None,
    ];
    assert_eq!(
        year(&bars),
        Year {
            tax: 150,
            complete: false,
            any: true,
        }
    );
    assert_eq!(
        year(&[None; 4]),
        Year {
            tax: 0,
            complete: true,
            any: false,
        }
    );
    assert_eq!(Bar::Left.tax(), None);
}

/// Клиент для проб — армянская фирма.
fn client() -> Client {
    let data = ClientData {
        name: line("«Արարատ» ՍՊԸ"),
        country: Some(Country::ARMENIA),
        address: Lines::default(),
        tin: Tin::parse("07654321").ok(),
        tax_id: Line::default(),
        currency: Some(Currency::Amd),
        lang: Some(Lang::Am),
        payment_days: Some(10),
    };
    Client::create(data, at(1_000)).expect("годный клиент")
}

/// Профиль продавца для проб.
fn seller() -> ProfileData {
    let mut data = ProfileData::default();
    data.name.hy = line("ԱՁ Արամ Պետրոսյան");
    data.tin = Tin::parse("00054321").ok();
    data
}

/// Выпущенный счёт на `price` в валюте `currency` со сроком оплаты `due`.
fn invoice(client: &Client, currency: Currency, price: i64, due: Date) -> Document {
    let data = DocumentData {
        kind: DocKind::Invoice,
        client: client.id(),
        lang: Lang::Am,
        currency,
        date: day(2026, 10, 1),
        service_date: day(2026, 10, 1),
        due: Some(due),
        items: vec![Item {
            text: line("Խորհրդատվություն"),
            quantity_e3: 1_000,
            price,
        }],
        basis: None,
        recurring: None,
        rate: None,
        activity: None,
        income_kind: None,
        basis_issue: None,
    };
    Document::create(data, at(2_000))
        .expect("черновик")
        .issue(&[], 0, Some(&seller()), Some(None), client, at(3_000))
        .expect("выпущен")
}

/// Ждут оплаты: просроченный, оплаченный наполовину и в евро — трое, один
/// просрочен; остаток по валютам — драмы 100 000 + (300 000 − 120 000) =
/// 280 000 ֏ и 1 800,00 €; оплаченный целиком не ждёт.
#[test]
fn unpaid_invoices_are_counted_by_currency() {
    let client = client();
    let today = day(2026, 10, 20);
    let late = invoice(&client, Currency::Amd, 100_000, day(2026, 10, 11));
    let partly = invoice(&client, Currency::Amd, 300_000, day(2026, 10, 30))
        .add_payment(
            Payment {
                date: day(2026, 10, 15),
                amount: 120_000,
            },
            at(4_000),
        )
        .expect("оплата");
    let euro = invoice(&client, Currency::Eur, 180_000, day(2026, 11, 1));
    let paid = invoice(&client, Currency::Amd, 50_000, day(2026, 10, 30))
        .add_payment(
            Payment {
                date: day(2026, 10, 16),
                amount: 50_000,
            },
            at(4_000),
        )
        .expect("оплата");
    let got = unpaid(&[euro, paid, partly, late], today);
    assert_eq!(
        got,
        Unpaid {
            count: 3,
            overdue: 1,
            sums: vec![amd(280_000), Money::new(180_000, Currency::Eur)],
        }
    );
    assert_eq!(
        unpaid(&[], today),
        Unpaid {
            count: 0,
            overdue: 0,
            sums: Vec::new(),
        }
    );
}
