//! Файл правил: налоговые правила Армении данными — с датами действия
//! и источником каждой записи (задача 18).
//!
//! Правила лежат в `crates/core/rules/am.json`, а не константами в коде
//! (таблица слоёв CLAUDE.md, «Налоги»): правило — данные с источником
//! (Правило 2), его сверяют с законом, не читая кода, а поменялся закон —
//! меняется файл. У каждой страны свой файл: `am` — Армения (ISO 3166-1).
//!
//! # Файл встроен в сборку
//!
//! Через `include_str!`: правила приходят вместе с программой, атомарно
//! с кодом, который их читает, и есть без сети. Разбирается файл один раз,
//! при первом обращении ([`armenia`]). Что он читается и верен, держит тест
//! ядра, а без зелёных тестов сайт не выкладывается (Правило 13): сломанный
//! файл до людей не дойдёт.
//!
//! # Что держит разбор
//!
//! [`Rules::parse`] принимает файл, только если:
//!
//! - у каждой записи есть источник: акт с номером (`ՀՕ-…-Ն`, у решений
//!   правительства и приказов — `N …-Ն`), статья, ссылка на arlis.am или
//!   src.am и дата сверки. Вторичный источник налоговое правило не
//!   подтверждает (Правило 6). Другой акт той же записи — своей ссылкой
//!   в `also`, с тем же требованием, а адреса в статье нет (задача 126):
//!   статья — текст ссылки на сайте;
//! - у каждой есть день начала, а день конца — `until`, включительно, —
//!   не раньше него; `null` — действует, конец не назначен. Ключ `until`
//!   пишется всегда: serde прочёл бы пропавший как `null`, и запись, у
//!   которой конец забыли, молча стала бы бессрочной;
//! - две записи об одном и том же не действуют в один день: иначе верную
//!   выбирал бы порядок в файле. Смену правила пишут двумя записями: у
//!   прежней — день конца, у новой — следующий день начала;
//! - значение программа умеет применить: коды записаны так, как их пишет
//!   закон, и в той редакции классификатора, по которой программа читает
//!   коды; граница по году рождения — 1 января; у ставки вычет расходов
//!   и нижний предел — вместе или никак, а предел ниже ставки; порог больше
//!   нуля; платёж банка у расходов — в своём списке, а не среди документов;
//!   проценты — числом закона: `4.5`, а не `4,5` и не `4.50`; у годовых
//!   платежей суммы больше нуля, срок есть в каждом году (не 29 февраля),
//!   границы ступеней гербового сбора растут, а без границы — только
//!   последняя; у медстраховки возраст больше нуля, порог оборота не
//!   отрицательный, а число месяца у помесячного срока есть в каждом
//!   месяце (не позже 28-го); у сроков (задача 21) число месяца — в каждом
//!   месяце, день года — в каждом году, выходные — дни недели от 1 до 7 без
//!   повторов и не вся неделя, праздники — без повторов, а дни решения
//!   правительства — в его периоде и каждый в одном списке; у срока
//!   расчётного документа (задача 23) — любое число дней, ноль — тот же
//!   день; у формы расчёта налога с оборота (задача 24) номера полей —
//!   числа через точку, без повторов, строки налога — по разу, а дни —
//!   целые кварталы; у переноса с кварталов до программы (задача 69) —
//!   строки есть и без повторов, дни — целые кварталы; у формы месячного
//!   расчёта агента (задача 148, этап 5в) номера граф — числа через точку,
//!   без повторов, код раздела II — цифры, графа медстраховки — в разделах
//!   I и III вместе или нигде, а дни — целые месяцы;
//! - незнакомых полей нет: опечатка в имени поля — ошибка, а не молча
//!   пропущенное правило.
//!
//! # Версия правил
//!
//! `version` — `2026.1`, `2026.2`…: год и номер правки. Это не версия
//! программы и не версия формата данных (Правило 5). Растёт, когда меняется
//! любое значение — ставка, срок, порог, новая запись или её даты, — но не
//! когда заново сверили источник: правило от этого не меняется. Закрытый
//! квартал хранит версию правил, по которой его посчитали (Правило 2),
//! и забытый подъём ловит тест — он помнит отпечаток значений своей
//! версии.
//!
//! # Новый вид правила
//!
//! Список в файле; здесь — тип записи (поля значения, `from`, `until`,
//! `source`) с реализацией [`Rule`] — о каком предмете запись, — поле
//! в [`Rules`] и строка проверки в [`Rules::parse`]. Новая запись — новая
//! версия правил. Файл читают на любой машине: концы строк и порядок ключей
//! ни разбору, ни отпечатку значений не важны.

use std::fmt;
use std::sync::LazyLock;

use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::model::activity::{self, ActivityCode, IncomeKind};
use crate::model::date::Date;
use crate::model::ledger::{Nature, Proof};

/// Файл правил Армении — в сборке.
const ARMENIA: &str = include_str!("../../rules/am.json");

/// Правила Армении, разобранные при первом обращении.
static RULES: LazyLock<Rules> = LazyLock::new(|| match Rules::parse(ARMENIA) {
    Ok(rules) => rules,
    // Не бывает: тот же файл разбирает тест ядра, а без зелёных тестов
    // сайт не выкладывается (шапка модуля).
    Err(error) => panic!("файл правил rules/am.json не прочитан: {error:?}"),
});

/// Правила Армении из файла, встроенного в сборку.
pub fn armenia() -> &'static Rules {
    &RULES
}

/// Текст того же файла — справка ИИ-помощнику (задача 102, `ai`): ставки,
/// пороги и сроки, по которым считает программа, с их источниками. Тот же
/// встроенный текст, что разбирает [`armenia`], а не его копия: справка не
/// разойдётся с расчётом.
pub fn armenia_text() -> &'static str {
    ARMENIA
}

/// Версия правил: год и номер правки в нём — `2026.1`. Сравнивается по
/// числам: 2026.10 новее 2026.9.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Version {
    year: u16,
    revision: u16,
}

impl Version {
    /// Версия из записи `2026.1`. `None` — не год из четырёх цифр и номер
    /// от единицы через точку: `2026`, `2026.0`, `2026.01`, `26.1`,
    /// `2026.1.0`. Разбор строгий, как у даты: что пишет файл, то и
    /// читается, а прочее угадывать нельзя.
    pub fn parse(text: &str) -> Option<Self> {
        // Число без знака и без ведущего нуля: «0» тоже не годится — номер
        // правки начинается с единицы, а год из четырёх цифр нулём не
        // начинается.
        fn number(digits: &str) -> Option<u16> {
            let plain = !digits.is_empty()
                && digits.bytes().all(|byte| byte.is_ascii_digit())
                && !digits.starts_with('0');
            plain.then(|| digits.parse().ok()).flatten()
        }

        let (year, revision) = text.split_once('.')?;
        if year.len() != 4 {
            return None;
        }
        Some(Self {
            year: number(year)?,
            revision: number(revision)?,
        })
    }

    /// Год.
    pub const fn year(self) -> u16 {
        self.year
    }

    /// Номер правки в году: с единицы.
    pub const fn revision(self) -> u16 {
        self.revision
    }
}

/// `2026.1` — одна запись на всех языках: цифры и точка.
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.year, self.revision)
    }
}

/// В файле и в снимке закрытого квартала (`tax::closing`) версия — строка
/// `"2026.1"`.
impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Версия читается только через [`Version::parse`].
impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Text;

        impl Visitor<'_> for Text {
            type Value = Version;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("версию правил вида 2026.1")
            }

            fn visit_str<E: de::Error>(self, text: &str) -> Result<Version, E> {
                Version::parse(text)
                    .ok_or_else(|| E::invalid_value(de::Unexpected::Str(text), &self))
            }
        }

        deserializer.deserialize_str(Text)
    }
}

/// Процент — сотыми долями процента: 4,5 % — 450. В файле правил
/// и в снимке квартала — строкой, как пишет закон: `"4.5"`, `"10"`.
///
/// Целое, а не `f64`: процент умножает драмы, а деньги в `f64` запрещены
/// (Правило 2) — 4,5 % от 1 234 567 ֏ в `f64` легли бы на последний драм
/// по-разному в разных местах.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Percent(u16);

impl Percent {
    /// Сто процентов.
    pub const WHOLE: Self = Self(10_000);

    /// Процент из сотых долей: 4,5 % — 450. `None` — больше ста процентов.
    pub const fn from_hundredths(hundredths: u16) -> Option<Self> {
        if hundredths <= Self::WHOLE.0 {
            Some(Self(hundredths))
        } else {
            None
        }
    }

    /// Процент из записи `4.5`, `10`, `1.5`. `None` — не число от 0 до 100
    /// с одним-двумя знаками после точки, ведущий ноль, ноль в конце дробной
    /// части, знак, пробел или запятая: что пишет закон, то и читается,
    /// а прочее угадывать нельзя.
    pub fn parse(text: &str) -> Option<Self> {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let digits =
            |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        if !digits(whole) || (whole.len() > 1 && whole.starts_with('0')) || whole.len() > 3 {
            return None;
        }
        if text.contains('.')
            && (!digits(fraction) || fraction.len() > 2 || fraction.ends_with('0'))
        {
            return None;
        }
        let whole: u16 = whole.parse().ok()?;
        let fraction: u16 = match fraction.len() {
            0 => 0,
            1 => fraction.parse::<u16>().ok()? * 10,
            _ => fraction.parse().ok()?,
        };
        let hundredths = whole.checked_mul(100)?.checked_add(fraction)?;
        (hundredths <= Self::WHOLE.0).then_some(Self(hundredths))
    }

    /// Сотые доли процента: 4,5 % — 450.
    pub const fn hundredths(self) -> u16 {
        self.0
    }

    /// Доля суммы в драмах — целыми драмами, лумы отброшены: строки формы
    /// расчёта — целые драмы, «без лум» (приказ ՊԵԿ 299-Ն, прил. 1, п. 1;
    /// НК, ст. 318, ч. 1; `model::money::Lumas::drams`). 10 % от
    /// 1 234 567 ֏ — 123 456, а не 123 457 (вопрос 9.1 листа сверки).
    pub fn of(self, drams: i64) -> i64 {
        let share = i128::from(drams) * i128::from(self.0) / i128::from(Self::WHOLE.0);
        // Доля не больше самой суммы: помещается.
        i64::try_from(share).unwrap_or(i64::MAX)
    }
}

/// `4.5` — запись закона: точка, без нулей в конце.
impl fmt::Display for Percent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, fraction) = (self.0 / 100, self.0 % 100);
        match fraction {
            0 => write!(f, "{whole}"),
            _ if fraction % 10 == 0 => write!(f, "{whole}.{}", fraction / 10),
            _ => write!(f, "{whole}.{fraction:02}"),
        }
    }
}

impl Serialize for Percent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Процент читается только через [`Percent::parse`].
impl<'de> Deserialize<'de> for Percent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Text;

        impl Visitor<'_> for Text {
            type Value = Percent;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("процент вида 4.5")
            }

            fn visit_str<E: de::Error>(self, text: &str) -> Result<Percent, E> {
                Percent::parse(text)
                    .ok_or_else(|| E::invalid_value(de::Unexpected::Str(text), &self))
            }
        }

        deserializer.deserialize_str(Text)
    }
}

/// Откуда правило: акт, статья, ссылка на текст и когда его сверили.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Акт: номер и название, как на arlis.am, — `ՀՕ-165-Ն ՀՀ հարկային
    /// օրենսգիրք`; закон, который ввёл норму, — в скобках.
    pub law: String,
    /// Статья, часть, пункт.
    pub article: String,
    /// Ссылка на текст: arlis.am или src.am.
    pub url: String,
    /// Когда текст сверен — и тексты [`Source::also`] тоже.
    pub checked: Date,
    /// Другие акты, на которых стоит та же запись, — каждый своей ссылкой
    /// (задача 126): переходное положение закона о поправке, трудовой
    /// кодекс с выходными днями. До 0.0.201 их адрес стоял в скобках внутри
    /// `article` и попадал в текст ссылки на первый акт. Ключ можно не
    /// писать: без него других актов нет, и правило от этого не меняется.
    #[serde(default)]
    pub also: Vec<Also>,
    /// Письменные ответы ՊԵԿ на запросы автора программы, на которых стоит
    /// та же запись (задача 138, решение человека 2026-12-01). Ключ можно не
    /// писать: без него писем нет, и правило от этого не меняется.
    #[serde(default)]
    pub letters: Vec<Letter>,
}

/// Ещё один акт записи правил ([`Source::also`]): номер и название, статья
/// и ссылка — как у [`Source`], а сверен в тот же день, что и запись.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Also {
    pub law: String,
    pub article: String,
    pub url: String,
}

/// Письменный ответ ՊԵԿ на запрос автора программы ([`Source::letters`],
/// задача 138): подтверждает правило, как текст закона (CLAUDE.md, «Общее»),
/// но это разъяснение одному заявителю (НК, ст. 35, ч. 1; ст. 307), а не
/// акт — поэтому он стоит рядом со статьёй закона, а не вместо неё, и запись
/// без акта не годится и с письмом. Адреса нет: ответы не опубликованы, —
/// и день его сверки — день письма: новое письмо по той же норме — новая
/// запись в списке, а не правка этой. Домашнего адреса заявителя и кодов
/// запросов здесь нет (Правило 11: репозиторий публичный).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Letter {
    /// Номер, как в письме: `ԿՊ//3-3/16168-2026`.
    pub number: String,
    /// День письма.
    pub date: Date,
    /// Кто подписал — по-армянски, как в письме.
    pub signed: String,
    /// На какие вопросы запроса отвечает для этой записи: `12, 13, 18`.
    pub questions: String,
}

impl Letter {
    /// Годится ли (шапка модуля): номер кончается годом письма — у ՊԵԿ
    /// он `…-2026`, — без адреса, а подписавший и вопросы названы.
    fn is_sound(&self) -> bool {
        let year = format!("-{}", self.date.year());
        let named = |text: &str| !text.trim().is_empty() && !text.contains("://");
        named(&self.number)
            && self.number.ends_with(&year)
            && named(&self.signed)
            && named(&self.questions)
    }
}

/// Где лежат тексты законов (arlis.am) и разъяснения ՊԵԿ (src.am). Другой
/// адрес — вторичный источник, а он правило не подтверждает (Правило 6).
const OFFICIAL_HOSTS: [&str; 4] = ["www.arlis.am", "arlis.am", "www.src.am", "src.am"];

/// Годится ли акт `law`, статья `article` и ссылка `url` источником (шапка
/// модуля). Номер нормативного акта в Армении кончается на `-Ն`:
/// `ՀՕ-165-Ն`, `N 142-Ն`.
fn sound(law: &str, article: &str, url: &str) -> bool {
    let host = url
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default();
    law.contains("-Ն") && !article.trim().is_empty() && OFFICIAL_HOSTS.contains(&host)
}

/// Акт без закона, который ввёл норму: `ՀՕ-165-Ն ՀՀ հարկային օրենսգիրք
/// (12.06.24 ՀՕ-285-Ն)` — `ՀՕ-165-Ն ՀՀ հարկային օրենսգիրք`.
fn act_of(law: &str) -> &str {
    law.split_once(" (").map_or(law, |(act, _)| act).trim()
}

impl Source {
    /// Годится ли источником (шапка модуля) — и каждый другой акт записи.
    /// Адреса в статье нет: ссылка на другой акт — в [`Source::also`],
    /// иначе она стала бы текстом ссылки на первый.
    fn is_sound(&self) -> bool {
        let no_link = |article: &str| !article.contains("://");
        sound(&self.law, &self.article, &self.url)
            && no_link(&self.article)
            && self
                .also
                .iter()
                .all(|also| sound(&also.law, &also.article, &also.url) && no_link(&also.article))
            && self.letters.iter().all(Letter::is_sound)
    }

    /// Акт без закона, который ввёл норму: `ՀՕ-165-Ն ՀՀ հարկային օրենսգիրք
    /// (12.06.24 ՀՕ-285-Ն)` — `ՀՕ-165-Ն ՀՀ հարկային օրենսգիրք`. Записи одного
    /// акта с разными поправками — один акт в списке источников
    /// ([`Rules::acts`]).
    pub fn act(&self) -> &str {
        act_of(&self.law)
    }
}

impl Also {
    /// Акт без закона, который ввёл норму, — как [`Source::act`].
    pub fn act(&self) -> &str {
        act_of(&self.law)
    }
}

/// Акт, на котором стоят правила, и когда его текст сверен последний раз —
/// для экрана «О программе» (задача 31).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Act<'a> {
    /// Номер и название акта ([`Source::act`]).
    pub name: &'a str,
    /// Самый поздний день сверки его записей.
    pub checked: Date,
}

/// Когда правило действует: с дня `from` по день `until` включительно.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Period {
    pub from: Date,
    /// `None` — действует, конец не назначен.
    pub until: Option<Date>,
}

impl Period {
    /// Действует ли в день `day`.
    pub fn contains(self, day: Date) -> bool {
        self.from <= day && self.until.is_none_or(|until| day <= until)
    }

    /// Есть ли день, когда действуют оба.
    fn overlaps(self, other: Self) -> bool {
        let ends_before = |until: Option<Date>, from: Date| until.is_some_and(|until| until < from);
        !ends_before(self.until, other.from) && !ends_before(other.until, self.from)
    }
}

/// Запись файла правил — любого вида.
pub trait Rule {
    /// Когда действует.
    fn period(&self) -> Period;

    /// Откуда взята.
    fn source(&self) -> &Source;

    /// Об одном ли она с `other`: такие две не действуют в один день.
    fn same_subject(&self, other: &Self) -> bool;

    /// Умеет ли программа применить её значение (шапка модуля).
    fn usable(&self) -> bool;
}

/// Кто ведёт деятельность с такими кодами, не может быть плательщиком
/// налога с оборота — ни по какой своей деятельности (`tax::turnover`), —
/// а в записях `micro_exclusions` — микропредприятием (НК, ст. 267, ч. 5,
/// п. 2.1; задача 100).
///
/// Основание окно называет словами (`Key::ActivityExcluded`: ст. 254,
/// ч. 3, п. 3.1; `Key::TaxLeftMicroCode`: ст. 267, ч. 5, п. 2.1), а из записи
/// берёт только день начала: запись с другим основанием — повод поправить
/// и строку окна.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exclusion {
    /// Коды, как их пишет закон: раздел (`69`) или группа (`78.2`)
    /// (`model::activity::is_law_prefix`).
    pub codes: Vec<String>,
    /// Классификатор, в редакции которого закон назвал коды: в другой у тех
    /// же цифр бывает другой смысл (`model::activity`, «Риск»).
    pub classifier: String,
    pub from: Date,
    /// `deserialize_with` делает ключ обязательным (шапка модуля): без него
    /// serde подставил бы `None` за пропавший ключ.
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for Exclusion {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Об одном — если коды пересекаются: `69` и `69`, `78` и `78.2`.
    /// Записи кодов закона — одной формы (`usable`), и начало строки
    /// здесь — начало кода.
    fn same_subject(&self, other: &Self) -> bool {
        self.codes.iter().any(|code| {
            other.codes.iter().any(|another| {
                code.starts_with(another.as_str()) || another.starts_with(code.as_str())
            })
        })
    }

    fn usable(&self) -> bool {
        self.classifier == activity::CLASSIFIER
            && !self.codes.is_empty()
            && self.codes.iter().all(|code| activity::is_law_prefix(code))
    }
}

/// Кто платит соцплатёж накопительной пенсии по закону, а кто — по своему
/// выбору (`tax::annual`).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundedPension {
    /// Родившиеся в этот день и позже платят обязательно; раньше — только
    /// если подали заявление о выборе пенсионного фонда.
    pub mandatory_born_from: Date,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for FundedPension {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Граница одна на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Граница — 1 января: профиль хранит только год рождения
    /// (`model::profile::Person`).
    fn usable(&self) -> bool {
        self.mandatory_born_from.month() == 1 && self.mandatory_born_from.day() == 1
    }
}

/// Ставка строки таблицы НК, ст. 258, ч. 1 — и, у строк с вычетом расходов
/// (ч. 2–5), процент расходов и нижний предел (`tax::turnover`).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rate {
    /// Строка таблицы — вид дохода.
    pub kind: IncomeKind,
    /// Ставка — процент дохода.
    pub rate: Percent,
    /// Сколько процентов расходов квартала уменьшает налог; `None` —
    /// вычета нет, налог — ставка, умноженная на доход (ст. 260, ч. 1).
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub deduction: Option<Percent>,
    /// Нижний предел налога — процент дохода; есть ровно у строк с вычетом.
    #[serde(deserialize_with = "Option::deserialize")]
    pub floor: Option<Percent>,
    pub from: Date,
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for Rate {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Об одном — если о той же строке.
    fn same_subject(&self, other: &Self) -> bool {
        self.kind == other.kind
    }

    /// Ставка больше нуля; вычет и нижний предел — вместе или никак;
    /// предел ниже ставки — иначе вычет не применялся бы никогда.
    fn usable(&self) -> bool {
        let rate = self.rate.hundredths() > 0;
        match (self.deduction, self.floor) {
            (None, None) => rate,
            (Some(deduction), Some(floor)) => {
                rate && deduction.hundredths() > 0 && floor < self.rate
            }
            (Some(_), None) | (None, Some(_)) => false,
        }
    }
}

/// Список видов деятельности высоких технологий — строка 8 таблицы ст. 258,
/// ч. 1 (`tax::turnover::kind_of`): по коду закон узнаёт только её.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HighTech {
    /// Коды, как их пишет список: подкласс `62.01.0`, без буквы раздела
    /// (`model::activity::is_law_prefix`).
    pub codes: Vec<String>,
    /// Классификатор, в редакции которого список назвал коды (как
    /// у [`Exclusion::classifier`]).
    pub classifier: String,
    pub from: Date,
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl HighTech {
    /// В списке ли код.
    pub fn contains(&self, code: &ActivityCode) -> bool {
        self.codes.iter().any(|prefix| code.starts_with(prefix))
    }
}

impl Rule for HighTech {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Список один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.classifier == activity::CLASSIFIER
            && !self.codes.is_empty()
            && self.codes.iter().all(|code| activity::is_law_prefix(code))
    }
}

/// Порог оборота всех видов за год: налога с оборота (НК, ст. 254, ч. 2;
/// ст. 255, ч. 1, п. 2; ст. 59, ч. 1, п. 5) и, в записях `micro_threshold`,
/// микропредпринимательства (ст. 267, ч. 3; ст. 268, ч. 1, п. 2; задача 100).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Threshold {
    /// Порог в драмах: оборот больше него — не плательщик налога с оборота.
    pub amount: i64,
    pub from: Date,
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for Threshold {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Порог один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.amount > 0
    }
}

/// Какой расход книги идёт в вычет (НК, ст. 258, ч. 6; ст. 55, ч. 2, 12 и 13;
/// `tax::turnover`): документ продавца (`model::ledger::Proof`) и вид
/// расхода (`Nature`).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expenses {
    /// Документы, которыми подтверждается любой вычитаемый расход: расчётные
    /// документы ст. 55, ч. 2, п. 1–5, и иные документы ч. 13.
    pub proofs: Vec<Proof>,
    /// Виды расхода, которым хватает одного платёжного документа банка
    /// (`Proof::BankPayment`; ст. 55, ч. 12).
    pub payment_only: Vec<Nature>,
    /// Виды расхода, которые в вычет не идут ни с каким документом
    /// (ст. 258, ч. 6, п. 2).
    pub excluded: Vec<Nature>,
    pub from: Date,
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for Expenses {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Правило одно на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Документы есть; платёж банка и «документа нет» — не среди них:
    /// платёжу отведён свой список, а без документа вычета нет; вид
    /// расхода не стоит и среди тех, кому хватает платежа, и среди
    /// исключённых; повторов нет.
    fn usable(&self) -> bool {
        let unique = |list: &[Nature]| list.iter().enumerate().all(|(i, a)| !list[..i].contains(a));
        let proofs_unique = self
            .proofs
            .iter()
            .enumerate()
            .all(|(i, a)| !self.proofs[..i].contains(a));
        !self.proofs.is_empty()
            && proofs_unique
            && !self.proofs.contains(&Proof::BankPayment)
            && !self.proofs.contains(&Proof::None)
            && unique(&self.payment_only)
            && unique(&self.excluded)
            && !self
                .payment_only
                .iter()
                .any(|nature| self.excluded.contains(nature))
    }
}

/// Перенос вычета на целые кварталы — запись `turnover_carry`: её ищут по
/// первому дню квартала.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carry {
    /// У каких строк мог быть перенос на начало квартала (`tax::opening`): его
    /// человек берёт из расчётов до программы. С кварталов 2025 года — у всех
    /// строк с вычетом (НК, ст. 258, ч. 7), а из расчётов до 2025 года —
    /// только у торговли (ՀՕ-285-Ն, ст. 16, ч. 3).
    pub kinds: Vec<IncomeKind>,
    /// Кончается ли перенос, когда ИП уходит с налога с оборота на общий
    /// режим или в микропредпринимательство и потом возвращается: «Սույն մասով
    /// սահմանված դրույթը չի կիրառվում…» (ст. 258, ч. 7, последнее предложение,
    /// с 2027-01-01: ՀՕ-545-Ն, ст. 12, п. 2). Ключа нет — закон этих лет о
    /// возвращении молчит.
    #[serde(default)]
    pub ends_on_return: bool,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for Carry {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Правило одно на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        whole_quarters(&self.kinds, self.from, self.until)
    }
}

/// Строки есть и не повторяются, дни — целые кварталы.
fn whole_quarters(kinds: &[IncomeKind], from: Date, until: Option<Date>) -> bool {
    let unique = kinds
        .iter()
        .enumerate()
        .all(|(i, a)| !kinds[..i].contains(a));
    let quarters = from.quarter().first_day() == from
        && until.is_none_or(|until| until.quarter().last_day() == until);
    !kinds.is_empty() && unique && quarters
}

/// Строки налога на целые кварталы — запись `turnover_place`: её ищут по
/// первому дню квартала.
///
/// `turnover_place` — у каких строк правило квартала зависело от места
/// деятельности, а места программа не спрашивает (`tax::turnover`, шапка):
/// общепит только вне Еревана до 2026 года — прежняя редакция кодекса
/// (ՀՕ-285-Ն, ст. 16, ч. 6; форма 299-Ն, раздел 8).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarterKinds {
    /// Строки налога.
    pub kinds: Vec<IncomeKind>,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for QuarterKinds {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Правило одно на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        whole_quarters(&self.kinds, self.from, self.until)
    }
}

/// Строка налога в форме расчёта налога с оборота ([`TurnoverForm`]).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormLine {
    /// Строка налога — вид дохода (таблица НК, ст. 258, ч. 1).
    pub kind: IncomeKind,
    /// Раздел расчёта — у строки с вычетом расходов: `5`; `None` — своего
    /// раздела у строки нет, только строка сводки. Ключ обязателен, как
    /// у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub section: Option<String>,
    /// Строка сводки: доход [Ա], ставка [Բ] и налог [Գ] — `11`.
    pub row: String,
}

/// Поля раздела строки с вычетом — номером внутри раздела: поле `4.1`
/// раздела `5` — это `5.4.1`. Разделы строк с вычетом устроены одинаково
/// (приказ 299-Ն, прил. 1, п. 6–60), а поле, которого запись не назвала,
/// не разберётся: новая форма с другими полями не пройдёт молча.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionFields {
    /// Доход квартала (x.1).
    pub income: String,
    /// Ставка (x.2) — её форма ставит сама.
    pub rate: String,
    /// Налог по ставке (x.3).
    pub gross: String,
    /// Прямые расходы (x.4.1).
    pub direct: String,
    /// Сбытовые и административные расходы (x.4.2).
    pub overhead: String,
    /// Расходы всего (x.4).
    pub expenses: String,
    /// Процент расходов (x.5) — его форма ставит сама.
    pub percent: String,
    /// Уменьшение налога за расходы квартала (x.6).
    pub current: String,
    /// Перенос с прошлых кварталов (x.7).
    pub carry_in: String,
    /// Уменьшение всего (x.8).
    pub total: String,
    /// Нижний предел налога (x.9).
    pub floor: String,
    /// Налог к уплате (x.10).
    pub tax: String,
    /// Перенос на следующие кварталы (x.11).
    pub carry_out: String,
}

impl SectionFields {
    /// Все номера — по порядку формы.
    fn list(&self) -> [&str; 13] {
        [
            &self.income,
            &self.rate,
            &self.gross,
            &self.direct,
            &self.overhead,
            &self.expenses,
            &self.percent,
            &self.current,
            &self.carry_in,
            &self.total,
            &self.floor,
            &self.tax,
            &self.carry_out,
        ]
    }
}

/// Номера полей формы расчёта налога с оборота (`tax::report`, задача 24):
/// у какой строки налога какой раздел формы и какая строка сводки.
///
/// Номера — данные, а не код: форму меняет приказ ՊԵԿ вместе с законом,
/// и новая форма — новая запись. Запись — об отчётных периодах, как у
/// гербового сбора: форму подают «за отчётные периоды после» дня своего
/// приказа (приказ 1430-Ն, п. 2), поэтому её дни — целые кварталы.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnoverForm {
    /// Строки налога, которые знает форма.
    pub lines: Vec<FormLine>,
    /// Поля раздела строки с вычетом.
    pub fields: SectionFields,
    /// Строка «Итого» сводки: доход и налог всех строк.
    pub total: String,
    /// Строка дохода по всем видам деятельности.
    pub turnover: String,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl TurnoverForm {
    /// Место строки налога `kind` в форме; `None` — форма её не знает.
    pub fn line(&self, kind: IncomeKind) -> Option<&FormLine> {
        self.lines.iter().find(|line| line.kind == kind)
    }
}

/// Номер поля формы, как его пишет приказ: числа без нулей впереди через
/// точку — `5`, `4.1`, `11`. Опечатка вроде `5.` или `05` дала бы поле,
/// которого в форме нет.
fn form_number(text: &str) -> bool {
    text.split('.').all(|part| {
        !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()) && !part.starts_with('0')
    })
}

impl Rule for TurnoverForm {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Форма одна на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Строки налога есть, каждая — по разу; номера — числа через точку,
    /// а у разделов и строк сводки, итога и оборота — без точки, как пункты
    /// формы, и все разные, поля раздела — тоже; дни — целые кварталы.
    fn usable(&self) -> bool {
        let mut points: Vec<&str> = self
            .lines
            .iter()
            .flat_map(|line| {
                line.section
                    .as_deref()
                    .into_iter()
                    .chain([line.row.as_str()])
            })
            .collect();
        points.extend([self.total.as_str(), self.turnover.as_str()]);
        let fields = self.fields.list();
        let unique = |list: &[&str]| list.iter().enumerate().all(|(i, a)| !list[..i].contains(a));
        let kinds = self
            .lines
            .iter()
            .enumerate()
            .all(|(i, a)| !self.lines[..i].iter().any(|b| b.kind == a.kind));
        let quarters = self.from.quarter().first_day() == self.from
            && self
                .until
                .is_none_or(|until| until.quarter().last_day() == until);
        !self.lines.is_empty()
            && kinds
            && points
                .iter()
                .all(|point| form_number(point) && !point.contains('.'))
            && fields.iter().all(|field| form_number(field))
            && unique(&points)
            && unique(&fields)
            && quarters
    }
}

/// День года, следующего за годом платежа, — срок годового платежа: «до
/// 20 апреля следующего года» — `{"month":4,"day":20}`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NextYearDay {
    pub month: u8,
    pub day: u8,
}

impl NextYearDay {
    /// Этот день в году после `year`; `None` — календарь кончился.
    pub fn after(self, year: u16) -> Option<Date> {
        Date::new(year.checked_add(1)?, self.month, self.day)
    }

    /// Есть ли такой день в каждом году: 29 февраля — не в каждом,
    /// а 2023-й — не високосный.
    fn usable(self) -> bool {
        Date::new(2023, self.month, self.day).is_some()
    }
}

/// Фиксированный платёж ИП на налоге с оборота за каждый месяц года
/// (`tax::annual`): налог на прибыль и соцплатёж. Платится за год одной
/// суммой — до дня `due` следующего года.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Monthly {
    /// Сумма за месяц, драмы.
    pub monthly: i64,
    /// Срок уплаты за год.
    pub due: NextYearDay,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for Monthly {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Сумма одна на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.monthly > 0 && self.due.usable()
    }
}

/// Ступень шкалы гербового сбора: база до `up_to` драмов включительно —
/// `amount` драмов.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Верхняя граница базы, включительно; `None` — без границы: последняя
    /// ступень. Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub up_to: Option<i64>,
    /// Сбор, драмы.
    pub amount: i64,
}

/// Гербовый сбор ИП на налоге с оборота за год (`tax::annual`): ступени
/// по обороту года — так, как их пишет закон, — и срок уплаты.
///
/// Запись — об отчётном годе: её период — годы, к обязательствам которых
/// она применяется, а не дни, когда действовала редакция закона. Новая
/// шкала для ИП вступила 2026-01-01, хотя в сводной редакции стоит
/// с 25.12.2025 — с этого дня она действует только для работников (закон
/// ՀՕ-477-Ն, ст. 2).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StampDuty {
    /// Ступени по возрастанию границы; у последней границы нет.
    pub steps: Vec<Step>,
    /// Срок уплаты за год.
    pub due: NextYearDay,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl StampDuty {
    /// Номер ступени для базы `base` драмов.
    pub fn step(&self, base: i64) -> Option<usize> {
        self.steps
            .iter()
            .position(|step| step.up_to.is_none_or(|up_to| base <= up_to))
    }
}

impl Rule for StampDuty {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Шкала одна на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Ступени есть; границы растут, а без границы — только последняя;
    /// сборы больше нуля; срок есть в каждом году.
    fn usable(&self) -> bool {
        let Some((last, rest)) = self.steps.split_last() else {
            return false;
        };
        let bounds: Option<Vec<i64>> = rest.iter().map(|step| step.up_to).collect();
        let rising = bounds.is_some_and(|bounds| {
            bounds.first().is_none_or(|first| *first >= 0)
                && bounds.windows(2).all(|pair| pair[0] < pair[1])
        });
        rising
            && last.up_to.is_none()
            && self.steps.iter().all(|step| step.amount > 0)
            && self.due.usable()
    }
}

/// Как платится взнос медстраховки за год (`HealthInsurance::by`). В файле —
/// `{"year":{"income_over":2400000,"due":"2026-07-20"}}` или
/// `{"month":{"due_day":20}}`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum HealthBy {
    /// За год одной суммой — годовая ставка, двенадцать месячных, — до дня
    /// `due`; платит ИП, у которого оборот прошлого года по расчётам налога
    /// с оборота больше `income_over` драмов.
    Year { income_over: i64, due: Date },
    /// Помесячно — до числа `due_day` месяца, следующего за месяцем.
    Month { due_day: u8 },
}

/// Взнос всеобщей медстраховки ИП за год (`tax::annual`).
///
/// Закон вступает для ИП по частям (ст. 45, ч. 1, п. 5 и 6): с дня
/// `starts`, а у того, чья деятельность в этот день остановлена, — с месяца
/// после возобновления. Запись, как и у гербового сбора, — об отчётном
/// годе.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HealthInsurance {
    /// Взнос за месяц, драмы.
    pub monthly: i64,
    /// С какого возраста взнос за гражданина-резидента платит государство.
    pub state_pays_from_age: u8,
    /// С какого дня закон действует для ИП этой записи.
    pub starts: Date,
    pub by: HealthBy,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for HealthInsurance {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Взнос один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Взнос и возраст больше нуля; порог не отрицательный; число месяца
    /// есть в каждом месяце.
    fn usable(&self) -> bool {
        let by = match self.by {
            HealthBy::Year { income_over, .. } => income_over >= 0,
            HealthBy::Month { due_day } => (1..=28).contains(&due_day),
        };
        self.monthly > 0 && self.state_pays_from_age > 0 && by
    }
}

/// День года — срок, который каждый год приходится на одно число:
/// «до 20 февраля данного года» — `{"month":2,"day":20}`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YearDay {
    pub month: u8,
    pub day: u8,
}

impl YearDay {
    /// Этот день в году `year`.
    pub fn of(self, year: u16) -> Option<Date> {
        Date::new(year, self.month, self.day)
    }

    /// Есть ли такой день в каждом году: 29 февраля — не в каждом.
    fn usable(self) -> bool {
        Date::new(2023, self.month, self.day).is_some()
    }
}

/// Срок расчёта и налога с оборота за квартал (`tax::deadlines`): число
/// `day` месяца, следующего за кварталом.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnoverDue {
    pub day: u8,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for TurnoverDue {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Срок один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Число есть в каждом месяце: не позже 28-го.
    fn usable(&self) -> bool {
        (1..=28).contains(&self.day)
    }
}

/// Запрет на оба режима — налог с оборота и микропредпринимательство — по акту
/// ՊԵԿ о некоторых нарушениях (НК, ст. 254, ч. 3, п. 9–12 и ст. 267, ч. 5,
/// п. 13–16: нарушения ст. 408, 410, 412, 415 и 416, у трёх из них —
/// повторные). Актов программа не знает и по записи ничего не считает: окно и
/// страница о налоге берут из неё день и источник своих слов
/// (`Key::RegimeBans`; решение человека 2027-01-01, KV-188).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegimeBan {
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for RegimeBan {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Запрет один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Значения у записи нет — применять нечего.
    fn usable(&self) -> bool {
        true
    }
}

/// Срок заявления о налоге с оборота на год (`tax::deadlines`): день `due`
/// того же года, а у нового ИП и у того, кто остановил деятельность до
/// этого дня, — через `after_days` дней после дня учёта или возобновления.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnoverApplication {
    pub due: YearDay,
    pub after_days: u8,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for TurnoverApplication {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Срок один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.due.usable() && self.after_days > 0
    }
}

/// Всеобщая декларация о доходах за отчётный год (`tax::deadlines`):
/// последний день — день `due` следующего года. Подают резиденты —
/// граждане Армении на 31 декабря отчётного года, кроме несовершеннолетних
/// (НК, ст. 156, ч. 4.1); доход ИП подоходным налогом не облагается (ст.
/// 141, ч. 1, п. 1), но декларацию гражданин подаёт всё равно. Запись, как
/// у гербового сбора, — об отчётном годе.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncomeDeclaration {
    pub due: NextYearDay,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for IncomeDeclaration {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Срок один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.due.usable()
    }
}

/// Отчёт микропредприятия об обороте за год (`tax::deadlines`, задача 100):
/// последний день — день `due` следующего года (НК, ст. 270, ч. 1). Не
/// подаёт его ИП, который микропредприятие только по видам приложения 3
/// к кодексу (там же), — а знать это программе не из чего, и окно говорит
/// словами. Запись — об отчётном годе, как у декларации.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MicroReport {
    pub due: NextYearDay,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for MicroReport {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Срок один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.due.usable()
    }
}

/// Подоходный налог с зарплаты работника (`tax::payroll`, задача 131): ставка
/// (НК, ст. 150, ч. 1 — 20 % с 2023 года), его исчисляет и удерживает
/// налоговый агент — организация и ԱՁ, выплачивающие доход (ст. 29, ч. 1;
/// ст. 152, ч. 1), отчётный период — месяц (ст. 151, ч. 1), расчёт и уплата —
/// до числа `due_day` следующего месяца включительно (ст. 156, ч. 1; ст. 158,
/// ч. 1). В тот же месячный расчёт идут соцплатёж и гербовый сбор
/// работника (ст. 156, ч. 1; ՀՕ-244-Ն, ст. 7, ч. 2; ՀՕ-245-Ն, ст. 14) — их
/// срок тот же. Запись — о месяце, за который начислена зарплата. По закону,
/// сверено по тексту arlis 230455 2026-12-08.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollTax {
    pub rate: Percent,
    /// Число месяца после отчётного — последний день расчёта и уплаты.
    pub due_day: u8,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for PayrollTax {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Ставка одна на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Ставка больше нуля, срок — число, которое есть в каждом месяце.
    fn usable(&self) -> bool {
        self.rate.hundredths() > 0 && (1..=28).contains(&self.due_day)
    }
}

/// Соцплатёж работника — участника накопительной пенсии (`tax::payroll`,
/// задача 131; закон ՀՕ-244-Ն, по закону, сверено по тексту arlis 224823
/// 2026-12-08). Обязательный участник — родившийся с 1974-01-01 (ст. 5,
/// ч. 1, п. 1) — до пенсионного возраста платит `rate` с зарплаты не больше
/// `threshold` драмов в месяц, а с большей — `high_rate` минус `high_minus`
/// драмов (ст. 6, ч. 2, п. 1). Вступивший по заявлению (родившийся раньше,
/// ст. 5, ч. 1, п. 2) и достигший пенсионного возраста — `flat_rate` (ст. 6,
/// ч. 3, п. 1). С части зарплаты сверх `cap_wages` минимальных месячных
/// зарплат (`MinimumWage`) соцплатёж не исчисляется (ст. 6, ч. 6–7).
/// Исчисляет и перечисляет агент в сроки подоходного налога (ст. 7, ч. 1–2).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollSocial {
    pub rate: Percent,
    pub threshold: i64,
    pub high_rate: Percent,
    pub high_minus: i64,
    pub flat_rate: Percent,
    pub cap_wages: u8,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for PayrollSocial {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Правило одно на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Порог и вычет не отрицательные, а на пороге обе ступени сходятся:
    /// `high_rate` от порога минус `high_minus` — то же, что `rate` от него.
    /// Иначе соцплатёж прыгал бы на последнем драме порога — запись с такой
    /// опечаткой не вливается.
    fn usable(&self) -> bool {
        self.threshold > 0
            && self.high_minus >= 0
            && self.cap_wages > 0
            && self.high_rate.of(self.threshold) - self.high_minus == self.rate.of(self.threshold)
    }
}

/// Минимальная месячная зарплата (закон ՀՕ-66-Ն, ст. 1; 75 000 ֏ с 2023 года —
/// ՀՕ-501-Ն; по закону, сверено по тексту arlis 172160 2026-12-08): из неё —
/// предел базы соцплатежа (`PayrollSocial::cap_wages`).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MinimumWage {
    /// Драмы в месяц.
    pub monthly: i64,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for MinimumWage {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Минимум один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.monthly > 0
    }
}

/// Гербовый (военный) сбор с зарплаты работника за месяц (`tax::payroll`,
/// задача 131): ступени по зарплате месяца (закон ՀՕ-245-Ն, ст. 12, ч. 1,
/// п. 1; база — ст. 9, ч. 1, п. 5, «ա»), платит работник — резидент по
/// трудовому договору (ст. 11, ч. 1, п. 1), только через агента, который
/// удерживает сбор из дохода месяца и перечисляет до 20-го следующего
/// (ст. 13, ч. 1; ст. 14, ч. 1–3). Шкала 1 000 / 15 000 ֏ — с 2026 года
/// (ՀՕ-477-Ն, ст. 2; для зарплат от 200 001 ֏ — с декабря 2025 года). По
/// закону, сверено по тексту arlis 230046 и 218648 2026-12-08. Запись — о
/// месяце зарплаты.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollStamp {
    /// Ступени по возрастанию границы; у последней границы нет.
    pub steps: Vec<Step>,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl PayrollStamp {
    /// Сбор с зарплаты `gross` драмов за месяц; `None` — ступеней нет (запись
    /// с ними не вливается).
    pub fn of(&self, gross: i64) -> Option<i64> {
        self.steps
            .iter()
            .find(|step| step.up_to.is_none_or(|up_to| gross <= up_to))
            .map(|step| step.amount)
    }
}

impl Rule for PayrollStamp {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Шкала одна на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Ступени есть; границы растут, а без границы — только последняя;
    /// сборы больше нуля.
    fn usable(&self) -> bool {
        let Some((last, rest)) = self.steps.split_last() else {
            return false;
        };
        let bounds: Option<Vec<i64>> = rest.iter().map(|step| step.up_to).collect();
        let rising = bounds.is_some_and(|bounds| {
            bounds.first().is_none_or(|first| *first >= 0)
                && bounds.windows(2).all(|pair| pair[0] < pair[1])
        });
        rising && last.up_to.is_none() && self.steps.iter().all(|step| step.amount > 0)
    }
}

/// Ступень взноса медстраховки работника ([`PayrollHealth`]): до зарплаты
/// `up_to` включительно — сколько удерживают из зарплаты и сколько платит за
/// свой счёт работодатель, драмы; остальное до полной ставки платит
/// государство.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PremiumStep {
    /// Ключ обязателен, как у [`Exclusion::until`]: последняя ступень —
    /// `null`.
    #[serde(deserialize_with = "Option::deserialize")]
    pub up_to: Option<i64>,
    pub withheld: i64,
    pub employer: i64,
}

/// Взнос медстраховки работника за месяц (`tax::payroll`, KV-148; по закону
/// ՀՕ-459-Ն в редакции ՀՕ-500-Ն, сверено по тексту arlis 235730
/// 2026-12-29, и по ответу ՊԵԿ ԿՊ//3-3/17289-2026, вопрос 4). Запись — о месяце
/// зарплаты. Кто сколько платит, решает не только зарплата, но и то, с каких
/// пор работник застрахован (`model::payroll::Insured`):
///
/// - `first` — впервые с зарплаты за декабрь 2026 года или позже (ст. 45,
///   ч. 1, п. 6 «ա»; ст. 46, ч. 9.1, 9.3): 2 000 ֏ из зарплаты и 4 400 ֏
///   работодатель при зарплате до 200 000 ֏, 4 800 ֏ — до 500 000 ֏, выше —
///   вся ставка;
/// - `before` — раньше, по зарплате больше 200 000 ֏ у одного работодателя
///   (ст. 45, ч. 1, п. 3, 4): за декабрь 2026 года — 4 800 ֏ при зарплате до
///   500 000 ֏ (ст. 46, ч. 9), с января 2027 года — вся ставка при любой
///   (ч. 9.2).
///
/// Слово «удерживают» закон говорит только о 2 000 и 4 800 ֏ ч. 9.1; что из
/// зарплаты и 4 800 ֏ ч. 9, и вся ставка, — прочтение программы: своими
/// средствами работодатель платит, когда зарплаты нет или её не хватает (ст. 15,
/// ч. 10, п. 1; ст. 46, ч. 20, 20.3), а иначе — только если сам захочет (ст. 14,
/// ч. 9). Ст. 14, ч. 3 и ст. 15, ч. 10 действуют с 2027 года (ст. 45, ч. 1,
/// п. 8), а за декабрь 2026 года — ч. 20 и 20.3 ст. 46.
///
/// Для месяцев до декабря 2026 года записи нет: взнос платили не все
/// и 12 месяцев подряд, что бы ни стало с зарплатой, — программа его не
/// считает.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollHealth {
    /// Ставка за месяц, драмы (ст. 13, ч. 1).
    pub rate: i64,
    pub first: Vec<PremiumStep>,
    pub before: Vec<PremiumStep>,
    /// Вносят ли взнос в месячный расчёт агента: за 2026 год — нет (ст. 46,
    /// ч. 14), с 2027 — да (ст. 15, ч. 1).
    pub in_return: bool,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl PayrollHealth {
    /// Ступень шкалы `steps` для зарплаты `gross`.
    pub fn step(steps: &[PremiumStep], gross: i64) -> Option<PremiumStep> {
        steps
            .iter()
            .copied()
            .find(|step| step.up_to.is_none_or(|up_to| gross <= up_to))
    }
}

impl Rule for PayrollHealth {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Взнос один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Ступени растут, последняя — без верха, и доли вместе не больше ставки;
    /// дни — целые месяцы: взнос — за месяц.
    fn usable(&self) -> bool {
        let sound = |steps: &[PremiumStep]| {
            let rising = steps
                .windows(2)
                .all(|pair| match (pair[0].up_to, pair[1].up_to) {
                    (Some(low), Some(high)) => low < high,
                    (Some(_), None) => true,
                    (None, _) => false,
                });
            let whole = steps.last().is_some_and(|step| step.up_to.is_none())
                && steps[0].up_to.is_none_or(|up_to| up_to > 0);
            let shares = steps.iter().all(|step| {
                step.withheld > 0
                    && step.employer >= 0
                    && step
                        .withheld
                        .checked_add(step.employer)
                        .is_some_and(|sum| sum <= self.rate)
            });
            rising && whole && shares
        };
        let months = self.from.day() == 1
            && self
                .until
                .is_none_or(|until| until.last_of_month() == until);
        self.rate > 0 && sound(&self.first) && sound(&self.before) && months
    }
}

/// Как приказ называет месячный расчёт агента — от этого слова срока
/// (`deadlines::Kind::Payroll`). Расширяется, смысл вариантов не меняется
/// (Правило 2). В файле — `"stamp"`, `"other"`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayrollTitle {
    /// «Եկամտային հարկի, սոցիալական և դրոշմանիշային վճարների ամսական
    /// հաշվարկ» — с отчётных периодов 2026 года (приказ N 1436-Ն, п. 3).
    Stamp,
    /// «Եկամտային հարկի, սոցիալական և պարտադիր այլ վճարների ամսական
    /// հաշվարկ» — с отношений после 1 декабря 2026 года (приказ N 727-Ն,
    /// п. 1, пп. 2; п. 2): в расчёт вошёл взнос медстраховки работника.
    Other,
}

/// Графы работника в разделе I месячного расчёта — строка на работника
/// (приложение N 1 приказа N 300-Ն, пп. 2–12 порядка заполнения).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollColumns {
    /// Зарплата и приравненные к ней выплаты, начисленные за месяц (1.6).
    pub salary: String,
    /// Подоходный налог (1.13): его вписывает агент.
    pub income_tax: String,
    /// Соцплатёж (1.14) — система заполняет сама.
    pub social: String,
    /// Гербовый сбор (1.14.1) — система заполняет сама.
    pub stamp: String,
    /// Взнос медстраховки (1.14.2) — система заполняет сама; `None` — графы
    /// в этой редакции нет. Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub health: Option<String>,
    /// Фактически отработанные часы месяца (1.15) — их программа не знает.
    pub hours: String,
}

impl PayrollColumns {
    /// Все номера граф — по порядку формы.
    fn list(&self) -> Vec<&str> {
        let mut list = vec![
            self.salary.as_str(),
            &self.income_tax,
            &self.social,
            &self.stamp,
        ];
        list.extend(self.health.as_deref());
        list.push(&self.hours);
        list
    }
}

/// Строка раздела II — доход иностранца или лица без гражданства без статуса
/// проживания по трудовому договору: в раздел I он не идёт (НК, ст. 156,
/// ч. 1 — о нём только сводные данные), а одна строка кода на всех таких
/// работников.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollForeigners {
    /// Номер графы кода дохода и гражданства (2.1).
    pub column: String,
    /// Код дохода и гражданства в ней — цифры, как в таблице приказа (115).
    pub code: String,
    /// Общая сумма дохода (2.2).
    pub income: String,
    /// Ставка (2.3).
    pub rate: String,
    /// Число получателей (2.4) — в расчёте не участвует.
    pub count: String,
    /// Подоходный налог (2.5).
    pub tax: String,
}

/// Раздел III — сводные данные месяца; их система заполняет сама.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollSummary {
    /// Подоходный налог исчисленный (3.1 = 1.13 + 2.5).
    pub income_tax: String,
    /// Подоходный налог к уплате (3.4): пособий программа не знает, и он тот
    /// же, что исчисленный.
    pub income_tax_due: String,
    /// Соцплатёж к уплате (3.5 = 1.14).
    pub social: String,
    /// Гербовый сбор к уплате (3.6 = 1.14.1).
    pub stamp: String,
    /// Взнос медстраховки к уплате (3.7 = 1.14.2); `None` — графы нет.
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub health: Option<String>,
}

impl PayrollSummary {
    /// Все номера граф — по порядку формы.
    fn list(&self) -> Vec<&str> {
        let mut list = vec![
            self.income_tax.as_str(),
            &self.income_tax_due,
            &self.social,
            &self.stamp,
        ];
        list.extend(self.health.as_deref());
        list
    }
}

/// Номера граф месячного расчёта агента (`tax::payroll::Numbers`, задача 148,
/// этап 5в): форма — приложение N 1 приказа председателя ՊԵԿ N 300-Ն (по
/// приказу, сверено по тексту arlis 2026-12-10 — шапки записей файла).
/// Упрощённый расчёт приложения N 2 — не этот: его подаёт сам работник за
/// доход от работодателя, освобождённого от обязанностей агента
/// международным договором (НК, ст. 151, ч. 2; ст. 156, ч. 4, п. 1), а не ИП
/// или ՍՊԸ, который платит зарплату.
///
/// Номера — данные, а не код, как у формы налога с оборота
/// ([`TurnoverForm`]): форму меняет приказ ՊԵԿ, и новая редакция — новая
/// запись. Запись — о месяце зарплаты, поэтому её дни — целые месяцы.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollForm {
    /// Как названа форма в этой редакции.
    pub title: PayrollTitle,
    /// Графы работника — раздел I.
    pub employee: PayrollColumns,
    /// Строка иностранцев без статуса проживания — раздел II.
    pub foreigners: PayrollForeigners,
    /// Сводные данные — раздел III.
    pub summary: PayrollSummary,
    /// Число свободных рабочих мест на день подачи (1.20) — его программа не
    /// знает.
    pub vacancies: String,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for PayrollForm {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Форма одна на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Номера граф — числа через точку и все разные, код раздела II — цифры
    /// без точки; графа медстраховки — в разделах I и III вместе или нигде;
    /// дни — целые месяцы: расчёт — за месяц.
    fn usable(&self) -> bool {
        let foreigners = &self.foreigners;
        let mut numbers = self.employee.list();
        numbers.extend(self.summary.list());
        numbers.extend([
            foreigners.column.as_str(),
            &foreigners.income,
            &foreigners.rate,
            &foreigners.count,
            &foreigners.tax,
            &self.vacancies,
        ]);
        let unique = numbers
            .iter()
            .enumerate()
            .all(|(i, a)| !numbers[..i].contains(a));
        let code = !foreigners.code.is_empty()
            && foreigners.code.bytes().all(|byte| byte.is_ascii_digit());
        let health = self.employee.health.is_some() == self.summary.health.is_some();
        let months = self.from.day() == 1
            && self
                .until
                .is_none_or(|until| until.last_of_month() == until);
        numbers.iter().all(|number| form_number(number)) && unique && code && health && months
    }
}

/// Годовой расчёт налога на прибыль (`tax::deadlines`, задача 148):
/// последний день — день `due` следующего года (НК, ст. 134, ч. 1: «մինչև
/// հաշվետու ժամանակաշրջանին հաջորդող հարկային տարվա ապրիլի 20-ը ներառյալ»;
/// по закону, сверено по тексту arlis 230455 и 219122 2026-12-08). Срок —
/// у ՍՊԸ за год, в котором оно ушло с налога с оборота: с дня ухода оно —
/// плательщик налога на прибыль (ст. 103, ч. 1, п. 1). За год целиком на
/// налоге с оборота расчёта нет: такое ՍՊԸ — не плательщик налога на прибыль
/// (ст. 253, ч. 2; ответ ՊԵԿ ԿՊ//3-3/17289-2026 от 26.12.2026, вопрос 1; до
/// 0.0.312 срок стоял на всякий случай). У ԱՁ его нет: налог на прибыль ԱՁ на
/// налоге с оборота — твёрдой суммой за месяц, без расчёта (ст. 125, ч. 3).
/// Запись — об отчётном годе, как у отчёта.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfitReturn {
    pub due: NextYearDay,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for ProfitReturn {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Срок один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    fn usable(&self) -> bool {
        self.due.usable()
    }
}

/// Когда выписать расчётный документ по услуге (`tax::settlement`, задача
/// 23): через `after_days` дней после дня оказания услуги, `0` — в тот же
/// день. Слова окна называют правило сами (`Key::SettleAbout`: день
/// окончания услуги, ст. 56, ч. 4; `Key::DocServiceDateHint`): запись
/// с другим числом дней или основанием — повод поправить и их.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementDue {
    pub after_days: u8,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for SettlementDue {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Срок один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Любое число дней, и ноль тоже: в тот же день.
    fn usable(&self) -> bool {
        true
    }
}

/// Перенос срока (`tax::deadlines`): последний день срока пришёлся на
/// нерабочий — срок кончается в следующий рабочий. Нерабочие — дни недели
/// `weekend` (по ISO 8601: понедельник — 1, воскресенье — 7), праздники
/// ([`Holidays`]) и дни, которые правительство объявило нерабочими
/// ([`DaysOff`]).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeadlineShift {
    pub weekend: Vec<u8>,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for DeadlineShift {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Правило одно на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Дни недели — от 1 до 7, без повторов, и рабочий день в неделе есть:
    /// иначе перенос не кончился бы никогда.
    fn usable(&self) -> bool {
        let unique = self
            .weekend
            .iter()
            .enumerate()
            .all(|(i, a)| !self.weekend[..i].contains(a));
        !self.weekend.is_empty()
            && self.weekend.len() < 7
            && unique
            && self.weekend.iter().all(|day| (1..=7).contains(day))
    }
}

/// Нерабочие дни закона о праздниках (`tax::deadlines`) — днями года: закон
/// называет их числом и месяцем, и праздник, выпавший на выходной, никуда не
/// переносится.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holidays {
    pub days: Vec<YearDay>,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Holidays {
    /// Праздник ли день `day`.
    pub fn contains(&self, day: Date) -> bool {
        self.days
            .iter()
            .any(|holiday| holiday.month == day.month() && holiday.day == day.day())
    }
}

impl Rule for Holidays {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Список один на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Дни есть, каждый — в каждом году, без повторов.
    fn usable(&self) -> bool {
        let unique = self
            .days
            .iter()
            .enumerate()
            .all(|(i, a)| !self.days[..i].contains(a));
        !self.days.is_empty() && unique && self.days.iter().all(|day| day.usable())
    }
}

/// Решение правительства о нерабочих днях года (`tax::deadlines`): дни `off`
/// — нерабочие, дни `work` — рабочие, хотя по календарю выходные.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DaysOff {
    pub off: Vec<Date>,
    pub work: Vec<Date>,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

impl Rule for DaysOff {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Об одном — если называют один и тот же день: два решения о разных
    /// днях действуют вместе.
    fn same_subject(&self, other: &Self) -> bool {
        self.off
            .iter()
            .chain(&self.work)
            .any(|day| other.off.contains(day) || other.work.contains(day))
    }

    /// Дни есть, каждый — в дни действия записи и только в одном списке,
    /// без повторов.
    fn usable(&self) -> bool {
        let days: Vec<Date> = self.off.iter().chain(&self.work).copied().collect();
        let unique = days.iter().enumerate().all(|(i, a)| !days[..i].contains(a));
        let period = self.period();
        !days.is_empty() && unique && days.iter().all(|day| period.contains(*day))
    }
}

/// Курс ЦБ какого дня берёт закон для суммы в валюте (`tax::cba`, задача
/// 43): с 2026-07-01 — опубликованный ЦБ в рабочий день, предыдущий дню
/// поставки (НК, ст. 16, ч. 1, п. 2, ч. 2, п. 1 в редакции ՀՕ-234-Ն).
/// Подсказку у поля курса окно даёт только по этой записи. Раньше закон брал
/// курс, опубликованный до 16:00 дня расчётного документа (ч. 1, п. 2 и 4,
/// ч. 2 в прежней редакции, arlis 226064), а час публикации в данных ЦБ не
/// записан — только день (Armenpress сообщает курс дня «сегодня» в 17:24
/// 2026-03-10 и в 17:27 2026-02-13, то есть он опубликован не позже; сверено
/// 2026-11-16), и записи до неё нет.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RateDay {
    pub day: RateDayKind,
    pub from: Date,
    /// Ключ обязателен, как у [`Exclusion::until`].
    #[serde(deserialize_with = "Option::deserialize")]
    pub until: Option<Date>,
    pub source: Source,
}

/// Какой день публикации курса берёт закон. Расширяется, а смысл
/// существующих вариантов не меняется; `match` — без `_`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RateDayKind {
    /// Опубликованный ЦБ в рабочий день, предыдущий дню поставки; рабочие
    /// дни — те же, что у переноса сроков (`deadline_shift`, `holidays`,
    /// `days_off`).
    PreviousWorkingDay,
}

impl Rule for RateDay {
    fn period(&self) -> Period {
        Period {
            from: self.from,
            until: self.until,
        }
    }

    fn source(&self) -> &Source {
        &self.source
    }

    /// Правило одно на всех: две записи — всегда об одном.
    fn same_subject(&self, _: &Self) -> bool {
        true
    }

    /// Вид дня программа знает весь: иначе запись не прочиталась бы.
    fn usable(&self) -> bool {
        true
    }
}

/// Правила страны — файл целиком.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    version: Version,
    turnover_exclusions: Vec<Exclusion>,
    funded_pension: Vec<FundedPension>,
    turnover_rates: Vec<Rate>,
    high_tech: Vec<HighTech>,
    turnover_threshold: Vec<Threshold>,
    micro_threshold: Vec<Threshold>,
    micro_exclusions: Vec<Exclusion>,
    /// Коды, похожие на виды, которым ст. 267, ч. 5, п. 1 и 2 закрывает
    /// микропредпринимательство: закон называет их словами, а не кодами
    /// (задача 101). Режим они не кончают — окно предупреждает.
    micro_doubts: Vec<Exclusion>,
    /// Акты ՊԵԿ, закрывающие оба режима (KV-188): только для слов.
    regime_bans: Vec<RegimeBan>,
    micro_application: Vec<TurnoverApplication>,
    micro_report: Vec<MicroReport>,
    /// Годовой расчёт налога на прибыль — срок ՍՊԸ (задача 148).
    profit_return: Vec<ProfitReturn>,
    /// Удержания с зарплаты работника (задача 131, этап 4 задачи 148).
    payroll_tax: Vec<PayrollTax>,
    payroll_social: Vec<PayrollSocial>,
    minimum_wage: Vec<MinimumWage>,
    payroll_stamp: Vec<PayrollStamp>,
    /// Взнос медстраховки работника (KV-148).
    payroll_health: Vec<PayrollHealth>,
    /// Номера граф месячного расчёта агента (задача 148, этап 5в).
    payroll_form: Vec<PayrollForm>,
    turnover_expenses: Vec<Expenses>,
    turnover_carry: Vec<Carry>,
    turnover_place: Vec<QuarterKinds>,
    turnover_form: Vec<TurnoverForm>,
    profit_tax: Vec<Monthly>,
    social_payment: Vec<Monthly>,
    stamp_duty: Vec<StampDuty>,
    health_insurance: Vec<HealthInsurance>,
    turnover_due: Vec<TurnoverDue>,
    turnover_application: Vec<TurnoverApplication>,
    income_declaration: Vec<IncomeDeclaration>,
    settlement_due: Vec<SettlementDue>,
    deadline_shift: Vec<DeadlineShift>,
    holidays: Vec<Holidays>,
    days_off: Vec<DaysOff>,
    rate_day: Vec<RateDay>,
}

/// Какая запись: список файла и номер в нём, с нуля.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct At {
    pub kind: &'static str,
    pub index: usize,
}

/// Почему файл правил не принят. Человек этих слов не видит: файл встроен
/// в сборку, и раньше людей их видит тест ядра.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RulesError {
    /// Не JSON, не те поля или типы, дата не из календаря, версия не
    /// `ГГГГ.N`, запись без источника. В строке — подробность разбора.
    Malformed(String),
    /// Источник не годится: акт без номера `…-Ն`, пустая статья, ссылка не
    /// на arlis.am или src.am.
    Unsourced(At),
    /// День конца раньше дня начала.
    Backwards(At),
    /// Значение программа применить не умеет (шапка модуля).
    Unusable(At),
    /// Две записи об одном действуют в один день.
    Overlap {
        kind: &'static str,
        first: usize,
        second: usize,
    },
}

impl Rules {
    /// Разобрать файл правил и проверить его (шапка модуля).
    pub fn parse(text: &str) -> Result<Self, RulesError> {
        let rules: Self =
            serde_json::from_str(text).map_err(|error| RulesError::Malformed(error.to_string()))?;
        check("turnover_exclusions", &rules.turnover_exclusions)?;
        check("funded_pension", &rules.funded_pension)?;
        check("turnover_rates", &rules.turnover_rates)?;
        check("high_tech", &rules.high_tech)?;
        check("turnover_threshold", &rules.turnover_threshold)?;
        check("micro_threshold", &rules.micro_threshold)?;
        check("micro_exclusions", &rules.micro_exclusions)?;
        check("micro_doubts", &rules.micro_doubts)?;
        check("regime_bans", &rules.regime_bans)?;
        check("micro_application", &rules.micro_application)?;
        check("micro_report", &rules.micro_report)?;
        check("profit_return", &rules.profit_return)?;
        check("payroll_tax", &rules.payroll_tax)?;
        check("payroll_social", &rules.payroll_social)?;
        check("minimum_wage", &rules.minimum_wage)?;
        check("payroll_stamp", &rules.payroll_stamp)?;
        check("payroll_health", &rules.payroll_health)?;
        check("payroll_form", &rules.payroll_form)?;
        check("turnover_expenses", &rules.turnover_expenses)?;
        check("turnover_carry", &rules.turnover_carry)?;
        check("turnover_place", &rules.turnover_place)?;
        check("turnover_form", &rules.turnover_form)?;
        check("profit_tax", &rules.profit_tax)?;
        check("social_payment", &rules.social_payment)?;
        check("stamp_duty", &rules.stamp_duty)?;
        check("health_insurance", &rules.health_insurance)?;
        check("turnover_due", &rules.turnover_due)?;
        check("turnover_application", &rules.turnover_application)?;
        check("income_declaration", &rules.income_declaration)?;
        check("settlement_due", &rules.settlement_due)?;
        check("deadline_shift", &rules.deadline_shift)?;
        check("holidays", &rules.holidays)?;
        check("days_off", &rules.days_off)?;
        check("rate_day", &rules.rate_day)?;
        Ok(rules)
    }

    /// Версия правил.
    pub const fn version(&self) -> Version {
        self.version
    }

    /// Когда правила сверены с законом последний раз — самый поздний день
    /// сверки источника; `None` — записей нет. До конца следующего за ним
    /// года общий календарь сроков (`tax::calendar`) сроки и обещает.
    pub fn checked(&self) -> Option<Date> {
        self.sources()
            .into_iter()
            .map(|source| source.checked)
            .max()
    }

    /// День сверки правил версии `version` — у версии этого файла
    /// [`checked`](Self::checked), у прочих — `None` (задача 133): снимок
    /// закрытого квартала хранит только версию своих правил
    /// (`tax::closing`), а файл в сборке один, нынешний. Источники сверяют
    /// заново и без новой версии — значения те же, — поэтому у снимка своей
    /// версии день — последней сверки тех же правил.
    pub fn checked_for(&self, version: Version) -> Option<Date> {
        (version == self.version).then(|| self.checked()).flatten()
    }

    /// Акты, на которых стоят правила, — по разу, в порядке файла: записи
    /// одного акта с разными поправками — один акт с самым поздним днём
    /// сверки (экран «О программе», задача 31).
    pub fn acts(&self) -> Vec<Act<'_>> {
        let mut acts: Vec<Act<'_>> = Vec::new();
        // Другие акты записи (`Source::also`) — тоже акты правил, со днём
        // сверки записи.
        let named = self.sources().into_iter().flat_map(|source| {
            std::iter::once(source.act())
                .chain(source.also.iter().map(Also::act))
                .map(move |name| (name, source.checked))
        });
        for (name, checked) in named {
            match acts.iter_mut().find(|act| act.name == name) {
                Some(act) => act.checked = act.checked.max(checked),
                None => acts.push(Act { name, checked }),
            }
        }
        acts
    }

    /// Письма ՊԵԿ, на которых стоят правила ([`Source::letters`], задача
    /// 138), — для экрана «О программе»: по разу, по номеру, в порядке файла.
    /// В день сверки правил ([`Self::checked`]) они не идут: это день, когда
    /// сверяли тексты законов, а письмо после своего дня не меняется.
    pub fn letters(&self) -> Vec<&Letter> {
        let mut letters: Vec<&Letter> = Vec::new();
        for letter in self
            .sources()
            .into_iter()
            .flat_map(|source| &source.letters)
        {
            if !letters.iter().any(|known| known.number == letter.number) {
                letters.push(letter);
            }
        }
        letters
    }

    /// Источники всех записей — в порядке файла.
    fn sources(&self) -> Vec<&Source> {
        fn of<R: Rule>(records: &[R]) -> impl Iterator<Item = &Source> {
            records.iter().map(R::source)
        }
        // Разбор без `..`: новый вид записей не соберётся, пока его не
        // назовут и здесь, — иначе его источник выпал бы и из дня сверки,
        // и из списка актов.
        let Self {
            version: _,
            turnover_exclusions,
            funded_pension,
            turnover_rates,
            high_tech,
            turnover_threshold,
            micro_threshold,
            micro_exclusions,
            micro_doubts,
            regime_bans,
            micro_application,
            micro_report,
            profit_return,
            payroll_tax,
            payroll_social,
            minimum_wage,
            payroll_stamp,
            payroll_health,
            payroll_form,
            turnover_expenses,
            turnover_carry,
            turnover_place,
            turnover_form,
            profit_tax,
            social_payment,
            stamp_duty,
            health_insurance,
            turnover_due,
            turnover_application,
            income_declaration,
            settlement_due,
            deadline_shift,
            holidays,
            days_off,
            rate_day,
        } = self;
        let mut all = Vec::new();
        all.extend(of(turnover_exclusions));
        all.extend(of(funded_pension));
        all.extend(of(turnover_rates));
        all.extend(of(high_tech));
        all.extend(of(turnover_threshold));
        all.extend(of(micro_threshold));
        all.extend(of(micro_exclusions));
        all.extend(of(micro_doubts));
        all.extend(of(regime_bans));
        all.extend(of(micro_application));
        all.extend(of(micro_report));
        all.extend(of(profit_return));
        all.extend(of(payroll_tax));
        all.extend(of(payroll_social));
        all.extend(of(minimum_wage));
        all.extend(of(payroll_stamp));
        all.extend(of(payroll_health));
        all.extend(of(payroll_form));
        all.extend(of(turnover_expenses));
        all.extend(of(turnover_carry));
        all.extend(of(turnover_place));
        all.extend(of(turnover_form));
        all.extend(of(profit_tax));
        all.extend(of(social_payment));
        all.extend(of(stamp_duty));
        all.extend(of(health_insurance));
        all.extend(of(turnover_due));
        all.extend(of(turnover_application));
        all.extend(of(income_declaration));
        all.extend(of(settlement_due));
        all.extend(of(deadline_shift));
        all.extend(of(holidays));
        all.extend(of(days_off));
        all.extend(of(rate_day));
        all
    }

    /// Кто не может быть плательщиком налога с оборота по виду
    /// деятельности.
    pub fn turnover_exclusions(&self) -> &[Exclusion] {
        &self.turnover_exclusions
    }

    /// Граница обязательной накопительной пенсии.
    pub fn funded_pension(&self) -> &[FundedPension] {
        &self.funded_pension
    }

    /// Ставки строк налога с оборота.
    pub fn turnover_rates(&self) -> &[Rate] {
        &self.turnover_rates
    }

    /// Список видов деятельности высоких технологий.
    pub fn high_tech(&self) -> &[HighTech] {
        &self.high_tech
    }

    /// Порог оборота за год.
    pub fn turnover_threshold(&self) -> &[Threshold] {
        &self.turnover_threshold
    }

    /// Порог оборота микропредпринимательства (задача 100).
    pub fn micro_threshold(&self) -> &[Threshold] {
        &self.micro_threshold
    }

    /// Кто не может быть субъектом микропредпринимательства по коду
    /// деятельности (задача 100).
    pub fn micro_exclusions(&self) -> &[Exclusion] {
        &self.micro_exclusions
    }

    /// Коды, похожие на виды, которым Налоговый кодекс закрывает
    /// микропредпринимательство словами (ст. 267, ч. 5, п. 1 — торговля, п. 2 —
    /// услуги и работы): режим они не кончают, окно только предупреждает
    /// (`turnover::micro_doubtful`). Какие коды на что похожи, закон не
    /// говорит, а ՊԵԿ отослал к классификатору и Минэкономики (ответ
    /// ԿՊ//3-3/16168-2026, вопрос 19), — поэтому список в записи — решение
    /// человека 2026-12-01 (задача 101): 45–47 (торговля), 62.01 (разработка
    /// программ), 69 (юридические и бухгалтерские), 71.1 (инженерные), 73
    /// (реклама и маркетинг), 74.1 (дизайн), 74.3 (перевод), 86
    /// (медицинские), 96.02 (парикмахерские и уход за телом). Формат записи —
    /// как у [`Exclusion`], но смысл мягче: «похож», а не «закрывает». Запись
    /// — с 2026-01-01: на эту редакцию ч. 5 сверена (arlis 230455,
    /// 2026-12-01), а прежние редакции п. 2 не сверялись.
    pub fn micro_doubts(&self) -> &[Exclusion] {
        &self.micro_doubts
    }

    /// Акт ՊԵԿ о некоторых нарушениях закрывает оба режима (с 2027-01-01,
    /// KV-188): день и источник слов `Key::RegimeBans`.
    pub fn regime_bans(&self) -> &[RegimeBan] {
        &self.regime_bans
    }

    /// Срок заявления о микропредпринимательстве (задача 100): те же дни, что
    /// у заявления о налоге с оборота, по своей статье (НК, ст. 267, ч. 1).
    pub fn micro_application(&self) -> &[TurnoverApplication] {
        &self.micro_application
    }

    /// Срок отчёта микропредприятия об обороте (задача 100).
    pub fn micro_report(&self) -> &[MicroReport] {
        &self.micro_report
    }

    /// Срок годового расчёта налога на прибыль ՍՊԸ (задача 148).
    pub fn profit_return(&self) -> &[ProfitReturn] {
        &self.profit_return
    }

    /// Подоходный налог с зарплаты и срок месячного расчёта (задача 131).
    pub fn payroll_tax(&self) -> &[PayrollTax] {
        &self.payroll_tax
    }

    /// Соцплатёж работника (задача 131).
    pub fn payroll_social(&self) -> &[PayrollSocial] {
        &self.payroll_social
    }

    /// Минимальная месячная зарплата (задача 131).
    pub fn minimum_wage(&self) -> &[MinimumWage] {
        &self.minimum_wage
    }

    /// Гербовый сбор с зарплаты работника (задача 131).
    pub fn payroll_stamp(&self) -> &[PayrollStamp] {
        &self.payroll_stamp
    }

    /// Взнос медстраховки работника (KV-148).
    pub fn payroll_health(&self) -> &[PayrollHealth] {
        &self.payroll_health
    }

    /// Номера граф месячного расчёта агента (задача 148, этап 5в).
    pub fn payroll_form(&self) -> &[PayrollForm] {
        &self.payroll_form
    }

    /// Какие расходы идут в вычет.
    pub fn turnover_expenses(&self) -> &[Expenses] {
        &self.turnover_expenses
    }

    /// У каких строк мог быть перенос с кварталов до программы.
    pub fn turnover_carry(&self) -> &[Carry] {
        &self.turnover_carry
    }

    /// У каких строк правило квартала зависело от места деятельности.
    pub fn turnover_place(&self) -> &[QuarterKinds] {
        &self.turnover_place
    }

    /// Номера полей формы расчёта налога с оборота.
    pub fn turnover_form(&self) -> &[TurnoverForm] {
        &self.turnover_form
    }

    /// Налог на прибыль ИП на налоге с оборота — за месяц (НК, ст. 125,
    /// ч. 3).
    pub fn profit_tax(&self) -> &[Monthly] {
        &self.profit_tax
    }

    /// Соцплатёж ИП на налоге с оборота — за месяц.
    pub fn social_payment(&self) -> &[Monthly] {
        &self.social_payment
    }

    /// Гербовый сбор ИП — шкала за отчётный год.
    pub fn stamp_duty(&self) -> &[StampDuty] {
        &self.stamp_duty
    }

    /// Взнос медстраховки ИП за отчётный год.
    pub fn health_insurance(&self) -> &[HealthInsurance] {
        &self.health_insurance
    }

    /// Срок расчёта и налога с оборота за квартал.
    pub fn turnover_due(&self) -> &[TurnoverDue] {
        &self.turnover_due
    }

    /// Срок заявления о налоге с оборота на год.
    pub fn turnover_application(&self) -> &[TurnoverApplication] {
        &self.turnover_application
    }

    /// Срок всеобщей декларации о доходах гражданина за отчётный год.
    pub fn income_declaration(&self) -> &[IncomeDeclaration] {
        &self.income_declaration
    }

    /// Когда выписать расчётный документ по услуге.
    pub fn settlement_due(&self) -> &[SettlementDue] {
        &self.settlement_due
    }

    /// Перенос срока с нерабочего дня и дни недели, которые нерабочие.
    pub fn deadline_shift(&self) -> &[DeadlineShift] {
        &self.deadline_shift
    }

    /// Нерабочие дни закона о праздниках.
    pub fn holidays(&self) -> &[Holidays] {
        &self.holidays
    }

    /// Решения правительства о нерабочих и рабочих днях.
    pub fn days_off(&self) -> &[DaysOff] {
        &self.days_off
    }

    /// Курс ЦБ какого дня берёт закон (задача 43).
    pub fn rate_day(&self) -> &[RateDay] {
        &self.rate_day
    }
}

/// Запись вида с одним предметом на всех (список высоких технологий, порог,
/// расходы для вычета), которая действует в день `on`: записи одного
/// предмета в один день не действуют вдвоём (это держит разбор), и первая
/// найденная — единственная. У ставок предмет — строка, и запись ищут по ней.
pub fn on<R: Rule>(records: &[R], on: Date) -> Option<&R> {
    records.iter().find(|record| record.period().contains(on))
}

/// Запись вида с одним предметом на всех, которая действует весь год
/// `year` — одна и та же 1 января и 31 декабря. `None` — правила нет или
/// оно сменилось посреди года: годовой платёж считается по одному правилу
/// на год (`tax::annual`), а год со сменой — к бухгалтеру.
pub fn for_year<R: Rule>(records: &[R], year: u16) -> Option<&R> {
    let first = on(records, Date::new(year, 1, 1)?)?;
    let last = on(records, Date::new(year, 12, 31)?)?;
    std::ptr::eq(first, last).then_some(first)
}

/// Записи одного вида: каждая — с источником, днём конца не раньше начала
/// и значением, которое программа умеет применить, а записи об одном не
/// действуют в один день.
fn check<R: Rule>(kind: &'static str, records: &[R]) -> Result<(), RulesError> {
    for (index, record) in records.iter().enumerate() {
        let at = At { kind, index };
        if !record.source().is_sound() {
            return Err(RulesError::Unsourced(at));
        }
        let period = record.period();
        if period.until.is_some_and(|until| until < period.from) {
            return Err(RulesError::Backwards(at));
        }
        if !record.usable() {
            return Err(RulesError::Unusable(at));
        }
    }
    for (first, record) in records.iter().enumerate() {
        for (second, other) in records.iter().enumerate().skip(first + 1) {
            if record.same_subject(other) && record.period().overlaps(other.period()) {
                return Err(RulesError::Overlap {
                    kind,
                    first,
                    second,
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
