//! Тесты шагов закрытия квартала (задача 136). Ожидаемые числа выписаны
//! человеком по описанию данных теста, а не посчитаны кодом (Правило 2).

use super::*;
use crate::i18n::Lang;
use crate::model::activity::ActivityCode;
use crate::model::client::{Client, ClientData};
use crate::model::country::Country;
use crate::model::document::{DocKind, DocumentData, Item, Settlement, SettlementKind};
use crate::model::money::Currency;
use crate::model::profile::ProfileData;
use crate::model::record::Timestamp;
use crate::model::text::{Line, Lines};
use crate::tax::deadlines::Kind;
use crate::tax::paid::Paid;
use crate::tax::turnover::{self, Books};

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn line(text: &str) -> Line {
    Line::new(text).expect("в тесте — годный текст")
}

/// Армянская фирма в валюте `currency`.
fn client(currency: Currency) -> Client {
    let data = ClientData {
        name: line("«Արարատ» ՍՊԸ"),
        country: Some(Country::ARMENIA),
        address: Lines::default(),
        tin: None,
        tax_id: Line::default(),
        currency: Some(currency),
        lang: Some(Lang::Am),
        payment_days: None,
    };
    Client::create(data, at(1_000)).expect("годный клиент")
}

/// Дизайнер (74.10.0) — прочая деятельность.
fn profile() -> ProfileData {
    let mut data = ProfileData::default();
    data.name.hy = line("ԱՁ Արամ Պետրոսյան");
    data.activities = vec![ActivityCode::parse("74.10.0").expect("код")];
    data
}

/// Счёт клиенту `client` на 100 000 в его валюте за услугу дня `service`.
fn invoice(client: &Client, currency: Currency, service: Date) -> DocumentData {
    DocumentData {
        kind: DocKind::Invoice,
        client: client.id(),
        lang: Lang::Am,
        currency,
        date: service,
        service_date: service,
        due: None,
        items: vec![Item {
            text: line("Դիզայն"),
            quantity_e3: 1_000,
            price: 100_000,
        }],
        basis: None,
        recurring: None,
        rate: None,
        activity: None,
        income_kind: None,
        basis_issue: None,
    }
}

fn issue(data: DocumentData, client: &Client, documents: &[Document]) -> Document {
    Document::create(data, at(2_000))
        .expect("годный черновик")
        .issue(
            documents,
            0,
            Some(&profile()),
            Some(None),
            client,
            at(3_000),
        )
        .expect("выпускается")
}

/// Отметить чек ККМ или расчётный документ ՊԵԿ днём `day`.
fn settle(document: &Document, day: Date, kind: SettlementKind) -> Document {
    document
        .set_settlement(
            Settlement {
                day,
                number: Line::default(),
                kind,
            },
            at(4_000),
        )
        .expect("годно")
        .expect("отмечен")
}

/// Налог III квартала 2026 года по документам `documents`.
fn third_quarter(documents: &[Document]) -> QuarterTax {
    let profile = profile();
    let books = Books {
        documents,
        operations: &[],
        profile: Some(&profile),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    turnover::quarter(books, Quarter::new(2026, 3).expect("квартал"))
}

/// Шаг 1 считает документы своего квартала по дню услуги: документы дохода
/// (акт, а не его счёт; аннулированный — нет), черновики (удалённый — нет),
/// документы дохода без отметки (чек ККМ — отметка) и строки в валюте без
/// курса. Документы IV квартала в счёт III не идут.
#[test]
fn paperwork_counts_the_documents_of_its_quarter() {
    let amd = client(Currency::Amd);
    let usd = client(Currency::Usd);
    let mut documents = Vec::new();
    // Отмечен расчётным документом ՊԵԿ.
    let settled = issue(
        invoice(&amd, Currency::Amd, day(2026, 8, 10)),
        &amd,
        &documents,
    );
    documents.push(settle(&settled, day(2026, 8, 10), SettlementKind::System));
    // Отмечен чеком ККМ.
    let receipt = issue(
        invoice(&amd, Currency::Amd, day(2026, 8, 11)),
        &amd,
        &documents,
    );
    documents.push(settle(&receipt, day(2026, 8, 11), SettlementKind::Receipt));
    // Без отметки.
    let bare = issue(
        invoice(&amd, Currency::Amd, day(2026, 9, 15)),
        &amd,
        &documents,
    );
    documents.push(bare);
    // Счёт с актом: документ дохода — акт, без отметки.
    let invoiced = issue(
        invoice(&amd, Currency::Amd, day(2026, 9, 20)),
        &amd,
        &documents,
    );
    documents.push(invoiced.clone());
    let act = issue(
        invoiced.act_data(day(2026, 9, 25)).expect("акт по счёту"),
        &amd,
        &documents,
    );
    documents.push(act);
    // В долларах, без курса и без отметки.
    let dollars = issue(
        invoice(&usd, Currency::Usd, day(2026, 9, 30)),
        &usd,
        &documents,
    );
    documents.push(dollars);
    // Черновик квартала, удалённый черновик и аннулированный счёт.
    let draft = Document::create(invoice(&amd, Currency::Amd, day(2026, 9, 1)), at(2_000))
        .expect("черновик");
    documents.push(draft);
    let gone = Document::create(invoice(&amd, Currency::Amd, day(2026, 9, 2)), at(2_000))
        .expect("черновик");
    documents.push(gone.delete(at(6_000)).expect("черновик").expect("удалён"));
    let annulled = issue(
        invoice(&amd, Currency::Amd, day(2026, 9, 3)),
        &amd,
        &documents,
    )
    .annul(day(2026, 10, 5), at(5_000))
    .expect("выпущен")
    .expect("аннулирован");
    documents.push(annulled);
    // IV квартал: документ без отметки и черновик.
    let later = issue(
        invoice(&amd, Currency::Amd, day(2026, 10, 1)),
        &amd,
        &documents,
    );
    documents.push(later);
    let later_draft = Document::create(invoice(&amd, Currency::Amd, day(2026, 10, 2)), at(2_000))
        .expect("черновик");
    documents.push(later_draft);

    let paperwork = Paperwork::of(&documents, &third_quarter(&documents));
    assert_eq!(
        paperwork,
        Paperwork {
            documents: 5,
            drafts: 1,
            unsettled: 3,
            unrated: 1,
            unreadable: 0,
        }
    );
    assert!(!paperwork.done());
}

/// Всё выпущено и отмечено — шаг сделан; квартал без документов — тоже:
/// доход мог прийти записями книги. Любая одна недоделка шаг не закрывает.
#[test]
fn paperwork_is_done_when_nothing_is_left() {
    let amd = client(Currency::Amd);
    let settled = settle(
        &issue(invoice(&amd, Currency::Amd, day(2026, 8, 10)), &amd, &[]),
        day(2026, 8, 10),
        SettlementKind::System,
    );
    let documents = [settled];
    let done = Paperwork::of(&documents, &third_quarter(&documents));
    assert_eq!(
        done,
        Paperwork {
            documents: 1,
            drafts: 0,
            unsettled: 0,
            unrated: 0,
            unreadable: 0,
        }
    );
    assert!(done.done());
    assert!(Paperwork::of(&[], &third_quarter(&[])).done());
    let mut wrong = Vec::new();
    for left in [
        Paperwork { drafts: 1, ..done },
        Paperwork {
            unsettled: 1,
            ..done
        },
        Paperwork { unrated: 1, ..done },
        Paperwork {
            unreadable: 1,
            ..done
        },
    ] {
        if left.done() {
            wrong.push(format!("{left:?} — сделан"));
        }
    }
    assert!(wrong.is_empty(), "недоделки шага 1: {wrong:#?}");
}

/// Снимок III квартала 2026 года (тот же, что у тестов `tax::closing`):
/// доход 1 000 000 ֏, налог 45 000 ֏, изменён в момент `modified`.
fn closed_at(modified: i64) -> Closing {
    let text = concat!(
        r#"{"meta":{"id":"0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d","modified":MODIFIED,"deleted":null},"#,
        r#""data":{"year":2026,"quarter":3,"rules":"2026.2","lines":[{"kind":"other","income":1000000,"#,
        r#""rate":"10","gross":100000,"deduction":{"percent":"6","floor_percent":"4.5","attributed":0,"#,
        r#""shared":950000,"direct":0,"expenses":950000,"current":57000,"carry_in":0,"total":57000,"floor":45000,"#,
        r#""carry_out":2000},"tax":45000}],"tax":45000}}"#
    )
    .replace("MODIFIED", &modified.to_string());
    serde_json::from_str(&text).expect("снимок читается")
}

/// Моменты вокруг 20 октября 2026 года — последнего дня расчёта
/// III квартала по закону (`turnover_due` файла правил), — в миллисекундах
/// UTC, выписаны вручную: 20.10.2026 00:00 UTC — 1 792 454 400 000.
const OCT_19_NOON: i64 = 1_792_411_200_000;
/// 20.10.2026 09:59:59,999 UTC — 23:59:59,999 того же дня в UTC+14.
const OCT_20_LAST_LATEST: i64 = 1_792_490_399_999;
/// 20.10.2026 10:00 UTC — уже 21 октября в UTC+14.
const OCT_20_TEN_UTC: i64 = 1_792_490_400_000;

/// «Отмечен поданным в срок» — день закрытия не позже дня по закону в самом
/// позднем поясе: в день срока до его полуночи в UTC+14 — да, позже — нет,
/// хотя в Ереване (UTC+4) 10:00 UTC — ещё 14:00 того же дня: осторожная
/// ошибка, а не неправда. Днём позже — нет. Закрыт не позже последнего дня
/// квартала — ошибка часов: закрыть идущий квартал нельзя.
#[test]
fn on_time_is_the_day_by_law_in_the_latest_zone() {
    let by_law = day(2026, 10, 20);
    let mut wrong = Vec::new();
    for (modified, expected) in [
        (OCT_19_NOON, true),
        (OCT_20_LAST_LATEST, true),
        (OCT_20_TEN_UTC, false),
        (OCT_20_TEN_UTC + 86_400_000, false),
        // 30.09.2026 00:00 UTC — последний день самого квартала.
        (1_790_726_400_000, false),
    ] {
        let got = on_time(&closed_at(modified), by_law);
        if got != expected {
            wrong.push(format!("закрыт в {modified}: {got}, а не {expected}"));
        }
    }
    assert!(wrong.is_empty(), "«в срок»: {wrong:#?}");
}

/// Итог — доход и налог снимка, документы — по данным сейчас, «в срок» —
/// по сроку квартала; срока не узнать — не «в срок».
#[test]
fn the_outcome_is_the_snapshot_and_the_deadline_by_law() {
    let quarter = Quarter::new(2026, 3).expect("квартал");
    let deadline = Deadline {
        kind: Kind::Turnover(quarter),
        by_law: day(2026, 10, 20),
        day: day(2026, 10, 20),
        done: true,
        paid: false,
    };
    let paperwork = Paperwork {
        documents: 4,
        ..Paperwork::default()
    };
    let closing = closed_at(OCT_19_NOON);
    assert_eq!(
        Outcome::of(&closing, &paperwork, Some(&deadline), Payment::Unmarked),
        Outcome {
            documents: 4,
            income: 1_000_000,
            tax: 45_000,
            on_time: true,
            paid: None,
            all_on_time: false,
        }
    );
    assert!(!Outcome::of(&closing, &paperwork, None, Payment::Unmarked).on_time);
    assert!(
        !Outcome::of(
            &closed_at(OCT_20_TEN_UTC),
            &paperwork,
            Some(&deadline),
            Payment::Unmarked
        )
        .on_time
    );
    // Срок с переносом позже дня по закону: закрытый между ними — не «в
    // срок», сравнение — с днём по закону (ревью задачи 136). 21.10.2026
    // 12:00 UTC — 1 792 584 000 000.
    let moved = Deadline {
        day: day(2026, 10, 22),
        ..deadline
    };
    assert!(
        !Outcome::of(
            &closed_at(1_792_584_000_000),
            &paperwork,
            Some(&moved),
            Payment::Unmarked
        )
        .on_time
    );
}

/// «Ни один срок не пропущен» (задача 140) — только когда квартал закрыт
/// в срок и уплата отмечена не позже дня по закону: в день срока — да, днём
/// позже — нет, хоть срок с переносом и позже; без отметки — нет; закрыт
/// позже срока — нет, хоть и оплачен вовремя; налога 0 ֏ — платить нечего,
/// и хватает закрытия в срок. День уплаты итог отдаёт всегда, когда он
/// отмечен. Провалы — списком в конце.
#[test]
fn no_deadline_is_missed_only_when_both_marks_are_in_time() {
    let quarter = Quarter::new(2026, 3).expect("квартал");
    let deadline = Deadline {
        kind: Kind::Turnover(quarter),
        by_law: day(2026, 10, 20),
        day: day(2026, 10, 22),
        done: true,
        paid: true,
    };
    let paperwork = Paperwork::default();
    let paid_on = |on: Date| {
        Paid::mark(None, &[], quarter, on, day(2026, 12, 1), at(1))
            .expect("день годен")
            .expect("новая отметка")
    };
    let in_time = paid_on(day(2026, 10, 20));
    let late = paid_on(day(2026, 10, 21));
    let closed = closed_at(OCT_19_NOON);
    let closed_late = closed_at(OCT_20_TEN_UTC);
    let zero = closed_at(OCT_19_NOON);
    let zero: Closing = serde_json::from_str(
        &serde_json::to_string(&zero)
            .expect("пишется")
            .replace(r#""income":1000000"#, r#""income":0"#)
            .replace(r#""gross":100000"#, r#""gross":0"#)
            .replace(r#""shared":950000"#, r#""shared":0"#)
            .replace(r#""expenses":950000"#, r#""expenses":0"#)
            .replace(r#""current":57000"#, r#""current":0"#)
            .replace(r#""total":57000"#, r#""total":0"#)
            .replace(r#""floor":45000"#, r#""floor":0"#)
            .replace(r#""carry_out":2000"#, r#""carry_out":0"#)
            .replace(r#""tax":45000"#, r#""tax":0"#),
    )
    .expect("снимок без налога читается");
    assert_eq!(zero.data().tax, 0);
    let mut wrong = Vec::new();
    for (what, closing, paid, expected) in [
        (
            "в срок и оплачен в день срока",
            &closed,
            Some(&in_time),
            true,
        ),
        ("в срок, оплачен днём позже", &closed, Some(&late), false),
        ("в срок, уплата не отмечена", &closed, None, false),
        (
            "позже срока, оплачен в срок",
            &closed_late,
            Some(&in_time),
            false,
        ),
        ("налога нет", &zero, None, true),
    ] {
        let payment = paid.map_or(Payment::Unmarked, |paid| Payment::Marked(paid.day()));
        let outcome = Outcome::of(closing, &paperwork, Some(&deadline), payment);
        if outcome.all_on_time != expected {
            wrong.push(format!("{what}: {}, а не {expected}", outcome.all_on_time));
        }
        if outcome.paid != paid.map(Paid::day) {
            wrong.push(format!("{what}: день уплаты {:?}", outcome.paid));
        }
    }
    if Outcome::of(&closed, &paperwork, None, Payment::Marked(in_time.day())).all_on_time {
        wrong.push("срока не узнать — а «ни один не пропущен»".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Платить нечего — только у полного расчёта на налоге с оборота с налогом
/// 0 ֏: неполный расчёт — «нет значения», а не ноль (Правило 6).
#[test]
fn nothing_to_pay_is_a_whole_zero() {
    let empty = third_quarter(&[]);
    assert!(empty.complete(), "квартал без доходов посчитан целиком");
    assert_eq!(empty.tax, 0);
    assert!(nothing_to_pay(&empty));
    let mut partial = empty.clone();
    partial.gaps.unrated = 1;
    assert!(!nothing_to_pay(&partial));
}

/// Шаги — у кончившегося квартала на налоге с оборота, за который подают
/// расчёт: идущий квартал ещё не закрыть, квартал до регистрации ИП
/// закрывать нечего, а без срока — за квартал целиком в остановке — расчёт
/// не подают.
#[test]
fn steps_apply_to_an_ended_turnover_quarter() {
    let tax = third_quarter(&[]);
    let deadline = Deadline {
        kind: Kind::Turnover(tax.quarter),
        by_law: day(2026, 10, 20),
        day: day(2026, 10, 20),
        done: false,
        paid: false,
    };
    let mut wrong = Vec::new();
    for (today, expected) in [
        (day(2026, 9, 30), false),
        (day(2026, 10, 1), true),
        (day(2027, 2, 1), true),
    ] {
        if applies(&tax, today, Some(&deadline)) != expected {
            wrong.push(format!("{today:?}: не {expected}"));
        }
    }
    if applies(&tax, day(2026, 10, 1), None) {
        wrong.push("квартал без срока — с шагами".to_owned());
    }
    let mut before = profile();
    before.person.registered = Some(day(2026, 11, 2));
    let books = Books {
        documents: &[],
        operations: &[],
        profile: Some(&before),
        closings: &[],
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    };
    let not_yet = turnover::quarter(books, Quarter::new(2026, 3).expect("квартал"));
    if applies(&not_yet, day(2026, 12, 1), Some(&deadline)) {
        wrong.push("квартал до регистрации ИП — с шагами".to_owned());
    }
    assert!(wrong.is_empty(), "у каких кварталов шаги: {wrong:#?}");
}
