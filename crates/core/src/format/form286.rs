//! Файл расчёта налога с оборота для формы 286 в file-online (задача 157):
//! числа экрана «Числа для расчёта» — XML, который человек сам загружает
//! в форму значком «Հաշվետվության XML ֆայլի բեռնում» над ней, вместо того
//! чтобы вписывать строки руками.
//!
//! # Откуда схема
//!
//! Только из кабинета: в окне значка — «Հաշվետվության XSD սխեմա»
//! (`Form_formWC.xsd`, 13 586 Б) и «Ներմուծվող XML ֆայլի օրինակ»
//! (`Form_formWC.xml`, 2 482 Б); на src.am их нет (сверил человек
//! в file-online 2026-12-17, черновик не сохраняли, «Գրանցել» не нажимали).
//! Даты у схемы нет, поэтому день сверки — 2026-12-17, и меняет её ՊԵԿ без
//! нас (Правило 6): новая форма — новая сверка (тест
//! `every_form_record_is_the_checked_one`). Самих файлов схемы
//! в репозитории нет — всё, что из неё нужно, ниже.
//!
//! - Корень — `SignedData Version="1.0"` → `Data` → `Declaration
//!   Version="1.0" Id="wc"` → `Body` с `Fields` и `ActivityTable`.
//!   `Signatures` необязателен, и его нет.
//! - ՀՎՀՀ, имени и адреса в файле нет: форма берёт их из входа.
//! - `Fields` — строго по порядку [`FIELDS`], все обязательны: `taxYear`
//!   (целое), `quarter` (21–24 — I–IV квартал) и поля, которые вписывает
//!   человек. Число — целые драмы по шаблону `(0|([1-9]([0-9]{1,11})?))?`:
//!   без нулей впереди, до 12 цифр; пустое — можно. Ставки, налог и строки
//!   11, 14, 16, 21, 22 и 27 форма считает сама, и в схеме их нет.
//! - `ActivityTable` — хоть одна `ActivityRow` с атрибутом `Index` (целое,
//!   у каждой своё): `Section` — буква раздела, `Segment1`, `Segment2`,
//!   `Group`, `Class`, `Subclass` — по цифре кода, `Weight` — целое от 1 до
//!   100. Код 62.01.0 — J, 6, 2, 0, 1, 0.
//!
//! Проба человека 2026-12-17: файл за IV квартал 2026 года с `Field_19`
//! 1234567, остальными полями пустыми и строкой J 6 2 0 1 0 / 100 форма
//! приняла («Բեռնումն ավարտված է») и заполнила год, квартал, 19 [Ա]
//! 1 234 567 и [Գ] 12 345 (лумы отброшены, как у ядра), строки 22 и 27
//! и таблицу; пустые поля приняла. Что скажет «Գրանցել» на настоящей
//! подаче, не проверено (задача 78).
//!
//! # Что в нём
//!
//! Те же числа, что «Скопировать всё» (`tax::report::text`; решение человека
//! 2026-12-17): у раздела строки с вычетом — x.1, x.4.1, x.4.2 и x.7, у
//! строки без раздела — её доход [Ա]; номера — из записи `turnover_form`
//! файла правил: `Field_<раздел>_1`, `Field_<раздел>_4_1`… и
//! `Field_<строка>`. Строк налога, которых в квартале нет, нет и в файле — их
//! поля пустые. Пустые и поля 8.1, 8.4 (общепит вне Еревана по правилам до
//! ՀՕ-285-Ն, задача 71) и 23–26: виды деятельности закона о госпошлине
//! (ст. 19.7, 19.8) и льготы приграничных сёл — торговля, производство,
//! общепит (приказ 299-Ն, прил. 1, п. 65–68; по закону, сверено по тексту
//! arlis 205434 2026-12-19, редакция с 10.04.2025): их программа не знает,
//! и строка 27 у неё — итог строки 22. Таблица видов деятельности — доли
//! дохода по кодам (`tax::report::activities`), по убыванию, как на экране.
//!
//! # Чего файл не скажет
//!
//! Тогда файла нет, а окно говорит словами, что вписать руками
//! ([`Form286Error`]; решение человека 2026-12-17): у x.4.1 и x.4.2
//! «разделите сами», долей видов деятельности нет (квартал закрыт — снимок
//! их не хранит; дохода нет; у части дохода код неизвестен) или они не
//! целые (`Weight` — только целое, хотя поле формы при вводе руками
//! принимает и `62.50`, задача 78), число длиннее 12 цифр, форма квартала не
//! та, что сверена. Неполного расчёта здесь нет вовсе: у него нет и чисел
//! (`tax::report::Missing::Incomplete`).
//!
//! Файл собирается в самом нажатии и никуда не уходит, как у
//! [`super::accdoc`] (Архитектура, «Сеть — только к своему сайту»). После
//! загрузки человек сверяет числа в форме и только потом нажимает
//! «Գրանցել»: граница ответственности — как у «Скопировать всё» (оговорка
//! о расчёте, задача 31).

use std::fmt::Write as _;

use crate::model::date::{Date, Quarter};
use crate::tax::report::{self, Activities, Ready, Value, What};

/// Поля `Fields` после `taxYear` и `quarter` — номерами формы, по порядку
/// схемы (`xs:sequence`; кабинет, 2026-12-17). Имя элемента — `Field_`
/// и номер с `_` вместо точки ([`element`]).
pub const FIELDS: [&str; 28] = [
    "5.1", "5.4.1", "5.4.2", "5.7", "6.1", "6.4.1", "6.4.2", "6.7", "7.1", "7.4.1", "7.4.2", "7.7",
    "8.1", "8.4", "9.1", "9.4.1", "9.4.2", "9.7", "12", "13", "15", "18", "19", "20", "23", "24",
    "25", "26",
];

/// Что из раздела строки с вычетом вписывает человек (остальное форма
/// считает сама): x.1, x.4.1, x.4.2 и x.7.
const ENTERED: [What; 4] = [What::Income, What::Direct, What::Overhead, What::CarryIn];

/// Первый день записи `turnover_form`, с формой которой сверена схема: форма
/// приказа 299-Ն в редакции 1430-Ն и 420-Ն — за периоды с 2025 года.
pub const CHECKED_FORM: Date = match Date::new(2025, 1, 1) {
    Some(day) => day,
    None => panic!("2025-01-01 — существующий день"),
};

/// День, когда схему и окно загрузки сверил человек в кабинете (шапка
/// модуля): у схемы своей даты нет. Его называет руководство подачи.
pub const CHECKED: Date = match Date::new(2026, 12, 17) {
    Some(day) => day,
    None => panic!("2026-12-17 — существующий день"),
};

/// Самое большое число поля: 12 цифр.
pub const MAX_NUMBER: i64 = 999_999_999_999;

/// Начало имени файла ([`file_name`]): по нему руководство подачи на сайте
/// говорит, какой файл искать в загрузках.
pub const FILE_PREFIX: &str = "form286-";

/// Почему файла нет — тогда числа вписывают руками.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form286Error {
    /// Форма квартала — не та, с которой сверена схема, или у неё есть поле,
    /// которого в схеме нет.
    Form,
    /// Квартал закрыт: долей по видам деятельности в снимке нет
    /// (`Ready::has_activities`), а без таблицы схема файла не примет.
    Closed,
    /// Прямые и сбытовые с административными расходы не разделены:
    /// у x.4.1 и x.4.2 «разделите сами».
    Split,
    /// Число длиннее 12 цифр или меньше нуля — схема его не примет.
    TooLong,
    /// Долей по видам деятельности нет: дохода нет или у части дохода код
    /// неизвестен.
    NoShares,
    /// Доля не целая или меньше 1 %: `Weight` — целое от 1 до 100.
    Fractional,
}

/// Имя файла — латиница и цифры, одно на всех языках:
/// `form286-2026-Q4.xml`.
pub fn file_name(quarter: Quarter) -> String {
    format!("{FILE_PREFIX}{}-Q{}.xml", quarter.year(), quarter.number())
}

/// Имя элемента поля с номером формы `number`: `9.4.1` — `Field_9_4_1`.
pub fn element(number: &str) -> String {
    format!("Field_{}", number.replace('.', "_"))
}

/// Код квартала в схеме: 21–24.
fn quarter_code(quarter: Quarter) -> u8 {
    20 + quarter.number()
}

/// Число поля, как его берёт схема. Ошибка — меньше нуля или длиннее 12 цифр.
fn number(drams: i64) -> Result<i64, Form286Error> {
    if (0..=MAX_NUMBER).contains(&drams) {
        Ok(drams)
    } else {
        Err(Form286Error::TooLong)
    }
}

/// Файл расчёта по числам `ready` и долям `activities` (шапка модуля).
/// `activities` — таблица по книге; у закрытого квартала её нет.
pub fn form286(ready: &Ready, activities: Option<&Activities>) -> Result<String, Form286Error> {
    let checked = report::form(ready.quarter).is_some_and(|form| form.from == CHECKED_FORM);
    if !checked {
        return Err(Form286Error::Form);
    }
    if !ready.has_activities() {
        return Err(Form286Error::Closed);
    }
    let numbers = &ready.numbers;
    // Поле формы — число; номер, которого нет в схеме, — не та форма.
    let mut values: Vec<(&str, i64)> = Vec::new();
    let mut put = |number: &str, drams: i64| -> Result<(), Form286Error> {
        let place = FIELDS
            .iter()
            .find(|field| **field == number)
            .ok_or(Form286Error::Form)?;
        values.push((*place, drams));
        Ok(())
    };
    for section in &numbers.sections {
        for field in &section.fields {
            if !ENTERED.contains(&field.what) {
                continue;
            }
            match field.value {
                Value::Drams(drams) => put(&field.number, drams)?,
                Value::Unknown => return Err(Form286Error::Split),
                // Ставок среди вписываемых полей нет: это не та форма.
                Value::Percent(_) => return Err(Form286Error::Form),
            }
        }
    }
    // У строки с разделом [Բ] — «X», и её [Ա] форма берёт из раздела.
    for row in numbers.rows.iter().filter(|row| row.rate.is_some()) {
        put(&row.number, row.income)?;
    }
    for (_, drams) in &values {
        number(*drams)?;
    }
    let shares = activities
        .map(|activities| activities.shares.as_slice())
        .unwrap_or_default();
    if shares.is_empty() || activities.is_some_and(|activities| activities.unknown > 0) {
        return Err(Form286Error::NoShares);
    }
    let whole = |hundredths: u16| {
        (hundredths.is_multiple_of(100) && hundredths >= 100).then_some(hundredths / 100)
    };
    let weights = shares
        .iter()
        .map(|share| whole(share.percent.hundredths()).ok_or(Form286Error::Fractional))
        .collect::<Result<Vec<u16>, _>>()?;

    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<SignedData Version=\"1.0\">\n");
    out.push_str("  <Data>\n");
    out.push_str("    <Declaration Version=\"1.0\" Id=\"wc\">\n");
    out.push_str("      <Body>\n");
    out.push_str("        <Fields>\n");
    let _ = writeln!(out, "          <taxYear>{}</taxYear>", ready.quarter.year());
    let _ = writeln!(
        out,
        "          <quarter>{}</quarter>",
        quarter_code(ready.quarter)
    );
    for field in FIELDS {
        let name = element(field);
        let value = values
            .iter()
            .find(|(place, _)| *place == field)
            .map(|(_, drams)| drams.to_string())
            .unwrap_or_default();
        let _ = writeln!(out, "          <{name}>{value}</{name}>");
    }
    out.push_str("        </Fields>\n");
    out.push_str("        <ActivityTable>\n");
    for (index, (share, weight)) in shares.iter().zip(weights).enumerate() {
        let [segment1, segment2, group, class, subclass] = share.code.digits();
        let _ = writeln!(out, "          <ActivityRow Index=\"{}\">", index + 1);
        let _ = writeln!(
            out,
            "            <Section>{}</Section>",
            share.code.section()
        );
        let _ = writeln!(out, "            <Segment1>{segment1}</Segment1>");
        let _ = writeln!(out, "            <Segment2>{segment2}</Segment2>");
        let _ = writeln!(out, "            <Group>{group}</Group>");
        let _ = writeln!(out, "            <Class>{class}</Class>");
        let _ = writeln!(out, "            <Subclass>{subclass}</Subclass>");
        let _ = writeln!(out, "            <Weight>{weight}</Weight>");
        out.push_str("          </ActivityRow>\n");
    }
    out.push_str("        </ActivityTable>\n");
    out.push_str("      </Body>\n");
    out.push_str("    </Declaration>\n");
    out.push_str("  </Data>\n");
    out.push_str("</SignedData>\n");
    Ok(out)
}

#[cfg(test)]
mod tests;
