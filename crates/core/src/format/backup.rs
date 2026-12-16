//! Файл резервной копии: все записи в одном файле под паролем (задача 7).
//!
//! Браузер может стереть данные сам (Правило 6), а сервера с копией у нас
//! нет: файл копии — единственная страховка и способ перенести данные на
//! другое устройство. Пароль на файле — решение человека 2026-10-12: файл
//! лежит в «Загрузках» и в мессенджерах, а в нём все деньги ИП.
//!
//! # Что в файле
//!
//! Снаружи — JSON: открытая шапка, замок и шифротекст.
//!
//! ```json
//! {"file":"kvartik-backup","format_version":1,"app_version":"0.0.8",
//!  "created":1760270400000,
//!  "kdf":{"name":"PBKDF2-SHA256","iterations":600000,"salt":"…"},
//!  "cipher":{"name":"AES-256-GCM","iv":"…"},
//!  "data":"…"}
//! ```
//!
//! Шапка открыта, чтобы копию новее программы отвергнуть целиком, до
//! вопроса о пароле и до разбора записей (Правило 2): человек услышит
//! «откройте новую версию», а не «пароль не подходит». В `data` — тот же
//! JSON, только с записями вместо замка:
//!
//! ```json
//! {"file":"kvartik-backup","format_version":1,"app_version":"0.0.8",
//!  "created":1760270400000,"records":[{"kind":"client","record":{…}},…]}
//! ```
//!
//! Шапка повторена внутри, и после расшифровки обе сверяются ([`read`]):
//! подлинность того, что внутри, подтверждает шифр, а через неё — и шапки
//! снаружи. Подменить в ней версию или дату незаметно нельзя.
//!
//! Записи внутри — без своего конверта: все они той версии формата, что
//! у файла. Копия собирается из базы разбором каждой записи ([`collect`]),
//! поэтому записи прошлых версий в ней уже переведены в текущую.
//!
//! С версии 6 (0.0.27) открытый текст перед шифром сжат ([`pack`]) —
//! DEFLATE без обёртки (RFC 1951): во вложениях книги (задача 14) байты
//! файлов лежат base64, а он сжимается на четверть, текст записей — в разы.
//! Сжимать после шифра бесполезно: шифротекст неотличим от случайных
//! байтов. Сжат ли текст, говорит версия в шапке, а не отдельное поле:
//! версии 1–5 не сжимали, с 6-й сжимают всегда.
//!
//! # Кусками, с паузой
//!
//! С файлами книги копия — десятки мегабайт, и разбор, сжатие и base64
//! одним куском держали страницу секундами (замер 0.0.27: 20 МБ —
//! кадр в 5,7 с на телефоне). Поэтому долгие шаги — `*_sliced` — идут
//! кусками по [`SLICE_BYTES`] и между ними ждут паузу, которую даёт окно:
//! отдать управление браузеру (Правило 1). Ядро паузу не выбирает и часов
//! не знает — меряет работу байтами. Те же шаги без пауз (`collect`,
//! `pack`, `seal`, `open`, `read`) — та же работа одним куском: так их
//! зовут тесты и ядро.
//!
//! # Частями
//!
//! Файл копии не бывает больше [`MAX_FILE_BYTES`]: такой программа не
//! откроет. Копия, которая в него не влезает, с версии 27 (0.0.181,
//! задача 117) — несколько файлов, частей ([`split`]): в каждом не больше
//! [`PART_PLAIN_BYTES`] открытого текста, записи без файлов книги — первыми
//! (у копии одного ИП они почти всегда влезают в первую часть, а у конторы на
//! десятки ИП могут уйти и во вторую), файлы книги — по порядку после них. В шапке части — её номер, сколько их
//! и общий идентификатор копии ([`Part`]): так окно говорит, что это часть
//! и какие ещё остались. Восстановление сливает и ничего не стирает, поэтому
//! каждая часть — копия сама по себе и ложится одна, в любом порядке. Для
//! этого в каждой части — записи, по которым её узнаёт восстановление:
//! профили ИП (ни один ли это ИП, [`relation`]) и записи ИП конторы (куда
//! ложится запись с меткой базы, [`whole`]). Убрать что-то из файла,
//! а не из базы, нельзя: обещание «удалённое восстанавливается» держится
//! и на убранных файлах книги (выбор задачи 64), — поэтому части, а не копия
//! без файлов и не стёртые байты убранных (разбор задачи 117).
//!
//! Что меняет этот файл — меняет версию формата ([`FORMAT_VERSION`]):
//! шапку, замок, имена шифра, вид записи в списке. Прошлые версии читаются
//! по своему номеру; образец копии каждой выпущенной версии лежит
//! в `crates/core/tests/backups/` (Правило 2).
//!
//! # Шифр
//!
//! Шифрует окно — WebCrypto браузера (`crates/app/src/platform/crypto.rs`):
//! он работает вне главного потока и не тянет в wasm своей криптографии.
//! Ядро собирает и читает всё вокруг шифра и задаёт его параметры.
//!
//! # Слияние
//!
//! Копия не заменяет базу, а сливается с ней по идентификатору и моменту
//! изменения записи ([`merge`]): из двух записей с одним идентификатором
//! остаётся изменённая позже, а записи, которых в копии нет, остаются как
//! были. Так восстановление из старой копии не стирает того, что сделано
//! после неё, а метка удаления переезжает вместе с записью (CLAUDE.md,
//! «Записи не стираются»). На этом держится и второе устройство (задача 41):
//! копия с одного, восстановленная на другом, и обратно — и у обоих все
//! записи обоих. Из двух правок одной записи каждое поле берётся с той
//! стороны, где его правили позже по часам её устройства (`format::fields`,
//! задача 116), а у документа — выпущенный целиком, а не черновик
//! ([`issues`]), — поэтому о часах, которые спешат, окно говорит
//! ([`ahead`]), а номера документов выдаёт одно устройство
//! (`model::document`).
//!
//! Копию другого ИП — ни общей записи профиля, ни общего ՀՎՀՀ — окно до
//! записи показывает человеку вместе с ИП программы и сливает только по его
//! ответу ([`relation`], с 0.0.85): по идентификаторам записи двух ИП не
//! совпадут, и слияние молча положило бы их рядом.

mod laid;
mod stream;

pub use laid::Laid;
pub use stream::{Grew, Layout, Packed, Packer, Stream, plan};

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use super::{
    FIRST_VERSION, FORMAT_VERSION, FormatError, Stored, base64, decode_record, fields, split_raw,
    wrap,
};
use crate::i18n::Lang;
use crate::license::{License, OfficeLicense};
use crate::model::attachment::Attachment;
use crate::model::client::Client;
use crate::model::date::Date;
use crate::model::document::{DocKind, Document};
use crate::model::ledger::{Operation, OperationData};
use crate::model::logo::{IssuedLogo, Logo};
use crate::model::office::Ip;
use crate::model::payroll::{Employee, Salary};
use crate::model::profile::{Localized, Profile};
use crate::model::record::{RecordId, RecordMeta, Timestamp};
use crate::model::recurring::Recurring;
use crate::model::text::Line;
use crate::model::tin::Tin;
use crate::tax::closing::Closing;
use crate::tax::opening::Opening;
use crate::tax::paid::Paid;

/// Метка файла копии: по ней свой файл отличается от чужого JSON. Часть
/// формата — не меняется и при смене имени программы (задача 16).
pub const FILE_MARK: &str = "kvartik-backup";

/// Больше этого файл копии не читается — проверяется до чтения
/// (Правило 13): файл в гигабайт повесил бы страницу, а то и закрыл бы её
/// на телефоне. Год работы занятого ИП без вложений — около 2 МБ текста
/// (600 документов по 1–2 КБ и тысяча операций книги по полкилобайта),
/// а сжатым — сотни килобайт. Место занимают вложения (задача 14): фото
/// чека — сотни килобайт, и 128 МБ — это около трёхсот фото по
/// 300 КБ (base64 и шифр — ещё треть). Предел был 32 МБ до вложений.
/// Копию больше предела окно с 0.0.181 делит на части ([`split`],
/// задача 117), а до того не делало вовсе: такая не открылась бы.
pub const MAX_FILE_BYTES: u64 = 128 << 20;

/// С этой версии формата открытый текст копии сжат перед шифром ([`pack`]).
const PACKED_SINCE: u32 = 6;

/// С этой версии формата копия бывает частями ([`Part`]): шапки прежних
/// версий части не несут, и такая шапка у них — порча.
const PARTS_SINCE: u32 = 27;

/// Больше стольких частей у копии не бывает: 999 файлов по
/// [`PART_PLAIN_BYTES`] — около 90 ГБ, больше, чем браузер даёт сайту на
/// телефоне. Предел проверяется и при чтении шапки (Правило 13): номер части
/// окно показывает человеку.
pub const MAX_PARTS: u16 = 999;

/// Сколько байтов открытого текста — не больше — кладётся в один файл копии
/// ([`split`]). Файл из такого текста не больше [`MAX_FILE_BYTES`] при
/// любых данных ([`sealed_bound`]): файлы книги — уже сжатые JPEG и PDF,
/// и сжатие их почти не уменьшает, а base64 шифротекста — ещё треть.
pub const PART_PLAIN_BYTES: usize = 94 << 20;

/// Шапка файла копии с замком и кавычками `data` — не длиннее: метка,
/// версии, момент, часть, соль до 64 байтов в base64, вектор — около
/// 400 знаков.
const SEALED_HEAD_BYTES: usize = 1 << 10;

/// Сколько байтов — не больше — займёт файл копии из `plain` байтов
/// открытого текста. Сжатие DEFLATE, которому нечего сжать, пишет блоки
/// «как есть» и прибавляет к ним по 5 байтов на 64 КиБ (RFC 1951, §3.2.4) —
/// здесь с запасом, по килобайту на мегабайт; потом метка подлинности шифра
/// и base64: три байта — четыре знака.
pub const fn sealed_bound(plain: usize) -> usize {
    SEALED_HEAD_BYTES + (packed_bound(plain) + TAG_BYTES).div_ceil(3) * 4
}

const _: () = assert!(sealed_bound(PART_PLAIN_BYTES) <= MAX_FILE_BYTES as usize);

/// Больше этого открытый текст копии не разжимается: разжатие
/// останавливается на пределе, а не после (Правило 13), — иначе
/// подложенный файл в килобайты разжался бы в гигабайты нулей и закрыл бы
/// страницу. Настоящий текст больше файла не намного: файлы вложений
/// в base64 сжимаются на четверть, а файл копии — сам base64 шифротекста.
/// Вдвое больше предела файла — с запасом на текст записей, который
/// сжимается в разы.
pub const MAX_PLAIN_BYTES: usize = 2 * MAX_FILE_BYTES as usize;

/// Сколько байтов работы между паузами у шагов `*_sliced`: полмегабайта —
/// около 12 мс сжатия в wasm на машине автора и до 80 мс с замедлением
/// процессора ×4 (замер 0.0.28; мегабайт там давал кадры по 160 мс):
/// страница стоит не дольше нескольких кадров, а пауз на копию в 20 МБ —
/// сотня.
pub const SLICE_BYTES: usize = 512 << 10;

/// Сколько весит в счётчике пауз запись короче этого: разбор мелкой записи
/// с её полями дороже, чем столько же байтов base64 файла, — 2 000 записей
/// книги по полкилобайта без этого шли одним куском почти в полсекунды
/// на телефоне (замер 0.0.28).
pub(super) const RECORD_WEIGHT: usize = 4 << 10;

/// Работа целиком, без пауз: будущее, которое ни разу не ждёт (`no_pause`),
/// готово с первого опроса.
pub(super) fn at_once<F: Future>(work: F) -> F::Output {
    let mut work = pin!(work);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = work.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// Пауза, которая не ждёт.
pub(super) fn no_pause() -> std::future::Ready<()> {
    std::future::ready(())
}

/// Счётчик работы: набрался кусок в [`SLICE_BYTES`] — пауза.
pub(super) struct Meter<'p, P> {
    pause: &'p mut P,
    done: usize,
}

impl<'p, P, F> Meter<'p, P>
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    pub(super) fn new(pause: &'p mut P) -> Self {
        Self { pause, done: 0 }
    }

    /// Сделано ещё `bytes` байтов работы.
    pub(super) async fn add(&mut self, bytes: usize) {
        self.done += bytes;
        if self.done >= SLICE_BYTES {
            self.done = 0;
            (self.pause)().await;
        }
    }
}

/// Уровень сжатия `miniz_oxide`: первый, самый быстрый. Замер 2026-10-15
/// (задача 14, машина автора, сборка `release`): копия в 22 МБ — 2 МБ
/// текста и 60 вложений по 250 КБ — на уровне 1 сжимается до 68,8 % за
/// 86 мс, на уровнях 3 и 6 — до 69,1 % за 465–478 мс; 2 МБ текста — до
/// 4,8 % за 2 мс и до 2,8–2,9 % за 7–9 мс. Файлы вложений уже сжаты
/// (JPEG, PDF), и более высокий уровень лишь дольше держит страницу.
const PACK_LEVEL: u8 = 1;

/// Как из пароля получается ключ: PBKDF2 с HMAC-SHA-256.
pub const KDF_NAME: &str = "PBKDF2-SHA256";

/// Итераций PBKDF2 в каждой новой копии — столько советует OWASP для
/// PBKDF2-HMAC-SHA256: «600,000 iterations (recommended)» (Password Storage
/// Cheat Sheet, правка 2023-01-23; сверено по тексту от 2026-10-04).
/// Перебор пароля к украденному файлу идёт без нас и без счёта попыток,
/// и цену одной попытки задаёт только это число. Прочитанный файл несёт
/// своё число, и поднять его можно без новой версии формата.
pub const KDF_ITERATIONS: u32 = 600_000;

/// Больше итераций файл нести не может: иначе чужой файл с миллиардом
/// итераций занял бы устройство на часы. Предел — 10 000 000, верх, который
/// NIST SP 800-132 (§5.2) называет «для особо важных ключей».
pub(super) const MAX_KDF_ITERATIONS: u32 = 10_000_000;

/// Соль PBKDF2: 16 случайных байтов у каждого пароля — «не меньше 128 бит»
/// (NIST SP 800-132, §5.1).
pub const SALT_BYTES: usize = 16;

/// Соль длиннее читается (её длину выбирает писавший), но не без предела.
const MAX_SALT_BYTES: usize = 64;

/// Шифр: AES-256 в режиме GCM, метка подлинности — 128 бит.
pub const CIPHER_NAME: &str = "AES-256-GCM";

/// Вектор GCM — 12 случайных байтов у каждого файла. Соль у пароля
/// устройства одна, и ключ у его копий общий, поэтому вектор обязан быть
/// новым у каждого файла: со случайным 96-битным вектором один ключ годится
/// на 2³² шифрований (NIST SP 800-38D, §8.3) — это копия каждую минуту
/// восемь тысяч лет.
pub const IV_BYTES: usize = 12;

/// Метка подлинности GCM в конце шифротекста.
pub(super) const TAG_BYTES: usize = 16;

/// Проверочное значение пароля на устройстве ([`DeviceKey`]) — SHA-256.
pub const CHECK_BYTES: usize = 32;

/// Пароль копии — не короче стольких знаков: столько требует NIST
/// SP 800-63B-4 (§3.1.1.2, 2025-07-31) от пароля, который один защищает
/// вход. Файл копии защищён хуже входа: он лежит где угодно, и перебор
/// идёт без счёта попыток, — а SP 800-132 (приложение A.1) называет слабыми
/// фразы короче 20 знаков. Поэтому окно советует фразу из нескольких слов,
/// а не сложные знаки. Знак — точка кода Unicode, как там же.
pub const MIN_PASSWORD_CHARS: usize = 15;

/// Через столько дней без копии окно напоминает о ней при каждом открытии
/// (Правило 2).
pub const REMIND_AFTER_DAYS: i32 = 7;

/// Вид записи, который копия знает: имя и разбор.
#[derive(Clone, Copy)]
pub struct Kind {
    name: &'static str,
    check: fn(u32, &RawValue) -> Result<Checked, FormatError>,
    canon: fn(&str) -> Result<Checked, FormatError>,
}

impl Kind {
    /// Вид записей типа `T`.
    pub const fn of<T: Stored>() -> Self {
        Self {
            name: T::KIND,
            check: check::<T>,
            canon: canon::<T>,
        }
    }

    /// Имя вида — `Stored::KIND`.
    pub const fn name(self) -> &'static str {
        self.name
    }
}

/// Все виды записей программы — то, что копия забирает из базы и кладёт
/// обратно.
///
/// **Новый тип записи (`impl Stored`) — новой строкой здесь**, в той же
/// задаче. Забытый вид не пропадёт молча: копия посчитает его записи
/// нечитаемыми и скажет об этом словами, а браузерный тест копии с ним
/// упадёт. Новый вид — это ещё и новая версия формата (шапка
/// `format/mod.rs`), и образец копии с его записью (Правило 2).
pub const KINDS: &[Kind] = &[
    Kind::of::<Profile>(),
    Kind::of::<Logo>(),
    Kind::of::<Client>(),
    Kind::of::<Document>(),
    Kind::of::<Recurring>(),
    Kind::of::<Operation>(),
    Kind::of::<Attachment>(),
    Kind::of::<Closing>(),
    Kind::of::<License>(),
    Kind::of::<Opening>(),
    Kind::of::<IssuedLogo>(),
    Kind::of::<Paid>(),
    // Работник и зарплата (задача 131 — этап 4 задачи 148): без нового номера
    // формата — у людей их нет, пока окно их не заводит; номер поднимет этап
    // 5 (шапка `format::FORMAT_VERSION`, версия 31).
    Kind::of::<Employee>(),
    Kind::of::<Salary>(),
];

/// Виды записей конторы (задача 38): то, что копия всех ИП берёт из базы
/// конторы и кладёт обратно, — список ИП и ключи «Pro». В базу ИП они не идут
/// никогда.
pub const OFFICE_KINDS: &[Kind] = &[Kind::of::<Ip>(), Kind::of::<OfficeLicense>()];

/// Все виды, какие бывают в файле копии: записи баз ИП и записи конторы.
/// Файл разбирается этим списком, а где чему лежать, решает метка базы
/// ([`Entry::base`]). Ровно [`KINDS`] и [`OFFICE_KINDS`] вместе — это
/// держит тест: забытый здесь вид сделал бы файл всех ИП нечитаемым.
pub const FILE_KINDS: &[Kind] = &[
    Kind::of::<Profile>(),
    Kind::of::<Logo>(),
    Kind::of::<Client>(),
    Kind::of::<Document>(),
    Kind::of::<Recurring>(),
    Kind::of::<Operation>(),
    Kind::of::<Attachment>(),
    Kind::of::<Closing>(),
    Kind::of::<License>(),
    Kind::of::<Opening>(),
    Kind::of::<IssuedLogo>(),
    Kind::of::<Paid>(),
    Kind::of::<Employee>(),
    Kind::of::<Salary>(),
    Kind::of::<Ip>(),
    Kind::of::<OfficeLicense>(),
];

fn find(kinds: &[Kind], name: &str) -> Option<Kind> {
    kinds.iter().copied().find(|kind| kind.name == name)
}

/// Запись после разбора своим видом.
struct Checked {
    meta: RecordMeta,
    record: Box<RawValue>,
}

/// Разбор записи вида `T` той версии формата, которой она сделана, и запись
/// её обратно — уже в текущей.
///
/// Запись текущей версии ложится тем же текстом: разобрать её нужно —
/// это проверка, — а записывать заново незачем: что программа пишет, то
/// она и читает, слово в слово. Так файлы книги не перекодируются в base64
/// второй раз — у копии с файлами это была треть разбора (замер 0.0.28).
fn check<T: Stored>(version: u32, record: &RawValue) -> Result<Checked, FormatError> {
    let parsed: T = decode_record(version, record.get())?;
    moments_fit(parsed.meta())?;
    let json = if version == FORMAT_VERSION {
        record.to_owned()
    } else {
        serde_json::value::to_raw_value(&parsed).expect(
            "запись в JSON не падает: в типах записей нет ни словарей с ключами-структурами, ни своих ошибок",
        )
    };
    Ok(Checked {
        meta: parsed.meta().clone(),
        record: json,
    })
}

/// Моменты правки полей записи годятся (`format::fields`): общие поля
/// записи их не проверяют, а запись копии и кода — чужой ввод (Правило 13).
fn moments_fit(meta: &RecordMeta) -> Result<(), FormatError> {
    if fields::valid(meta) {
        Ok(())
    } else {
        Err(FormatError::Damaged(
            "моменты правки полей негодные".to_owned(),
        ))
    }
}

/// Запись вида `T` текущей версии, собранная не программой, — слитая по
/// полям (`format::fields`): разобрать — проверка, что такая запись бывает,
/// а записать заново — тем же текстом, что дала бы команда: поля по порядку
/// типа. Иначе одна запись на двух устройствах лежала бы разными строками,
/// и слияние считало бы её изменённой.
fn canon<T: Stored>(record: &str) -> Result<Checked, FormatError> {
    let parsed: T = decode_record(FORMAT_VERSION, record)?;
    moments_fit(parsed.meta())?;
    Ok(Checked {
        meta: parsed.meta().clone(),
        record: serde_json::value::to_raw_value(&parsed).expect(
            "запись в JSON не падает: в типах записей нет ни словарей с ключами-структурами, ни своих ошибок",
        ),
    })
}

/// Сколько записей каких видов — для слов итога (задача 124, п. 21): «счета
/// и акты — 14, клиенты — 3, записи книги — 40» вместо «новых записей — 57».
/// Человек узнаёт четыре вида; остальное — профиль, логотипы, повторы,
/// закрытые кварталы, ключи, начальные остатки, ИП конторы — «прочее».
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tally {
    /// Счета и акты.
    pub documents: usize,
    pub clients: usize,
    /// Записи книги доходов и расходов.
    pub ledger: usize,
    /// Файлы книги.
    pub files: usize,
    pub other: usize,
}

impl Tally {
    /// Записи по видам.
    pub fn of<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Self {
        let mut tally = Self::default();
        for entry in entries {
            let slot = match entry.kind() {
                kind if kind == Document::KIND => &mut tally.documents,
                kind if kind == Client::KIND => &mut tally.clients,
                kind if kind == Operation::KIND => &mut tally.ledger,
                kind if kind == Attachment::KIND => &mut tally.files,
                _ => &mut tally.other,
            };
            *slot += 1;
        }
        tally
    }

    /// Всего записей.
    pub const fn total(&self) -> usize {
        self.documents + self.clients + self.ledger + self.files + self.other
    }

    /// Сумма двух — у копии всех ИП и у цепочки частей.
    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self {
            documents: self.documents + other.documents,
            clients: self.clients + other.clients,
            ledger: self.ledger + other.ledger,
            files: self.files + other.files,
            other: self.other + other.other,
        }
    }
}

/// Запись копии: разобрана своим видом и записана в текущей версии формата.
#[derive(Clone, Debug)]
pub struct Entry {
    kind: &'static str,
    meta: RecordMeta,
    record: Box<RawValue>,
    base: Option<RecordId>,
}

impl Entry {
    /// Вид записи.
    pub const fn kind(&self) -> &'static str {
        self.kind
    }

    /// Чья база — у копии всех ИП: идентификатор записи ИП конторы
    /// (`model::office::Ip`). `None` — копия одного ИП или сама запись
    /// конторы.
    pub const fn base(&self) -> Option<RecordId> {
        self.base
    }

    /// Та же запись с меткой базы ИП `ip` — для копии всех ИП.
    pub fn in_base(self, ip: RecordId) -> Self {
        Self {
            base: Some(ip),
            ..self
        }
    }

    /// Та же запись без метки — для своей базы.
    pub(crate) fn untagged(self) -> Self {
        Self { base: None, ..self }
    }

    /// Общие поля записи.
    pub const fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    /// Сколько байтов — не больше — запись займёт в открытом тексте копии:
    /// по этому числу копия делится на части ([`split`], [`Layout`]).
    pub fn plain_bytes(&self) -> usize {
        self.record.get().len() + RECORD_FRAME_BYTES
    }

    /// Идёт ли запись в каждую часть копии: по ней восстановление узнаёт
    /// часть (шапка модуля, «Частями»). Профиль — ни один ли это ИП
    /// ([`relation`]), ИП конторы — куда лечь записям с меткой его базы
    /// ([`whole`]). Их мало и они маленькие.
    pub fn in_every_part(&self) -> bool {
        self.kind == Profile::KIND || self.kind == Ip::KIND
    }

    /// Файл ли это книги: файлы идут в частях после остальных записей.
    pub fn is_file(&self) -> bool {
        is_file_kind(self.kind)
    }

    /// Строка для базы — та же, что дал бы `format::encode`.
    pub fn stored(&self) -> String {
        wrap(self.record.get())
    }

    /// Поля записи в JSON текущей версии — без конверта.
    pub(crate) fn record(&self) -> &str {
        self.record.get()
    }

    /// То же — куском JSON: так запись ложится в код передачи
    /// (`format::sync`).
    pub(super) fn raw(&self) -> &RawValue {
        &self.record
    }
}

/// Запись базы как она лежит: вид и идентификатор — из ключа, текст — из
/// значения; `None` — значение не строка.
#[derive(Clone, Copy, Debug)]
pub struct Raw<'a> {
    pub kind: &'a str,
    pub id: &'a str,
    pub text: Option<&'a str>,
}

/// Запись базы для [`collect`] — займом ([`Raw`]) или своей: выгрузка окна,
/// отданная по своей, отпускает текст каждой записи сразу после её разбора
/// (задача 122). Займом выгрузка и разобранные записи лежали бы в памяти
/// разом — два размера копии, а у копии с файлами книги это сотни мегабайт.
pub trait AsRaw {
    /// Запись как она лежит.
    fn as_raw(&self) -> Raw<'_>;
}

impl AsRaw for Raw<'_> {
    fn as_raw(&self) -> Raw<'_> {
        *self
    }
}

/// Запись базы, разобранная своим видом и проверенная по ключу.
pub(super) fn read_stored(kinds: &[Kind], raw: Raw<'_>) -> Result<Entry, FormatError> {
    let text = raw
        .text
        .ok_or_else(|| FormatError::Damaged("значение не строка".to_owned()))?;
    // Версия — раньше вида: незнакомый вид новее программы — это запись
    // новой версии, а не порча.
    let (version, record) = split_raw(text)?;
    let kind = find(kinds, raw.kind)
        .ok_or_else(|| FormatError::Damaged(format!("вид «{}» программе незнаком", raw.kind)))?;
    let checked = (kind.check)(version, record)?;
    if checked.meta.id().to_string() != raw.id {
        return Err(FormatError::Damaged(
            "запись лежит не под своим идентификатором".to_owned(),
        ));
    }
    Ok(Entry {
        kind: kind.name,
        meta: checked.meta,
        record: checked.record,
        base: None,
    })
}

/// Запись вида `kind` версии формата `version` из чужого текста — разобранная
/// своим видом и в текущей версии, без метки базы: так её читает код
/// передачи (`format::sync`). Вид, которого нет в `kinds`, — порча.
pub(super) fn entry_of(
    kinds: &[Kind],
    kind: &str,
    version: u32,
    record: &RawValue,
) -> Result<Entry, FormatError> {
    let found = find(kinds, kind)
        .ok_or_else(|| FormatError::Damaged(format!("вид «{kind}» программе незнаком")))?;
    let checked = (found.check)(version, record)?;
    Ok(Entry {
        kind: found.name,
        meta: checked.meta,
        record: checked.record,
        base: None,
    })
}

impl Entry {
    /// Запись `record`, которую собрало само слияние, — развилку документа,
    /// выпущенного дважды (задача 174), — с меткой базы `base` той записи,
    /// из которой она вышла. Записывается так же, как её записала бы
    /// команда.
    fn of<T: Stored>(record: &T, base: Option<RecordId>) -> Result<Self, FormatError> {
        let text = serde_json::to_string(record)
            .map_err(|error| FormatError::Damaged(error.to_string()))?;
        let checked = canon::<T>(&text)?;
        Ok(Self {
            kind: T::KIND,
            meta: checked.meta,
            record: checked.record,
            base,
        })
    }
}

/// Записи базы, собранные для копии.
#[derive(Debug)]
pub struct Collected {
    entries: Vec<Entry>,
    unreadable: Vec<String>,
}

impl Collected {
    /// Записи, которые войдут в копию.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Что не вошло: по строке на нечитаемую запись — вид, идентификатор
    /// и причина, для консоли разработчика. Человеку окно говорит число.
    pub fn unreadable(&self) -> &[String] {
        &self.unreadable
    }

    /// Записи и что не вошло — без копирования: копия всех ИП складывает
    /// записи всех баз в один файл (задача 38), и с файлами книги это
    /// десятки мегабайт.
    pub fn into_parts(self) -> (Vec<Entry>, Vec<String>) {
        (self.entries, self.unreadable)
    }
}

/// Собрать копию из всех записей базы.
///
/// Каждая запись разбирается своим видом, как при чтении, и ложится в копию
/// в текущей версии формата: копия, которую нельзя прочесть, хуже никакой —
/// она обещает то, чего не вернёт.
///
/// Запись новее программы — отказ целиком ([`FormatError::Newer`]): её
/// пишет более новая версия в другой вкладке, и копию сделает она. Нечитаемая
/// запись копию не останавливает — без копии остальные остались бы без
/// страховки, — а пропускается и называется в [`Collected::unreadable`].
pub fn collect<R: AsRaw>(
    kinds: &[Kind],
    raw: impl IntoIterator<Item = R>,
) -> Result<Collected, FormatError> {
    at_once(collect_sliced(kinds, raw, &mut no_pause))
}

/// [`collect`] кусками: пауза — после каждого мегабайта разобранных записей.
/// Запись, отданная по своей, уходит из памяти, как только разобрана.
pub async fn collect_sliced<R, P, F>(
    kinds: &[Kind],
    raw: impl IntoIterator<Item = R>,
    pause: &mut P,
) -> Result<Collected, FormatError>
where
    R: AsRaw,
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let mut meter = Meter::new(pause);
    let mut entries = Vec::new();
    let mut unreadable = Vec::new();
    for owned in raw {
        let item = owned.as_raw();
        match read_stored(kinds, item) {
            Ok(entry) => entries.push(entry),
            Err(FormatError::Newer { found }) => return Err(FormatError::Newer { found }),
            Err(FormatError::Damaged(why)) => {
                unreadable.push(format!("{} {}: {why}", item.kind, item.id));
            }
        }
        let bytes = item.text.map_or(0, str::len).max(RECORD_WEIGHT);
        drop(owned);
        meter.add(bytes).await;
    }
    Ok(Collected {
        entries,
        unreadable,
    })
}

/// Идентификатор одной копии, сделанной частями: общий у всех её частей
/// (задача 117). По нему окно узнаёт, что две части — одной копии.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CopyId(uuid::Uuid);

impl CopyId {
    /// Новый: та же случайность, что у идентификаторов записей
    /// (`RecordId::random`).
    fn random() -> Self {
        Self(uuid::Uuid::new_v4())
    }
}

/// Часть копии (задача 117): какая из скольких и какой копии. В шапке файла
/// — `"part":{"copy":"…","number":2,"of":3}`; у копии одним файлом поля нет.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    copy: CopyId,
    number: u16,
    of: u16,
}

impl Part {
    /// Копия, чья это часть.
    pub const fn copy(&self) -> CopyId {
        self.copy
    }

    /// Номер части — с единицы.
    pub const fn number(&self) -> u16 {
        self.number
    }

    /// Сколько частей у копии — две и больше.
    pub const fn of(&self) -> u16 {
        self.of
    }

    /// Годится ли часть: номер от единицы до числа частей, частей — от двух
    /// до [`MAX_PARTS`]. Шапка — чужой ввод (Правило 13).
    const fn fits(&self) -> bool {
        self.number >= 1 && self.number <= self.of && self.of >= 2 && self.of <= MAX_PARTS
    }
}

/// Имя файла части: `kvartik-2026-11-23.json` — `kvartik-2026-11-23-1of3.json`;
/// у копии одним файлом — само имя. Номер — в конце, перед расширением: по
/// имени человек видит, сколько файлов у копии и какой из них какой.
pub fn part_file_name(name: &str, part: Option<Part>) -> String {
    match (part, name.strip_suffix(".json")) {
        (Some(part), Some(stem)) => format!("{stem}-{}.json", part_mark(part.number, part.of)),
        _ => name.to_owned(),
    }
}

/// Метка части в имени файла — `1of3`: по ней окно называет человеку части,
/// которых не хватает (задача 123), той же записью, что [`part_file_name`].
pub fn part_mark(number: u16, of: u16) -> String {
    format!("{number}of{of}")
}

/// Номер части и их число из конца имени, как его пишет [`part_file_name`]:
/// `1of3`. `None` — не по образцу: с нулём впереди, номер больше числа,
/// частей меньше двух или больше [`MAX_PARTS`].
pub(super) fn part_of_name(text: &str) -> Option<(u16, u16)> {
    let (number, of) = text.split_once("of")?;
    let read = |digits: &str| {
        let plain = !digits.is_empty()
            && !digits.starts_with('0')
            && digits.bytes().all(|byte| byte.is_ascii_digit());
        plain.then(|| digits.parse::<u16>().ok()).flatten()
    };
    let (number, of) = (read(number)?, read(of)?);
    (number <= of && (2..=MAX_PARTS).contains(&of)).then_some((number, of))
}

/// Шапка копии: какой версией программы и когда сделана, а у копии
/// частями — какая это часть.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Header {
    format_version: u32,
    app_version: String,
    created: Timestamp,
    part: Option<Part>,
}

impl Header {
    /// Шапка новой копии: версия формата — этой программы.
    pub fn new(app_version: &str, created: Timestamp) -> Self {
        Self {
            format_version: FORMAT_VERSION,
            app_version: app_version.to_owned(),
            created,
            part: None,
        }
    }

    /// Та же шапка — у части `part`.
    fn with_part(&self, part: Part) -> Self {
        Self {
            part: Some(part),
            ..self.clone()
        }
    }

    /// Какая это часть копии; `None` — копия одним файлом.
    pub const fn part(&self) -> Option<Part> {
        self.part
    }

    /// Что несёт файл копии ([`merge`]): копия одним файлом — все записи,
    /// часть копии частями — только часть.
    pub const fn scope(&self) -> Scope {
        if self.part.is_some() {
            Scope::Part
        } else {
            Scope::Whole
        }
    }

    /// Версия формата копии.
    pub const fn format_version(&self) -> u32 {
        self.format_version
    }

    /// Версия программы, которая сделала копию: `0.0.8`.
    pub fn app_version(&self) -> &str {
        &self.app_version
    }

    /// Когда копия сделана — по часам устройства, которое её сделало.
    pub const fn created(&self) -> Timestamp {
        self.created
    }
}

/// Открытый текст копии — то, что окно шифрует.
#[derive(Serialize)]
struct PlainOut<'a> {
    file: &'static str,
    format_version: u32,
    app_version: &'a str,
    created: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    part: Option<Part>,
    records: Vec<RecordOut<'a>>,
}

#[derive(Serialize)]
struct RecordOut<'a> {
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<RecordId>,
    record: &'a RawValue,
}

/// Открытый текст копии: шапка и записи — JSON, ещё не сжатый ([`pack`]).
/// Записи — все записи копии или записи одной её части ([`split`]).
pub fn plaintext<'e>(header: &Header, entries: impl IntoIterator<Item = &'e Entry>) -> String {
    serde_json::to_string(&PlainOut {
        file: FILE_MARK,
        format_version: header.format_version,
        app_version: &header.app_version,
        created: header.created,
        part: header.part,
        records: entries
            .into_iter()
            .map(|entry| RecordOut {
                kind: entry.kind,
                base: entry.base,
                record: &entry.record,
            })
            .collect(),
    })
    .expect("копия в JSON не падает: записи уже в JSON, остальное — строки и числа")
}

/// Шапка открытого текста до записей: `{"file":…,"part":…,"records":[` —
/// тот же текст, с которого начинается [`plaintext`].
fn plain_head(header: &Header) -> String {
    #[derive(Serialize)]
    struct HeadOut<'a> {
        file: &'static str,
        format_version: u32,
        app_version: &'a str,
        created: Timestamp,
        #[serde(skip_serializing_if = "Option::is_none")]
        part: Option<Part>,
    }
    let mut head = serde_json::to_string(&HeadOut {
        file: FILE_MARK,
        format_version: header.format_version,
        app_version: &header.app_version,
        created: header.created,
        part: header.part,
    })
    .expect("шапка в JSON не падает: в ней только строки и числа");
    head.pop();
    head.push_str(r#","records":["#);
    head
}

/// Конец открытого текста после записей.
const PLAIN_TAIL: &str = "]}";

/// То, что окно шифрует: открытый текст копии ([`plaintext`]), сжатый
/// DEFLATE (RFC 1951) — так пишет версия формата 6 и новее.
pub fn pack<'e>(header: &Header, entries: impl IntoIterator<Item = &'e Entry>) -> Vec<u8> {
    at_once(pack_sliced(header, entries, &mut no_pause))
}

/// [`pack`] кусками: пауза — после каждого мегабайта записей. Открытый
/// текст целиком не собирается: записи идут в сжатие по одной ([`Packer`]).
pub async fn pack_sliced<'e, P, F>(
    header: &Header,
    entries: impl IntoIterator<Item = &'e Entry>,
    pause: &mut P,
) -> Vec<u8>
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let entries: Vec<&Entry> = entries.into_iter().collect();
    let mut packer = Packer::new(header, plain_len(&entries));
    let mut meter = Meter::new(pause);
    for entry in entries {
        packer.add(entry);
        meter.add(entry.record.get().len().max(RECORD_WEIGHT)).await;
    }
    packer.finish().packed
}

/// Сколько байтов открытого текста — не больше — занимает запись вокруг
/// своих полей: `{"kind":"…","base":"…","record":…},` — вид, метка базы
/// и кавычки.
const RECORD_FRAME_BYTES: usize = 128;

/// Шапка открытого текста — не длиннее: метка, версии, момент и часть.
const PLAIN_HEAD_BYTES: usize = 512;

/// Сколько байтов — не больше — займёт открытый текст части с записями
/// `entries`, вместе с шапкой: по нему окно проверяет, что файл части
/// уложится в [`MAX_FILE_BYTES`] ([`sealed_bound`]), ещё до первой части.
pub fn plain_len(entries: &[&Entry]) -> usize {
    entries
        .iter()
        .map(|entry| entry.plain_bytes())
        .fold(PLAIN_HEAD_BYTES, usize::saturating_add)
}

/// Копия, разложенная по частям (задача 117): шапка и записи каждой. Влезает
/// вся в `limit` байтов открытого текста — одна часть с шапкой как есть,
/// без номера, и файл тот же, что до частей. Не влезает — частей несколько:
/// в каждой записи [`in_every_part`], потом записи без файлов книги, потом
/// файлы книги, всё — в порядке копии, пока часть не наберёт `limit`. Записей
/// без файлов больше `limit` — у конторы на десятки ИП — и граница части
/// пройдёт и между ними: восстановивший одну часть до остальных выпускать
/// не должен, и окно это говорит (ревью задачи 117).
/// Запись, которая и одна больше `limit`, ложится частью сама — и даёт файл
/// больше [`MAX_FILE_BYTES`], который окно не отдаст; у программы таких нет:
/// файл книги — не больше 2 МБ (`model::attachment::MAX_BYTES`).
///
/// `limit` окна — [`PART_PLAIN_BYTES`]; тесты делят мелко. Где кончается
/// часть, решает [`Layout`] — по одним размерам записей; им же копия всех
/// ИП делится, не держа в памяти всех записей ([`Stream`], задача 122).
pub fn split<'e>(
    header: &Header,
    entries: &'e [Entry],
    limit: usize,
) -> Vec<(Header, Vec<&'e Entry>)> {
    let all: Vec<&Entry> = entries.iter().collect();
    if plain_len(&all) <= limit {
        return vec![(header.clone(), all)];
    }
    let shared: Vec<&Entry> = entries
        .iter()
        .filter(|entry| entry.in_every_part())
        .collect();
    let shared_bytes = shared
        .iter()
        .map(|entry| entry.plain_bytes())
        .fold(0, usize::saturating_add);
    let mut layout = Layout::new(shared_bytes, limit);
    let mut parts: Vec<Vec<&Entry>> = vec![shared.clone()];
    for entry in in_order(entries.iter().filter(|entry| !entry.in_every_part())) {
        if layout.add(entry.plain_bytes()) {
            parts.push(shared.clone());
        }
        if let Some(part) = parts.last_mut() {
            part.push(entry);
        }
    }
    let of = u16::try_from(parts.len()).unwrap_or(u16::MAX);
    if of < 2 {
        return vec![(header.clone(), entries.iter().collect())];
    }
    let copy = CopyId::random();
    (1..=of)
        .zip(parts)
        .map(|(number, entries)| (header.with_part(Part { copy, number, of }), entries))
        .collect()
}

/// Записи одной базы глазами первого прохода копии всех ИП
/// ([`measure_sliced`], задача 122).
#[derive(Debug, Default)]
pub struct Measures {
    /// Размеры записей без файлов книги в открытом тексте
    /// ([`Entry::plain_bytes`]) — кроме общих — в порядке базы.
    pub records: Vec<usize>,
    /// Размеры файлов книги — в порядке базы.
    pub files: Vec<usize>,
    /// Общие записи частей ([`Entry::in_every_part`]) — разобранные.
    pub shared: Vec<Entry>,
}

/// Первый проход копии всех ИП по выгрузке одной базы (задача 122): размеры
/// записей и общие записи — для [`plan`]. Размер записи
/// текущей версии известен без разбора ([`measure`]), а прочие разбираются,
/// как у [`collect_sliced`], с паузой после каждого мегабайта разобранного.
/// Нечитаемая запись пропускается молча — её назовёт второй проход,
/// [`collect_sliced`]; запись новее программы — отказ, как там же.
pub async fn measure_sliced<R, P, F>(
    kinds: &[Kind],
    raw: impl IntoIterator<Item = R>,
    pause: &mut P,
) -> Result<Measures, FormatError>
where
    R: AsRaw,
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let mut meter = Meter::new(pause);
    let (mut records, mut files, mut shared) = (Vec::new(), Vec::new(), Vec::new());
    for owned in raw {
        let item = owned.as_raw();
        let (bytes, file) = match measure(item) {
            Measured::Sized { bytes, file } => (bytes, file),
            Measured::Parse => {
                let weight = item.text.map_or(0, str::len).max(RECORD_WEIGHT);
                let parsed = read_stored(kinds, item);
                meter.add(weight).await;
                match parsed {
                    Ok(entry) if entry.in_every_part() => {
                        shared.push(entry);
                        continue;
                    }
                    Ok(entry) => (entry.plain_bytes(), entry.is_file()),
                    Err(FormatError::Newer { found }) => return Err(FormatError::Newer { found }),
                    Err(FormatError::Damaged(_)) => continue,
                }
            }
        };
        if file {
            files.push(bytes);
        } else {
            records.push(bytes);
        }
    }
    Ok(Measures {
        records,
        files,
        shared,
    })
}

/// Файлы ли это книги — по виду записи в ключе базы: файлы копия всех ИП
/// кладёт после всех записей без файлов ([`in_order`]) и читает из базы
/// отдельно от них (задача 122).
pub fn is_file_kind(kind: &str) -> bool {
    kind == Attachment::KIND
}

/// Запись базы глазами первого прохода копии всех ИП ([`measure`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Measured {
    /// Размер записи в открытом тексте ([`Entry::plain_bytes`]); `file` —
    /// файл книги ([`Entry::is_file`]).
    Sized { bytes: usize, file: bool },
    /// Её надо разобрать: общая запись частей ([`Entry::in_every_part`]) —
    /// она нужна целиком, — или запись, чей размер в копии знает только
    /// разбор.
    Parse,
}

/// Размер записи базы в открытом тексте копии — без разбора, где можно
/// (задача 122): запись текущей версии в конверте программы (`format::wrap`)
/// идёт в копию тем же текстом ([`check`]: «запись текущей версии ложится
/// тем же текстом»), и [`Entry::plain_bytes`] у неё — длина этого текста
/// с рамкой. Запись прежней версии разбор переводит в текущую — её длину
/// знает только он. Первый проход копии всех ИП так узнаёт число частей,
/// не разбирая файлы книги дважды: второй разбор стоил копии в 135 МБ
/// около секунды (замер задачи 122). Испорченная запись, которую разбор
/// отверг бы, здесь сосчитана — частей по плану тогда больше, и лишние
/// выходят с одними общими записями ([`Stream::finish`]).
fn measure(raw: Raw<'_>) -> Measured {
    if raw.kind == Profile::KIND || raw.kind == Ip::KIND {
        return Measured::Parse;
    }
    let inner = raw
        .text
        .and_then(|text| text.strip_prefix(r#"{"format_version":"#))
        .and_then(|text| {
            let digits = text.bytes().take_while(u8::is_ascii_digit).count();
            let (version, rest) = text.split_at(digits);
            (version.parse::<u32>().ok() == Some(FORMAT_VERSION)).then_some(rest)
        })
        .and_then(|rest| rest.strip_prefix(r#","record":"#))
        .and_then(|rest| rest.strip_suffix('}'));
    match inner {
        Some(record) => Measured::Sized {
            bytes: record.len() + RECORD_FRAME_BYTES,
            file: is_file_kind(raw.kind),
        },
        None => Measured::Parse,
    }
}

/// Записи частей по порядку: без файлов книги — впереди, файлы — за ними,
/// и те и другие — в порядке копии. У программы записи без файлов почти
/// всегда влезают в первую часть, и восстановивший её одну видит счета
/// и книгу целиком (задача 117).
pub fn in_order<'e, I>(entries: I) -> impl Iterator<Item = &'e Entry>
where
    I: Iterator<Item = &'e Entry> + Clone,
{
    entries
        .clone()
        .filter(|entry| !entry.is_file())
        .chain(entries.filter(|entry| entry.is_file()))
}

/// Сжатие DEFLATE без обёртки (RFC 1951) уровнем `level` кусками по
/// [`SLICE_BYTES`] — поток один, и разжимается он целиком, как сжатый одним
/// куском.
pub(super) async fn deflate_sliced<P, F>(input: &[u8], level: u8, pause: &mut P) -> Vec<u8>
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let mut deflater = Deflater::new(level, input.len() / 2 + 1024);
    let mut meter = Meter::new(pause);
    for chunk in input.chunks(SLICE_BYTES) {
        deflater.push(chunk);
        meter.add(chunk.len()).await;
    }
    deflater.finish()
}

/// Сколько байтов — не больше — займёт сжатый текст из `plain` байтов:
/// сжатие, которому нечего сжать, пишет блоки «как есть» и прибавляет к ним
/// по 5 байтов на 64 КиБ (RFC 1951, §3.2.4) — здесь с запасом, по килобайту
/// на мегабайт.
const fn packed_bound(plain: usize) -> usize {
    plain + plain / 1024 + 1024
}

/// Сжатие DEFLATE без обёртки потоком: текст приходит кусками, а сжатое
/// копится в одном буфере (задача 122). Ёмкость буфера берётся сразу —
/// сколько скажут, — а длина растёт по куску внутри неё: буфер не
/// переезжает, растя, и копия в сотню мегабайт не лежит в памяти дважды
/// на время переезда; страницы памяти, до которых сжатое не дошло, браузер
/// не трогает.
struct Deflater {
    compressor: Box<miniz_oxide::deflate::core::CompressorOxide>,
    output: Vec<u8>,
    written: usize,
}

impl Deflater {
    /// Уровнем `level`, с ёмкостью на `capacity` байтов сжатого.
    fn new(level: u8, capacity: usize) -> Self {
        use miniz_oxide::deflate::core::{CompressorOxide, create_comp_flags_from_zip_params};
        // Окно 0 — без обёртки zlib, как у `compress_to_vec`.
        let flags = create_comp_flags_from_zip_params(i32::from(level), 0, 0);
        Self {
            compressor: Box::new(CompressorOxide::new(flags)),
            output: Vec::with_capacity(capacity),
            written: 0,
        }
    }

    /// Ещё кусок текста.
    fn push(&mut self, input: &[u8]) {
        self.feed(input, miniz_oxide::deflate::core::TDEFLFlush::None);
    }

    /// Конец текста: сжатое целиком.
    fn finish(mut self) -> Vec<u8> {
        self.feed(&[], miniz_oxide::deflate::core::TDEFLFlush::Finish);
        self.output.truncate(self.written);
        self.output
    }

    fn feed(&mut self, mut input: &[u8], flush: miniz_oxide::deflate::core::TDEFLFlush) {
        use miniz_oxide::deflate::core::{TDEFLFlush, TDEFLStatus, compress};
        loop {
            if self.output.len() - self.written < 1024 {
                // Внутри ёмкости — кусками, дальше — вдвое, как растёт `Vec`.
                let room = self.output.capacity() - self.output.len();
                let step = if room >= 1024 {
                    room.min(SLICE_BYTES)
                } else {
                    self.output.len() + 1024
                };
                self.output.resize(self.output.len() + step, 0);
            }
            let (status, used, made) = compress(
                &mut self.compressor,
                input,
                &mut self.output[self.written..],
                flush,
            );
            input = &input[used..];
            self.written += made;
            match status {
                TDEFLStatus::Done => return,
                TDEFLStatus::Okay if input.is_empty() && flush == TDEFLFlush::None => return,
                // Нужно больше места — или конец ещё не записан.
                TDEFLStatus::Okay => {}
                // С постоянными параметрами и без своего обработчика вывода
                // этого не бывает — так считает и `compress_to_vec`.
                TDEFLStatus::BadParam | TDEFLStatus::PutBufFailed => {
                    unreachable!("сжатие с постоянными параметрами не отказывает")
                }
            }
        }
    }
}

/// Записи идут в сжатие прямо из `serde_json`, без своей копии текста.
impl std::io::Write for Deflater {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.push(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Замок одного файла: из чего ключ получается из пароля и вектор шифра.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Lock {
    iterations: u32,
    salt: Vec<u8>,
    iv: Vec<u8>,
}

impl Lock {
    /// Замок, если параметры годятся: итераций от одной до предела, соль —
    /// от [`SALT_BYTES`] до 64 байтов, вектор — ровно [`IV_BYTES`].
    pub fn new(iterations: u32, salt: Vec<u8>, iv: Vec<u8>) -> Option<Self> {
        let fits = (1..=MAX_KDF_ITERATIONS).contains(&iterations)
            && (SALT_BYTES..=MAX_SALT_BYTES).contains(&salt.len())
            && iv.len() == IV_BYTES;
        fits.then_some(Self {
            iterations,
            salt,
            iv,
        })
    }

    /// Итераций PBKDF2.
    pub const fn iterations(&self) -> u32 {
        self.iterations
    }

    /// Соль PBKDF2.
    pub fn salt(&self) -> &[u8] {
        &self.salt
    }

    /// Вектор AES-GCM.
    pub fn iv(&self) -> &[u8] {
        &self.iv
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct KdfFields {
    name: String,
    iterations: u32,
    salt: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CipherFields {
    name: String,
    iv: String,
}

#[derive(Serialize)]
struct SealedOut<'a> {
    file: &'static str,
    format_version: u32,
    app_version: &'a str,
    created: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    part: Option<Part>,
    kdf: KdfFields,
    cipher: CipherFields,
    data: String,
}

/// Файл копии: шапка, замок и шифротекст.
pub fn seal(header: &Header, lock: &Lock, ciphertext: &[u8]) -> String {
    at_once(seal_sliced(header, lock, ciphertext, &mut no_pause))
}

/// [`seal`] кусками: base64 шифротекста — по мегабайту с паузой.
pub async fn seal_sliced<P, F>(
    header: &Header,
    lock: &Lock,
    ciphertext: &[u8],
    pause: &mut P,
) -> String
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let mut file = String::with_capacity(SEALED_HEAD_BYTES + ciphertext.len().div_ceil(3) * 4);
    seal_pieces(
        header,
        lock,
        ciphertext,
        &mut |piece: &str| file.push_str(piece),
        pause,
    )
    .await;
    file
}

/// Файл копии кусками (задача 122): шапка с замком до кавычки `data`, потом
/// base64 шифротекста по [`SLICE_BYTES`] с паузой, потом хвост — `piece`
/// получает их по порядку, и вместе они — тот же текст, что [`seal`]. Окно
/// кладёт куски прямо в файл браузера: файл части в сотню мегабайт целиком
/// в памяти wasm не нужен. Вернёт длину файла.
pub async fn seal_pieces<P, F>(
    header: &Header,
    lock: &Lock,
    ciphertext: &[u8],
    piece: &mut impl FnMut(&str),
    pause: &mut P,
) -> usize
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let mut head = serde_json::to_string(&SealedOut {
        file: FILE_MARK,
        format_version: header.format_version,
        app_version: &header.app_version,
        created: header.created,
        part: header.part,
        kdf: KdfFields {
            name: KDF_NAME.to_owned(),
            iterations: lock.iterations,
            salt: base64::encode(&lock.salt),
        },
        cipher: CipherFields {
            name: CIPHER_NAME.to_owned(),
            iv: base64::encode(&lock.iv),
        },
        data: String::new(),
    })
    .expect("файл копии в JSON не падает: в нём только строки и числа");
    // Данные встают в конец, между кавычками `"data":""}`, а не идут через
    // serde: тот прошёл бы по десяткам мегабайт ещё раз, ища, что
    // экранировать, а в base64 нет ни кавычек, ни обратной косой черты.
    let tail = head.split_off(head.len() - 2);
    debug_assert_eq!(tail, "\"}");
    let mut length = head.len() + tail.len();
    piece(&head);
    drop(head);
    // Куски — по три байта целиком: base64 кусков подряд — base64 целого.
    let mut meter = Meter::new(pause);
    for chunk in ciphertext.chunks(SLICE_BYTES / 3 * 3) {
        let text = base64::encode(chunk);
        length += text.len();
        piece(&text);
        meter.add(chunk.len()).await;
    }
    piece(&tail);
    length
}

/// Почему файл копии не открыт.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BackupError {
    /// Это не файл копии программы: другой файл или не JSON вовсе.
    NotBackup,
    /// Копия сделана более новой версией программы: её формат — `found`.
    /// Читать её нельзя — незнакомое старая версия выбросила бы молча
    /// (Правило 2).
    Newer { found: u32 },
    /// Файл копии наш, но испорчен: обрезан при скачивании, правлен руками.
    /// В строке — подробность для консоли разработчика.
    Damaged(String),
}

impl From<FormatError> for BackupError {
    fn from(error: FormatError) -> Self {
        match error {
            FormatError::Newer { found } => Self::Newer { found },
            FormatError::Damaged(why) => Self::Damaged(why),
        }
    }
}

fn damaged(why: impl ToString) -> BackupError {
    BackupError::Damaged(why.to_string())
}

/// Файл копии до расшифровки: шапка и замок проверены.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sealed {
    header: Header,
    lock: Lock,
    ciphertext: Vec<u8>,
}

impl Sealed {
    /// Шапка копии.
    pub const fn header(&self) -> &Header {
        &self.header
    }

    /// Замок: из чего получить ключ.
    pub const fn lock(&self) -> &Lock {
        &self.lock
    }

    /// Шифротекст вместе с меткой подлинности.
    pub fn ciphertext(&self) -> &[u8] {
        &self.ciphertext
    }
}

/// Только метка и версия: остальное разбор пропускает.
#[derive(Deserialize)]
struct Mark {
    file: String,
    format_version: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SealedIn {
    #[serde(rename = "file")]
    _file: String,
    format_version: u32,
    app_version: String,
    created: Timestamp,
    #[serde(default)]
    part: Option<Part>,
    kdf: KdfFields,
    cipher: CipherFields,
    data: String,
}

/// Открыть файл копии: проверить шапку и замок, достать шифротекст.
///
/// Сначала — чей файл и какой версии, и только потом остальные поля: копия
/// новее программы с незнакомыми полями иначе выглядела бы испорченной.
/// Свой файл программа узнаёт и обрезанным: он всегда начинается с метки.
pub fn open(text: &str) -> Result<Sealed, BackupError> {
    at_once(open_sliced(text, &mut no_pause))
}

/// [`open`] кусками: шифротекст из base64 — по мегабайту с паузой.
pub async fn open_sliced<P, F>(text: &str, pause: &mut P) -> Result<Sealed, BackupError>
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let mark = match serde_json::from_str::<Mark>(text) {
        Ok(mark) => mark,
        Err(_) if text.starts_with(MARK_PREFIX) => {
            return Err(damaged("шапка файла копии не читается"));
        }
        Err(_) => return Err(BackupError::NotBackup),
    };
    if mark.file != FILE_MARK {
        return Err(BackupError::NotBackup);
    }
    match mark.format_version {
        // Шапка, замок и список записей у версий 1–10 одинаковы: версии 2–10
        // прибавили виды записей и поля, а их разбирает `decode_record` по
        // версии файла; сжат ли текст, `read` узнаёт по ней же.
        FIRST_VERSION..=FORMAT_VERSION => {}
        found if found > FORMAT_VERSION => return Err(BackupError::Newer { found }),
        // Версий до первой нет.
        found => return Err(damaged(format!("версия формата {found}: такой не бывает"))),
    }
    let fields: SealedIn = serde_json::from_str(text).map_err(damaged)?;
    if fields.kdf.name != KDF_NAME || fields.cipher.name != CIPHER_NAME {
        return Err(damaged(format!(
            "шифр «{}» и «{}» программе незнаком",
            fields.kdf.name, fields.cipher.name
        )));
    }
    if !is_app_version(&fields.app_version) {
        return Err(damaged("версия программы в шапке — не номер версии"));
    }
    part_fits(fields.format_version, fields.part)?;
    let salt = base64::decode(&fields.kdf.salt).ok_or_else(|| damaged("соль — не base64"))?;
    let iv = base64::decode(&fields.cipher.iv).ok_or_else(|| damaged("вектор — не base64"))?;
    let lock = Lock::new(fields.kdf.iterations, salt, iv)
        .ok_or_else(|| damaged("параметры шифра за пределами допустимого"))?;
    let ciphertext = decode_sliced(&fields.data, pause)
        .await
        .ok_or_else(|| damaged("данные — не base64"))?;
    if ciphertext.len() < TAG_BYTES {
        return Err(damaged("данные короче метки подлинности"));
    }
    Ok(Sealed {
        header: Header {
            format_version: fields.format_version,
            app_version: fields.app_version,
            created: fields.created,
            part: fields.part,
        },
        lock,
        ciphertext,
    })
}

/// Байты из base64 кусками по четыре знака целиком, с паузой после
/// каждого мегабайта. Выравнивание `=` бывает только в конце всего текста,
/// а не в конце куска: иначе подправленный файл читался бы «как-нибудь»
/// (Правило 13). `None` — не base64.
async fn decode_sliced<P, F>(text: &str, pause: &mut P) -> Option<Vec<u8>>
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    if !text.len().is_multiple_of(4) || !text.is_ascii() {
        return None;
    }
    let piece = SLICE_BYTES / 4 * 4;
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let mut meter = Meter::new(pause);
    let mut rest = text;
    while !rest.is_empty() {
        let (chunk, after) = rest.split_at(rest.len().min(piece));
        if !after.is_empty() && chunk.ends_with('=') {
            return None;
        }
        bytes.extend(base64::decode(chunk)?);
        meter.add(chunk.len()).await;
        rest = after;
    }
    Some(bytes)
}

/// Часть в шапке годится: есть только с версии 27 и номером не больше
/// числа частей ([`Part::fits`]).
fn part_fits(format_version: u32, part: Option<Part>) -> Result<(), BackupError> {
    match part {
        None => Ok(()),
        Some(_) if format_version < PARTS_SINCE => Err(damaged("часть копии в шапке версии до 27")),
        Some(part) if part.fits() => Ok(()),
        Some(part) => Err(damaged(format!(
            "часть {} из {}: так не бывает",
            part.number, part.of
        ))),
    }
}

/// Начало каждого файла копии: так его пишет [`seal`].
const MARK_PREFIX: &str = r#"{"file":"kvartik-backup""#;

/// Похоже ли на номер версии программы: `0.0.8`, `1.2.0-beta.1`. Шапку
/// окно показывает человеку, и в ней не должно быть чего угодно.
pub(super) fn is_app_version(text: &str) -> bool {
    (1..=32).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlainIn<'a> {
    file: String,
    format_version: u32,
    app_version: String,
    created: Timestamp,
    #[serde(default)]
    part: Option<Part>,
    #[serde(borrow)]
    records: Vec<RecordIn<'a>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordIn<'a> {
    kind: String,
    #[serde(default)]
    base: Option<RecordId>,
    #[serde(borrow)]
    record: &'a RawValue,
}

/// Записи расшифрованной копии — каждая разобрана своим видом. `opened` —
/// то, что дала расшифровка: у версии 6 и новее — сжатый текст ([`pack`]),
/// у прежних — сам текст.
///
/// Всё или ничего: одна испорченная запись, вид, которого программа не
/// знает, или две записи с одним идентификатором — и не читается вся копия.
/// Половина копии в базе выглядела бы восстановленной, а не была бы ею.
pub fn read(kinds: &[Kind], sealed: &Sealed, opened: &[u8]) -> Result<Vec<Entry>, BackupError> {
    at_once(read_sliced(kinds, sealed, opened, &mut no_pause))
}

/// [`read`] кусками: разжатие и разбор записей — по мегабайту с паузой.
pub async fn read_sliced<P, F>(
    kinds: &[Kind],
    sealed: &Sealed,
    opened: &[u8],
    pause: &mut P,
) -> Result<Vec<Entry>, BackupError>
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    let unpacked;
    let plaintext = if sealed.header.format_version >= PACKED_SINCE {
        unpacked = unpack_sliced(opened, MAX_PLAIN_BYTES, pause).await?;
        unpacked.as_slice()
    } else {
        opened
    };
    let text = std::str::from_utf8(plaintext).map_err(damaged)?;
    let plain: PlainIn<'_> = serde_json::from_str(text).map_err(damaged)?;
    let inner = Header {
        format_version: plain.format_version,
        app_version: plain.app_version,
        created: plain.created,
        part: plain.part,
    };
    if plain.file != FILE_MARK || inner != sealed.header {
        return Err(damaged("шапка снаружи не совпадает с шапкой внутри"));
    }
    let mut seen = BTreeSet::new();
    let mut entries = Vec::with_capacity(plain.records.len());
    let mut meter = Meter::new(pause);
    for item in plain.records {
        meter.add(item.record.get().len().max(RECORD_WEIGHT)).await;
        let kind = find(kinds, &item.kind)
            .ok_or_else(|| damaged(format!("вид «{}» программе незнаком", item.kind)))?;
        let checked = (kind.check)(inner.format_version, item.record)?;
        // Дважды — в одной базе: одна запись в двух базах ИП бывает — копию
        // одного ИП слили «всё равно» в другой.
        if !seen.insert((item.base, kind.name, checked.meta.id())) {
            return Err(damaged(format!(
                "запись {} {} в копии дважды",
                kind.name,
                checked.meta.id()
            )));
        }
        entries.push(Entry {
            kind: kind.name,
            meta: checked.meta,
            record: checked.record,
            base: item.base,
        });
    }
    whole(&entries)?;
    Ok(entries)
}

/// Копия устроена как одна из двух ([`Entry::base`]): копия одного ИП — без
/// меток базы и без записей конторы, а копия всех ИП — записи конторы
/// ([`OFFICE_KINDS`]: ИП списка и ключи «Pro») без метки и все остальные
/// с меткой своего ИП из этой же копии. Иначе — порча: запись без своего ИП
/// некуда положить, а запись конторы в базе ИП — чужая.
pub(super) fn whole(entries: &[Entry]) -> Result<(), BackupError> {
    let ips: BTreeSet<RecordId> = entries
        .iter()
        .filter(|entry| entry.kind == Ip::KIND)
        .map(|entry| entry.meta.id())
        .collect();
    let office = |entry: &Entry| OFFICE_KINDS.iter().any(|kind| kind.name == entry.kind);
    let full = entries
        .iter()
        .any(|entry| office(entry) || entry.base.is_some());
    for entry in entries {
        let fits = match (office(entry), entry.base) {
            (true, base) => base.is_none(),
            (false, Some(base)) => ips.contains(&base),
            (false, None) => !full,
        };
        if !fits {
            return Err(damaged(format!(
                "запись {} {} не на своём месте в копии",
                entry.kind,
                entry.meta.id()
            )));
        }
    }
    Ok(())
}

/// Сжатый текст копии ([`pack`]), разжатый не больше чем до `limit`
/// байтов: дальше разжатие останавливается, и текст — порча.
#[cfg(test)]
fn unpack(packed: &[u8], limit: usize) -> Result<Vec<u8>, BackupError> {
    at_once(unpack_sliced(packed, limit, &mut no_pause))
}

/// Разжатие потоком, с паузой после каждого мегабайта разжатого текста
/// и с пределом: перешагнул — порча, а не гигабайты в памяти (Правило 13).
/// Лишние байты после конца сжатого потока — тоже порча: программа их не
/// пишет.
pub(super) async fn unpack_sliced<P, F>(
    packed: &[u8],
    limit: usize,
    pause: &mut P,
) -> Result<Vec<u8>, BackupError>
where
    P: FnMut() -> F,
    F: Future<Output = ()>,
{
    use miniz_oxide::inflate::stream::{InflateState, inflate};
    use miniz_oxide::{DataFormat, MZFlush, MZStatus};
    let mut state = InflateState::new_boxed(DataFormat::Raw);
    let mut output = Vec::new();
    let mut window = vec![0; 1 << 16];
    let mut input = packed;
    let mut meter = Meter::new(pause);
    loop {
        let result = inflate(&mut state, input, &mut window, MZFlush::None);
        input = &input[result.bytes_consumed..];
        if output.len() + result.bytes_written > limit {
            return Err(damaged("сжатый текст больше предела"));
        }
        output.extend_from_slice(&window[..result.bytes_written]);
        match result.status {
            Ok(MZStatus::StreamEnd) => break,
            Ok(MZStatus::Ok) => {}
            Ok(MZStatus::NeedDict) | Err(_) => {
                return Err(damaged(format!(
                    "сжатый текст не разжимается: {:?}",
                    result.status
                )));
            }
        }
        meter.add(result.bytes_written).await;
    }
    if !input.is_empty() {
        return Err(damaged("после сжатого текста — лишние байты"));
    }
    Ok(output)
}

/// Что слияние копии с базой запишет.
#[derive(Debug)]
pub struct Merge<'a> {
    /// Записи копии как есть — или слитые по полям с записями базы
    /// (`format::fields`): таких копия не несёт, они новые.
    writes: Vec<Cow<'a, Entry>>,
    added: usize,
    updated: usize,
    unchanged: usize,
}

impl Merge<'_> {
    /// Записи, которые лягут в базу.
    pub fn writes(&self) -> impl Iterator<Item = &Entry> {
        self.writes.iter().map(|entry| &**entry)
    }

    /// Сколько записей копии в базе не было.
    pub const fn added(&self) -> usize {
        self.added
    }

    /// Сколько записей копия заменит: в копии они изменены позже, чем
    /// в базе, или в базе не читаются.
    pub const fn updated(&self) -> usize {
        self.updated
    }

    /// Сколько записей копии в базе уже есть такими же или изменены позже.
    pub const fn unchanged(&self) -> usize {
        self.unchanged
    }

    /// Запись, которую слияние всё же меняет после основного прохода
    /// (перенос акта, уборка файла из записи книги), — одна «заменённая».
    /// `counted` — запись копии, уже посчитанная «без изменений»: она не
    /// считается дважды, и итог восстановления не говорит «уже было здесь»
    /// о том, что легло (ревью refuter 0.0.294).
    fn recount(&mut self, counted: bool) {
        if counted {
            self.unchanged = self.unchanged.saturating_sub(1);
        }
        self.updated += 1;
    }
}

/// Что принесла копия: все записи базы того устройства или только часть.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    /// Все записи: копия файлом без частей, код передачи «Все записи»
    /// (не встречный). Записи, которой в копии нет, не было на том
    /// устройстве, когда копию делали (старая копия — не нынешнее
    /// устройство: второй проход ревью reviewer-data 0.0.286).
    Whole,
    /// Часть: код с изменениями с дня, код файлов, часть копии частями.
    /// Записи, которой в копии нет, на том устройстве может и быть.
    Part,
}

/// Слить записи копии с тем, что в базе.
///
/// Из двух записей с одним видом и идентификатором каждое поле берётся
/// с той стороны, где его правили позже (`format::fields`, задача 116); при
/// равенстве — у той, что в базе. У записей без моментов полей все поля
/// правлены в момент изменения записи, и остаётся целиком изменённая позже
/// (`RecordMeta::modified`), как до 0.0.171; так же — у файлов книги
/// и логотипов (`fields::WHOLE`) и когда слитую запись её вид не читает.
/// Выпущенный документ остаётся и против черновика, изменённого позже,
/// а два разных выпуска одного черновика остаются оба: второй ложится
/// развилкой (`issues`, задача 174), и акты, пришедшие только с его
/// стороны, — по нему (`rebase_acts`; со стороны базы — только у копии
/// всех записей, `scope`). Оплаты счёта и файлы записи книги —
/// объединением (`lists`, задача 174). Нечитаемую запись базы копия чинит: «восстановите из резервной копии» —
/// ровно то, что окно советует при `StoreError::Damaged`. Запись базы новее
/// программы — отказ целиком: её переписала бы старая версия (Правило 2).
pub fn merge<'a, 'b>(
    kinds: &[Kind],
    incoming: &'a [Entry],
    existing: impl IntoIterator<Item = Raw<'b>>,
    scope: Scope,
) -> Result<Merge<'a>, FormatError> {
    // Вставкой, а не `collect`: `collect` в `BTreeMap` сначала сортирует,
    // и сортировка прибавляла wasm 4 КБ кода (замер задачи 7), а база и так
    // отдаёт записи по порядку ключей.
    let mut by_key = BTreeMap::new();
    for raw in existing {
        by_key.insert((raw.kind, raw.id), raw);
    }
    let existing = by_key;
    let mut merge = Merge {
        writes: Vec::new(),
        added: 0,
        updated: 0,
        unchanged: 0,
    };
    // Начало строки базы у записи текущей версии: `{"format_version":10,"record":`.
    let empty = wrap("");
    let prefix = &empty[..empty.len() - 1];
    // Файлы книги копии — по идентификатору: убран ли файл, говорит его
    // запись (`lists`), а не список операции.
    let incoming_files: BTreeMap<RecordId, &RecordMeta> = incoming
        .iter()
        .filter(|entry| entry.kind == Attachment::KIND)
        .map(|entry| (entry.meta.id(), &entry.meta))
        .collect();
    let files = KnownFiles {
        incoming: &incoming_files,
        existing: &existing,
    };
    // Вторые выпуски — после всех записей копии: развилка может лечь поверх
    // развилки, которую копия принесла сама или которая уже в базе.
    let mut forks: Vec<Entry> = Vec::new();
    let mut twins: Vec<Twin> = Vec::new();
    for entry in incoming {
        let id = entry.meta.id().to_string();
        let Some(&raw) = existing.get(&(entry.kind, id.as_str())) else {
            merge.added += 1;
            merge.writes.push(Cow::Borrowed(entry));
            continue;
        };
        // Слово в слово та же запись — без изменений, без разбора: разбор
        // идёт внутри транзакции записи, а там паузы быть не может
        // (Правило 6), и копия поверх той же базы разбирала бы все её
        // файлы одним куском.
        let same = raw
            .text
            .and_then(|text| text.strip_prefix(prefix))
            .and_then(|text| text.strip_suffix('}'))
            == Some(entry.record.get());
        if same {
            merge.unchanged += 1;
            continue;
        }
        let chosen = match read_stored(kinds, raw) {
            Ok(stored) => match issues(entry, &stored) {
                Issues::Incoming => Some(Cow::Borrowed(entry)),
                Issues::Stored => None,
                Issues::Twins {
                    incoming_stays,
                    fork,
                } => {
                    twins.push(Twin {
                        draft: entry.meta.id(),
                        fork: fork.meta.id(),
                        theirs_forked: !incoming_stays,
                    });
                    forks.push(fork);
                    if !incoming_stays {
                        // Пришедший выпуск ложится развилкой, и его посчитает
                        // `lay_fork`, — а не ещё и «без изменений» (ревью
                        // refuter 0.0.294: с 0.0.285 он считался дважды).
                        continue;
                    }
                    Some(Cow::Borrowed(entry))
                }
                Issues::Fields => chosen(kinds, &stored, entry, &files),
            },
            Err(FormatError::Newer { found }) => return Err(FormatError::Newer { found }),
            Err(FormatError::Damaged(_)) => Some(Cow::Borrowed(entry)),
        };
        match chosen {
            Some(write) => {
                merge.updated += 1;
                merge.writes.push(write);
            }
            None => merge.unchanged += 1,
        }
    }
    for fork in forks {
        lay_fork(kinds, fork, &existing, &files, &mut merge)?;
    }
    rebase_acts(kinds, incoming, &existing, &twins, scope, &mut merge)?;
    place_acts(kinds, incoming, &existing, &twins, &mut merge)?;
    // Убранный файл — и из списка своей записи книги (задача 174): код файлов
    // несёт метку удаления файла без записи книги, а код изменений — запись
    // без файлов, и объединение списков, легшее раньше, оставило бы убранный
    // файл в записи у одного устройства. Копия несёт и то, и другое, и здесь
    // ей делать нечего.
    let mut operations: Option<BTreeSet<RecordId>> = None;
    for entry in incoming
        .iter()
        .filter(|entry| entry.kind == Attachment::KIND && entry.meta.is_deleted())
    {
        if let Some(owner) = owner_of(entry) {
            let operations = operations.get_or_insert_with(|| {
                incoming
                    .iter()
                    .filter(|entry| entry.kind == Operation::KIND)
                    .map(|entry| entry.meta.id())
                    .collect()
            });
            let counted = operations.contains(&owner);
            drop_file(kinds, owner, counted, entry, &existing, &files, &mut merge);
        }
    }
    Ok(merge)
}

/// Запись книги, к которой приложен файл `entry`, — строкой из начала
/// записи, без разбора её байтов: убранных файлов в копии бывают сотни, по
/// мегабайту base64, а слияние идёт внутри транзакции записи, где паузы быть
/// не может (Правило 6). Канонический текст записи файла — `meta`, потом
/// `owner` (порядок полей типа, `kind.canon`).
fn owner_of(entry: &Entry) -> Option<RecordId> {
    const FIELD: &str = r#","owner":""#;
    let text = entry.record();
    let start = text.find(FIELD)? + FIELD.len();
    RecordId::parse(text.get(start..start + 36)?)
}

/// Файл `file` — из списка записи книги `owner` в слиянии `merge`: из уже
/// записанной слиянием или из базы. Моменты записи не трогаются — так её
/// записало то устройство, где файл убрали. Нет записи, она не читается или
/// файла в ней нет — ничего. `counted` — запись книги пришла и копией.
fn drop_file(
    kinds: &[Kind],
    owner: RecordId,
    counted: bool,
    entry: &Entry,
    existing: &BTreeMap<(&str, &str), Raw<'_>>,
    files: &KnownFiles<'_, '_>,
    merge: &mut Merge<'_>,
) {
    let (file, base) = (entry.meta.id(), entry.base);
    let written = merge
        .writes
        .iter()
        .position(|write| write.kind == Operation::KIND && write.meta.id() == owner);
    let text = owner.to_string();
    let current = match written {
        Some(at) => Some(merge.writes[at].clone().into_owned()),
        None => existing
            .get(&(Operation::KIND, text.as_str()))
            .and_then(|&raw| read_stored(kinds, raw).ok()),
    };
    // Обычно файла в списке уже нет — убравшее устройство убрало и его: тогда
    // и метку записи файла в базе читать незачем.
    let Some(pruned) = current
        .as_ref()
        .and_then(|current| decode_record::<Operation>(FORMAT_VERSION, current.record()).ok())
        .and_then(|operation| operation.without_file(file))
        .filter(|_| files.removed(file) == Some(true))
        .and_then(|pruned| Entry::of(&pruned, base).ok())
    else {
        return;
    };
    match written {
        Some(at) => merge.writes[at] = Cow::Owned(pruned),
        None => {
            merge.recount(counted);
            merge.writes.push(Cow::Owned(pruned));
        }
    }
}

/// Что записать вместо записи базы `stored` с пришедшей `incoming` того же
/// идентификатора, решая по полям, а не вышло — по моментам записей целиком;
/// `None` — в базе уже то, что нужно.
fn chosen<'a>(
    kinds: &[Kind],
    stored: &Entry,
    incoming: &'a Entry,
    files: &KnownFiles<'_, '_>,
) -> Option<Cow<'a, Entry>> {
    by_fields(kinds, stored, incoming, files).unwrap_or_else(|| {
        (incoming.meta.modified() > stored.meta.modified()).then_some(Cow::Borrowed(incoming))
    })
}

/// Развилку `fork` — в слияние, тем же путём, что запись копии: поверх того,
/// что под её идентификатором уже записало слияние или лежит в базе
/// (задача 174). Она бывает и там, и там: каждое устройство делает ту же
/// развилку само, а копия приносит сделанную другим.
fn lay_fork(
    kinds: &[Kind],
    fork: Entry,
    existing: &BTreeMap<(&str, &str), Raw<'_>>,
    files: &KnownFiles<'_, '_>,
    merge: &mut Merge<'_>,
) -> Result<(), FormatError> {
    let id = fork.meta.id();
    let written = merge
        .writes
        .iter()
        .position(|write| write.kind == fork.kind && write.meta.id() == id);
    if let Some(at) = written {
        let stored = merge.writes[at].clone().into_owned();
        if let Some(write) = chosen(kinds, &stored, &fork, files) {
            merge.writes[at] = Cow::Owned(write.into_owned());
        }
        return Ok(());
    }
    let text = id.to_string();
    let Some(&raw) = existing.get(&(fork.kind, text.as_str())) else {
        merge.added += 1;
        merge.writes.push(Cow::Owned(fork));
        return Ok(());
    };
    let write = match read_stored(kinds, raw) {
        Ok(stored) => chosen(kinds, &stored, &fork, files).map(Cow::into_owned),
        Err(FormatError::Newer { found }) => return Err(FormatError::Newer { found }),
        Err(FormatError::Damaged(_)) => Some(fork),
    };
    match write {
        Some(write) => {
            merge.updated += 1;
            merge.writes.push(Cow::Owned(write));
        }
        None => merge.unchanged += 1,
    }
    Ok(())
}

/// Два выпуска одного черновика, слитые развилкой ([`issues`]).
struct Twin {
    /// Черновик: под его идентификатором остался другой выпуск.
    draft: RecordId,
    /// Развилка — идентификатор выпуска, лёгшего вторым документом.
    fork: RecordId,
    /// Развилкой лёг выпуск копии, а не базы.
    theirs_forked: bool,
}

/// Акты по черновику, выпущенному дважды, — по развилке, когда они пришли
/// только со стороны выпуска, лёгшего ею (решение человека 2026-12-15 к
/// задаче 174): там их обычно и сделали, по нему, а под идентификатором
/// черновика теперь другой выпуск, и доход по актам и счетам считался бы
/// неверно.
/// Сторона копии — акт копии, которого в базе нет; сторона базы — акт базы,
/// которого нет в копии, и только у копии всех записей ([`Scope::Whole`]):
/// код с изменениями с дня мог не нести акт, который пришёл в базу с того
/// же устройства раньше, — по какому выпуску сделан такой, не узнать. Акт,
/// который есть с обеих сторон, не трогается: его называет карточка акта
/// (`Key::DocBasisTwice`). Перенос делает каждое устройство само, той же
/// записью байт в байт ([`Document::rebased`]), а пришедший перенесённым
/// перебивает прежний по моменту поля `data.basis` (`fields::stamp`,
/// `fields::APART`). Наверняка «по присутствию» происхождения не узнать:
/// акт, пересланный третьим устройством кодом «с дня» без счёта, или
/// старая копия без акта дают ложный перенос — поэтому карточка говорит
/// осторожно (`Key::DocBasisFork`; ревью reviewer-data 0.0.286). Акт,
/// который помнит свой выпуск (`basis_issue`, с 0.0.294), этим правилом не
/// трогается — его относит [`place_acts`] точно.
fn rebase_acts(
    kinds: &[Kind],
    incoming: &[Entry],
    existing: &BTreeMap<(&str, &str), Raw<'_>>,
    twins: &[Twin],
    scope: Scope,
    merge: &mut Merge<'_>,
) -> Result<(), FormatError> {
    if twins.is_empty() {
        return Ok(());
    }
    let incoming_documents: BTreeSet<RecordId> = incoming
        .iter()
        .filter(|entry| entry.kind == Document::KIND)
        .map(|entry| entry.meta.id())
        .collect();
    for twin in twins {
        // Строкой, а не разбором: документов в базе бывают тысячи, а слияние
        // идёт внутри транзакции записи, где паузы быть не может (Правило 6).
        let marker = format!(r#""basis":"{}""#, twin.draft);
        if twin.theirs_forked {
            for entry in incoming.iter().filter(|entry| {
                entry.kind == Document::KIND
                    && entry.record().contains(&marker)
                    && !entry.record().contains(PRINTED)
            }) {
                let id = entry.meta.id().to_string();
                if existing.contains_key(&(Document::KIND, id.as_str())) {
                    continue;
                }
                let Some(rebased) = rebased_act(kinds, entry, twin) else {
                    continue;
                };
                match merge.writes.iter().position(|write| {
                    write.kind == Document::KIND && write.meta.id() == entry.meta.id()
                }) {
                    Some(at) => merge.writes[at] = Cow::Owned(rebased),
                    None => {
                        merge.added += 1;
                        merge.writes.push(Cow::Owned(rebased));
                    }
                }
            }
        } else if scope == Scope::Whole {
            for raw in existing.values().filter(|raw| {
                raw.kind == Document::KIND
                    && raw
                        .text
                        .is_some_and(|text| text.contains(&marker) && !text.contains(PRINTED))
            }) {
                if RecordId::parse(raw.id).is_some_and(|id| incoming_documents.contains(&id)) {
                    continue;
                }
                let stored = match read_stored(kinds, *raw) {
                    Ok(stored) => stored,
                    Err(FormatError::Newer { found }) => return Err(FormatError::Newer { found }),
                    Err(FormatError::Damaged(_)) => continue,
                };
                if let Some(rebased) = rebased_act(kinds, &stored, twin) {
                    merge.updated += 1;
                    merge.writes.push(Cow::Owned(rebased));
                }
            }
        }
    }
    Ok(())
}

/// Ключ выпуска основания в данных акта (задача 177): по нему акты
/// с записанным выпуском узнаются строкой, без разбора (`rebase_acts`,
/// [`place_acts`]).
const PRINTED: &str = r#""basis_issue":""#;

/// Ключ развилки в записи документа (задача 174): по нему развилка,
/// пришедшая готовой записью, узнаётся строкой ([`place_acts`]).
const FORKED: &str = r#""twin":""#;

/// Акты, которые помнят свой выпуск (`DocumentData::basis_issue`, задача
/// 177, решение человека 2026-12-15), — к нему: у акта с основанием `B`
/// и отпечатком `p` выпуск — развилка `Document::twin_id(B, p)`, когда она
/// есть в базе или легла этим слиянием (её идентификатор выведен из тех же
/// `B` и `p`, и каждое устройство придёт к ней само); нет её — под `B`
/// тот самый выпуск или другой сюда ещё не пришёл, и акт остаётся. Ни
/// присутствие, ни охват копии или кода тут не нужны: какой выпуск, записано
/// в самом акте.
///
/// Смотрит каждый акт с отпечатком, который может стоять не на месте после
/// этого слияния: слитые им — и развилки актов, уложенные `lay_fork`, — акты
/// копии, в том числе пришедшие без своего счёта к развилке, лёгшей раньше,
/// и акты базы по черновикам, у которых развилка появилась сейчас: сделанная
/// этим слиянием (`twins`) или пришедшая готовой записью (код «с дня» от
/// устройства, которое сделало её само). Остальные акты базы отнесены, когда
/// ложилась их развилка, а новый акт к развилке, которая уже здесь, относит
/// выпуск (`Document::issue`; ревью reviewer-data 0.0.294). Перенос — тот же,
/// что у прежнего правила ([`Document::rebased`], `rebased_act`): каждое
/// устройство делает ту же запись байт в байт; отпечаток акта с выпуском
/// основания не берёт (`Document::issue_print`), и перенос не делает из акта
/// второй выпуск.
fn place_acts(
    kinds: &[Kind],
    incoming: &[Entry],
    existing: &BTreeMap<(&str, &str), Raw<'_>>,
    twins: &[Twin],
    merge: &mut Merge<'_>,
) -> Result<(), FormatError> {
    let in_writes = |merge: &Merge<'_>, id: RecordId| {
        merge
            .writes
            .iter()
            .position(|write| write.kind == Document::KIND && write.meta.id() == id)
    };
    let documents_in = |entries: &[Entry]| -> BTreeSet<RecordId> {
        entries
            .iter()
            .filter(|entry| entry.kind == Document::KIND)
            .map(|entry| entry.meta.id())
            .collect()
    };
    // Записи, которые слияние уже посчитало: пришедшие — кроме выпусков,
    // лёгших развилкой (их считает `lay_fork` под идентификатором развилки), —
    // и развилки. Такая, если её нет среди записей слияния, посчитана «без
    // изменений».
    let mut counted = documents_in(incoming);
    for twin in twins.iter().filter(|twin| twin.theirs_forked) {
        counted.remove(&twin.draft);
    }
    counted.extend(twins.iter().map(|twin| twin.fork));
    // Черновики, у которых этим слиянием есть развилка.
    let mut drafts: BTreeSet<RecordId> = twins.iter().map(|twin| twin.draft).collect();
    for entry in incoming
        .iter()
        .filter(|entry| entry.kind == Document::KIND && entry.record().contains(FORKED))
    {
        if let Some(draft) = decode_record::<Document>(FORMAT_VERSION, entry.record())
            .ok()
            .and_then(|document| document.twin())
        {
            drafts.insert(draft);
        }
    }
    // Нынешний вид каждого акта: слитый этим слиянием, иначе из базы, иначе
    // пришедший.
    let mut acts: Vec<Entry> = Vec::new();
    let mut seen: BTreeSet<RecordId> = BTreeSet::new();
    for write in merge
        .writes
        .iter()
        .filter(|write| write.kind == Document::KIND && write.record().contains(PRINTED))
    {
        if seen.insert(write.meta.id()) {
            acts.push(write.clone().into_owned());
        }
    }
    for entry in incoming
        .iter()
        .filter(|entry| entry.kind == Document::KIND && entry.record().contains(PRINTED))
    {
        let id = entry.meta.id();
        if !seen.insert(id) {
            continue;
        }
        let text = id.to_string();
        match existing.get(&(Document::KIND, text.as_str())) {
            Some(&raw) => match read_stored(kinds, raw) {
                Ok(stored) => acts.push(stored),
                Err(FormatError::Newer { found }) => return Err(FormatError::Newer { found }),
                Err(FormatError::Damaged(_)) => {}
            },
            None => acts.push(entry.clone()),
        }
    }
    for draft in &drafts {
        // Строкой, а не разбором, как у `rebase_acts`.
        let marker = format!(r#""basis":"{draft}""#);
        for raw in existing.values().filter(|raw| {
            raw.kind == Document::KIND
                && raw
                    .text
                    .is_some_and(|text| text.contains(&marker) && text.contains(PRINTED))
        }) {
            let Some(id) = RecordId::parse(raw.id) else {
                continue;
            };
            if !seen.insert(id) {
                continue;
            }
            match read_stored(kinds, *raw) {
                Ok(stored) => acts.push(stored),
                Err(FormatError::Newer { found }) => return Err(FormatError::Newer { found }),
                Err(FormatError::Damaged(_)) => {}
            }
        }
    }
    for act in acts {
        let Ok(document) = decode_record::<Document>(FORMAT_VERSION, act.record()) else {
            continue;
        };
        let data = document.data();
        let (DocKind::Act, Some(basis), Some(print)) = (data.kind, data.basis, data.basis_issue)
        else {
            continue;
        };
        let fork = Document::twin_id(basis, &print.0);
        let fork_text = fork.to_string();
        let present = in_writes(merge, fork).is_some()
            || existing.contains_key(&(Document::KIND, fork_text.as_str()));
        if !present {
            continue;
        }
        let twin = Twin {
            draft: basis,
            fork,
            theirs_forked: false,
        };
        let Some(rebased) = rebased_act(kinds, &act, &twin) else {
            continue;
        };
        let id = act.meta.id();
        match in_writes(merge, id) {
            Some(at) => merge.writes[at] = Cow::Owned(rebased),
            None => {
                merge.recount(counted.contains(&id));
                merge.writes.push(Cow::Owned(rebased));
            }
        }
    }
    Ok(())
}

/// Акт `entry` — по развилке `twin` ([`Document::rebased`]), с моментом поля
/// `data.basis` в момент переноса (`fields::stamp`), как его записала бы
/// правка команды. `None` — это не акт по черновику `twin` или он не разбирается.
fn rebased_act(kinds: &[Kind], entry: &Entry, twin: &Twin) -> Option<Entry> {
    let act = decode_record::<Document>(FORMAT_VERSION, entry.record())
        .ok()?
        .rebased(twin.draft, twin.fork)?;
    let after = Entry::of(&act, entry.base).ok()?;
    let Some(stamped) = fields::stamp(Document::KIND, &entry.stored(), &after.stored()) else {
        return Some(after);
    };
    let id = act.id().to_string();
    let raw = Raw {
        kind: Document::KIND,
        id: &id,
        text: Some(&stamped),
    };
    read_stored(kinds, raw).ok().map(|read| Entry {
        base: entry.base,
        ..read
    })
}

/// Файлы книги, известные слиянию: записи копии и записи базы, — чтобы
/// узнать, убран ли файл, не разбирая его байтов (`lists`).
struct KnownFiles<'m, 'b> {
    incoming: &'m BTreeMap<RecordId, &'m RecordMeta>,
    existing: &'m BTreeMap<(&'b str, &'b str), Raw<'b>>,
}

impl KnownFiles<'_, '_> {
    /// Убран ли файл `id` после слияния: у той записи, что изменена позже
    /// (у файлов слияние — целиком, `fields::WHOLE`); при равных моментах —
    /// убран, если убран хоть где-то. `None` — записи файла нет ни в копии,
    /// ни в базе (код изменений файлов не несёт — их несёт код файлов) или
    /// она не читается: такой файл из списка не уходит.
    fn removed(&self, id: RecordId) -> Option<bool> {
        let text = id.to_string();
        let stored = self
            .existing
            .get(&(Attachment::KIND, text.as_str()))
            .and_then(|raw| raw.text)
            .and_then(|text| super::sync::peek(text).ok().flatten());
        let incoming = self.incoming.get(&id).copied();
        match (incoming, stored.as_ref()) {
            (Some(theirs), Some(ours)) => Some(match theirs.modified().cmp(&ours.modified()) {
                std::cmp::Ordering::Greater => theirs.is_deleted(),
                std::cmp::Ordering::Less => ours.is_deleted(),
                std::cmp::Ordering::Equal => theirs.is_deleted() || ours.is_deleted(),
            }),
            (Some(only), None) | (None, Some(only)) => Some(only.is_deleted()),
            (None, None) => None,
        }
    }
}

/// Запись копии `incoming`, слитая по полям с записью базы `stored`
/// (`format::fields`): `Some(None)` — в базе уже то же, `Some(Some(…))` —
/// что записать: запись копии как есть или слитую; `None` — по полям не
/// слить, и решают моменты записей целиком (шапка `fields`, «Чего слияние по
/// полям не делает»).
fn by_fields<'a>(
    kinds: &[Kind],
    stored: &Entry,
    incoming: &'a Entry,
    files: &KnownFiles<'_, '_>,
) -> Option<Option<Cow<'a, Entry>>> {
    if fields::WHOLE.contains(&incoming.kind) {
        return None;
    }
    let kind = find(kinds, incoming.kind)?;
    let (_, mut text) = fields::merge(
        incoming.kind,
        stored.record(),
        &stored.meta,
        incoming.record(),
        &incoming.meta,
    )?;
    if let Some((unit, united)) = lists(stored, incoming, files) {
        text = fields::replace(incoming.kind, &text, unit, &united)?;
    }
    let merged = (kind.canon)(&text).ok()?;
    Some(if merged.record.get() == stored.record() {
        None
    } else if merged.record.get() == incoming.record() {
        Some(Cow::Borrowed(incoming))
    } else {
        Some(Cow::Owned(Entry {
            kind: kind.name,
            meta: merged.meta,
            record: merged.record,
            base: incoming.base,
        }))
    })
}

/// Как слить документ копии с тем же документом базы ([`issues`]).
enum Issues {
    /// По полям — или по моментам записей целиком, как любую запись.
    Fields,
    /// Остаётся запись копии целиком.
    Incoming,
    /// Остаётся запись базы.
    Stored,
    /// Два разных выпуска одного черновика: под его идентификатором
    /// остаётся один (`incoming_stays` — выпуск копии), а другой ложится
    /// развилкой `fork` (задача 174).
    Twins { incoming_stays: bool, fork: Entry },
}

/// Выпущенный документ против того же документа черновиком (задача 41) —
/// остаётся выпущенный: черновик, ушедший копией на устройство, которое
/// выпускает, и выпущенный там, на прежнем устройстве правят или удаляют
/// дальше, и его поздний момент вернул бы выпущенный счёт в черновики — без
/// номера, копии реквизитов и дохода, а номер выдался бы снова (ревью задачи
/// 41). Правки черновика после выпуска тогда пропадают: выпущенный не
/// правится (Правило 2). Один и тот же выпуск с правками после него — по
/// полям ([`Issues::Fields`]): один отпечаток выпуска
/// (`Document::issue_print`).
///
/// Два разных выпуска одного черновика — на двух устройствах, где выпуск не
/// выключили, — остаются оба (задача 174; до неё оставался поздний, и
/// выпущенный документ другого устройства пропадал молча, хотя его PDF уже
/// мог уйти клиенту). Под идентификатором черновика — выпуск с меньшим
/// отпечатком, а не поздний: по самой записи, одинаково на любом устройстве
/// и при любом числе устройств (решение человека 2026-12-14 — «по самой
/// записи», а не «каждому своё»; поздний момент у третьего устройства мог бы
/// вернуть под идентификатор выпуск, уже лёгший развилкой, — и он стал бы
/// двумя). Другой — развилкой (`Document::forked`): номер и реквизиты те
/// же, идентификатор выведен из черновика и отпечатка, и второе устройство
/// делает ту же развилку само.
fn issues(incoming: &Entry, stored: &Entry) -> Issues {
    if incoming.kind != Document::KIND {
        return Issues::Fields;
    }
    let read = |entry: &Entry| decode_record::<Document>(FORMAT_VERSION, entry.record.get()).ok();
    let (Some(theirs), Some(ours)) = (read(incoming), read(stored)) else {
        return Issues::Fields;
    };
    match (theirs.issue_print(), ours.issue_print()) {
        (Some(_), None) => Issues::Incoming,
        (None, Some(_)) => Issues::Stored,
        // Акт, перенесённый на развилку (`rebase_acts`), против себя же до
        // переноса — тот же выпуск: по полям.
        (Some(theirs_print), Some(ours_print))
            if theirs_print != ours_print && !theirs.differs_only_in_basis(&ours) =>
        {
            let incoming_stays = theirs_print < ours_print;
            let loser = if incoming_stays { &ours } else { &theirs };
            match loser
                .forked(ours.id())
                .and_then(|fork| Entry::of(&fork, incoming.base).ok())
            {
                Some(fork) => Issues::Twins {
                    incoming_stays,
                    fork,
                },
                // Развилка не записалась бы — как до задачи 174, поздний.
                None if incoming.meta.modified() > stored.meta.modified() => Issues::Incoming,
                None => Issues::Stored,
            }
        }
        (Some(_), Some(_)) | (None, None) => Issues::Fields,
    }
}

/// Списки записи, которые слияние объединяет, а не берёт одной стороной
/// (задача 174): оплаты счёта (`Document::unite_payments`) и файлы записи
/// книги (`OperationData::unite_files`). Две оплаты одного счёта и два файла
/// одного расхода, внесённые на двух устройствах между обменами, иначе
/// оставляли бы одну — позднюю. `Some((поле, текст))` — что лечь в поле;
/// `None` — у этого вида списков нет или они одинаковы.
fn lists(
    stored: &Entry,
    incoming: &Entry,
    files: &KnownFiles<'_, '_>,
) -> Option<(&'static str, String)> {
    let at = |entry: &Entry, unit: &str| {
        fields::Moments::of(&entry.meta)
            .map_or(entry.meta.modified(), |moments| moments.changed(unit))
    };
    if incoming.kind == Document::KIND {
        let read =
            |entry: &Entry| decode_record::<Document>(FORMAT_VERSION, entry.record.get()).ok();
        let (ours, theirs) = (read(stored)?, read(incoming)?);
        if ours.received() == theirs.received() {
            return None;
        }
        let united = Document::unite_payments(
            ours.received(),
            at(stored, PAYMENTS),
            theirs.received(),
            at(incoming, PAYMENTS),
        );
        return Some((PAYMENTS, serde_json::to_string(&united).ok()?));
    }
    if incoming.kind == Operation::KIND {
        let read =
            |entry: &Entry| decode_record::<Operation>(FORMAT_VERSION, entry.record.get()).ok();
        let (ours, theirs) = (read(stored)?, read(incoming)?);
        let (ours, theirs) = (&ours.data().attachments, &theirs.data().attachments);
        if ours == theirs {
            return None;
        }
        let united = OperationData::unite_files(ours, theirs, |id| files.removed(id));
        return Some((ATTACHMENTS, serde_json::to_string(&united).ok()?));
    }
    None
}

/// Поле оплат документа — для слияния списков ([`lists`]).
const PAYMENTS: &str = "payments";

/// Поле файлов записи книги.
const ATTACHMENTS: &str = "data.attachments";

/// Сколько записей вида `kind` станет в базе после слияния `merge` с её
/// записями `existing` — и удалённых, и нечитаемых: для пределов накопителей,
/// которые копия могла бы переполнить (`license::MAX_KEYS`, Правило 1).
pub fn count_after<'b>(
    kind: &str,
    existing: impl IntoIterator<Item = Raw<'b>>,
    merge: &Merge<'_>,
) -> usize {
    let ids: BTreeSet<&str> = existing
        .into_iter()
        .filter(|raw| raw.kind == kind)
        .map(|raw| raw.id)
        .collect();
    let added = merge
        .writes()
        .filter(|entry| entry.kind == kind && !ids.contains(entry.meta.id().to_string().as_str()))
        .count();
    ids.len() + added
}

/// Насколько правка в копии может быть позже «сейчас» этого устройства,
/// прежде чем окно скажет о часах (задача 41). Копию делают раньше, чем
/// открывают, и правок позже «сейчас» в ней не бывает, когда часы двух
/// устройств сходятся; часы, сверенные по сети, расходятся на секунды,
/// а поставленные вручную — на минуты, и их окно не тревожит.
pub const CLOCK_SLACK_MILLIS: i64 = 10 * 60 * 1000;

/// Есть ли в копии правки позже `now` больше чем на [`CLOCK_SLACK_MILLIS`]:
/// часы одного из устройств идут неверно (задача 41; CLAUDE.md, Правило 6,
/// «Часы устройства могут врать»). Слиянию это не мешает, но из двух правок
/// одной записи остаётся изменённая позже по часам её устройства
/// ([`merge`]), и правка с часов, которые спешат, перебьёт сделанную после
/// неё на другом устройстве, — поэтому окно говорит это словами.
pub fn ahead(incoming: &[Entry], now: Timestamp) -> bool {
    let limit = now.unix_millis().saturating_add(CLOCK_SLACK_MILLIS);
    incoming
        .iter()
        .any(|entry| entry.meta.modified().unix_millis() > limit)
}

/// Сколько весят в копии файлы книги (задача 64): байты всех вложений
/// (`model::attachment`) и среди них — убранных из записей. Убранный файл
/// помечен удалённым, а не стёрт (CLAUDE.md, «Записи не стираются»), и копия
/// несёт его тоже: убрать файл из записи её не уменьшит. Больше всего места
/// в копии — у них, и предел файла копии ([`MAX_FILE_BYTES`]) ближе всего
/// тому, у кого их много.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Files {
    /// Байты всех файлов книги.
    pub bytes: u64,
    /// Из них — убранных из записей.
    pub removed: u64,
}

impl Files {
    /// Вместе с файлами `other` — копия всех ИП считает их по базе
    /// (задача 122).
    pub const fn plus(self, other: Self) -> Self {
        Self {
            bytes: self.bytes.saturating_add(other.bytes),
            removed: self.removed.saturating_add(other.removed),
        }
    }
}

/// Файлы книги в записях копии ([`Files`]). Байты — по длине base64 в записи,
/// без разбора самих файлов: они уже проверены при сборке
/// (`model::attachment::FileBytes`), а разбирать десятки мегабайт ради
/// числа незачем (Правило 1).
pub fn files(entries: &[Entry]) -> Files {
    /// Из записи вложения — только base64 файла, без копии.
    #[derive(Deserialize)]
    struct Only<'a> {
        #[serde(borrow)]
        file: std::borrow::Cow<'a, str>,
    }
    let mut files = Files::default();
    for entry in entries
        .iter()
        .filter(|entry| entry.kind == Attachment::KIND)
    {
        let Ok(Only { file }) = serde_json::from_str::<Only<'_>>(entry.record.get()) else {
            continue;
        };
        let bytes = base64_bytes(&file);
        files.bytes = files.bytes.saturating_add(bytes);
        if entry.meta.is_deleted() {
            files.removed = files.removed.saturating_add(bytes);
        }
    }
    files
}

/// Сколько байтов в base64 `text` с дополнением `=` (RFC 4648, §4): из
/// четырёх знаков — три байта, без знаков дополнения.
fn base64_bytes(text: &str) -> u64 {
    let padding = text
        .bytes()
        .rev()
        .take(2)
        .take_while(|&byte| byte == b'=')
        .count();
    ((text.len() / 4 * 3).saturating_sub(padding)) as u64
}

/// Чей ИП в копии или в базе — чтобы показать человеку, что с чем он
/// сливает: имя и ՀՎՀՀ живого профиля, изменённого последним, — того, с
/// которым работает окно (`Profile::current`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Owner {
    name: Localized<Line>,
    tin: Option<Tin>,
}

impl Owner {
    fn of(profile: &Profile) -> Self {
        Self {
            name: profile.data().name.clone(),
            tin: profile.data().tin.clone(),
        }
    }

    /// Имя на языке `lang`, а без него — на первом языке, где оно есть;
    /// пусто — имени нет ни на одном.
    pub fn name(&self, lang: Lang) -> &str {
        std::iter::once(lang)
            .chain(Lang::ALL)
            .map(|lang| self.name.get(lang).as_str())
            .find(|name| !name.is_empty())
            .unwrap_or_default()
    }

    /// ՀՎՀՀ; `None` — в профиле не указан.
    pub const fn tin(&self) -> Option<&Tin> {
        self.tin.as_ref()
    }
}

/// Об одном ли ИП копия и база.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Relation {
    /// Об одном — или сравнивать не с чем: профиля нет у базы или живого
    /// профиля — у копии.
    Same,
    /// О разных: профили есть у обеих сторон, а общего нет — ни записи
    /// профиля, ни ՀՎՀՀ.
    Other {
        /// ИП базы; `None` — профиль в базе есть, но не читается.
        ours: Option<Owner>,
        /// ИП копии.
        theirs: Owner,
    },
}

/// Об одном ли ИП копия `incoming` и база `existing` (задача 38, этап 1).
///
/// Слияние ([`merge`]) сводит записи по идентификатору, и копия другого ИП
/// легла бы рядом с записями этого: два живых профиля, из которых окно
/// молча взяло бы изменённый последним, а счета и книга двух ИП — в одном
/// налоге. Поэтому окно спрашивает до записи, а здесь решается, по чему
/// узнать тот же ИП:
///
/// - общая запись профиля — тот же, даже если ՀՎՀՀ в ней с тех пор
///   поправили;
/// - общий ՀՎՀՀ — тот же, даже если профиль на другом устройстве завели
///   заново;
/// - профиля нет у базы или живого профиля у копии — сравнивать не с чем:
///   пустая программа принимает копию, как раньше, и копия без профиля —
///   тоже.
///
/// Профиль базы, который не читается, сравнивается одним идентификатором —
/// он есть в ключе: окно при испорченной записи само советует восстановить
/// из копии, и своя копия запись починит, а чужая без вопроса легла бы
/// рядом. Профиль новее программы — отказ целиком, как у остального
/// хранилища: кто он, эта версия не знает (Правило 2).
pub fn relation<'b>(
    incoming: &[Entry],
    existing: impl IntoIterator<Item = Raw<'b>>,
) -> Result<Relation, FormatError> {
    let theirs: Vec<Profile> = incoming
        .iter()
        .filter(|entry| entry.kind == Profile::KIND)
        .filter_map(|entry| decode_record(FORMAT_VERSION, entry.record.get()).ok())
        .collect();
    let mut ids = Vec::new();
    let mut ours = Vec::new();
    let mut unreadable = false;
    for raw in existing.into_iter().filter(|raw| raw.kind == Profile::KIND) {
        ids.push(raw.id);
        match raw.text.map(super::decode::<Profile>) {
            Some(Ok(profile)) => ours.push(profile),
            Some(Err(FormatError::Newer { found })) => return Err(FormatError::Newer { found }),
            Some(Err(FormatError::Damaged(_))) | None => unreadable = true,
        }
    }
    let shared_record = theirs
        .iter()
        .any(|their| ids.contains(&their.id().to_string().as_str()));
    let shared_tin = theirs
        .iter()
        .filter_map(|their| their.data().tin.as_ref())
        .any(|tin| ours.iter().any(|our| our.data().tin.as_ref() == Some(tin)));
    let unshared = !shared_record && !shared_tin;
    Ok(match (Profile::current(ours), Profile::current(theirs)) {
        (Some(ours), Some(theirs)) if unshared => Relation::Other {
            ours: Some(Owner::of(&ours)),
            theirs: Owner::of(&theirs),
        },
        (None, Some(theirs)) if unreadable && unshared => Relation::Other {
            ours: None,
            theirs: Owner::of(&theirs),
        },
        _ => Relation::Same,
    })
}

/// Имя файла копии: `kvartik-2026-10-12.json`. Дата — сегодняшняя по
/// календарю устройства: по ней человек находит нужную копию в папке.
pub fn file_name(today: Date) -> String {
    format!(
        "kvartik-{:04}-{:02}-{:02}.json",
        today.year(),
        today.month(),
        today.day()
    )
}

/// Имя копии одного ИП для клиента (задача 38): `kvartik-12345678-2026-11-06.json`
/// — по ՀՎՀՀ, а не по имени ИП: имя на чужом письме и с кавычками в имени
/// файла ломалось бы, а ՀՎՀՀ — восемь цифр. Без ՀՎՀՀ — `kvartik-ip-…`.
pub fn client_file_name(tin: Option<&Tin>, today: Date) -> String {
    let who = tin.map_or("ip", Tin::as_str);
    format!(
        "kvartik-{who}-{:04}-{:02}-{:02}.json",
        today.year(),
        today.month(),
        today.day()
    )
}

/// Похоже ли имя выбранного файла на копию для клиента
/// ([`client_file_name`]): `kvartik-<ՀՎՀՀ или ip>-<день>.json`, и частями —
/// `…-1of3.json`. Окно по нему не ставит в форму её пароля логин для менеджера
/// паролей (задача 124): пароль такой копии — разовый, и менеджер предложил бы
/// записать его поверх пароля копий. Имя файла назначает не программа, а
/// человек и браузер: прощаются пробелы по краям, расширение любым регистром
/// и пометка копии при повторном скачивании — `(1)`, ` (2)` у Chrome
/// и Firefox, ` 2` у «Файлов» iPhone. Ошибка в обе стороны безвредна: окно
/// спросит пароль так же, только с логином или без.
pub fn is_client_file_name(name: &str) -> bool {
    let Some(stem) = json_stem(name) else {
        return false;
    };
    let stem = without_copy_mark(stem.trim_end());
    // Часть копии — `-1of3` в конце.
    let stem = match stem.rsplit_once('-') {
        Some((head, tail)) if part_of_name(tail).is_some() => head,
        _ => stem,
    };
    let Some(rest) = stem.strip_prefix("kvartik-") else {
        return false;
    };
    let pieces: Vec<&str> = rest.split('-').collect();
    let digits = |text: &str, len: usize| {
        text.len() == len && text.bytes().all(|byte| byte.is_ascii_digit())
    };
    match pieces.as_slice() {
        [who, year, month, day] => {
            (*who == "ip" || digits(who, Tin::DIGITS))
                && digits(year, 4)
                && digits(month, 2)
                && digits(day, 2)
        }
        _ => false,
    }
}

/// Имя файла без `.json` в конце (любым регистром) и пробелов по краям:
/// имя назначают человек и браузер. `None` — расширение другое.
fn json_stem(name: &str) -> Option<&str> {
    let name = name.trim();
    let at = name
        .len()
        .checked_sub(".json".len())
        .filter(|&at| name.is_char_boundary(at) && name[at..].eq_ignore_ascii_case(".json"))?;
    Some(&name[..at])
}

/// Имя без пометки повторного скачивания в конце: `(1)`, ` (2)`, ` 2`.
fn without_copy_mark(stem: &str) -> &str {
    let numbered = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if let Some(inner) = stem.strip_suffix(')')
        && let Some((head, number)) = inner.rsplit_once('(')
        && numbered(number)
    {
        return head.trim_end();
    }
    match stem.rsplit_once(' ') {
        Some((head, number)) if numbered(number) => head.trim_end(),
        _ => stem,
    }
}

/// Больше этого имя файла окно не показывает: имя файла у файловых систем —
/// не длиннее 255 байтов (NAME_MAX), и длиннее бывает только подложенное.
pub const MAX_SHOWN_NAME_BYTES: usize = 255;

/// Имя выбранного или поделённого файла, как его называет окно («Не
/// восстановлен файл …»): без управляющих знаков и знаков направления письма —
/// тем же правилом, что имя устройства (`sync::device_name`), — и не длиннее
/// [`MAX_SHOWN_NAME_BYTES`], по границе знака. Имя — чужой текст: с 0.0.199
/// поделённых файлов бывает несколько, а POST на адрес цели «Поделиться»
/// service worker принимает с любой страницы, — и незакрытый RLO в имени
/// перевернул бы хвост фразы окна (ревью 0.0.199). По нему же окно узнаёт
/// копию для клиента ([`is_client_file_name`]): у её имени чистить нечего.
pub fn shown_name(name: &str) -> String {
    let clean: String = name.chars().filter(|&c| !super::sync::hidden(c)).collect();
    let mut cut = clean.len().min(MAX_SHOWN_NAME_BYTES);
    while !clean.is_char_boundary(cut) {
        cut -= 1;
    }
    clean[..cut].to_owned()
}

/// Порядок файлов, выбранных или поделённых разом, в цепочке восстановления
/// (ревью 0.0.199): части одной копии — рядом и по номеру, с места первой из
/// них, а копия узнаётся по имени файла ([`part_file_name`]; пометка
/// повторного скачивания — часть имени копии); остальные файлы — на своих
/// местах. Запись о легших частях одна — последней копии (`Laid`), — и части
/// двух копий вперемешку стирали бы её друг у друга: итог называл бы
/// недостающими уже легшие части, а вопрос, где выпускать, у копии, легшей
/// в пустую программу, не вставал бы. Имя назначает человек, поэтому это
/// порядок, а не проверка: переименованные части лягут, как выбраны.
/// Номера — места в `names`; каждое — один раз.
pub fn chain_order(names: &[&str]) -> Vec<usize> {
    let keys: Vec<Option<PartKey<'_>>> = names.iter().map(|name| part_key(name)).collect();
    let mut taken = vec![false; names.len()];
    let mut order = Vec::with_capacity(names.len());
    for at in 0..names.len() {
        if taken[at] {
            continue;
        }
        let Some(key) = &keys[at] else {
            taken[at] = true;
            order.push(at);
            continue;
        };
        let mut parts: Vec<usize> = (at..names.len())
            .filter(|&other| {
                !taken[other]
                    && keys[other]
                        .as_ref()
                        .is_some_and(|other| other.copy == key.copy)
            })
            .collect();
        parts.sort_by_key(|&other| keys[other].as_ref().map(|other| other.number));
        for &other in &parts {
            taken[other] = true;
        }
        order.extend(parts);
    }
    order
}

/// Чья это часть и какая — по имени файла.
struct PartKey<'a> {
    /// Имя копии без метки части, пометка повторного скачивания и число
    /// частей: `kvartik-2026-11-23-2of3 (1).json` — `kvartik-2026-11-23`,
    /// ` (1)` и 3.
    copy: (&'a str, &'a str, u16),
    number: u16,
}

/// Ключ части по имени файла; `None` — имя не части.
fn part_key(name: &str) -> Option<PartKey<'_>> {
    let stem = json_stem(name)?;
    let base = without_copy_mark(stem.trim_end());
    let mark = &stem[base.len()..];
    let (copy, tail) = base.rsplit_once('-')?;
    let (number, of) = part_of_name(tail)?;
    Some(PartKey {
        copy: (copy, mark, of),
        number,
    })
}

/// Копия всех ИП (задача 38): в ней записи конторы — ИП списка или ключ
/// «Pro» — или записи с меткой базы. Такую окно кладёт по ИП
/// (`format::office::route`), а не в открытую базу: запись конторы в базе ИП
/// ушла бы с копией одного ИП к клиенту.
pub fn is_full(entries: &[Entry]) -> bool {
    entries.iter().any(|entry| {
        OFFICE_KINDS.iter().any(|kind| kind.name() == entry.kind()) || entry.base().is_some()
    })
}

/// Пора ли напомнить о копии: данные есть, а копии нет или она сделана
/// [`REMIND_AFTER_DAYS`] дней назад и раньше.
///
/// Без данных не напоминает: терять нечего, а новичку напоминание о копии
/// пустой программы непонятно. Копия «из будущего» (часы устройства
/// переводили) — не повод напоминать: это часы, а не копия (Правило 6).
pub fn reminder_due(last_backup: Option<Date>, today: Date, has_data: bool) -> bool {
    has_data && last_backup.is_none_or(|last| today.days_since(last) >= REMIND_AFTER_DAYS)
}

/// Что запомнить устройству как момент последней копии после
/// восстановления из копии, сделанной в `created`; `None` — оставить как
/// есть.
///
/// Восстановленные данные лежат в файле, из которого их взяли: копия на
/// момент `created` у человека есть. Старая копия напоминание и вызовет —
/// и правильно: всё сделанное после неё не застраховано. Позже прежней
/// отметки момент не уменьшает, а момент «из будущего» не берёт: иначе
/// чужой файл с датой через сто лет выключил бы напоминание навсегда
/// (Правило 13).
pub fn last_after_restore(
    current: Option<Timestamp>,
    created: Timestamp,
    now: Timestamp,
) -> Option<Timestamp> {
    (created <= now && current.is_none_or(|last| last < created)).then_some(created)
}

/// Что не так с новым паролем копий.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PasswordProblem {
    /// Короче [`MIN_PASSWORD_CHARS`] знаков.
    TooShort,
    /// Повтор не совпал с паролем: с опечаткой в пароле копия не откроется
    /// никогда.
    Mismatch,
}

/// Годится ли новый пароль копий; `None` — годится. Длина — в знаках,
/// а не в байтах: армянская буква — два байта UTF-8, но один знак.
pub fn new_password_problem(password: &str, repeat: &str) -> Option<PasswordProblem> {
    if password.chars().count() < MIN_PASSWORD_CHARS {
        Some(PasswordProblem::TooShort)
    } else if password != repeat {
        Some(PasswordProblem::Mismatch)
    } else {
        None
    }
}

/// Пароль копий на этом устройстве: соль, итерации и проверочное значение —
/// SHA-256 ключа, полученного из пароля.
///
/// Пароль спрашивается при каждой копии — так его не забывают, — а по
/// проверочному значению окно ловит опечатку, не спрашивая пароль дважды:
/// копия под паролем с опечаткой не открылась бы никогда. Сам пароль нигде
/// не хранится. Проверочное значение ничего не открывает тому, у кого есть
/// устройство: данные на нём и так лежат открыто, а перебор пароля по нему
/// стоит столько же, сколько по файлу копии.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DeviceKey {
    iterations: u32,
    salt: Vec<u8>,
    check: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceKeyFields {
    iterations: u32,
    salt: String,
    check: String,
}

impl DeviceKey {
    /// Пароль устройства, если параметры годятся — те же пределы, что
    /// у [`Lock`], и проверочное значение длиной [`CHECK_BYTES`].
    pub fn new(iterations: u32, salt: Vec<u8>, check: Vec<u8>) -> Option<Self> {
        let fits = (1..=MAX_KDF_ITERATIONS).contains(&iterations)
            && (SALT_BYTES..=MAX_SALT_BYTES).contains(&salt.len())
            && check.len() == CHECK_BYTES;
        fits.then_some(Self {
            iterations,
            salt,
            check,
        })
    }

    /// Итераций PBKDF2.
    pub const fn iterations(&self) -> u32 {
        self.iterations
    }

    /// Соль PBKDF2.
    pub fn salt(&self) -> &[u8] {
        &self.salt
    }

    /// Подходит ли пароль: ключ из него дал то же проверочное значение.
    pub fn accepts(&self, check: &[u8]) -> bool {
        self.check == check
    }

    /// Проверочное значение — SHA-256 ключа.
    pub fn check(&self) -> &[u8] {
        &self.check
    }

    /// Запись для хранилища устройства.
    pub fn to_text(&self) -> String {
        serde_json::to_string(&DeviceKeyFields {
            iterations: self.iterations,
            salt: base64::encode(&self.salt),
            check: base64::encode(&self.check),
        })
        .expect("в записи только строки и числа")
    }

    /// Из записи хранилища устройства; `None` — запись не читается, и пароль
    /// придётся задать заново.
    pub fn from_text(text: &str) -> Option<Self> {
        let fields: DeviceKeyFields = serde_json::from_str(text).ok()?;
        Self::new(
            fields.iterations,
            base64::decode(&fields.salt)?,
            base64::decode(&fields.check)?,
        )
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod devices;
