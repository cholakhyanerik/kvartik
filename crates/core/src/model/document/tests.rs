//! Тесты счёта и акта. Образцы записи и ожидаемые числа выписаны человеком,
//! а не записаны кодом: код, записавший себе эталон, проверял бы сам себя
//! (Правило 2).

use super::*;
use crate::model::country::Country;
use crate::model::profile::{LegalForm, Profile, Related};

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn line(text: &str) -> Line {
    Line::new(text).expect("в тесте — годный текст")
}

/// Отметка образца счёта: расчётный документ выписан в системе ՊԵԿ в день
/// оказания услуги (задача 23) — та же строка, что в [`INVOICE`].
const INVOICE_SETTLEMENT: &str = r#""settlement":{"day":"2026-09-30","number":"Ա12345678"},"#;

/// Выпущенный счёт в долларах: две строки — 5 000,00 $ и 12,5 часа по
/// 40,00 $, итого 5 500,00 $, — оплачен двумя платежами, 2 000,00 $
/// и 3 500,00 $; курс для книги — 388,00 ֏ на день оказания услуги;
/// расчётный документ выписан в день оказания услуги.
const INVOICE: &str = concat!(
    r#"{"meta":{"id":"7c9e6679-7425-40de-944b-e07fc1f90ae7","modified":1760000000000,"deleted":null},"#,
    r#""data":{"kind":"invoice","client":"5b0e8f9a-3c2d-4e1f-8a7b-9c6d5e4f3a2b","lang":"en","currency":"USD","#,
    r#""date":"2026-10-01","service_date":"2026-09-30","due":"2026-10-15","#,
    r#""items":[{"text":"Software development services, September 2026","quantity_e3":1000,"price":500000},"#,
    r#"{"text":"Code review","quantity_e3":12500,"price":4000}],"#,
    r#""basis":null,"recurring":null,"#,
    r#""rate":{"currency":"USD","per_unit_e4":3880000,"date":"2026-09-30","source":"manual"},"#,
    r#""activity":"62.01.0","income_kind":null},"#,
    r#""issued":{"number":{"year":2026,"seq":7},"#,
    r#""seller":{"name":{"hy":"ԱՁ Արամ Պետրոսյան","ru":"ИП Арам Петросян","en":"IE Aram Petrosyan"},"#,
    r#""tin":"07654321","registration":"271.1234567","#,
    r#""address":{"hy":"ք. Երևան, Աբովյան 1","ru":"г. Ереван, ул. Абовяна 1","en":"Abovyan St 1, Yerevan"},"#,
    r#""phone":"+374 91 123456","email":"aram@example.com","#,
    r#""accounts":[{"currency":"USD","number":"127027482877","bank":"Ameriabank CJSC","bank_latin":"","swift":"ARMIAM22","#,
    r#""correspondent":"Citibank N.A., New York"}]},"#,
    r#""buyer":{"name":"Beispiel GmbH","country":"DE","address":"Hauptstraße 1\n10115 Berlin","tin":null,"#,
    r#""tax_id":"DE123456789","currency":"EUR","lang":"en","payment_days":14}},"#,
    r#""annulled":null,"signed":null,"#,
    r#""settlement":{"day":"2026-09-30","number":"Ա12345678"},"#,
    r#""payments":[{"date":"2026-10-10","amount":200000,"id":"bc6b0078-aebf-8e17-a8bf-61f927ce3408"},"#,
    r#"{"date":"2026-10-20","amount":350000,"id":"9359080b-8094-8332-8e48-62763883a517"}]}"#
);

/// Черновик акта в драмах по этому счёту — по-армянски, одна строка.
const ACT: &str = concat!(
    r#"{"meta":{"id":"7c9e6679-7425-40de-944b-e07fc1f90ae8","modified":1760000000500,"deleted":null},"#,
    r#""data":{"kind":"act","client":"5b0e8f9a-3c2d-4e1f-8a7b-9c6d5e4f3a2b","lang":"hy","currency":"AMD","#,
    r#""date":"2026-10-13","service_date":"2026-10-13","due":null,"#,
    r#""items":[{"text":"Ծրագրային ապահովման մշակում","quantity_e3":1000,"price":1500000}],"#,
    r#""basis":"7c9e6679-7425-40de-944b-e07fc1f90ae7","recurring":null,"rate":null,"activity":null,"#,
    r#""income_kind":null},"#,
    r#""issued":null,"annulled":null,"signed":null,"settlement":null,"payments":[]}"#
);

/// Образцы читаются в ожидаемые значения, а их запись — слово в слово
/// образцы. Поменялась запись — это новая версия формата (Правило 5), а не
/// правка образца.
#[test]
fn data_shape_is_pinned() {
    let invoice: Document = serde_json::from_str(INVOICE).expect("счёт читается");
    let data = invoice.data();
    assert_eq!(data.kind, DocKind::Invoice);
    assert_eq!(data.lang, Lang::En);
    assert_eq!(data.currency, Currency::Usd);
    assert_eq!(
        (data.date, data.service_date, data.due),
        (day(2026, 10, 1), day(2026, 9, 30), Some(day(2026, 10, 15)))
    );
    assert_eq!(data.items.len(), 2);
    assert_eq!(
        invoice.number().map(|n| n.to_string()).as_deref(),
        Some("2026-007")
    );
    let issued = invoice.issued().expect("выпущен");
    assert_eq!(
        issued.seller().name.get(Lang::En).as_str(),
        "IE Aram Petrosyan"
    );
    assert_eq!(issued.seller().accounts.len(), 1);
    assert_eq!(issued.buyer().name.as_str(), "Beispiel GmbH");
    assert_eq!(issued.buyer().country, Country::from_code("DE"));
    assert_eq!(invoice.total(), Ok(Money::new(550_000, Currency::Usd)));
    assert_eq!(invoice.paid(), Ok(Money::new(550_000, Currency::Usd)));
    // 5 500,00 $ × 388,00 = 2 134 000,00 ֏.
    assert_eq!(invoice.data().total_lumas(), Ok(Lumas::new(213_400_000)));
    assert_eq!(data.activity, ActivityCode::parse("62.01.0").ok());
    assert_eq!(
        invoice.settlement(),
        Some(&Settlement {
            day: day(2026, 9, 30),
            number: line("Ա12345678"),
            kind: SettlementKind::System,
        })
    );
    assert_eq!(invoice.status(day(2026, 10, 30)), Status::Paid);
    assert_eq!(
        serde_json::to_string(&invoice).ok().as_deref(),
        Some(INVOICE)
    );

    let act: Document = serde_json::from_str(ACT).expect("акт читается");
    assert_eq!(act.data().kind, DocKind::Act);
    assert_eq!(act.data().basis, Some(invoice.id()));
    assert_eq!(act.number(), None);
    assert_eq!(act.total(), Ok(Money::new(1_500_000, Currency::Amd)));
    assert_eq!(act.status(day(2026, 10, 13)), Status::Draft);
    assert_eq!(act.data().rate, None);
    assert_eq!(act.data().total_lumas(), Ok(Lumas::new(150_000_000)));
    assert_eq!(act.data().activity, None);
    assert_eq!(act.data().income_kind, None);
    assert_eq!(act.settlement(), None);
    assert_eq!(serde_json::to_string(&act).ok().as_deref(), Some(ACT));
}

/// Логотип выпуска (задача 63): выпуск кладёт в документ, что ему дали, —
/// отпечаток, «без логотипа» или «неизвестно», — а запись хранит все три:
/// отпечаток — строкой идентификатора, «без логотипа» — `null`,
/// неизвестное — без ключа, как у документов прежних версий (образец
/// [`INVOICE`] выпущен до задачи 63). Другое в поле — порча.
#[test]
fn issued_logo_keeps_three_states() {
    let client = client();
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 1)), at(1_000))
        .expect("черновик");
    let print = RecordId::parse("3d5ccb0c-ef4d-8fd8-b247-4faf2038fbbb").expect("отпечаток");
    let mut wrong = Vec::new();
    for (logo, key) in [
        (
            Some(Some(print)),
            Some(r#""logo":"3d5ccb0c-ef4d-8fd8-b247-4faf2038fbbb"}"#),
        ),
        (Some(None), Some(r#""logo":null}"#)),
        (None, None),
    ] {
        let issued = draft
            .issue(&[], 0, Some(&profile()), logo, &client, at(2_000))
            .expect("выпущен");
        let text = serde_json::to_string(&issued).expect("записывается");
        let back = serde_json::from_str::<Document>(&text).ok();
        let written = key.map_or(!text.contains(r#""logo""#), |key| text.contains(key));
        if issued.issued().map(Issued::logo) != Some(logo)
            || back.as_ref() != Some(&issued)
            || !written
        {
            wrong.push(format!("{logo:?}: {text}"));
        }
    }
    assert!(wrong.is_empty(), "логотип выпуска: {wrong:#?}");

    let old: Document = serde_json::from_str(INVOICE).expect("счёт читается");
    assert_eq!(
        old.issued().map(Issued::logo),
        Some(None::<Option<RecordId>>)
    );
    let with = |value: &str| {
        INVOICE.replacen(
            r#""payment_days":14}}"#,
            &format!(r#""payment_days":14}},"logo":{value}}}"#),
            1,
        )
    };
    assert!(serde_json::from_str::<Document>(&with("null")).is_ok());
    for bad in ["5", r#""не идентификатор""#, "[]"] {
        assert!(
            serde_json::from_str::<Document>(&with(bad)).is_err(),
            "принято {bad}"
        );
    }
}

/// Документ версии формата 5 — без поля курса — читается с неизвестным
/// курсом, а пишется уже с полем (Правило 2): данные прошлых версий не
/// теряются.
#[test]
fn documents_without_rate_still_read() {
    let old = INVOICE
        .replacen(
            r#","rate":{"currency":"USD","per_unit_e4":3880000,"date":"2026-09-30","source":"manual"}"#,
            "",
            1,
        )
        .replacen(r#","activity":"62.01.0","income_kind":null"#, "", 1);
    assert!(!old.contains("rate") && !old.contains("activity"), "{old}");
    let invoice: Document = serde_json::from_str(&old).expect("счёт без курса читается");
    assert_eq!(invoice.data().rate, None);
    assert_eq!(invoice.data().total_lumas(), Err(MoneyError::RateUnknown));
    let written = serde_json::to_string(&invoice).expect("записывается");
    assert!(
        written.contains(r#""recurring":null,"rate":null,"activity":null,"income_kind":null}"#),
        "{written}"
    );
}

/// Документ версии формата 7 — без вида деятельности — читается без него
/// и пишется уже с полем (Правило 2).
#[test]
fn documents_without_activity_still_read() {
    let old = INVOICE.replacen(r#","activity":"62.01.0","income_kind":null"#, "", 1);
    assert!(!old.contains("activity"), "{old}");
    let invoice: Document = serde_json::from_str(&old).expect("счёт версии 7 читается");
    assert_eq!(invoice.data().activity, None);
    let written = serde_json::to_string(&invoice).expect("записывается");
    assert!(
        written.contains(r#""source":"manual"},"activity":null,"income_kind":null}"#),
        "{written}"
    );
}

/// Документ версии формата 12 — без строки налога дохода — читается со
/// строкой по коду и пишется уже с полем (Правило 2).
#[test]
fn documents_without_income_kind_still_read() {
    let mut wrong = Vec::new();
    for (name, sample) in [("счёт", INVOICE), ("акт", ACT)] {
        let old = sample.replacen(r#","income_kind":null"#, "", 1);
        if old == sample {
            wrong.push(format!("{name}: образец без поля не получился"));
            continue;
        }
        match serde_json::from_str::<Document>(&old) {
            Ok(document) if document.data().income_kind.is_none() => {
                if serde_json::to_string(&document).ok().as_deref() != Some(sample) {
                    wrong.push(format!("{name}: записан не с полем"));
                }
            }
            other => wrong.push(format!("{name}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "документы без строки налога: {wrong:#?}");
}

/// Строку налога дохода выпущенного документа указывают и правят: в PDF её
/// нет, и текст документа не меняется. Та же строка — нечего писать;
/// у аннулированного и у черновика — нельзя.
#[test]
fn income_kind_is_set_on_an_issued_document() {
    let client = client();
    let invoice = dollar_invoice(&client);
    let kind = Some(IncomeKind::Assets);
    let set = invoice
        .set_income_kind(kind, at(4_000))
        .expect("годен")
        .expect("указана");
    assert_eq!(set.data().income_kind, kind);
    assert_eq!(set.meta().modified(), at(4_000));
    assert_eq!(
        (set.number(), set.issued()),
        (invoice.number(), invoice.issued())
    );
    assert_eq!(set.data().items, invoice.data().items);
    assert_eq!(set.data().activity, invoice.data().activity);
    assert_eq!(set.set_income_kind(kind, at(5_000)), Ok(None));
    let cleared = set
        .set_income_kind(None, at(5_000))
        .expect("годен")
        .expect("убрана");
    assert_eq!(cleared.data().income_kind, None);
    let annulled = set
        .annul(day(2026, 10, 20), at(6_000))
        .expect("годен")
        .expect("аннулирован");
    assert_eq!(
        annulled.set_income_kind(None, at(7_000)),
        Err(DocError::Annulled)
    );
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 1)), at(1_000))
        .expect("черновик");
    assert_eq!(
        draft.set_income_kind(kind, at(2_000)),
        Err(DocError::NotIssued)
    );
}

/// Строку налога у дохода выбирают только из `OF_INCOME`: другую не читает
/// разбор и не ставит команда.
#[test]
fn only_income_rows_are_chosen_at_the_income() {
    let mut wrong = Vec::new();
    for name in ["rent", "assets"] {
        let text = INVOICE.replacen(
            r#""income_kind":null"#,
            &format!(r#""income_kind":"{name}""#),
            1,
        );
        if serde_json::from_str::<Document>(&text).is_err() {
            wrong.push(format!("{name}: не читается"));
        }
    }
    for name in ["high_tech", "other", "catering_other"] {
        let text = INVOICE.replacen(
            r#""income_kind":null"#,
            &format!(r#""income_kind":"{name}""#),
            1,
        );
        if serde_json::from_str::<Document>(&text).is_ok() {
            wrong.push(format!("{name}: прочитано"));
        }
    }
    assert!(wrong.is_empty(), "строка у документа: {wrong:#?}");
    let client = client();
    let invoice = dollar_invoice(&client);
    assert_eq!(
        invoice.set_income_kind(Some(IncomeKind::HighTech), at(4_000)),
        Err(DocError::WrongKind)
    );
}

/// Строку указали у счёта, пока акт лежал черновиком: доход теперь по акту,
/// и выпуск берёт её, иначе она осталась бы у счёта и ни на что не влияла.
/// Своя строка черновика важнее.
#[test]
fn an_act_takes_the_income_kind_of_its_invoice() {
    let client = client();
    let invoice = dollar_invoice(&client);
    let draft = Document::create(invoice.act_data(day(2026, 10, 13)).expect("акт"), at(4_000))
        .expect("черновик");
    assert_eq!(draft.data().income_kind, None);
    let marked = invoice
        .set_income_kind(Some(IncomeKind::Rent), at(5_000))
        .expect("годен")
        .expect("указана");
    let profile = profile();
    let documents = [marked.clone()];
    let act = draft
        .issue(
            &documents,
            0,
            Some(&profile),
            Some(None),
            &client,
            at(6_000),
        )
        .expect("выпущен");
    assert_eq!(act.data().income_kind, Some(IncomeKind::Rent));

    let mut own = invoice.act_data(day(2026, 10, 13)).expect("акт");
    own.income_kind = Some(IncomeKind::Assets);
    let draft = Document::create(own, at(4_000)).expect("черновик");
    let act = draft
        .issue(
            &documents,
            0,
            Some(&profile),
            Some(None),
            &client,
            at(6_000),
        )
        .expect("выпущен");
    assert_eq!(act.data().income_kind, Some(IncomeKind::Assets));
}

/// Акт и повтор счёта — та же услуга: счёт за аренду остаётся арендой и в акте,
/// и в черновике следующего месяца.
#[test]
fn the_act_and_the_repeat_keep_the_income_kind() {
    let client = client();
    let kind = Some(IncomeKind::Rent);
    let invoice = dollar_invoice(&client)
        .set_income_kind(kind, at(4_000))
        .expect("годен")
        .expect("указана");
    let act = invoice.act_data(day(2026, 10, 13)).expect("акт");
    assert_eq!(act.income_kind, kind);
    let next = invoice
        .repeat_data(1, RecordId::random())
        .expect("календарь не кончился");
    assert_eq!(next.income_kind, kind);
}

/// Вид деятельности выпущенного документа указывают и правят: в PDF его
/// нет, и текст документа не меняется. Тот же вид — нечего писать;
/// у аннулированного и у черновика — нельзя.
#[test]
fn activity_is_set_on_an_issued_document() {
    let client = client();
    let invoice = dollar_invoice(&client);
    let code = ActivityCode::parse("74.10.0").ok();
    let set = invoice
        .set_activity(code, at(4_000))
        .expect("годен")
        .expect("указан");
    assert_eq!(set.data().activity, code);
    assert_eq!(set.meta().modified(), at(4_000));
    assert_eq!(
        (set.number(), set.issued()),
        (invoice.number(), invoice.issued())
    );
    assert_eq!(set.data().items, invoice.data().items);
    assert_eq!(set.set_activity(code, at(5_000)), Ok(None));
    let cleared = set
        .set_activity(None, at(5_000))
        .expect("годен")
        .expect("убран");
    assert_eq!(cleared.data().activity, None);
    let annulled = set
        .annul(day(2026, 10, 20), at(6_000))
        .expect("годен")
        .expect("аннулирован");
    assert_eq!(
        annulled.set_activity(None, at(7_000)),
        Err(DocError::Annulled)
    );
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 1)), at(1_000))
        .expect("черновик");
    assert_eq!(
        draft.set_activity(code, at(2_000)),
        Err(DocError::NotIssued)
    );
}

/// Документ версии формата 6 — без поля подписи — читается неподписанным,
/// а пишется уже с полем (Правило 2).
#[test]
fn documents_without_signature_still_read() {
    let mut wrong = Vec::new();
    for (name, sample) in [("счёт", INVOICE), ("акт", ACT)] {
        let old = sample.replacen(r#""signed":null,"#, "", 1);
        if old == sample {
            wrong.push(format!("{name}: образец без поля подписи не получился"));
            continue;
        }
        match serde_json::from_str::<Document>(&old) {
            Ok(document) if document.signed().is_none() => {
                if serde_json::to_string(&document).ok().as_deref() != Some(sample) {
                    wrong.push(format!("{name}: записан не с полем подписи"));
                }
            }
            other => wrong.push(format!("{name}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "документы без подписи: {wrong:#?}");
}

/// Выпущенный акт по образцу счёта: без срока и оплат.
fn issued_act_sample() -> String {
    INVOICE
        .replacen(r#""kind":"invoice""#, r#""kind":"act""#, 1)
        .replacen(r#""due":"2026-10-15""#, r#""due":null"#, 1)
        .replacen(
            concat!(
                r#""payments":[{"date":"2026-10-10","amount":200000,"id":"bc6b0078-aebf-8e17-a8bf-61f927ce3408"},"#,
                r#"{"date":"2026-10-20","amount":350000,"id":"9359080b-8094-8332-8e48-62763883a517"}]"#
            ),
            r#""payments":[]"#,
            1,
        )
}

/// Подпись читается у выпущенного акта — и в день акта, и аннулированного:
/// аннулирование её не снимает.
#[test]
fn signed_acts_read() {
    let act = issued_act_sample();
    let mut wrong = Vec::new();
    for (case, from, to) in [
        (
            "в день акта",
            r#""signed":null"#,
            r#""signed":"2026-10-01""#,
        ),
        (
            "аннулированный",
            r#""annulled":null,"signed":null"#,
            r#""annulled":"2026-10-20","signed":"2026-10-05""#,
        ),
    ] {
        let text = act.replacen(from, to, 1);
        match serde_json::from_str::<Document>(&text) {
            Ok(document) if document.signed().is_some() => {}
            other => wrong.push(format!("{case}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "подписанные акты: {wrong:#?}");
}

/// Испорченное не читается: незнакомое поле, запретное значение, состояние,
/// которого команды не пишут.
#[test]
fn data_rejects_what_commands_never_write() {
    let invoice = |from: &str, to: &str| INVOICE.replacen(from, to, 1);
    let act = |from: &str, to: &str| ACT.replacen(from, to, 1);
    let cases = [
        invoice(r#""recurring":null,"#, r#""recurring":null,"note":"x","#),
        invoice(r#""payments":["#, r#""extra":1,"payments":["#),
        invoice(r#""kind":"invoice""#, r#""kind":"receipt""#),
        invoice(r#""quantity_e3":1000"#, r#""quantity_e3":0"#),
        invoice(r#""quantity_e3":12500"#, r#""quantity_e3":-12500"#),
        invoice(r#""price":4000"#, r#""price":-4000"#),
        invoice(r#""price":4000"#, r#""price":40.5"#),
        invoice(r#""text":"Code review""#, r#""text":"""#),
        act(
            r#""items":[{"text":"Ծրագրային ապահովման մշակում","quantity_e3":1000,"price":1500000}]"#,
            r#""items":[]"#,
        ),
        invoice(r#""due":"2026-10-15""#, r#""due":"2026-09-30""#),
        act(r#""due":null"#, r#""due":"2026-10-20""#),
        invoice(
            r#""basis":null"#,
            r#""basis":"7c9e6679-7425-40de-944b-e07fc1f90ae8""#,
        ),
        act(
            r#""recurring":null"#,
            r#""recurring":"7c9e6679-7425-40de-944b-e07fc1f90ae7""#,
        ),
        invoice(r#""lang":"en""#, r#""lang":"am""#),
        invoice(r#""currency":"USD""#, r#""currency":"RUB""#),
        invoice(
            r#""number":{"year":2026,"seq":7}"#,
            r#""number":{"year":2025,"seq":7}"#,
        ),
        invoice(
            r#""number":{"year":2026,"seq":7}"#,
            r#""number":{"year":2026,"seq":0}"#,
        ),
        invoice(r#""en":"IE Aram Petrosyan""#, r#""en":"""#),
        invoice(r#""deleted":null"#, r#""deleted":1760000000000"#),
        invoice(r#""amount":200000"#, r#""amount":0"#),
        invoice(
            r#""date":"2026-10-20","amount""#,
            r#""date":"2026-10-05","amount""#,
        ),
        invoice(r#""name":"Beispiel GmbH""#, r#""name":"""#),
        act(r#""annulled":null"#, r#""annulled":"2026-10-13""#),
        act(
            r#""payments":[]"#,
            r#""payments":[{"date":"2026-10-13","amount":1}]"#,
        ),
        act(r#","payments":[]"#, ""),
        act(
            r#""rate":null"#,
            r#""rate":{"currency":"USD","per_unit_e4":3880000,"date":"2026-10-13","source":"manual"}"#,
        ),
        invoice(
            r#""currency":"USD","per_unit_e4""#,
            r#""currency":"EUR","per_unit_e4""#,
        ),
        invoice(r#""per_unit_e4":3880000"#, r#""per_unit_e4":0"#),
    ];
    let mut wrong = Vec::new();
    for (index, text) in cases.iter().enumerate() {
        if text == INVOICE || text == ACT {
            wrong.push(format!("случай {index} не изменил образец"));
        } else if serde_json::from_str::<Document>(text).is_ok() {
            wrong.push(format!("случай {index} прочитан"));
        }
    }
    // Выпущенный акт с оплатой — оплата только у счёта.
    let paid_act = INVOICE
        .replacen(r#""kind":"invoice""#, r#""kind":"act""#, 1)
        .replacen(r#""due":"2026-10-15""#, r#""due":null"#, 1);
    if serde_json::from_str::<Document>(&paid_act).is_ok() {
        wrong.push("акт с оплатами прочитан".to_owned());
    }
    // Подпись — только у выпущенного акта и не раньше его даты. Отметка
    // о расчётном документе — только у выпущенного, своих полей и годных
    // значений.
    let act = issued_act_sample();
    let settled = |to: &str| invoice(INVOICE_SETTLEMENT, to);
    for (case, text) in [
        (
            "подписанный счёт",
            invoice(r#""signed":null"#, r#""signed":"2026-10-20""#),
        ),
        (
            "подписанный черновик",
            ACT.replacen(r#""signed":null"#, r#""signed":"2026-10-13""#, 1),
        ),
        (
            "подпись раньше акта",
            act.replacen(r#""signed":null"#, r#""signed":"2026-09-30""#, 1),
        ),
        (
            "черновик с расчётным документом",
            ACT.replacen(
                r#""settlement":null"#,
                r#""settlement":{"day":"2026-10-13","number":""}"#,
                1,
            ),
        ),
        (
            "лишнее поле расчётного документа",
            settled(r#""settlement":{"day":"2026-09-30","number":"Ա12345678","sum":1},"#),
        ),
        (
            "расчётный документ без номера",
            settled(r#""settlement":{"day":"2026-09-30"},"#),
        ),
        (
            "расчётный документ 30 февраля",
            settled(r#""settlement":{"day":"2026-02-30","number":""},"#),
        ),
        (
            "номер с пробелом по краю",
            settled(r#""settlement":{"day":"2026-09-30","number":" Ա1"},"#),
        ),
        (
            "номер с табуляцией",
            settled(r#""settlement":{"day":"2026-09-30","number":"Ա\t1"},"#),
        ),
    ] {
        if serde_json::from_str::<Document>(&text).is_ok() {
            wrong.push(format!("{case} прочитан"));
        }
    }
    assert!(wrong.is_empty(), "прочитано испорченное: {wrong:#?}");
}

/// Сумма строки — цена на количество, до младшей единицы, половина — от
/// нуля. Числа посчитаны человеком.
#[test]
fn item_totals_round_half_away_from_zero() {
    let item = |quantity_e3, price| Item {
        text: line("Услуга"),
        quantity_e3,
        price,
    };
    let cases = [
        // 37,5 часа по 50,00 $ = 1 875,00 $.
        (item(37_500, 5_000), Currency::Usd, Ok(187_500)),
        // 0,333 часа по 100,00 $ = 33,30 $.
        (item(333, 10_000), Currency::Usd, Ok(3_330)),
        // 0,5 по 0,01 $ = 0,005 $ → 0,01 $: половина — от нуля.
        (item(500, 1), Currency::Usd, Ok(1)),
        // 0,4 по 0,01 $ = 0,004 $ → 0,00 $.
        (item(400, 1), Currency::Usd, Ok(0)),
        // 2,5 месяца по 15 000 ֏ = 37 500 ֏.
        (item(2_500, 15_000), Currency::Amd, Ok(37_500)),
        // Не помещается — ошибка, а не перенос через ноль.
        (
            item(2_000, i64::MAX),
            Currency::Amd,
            Err(MoneyError::Overflow),
        ),
    ];
    let mut wrong = Vec::new();
    for (item, currency, expected) in cases {
        let got = item.total(currency).map(Money::minor);
        if got != expected {
            wrong.push(format!("{item:?}: {got:?}, а не {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "сумма строки: {wrong:#?}");
}

/// Клиент для проб: армянская фирма.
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

/// Профиль для проб: имя заполнено по-армянски и по-русски, но не
/// по-английски.
fn profile() -> ProfileData {
    let mut data = ProfileData::default();
    data.name.hy = line("ԱՁ Արամ Պետրոսյան");
    data.name.ru = line("ИП Арам Петросян");
    data.tin = Tin::parse("00054321").ok();
    data
}

/// Данные черновика: одна строка в 100 000 ֏.
fn data(kind: DocKind, client: &Client, date: Date) -> DocumentData {
    DocumentData {
        kind,
        client: client.id(),
        lang: Lang::Am,
        currency: Currency::Amd,
        date,
        service_date: date,
        due: None,
        items: vec![Item {
            text: line("Խորհրդատվություն"),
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

/// Выпустить черновик среди `documents`.
fn issued(kind: DocKind, client: &Client, date: Date, documents: &[Document]) -> Document {
    Document::create(data(kind, client, date), at(2_000))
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

/// Номера растут в своей серии — вид и год, — и номер аннулированного
/// второй раз не выдаётся; черновики номеров не занимают.
#[test]
fn numbers_grow_within_their_series() {
    let client = client();
    let mut documents = Vec::new();
    for _ in 0..2 {
        let next = issued(DocKind::Invoice, &client, day(2026, 10, 1), &documents);
        documents.push(next);
    }
    let numbers: Vec<String> = documents
        .iter()
        .filter_map(Document::number)
        .map(|n| n.to_string())
        .collect();
    assert_eq!(numbers, ["2026-001", "2026-002"]);

    // Второй аннулирован — третий всё равно 003.
    let annulled = documents[1]
        .annul(day(2026, 10, 2), at(4_000))
        .expect("выпущен")
        .expect("аннулирован");
    documents[1] = annulled;
    documents.push(
        Document::create(data(DocKind::Invoice, &client, day(2026, 10, 3)), at(5_000))
            .expect("черновик"),
    );
    assert_eq!(
        Document::next_number(&documents, DocKind::Invoice, 2026)
            .map(|n| n.to_string())
            .as_deref(),
        Some("2026-003")
    );
    // Акты — своя серия, следующий год — своя.
    assert_eq!(
        Document::next_number(&documents, DocKind::Act, 2026)
            .map(|n| n.to_string())
            .as_deref(),
        Some("2026-001")
    );
    let next_year = issued(DocKind::Invoice, &client, day(2027, 1, 2), &documents);
    assert_eq!(
        next_year.number().map(|n| n.to_string()).as_deref(),
        Some("2027-001")
    );
    assert_eq!(
        Document::next_number(&[], DocKind::Invoice, 2026).map(Number::seq),
        Some(1)
    );
}

/// Два устройства выпускали порознь, и слияние их копий оставило оба
/// документа (задача 41): совпавший номер назван один раз — в своей серии,
/// с аннулированным, — а одинаковые номера разных видов и годов, черновики
/// и номера без пары — нет. Следующий номер всё равно не повторит ни один.
#[test]
fn numbers_given_out_on_two_devices_are_named() {
    let client = client();
    let mut here = Vec::new();
    let mut there = Vec::new();
    for _ in 0..2 {
        let next = issued(DocKind::Invoice, &client, day(2026, 10, 1), &here);
        here.push(next);
    }
    let theirs = issued(DocKind::Invoice, &client, day(2026, 10, 5), &there);
    there.push(theirs);
    let theirs = issued(DocKind::Invoice, &client, day(2026, 10, 6), &there);
    there.push(theirs);
    // Акт № 2026-001 рядом со счетами № 2026-001 — другая серия, как и
    // счёт следующего года.
    let act = issued(DocKind::Act, &client, day(2026, 10, 7), &there);
    there.push(act);
    let next_year = issued(DocKind::Invoice, &client, day(2027, 1, 2), &there);
    there.push(next_year);
    // Счёт № 2026-002 одного устройства аннулирован — номер всё равно занят.
    there[1] = there[1]
        .annul(day(2026, 10, 8), at(9_000))
        .expect("выпущен")
        .expect("аннулирован");
    there.push(
        Document::create(data(DocKind::Invoice, &client, day(2026, 10, 9)), at(9_500))
            .expect("черновик"),
    );
    let merged: Vec<Document> = here.iter().chain(&there).cloned().collect();
    let named: Vec<String> = Document::repeated_numbers(&merged)
        .into_iter()
        .map(|(kind, number)| format!("{kind:?} {number}"))
        .collect();
    assert_eq!(named, ["Invoice 2026-001", "Invoice 2026-002"]);
    assert!(
        Document::repeated_numbers(&here).is_empty(),
        "одно устройство повторов не даёт"
    );
    assert_eq!(
        Document::next_number(&merged, DocKind::Invoice, 2026)
            .map(|n| n.to_string())
            .as_deref(),
        Some("2026-003")
    );
}

/// Номер — год и номер не короче трёх цифр.
#[test]
fn number_is_written_with_its_year() {
    let cases = [
        (2026, 1, "2026-001"),
        (2026, 42, "2026-042"),
        (2027, 1_234, "2027-1234"),
    ];
    for (year, seq, expected) in cases {
        assert_eq!(Number { year, seq }.to_string(), expected);
    }
}

/// ՍՊԸ (задача 148, этап 3): выпуск пишет продавцом название с формой на
/// трёх языках и директора на день выпуска, и документ читается обратно тем
/// же. Директор встаёт в данные только у ՍՊԸ: у ԱՁ его ключа нет, и копия —
/// те же байты, что у прежних версий (`data_shape_is_pinned`). Название из
/// одних кавычек — не имя: выпуска нет, а не документ, который не прочитается.
/// Ожидаемые имена выписаны руками.
#[test]
fn an_llc_issues_with_its_form_and_its_director() {
    let client = client();
    let mut llc = ProfileData {
        form: LegalForm::Llc,
        related: Some(Related::No),
        tin: Tin::parse("00054321").ok(),
        ..ProfileData::default()
    };
    llc.name.hy = line("Օրինակ");
    llc.name.ru = line("«Пример»");
    llc.name.en = line("Example");
    llc.director.name.hy = line("Արամ Պետրոսյան");
    llc.director.name.ru = line("Арам Петросян");
    llc.director.position.hy = line("Տնօրեն");
    llc.director.position.ru = line("Директор");
    let draft = Document::create(data(DocKind::Act, &client, day(2026, 10, 1)), at(2_000))
        .expect("черновик");
    let document = draft
        .issue(&[], 0, Some(&llc), Some(None), &client, at(3_000))
        .expect("выпускается");
    let seller = document.issued().expect("выпущен").seller();
    let names = [
        seller.name.get(Lang::Am).as_str(),
        seller.name.get(Lang::Ru).as_str(),
        seller.name.get(Lang::En).as_str(),
    ];
    assert_eq!(
        names,
        [
            "«Օրինակ»\u{a0}ՍՊԸ",
            "ООО\u{a0}«Пример»",
            "“Example”\u{a0}LLC"
        ]
    );
    assert_eq!(seller.director, llc.director);
    let json = serde_json::to_string(&document).expect("в JSON");
    assert!(json.contains(r#""director":{"#), "{json}");
    let back: Document = serde_json::from_str(&json).expect("читается обратно");
    assert_eq!(serde_json::to_string(&back).ok(), Some(json));

    let ie = draft
        .issue(&[], 0, Some(&profile()), Some(None), &client, at(3_000))
        .expect("выпускается");
    let json = serde_json::to_string(&ie).expect("в JSON");
    assert!(!json.contains("director"), "{json}");

    llc.name.hy = line("«»");
    assert_eq!(
        draft
            .issue(&[], 0, Some(&llc), Some(None), &client, at(3_000))
            .err(),
        Some(DocError::NoSellerName)
    );
}

/// Выпуск копирует реквизиты ИП и клиента на этот день, и правка клиента
/// после выпуска документа не меняет.
#[test]
fn issue_copies_both_sides() {
    let client = client();
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 1)), at(2_000))
        .expect("черновик");
    let document = draft
        .issue(&[], 0, Some(&profile()), Some(None), &client, at(3_000))
        .expect("выпускается");
    assert_eq!(document.id(), draft.id());
    assert_eq!(document.meta().modified(), at(3_000));
    let issued = document.issued().expect("выпущен");
    assert_eq!(
        issued.seller().name.get(Lang::Am).as_str(),
        "ԱՁ Արամ Պետրոսյան"
    );
    assert_eq!(issued.seller().tin, Tin::parse("00054321").ok());
    assert_eq!(issued.buyer(), client.data());

    let mut renamed = client.data().clone();
    renamed.name = line("«Արարատ» ԲԲԸ");
    let client = client
        .edit(renamed, at(4_000))
        .expect("годно")
        .expect("правка");
    assert_ne!(document.issued().map(Issued::buyer), Some(client.data()));
}

/// Выпуск отказывает словами: уже выпущен, черновик удалён, клиент не тот
/// или удалён, профиля нет или нет имени на языке документа, записи
/// документов не читаются.
#[test]
fn issue_refuses_what_it_cannot_do_safely() {
    let client = client();
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 1)), at(2_000))
        .expect("черновик");
    let profile = profile();
    let ok = |document: &Document| {
        document.issue(&[], 0, Some(&profile), Some(None), &client, at(3_000))
    };
    let issued = ok(&draft).expect("выпускается");
    assert_eq!(ok(&issued), Err(DocError::Issued));
    let deleted = draft.delete(at(2_500)).expect("черновик").expect("удалён");
    assert_eq!(ok(&deleted), Err(DocError::Deleted));

    let other = Client::create(client.data().clone(), at(1_000)).expect("годный");
    assert_eq!(
        draft.issue(&[], 0, Some(&profile), Some(None), &other, at(3_000)),
        Err(DocError::WrongClient)
    );
    let gone = client.delete(at(1_500)).expect("удаляется");
    assert_eq!(
        draft.issue(&[], 0, Some(&profile), Some(None), &gone, at(3_000)),
        Err(DocError::ClientDeleted)
    );

    assert_eq!(
        draft.issue(&[], 0, None, Some(None), &client, at(3_000)),
        Err(DocError::NoSellerName)
    );
    let mut english = data(DocKind::Invoice, &client, day(2026, 10, 1));
    english.lang = Lang::En;
    let english = Document::create(english, at(2_000)).expect("черновик");
    assert_eq!(
        english.issue(&[], 0, Some(&profile), Some(None), &client, at(3_000)),
        Err(DocError::NoSellerName),
        "имени по-английски в профиле нет"
    );
    assert_eq!(
        draft.issue(&[], 1, Some(&profile), Some(None), &client, at(3_000)),
        Err(DocError::NumbersUnknown)
    );
}

/// Выпущенный документ не правится и не удаляется, а аннулируется;
/// аннулирование возвращается — сразу после ошибки.
#[test]
fn issued_documents_are_annulled_not_edited() {
    let client = client();
    let document = issued(DocKind::Invoice, &client, day(2026, 10, 1), &[]);
    let today = day(2026, 10, 5);
    assert_eq!(document.status(today), Status::Unpaid);
    assert_eq!(
        document.edit(data(DocKind::Invoice, &client, day(2026, 10, 2)), at(4_000)),
        Err(DocError::Issued)
    );
    assert_eq!(document.delete(at(4_000)), Err(DocError::Issued));

    let annulled = document
        .annul(today, at(4_000))
        .expect("выпущен")
        .expect("аннулирован");
    assert_eq!(annulled.annulled(), Some(today));
    assert_eq!(annulled.status(today), Status::Annulled);
    assert_eq!(annulled.number(), document.number(), "номер остаётся");
    assert_eq!(annulled.annul(today, at(5_000)), Ok(None));
    let back = annulled
        .unannul(&[], at(6_000))
        .expect("годно")
        .expect("возвращён");
    assert_eq!(back.status(today), Status::Unpaid);
    assert_eq!(back.unannul(&[], at(7_000)), Ok(None));

    let draft =
        Document::create(data(DocKind::Invoice, &client, today), at(2_000)).expect("черновик");
    assert_eq!(draft.annul(today, at(3_000)), Err(DocError::NotIssued));
}

/// Акт отмечают подписанным клиентом в день подписи и снимают отметку;
/// другой день — поправка; раньше даты акта, у счёта, черновика
/// и аннулированного — нельзя. Аннулирование подпись не снимает,
/// а возвращённый акт снова подписан.
#[test]
fn acts_are_signed_by_the_client() {
    let client = client();
    let date = day(2026, 10, 1);
    let act = issued(DocKind::Act, &client, date, &[]);
    let today = day(2026, 10, 9);
    assert_eq!(act.status(today), Status::Issued);
    assert_eq!(act.signed(), None);

    let signed = act
        .sign(day(2026, 10, 5), at(4_000))
        .expect("годно")
        .expect("подписан");
    assert_eq!(signed.signed(), Some(day(2026, 10, 5)));
    assert_eq!(signed.status(today), Status::Signed);
    assert_eq!(signed.meta().modified(), at(4_000));
    assert_eq!(signed.sign(day(2026, 10, 5), at(5_000)), Ok(None));
    let moved = signed
        .sign(date, at(5_000))
        .expect("годно")
        .expect("поправлен");
    assert_eq!(moved.signed(), Some(date));
    assert_eq!(
        act.sign(day(2026, 9, 30), at(4_000)),
        Err(DocError::SignedBeforeDate)
    );

    let annulled = signed
        .annul(today, at(6_000))
        .expect("выпущен")
        .expect("аннулирован");
    assert_eq!(annulled.status(today), Status::Annulled);
    assert_eq!(
        annulled.signed(),
        Some(day(2026, 10, 5)),
        "аннулирование подпись не снимает"
    );
    assert_eq!(annulled.sign(today, at(7_000)), Err(DocError::Annulled));
    let back = annulled
        .unannul(&[], at(7_000))
        .expect("годно")
        .expect("возвращён");
    assert_eq!(back.status(today), Status::Signed);

    let unsigned = signed.unsign(at(8_000)).expect("отметка снята");
    assert_eq!(unsigned.signed(), None);
    assert_eq!(unsigned.status(today), Status::Issued);
    assert_eq!(unsigned.meta().modified(), at(8_000));
    assert_eq!(unsigned.unsign(at(9_000)), None);

    let invoice = issued(DocKind::Invoice, &client, date, &[]);
    assert_eq!(invoice.sign(today, at(4_000)), Err(DocError::NotAct));
    let draft = Document::create(data(DocKind::Act, &client, date), at(2_000)).expect("черновик");
    assert_eq!(draft.sign(today, at(3_000)), Err(DocError::NotIssued));
}

/// Отметка о расчётном документе в системе ՊԵԿ.
fn settlement(day: Date, number: &str) -> Settlement {
    Settlement {
        day,
        number: line(number),
        kind: SettlementKind::System,
    }
}

/// Расчётный документ отмечают у выпущенного документа — и счёта, и акта —
/// днём и номером, поправляют и снимают; текст документа от этого не
/// меняется. Та же отметка — нечего писать; у аннулированного и черновика —
/// нельзя. Аннулирование отметку не снимает: документ в системе ՊԵԿ
/// остаётся.
#[test]
fn settlement_is_marked_on_an_issued_document() {
    let client = client();
    let date = day(2026, 10, 1);
    let today = day(2026, 10, 9);
    for kind in [DocKind::Invoice, DocKind::Act] {
        let document = issued(kind, &client, date, &[]);
        assert_eq!(document.settlement(), None);
        assert!(
            document.settlement_known(),
            "выпущенный этой версией — не отмечен, а не «неизвестно»"
        );
        let mark = settlement(date, "Ա123456789");
        let marked = document
            .set_settlement(mark.clone(), at(4_000))
            .expect("годно")
            .expect("отмечен");
        assert_eq!(marked.settlement(), Some(&mark));
        assert_eq!(marked.meta().modified(), at(4_000));
        assert_eq!(
            (marked.number(), marked.issued()),
            (document.number(), document.issued())
        );
        assert_eq!(marked.data(), document.data());
        assert_eq!(
            marked.status(today),
            document.status(today),
            "статус не меняется"
        );
        assert_eq!(marked.set_settlement(mark.clone(), at(5_000)), Ok(None));
        let fixed = settlement(day(2026, 10, 2), "");
        let moved = marked
            .set_settlement(fixed.clone(), at(5_000))
            .expect("годно")
            .expect("поправлен");
        assert_eq!(
            moved.settlement(),
            Some(&fixed),
            "номер можно не записывать"
        );

        let annulled = marked
            .annul(today, at(6_000))
            .expect("выпущен")
            .expect("аннулирован");
        assert_eq!(
            annulled.settlement(),
            Some(&mark),
            "аннулирование отметку не снимает"
        );
        assert_eq!(
            annulled.set_settlement(fixed.clone(), at(7_000)),
            Err(DocError::Annulled)
        );
        let back = annulled
            .unannul(&[], at(7_000))
            .expect("годно")
            .expect("возвращён");
        assert_eq!(back.settlement(), Some(&mark));

        let removed = marked.remove_settlement(at(8_000)).expect("отметка снята");
        assert_eq!(removed.settlement(), None);
        assert!(removed.settlement_known(), "снятая отметка — «не отмечен»");
        assert_eq!(removed.meta().modified(), at(8_000));
        assert_eq!(removed.remove_settlement(at(9_000)), None);
    }
    let draft =
        Document::create(data(DocKind::Invoice, &client, date), at(2_000)).expect("черновик");
    assert_eq!(
        draft.set_settlement(settlement(date, "Ա123456789"), at(3_000)),
        Err(DocError::NotIssued)
    );
}

/// Чек ККМ вместо документа в системе ՊԵԿ (задача 76) — та же отметка:
/// документ отмечен, а в данных — `"kind":"receipt"`. У документа в системе
/// ключа вида нет, как у отметок до версии формата 25, и такая отметка —
/// документ в системе; переход между видами — поправка отметки.
#[test]
fn receipt_is_a_settlement_mark() {
    let client = client();
    let date = day(2026, 10, 1);
    let document = issued(DocKind::Invoice, &client, date, &[]);
    let receipt = Settlement {
        day: date,
        number: line("00012345"),
        kind: SettlementKind::Receipt,
    };
    let marked = document
        .set_settlement(receipt.clone(), at(4_000))
        .expect("годно")
        .expect("отмечен");
    assert_eq!(marked.settlement(), Some(&receipt));
    let text = serde_json::to_string(&marked).expect("записывается");
    assert!(
        text.contains(r#""settlement":{"day":"2026-10-01","number":"00012345","kind":"receipt"}"#),
        "{text}"
    );
    let back: Document = serde_json::from_str(&text).expect("читается");
    assert_eq!(back.settlement(), Some(&receipt));

    let system = settlement(date, "00012345");
    let moved = marked
        .set_settlement(system.clone(), at(5_000))
        .expect("годно")
        .expect("поправлен");
    let text = serde_json::to_string(&moved).expect("записывается");
    assert!(
        text.contains(r#""settlement":{"day":"2026-10-01","number":"00012345"}"#),
        "у документа в системе ключа вида нет: {text}"
    );
    let old = text.replacen(
        r#""number":"00012345"}"#,
        r#""number":"00012345","kind":"system"}"#,
        1,
    );
    let read: Document = serde_json::from_str(&old).expect("вид записан явно — тоже читается");
    assert_eq!(read.settlement(), Some(&system));
    let unknown = text.replacen(
        r#""number":"00012345"}"#,
        r#""number":"00012345","kind":"fax"}"#,
        1,
    );
    assert!(
        serde_json::from_str::<Document>(&unknown).is_err(),
        "незнакомый вид — порча"
    );
}

/// Тот же документ, каким его записала версия до 0.0.55: без ключа отметки.
fn from_before(document: &Document) -> Document {
    let text = serde_json::to_string(document).expect("записывается");
    let old = text.replacen(r#""settlement":null,"#, "", 1);
    assert_ne!(old, text, "у документа была пустая отметка");
    serde_json::from_str(&old).expect("документ прежней версии читается")
}

/// Акт по счёту — та же поставка: выпуск акта берёт отметку
/// счёта-основания, какая она есть, — и «неизвестно» у счёта, выпущенного
/// до 0.0.55; акт без основания не отмечен.
#[test]
fn an_act_takes_the_settlement_of_its_invoice() {
    let client = client();
    let invoice = issued(DocKind::Invoice, &client, day(2026, 10, 1), &[]);
    let mark = settlement(day(2026, 10, 1), "Ա123456789");
    let marked = invoice
        .set_settlement(mark.clone(), at(4_000))
        .expect("годно")
        .expect("отмечен");
    let act_of = |invoice: &Document| {
        Document::create(
            invoice.act_data(day(2026, 10, 13)).expect("акт по счёту"),
            at(5_000),
        )
        .expect("черновик акта")
        .issue(
            std::slice::from_ref(invoice),
            0,
            Some(&profile()),
            Some(None),
            &client,
            at(6_000),
        )
        .expect("акт выпущен")
    };
    assert_eq!(act_of(&marked).settlement(), Some(&mark));
    let unmarked = act_of(&invoice);
    assert_eq!(
        (unmarked.settlement(), unmarked.settlement_known()),
        (None, true)
    );
    let old = act_of(&from_before(&invoice));
    assert_eq!((old.settlement(), old.settlement_known()), (None, false));
    let alone = issued(
        DocKind::Act,
        &client,
        day(2026, 10, 13),
        std::slice::from_ref(&marked),
    );
    assert_eq!(
        alone.settlement(),
        None,
        "акт без основания — своя поставка"
    );
    assert!(alone.settlement_known());
}

/// Документ версии формата 9 — без ключа отметки — читается с отметкой
/// «неизвестно», а не «не отмечен»: отмечать было негде (Правило 6). Правка
/// его не теряет — ключа нет и в записи, — а отмеченный и снова снятый
/// становится неотмеченным.
#[test]
fn documents_without_settlement_still_read() {
    let mut wrong = Vec::new();
    for (name, sample, field) in [
        ("счёт", INVOICE, INVOICE_SETTLEMENT),
        ("акт", ACT, r#""settlement":null,"#),
    ] {
        let old = sample.replacen(field, "", 1);
        if old == sample {
            wrong.push(format!("{name}: образец без поля отметки не получился"));
            continue;
        }
        match serde_json::from_str::<Document>(&old) {
            Ok(document) if document.settlement().is_none() && !document.settlement_known() => {
                if serde_json::to_string(&document).ok().as_deref() != Some(old.as_str()) {
                    wrong.push(format!("{name}: записан не тем, чем прочитан"));
                }
            }
            other => wrong.push(format!("{name}: {other:?}")),
        }
    }
    let old: Document =
        serde_json::from_str(&INVOICE.replacen(INVOICE_SETTLEMENT, "", 1)).expect("читается");
    let edited = old
        .remove_payment(old.payments()[0], at(1_760_000_001_000))
        .expect("оплата убрана");
    if edited.settlement_known() {
        wrong.push("правка документа отметила его неотмеченным".to_owned());
    }
    let mark = settlement(day(2026, 9, 30), "Ա12345678");
    let marked = old
        .set_settlement(mark.clone(), at(1_760_000_002_000))
        .expect("годно")
        .expect("отмечен");
    let removed = marked
        .remove_settlement(at(1_760_000_003_000))
        .expect("снята");
    if marked.settlement() != Some(&mark)
        || removed.settlement().is_some()
        || !removed.settlement_known()
    {
        wrong.push(format!(
            "отметка документа прежней версии: {:?} → {:?}",
            marked.settlement(),
            removed.settlement()
        ));
    }
    if old.remove_settlement(at(1_760_000_004_000)).is_some() {
        wrong.push("«неизвестно» снялось как отметка".to_owned());
    }
    assert!(wrong.is_empty(), "документы без отметки: {wrong:#?}");
}

/// Черновик правится, удаляется меткой и восстанавливается.
#[test]
fn drafts_are_edited_deleted_and_restored() {
    let client = client();
    let draft = Document::create(data(DocKind::Act, &client, day(2026, 10, 1)), at(2_000))
        .expect("черновик");
    assert_eq!(draft.edit(draft.data().clone(), at(3_000)), Ok(None));
    let mut changed = draft.data().clone();
    changed.items[0].quantity_e3 = 2_000;
    let edited = draft
        .edit(changed.clone(), at(3_000))
        .expect("годно")
        .expect("правка");
    assert_eq!(edited.data(), &changed);
    assert_eq!(edited.meta().modified(), at(3_000));
    changed.items.clear();
    assert_eq!(edited.edit(changed, at(4_000)), Err(DocError::NoItems));

    let deleted = edited.delete(at(5_000)).expect("черновик").expect("удалён");
    assert!(deleted.is_deleted());
    assert_eq!(deleted.delete(at(6_000)), Ok(None));
    let restored = deleted.restore(at(7_000)).expect("восстановлен");
    assert!(!restored.is_deleted());
    assert_eq!(restored.restore(at(8_000)), None);
}

/// Оплаты: частичная, полная, просрочка, ошибочная — убирается; оплата —
/// только у выпущенного действующего счёта и больше нуля. Счёт —
/// 100 000 ֏, срок оплаты — 11 октября.
#[test]
fn payments_move_the_status() {
    let client = client();
    let mut with_due = data(DocKind::Invoice, &client, day(2026, 10, 1));
    with_due.due = Some(day(2026, 10, 11));
    let invoice = Document::create(with_due, at(2_000))
        .expect("черновик")
        .issue(&[], 0, Some(&profile()), Some(None), &client, at(3_000))
        .expect("выпущен");
    let (before, after) = (day(2026, 10, 11), day(2026, 10, 12));
    assert_eq!(invoice.status(before), Status::Unpaid);
    assert_eq!(invoice.status(after), Status::Overdue);

    let part = Payment {
        date: day(2026, 10, 5),
        amount: 40_000,
    };
    let partly = invoice.add_payment(part, at(4_000)).expect("отмечена");
    assert_eq!(partly.status(before), Status::PartlyPaid);
    assert_eq!(partly.status(after), Status::Overdue);
    // Оплата раньше по дате встаёт раньше.
    let early = Payment {
        date: day(2026, 10, 2),
        amount: 60_000,
    };
    let paid = partly.add_payment(early, at(5_000)).expect("отмечена");
    assert_eq!(paid.payments(), [early, part]);
    assert_eq!(paid.paid(), Ok(Money::new(100_000, Currency::Amd)));
    assert_eq!(paid.status(after), Status::Paid);
    let back = paid.remove_payment(early, at(6_000)).expect("убрана");
    assert_eq!(back.payments(), [part]);
    assert_eq!(back.remove_payment(early, at(7_000)), None);

    let zero = Payment {
        date: day(2026, 10, 5),
        amount: 0,
    };
    assert_eq!(
        invoice.add_payment(zero, at(4_000)),
        Err(DocError::PaymentAmount)
    );
    let annulled = invoice
        .annul(before, at(4_000))
        .expect("выпущен")
        .expect("аннулирован");
    assert_eq!(
        annulled.add_payment(part, at(5_000)),
        Err(DocError::Annulled)
    );
    let draft =
        Document::create(data(DocKind::Invoice, &client, before), at(2_000)).expect("черновик");
    assert_eq!(draft.add_payment(part, at(3_000)), Err(DocError::NotIssued));
    let act = issued(DocKind::Act, &client, before, &[]);
    assert_eq!(act.add_payment(part, at(4_000)), Err(DocError::NotInvoice));
    assert_eq!(act.status(after), Status::Issued);
}

/// Переплата и день поступления из будущего не запрещены, но названы:
/// в полном прогоне 0.0.96 оплаты 40 000 и 20 000 ֏ по счёту на 36 000 ֏
/// закрыли его молча, как и оплата 01.03.2027, отмеченная 10.11.2026. Счёт —
/// 100 000 ֏; числа посчитаны вручную.
#[test]
fn an_overpayment_and_a_day_ahead_are_named() {
    let client = client();
    let invoice = issued(DocKind::Invoice, &client, day(2026, 11, 2), &[]);
    let amd = |minor| Money::new(minor, Currency::Amd);
    let today = Some(day(2026, 11, 10));
    let march = Some(day(2027, 3, 1));
    let over = |minor| Doubts {
        over: Some(amd(minor)),
        ahead: false,
    };
    let ahead = Doubts {
        over: None,
        ahead: true,
    };
    let paid = |document: &Document, date: Date, amount: i64| {
        document
            .add_payment(Payment { date, amount }, at(4_000))
            .expect("переплата не запрещена")
    };
    let part = paid(&invoice, day(2026, 11, 5), 40_000);
    let whole = paid(&part, day(2026, 11, 6), 60_000);
    let twice = paid(&whole, day(2026, 11, 7), 24_000);
    let mut wrong = Vec::new();
    for (name, got, expected) in [
        (
            "весь остаток",
            invoice.doubts(today, Some(100_000), today),
            Doubts::default(),
        ),
        (
            "на 4 000 больше",
            invoice.doubts(today, Some(104_000), today),
            over(4_000),
        ),
        (
            "часть",
            invoice.doubts(today, Some(1), today),
            Doubts::default(),
        ),
        (
            "после части — больше остатка",
            part.doubts(today, Some(100_000), today),
            over(40_000),
        ),
        (
            "оплаченному — любая сумма",
            whole.doubts(today, Some(5_000), today),
            over(5_000),
        ),
        (
            "день из будущего",
            invoice.doubts(march, None, today),
            ahead,
        ),
        (
            "сегодня",
            invoice.doubts(today, None, today),
            Doubts::default(),
        ),
        (
            "часы без даты",
            invoice.doubts(march, None, None),
            Doubts::default(),
        ),
        (
            "пустые поля",
            invoice.doubts(None, None, today),
            Doubts::default(),
        ),
        (
            "оба сразу",
            whole.doubts(march, Some(1), today),
            Doubts {
                over: Some(amd(1)),
                ahead: true,
            },
        ),
    ] {
        if got != expected {
            wrong.push(format!("{name}: {got:?}, а ждали {expected:?}"));
        }
    }
    for (name, document, overpaid, left, status) in [
        ("без оплат", &invoice, 0, 100_000, Status::Unpaid),
        ("часть", &part, 0, 60_000, Status::PartlyPaid),
        ("ровно", &whole, 0, 0, Status::Paid),
        ("с переплатой", &twice, 24_000, 0, Status::Paid),
    ] {
        let got = (
            document.overpaid(),
            document.left(),
            document.status(day(2026, 11, 10)),
        );
        if got != (Ok(amd(overpaid)), Ok(amd(left)), status) {
            wrong.push(format!("{name}: переплата, остаток и статус — {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Акт из счёта: тот же клиент, язык, валюта, строки и дата услуги, дата
/// акта — сегодня, основание — счёт. Из черновика и из аннулированного —
/// нельзя.
#[test]
fn act_from_an_invoice() {
    let client = client();
    let invoice = issued(DocKind::Invoice, &client, day(2026, 10, 1), &[]);
    let today = day(2026, 10, 13);
    let act = invoice.act_data(today).expect("акт");
    assert_eq!(act.kind, DocKind::Act);
    assert_eq!(act.date, today);
    assert_eq!(act.service_date, invoice.data().service_date);
    assert_eq!(act.basis, Some(invoice.id()));
    assert_eq!(
        (act.client, act.lang, act.currency),
        (client.id(), Lang::Am, Currency::Amd)
    );
    assert_eq!(act.items, invoice.data().items);
    // Выпуск основания — отпечаток этого счёта (задача 177).
    assert_eq!(act.basis_issue.map(|print| print.0), invoice.issue_print());
    assert!(act.check().is_ok());

    let draft =
        Document::create(data(DocKind::Invoice, &client, today), at(2_000)).expect("черновик");
    assert_eq!(draft.act_data(today), Err(DocError::NotIssued));
    let annulled = invoice
        .annul(today, at(4_000))
        .expect("выпущен")
        .expect("аннулирован");
    assert_eq!(annulled.act_data(today), Err(DocError::Annulled));
}

/// Выпуск основания акта (задача 177) — в данных 64 шестнадцатеричными
/// цифрами строчными, без ключа у документа без него: байты счёта и акта
/// прежних версий те же (`data_shape_is_pinned`). Другая запись отпечатка
/// и поле не у того документа — порча, а не значение: у счёта выпуска
/// основания нет, у акта — только вместе с основанием.
#[test]
fn the_basis_issue_is_written_and_checked() {
    let client = client();
    let invoice = issued(DocKind::Invoice, &client, day(2026, 10, 1), &[]);
    let act = invoice.act_data(day(2026, 10, 13)).expect("акт");
    let print = act.basis_issue.expect("выпуск основания");
    let text = serde_json::to_string(&act).expect("пишется");
    let hex: String = print.0.iter().map(|byte| format!("{byte:02x}")).collect();
    assert!(
        text.ends_with(&format!(r#","basis_issue":"{hex}"}}"#)),
        "{text}"
    );
    assert_eq!(
        serde_json::from_str::<DocumentData>(&text).ok(),
        Some(act.clone())
    );
    let invoice_text = serde_json::to_string(invoice.data()).expect("пишется");
    assert!(!invoice_text.contains("basis_issue"), "{invoice_text}");
    for spoiled in [
        hex.to_uppercase(),
        hex[..62].to_owned(),
        format!("{hex}00"),
        hex.replacen(&hex[..1], "g", 1),
    ] {
        let bad = text.replace(&hex, &spoiled);
        assert!(
            serde_json::from_str::<DocumentData>(&bad).is_err(),
            "принят отпечаток {spoiled}"
        );
    }
    let mut on_invoice = invoice.data().clone();
    on_invoice.basis_issue = Some(print);
    assert_eq!(on_invoice.check(), Err(DocError::WrongKind));
    let mut without_basis = act.clone();
    without_basis.basis = None;
    assert_eq!(without_basis.check(), Err(DocError::WrongKind));
    without_basis.basis_issue = None;
    assert_eq!(without_basis.check(), Ok(()));
}

/// Акт, который помнит свой выпуск (задача 177), выпускается к нему, даже
/// если форма открыта до того, как выпуск лёг развилкой, а под черновиком
/// теперь другой (ревью reviewer-data 0.0.294, находка 2в): слияние относит
/// акты, которые уже есть, а этот появляется после него. Отпечаток такого
/// акта не берёт основания — перенос не делает его другим выпуском, — а у
/// акта без записи о выпуске берёт, как до 0.0.294 (находка 1). Лежит ли
/// акт на своём выпуске, знает `basis_known`: на нём карточке не о чем
/// предупреждать.
#[test]
fn a_printed_act_goes_to_its_issue() {
    let client = client();
    let invoice = issued(DocKind::Invoice, &client, day(2026, 10, 1), &[]);
    let draft = Document::create(invoice.act_data(day(2026, 10, 13)).expect("акт"), at(5_000))
        .expect("черновик акта");
    // Под черновиком счёта — выпуск другого устройства, а этот — развилкой.
    let mut other = invoice.clone();
    other.data.items[0].price += 1;
    let fork = invoice.forked(invoice.id()).expect("развилка");
    let issue = |documents: &[Document]| {
        draft
            .issue(
                documents,
                0,
                Some(&profile()),
                Some(None),
                &client,
                at(6_000),
            )
            .expect("выпускается")
    };
    let both = [other.clone(), fork.clone()];
    let act = issue(&both);
    assert_eq!(act.data().basis, Some(fork.id()), "акт не у своего выпуска");
    assert!(act.basis_known(&both));
    // Развилки здесь ещё нет — акт под черновиком, и карточка предупреждает.
    let alone = [other.clone()];
    let waiting = issue(&alone);
    assert_eq!(waiting.data().basis, Some(invoice.id()));
    assert!(!waiting.basis_known(&alone));
    assert!(waiting.basis_known(std::slice::from_ref(&invoice)));
    // Отпечаток — без основания у акта с выпуском и с ним у прежнего.
    assert_eq!(act.issue_print(), waiting.issue_print());
    let mut old = waiting.clone();
    old.data.basis_issue = None;
    let mut old_moved = old.clone();
    old_moved.data.basis = Some(fork.id());
    assert_ne!(old.issue_print(), old_moved.issue_print());
    assert!(
        !old.basis_known(std::slice::from_ref(&invoice)),
        "у прежнего акта выпуск неизвестен"
    );
}

/// Акты-этапы (задача 84): по счёту выпускаются акты на его части, пока
/// вместе они не больше счёта. Счёт — 3 месяца по 100 000 ֏ = 300 000 ֏, акт
/// на месяц — 100 000 ֏. Аннулированный акт места не занимает, а вернуть его
/// можно, только пока место за ним; акт в другой валюте не выпускается,
/// а сколько выпущено — сумма действующих актов.
#[test]
fn staged_acts_stay_within_their_invoice() {
    let client = client();
    let october = day(2026, 10, 1);
    let mut three = data(DocKind::Invoice, &client, october);
    three.items[0].quantity_e3 = 3_000;
    let invoice = Document::create(three, at(2_000))
        .expect("черновик")
        .issue(&[], 0, Some(&profile()), Some(None), &client, at(3_000))
        .expect("выпускается");
    let mut documents = vec![invoice.clone()];
    // Акт на `months` месяцев по этому счёту, выпущенный среди `documents`.
    let act = |months: i64, documents: &[Document]| {
        let mut data = invoice.act_data(day(2026, 10, 31)).expect("акт по счёту");
        data.items[0].quantity_e3 = months * 1_000;
        Document::create(data, at(4_000))
            .expect("черновик акта")
            .issue(
                documents,
                0,
                Some(&profile()),
                Some(None),
                &client,
                at(5_000),
            )
    };
    let first = act(1, &documents).expect("первый этап");
    documents.push(first.clone());
    documents.push(act(1, &documents).expect("второй этап"));
    assert_eq!(
        invoice.acted(&documents),
        Ok(Money::new(200_000, Currency::Amd))
    );
    assert_eq!(invoice.acts(&documents).count(), 2);
    assert_eq!(
        act(2, &documents).err(),
        Some(DocError::ActsOverInvoice),
        "два месяца при остатке в один"
    );
    documents.push(act(1, &documents).expect("последний этап — ровно остаток"));
    assert_eq!(
        act(1, &documents).err(),
        Some(DocError::ActsOverInvoice),
        "счёт закрыт актами целиком"
    );

    let annulled = first
        .annul(day(2026, 11, 2), at(6_000))
        .expect("выпущен")
        .expect("аннулирован");
    documents[1] = annulled.clone();
    assert_eq!(
        invoice.acted(&documents),
        Ok(Money::new(200_000, Currency::Amd)),
        "аннулированный не в счёт"
    );
    let instead = act(1, &documents).expect("на место аннулированного");
    assert!(
        annulled
            .unannul(&documents, at(7_000))
            .is_ok_and(|back| back.is_some()),
        "место свободно — вернуть можно"
    );
    documents.push(instead);
    assert_eq!(
        annulled.unannul(&documents, at(7_000)).err(),
        Some(DocError::ReturnOverInvoice),
        "на его место выпустили другой — вернуть нельзя"
    );

    let mut dollars = invoice.act_data(day(2026, 10, 31)).expect("акт по счёту");
    dollars.currency = Currency::Usd;
    dollars.items[0].quantity_e3 = 1;
    let draft = Document::create(dollars, at(4_000)).expect("черновик");
    assert_eq!(
        draft
            .issue(
                &documents,
                0,
                Some(&profile()),
                Some(None),
                &client,
                at(5_000)
            )
            .err(),
        Some(DocError::ActCurrency),
        "акт в долларах по счёту в драмах"
    );
    // У самого акта и у акта без основания актов нет.
    let lone = issued(DocKind::Act, &client, october, &documents);
    assert_eq!(
        (
            lone.acts(&documents).count(),
            documents[2].acts(&documents).count()
        ),
        (0, 0)
    );
}

/// Счёт в долларах для проб курса: 1 000,00 $, услуга оказана 30 сентября.
fn dollar_invoice(client: &Client) -> Document {
    let mut dollars = data(DocKind::Invoice, client, day(2026, 10, 1));
    dollars.currency = Currency::Usd;
    dollars.service_date = day(2026, 9, 30);
    Document::create(dollars, at(2_000))
        .expect("черновик")
        .issue(&[], 0, Some(&profile()), Some(None), client, at(3_000))
        .expect("выпускается")
}

/// Курс выпущенного документа указывают и правят: он валюты документа и на
/// день оказания услуги, а текст документа не меняется. Тот же курс — нечего
/// писать; у аннулированного, у черновика и у документа в драмах — нельзя.
#[test]
fn rate_is_set_on_an_issued_document() {
    let client = client();
    let invoice = dollar_invoice(&client);
    assert_eq!(invoice.data().total_lumas(), Err(MoneyError::RateUnknown));
    let rated = invoice
        .set_rate(Some(3_880_000), at(4_000))
        .expect("годен")
        .expect("указан");
    let rate = rated.data().rate.expect("курс есть");
    assert_eq!(
        (
            rate.currency(),
            rate.per_unit_e4(),
            rate.date(),
            rate.source()
        ),
        (
            Currency::Usd,
            3_880_000,
            day(2026, 9, 30),
            RateSource::Manual
        )
    );
    // Строка — 100 000 центов: 1 000,00 $ × 388,00 = 388 000,00 ֏.
    assert_eq!(rated.data().total_lumas(), Ok(Lumas::new(38_800_000)));
    assert_eq!(rated.meta().modified(), at(4_000));
    assert_eq!(
        (rated.number(), rated.issued()),
        (invoice.number(), invoice.issued())
    );
    assert_eq!(rated.data().items, invoice.data().items);
    assert_eq!(rated.set_rate(Some(3_880_000), at(5_000)), Ok(None));
    let cleared = rated
        .set_rate(None, at(5_000))
        .expect("годен")
        .expect("убран");
    assert_eq!(cleared.data().rate, None);
    assert_eq!(invoice.set_rate(Some(0), at(4_000)), Err(DocError::Rate));

    let annulled = invoice
        .annul(day(2026, 10, 2), at(4_000))
        .expect("выпущен")
        .expect("аннулирован");
    assert_eq!(
        annulled.set_rate(Some(3_880_000), at(5_000)),
        Err(DocError::Annulled)
    );
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 1)), at(2_000))
        .expect("черновик");
    assert_eq!(
        draft.set_rate(Some(3_880_000), at(5_000)),
        Err(DocError::NotIssued)
    );
    let drams = issued(DocKind::Invoice, &client, day(2026, 10, 1), &[]);
    assert_eq!(
        drams.set_rate(Some(3_880_000), at(5_000)),
        Err(DocError::Rate)
    );
}

/// Акт по счёту берёт курс счёта — день услуги тот же; повтор счёта — нет:
/// у следующего месяца свой курс.
#[test]
fn rate_follows_the_act_but_not_the_repeat() {
    let client = client();
    let rated = dollar_invoice(&client)
        .set_rate(Some(3_880_000), at(4_000))
        .expect("годен")
        .expect("указан");
    let act = rated.act_data(day(2026, 10, 13)).expect("акт");
    assert_eq!(act.rate, rated.data().rate);
    let next = rated
        .repeat_data(1, RecordId::random())
        .expect("календарь не кончился");
    assert_eq!(next.service_date, day(2026, 10, 31));
    assert_eq!(next.rate, None);
}

/// Список: черновики первыми, потом выпущенные — свежие сверху; удалённые —
/// отдельно, последний удалённый первым. И сколько документов у клиента.
#[test]
fn lists_and_counts() {
    let client = client();
    let other = Client::create(client.data().clone(), at(1_000)).expect("годный");
    let older = issued(DocKind::Invoice, &client, day(2026, 9, 1), &[]);
    let newer = issued(
        DocKind::Invoice,
        &client,
        day(2026, 10, 1),
        std::slice::from_ref(&older),
    );
    let draft =
        Document::create(data(DocKind::Act, &other, day(2026, 8, 1)), at(2_000)).expect("черновик");
    let gone = Document::create(data(DocKind::Act, &client, day(2026, 8, 2)), at(2_000))
        .expect("черновик")
        .delete(at(3_000))
        .expect("черновик")
        .expect("удалён");
    let documents = vec![older.clone(), gone.clone(), newer.clone(), draft.clone()];
    let order: Vec<RecordId> = Document::listed(&documents)
        .iter()
        .map(|d| d.id())
        .collect();
    assert_eq!(order, [draft.id(), newer.id(), older.id()]);
    let deleted: Vec<RecordId> = Document::deleted(&documents)
        .iter()
        .map(|d| d.id())
        .collect();
    assert_eq!(deleted, [gone.id()]);
    assert_eq!(
        Document::count_for_client(&documents, client.id()),
        2,
        "удалённый не в счёт"
    );
    assert_eq!(Document::count_for_client(&documents, other.id()), 1);
}

/// По дате: свежие сверху, в один день черновик выше выпущенных,
/// выпущенные — больший номер выше; удалённых нет. Поиск — по части
/// номера и названия клиента, без учёта регистра и «ё»; пустой — всё.
#[test]
fn by_date_and_search() {
    let client = client();
    let first = issued(DocKind::Invoice, &client, day(2026, 10, 9), &[]);
    let second = issued(
        DocKind::Invoice,
        &client,
        day(2026, 10, 9),
        std::slice::from_ref(&first),
    );
    let september = issued(DocKind::Act, &client, day(2026, 9, 30), &[]);
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 9)), at(2_000))
        .expect("черновик");
    let newest = Document::create(data(DocKind::Act, &client, day(2026, 10, 12)), at(2_000))
        .expect("черновик");
    let gone = Document::create(data(DocKind::Act, &client, day(2026, 10, 20)), at(2_000))
        .expect("черновик")
        .delete(at(3_000))
        .expect("черновик")
        .expect("удалён");
    let documents = vec![
        september.clone(),
        first.clone(),
        gone,
        draft.clone(),
        second.clone(),
        newest.clone(),
    ];
    let order: Vec<RecordId> = Document::by_date(&documents)
        .iter()
        .map(|d| d.id())
        .collect();
    assert_eq!(
        order,
        [
            newest.id(),
            draft.id(),
            second.id(),
            first.id(),
            september.id()
        ]
    );

    let number = format!("{}", second.number().expect("выпущен"));
    let mut wrong = Vec::new();
    for (query, name, document, expected) in [
        ("", "Семён", &draft, true),
        ("семен", "ООО Семён", &draft, true),
        ("СЕМЁН", "ООО Семён", &draft, true),
        ("acme", "ООО Семён", &draft, false),
        (number.as_str(), "", &second, true),
        ("-002", "", &second, true),
        ("-002", "", &first, false),
        ("2026", "", &draft, false),
        ("  ararat ", "«Ararat» LLC", &first, true),
    ] {
        if document.matches(query, name) != expected {
            wrong.push(format!(
                "«{query}» в «{name}» {:?}: не {expected}",
                document.number()
            ));
        }
    }
    assert!(wrong.is_empty(), "поиск: {wrong:#?}");
}

/// Ждут оплаты только выпущенные действующие счета, оплаченные не целиком:
/// просроченный — первым, потом по сроку, без срока — последним. Черновик,
/// акт, аннулированный, оплаченный и удалённый — не ждут. Сколько осталось
/// оплатить — итог минус поступления. Сегодня — 20 октября.
#[test]
fn invoices_awaiting_payment() {
    let client = client();
    let today = day(2026, 10, 20);
    let with_due = |date: Date, due: Option<Date>, documents: &[Document]| {
        let mut data = data(DocKind::Invoice, &client, date);
        data.due = due;
        Document::create(data, at(2_000))
            .expect("черновик")
            .issue(
                documents,
                0,
                Some(&profile()),
                Some(None),
                &client,
                at(3_000),
            )
            .expect("выпущен")
    };
    let late = with_due(day(2026, 9, 1), Some(day(2026, 10, 1)), &[]);
    let soon = with_due(
        day(2026, 10, 10),
        Some(day(2026, 10, 25)),
        std::slice::from_ref(&late),
    );
    let later = with_due(
        day(2026, 10, 5),
        Some(day(2026, 11, 5)),
        &[late.clone(), soon.clone()],
    );
    let open = with_due(
        day(2026, 10, 2),
        None,
        &[late.clone(), soon.clone(), later.clone()],
    );
    let part = Payment {
        date: day(2026, 10, 12),
        amount: 30_000,
    };
    let partly = soon.add_payment(part, at(4_000)).expect("отмечена");
    let full = Payment {
        date: day(2026, 10, 12),
        amount: 100_000,
    };
    let paid = with_due(
        day(2026, 10, 3),
        None,
        &[late.clone(), soon.clone(), later.clone(), open.clone()],
    )
    .add_payment(full, at(4_000))
    .expect("отмечена");
    let annulled = with_due(
        day(2026, 10, 4),
        None,
        &[
            late.clone(),
            soon.clone(),
            later.clone(),
            open.clone(),
            paid.clone(),
        ],
    )
    .annul(today, at(4_000))
    .expect("выпущен")
    .expect("аннулирован");
    let act = issued(DocKind::Act, &client, day(2026, 10, 6), &[]);
    let draft =
        Document::create(data(DocKind::Invoice, &client, today), at(2_000)).expect("черновик");
    let documents = vec![
        open.clone(),
        draft,
        later.clone(),
        act,
        paid.clone(),
        partly.clone(),
        annulled,
        late.clone(),
    ];
    let order: Vec<RecordId> = Document::awaiting(&documents, today)
        .iter()
        .map(|d| d.id())
        .collect();
    assert_eq!(order, [late.id(), partly.id(), later.id(), open.id()]);
    assert_eq!(partly.left(), Ok(Money::new(70_000, Currency::Amd)));
    assert_eq!(late.left(), Ok(Money::new(100_000, Currency::Amd)));
    assert_eq!(paid.left(), Ok(Money::new(0, Currency::Amd)));
}

/// Профиль, сохранённый командой, годится для выпуска так же, как данные
/// профиля: окно передаёт `Profile::data`.
#[test]
fn profile_record_is_enough_to_issue() {
    let client = client();
    let saved = Profile::save(None, profile(), at(1_000))
        .expect("годно")
        .expect("новый");
    let draft = Document::create(data(DocKind::Invoice, &client, day(2026, 10, 1)), at(2_000))
        .expect("черновик");
    assert!(
        draft
            .issue(&[], 0, Some(saved.data()), Some(None), &client, at(3_000))
            .is_ok()
    );
}

/// Оплаты версий до 33 (задача 174) — без идентификатора: он выводится из
/// документа, дня, суммы и номера среди равных, и это договор между
/// версиями — те же идентификаторы на любом устройстве и в любой версии,
/// иначе объединение списков удвоило бы оплату из копии, записанной раньше.
/// Записывается выведенным: образец `INVOICE` — те же байты.
#[test]
fn legacy_payments_get_pinned_ids() {
    let legacy = INVOICE
        .replace(r#","id":"bc6b0078-aebf-8e17-a8bf-61f927ce3408""#, "")
        .replace(r#","id":"9359080b-8094-8332-8e48-62763883a517""#, "");
    assert!(!legacy.contains("bc6b0078"), "образец без идентификаторов");
    let invoice: Document = serde_json::from_str(&legacy).expect("счёт версии 32 читается");
    let ids: Vec<String> = invoice
        .received()
        .iter()
        .map(|r| r.id.to_string())
        .collect();
    assert_eq!(
        ids,
        [
            "bc6b0078-aebf-8e17-a8bf-61f927ce3408",
            "9359080b-8094-8332-8e48-62763883a517"
        ]
    );
    assert!(
        invoice
            .received()
            .iter()
            .all(|r| r.changed.is_none() && !r.removed)
    );
    assert_eq!(
        serde_json::to_string(&invoice).ok().as_deref(),
        Some(INVOICE)
    );
    // Две равные оплаты одного дня — разные идентификаторы: номер среди равных.
    let id = invoice.id();
    let payment = Payment {
        date: day(2026, 10, 10),
        amount: 200_000,
    };
    assert_ne!(
        Received::legacy_id(id, payment, 0),
        Received::legacy_id(id, payment, 1)
    );
}

/// Отпечаток выпуска и идентификатор развилки (задача 174) — договор между
/// версиями, как `legacy_payments_get_pinned_ids`: каждое устройство делает ту
/// же развилку само, и другой отпечаток у новой версии (новое поле выпуска
/// или данных без `skip_serializing_if`) дал бы развилку под другим
/// идентификатором — третий документ рядом с лёгшей раньше — и мог бы
/// перевернуть, какой выпуск остаётся под черновиком. Поменялось — это
/// поменялся договор: сначала решить, как сохранить прежние отпечатки (ревью
/// reviewer-data задачи 174). Курс, вид деятельности и строка налога в
/// отпечаток не входят: их правят у выпущенного.
#[test]
fn the_twin_id_is_pinned() {
    let invoice: Document = serde_json::from_str(INVOICE).expect("счёт читается");
    let print = invoice.issue_print().expect("выпущен");
    let hex: String = print.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(
        hex,
        "48b43d3acca7ccc9a77050e7032bbfeed8995cdd6eb012e07261e5c2d71d7caf"
    );
    assert_eq!(
        Document::twin_id(invoice.id(), &print).to_string(),
        "15440dd8-94b6-8b84-8dd5-e148b9d6916a"
    );
    let rated = invoice
        .set_rate(
            Some(3_900_000),
            Timestamp::from_unix_millis(1_770_000_000_000),
        )
        .expect("курс годится")
        .unwrap_or_else(|| invoice.clone());
    assert_eq!(rated.issue_print(), Some(print), "курс сдвинул отпечаток");
    let draft =
        Document::create(invoice.data().clone(), Timestamp::from_unix_millis(1)).expect("черновик");
    assert_eq!(draft.issue_print(), None);
}
