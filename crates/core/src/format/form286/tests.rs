//! Тесты файла расчёта 286. Эталоны выписаны руками: имена и порядок полей —
//! из схемы кабинета (`Form_formWC.xsd`, сверил человек 2026-12-17), первый
//! файл — проба человека, которую форма приняла 2026-12-17, а числа — те же,
//! что в тестах чисел для расчёта (`tax/report/tests.rs`), посчитанные
//! вручную: код, записавший себе эталон, проверял бы сам себя (Правило 2).

use std::collections::BTreeMap;

use super::*;
use crate::i18n::Lang;
use crate::model::activity::{ActivityCode, IncomeKind};
use crate::model::document::Document;
use crate::model::ledger::{Cost, Flow, Nature, Operation, OperationData, Proof};
use crate::model::money::{Currency, Money};
use crate::model::profile::ProfileData;
use crate::model::record::Timestamp;
use crate::model::text::Line as Text;
use crate::tax::closing::Closing;
use crate::tax::report::{Share, report};
use crate::tax::rules::{self, Percent};
use crate::tax::turnover::{self, Books, QuarterTax};

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn quarter(year: u16, number: u8) -> Quarter {
    Quarter::new(year, number).expect("в тесте — существующий квартал")
}

fn code(text: &str) -> ActivityCode {
    ActivityCode::parse(text).expect("в тесте — годный код")
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn profile(codes: &[&str]) -> ProfileData {
    ProfileData {
        activities: codes.iter().map(|text| code(text)).collect(),
        ..ProfileData::default()
    }
}

fn operation(data: OperationData) -> Operation {
    Operation::create(data, at(1_760_000_000_000)).expect("в тесте — годная запись")
}

/// Доход в драмах без документа в программе.
fn income(date: Date, drams: i64, activity: Option<&str>) -> Operation {
    operation(OperationData {
        flow: Flow::Income,
        date,
        paid: None,
        amount: Money::new(drams, Currency::Amd),
        rate: None,
        text: Text::new("Услуга").expect("текст"),
        client: None,
        supplier: Text::default(),
        proof: None,
        nature: None,
        cost: None,
        activity: activity.map(code),
        income_kind: None,
        attachments: Vec::new(),
    })
}

/// Доход со своей строкой налога: аренда, проценты, роялти.
fn rent(date: Date, drams: i64) -> Operation {
    operation(OperationData {
        income_kind: Some(IncomeKind::Rent),
        ..income(date, drams, None).data().clone()
    })
}

/// Расход по «հաշիվ վավերագիր»; `cost` — прямой или сбытовой
/// и административный, `None` — не сказано (записи до задачи 79).
fn expense(date: Date, drams: i64, cost: Option<Cost>) -> Operation {
    operation(OperationData {
        flow: Flow::Expense,
        date,
        paid: None,
        amount: Money::new(drams, Currency::Amd),
        rate: None,
        text: Text::new("Расход").expect("текст"),
        client: None,
        supplier: Text::default(),
        proof: Some(Proof::SettlementInvoice),
        nature: Some(Nature::Ordinary),
        cost,
        activity: None,
        income_kind: None,
        attachments: Vec::new(),
    })
}

fn books<'a>(
    profile: &'a ProfileData,
    operations: &'a [Operation],
    closings: &'a [Closing],
) -> Books<'a> {
    let documents: &[Document] = &[];
    Books {
        documents,
        operations,
        profile: Some(profile),
        closings,
        openings: &[],
        paid: &[],
        employees: &[],
        salaries: &[],
        payroll_unreadable: 0,
        unreadable: 0,
    }
}

fn tax(
    profile: &ProfileData,
    operations: &[Operation],
    closings: &[Closing],
    q: Quarter,
) -> QuarterTax {
    turnover::quarter(books(profile, operations, closings), q)
}

/// Числа квартала, как их видит экран, и доли по книге — что получает
/// кнопка файла.
fn screen(
    profile: &ProfileData,
    operations: &[Operation],
    closings: &[Closing],
    q: Quarter,
) -> (Ready, Activities) {
    let tax = tax(profile, operations, closings, q);
    let closing = closings.iter().find(|closing| closing.quarter() == q);
    let ready = report(&tax, closing).unwrap_or_else(|missing| panic!("чисел нет: {missing:?}"));
    let shares = report::activities(books(profile, operations, closings), q);
    (ready, shares)
}

/// Файл по числам экрана.
fn file(
    profile: &ProfileData,
    operations: &[Operation],
    closings: &[Closing],
    q: Quarter,
) -> Result<String, Form286Error> {
    let (ready, shares) = screen(profile, operations, closings, q);
    form286(&ready, Some(&shares))
}

/// Заполненные поля файла: имя и число, по порядку файла.
fn filled(xml: &str) -> Vec<(String, String)> {
    xml.lines()
        .map(str::trim)
        .filter_map(|line| {
            let rest = line.strip_prefix("<Field_")?;
            let (name, rest) = rest.split_once('>')?;
            let (value, _) = rest.split_once("</")?;
            (!value.is_empty()).then(|| (format!("Field_{name}"), value.to_owned()))
        })
        .collect()
}

/// Строки таблицы видов деятельности: буква, пять цифр и доля.
fn table(xml: &str) -> Vec<String> {
    let value = |line: &str, tag: &str| {
        line.strip_prefix(&format!("<{tag}>"))
            .and_then(|rest| rest.strip_suffix(&format!("</{tag}>")))
            .map(str::to_owned)
    };
    let mut rows = Vec::new();
    let mut row = String::new();
    for line in xml.lines().map(str::trim) {
        for tag in [
            "Section", "Segment1", "Segment2", "Group", "Class", "Subclass", "Weight",
        ] {
            if let Some(text) = value(line, tag) {
                row.push_str(&text);
                row.push(if tag == "Weight" { '%' } else { ' ' });
            }
        }
        if line == "</ActivityRow>" {
            rows.push(std::mem::take(&mut row));
        }
    }
    rows
}

/// Проба человека 2026-12-17: IT по списку высоких технологий (62.01.0,
/// строка 19), IV квартал 2026 года, доход 1 234 567 ֏ — форма приняла этот
/// файл и заполнила год, квартал, 19 [Ա] и таблицу; остальные поля пустые.
/// Файл выписан руками целиком.
#[test]
fn an_it_quarter_is_the_file_the_form_took() {
    let it = profile(&["62.01.0"]);
    let operations = [income(day(2026, 11, 20), 1_234_567, None)];
    let got = file(&it, &operations, &[], quarter(2026, 4)).expect("файл есть");
    let expected = "\
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<SignedData Version=\"1.0\">
  <Data>
    <Declaration Version=\"1.0\" Id=\"wc\">
      <Body>
        <Fields>
          <taxYear>2026</taxYear>
          <quarter>24</quarter>
          <Field_5_1></Field_5_1>
          <Field_5_4_1></Field_5_4_1>
          <Field_5_4_2></Field_5_4_2>
          <Field_5_7></Field_5_7>
          <Field_6_1></Field_6_1>
          <Field_6_4_1></Field_6_4_1>
          <Field_6_4_2></Field_6_4_2>
          <Field_6_7></Field_6_7>
          <Field_7_1></Field_7_1>
          <Field_7_4_1></Field_7_4_1>
          <Field_7_4_2></Field_7_4_2>
          <Field_7_7></Field_7_7>
          <Field_8_1></Field_8_1>
          <Field_8_4></Field_8_4>
          <Field_9_1></Field_9_1>
          <Field_9_4_1></Field_9_4_1>
          <Field_9_4_2></Field_9_4_2>
          <Field_9_7></Field_9_7>
          <Field_12></Field_12>
          <Field_13></Field_13>
          <Field_15></Field_15>
          <Field_18></Field_18>
          <Field_19>1234567</Field_19>
          <Field_20></Field_20>
          <Field_23></Field_23>
          <Field_24></Field_24>
          <Field_25></Field_25>
          <Field_26></Field_26>
        </Fields>
        <ActivityTable>
          <ActivityRow Index=\"1\">
            <Section>J</Section>
            <Segment1>6</Segment1>
            <Segment2>2</Segment2>
            <Group>0</Group>
            <Class>1</Class>
            <Subclass>0</Subclass>
            <Weight>100</Weight>
          </ActivityRow>
        </ActivityTable>
      </Body>
    </Declaration>
  </Data>
</SignedData>
";
    assert_eq!(got, expected);
    assert_eq!(file_name(quarter(2026, 4)), "form286-2026-Q4.xml");
}

/// Поля `Fields` — ровно имена схемы и в её порядке (выписаны руками из
/// схемы кабинета 2026-12-17), а квартал — 21–24.
#[test]
fn fields_follow_the_schema_order() {
    let schema = [
        "Field_5_1",
        "Field_5_4_1",
        "Field_5_4_2",
        "Field_5_7",
        "Field_6_1",
        "Field_6_4_1",
        "Field_6_4_2",
        "Field_6_7",
        "Field_7_1",
        "Field_7_4_1",
        "Field_7_4_2",
        "Field_7_7",
        "Field_8_1",
        "Field_8_4",
        "Field_9_1",
        "Field_9_4_1",
        "Field_9_4_2",
        "Field_9_7",
        "Field_12",
        "Field_13",
        "Field_15",
        "Field_18",
        "Field_19",
        "Field_20",
        "Field_23",
        "Field_24",
        "Field_25",
        "Field_26",
    ];
    let names: Vec<String> = FIELDS.iter().map(|number| element(number)).collect();
    assert_eq!(names, schema);
    let codes: Vec<u8> = (1..=4)
        .map(|number| quarter_code(quarter(2026, number)))
        .collect();
    assert_eq!(codes, [21, 22, 23, 24]);
    assert_eq!(file_name(quarter(2027, 1)), "form286-2027-Q1.xml");
}

/// Вид с разделом — торговля (47.91.0, раздел 5): доход 10 000 000 ֏,
/// стоимость товаров 6 000 000, сбытовые и административные 500 000 —
/// поля 5.1, 5.4.1, 5.4.2 и 5.7 (перенос — 0: ИП зарегистрирован в этом
/// квартале, и расчётов до программы у него нет — `turnover::unknown_kinds`);
/// строку 11, ставки, налог и итоги форма считает сама, и в файле их нет.
/// Числа — те же, что в `expenses_said_direct_fill_both_fields`.
#[test]
fn a_kind_with_a_section_fills_its_four_fields() {
    let mut trader = ProfileData {
        kinds: BTreeMap::from([(code("47.91.0"), IncomeKind::Trade)]),
        ..profile(&["47.91.0"])
    };
    trader.person.registered = Some(day(2026, 7, 1));
    let operations = [
        income(day(2026, 7, 10), 10_000_000, None),
        expense(day(2026, 7, 20), 6_000_000, Some(Cost::Direct)),
        expense(day(2026, 8, 5), 500_000, Some(Cost::Overhead)),
    ];
    let got = file(&trader, &operations, &[], quarter(2026, 3)).expect("файл есть");
    let expected = [
        ("Field_5_1", "10000000"),
        ("Field_5_4_1", "6000000"),
        ("Field_5_4_2", "500000"),
        ("Field_5_7", "0"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    assert_eq!(filled(&got), expected);
    assert!(got.contains("<quarter>23</quarter>"), "{got}");
    assert_eq!(table(&got), ["G 4 7 9 1 0 100%"]);
}

/// Перенос с прошлого квартала — в x.7: дизайнер (74.10.0, раздел 9)
/// в III квартале 2026 года — доход 1 000 000 ֏, расходы 1 050 000, налог
/// 45 000 и перенос 8 000 (`tax/report/tests.rs`, `designer`); III квартал
/// закрыт, а в IV — доход 1 000 000 без расходов: 9.1 — 1 000 000, 9.4.1
/// и 9.4.2 — 0 (расходов нет), 9.7 — 8 000.
#[test]
fn the_carry_from_the_closed_quarter_goes_to_x_7() {
    let designer = profile(&["74.10.0"]);
    let mut operations = vec![
        income(day(2026, 7, 15), 1_000_000, None),
        expense(day(2026, 8, 1), 100_000, Some(Cost::Direct)),
        expense(day(2026, 8, 2), 950_000, Some(Cost::Overhead)),
    ];
    let third = tax(&designer, &operations, &[], quarter(2026, 3));
    let closing = Closing::close(&third, day(2026, 10, 5), at(1_760_000_000_000))
        .expect("квартал закрывается");
    operations.push(income(day(2026, 11, 3), 1_000_000, None));
    let got = file(
        &designer,
        &operations,
        std::slice::from_ref(&closing),
        quarter(2026, 4),
    )
    .expect("файл есть");
    let expected = [
        ("Field_9_1", "1000000"),
        ("Field_9_4_1", "0"),
        ("Field_9_4_2", "0"),
        ("Field_9_7", "8000"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    assert_eq!(filled(&got), expected);
    assert_eq!(table(&got), ["M 7 4 1 0 0 100%"]);
}

/// Перенос из расчётов до программы неизвестен (ИП зарегистрирован раньше,
/// а «Указать перенос» не нажимали): экран и «Скопировать всё» дают x.7 —
/// 0 со словами `TaxCarryUnknown` у поля, и файл — тот же 0: числа файла —
/// те же, что «Скопировать всё» (решение человека 2026-12-17; слова — на том
/// же экране, а `ReportFileCheck` велит сверить форму с ним).
#[test]
fn an_unknown_carry_is_the_screen_s_number() {
    let designer = profile(&["74.10.0"]);
    let operations = [income(day(2026, 7, 15), 1_000_000, None)];
    let q = quarter(2026, 3);
    let (ready, shares) = screen(&designer, &operations, &[], q);
    assert_eq!(
        ready.origin,
        report::Origin::Calculated {
            carry_unknown: Some(q),
            place_unknown: false
        }
    );
    let got = form286(&ready, Some(&shares)).expect("файл есть");
    assert!(got.contains("<Field_9_7>0</Field_9_7>"), "{got}");
    let copied = report::text(Lang::Ru, &ready, Some(&shares), None);
    assert!(
        copied
            .lines()
            .any(|line| line.starts_with("9.7 ") && line.ends_with(": 0")),
        "{copied}"
    );
}

/// Вид без раздела и доход со своей строкой: IT 3 000 000 ֏ (строка 19)
/// и аренда 1 000 000 (строка 15) — у каждой строки её доход [Ա], прочие поля
/// пустые; с одним кодом весь доход — его, 100 %.
#[test]
fn kinds_without_a_section_fill_their_rows() {
    let it = profile(&["62.01.0"]);
    let operations = [
        income(day(2026, 7, 10), 3_000_000, None),
        rent(day(2026, 8, 10), 1_000_000),
    ];
    let got = file(&it, &operations, &[], quarter(2026, 3)).expect("файл есть");
    let expected = [("Field_15", "1000000"), ("Field_19", "3000000")];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    assert_eq!(filled(&got), expected);
    assert_eq!(table(&got), ["J 6 2 0 1 0 100%"]);
}

/// Поля строк, которых в квартале нет, — пустые, но в файле все: каждое
/// поле схемы ровно раз и по порядку, и 23–26 — тоже пустые (их программа
/// не знает).
#[test]
fn every_field_is_there_and_the_unknown_ones_are_empty() {
    let it = profile(&["62.01.0"]);
    let operations = [income(day(2026, 11, 20), 500_000, None)];
    let got = file(&it, &operations, &[], quarter(2026, 4)).expect("файл есть");
    let names: Vec<&str> = got
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix('<'))
        .filter_map(|rest| rest.split_once('>').map(|(name, _)| name))
        .filter(|name| name.starts_with("Field_"))
        .collect();
    let schema: Vec<String> = FIELDS.iter().map(|number| element(number)).collect();
    assert_eq!(names, schema);
    for empty in [
        "Field_23",
        "Field_24",
        "Field_25",
        "Field_26",
        "Field_8_1",
        "Field_8_4",
    ] {
        assert!(
            got.contains(&format!("<{empty}></{empty}>")),
            "{empty}: {got}"
        );
    }
}

/// Два кода с целыми долями — две строки таблицы по убыванию доли, с номером
/// у каждой: IT 750 000 ֏ и дизайн 250 000 — 75 % и 25 %. У дизайна (раздел
/// 9) расходов нет: 9.4.1 и 9.4.2 — 0; перенос — 0: ИП зарегистрирован в этом
/// квартале.
#[test]
fn whole_shares_make_table_rows_largest_first() {
    let mut two = profile(&["62.01.0", "74.10.0"]);
    two.person.registered = Some(day(2026, 7, 1));
    let operations = [
        income(day(2026, 8, 10), 250_000, Some("74.10.0")),
        income(day(2026, 7, 10), 750_000, Some("62.01.0")),
    ];
    let got = file(&two, &operations, &[], quarter(2026, 3)).expect("файл есть");
    assert_eq!(table(&got), ["J 6 2 0 1 0 75%", "M 7 4 1 0 0 25%"]);
    assert!(got.contains("<ActivityRow Index=\"1\">"), "{got}");
    assert!(got.contains("<ActivityRow Index=\"2\">"), "{got}");
    let expected = [
        ("Field_9_1", "250000"),
        ("Field_9_4_1", "0"),
        ("Field_9_4_2", "0"),
        ("Field_9_7", "0"),
        ("Field_19", "750000"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    assert_eq!(filled(&got), expected);
}

/// В файле — те же числа, что «Скопировать всё»: у каждого заполненного поля
/// в тексте есть строка с его номером и тем же числом.
#[test]
fn the_file_has_the_numbers_of_copy_everything() {
    let trader = ProfileData {
        kinds: BTreeMap::from([(code("47.91.0"), IncomeKind::Trade)]),
        ..profile(&["47.91.0", "62.01.0"])
    };
    // Прямой расход при кодах разных строк — с видом деятельности, иначе
    // расчёт неполон (`Gaps::undirected`).
    let goods = operation(OperationData {
        activity: Some(code("47.91.0")),
        ..expense(day(2026, 7, 20), 6_000_000, Some(Cost::Direct))
            .data()
            .clone()
    });
    let operations = [
        income(day(2026, 7, 10), 8_000_000, Some("47.91.0")),
        income(day(2026, 8, 10), 2_000_000, Some("62.01.0")),
        goods,
    ];
    let q = quarter(2026, 3);
    let (ready, shares) = screen(&trader, &operations, &[], q);
    let got = form286(&ready, Some(&shares)).expect("файл есть");
    assert_eq!(table(&got), ["G 4 7 9 1 0 80%", "J 6 2 0 1 0 20%"]);
    for lang in Lang::ALL {
        let copied = report::text(lang, &ready, Some(&shares), None);
        for (name, value) in filled(&got) {
            let number = name.trim_start_matches("Field_").replace('_', ".");
            // Поле текста — «номер что: число», по-армянски — «номер что՝
            // число».
            let found = copied.lines().any(|line| {
                line.starts_with(&format!("{number} ")) && line.ends_with(&format!(" {value}"))
            });
            assert!(found, "{lang:?}: {number} = {value} нет в\n{copied}");
        }
    }
}

/// x.4.1 и x.4.2 «разделите сами» — файла нет: о расходах не сказано,
/// прямые ли они.
#[test]
fn unsplit_expenses_give_words() {
    let designer = profile(&["74.10.0"]);
    let operations = [
        income(day(2026, 7, 15), 1_000_000, None),
        expense(day(2026, 8, 2), 950_000, None),
    ];
    assert_eq!(
        file(&designer, &operations, &[], quarter(2026, 3)),
        Err(Form286Error::Split)
    );
}

/// Доли не целые — файла нет: 625 000 и 375 000 ֏ — 62,5 % и 37,5 %,
/// а `Weight` — целое. Доля меньше 1 % — тоже.
#[test]
fn fractional_shares_give_words() {
    let two = profile(&["62.01.0", "74.10.0"]);
    let operations = [
        income(day(2026, 7, 10), 625_000, Some("62.01.0")),
        income(day(2026, 8, 10), 375_000, Some("74.10.0")),
    ];
    let q = quarter(2026, 3);
    assert_eq!(
        file(&two, &operations, &[], q),
        Err(Form286Error::Fractional)
    );
    let (ready, mut shares) = screen(&two, &operations, &[], q);
    shares.shares = vec![
        Share {
            code: code("62.01.0"),
            percent: Percent::WHOLE,
        },
        Share {
            code: code("74.10.0"),
            percent: Percent::from_hundredths(0).expect("0 %"),
        },
    ];
    assert_eq!(
        form286(&ready, Some(&shares)),
        Err(Form286Error::Fractional)
    );
}

/// Долей нет — файла нет: дохода в квартале нет; у дохода со своей строкой
/// при двух кодах код неизвестен; таблицы не дали вовсе.
#[test]
fn no_shares_give_words() {
    let it = profile(&["62.01.0"]);
    let q = quarter(2026, 3);
    assert_eq!(file(&it, &[], &[], q), Err(Form286Error::NoShares));
    let two = profile(&["62.01.0", "74.10.0"]);
    let operations = [
        income(day(2026, 7, 10), 1_000_000, Some("62.01.0")),
        rent(day(2026, 8, 10), 300_000),
    ];
    let (ready, shares) = screen(&two, &operations, &[], q);
    assert_eq!(shares.unknown, 1);
    assert_eq!(form286(&ready, Some(&shares)), Err(Form286Error::NoShares));
    assert_eq!(form286(&ready, None), Err(Form286Error::NoShares));
}

/// Закрытый квартал — файла нет: долей в снимке нет, хотя по книге они
/// есть.
#[test]
fn a_closed_quarter_gives_words() {
    let it = profile(&["62.01.0"]);
    let operations = [income(day(2026, 7, 10), 1_000_000, None)];
    let q = quarter(2026, 3);
    let live = tax(&it, &operations, &[], q);
    let closing = Closing::close(&live, day(2026, 10, 5), at(1_760_000_000_000))
        .expect("квартал закрывается");
    let (ready, shares) = screen(&it, &operations, std::slice::from_ref(&closing), q);
    assert!(!shares.shares.is_empty());
    assert_eq!(form286(&ready, Some(&shares)), Err(Form286Error::Closed));
}

/// Число длиннее 12 цифр или меньше нуля — файла нет; 12 цифр — есть.
#[test]
fn numbers_over_twelve_digits_give_words() {
    let it = profile(&["62.01.0"]);
    let operations = [income(day(2026, 7, 10), 1_000_000, None)];
    let (mut ready, shares) = screen(&it, &operations, &[], quarter(2026, 3));
    ready.numbers.rows[0].income = 999_999_999_999;
    let got = form286(&ready, Some(&shares)).expect("12 цифр — файл есть");
    assert!(got.contains("<Field_19>999999999999</Field_19>"), "{got}");
    ready.numbers.rows[0].income = 1_000_000_000_000;
    assert_eq!(form286(&ready, Some(&shares)), Err(Form286Error::TooLong));
    ready.numbers.rows[0].income = -1;
    assert_eq!(form286(&ready, Some(&shares)), Err(Form286Error::TooLong));
}

/// Форма не та — файла нет: квартал до 2025 года (формы с этой схемой тогда
/// не было) и строка, которой в схеме нет (17 — общепит вне Еревана по
/// правилам до 2026 года).
#[test]
fn another_form_gives_words() {
    let it = profile(&["62.01.0"]);
    let operations = [income(day(2026, 7, 10), 1_000_000, None)];
    let (ready, shares) = screen(&it, &operations, &[], quarter(2026, 3));
    let mut older = ready.clone();
    older.quarter = quarter(2024, 4);
    assert_eq!(form286(&older, Some(&shares)), Err(Form286Error::Form));
    let mut other = ready;
    other.numbers.rows[0].number = "17".to_owned();
    assert_eq!(form286(&other, Some(&shares)), Err(Form286Error::Form));
}

/// Каждая запись `turnover_form` файла правил — форма, с которой сверена
/// схема, и каждое её поле, которое вписывает человек, есть в схеме. Новая
/// форма в файле правил — новая сверка схемы в кабинете (Правило 6).
#[test]
fn every_form_record_is_the_checked_one() {
    let mut wrong = Vec::new();
    for form in rules::armenia().turnover_form() {
        if form.from != CHECKED_FORM {
            wrong.push(format!(
                "форма с {} — сверьте схему файла 286 в кабинете",
                form.from.iso()
            ));
        }
        for line in &form.lines {
            let numbers: Vec<String> = match &line.section {
                Some(section) => ENTERED
                    .iter()
                    .map(|what| {
                        let field = match what {
                            What::Income => &form.fields.income,
                            What::Direct => &form.fields.direct,
                            What::Overhead => &form.fields.overhead,
                            What::CarryIn => &form.fields.carry_in,
                            other => panic!("{other:?} не вписывают"),
                        };
                        format!("{section}.{field}")
                    })
                    .collect(),
                None => vec![line.row.clone()],
            };
            for number in numbers {
                if !FIELDS.contains(&number.as_str()) {
                    wrong.push(format!("{:?}: поля {number} в схеме нет", line.kind));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
