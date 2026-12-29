//! Профиль ИП (задача 9): реквизиты для счёта и акта, виды деятельности
//! и режим для налога, данные самого человека для годовых платежей.
//!
//! ИП в программе один (несколько — «Pro», задача 38), и профиль — одна
//! запись. Записи две, если у профиля есть логотип: картинка лежит отдельно
//! (`model/logo.rs`), чтобы не тащить её с каждым чтением профиля.
//!
//! **Правовая форма** (задача 148, с версии формата 30): профиль — ԱՁ или
//! ՍՊԸ ([`LegalForm`]), и у каждой базы конторы своя, поэтому бухгалтер с
//! «Pro» ведёт ՍՊԸ рядом с ԱՁ, как сейчас несколько ԱՁ. У ՍՊԸ — название без
//! формы ([`ProfileData::name`]; форму к нему пишет программа,
//! [`ProfileData::full_name`]) и директор-подписант ([`Director`]), а данных
//! человека для годовых платежей ԱՁ — года рождения, пенсии, проживания —
//! нет ([`Person::is_personal`]). Пока задача 148 не дошла до последнего
//! этапа, ՍՊԸ в окне не выбрать: профиль формы ՍՊԸ пишут только тесты.
//!
//! Меняется профиль одной командой — [`Profile::save`] (CLAUDE.md, «Данные
//! меняются одним путём»): окно собирает из полей формы [`ProfileData`],
//! а момент изменения ставит команда.
//!
//! В данных: `{"meta":{…},"data":{…}}`, поля `data` — как у
//! [`ProfileData`]; образец — в тесте `data_shape_is_pinned`. Данные не
//! проверяются налоговыми правилами: что из них следует, решают правила на
//! нужную дату (`tax`), а правило, поменявшееся завтра, не должно сделать
//! вчерашний профиль «испорченным».

use std::collections::{BTreeMap, BTreeSet};

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

use super::activity::{ActivityCode, IncomeKind};
use super::bank::BankAccount;
use super::date::Date;
use super::record::{RecordId, RecordMeta, Timestamp};
use super::text::{Line, Lines};
use super::tin::Tin;
use crate::format::Stored;
use crate::i18n::{Key, Lang, fill, t};

/// Текст на трёх языках документов: имя ИП и адрес. В счёте по-английски
/// имя и адрес пишутся латиницей, в акте местной фирме — по-армянски,
/// и перевести их за человека программа не может.
///
/// В данных — `{"hy":…,"ru":…,"en":…}`: ключи — коды языков (`Lang::code`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Localized<T> {
    pub hy: T,
    pub ru: T,
    pub en: T,
}

impl<T> Localized<T> {
    /// Текст на языке `lang`.
    pub const fn get(&self, lang: Lang) -> &T {
        match lang {
            Lang::Am => &self.hy,
            Lang::Ru => &self.ru,
            Lang::En => &self.en,
        }
    }
}

/// Адрес почты: одна `@`, до неё и после — не пусто, после — домен с точкой
/// не по краям, без пробелов. Строже не проверяется: настоящий адрес бывает
/// причудливым, а опечатку в нём видно и так.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize)]
#[serde(transparent)]
pub struct Email(String);

/// Почему адрес почты не принят.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EmailError {
    /// Не похож на адрес.
    Malformed,
}

impl Email {
    /// Самый длинный адрес — 254 знака (RFC 5321, §4.5.3.1.3, путь без
    /// угловых скобок).
    pub const MAX_CHARS: usize = 254;

    /// Адрес из поля ввода: края обрезаются.
    pub fn parse(input: &str) -> Result<Self, EmailError> {
        let text = input.trim();
        let fits = text.chars().count() <= Self::MAX_CHARS
            && !text.chars().any(|c| c.is_whitespace() || c.is_control())
            && text.split_once('@').is_some_and(|(local, domain)| {
                !local.is_empty()
                    && !domain.contains('@')
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
            });
        if fits {
            Ok(Self(text.to_owned()))
        } else {
            Err(EmailError::Malformed)
        }
    }

    /// Адрес как есть.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Email {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        match Email::parse(&text) {
            Ok(email) if email.0 == text => Ok(email),
            _ => Err(de::Error::invalid_value(
                de::Unexpected::Str(&text),
                &"адрес почты",
            )),
        }
    }
}

/// Режим налогообложения ИП.
///
/// Расширяется (микропредприятие, общий режим — когда программа научится
/// их считать), а смысл существующих вариантов не меняется (Правило 2).
/// `match` — без `_`. В данных — `"turnover"`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Regime {
    /// Налог с оборота.
    Turnover,
}

/// Правовая форма продавца (задача 148). У ԱՁ и ՍՊԸ на налоге с оборота
/// налог квартала, порог, ставки и срок до 20-го одни, без различия формы
/// (НК, ст. 254, ч. 1–2; ст. 258, 259, 261, 262 — разведка задачи 148,
/// сверено 2026-12-04), а разное — имя в документах, подписант и годовые
/// платежи «за себя»: они только у ԱՁ.
///
/// Расширяется (другие формы — по запросу, каждая своим вариантом), а смысл
/// существующих вариантов не меняется (Правило 2): `match` — без `_`.
/// Новый вариант — новая версия формата: прежняя назвала бы его порчей,
/// а не записью новее себя. Так же — версия, которая первой даст выбрать
/// вариант в окне: прежние версии знают его с формата 30, но с ним не
/// работают (шапка `format::FORMAT_VERSION`, версия 30). В данных — `"ie"`,
/// `"llc"`; профиль до версии формата 30 — ԱՁ.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LegalForm {
    /// Индивидуальный предприниматель — ԱՁ (ГК ՀՕ-239, ст. 26, ч. 2: не
    /// юрлицо). Имя в документах человек пишет сам, с «ԱՁ».
    #[default]
    Ie,
    /// Общество с ограниченной ответственностью — ՍՊԸ, ООО, LLC (ГК, ст. 72,
    /// ч. 3; закон ՀՕ-252; названия — как пишет ՊԵԿ, разведка задачи 148).
    Llc,
}

impl LegalForm {
    /// Организация ли это, а не ԱՁ: у неё директор, день госрегистрации,
    /// вопрос о взаимосвязанных лицах и свои слова окна там, где у ԱՁ «ИП»
    /// (задача 148, этап 5а). Окно спрашивает это, а не называет вариант:
    /// ՍՊԸ в окне называет только выбор формы, спрятанный до этапа 6
    /// (тест `crates/app/tests/llc_hidden.rs`).
    pub const fn is_company(self) -> bool {
        match self {
            Self::Ie => false,
            Self::Llc => true,
        }
    }
}

/// Директор ՍՊԸ — исполнительный орган, который «առանց լիազորագրի գործում է
/// ընկերության անունից» (закон ՀՕ-252, ст. 43, ч. 3; разведка задачи 148),
/// и потому подписант счёта и акта: имя и должность на трёх языках
/// документов, как имя продавца. У ԱՁ пусто: подписывает он сам.
///
/// В данных — `{"name":{"hy":…,"ru":…,"en":…},"position":{…}}`.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Director {
    /// Имя: «Արամ Պետրոսյան», «Арам Петросян», «Aram Petrosyan».
    pub name: Localized<Line>,
    /// Должность, как в уставе: «Տնօրեն», «Директор», «Director», бывает
    /// и «Գլխավոր տնօրեն». Пусто — не указана.
    pub position: Localized<Line>,
}

impl Director {
    /// Не заполнено ни одно поле.
    pub fn is_empty(&self) -> bool {
        Lang::ALL
            .into_iter()
            .all(|lang| self.name.get(lang).is_empty() && self.position.get(lang).is_empty())
    }
}

/// Гражданство и право проживания — от них зависят соцплатёж, гербовый
/// сбор и медстраховка (задача 20).
///
/// Вид статуса проживания (временный, постоянный, специальный) не
/// спрашивается: все три закона говорят о праве проживания
/// («կացության կարգավիճակ») любого вида — закон о накопительных пенсиях
/// ՀՕ-244-Ն, ст. 5, ч. 3 (соцплатёж); закон о возмещении вреда
/// военнослужащим ՀՕ-245-Ն, ст. 11, ч. 2, п. 3 (гербовый сбор ИП); закон
/// о всеобщем медицинском страховании ՀՕ-459-Ն, ст. 11, ч. 1, п. 2 (по
/// закону; сверено на arlis.am 2026-10-12, разведка задачи 9). Лицо без
/// гражданства законы ставят рядом с иностранцем.
///
/// В данных — `"citizen"`, `"foreign_with_status"`, `"foreign_without_status"`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Residency {
    /// Гражданин Армении, в том числе с другим гражданством.
    Citizen,
    /// Иностранец или лицо без гражданства со статусом проживания в Армении
    /// (կացության կարգավիճակ) любого вида.
    ForeignWithStatus,
    /// Иностранец или лицо без гражданства без статуса проживания.
    ForeignWithoutStatus,
}

/// Период, когда деятельность остановлена заявлением в налоговый орган.
///
/// ИП подаёт заявление об остановке деятельности с какого-то дня — на срок
/// или бессрочно, — а потом о возобновлении (Налоговый кодекс, ст. 53,
/// ч. 8). Налог на прибыль 5 000 ֏ в месяц не платится за **целые месяцы**
/// внутри периода от дня остановки до дня возобновления, и ни тот, ни
/// другой день не раньше дня подачи своего заявления (ст. 125, ч. 3, п. 1;
/// по закону, сверено на arlis.am 2026-10-12). Поэтому период — даты, а не
/// месяцы: какие месяцы целые, считает задача 20, а человек вписывает
/// даты из своих заявлений.
///
/// День подачи заявления отдельным полем не хранится (решение задачи 73,
/// 2026-11-02): две лишние даты на каждой строке нужны были бы только
/// заявлению задним числом, и форма просит тогда вписать день подачи — тот
/// день, с которого заявление и действует. Поэтому `from` и `until` — дни,
/// с которых остановка и возобновление считаются. Новый ИП, подавший
/// заявление до конца следующего дня, останавливается с дня регистрации
/// (ст. 125, ч. 3, п. 2), и форма говорит это тоже.
///
/// В данных — `{"from":"2026-03-01","until":"2026-06-01"}`; `until` —
/// `null`, пока деятельность не возобновлена.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize)]
pub struct Stop {
    from: Date,
    until: Option<Date>,
}

/// Поля периода, как они лежат в данных, — до проверки.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StopFields {
    from: Date,
    until: Option<Date>,
}

/// Почему период не принят.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StopError {
    /// День возобновления не позже дня остановки.
    Backwards,
}

impl Stop {
    /// Период с дня остановки `from` до дня возобновления `until` — первого
    /// дня работы после остановки; `None` — не возобновлена.
    pub fn new(from: Date, until: Option<Date>) -> Result<Self, StopError> {
        if until.is_some_and(|until| until <= from) {
            return Err(StopError::Backwards);
        }
        Ok(Self { from, until })
    }

    /// День остановки.
    pub const fn from(self) -> Date {
        self.from
    }

    /// День возобновления; `None` — деятельность ещё остановлена.
    pub const fn until(self) -> Option<Date> {
        self.until
    }
}

impl<'de> Deserialize<'de> for Stop {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let StopFields { from, until } = StopFields::deserialize(deserializer)?;
        Self::new(from, until)
            .map_err(|_| de::Error::custom("день возобновления не позже дня остановки"))
    }
}

/// Данные самого человека для годовых платежей (задача 20). «Нет
/// значения» — `None`, а не ноль и не ответ по умолчанию (Правило 6).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// Год рождения.
    pub birth_year: Option<u16>,
    /// Вступил ли в накопительную пенсию по своему заявлению — спрашивается
    /// у родившихся до 1974 года (`tax::annual::pension_is_a_choice`).
    /// Ответ хранится как дан: что из него следует, решает правило на
    /// нужную дату, а не профиль.
    pub pension_joined: Option<bool>,
    /// День заявления о выборе пенсионного фонда у вступившего сам: соцплатёж
    /// — с месяца после него (`tax::annual`). `None` — не указан: счёт с начала
    /// года, и окно просит указать день. С версии формата 14.
    #[serde(default)]
    pub pension_applied: Option<Date>,
    /// Гражданство и право проживания.
    pub residency: Option<Residency>,
    /// Резидент ли Армении — 183 дня и больше за 12 месяцев. Спрашивается
    /// у гражданина в возрасте, с которого за резидента взнос медстраховки
    /// платит государство (`tax::annual::residence_matters`). Считают дни
    /// каждый месяц и по данным границы (закон ՀՕ-459-Ն, ст. 2, ч. 1, п. 30),
    /// поэтому это ответ человека на сегодня, а не история по годам. С версии
    /// формата 14.
    #[serde(default)]
    pub resident: Option<bool>,
    /// День государственной регистрации ИП — как в выписке из реестра.
    /// Налог на прибыль и соцплатёж платятся с месяца регистрации, и месяц
    /// регистрации — целиком (`tax::annual`); без дня программа считает
    /// год с января и говорит это словами. С версии формата 9.
    #[serde(default)]
    pub registered: Option<Date>,
    /// День подачи заявления о налоге с оборота нового ИП (форма 201 в системе
    /// ՊԵԿ) — отметка «Подано» на главном экране или день в профиле. Новый ИП
    /// подаёт его до 20-го дня после дня учёта включительно (НК, ст. 254, ч. 1,
    /// п. 2), а без него он с дня учёта до конца года — плательщик НДС (ст. 59,
    /// ч. 1, п. 2): `tax::deadlines::applying` напоминает о нём с дня
    /// регистрации, пока дня нет. Заявлений следующих лет (до 20 февраля)
    /// отметка не касается. `None` — не отмечено. С версии формата 16.
    #[serde(default)]
    pub turnover_applied: Option<Date>,
    /// Периоды остановки деятельности.
    pub stops: Vec<Stop>,
}

impl Person {
    /// Заполнено ли что-то о самом человеке — год рождения, пенсия,
    /// проживание: их спрашивают только годовые платежи ԱՁ «за себя», и у
    /// ՍՊԸ их не бывает (задача 148: «без `Person`»). День регистрации
    /// и заявления о налоге с оборота — не о человеке: они есть и у
    /// организации (НК, ст. 254, ч. 1, п. 2 — заявление новой организации
    /// до 20-го дня после дня госрегистрации, как у ԱՁ после дня учёта),
    /// и остановки — тоже: заявление об остановке подаёт любой плательщик,
    /// и за полные отчётные периоды внутри неё расчёты, и нулевые, не
    /// подаются (ст. 53, ч. 8) — у ՍՊԸ это кварталы налога с оборота
    /// (`tax::deadlines`), а налога на прибыль 5 000 ֏ в месяц, который
    /// остановка снимает у ԱՁ (ст. 125, ч. 3, п. 1), у ՍՊԸ нет (задача 148,
    /// этап 2; по закону, сверено по тексту arlis 230455 2026-12-08).
    pub fn is_personal(&self) -> bool {
        self.birth_year.is_some()
            || self.pension_joined.is_some()
            || self.pension_applied.is_some()
            || self.residency.is_some()
            || self.resident.is_some()
    }
}

/// Ответ ՍՊԸ о взаимосвязанных лицах (задача 148, этап 2; по закону,
/// сверено по тексту arlis 230455 2026-12-08). Взаимосвязанные — когда доля
/// 20 % и больше в капитале ՍՊԸ принадлежит другой резидентной коммерческой
/// организации, ԱՁ или нотариусу, у ՍՊԸ — такая доля в другой резидентной
/// коммерческой организации (связь взаимная), или у участника-физлица не ԱՁ
/// с долей 20 % и больше — такая же доля в другой (НК, ст. 30, ч. 1, п. 1–2),
/// кроме случая, когда связанные подали заявление о прекращении деятельности
/// и после него не работают. Такие не могут быть плательщиками налога
/// с оборота (ст. 254, ч. 3, п. 5) и субъектами микропредпринимательства
/// (ст. 267, ч. 5, п. 6) и перестают ими быть со дня, когда связь появилась,
/// до конца года (ст. 255, ч. 1, п. 3; ст. 268, ч. 1, п. 3), — поэтому «есть»
/// — с днём, как остановка ([`Stop`]): кварталы до него остаются налогом
/// с оборота, и закрытые не «расходятся» с поданным (ревью этапа 2).
///
/// Ответ — один, а не история, но с днём конца (с версии формата 32, задача
/// 148, этап 5а; решение человека 2026-12-08 — вместе с подъёмом формата):
/// связь, которая кончилась, — [`Related::Ended`], а не «нет»: «нет» снимает
/// её за все годы, и закрытые кварталы связи «разошлись» бы с поданным. Год,
/// в который связь появилась, закрыт с её дня до конца года, и конец связи
/// посреди года его не открывает (ст. 255, ч. 1, п. 3 — до конца года); годы,
/// на 1 января которых связь есть, — закрыты целиком (ст. 254, ч. 3, п. 5);
/// с первого года без неё на 1 января — снова налог с оборота, если подано
/// заявление до 20 февраля (ст. 254, ч. 1, п. 1; без него — НДС с 1 января,
/// ст. 59, ч. 1, п. 1, — она же прямее всего говорит, что год, на 1 января
/// которого связь есть, — без налога с оборота; ревью налога этапа 5а,
/// сверено по тексту arlis 230455 2026-12-09): программа его не видит
/// и говорит это словами ([`Related::freed_in`]; прочтение агента, решает
/// человек). Новый вариант — новая версия формата (Правило 2). В данных —
/// `"no"`, `{"since":"2026-10-05"}` или
/// `{"ended":{"since":"2026-03-01","until":"2026-09-01"}}`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Related {
    /// Взаимосвязанных лиц нет.
    No,
    /// Есть с этого дня.
    Since(Date),
    /// Была и кончилась ([`Link`]). С версии формата 32.
    Ended(Link),
}

/// Связь, которая кончилась: была с дня `since`, а с дня `until` её нет —
/// день, когда связь кончилась (долю продали, участник вышел), первый день без
/// неё, как день возобновления у [`Stop`]. `until` позже `since`: иначе порча
/// ([`ProfileError::LinkBackwards`]). Своим типом, а не полями варианта: у них
/// serde незнакомые поля молча пропускает, а здесь их нельзя (шапка
/// `format`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub since: Date,
    pub until: Date,
}

impl Related {
    /// День, с которого связь есть; `None` — «нет».
    pub const fn since(self) -> Option<Date> {
        match self {
            Self::No => None,
            Self::Since(since) | Self::Ended(Link { since, .. }) => Some(since),
        }
    }

    /// День, с которого связи больше нет; `None` — её нет или она идёт.
    pub const fn until(self) -> Option<Date> {
        match self {
            Self::Ended(Link { until, .. }) => Some(until),
            Self::No | Self::Since(_) => None,
        }
    }

    /// С какого дня промежутка `from..=to` одного года налог с оборота
    /// и микропредпринимательство закрыты связанностью (шапка типа): в год
    /// появления связи — с её дня (не раньше `from`), в год, на 1 января
    /// которого она есть, — с `from`; `None` — промежуток открыт.
    pub fn closes(self, from: Date, to: Date) -> Option<Date> {
        let since = self.since()?;
        if since > to {
            return None;
        }
        if since.year() == from.year() {
            return Some(since.max(from));
        }
        let new_year = Date::new(from.year(), 1, 1)?;
        match self.until() {
            Some(until) if until <= new_year => None,
            _ => Some(from),
        }
    }

    /// Закрыт ли налог с оборота связанностью в день `day`.
    pub fn closed_on(self, day: Date) -> bool {
        self.closes(day, day).is_some()
    }

    /// Первый ли год `year` без связи после неё: на 1 января связи уже нет,
    /// а год назад была. Налог с оборота в таком году — только по заявлению
    /// до 20 февраля (НК, ст. 254, ч. 1, п. 1), и окно это говорит.
    pub fn freed_in(self, year: u16) -> bool {
        let (Some(since), Some(until)) = (self.since(), self.until()) else {
            return false;
        };
        // Первый год, на 1 января которого связи нет: год дня конца, если она
        // кончилась 1 января, иначе следующий, — и не раньше года после
        // появления связи: год появления закрыт до конца (шапка типа).
        let ended_on_new_year = until.month() == 1 && until.day() == 1;
        let first = if ended_on_new_year {
            until.year()
        } else {
            until.year().saturating_add(1)
        };
        year == first.max(since.year().saturating_add(1))
    }
}

/// Слова формы ՍՊԸ, которые человек мог вписать в название сам: так их пишет
/// ՊԵԿ и программа (`Key::LlcName`).
const LLC_FORM_WORDS: [&str; 3] = ["ՍՊԸ", "ООО", "LLC"];

/// Вписана ли в название ՍՊԸ его форма — «Օրինակ ՍՊԸ», «ООО Пример»,
/// «Example LLC» — отдельным словом, без учёта регистра: форму к названию
/// пишет программа ([`ProfileData::full_name`]), и вышло бы «Օրինակ ՍՊԸ» ՍՊԸ
/// (запись задачи 148, «Риски»). Форма окна не сохраняет такое название,
/// а ядро его не запрещает: копия прежних версий его не знала.
pub fn names_its_form(name: &str) -> bool {
    name.split(|sign: char| !sign.is_alphanumeric())
        .any(|word| {
            LLC_FORM_WORDS
                .iter()
                .any(|form| word.to_uppercase() == *form)
        })
}

/// Самый ранний год рождения, который программа принимает: человеку,
/// родившемуся раньше, было бы больше ста двадцати лет.
pub const FIRST_BIRTH_YEAR: u16 = 1900;

/// Год рождения из поля: четыре цифры, не раньше [`FIRST_BIRTH_YEAR`] и не
/// позже года дня `today`. Часы без даты — без верхней границы. Один на
/// форму профиля и калькулятор лендинга (задача 34): поле одно и то же.
pub fn birth_year(text: &str, today: Option<Date>) -> Option<u16> {
    let text = text.trim();
    if text.len() != 4 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year: u16 = text.parse().ok()?;
    let last = today.map_or(Date::MAX_YEAR, Date::year);
    (FIRST_BIRTH_YEAR..=last).contains(&year).then_some(year)
}

/// Профиль, как его заполнил человек, — то, что меняет форма.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize)]
pub struct ProfileData {
    /// Правовая форма. Выбирают её только у нового профиля, и выбор ՍՊԸ
    /// спрятан до этапа 6 задачи 148; у прежнего сохранение берёт её из него
    /// ([`Self::keep_unshown`]). С версии формата 30.
    pub form: LegalForm,
    /// Имя на трёх языках. У ԱՁ — как его пишут счёт и акт, с формой:
    /// «ԱՁ Արամ Պետրոսյան», «ИП Арам Петросян», «IE Aram Petrosyan». У ՍՊԸ —
    /// название без формы и кавычек: «Օրինակ», «Пример», «Example», а форму
    /// к нему пишет программа ([`Self::full_name`]) — словами, как пишет
    /// ՊԵԿ, одними у всех ՍՊԸ.
    pub name: Localized<Line>,
    /// ՀՎՀՀ; `None` — не указан.
    pub tin: Option<Tin>,
    /// Номер государственной регистрации ИП — как в выписке из реестра.
    pub registration: Line,
    /// Адрес на трёх языках.
    pub address: Localized<Lines>,
    pub phone: Line,
    /// Адрес почты; `None` — не указан.
    pub email: Option<Email>,
    /// Банковские счета — не больше [`ProfileData::MAX_ACCOUNTS`].
    pub accounts: Vec<BankAccount>,
    /// Коды видов деятельности — не больше [`ProfileData::MAX_ACTIVITIES`].
    pub activities: Vec<ActivityCode>,
    /// Строка налога, которую человек выбрал коду сам (решение человека
    /// 2026-10-19, задача 19): торговля, производство, аренда… Кода здесь
    /// нет — строку решают правила на нужный день (`tax::turnover`): по
    /// списку высоких технологий — 1 %, иначе — прочая деятельность. Ключи —
    /// только коды из [`Self::activities`]. С версии формата 8.
    pub kinds: BTreeMap<ActivityCode, IncomeKind>,
    /// Режим налогообложения; `None` — не выбран.
    pub regime: Option<Regime>,
    /// Годы, в которые ИП — микропредприятие: заявление о
    /// микропредпринимательстве на год подано (НК, ст. 267, ч. 1; задача 100).
    /// Режим выбирают на год — заявлением до 20 февраля или в 20 дней после
    /// учёта, — поэтому и здесь он по годам, а не одним значением: год, которого
    /// здесь нет, — налог с оборота, как раньше. Не больше
    /// [`ProfileData::MAX_MICRO_YEARS`]. С версии формата 21.
    pub micro: BTreeSet<u16>,
    /// День подачи заявления о микропредпринимательстве на год — «Подано»
    /// на экране сроков (задача 139): отметка года значит «подали или
    /// подадите», и без дня напоминание о сроке заявления получал бы и тот,
    /// кто уже подал. День года без отметки в [`Self::micro`] расчёт не
    /// читает ([`Self::micro_applied_in`]). Форма профиля этих дней не правит
    /// — их правит своя команда, а форма берёт их из профиля, прочитанного
    /// в транзакции записи. Не больше [`ProfileData::MAX_MICRO_YEARS`].
    /// С версии формата 29.
    pub micro_applied: BTreeMap<u16, Date>,
    /// День подачи заявления о налоге с оборота у ушедшего с
    /// микропредпринимательства посреди года по порогу (задача 139): подал
    /// в 20 дней после дня ухода — плательщик налога с оборота с этого дня до
    /// конца года (НК, ст. 254, ч. 1, п. 3), иначе — НДС (ст. 59, ч. 1, п. 3).
    /// Ключ — год ухода из [`Self::micro`]; что из дня следует, решают
    /// правила года (`tax::turnover`). Не больше
    /// [`ProfileData::MAX_MICRO_YEARS`]. С версии формата 29.
    pub turnover_after_micro: BTreeMap<u16, Date>,
    /// День подачи заявления о налоге с оборота на первый год без связи
    /// у ՍՊԸ, чья связь кончилась ([`Related::freed_in`]; KV-148): налог
    /// с оборота в таком году — только по заявлению до 20 февраля (НК,
    /// ст. 254, ч. 1, п. 1). Ключ — этот год. Правит день экран сроков, как
    /// дни года микропредпринимательства, а не форма профиля; у ԱՁ пусто.
    /// Не больше [`ProfileData::MAX_MICRO_YEARS`]. С версии формата 36.
    pub turnover_after_related: BTreeMap<u16, Date>,
    /// Директор ՍՊԸ — подписант; у ԱՁ пусто. Форма профиля ՍՊԸ его требует
    /// (решение человека 2026-12-08: имя на трёх языках, должность заранее).
    /// С версии формата 30.
    pub director: Director,
    /// Ответ ՍՊԸ о взаимосвязанных лицах ([`Related`], задача 148, этап 2):
    /// `None` — не ответил, и налог квартала ՍՊԸ без ответа неполон, а не
    /// «нет». У ԱՁ — всегда `None`: ему окно говорит о доле словами
    /// (`Key::RelatedShare`, задача 152). Правит его форма профиля ՍՊԸ (этап
    /// 5а). С версии формата 31, связь, которая кончилась, — с 32.
    pub related: Option<Related>,
    pub person: Person,
}

/// Поля профиля, как они лежат в данных, — до проверки.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileDataFields {
    /// С версии формата 30 (задача 148): профиль прежних версий — ԱՁ.
    #[serde(default)]
    form: LegalForm,
    name: Localized<Line>,
    tin: Option<Tin>,
    registration: Line,
    address: Localized<Lines>,
    phone: Line,
    email: Option<Email>,
    accounts: Vec<BankAccount>,
    activities: Vec<ActivityCode>,
    /// С версии формата 8 (задача 19): у профиля прежних версий строки
    /// выбирают правила.
    #[serde(default)]
    kinds: BTreeMap<ActivityCode, IncomeKind>,
    regime: Option<Regime>,
    /// С версии формата 21 (задача 100): у профиля прежних версий все годы —
    /// налог с оборота.
    #[serde(default)]
    micro: BTreeSet<u16>,
    /// С версии формата 29 (задача 139): у профиля прежних версий дней
    /// подачи нет.
    #[serde(default)]
    micro_applied: BTreeMap<u16, Date>,
    #[serde(default)]
    turnover_after_micro: BTreeMap<u16, Date>,
    /// С версии формата 36 (KV-148): у профиля прежних версий дня нет.
    #[serde(default)]
    turnover_after_related: BTreeMap<u16, Date>,
    /// С версии формата 30 (задача 148): у профиля прежних версий директора
    /// нет — они все ԱՁ.
    #[serde(default)]
    director: Director,
    /// С версии формата 31 (задача 148, этап 2): у профиля прежних версий
    /// ответа нет.
    #[serde(default)]
    related: Option<Related>,
    person: Person,
}

/// Почему данные профиля не приняты.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ProfileError {
    /// Список длиннее предела. Форма до него не даёт дойти — значит, это
    /// порча.
    TooMany,
    /// Строка налога выбрана коду, которого в профиле нет. Форма такого не
    /// пишет — это порча.
    StrayKind,
    /// Год микропредпринимательства вне календаря дат: форма такого не пишет —
    /// это порча.
    StrayYear,
    /// Данные не той правовой формы: у ՍՊԸ — год рождения, пенсия или
    /// проживание ([`Person::is_personal`]), у ԱՁ — директор или ответ
    /// о взаимосвязанных лицах ([`ProfileData::related`]). Программа
    /// такого не пишет — это порча, а не повод молча не читать поле.
    NotOfForm,
    /// Название ՍՊԸ длиннее [`ProfileData::MAX_LLC_NAME_CHARS`]: с формой оно
    /// не уместилось бы в строку имени.
    LongName,
    /// Связь кончилась не позже, чем появилась ([`Related::Ended`]). Форма
    /// такого не пишет — это порча. С версии формата 32.
    LinkBackwards,
}

/// Кавычки, которые человек мог вписать вокруг названия ՍՊԸ сам: их пишет
/// форма ([`ProfileData::full_name`]), и второй парой они не встают.
const QUOTES: &[char] = &['«', '»', '"', '“', '”', '„'];

impl ProfileData {
    /// Счетов — с запасом: у ИП их обычно два-три, по одному на валюту.
    pub const MAX_ACCOUNTS: usize = 20;
    /// Кодов деятельности — с запасом: в выписке их обычно один-пять.
    pub const MAX_ACTIVITIES: usize = 30;
    /// Периодов остановки — с запасом на годы работы.
    pub const MAX_STOPS: usize = 100;
    /// Лет микропредпринимательства — с запасом на годы работы.
    pub const MAX_MICRO_YEARS: usize = 100;
    /// Самое длинное название ՍՊԸ: с формой ([`Self::full_name`]) оно
    /// остаётся строкой имени ([`Line::MAX_CHARS`]); что слова формы каждого
    /// языка влезают в запас, держит тест.
    pub const MAX_LLC_NAME_CHARS: usize = Line::MAX_CHARS - 20;

    /// Не длиннее ли списки пределов. Списки ограничены, чтобы испорченная
    /// копия не положила в окно миллион строк (Правило 13). И строки налога
    /// выбраны только кодам профиля.
    pub fn check(&self) -> Result<(), ProfileError> {
        let fits = self.accounts.len() <= Self::MAX_ACCOUNTS
            && self.activities.len() <= Self::MAX_ACTIVITIES
            && self.person.stops.len() <= Self::MAX_STOPS
            && self.micro.len() <= Self::MAX_MICRO_YEARS
            && self.micro_applied.len() <= Self::MAX_MICRO_YEARS
            && self.turnover_after_micro.len() <= Self::MAX_MICRO_YEARS
            && self.turnover_after_related.len() <= Self::MAX_MICRO_YEARS;
        if !fits {
            return Err(ProfileError::TooMany);
        }
        if self
            .kinds
            .keys()
            .any(|code| !self.activities.contains(code))
        {
            return Err(ProfileError::StrayKind);
        }
        // Дни подачи — у любого года календаря, а не только отмеченного: снятую
        // отметку года на одном устройстве и день на другом слияние по полям
        // складывает (`format::fields`), и такой профиль — не порча, а день,
        // который расчёт не читает.
        let calendar = |year: &u16| (Date::MIN_YEAR..=Date::MAX_YEAR).contains(year);
        if !self.micro.iter().all(calendar)
            || !self.micro_applied.keys().all(calendar)
            || !self.turnover_after_micro.keys().all(calendar)
            || !self.turnover_after_related.keys().all(calendar)
        {
            return Err(ProfileError::StrayYear);
        }
        // Данные — той же формы, что профиль (шапка модуля). Строже, чем дни
        // заявлений года без отметки выше: форму не снимает ни одна правка
        // окна, и слиянию по полям смешать две формы не из чего.
        let foreign = match self.form {
            LegalForm::Ie => {
                !self.director.is_empty()
                    || self.related.is_some()
                    || !self.turnover_after_related.is_empty()
            }
            LegalForm::Llc => self.person.is_personal(),
        };
        if foreign {
            return Err(ProfileError::NotOfForm);
        }
        if let Some(Related::Ended(Link { since, until })) = self.related
            && until <= since
        {
            return Err(ProfileError::LinkBackwards);
        }
        let long =
            |lang: Lang| self.name.get(lang).as_str().chars().count() > Self::MAX_LLC_NAME_CHARS;
        if self.form == LegalForm::Llc && Lang::ALL.into_iter().any(long) {
            return Err(ProfileError::LongName);
        }
        Ok(())
    }

    /// Имя продавца на языке `lang`, как его пишут счёт и акт и список ИП
    /// конторы: у ԱՁ — имя как есть, у ՍՊԸ — название с формой словами
    /// программы (`Key::LlcName`): «Օրինակ» ՍՊԸ, ООО «Пример», “Example” LLC.
    /// Кавычки, вписанные человеком вокруг названия, второй парой не встают.
    /// Пустое название — пустое имя: формы без названия не пишет никто.
    pub fn full_name(&self, lang: Lang) -> Line {
        let name = self.name.get(lang);
        match self.form {
            LegalForm::Ie => name.clone(),
            LegalForm::Llc => {
                let bare = name.as_str().trim_matches(QUOTES).trim();
                if bare.is_empty() {
                    return Line::default();
                }
                // Влезает всегда: длину названия держит `check`, а запас на
                // слова формы — тест. Не влезло бы — название как есть, без
                // формы, а не обрезанное.
                Line::new(&fill(t(lang, Key::LlcName), &[bare])).unwrap_or_else(|_| name.clone())
            }
        }
    }

    /// [`Self::full_name`] на всех трёх языках — копия для списка ИП конторы
    /// (`office::Ip`).
    pub fn full_names(&self) -> Localized<Line> {
        Localized {
            hy: self.full_name(Lang::Am),
            ru: self.full_name(Lang::Ru),
            en: self.full_name(Lang::En),
        }
    }

    /// Перенести из прежнего профиля `existing` поля, которых форма профиля
    /// в окне не правит: дни заявлений года микропредпринимательства и первого
    /// года без связи — их правит экран сроков (задача 139, KV-148), —
    /// и правовую форму: её выбирают
    /// только у нового профиля (задача 148, этап 5а: смена формы и слияние по
    /// полям смешали бы имя одной формы с данными другой — «Риски» записи
    /// задачи). Директора и ответ о взаимосвязанных лицах с этапа 5а правит
    /// форма ՍՊԸ, и они — из неё.
    /// Форма, открытая раньше отметки, иначе стёрла бы её, а сохранённая
    /// форма профиля ՍՊԸ сделала бы его ԱՁ. Дни года, с которого форма
    /// сняла отметку, остаются: расчёт их не читает, а правка карты, которой
    /// человек не просил, получила бы момент правки и при слиянии по полям
    /// перекрыла бы отметку другого года с другого устройства (ревью задачи
    /// 139).
    pub fn keep_unshown(&mut self, existing: &ProfileData) {
        self.micro_applied = existing.micro_applied.clone();
        self.turnover_after_micro = existing.turnover_after_micro.clone();
        self.turnover_after_related = existing.turnover_after_related.clone();
        self.form = existing.form;
    }

    /// Платит ли продавец годовые платежи «за себя» — налог на прибыль
    /// 5 000 ֏ в месяц, соцплатёж, гербовый сбор и взнос медстраховки: только
    /// ԱՁ, а у ՍՊԸ их нет (задача 148, этап 2; по закону, сверено по тексту
    /// arlis 2026-12-08): налог на прибыль твёрдой суммой — «անհատ
    /// ձեռնարկատերերը» (НК, ст. 125, ч. 3; 230455), гербовый сбор платят
    /// физлица, ԱՁ и нотариусы (ՀՕ-245-Ն, ст. 11, ч. 1; 230046), соцплатёж —
    /// наёмные работники, нотариусы и ԱՁ (ՀՕ-244-Ն, ст. 5, ч. 1, п. 1;
    /// 224823), взнос медстраховки — «մեկ անձի հաշվով», на человека
    /// (ՀՕ-459-Ն, ст. 13, ч. 1; 230432). Налоги и взносы с зарплаты директора
    /// и работников ՍՊԸ платит агентом (ՀՕ-459-Ն, ст. 14, ч. 1, п. 1) — это
    /// этап 4 (задача 131).
    pub fn pays_for_self(&self) -> bool {
        match self.form {
            LegalForm::Ie => true,
            LegalForm::Llc => false,
        }
    }

    /// Микропредприятие ли ИП в году `year` — подано ли заявление на этот
    /// год ([`Self::micro`]). Что из этого следует — порог, уход с режима,
    /// платежи, — решают правила года (`tax`).
    pub fn micro_in(&self, year: u16) -> bool {
        self.micro.contains(&year)
    }

    /// День подачи заявления о микропредпринимательстве на год `year`; `None` —
    /// не отмечен или год не отмечен микропредпринимательством.
    pub fn micro_applied_in(&self, year: u16) -> Option<Date> {
        self.micro_applied
            .get(&year)
            .copied()
            .filter(|_| self.micro_in(year))
    }

    /// День подачи заявления о налоге с оборота после ухода с
    /// микропредпринимательства в году `year` (НК, ст. 254, ч. 1, п. 3);
    /// `None` — не отмечен или год не отмечен микропредпринимательством.
    pub fn turnover_after_micro_in(&self, year: u16) -> Option<Date> {
        self.turnover_after_micro
            .get(&year)
            .copied()
            .filter(|_| self.micro_in(year))
    }

    /// Первый ли год `year` без связи у этого ՍՊԸ ([`Related::freed_in`]).
    pub fn freed_in(&self, year: u16) -> bool {
        self.form.is_company() && self.related.is_some_and(|related| related.freed_in(year))
    }

    /// День подачи заявления о налоге с оборота на первый год без связи
    /// `year`; `None` — не отмечен или год — не такой: день, оставшийся от
    /// прежнего ответа о связи, расчёт не читает.
    pub fn turnover_after_related_in(&self, year: u16) -> Option<Date> {
        self.turnover_after_related
            .get(&year)
            .copied()
            .filter(|_| self.freed_in(year))
    }
}

impl<'de> Deserialize<'de> for ProfileData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let ProfileDataFields {
            form,
            name,
            tin,
            registration,
            address,
            phone,
            email,
            accounts,
            activities,
            kinds,
            regime,
            micro,
            micro_applied,
            turnover_after_micro,
            turnover_after_related,
            director,
            related,
            person,
        } = ProfileDataFields::deserialize(deserializer)?;
        let data = Self {
            form,
            name,
            tin,
            registration,
            address,
            phone,
            email,
            accounts,
            activities,
            kinds,
            regime,
            micro,
            micro_applied,
            turnover_after_micro,
            turnover_after_related,
            director,
            related,
            person,
        };
        data.check().map_err(|error| match error {
            ProfileError::TooMany => de::Error::custom("список в профиле длиннее предела"),
            ProfileError::StrayKind => {
                de::Error::custom("строка налога у кода, которого в профиле нет")
            }
            ProfileError::StrayYear => {
                de::Error::custom("год микропредпринимательства вне календаря")
            }
            ProfileError::NotOfForm => de::Error::custom("данные не той правовой формы"),
            ProfileError::LongName => de::Error::custom("название ՍՊԸ длиннее предела"),
            ProfileError::LinkBackwards => {
                de::Error::custom("связь кончилась не позже, чем появилась")
            }
        })?;
        Ok(data)
    }
}

/// Профиль ИП — запись.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    meta: RecordMeta,
    data: ProfileData,
}

impl Stored for Profile {
    const KIND: &'static str = "profile";

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }
}

impl Profile {
    /// Команда «сохранить профиль»: новый профиль или правка прежнего,
    /// прочитанного в той же транзакции (`existing`). `Ok(None)` — данные не
    /// изменились, и записывать нечего: запись не становится «новее» без
    /// настоящей правки.
    pub fn save(
        existing: Option<Profile>,
        data: ProfileData,
        now: Timestamp,
    ) -> Result<Option<Profile>, ProfileError> {
        data.check()?;
        Ok(match existing {
            Some(profile) if profile.data == data => None,
            Some(mut profile) => {
                profile.meta.touch(now);
                profile.data = data;
                Some(profile)
            }
            None => Some(Self {
                meta: RecordMeta::new(now),
                data,
            }),
        })
    }

    /// Постоянный идентификатор профиля — под ним же лежит его логотип.
    pub const fn id(&self) -> RecordId {
        self.meta.id()
    }

    /// Данные профиля.
    pub const fn data(&self) -> &ProfileData {
        &self.data
    }

    /// Профиль, с которым работает окно, из всех записей вида: живой,
    /// изменённый последним. Живых бывает больше одного, когда профиль
    /// заполнили на двух устройствах и слили копии (задача 41); тогда
    /// остальные лежат нетронутыми.
    pub fn current(profiles: Vec<Profile>) -> Option<Profile> {
        profiles
            .into_iter()
            .filter(|profile| !profile.meta.is_deleted())
            .max_by_key(|profile| profile.meta.modified())
    }
}

#[cfg(test)]
mod tests;
