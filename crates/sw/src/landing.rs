//! Лендинг (задача 34): страницы сайта на трёх языках в корне —
//! `index.html` по-армянски, `ru/index.html` и `en/index.html`, — готовым
//! HTML, а не окном. Яндекс и часть поисковиков wasm не исполняют, а текст
//! готовой страницы читают все; и первый заход не ждёт ни wasm, ни данных.
//!
//! Пишет их сборка из таблицы строк ядра: то, что видит человек, — ключ
//! `Key::…`, как в окне (CLAUDE.md, «Общее»), и ключ без перевода не
//! соберётся. Числа — тоже из ядра: срок пробного периода
//! (`license::TRIAL_KEY_DAYS`), день сверки правил (`Rules::checked`), адрес
//! общего календаря (`tax::calendar::path`). Страница, обещающая не то, что
//! делает программа, разошлась бы с ней молча.
//!
//! Рядом с каждой — юридические тексты того же языка (задача 32): условия
//! лицензии и политика конфиденциальности, `terms/` и `privacy/` в папке
//! страницы (`release::Legal`). Их текст — не таблица строк, а утверждённые
//! файлы `docs/legal/*.md` (`legal.rs`): опубликовано ровно утверждённое.
//! Шапка, подвал и оформление у них те же, что у страницы языка, а в подвале
//! каждой страницы — ссылки на оба текста и почта и Telegram продавца.
//! Прежние редакции (`Legal::earlier`, задача 93) — в папке текста под своим
//! днём, `terms/2026-11-09/`: условия обещают держать их на сайте (п. 11).
//!
//! И страница «Купить» (задача 35), `buy/` в той же папке
//! (`release::buy_path`): тариф и цена, шаги покупки по условиям (п. 2)
//! и реквизиты перевода. Её текст — таблица строк, а числа — ядро: цена,
//! счёт, банк, владелец счёта и ՀՎՀՀ продавца (`release`). Условия зовут
//! её по имени и берут с неё цену на день оплаты (п. 5), поэтому слова
//! согласия, которые она просит написать, сборка сверяет с условиями своего
//! языка: новая редакция условий без новых слов на странице сайт не соберёт.
//!
//! И страница «Отзывы и предложения» (задача 114), `feedback/` там же
//! (`release::feedback_path`): что написать об ошибке или улучшении, письмо
//! продавцу с уже вписанными строками и его Telegram. Сама она ничего не
//! отправляет.
//!
//! И страница о налоге с оборота (задача 118), `tax/` там же (`tax_path`):
//! ответ сверху, ставки таблицей, порог, сроки на год, пример и курс ЦБ —
//! из файла правил ядра, с актом, статьёй и днём сверки у каждого числа
//! (у сроков — с задачи 126), сроки — те же, что в общем календаре,
//! пример — расчётом калькулятора. Такие страницы цитируют поисковики
//! и ИИ-ответы, а второго расчёта «для сайта» в ней нет.
//!
//! И руководства (задача 128, `Guide`): «Сроки ИП на год» (`deadlines/`)
//! и «Медстраховка ИП» (`health-insurance/`) там же (`guide_path`), устроенные,
//! как страница о налоге, — ответ сверху, разделы из того же файла правил,
//! источник у каждого числа, своё описание для поисковиков. Год — только
//! в заголовке, из дня сверки правил (`guide_year`), а адрес — навсегда.
//! Третье (задача 156) — «Как подать расчёт самому» (`file-turnover/`):
//! шаги по снимкам кабинета ՊԵԿ (`CABINET`) и экрану программы
//! (`REPORT_SHOT`), номера строк и срок — из файла правил; его адрес знает
//! и программа (`release::filing_path`). Четвёртое (задача 163) — «Как
//! уплатить налог с оборота» (`pay-turnover/`): единый счёт из ядра
//! (`tax::paid::UNIFIED_ACCOUNT`), статьи НК о дне уплаты и ՀՎՀՀ, шаги по
//! снимкам кабинета ՊԵԿ и приложения банка (`PAYING`); его адрес тоже знает
//! программа (`release::paying_path`). Пятое (задача 162) — «Как выписать
//! расчётный документ за услугу в системе ՊԵԿ» (`settlement-document/`):
//! статьи НК и постановления 1257-Ն, срок — из файла правил, экран программы
//! (`SETTLE_SHOT`), а снимки системы ՊԵԿ (`SETTLING`) — с первой настоящей
//! загрузки человека; адрес знает и программа (`release::settling_path`).
//!
//! Рядом — оформление и скрипт, одним файлом каждый, с хэшем содержимого
//! в имени (`kvartik-site-<хэш>.css` и `.js`): они кэшируются на год
//! (`_headers`), а новая сборка — новое имя. CSS — это `tokens.css`
//! и `fonts.css` окна и `site/landing.css` подряд: цвета и шрифты те же, что
//! у программы (Правило 4), и всё приходит одним запросом. Адреса шрифтов
//! в `fonts.css` — от папки CSS окна (`fonts/…`), а здесь CSS лежит в корне,
//! поэтому они переписываются на файлы программы (`/app/fonts/…`): лендинг
//! берёт её шрифты, и браузер, зашедший сюда, уже держит их в кэше.
//!
//! Встроенных скриптов и стилей нет — CSP их не пускает (`_headers`): скрипт
//! — файлом, а атрибутов `style` и `on…` в разметке нет, и это держит
//! проверка ниже. Одно исключение (задача 118) — описание программы для
//! поисковиков у страниц языков, `<script type="application/ld+json">`
//! (`described`), а с задачи 126 — и описание страницы о налоге
//! (`described_tax`): это блок данных, браузер его не исполняет, и CSP его не
//! касается — тип не JavaScript, и разбор элемента кончается раньше проверки
//! CSP (HTML, «prepare the script element»). Что отказов CSP нет, сверяет
//! проверка сайта в браузере (`tools/browser/check.mjs`, «лендинг»). Текст
//! таблицы экранируется: в HTML он только текст (Правило 13).
//!
//! И файл ключа IndexNow в корне (задача 118, `INDEXNOW_KEY`): после выкладки
//! всем CI называет им Bing и Яндексу изменившиеся страницы
//! (`tools/deploy/indexnow.mjs`).
//!
//! Повторяемость: ни часов, ни случайности — та же таблица и те же правила
//! дают те же байты, иначе пересборка без правок была бы у всех «новой
//! версией» (CLAUDE.md, Правило 6).

use std::fs;
use std::path::Path;

use kvartik_core::format::accdoc::FILE_PREFIX;
use kvartik_core::format::autobackup::CHECK_AFTER_DAYS;
use kvartik_core::format::backup::REMIND_AFTER_DAYS;
use kvartik_core::format::form286;
use kvartik_core::i18n::{self, Key, Lang, fill, plural, t};
use kvartik_core::license::{FREE_DOCUMENTS, MAX_SEATS, TRIAL_KEY_DAYS};
use kvartik_core::model::activity::IncomeKind;
use kvartik_core::model::date::{Date, Quarter};
use kvartik_core::model::ledger::Nature;
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::profile::Residency;
use kvartik_core::release::{
    ACCOUNT, BANK, EMAIL, HOLDER, LICENSES, Legal, PHONE, PHONE_LINK, PRICE, PRO_PRICE, PRO_SEATS,
    SELLER_TIN, TELEGRAM, buy_path, feedback_path, mailto,
};
use kvartik_core::tax::deadlines::Kind;
use kvartik_core::tax::paid::{PAY_BEFORE, UNIFIED_ACCOUNT};
use kvartik_core::tax::{calendar, deadlines, example, rules, turnover};

use super::{digest, legal};

mod account;
mod check_address;

/// Происхождение сайта — навсегда (CLAUDE.md, Архитектура). Канонические
/// адреса страниц, карта сайта и подписка на календарь — с ним, а не
/// с адресом проверки: страница на предпросмотре называет настоящий сайт.
const SITE: &str = "https://kvartik.com";
/// Источники лендинга в папке `--site`.
const STYLE: &str = "landing.css";
const SCRIPT: &str = "landing.js";
/// Файлы оформления окна в папке `--style`: на них стоит и лендинг.
const TOKENS: &str = "tokens.css";
const FONTS: &str = "fonts.css";
/// Адрес шрифта в `fonts.css` — от папки CSS окна.
const FONT_URL: &str = "url(\"fonts/";
/// Ключ IndexNow (задача 118): файл `<ключ>.txt` в корне сайта с ним самим
/// доказывает поисковикам, что изменившиеся страницы называет хозяин сайта
/// (indexnow.org, «Documentation», вариант 1 — корень, сверено 2026-11-22).
/// Ключ не секрет — он и так лежит на сайте; чужой с ним может только
/// попросить перечитать наши же страницы. Тридцать два знака 0–9 и a–f:
/// документация называет и «шестнадцатеричные», и «a–z, A–Z, 0–9, дефис», а
/// такие годятся под оба прочтения. Сменить — новой выкладкой: поисковики
/// сверяют файл при каждом запросе. CI берёт ключ из собранного файла, а не
/// отсюда (`tools/deploy/indexnow.mjs`).
const INDEXNOW_KEY: &str = "8638b8b11062681776b6f7d9a3f2f9b9";

/// Что умеет программа — карточками, по порядку пути человека: документы,
/// книга, налог, сроки, где лежат данные и на чём работает.
const FEATURES: [(Key, Key); 6] = [
    (Key::LandingDocsTitle, Key::LandingDocsText),
    (Key::LandingBookTitle, Key::LandingBookText),
    (Key::LandingTaxTitle, Key::LandingTaxText),
    (Key::LandingDeadlinesTitle, Key::LandingDeadlinesText),
    (Key::LandingPrivacyTitle, Key::LandingPrivacyText),
    (Key::LandingDevicesTitle, Key::LandingDevicesText),
];

/// Папка снимков и ролика раздела «Как это выглядит» (задача 119) рядом
/// с `landing.css`: их пишет `tools/browser/media.mjs` на demo-данных,
/// а сборка кладёт в корень сайта под именем с хэшем содержимого, как CSS
/// и скрипт, — `immutable` на год (`_headers`).
const MEDIA: &str = "media";

/// Экраны на снимках — имя файла (`<имя>-<язык>-<ширина>.webp`), подпись
/// и описание (`alt`): подпись — имя экрана, как в меню программы.
const SHOTS: [(&str, Key, Key); 4] = [
    ("home", Key::NavHome, Key::LandingShotHomeAlt),
    ("invoice", Key::KindInvoice, Key::LandingShotInvoiceAlt),
    ("ledger", Key::NavLedger, Key::LandingShotLedgerAlt),
    ("tax", Key::TaxTitle, Key::LandingShotTaxAlt),
];

/// Экран программы на снимке руководства подачи (задача 156) — «Числа для
/// расчёта» с доходом и налогом примера (`FILING_INCOME`, `FILING_TAX`),
/// телефоном на языке страницы: `report-<язык>-360.webp`. Пишет его
/// `tools/browser/media.mjs --only report` на demo-данных. Телефоном, а не
/// компьютером: страница — посадочная для рекламы в Instagram и Facebook,
/// и узкий снимок в колонке руководства читается целиком.
const REPORT_SHOT: &str = "report";

/// Экран программы на снимке руководства расчётного документа (задача 162)
/// — карточка выпущенного акта с блоком «Расчётный документ в системе ՊԵԿ»:
/// срок выписки, «Файл для системы ՊԵԿ (XML)» и поля отметки, телефоном на
/// языке страницы, `settle-<язык>-360.webp`. Пишет его
/// `tools/browser/media.mjs --only settle` на demo-данных — с днём услуги
/// в день снимка: срок на карточке не прошедший.
const SETTLE_SHOT: &str = "settle";

/// Снимки системы ՊԵԿ руководства расчётного документа (задача 162) по
/// порядку на странице: имя (`einvoice-<имя>.webp` во всю ширину вырезки,
/// не шире 800 точек, и `einvoice-<имя>-360.webp`, как снимки кабинета
/// подачи), раздел страницы (`id` шага: `login`, `upload`, `issue`), под
/// которым он стоит, подпись — расшифровка меток — и описание (`alt`).
/// Пока пусто: снимки системы — с первой настоящей загрузки человека
/// (решение человека 2026-12-11), а до неё страница говорит, что их нет
/// (`GuideSettleNotSrc`). Новый снимок — строка здесь и его слова в таблице
/// строк; встанет он под свой шаг сам.
const SETTLING: [(&str, &str, Key, Key); 0] = [];

/// Снимки кабинета ՊԵԿ руководства подачи (задача 156) по порядку на
/// странице: имя (`cabinet-<имя>.webp` во всю ширину вырезки, не шире 800
/// точек, и `cabinet-<имя>-360.webp`), подпись — расшифровка номеров меток
/// на снимке — и описание (`alt`). Один снимок на три языка: кабинет
/// по-армянски, а слова — у подписи. Пишет их `tools/cabinet.py` из
/// оригиналов 2026-12-07, которых в репозитории нет: на них имя, ՀՎՀՀ
/// и адрес автора — скрипт закрывает их заливкой.
const CABINET: [(&str, Key, Key); 7] = [
    ("login", Key::GuideFileShotLogin, Key::GuideFileShotLoginAlt),
    ("forms", Key::GuideFileShotForms, Key::GuideFileShotFormsAlt),
    (
        "period",
        Key::GuideFileShotPeriod,
        Key::GuideFileShotPeriodAlt,
    ),
    (
        "period-change",
        Key::GuideFileShotPeriodChange,
        Key::GuideFileShotPeriodChangeAlt,
    ),
    (
        "prefill",
        Key::GuideFileShotPrefill,
        Key::GuideFileShotPrefillAlt,
    ),
    (
        "income",
        Key::GuideFileShotIncome,
        Key::GuideFileShotIncomeAlt,
    ),
    ("code", Key::GuideFileShotCode, Key::GuideFileShotCodeAlt),
];

/// День снимков кабинета (задача 156): кабинет и форма меняются без нас,
/// и страница называет его под шагами (Правило 6). Новые снимки — новый
/// день здесь.
const CABINET_DAY: Date = Date::new(2026, 12, 7).expect("7 декабря 2026 года в календаре есть");

/// Числа примера на снимках руководства подачи (задача 156): доход строки
/// высоких технологий за IV квартал 2026 года и налог по ней — выдуманные,
/// те, что вписаны в форму на снимках кабинета и лежат в demo-данных снимка
/// программы. Что налог — ставка строки по правилам того квартала, держит
/// тест: новые ставки без новых снимков не соберутся.
const FILING_INCOME: i64 = 1_500_000;
const FILING_TAX: i64 = 15_000;

/// Снимки руководства уплаты (задача 163) по порядку на странице: имя
/// (`pay-<имя>.webp` и `pay-<имя>-360.webp`), подпись — расшифровка меток
/// на снимке, — описание (`alt`) и чей это экран: кабинет ՊԵԿ — во всю
/// ширину вырезки, как снимки подачи, приложение банка — телефоном
/// ([`Screen`]). Один снимок на три языка: кабинет и приложение
/// по-армянски, а слова — у подписи. Пишет их `tools/cabinet.py --pay` из
/// снимков человека 2026-12-11, которых в репозитории нет: на них имя,
/// ՀՎՀՀ, счёт и остаток — скрипт заливает их сплошным цветом и срезает.
/// Шаги банка — только по снимкам настоящего приложения (решение человека
/// 2026-12-11): другой банк — новые снимки здесь, а не слова по справке.
const PAYING: [(&str, Key, Key, Screen); 7] = [
    (
        "cabinet",
        Key::GuidePayShotCabinet,
        Key::GuidePayShotCabinetAlt,
        Screen::Desktop,
    ),
    (
        "order",
        Key::GuidePayShotOrder,
        Key::GuidePayShotOrderAlt,
        Screen::Desktop,
    ),
    (
        "home",
        Key::GuidePayShotHome,
        Key::GuidePayShotHomeAlt,
        Screen::Phone,
    ),
    (
        "transfer",
        Key::GuidePayShotTransfer,
        Key::GuidePayShotTransferAlt,
        Screen::Phone,
    ),
    (
        "budget",
        Key::GuidePayShotBudget,
        Key::GuidePayShotBudgetAlt,
        Screen::Phone,
    ),
    (
        "form",
        Key::GuidePayShotForm,
        Key::GuidePayShotFormAlt,
        Screen::Phone,
    ),
    (
        "payer",
        Key::GuidePayShotPayer,
        Key::GuidePayShotPayerAlt,
        Screen::Phone,
    ),
];

/// Чей экран на снимке руководства уплаты: кабинет на компьютере — во всю
/// ширину вырезки (`cabinet_figure`), приложение на телефоне — узкой
/// колонкой телефона, как экран Kvartik у подачи (`phone_figure`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Desktop,
    Phone,
}

/// День снимков руководства уплаты (задача 163): кабинет и приложение
/// меняются без нас, и страница называет его под шагами (Правило 6).
const PAY_SHOTS_DAY: Date = Date::new(2026, 12, 11).expect("11 декабря 2026 года в календаре есть");

/// Надписи страницы платёжного поручения кабинета ՊԵԿ на день снимков
/// (снимок `order`): комиссия (միջնորդավճար) — сотыми процента, 0,17 %;
/// другая на новых снимках — число здесь. Комиссия — сверху: на единый
/// счёт уходит весь налог, а с карты списывают его и комиссию (проверил
/// человек 2026-12-11 вводом суммы в форму, без оплаты: 10 000 → 17 →
/// 10 017, 12 345 → 21 → 12 366, 150 000 → 255 → 150 255; держит тест
/// `the_cabinet_fee_is_on_top`). Час, после которого платёж кабинет покажет
/// в следующий рабочий день, — в ядре (`tax::paid::PAY_BEFORE`): до него
/// советуют платить и окно, и календари.
const PAY_CABINET_FEE: i64 = 17;

/// Налог на снимке поручения (`order`, решение человека 2026-12-11): из
/// него шаг 4 и подпись снимка считают комиссию и сумму к списанию
/// ([`cabinet_charge`]) — те же, что форма показала на снимке.
const PAY_FEE_SHOT: i64 = 10_000;

/// Сколько спишут с карты за налог `tax` драмов в кабинете ՊԵԿ: налог
/// и комиссия [`PAY_CABINET_FEE`] сверху, до целого драма — так форма
/// поручения считала 2026-12-11 (12 345 ֏ → 21 ֏, а не 20,99). Половину
/// драма она не показала ни разу, и к ближайшему — прочтение программы,
/// принятое человеком 2026-12-11.
const fn cabinet_charge(tax: i64) -> i64 {
    tax + (tax * PAY_CABINET_FEE + 5_000) / 10_000
}

/// Папка логотипов платёжных систем рядом с `landing.css` (задача 90):
/// их сборка кладёт в корень сайта под именем с хэшем содержимого, как
/// снимки (`MEDIA`).
const PAY: &str = "pay";

/// Логотипы у оплаты картой на «Купить» (задача 90), по порядку на странице:
/// ArCa — карта Армении, потом Visa и Mastercard. Банк требует их на сайте
/// магазина, принимающего карты (специалист IDBank, 2026-11-23), а своих
/// файлов не даёт (2026-11-26): Visa и Mastercard — SVG из Wikimedia
/// Commons (public domain), ArCa — PNG оттуда же, уменьшенный до 160×48
/// (вдвое против показа). Что в SVG нет скрипта и ссылок, проверяет сборка
/// (`marks`): файл лежит на нашем происхождении, и открытый адресом прямо
/// он исполнял бы свой скрипт как наш.
const MARKS: [&str; 3] = ["arca.png", "visa.svg", "mastercard.svg"];

/// Названия платёжных систем [`MARKS`] — в том же порядке: подпись `alt`
/// логотипа в подвале, где слов рядом нет (на «Купить» системы названы
/// словами, и `alt` там пустой). Названия — марки, одни на всех языках.
const MARK_NAMES: [&str; 3] = ["ArCa", "Visa", "Mastercard"];

/// Раздел условий лицензии о возврате денег (п. 6): на него ведёт ссылка
/// «Возврат» у оплаты картой на «Купить» — банк требует политику возврата
/// там, где платят (задача 90). Есть ли такой раздел в условиях каждого
/// языка, проверяет сборка (`refunds`): новая редакция с другой нумерацией
/// не оставит ссылку вести не туда.
const REFUND_SECTION: u8 = 6;

/// Снимок или ролик в корне сайта: адрес и размер в пикселях — размер
/// пишется в разметку, чтобы место под картинкой было до её прихода.
#[derive(Clone)]
struct Picture {
    url: String,
    width: u32,
    height: u32,
}

/// Медиа страницы одного языка: ролик (WebM, MP4, постер) и снимки экранов
/// — телефон и компьютер — по порядку [`SHOTS`]; для руководства подачи
/// (задача 156) — экран «Числа для расчёта» на телефоне ([`REPORT_SHOT`])
/// и снимки кабинета — во всю ширину и на 360 — по порядку [`CABINET`],
/// у всех языков одни; для руководства уплаты (задача 163) — снимки
/// кабинета и приложения банка по порядку [`PAYING`], тоже одни; для
/// руководства расчётного документа (задача 162) — карточка акта на
/// телефоне ([`SETTLE_SHOT`]) и снимки системы ՊԵԿ по порядку
/// [`SETTLING`], одни на все языки.
struct Media {
    webm: String,
    mp4: String,
    poster: Picture,
    shots: Vec<(Picture, Picture)>,
    report: Picture,
    cabinet: Vec<(Picture, Picture)>,
    paying: Vec<(Picture, Picture)>,
    settle: Picture,
    settling: Vec<(Picture, Picture)>,
}

/// Ширина и высота картинки WebP по её заголовку (RIFF, чанк `VP8 `,
/// `VP8L` или `VP8X`) — без декодера. `None` — не WebP.
fn webp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(0..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" {
        return None;
    }
    let u16le = |at: usize| {
        Some(u32::from(u16::from_le_bytes(
            bytes.get(at..at + 2)?.try_into().ok()?,
        )))
    };
    let u24le = |at: usize| {
        let b = bytes.get(at..at + 3)?;
        Some(u32::from(b[0]) | u32::from(b[1]) << 8 | u32::from(b[2]) << 16)
    };
    match bytes.get(12..16)? {
        // С потерями: после трёх байтов кадра — подпись 9d 01 2a и 14 бит размеров.
        b"VP8 " => (bytes.get(23..26)? == [0x9d, 0x01, 0x2a])
            .then_some(())
            .and_then(|()| Some((u16le(26)? & 0x3fff, u16le(28)? & 0x3fff))),
        // Без потерь: подпись 2f и по 14 бит на ширину и высоту минус один.
        b"VP8L" => {
            if *bytes.get(20)? != 0x2f {
                return None;
            }
            let bits = u32::from_le_bytes(bytes.get(21..25)?.try_into().ok()?);
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        // Расширенный: размер холста — по 24 бита минус один.
        b"VP8X" => Some((u24le(24)? + 1, u24le(27)? + 1)),
        _ => None,
    }
}

/// Файлы корня сайта, которые не текст: имя и байты.
type Blobs = Vec<(String, Vec<u8>)>;

/// Файлы медиа страниц всех языков: что положить в корень (имя и байты)
/// и что вписать каждой странице. Нет файла, не WebP — ошибка сборки, а не
/// страница с дырой вместо снимка.
fn media(dir: &Path) -> Result<(Blobs, Vec<(Lang, Media)>), String> {
    let mut files: Blobs = Vec::new();
    // Кабинет — один на все языки: в корень он ложится один раз.
    let mut cabinet = Vec::new();
    for (name, _, _) in CABINET {
        cabinet.push((
            picture(dir, &mut files, &format!("cabinet-{name}.webp"))?,
            picture(dir, &mut files, &format!("cabinet-{name}-360.webp"))?,
        ));
    }
    let mut paying = Vec::new();
    for (name, _, _, _) in PAYING {
        paying.push((
            picture(dir, &mut files, &format!("pay-{name}.webp"))?,
            picture(dir, &mut files, &format!("pay-{name}-360.webp"))?,
        ));
    }
    let mut settling = Vec::new();
    for (name, _, _, _) in SETTLING {
        settling.push((
            picture(dir, &mut files, &format!("einvoice-{name}.webp"))?,
            picture(dir, &mut files, &format!("einvoice-{name}-360.webp"))?,
        ));
    }
    let mut pages = Vec::new();
    for lang in Lang::ALL {
        let code = lang.code();
        let poster = picture(dir, &mut files, &format!("demo-{code}.webp"))?;
        let mut shots = Vec::new();
        for (name, _, _) in SHOTS {
            shots.push((
                picture(dir, &mut files, &format!("{name}-{code}-360.webp"))?,
                picture(dir, &mut files, &format!("{name}-{code}-1280.webp"))?,
            ));
        }
        let report = picture(dir, &mut files, &format!("{REPORT_SHOT}-{code}-360.webp"))?;
        let settle = picture(dir, &mut files, &format!("{SETTLE_SHOT}-{code}-360.webp"))?;
        let webm = put(dir, &mut files, &format!("demo-{code}.webm"))?.0;
        let mp4 = put(dir, &mut files, &format!("demo-{code}.mp4"))?.0;
        pages.push((
            lang,
            Media {
                webm,
                mp4,
                poster,
                shots,
                report,
                cabinet: cabinet.clone(),
                paying: paying.clone(),
                settle,
                settling: settling.clone(),
            },
        ));
    }
    Ok((files, pages))
}

/// Файл `name` папки медиа `dir` — в корень под именем с хэшем содержимого
/// (`files`): его адрес и байты.
fn put(dir: &Path, files: &mut Blobs, name: &str) -> Result<(String, Vec<u8>), String> {
    let path = dir.join(name);
    let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let ext = name.rsplit('.').next().unwrap_or_default();
    let url = format!("kvartik-site-{}.{ext}", digest([(name, bytes.as_slice())]));
    files.push((url.clone(), bytes.clone()));
    Ok((url, bytes))
}

/// Снимок WebP `name` папки медиа — в корень (`put`) и с размером из
/// заголовка. Не WebP — ошибка сборки.
fn picture(dir: &Path, files: &mut Blobs, name: &str) -> Result<Picture, String> {
    let (url, bytes) = put(dir, files, name)?;
    let (width, height) = webp_size(&bytes).ok_or_else(|| format!("{MEDIA}/{name}: не WebP"))?;
    Ok(Picture { url, width, height })
}

/// Ширина и высота логотипа (`MARKS`) по его файлу: PNG — из заголовка
/// IHDR, SVG — атрибутами `width` и `height` корня (их ставит тот, кто
/// кладёт файл). `None` — ни то, ни другое.
fn mark_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        if bytes.get(12..16)? != b"IHDR" {
            return None;
        }
        let be = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        return Some((be(16)?, be(20)?));
    }
    // Пробел перед корнем: атрибут ищется с пробелом впереди, и первый
    // после `<svg` тоже.
    let root = format!(
        " {}",
        std::str::from_utf8(bytes)
            .ok()?
            .strip_prefix("<svg ")?
            .split('>')
            .next()?
    );
    let attr = |name: &str| {
        root.split(&format!(" {name}=\""))
            .nth(1)?
            .split('"')
            .next()?
            .parse()
            .ok()
    };
    Some((attr("width")?, attr("height")?))
}

/// Есть ли в SVG то, что исполняется или ведёт наружу: скрипт, ссылка,
/// обработчик события (`onload=`…). Логотипу нужно только рисовать.
fn svg_acts(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if ["<script", "href", "javascript:", "<foreignobject"]
        .iter()
        .any(|bad| lower.contains(bad))
    {
        return true;
    }
    lower.match_indices(" on").any(|(at, _)| {
        let name = &lower[at + 3..];
        let letters = name.bytes().take_while(u8::is_ascii_lowercase).count();
        letters > 0 && name[letters..].trim_start().starts_with('=')
    })
}

/// Логотипы платёжных систем (`MARKS`) из папки `dir`: что положить в корень
/// (имя с хэшем и байты) и что вписать странице «Купить». Нет файла, не
/// узнан размер или SVG что-то исполняет — ошибка сборки, а не дыра или
/// чужой скрипт на странице.
fn marks(dir: &Path) -> Result<(Blobs, Vec<Picture>), String> {
    let mut files: Blobs = Vec::new();
    let mut marks = Vec::new();
    for name in MARKS {
        let path = dir.join(name);
        let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        if name.ends_with(".svg") && svg_acts(&String::from_utf8_lossy(&bytes)) {
            return Err(format!(
                "{}: в логотипе скрипт, ссылка или обработчик события",
                path.display()
            ));
        }
        let (width, height) = mark_size(&bytes)
            .ok_or_else(|| format!("{}: не PNG и не SVG с width и height", path.display()))?;
        let ext = name.rsplit('.').next().unwrap_or_default();
        let url = format!("kvartik-site-{}.{ext}", digest([(name, bytes.as_slice())]));
        files.push((url.clone(), bytes));
        marks.push(Picture { url, width, height });
    }
    Ok((files, marks))
}

/// Раздел «Как это выглядит» (задача 119): ролик «новый счёт → выпустить →
/// PDF» и снимки четырёх экранов. Ролик — без `autoplay` и с `controls`:
/// без скрипта его включают сами, а скрипт лендинга снимает кнопки и
/// включает его, когда он на виду, — и только если система не просит
/// меньше движения и не экономит трафик (`site/landing.js`). `preload="none"`
/// — ролик качает только тот, кто до него долистал (Правило 1), и постер
/// тоже: атрибут `poster` браузер качает сразу, где бы ролик ни стоял
/// (+60 КБ открытой страницы, замер задачи 119), поэтому он в `data-poster`,
/// а ставит его скрипт по мере прокрутки, как ленивую картинку. Снимок —
/// телефона, а с ширины колонки в 48rem — компьютера (`<picture>`), и тоже
/// по мере прокрутки (`loading="lazy"`). Данные — пример, и это сказано
/// рядом (Правило 2, «Образец назван образцом»).
fn look(lang: Lang, media: &Media) -> String {
    let text = |key: Key| escape(t(lang, key));
    let mut shots = String::new();
    for ((_, caption, alt), (phone, desktop)) in SHOTS.iter().zip(&media.shots) {
        shots.push_str(&format!(
            r#"          <li>
            <figure>
              <picture>
                <source media="(min-width: 48rem)" srcset="/{desktop}" width="{dw}" height="{dh}" />
                <img src="/{phone}" width="{pw}" height="{ph}" alt="{alt}" loading="lazy" decoding="async" />
              </picture>
              <figcaption>{caption}</figcaption>
            </figure>
          </li>
"#,
            desktop = desktop.url,
            dw = desktop.width,
            dh = desktop.height,
            phone = phone.url,
            pw = phone.width,
            ph = phone.height,
            alt = text(*alt),
            caption = text(*caption),
        ));
    }
    format!(
        r#"      <section class="look" aria-labelledby="look">
        <div class="look-head">
          <h2 id="look">{title}</h2>
          <p>{about}</p>
        </div>
        <figure class="demo">
          <video data-demo muted loop playsinline controls preload="none" data-poster="/{poster}" width="{w}" height="{h}" aria-label="{alt}">
            <source src="/{webm}" type="video/webm" />
            <source src="/{mp4}" type="video/mp4" />
          </video>
          <figcaption>{caption}</figcaption>
        </figure>
        <ul class="shots">
{shots}        </ul>
      </section>
"#,
        title = text(Key::LandingLookTitle),
        about = text(Key::LandingLookText),
        poster = media.poster.url,
        w = media.poster.width,
        h = media.poster.height,
        alt = text(Key::LandingDemoAlt),
        webm = media.webm,
        mp4 = media.mp4,
        caption = text(Key::LandingDemoCaption),
    )
}

/// Исходный код — публичный репозиторий проекта (`repository` корневого
/// `Cargo.toml`): по нему видно, что программа обращается только к своему
/// сайту (CSP окна, `crates/app/public/root/_headers`). Код открыт для
/// чтения, а не для использования (`LICENSE`, решение человека 2026-11-22).
const SOURCE: &str = env!("CARGO_PKG_REPOSITORY");

/// Профиль автора в LinkedIn (задача 134) — адрес дал человек 2026-11-30.
/// Ссылка — переход по нажатию, а не запрос страницы: CSP его не касается,
/// а `Referrer-Policy: no-referrer` (`_headers`) не скажет, откуда пришли.
const AUTHOR: &str = "https://www.linkedin.com/in/erik-cholakhyan-b6b68520a/";

/// «Кто делает Kvartik» (задача 134): кто и зачем — две-три строки без фото
/// (решение человека 2026-11-30) и профиль автора ссылкой. Реквизитов
/// продавца здесь нет — они в подвале. После «Вопросов», перед подвалом.
fn author(lang: Lang) -> String {
    let text = |key: Key| escape(t(lang, key));
    format!(
        r#"      <section class="card" aria-labelledby="author" data-tilt>
        <h2 id="author">{title}</h2>
        <p>{about}</p>
        <p><a href="{AUTHOR}">{link}</a></p>
      </section>
"#,
        title = text(Key::LandingAuthorTitle),
        about = text(Key::LandingAuthorText),
        link = text(Key::LandingAuthorLink),
    )
}

/// Якорь блока «Кто делает Kvartik» страницы языка `lang` (`author`) — адрес
/// навсегда, как якоря меню: на него ведут строки автора страницы о налоге
/// и руководств (`byline`) и `author` их JSON-LD.
fn author_link(lang: Lang) -> String {
    format!("{}#author", url(lang))
}

/// Кто подготовил страницу о налоге и руководство (задача 158, решение
/// человека 2026-12-07) — строкой сразу под ответом сверху, ссылкой на блок
/// «Кто делает Kvartik» страницы своего языка. Дня сверки в ней нет: он у
/// правил и вверху страницы. Оговорка о расчёте остаётся в подвале: строка
/// не делает страницу налоговой консультацией. Тише текста (`.note`).
fn byline(lang: Lang) -> String {
    format!(
        "        <p class=\"note byline\"><a href=\"{}\">{}</a></p>\n",
        author_link(lang),
        escape(t(lang, Key::LandingAuthorByline))
    )
}

/// «Где ваши данные» (задача 134): устройство → копия под паролем → папка
/// облака — карточками по порядку (`<ol>`), а стрелки между ними рисует
/// оформление (`.flow`, без картинки и скрипта: CSP), на телефоне — столбцом.
/// Под ними — что уходит с устройства (только вопросы ИИ-помощнику), что
/// человек сам оставляет на сайте (заказ ключа и учётная запись) и исходный
/// код, где это видно. Отзывы (задача 120) лягут рядом — между этим
/// блоком и ценами.
fn data(lang: Lang) -> String {
    let text = |key: Key| escape(t(lang, key));
    let mut steps = String::new();
    for (title, about) in [
        (
            Key::LandingDataDevice,
            t(lang, Key::LandingDataDeviceText).to_owned(),
        ),
        (Key::LandingDataBackup, backup_text(lang)),
        (
            Key::LandingDataCloud,
            t(lang, Key::LandingDataCloudText).to_owned(),
        ),
    ] {
        steps.push_str(&format!(
            "          <li>\n            <h3>{}</h3>\n            <p>{}</p>\n          </li>\n",
            text(title),
            escape(&about)
        ));
    }
    format!(
        r#"      <section class="data" aria-labelledby="data">
        <h2 id="data">{title}</h2>
        <ol class="flow">
{steps}        </ol>
        <p>{leaves}</p>
        <p>{order}</p>
        <p>{source}</p>
      </section>
"#,
        title = text(Key::LandingDataTitle),
        leaves = text(Key::LandingDataLeaves),
        order = text(Key::LandingDataOrder),
        source = linked(
            t(lang, Key::LandingDataSource),
            &format!(
                "<a href=\"{SOURCE}\">{}</a>",
                text(Key::LandingDataSourceLink)
            )
        ),
    )
}

/// Калькулятор в корне сайта (`wasm::calculator`): клей wasm-bindgen и сам
/// wasm. Скрипт лендинга просит их вместе, а не wasm после клея: круг сети
/// на телефоне — 0,56 с.
pub struct Calc<'a> {
    pub module: &'a str,
    pub wasm: &'a str,
}

/// Адрес страницы языка от корня сайта. Армянская — корень: программа для
/// ИП Армении, и армянский — язык окна, пока браузер не назвал другого
/// (`Lang::preferred`).
pub fn url(lang: Lang) -> &'static str {
    match lang {
        Lang::Am => "/",
        Lang::Ru => "/ru/",
        Lang::En => "/en/",
    }
}

/// Адрес страницы о налоге с оборота (задача 118) — в папке страницы языка,
/// как «Купить». Адрес — навсегда: на него ведут поисковики и ИИ-ответы.
pub fn tax_path(lang: Lang) -> &'static str {
    match lang {
        Lang::Am => "/tax/",
        Lang::Ru => "/ru/tax/",
        Lang::En => "/en/tax/",
    }
}

/// Адрес страницы для бухгалтеров (задача 159) — в папке страницы языка, как
/// «Купить» и «о налоге». Папка `accountants` — навсегда: на неё ведут
/// реклама и посты, карточка главной (`#accountants`) и подвал.
fn accountants_path(lang: Lang) -> &'static str {
    match lang {
        Lang::Am => "/accountants/",
        Lang::Ru => "/ru/accountants/",
        Lang::En => "/en/accountants/",
    }
}

/// Руководство (задача 128) — страница на трёх языках в папке страницы
/// языка, устроенная, как страница о налоге: ответ сверху, разделы из файла
/// правил ядра, у каждого числа — акт, статья и день сверки, своё описание
/// для поисковиков (`described_page`), превью в чатах (`preview`) и `lastmod`
/// в карте сайта — день сверки правил. Адрес — навсегда и без года: на него
/// ведут поисковики, ИИ-ответы и подвал, а год — только в заголовке.
/// Новое руководство — вариант здесь, его страница в `guide_body` и строки.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Guide {
    /// Сроки ИП на налоге с оборота на год (`guide_year`).
    Deadlines,
    /// Взнос медстраховки ИП с года, с которого его платят помесячно.
    Health,
    /// Как подать расчёт налога с оборота самому (задача 156): шаги по
    /// снимкам кабинета ՊԵԿ ([`CABINET`]). Адрес знает и программа
    /// (`release::filing_path`): её открывают экран «Числа для расчёта»
    /// и шаг «Подача расчёта». Года в заголовке нет: форма та же, пока её
    /// не сменит приказ, а день снимков страница называет.
    File,
    /// Как уплатить налог с оборота (задача 163): единый счёт и шаги по
    /// снимкам кабинета ՊԵԿ и приложения банка ([`PAYING`]). Адрес знает
    /// и программа (`release::paying_path`): её открывает шаг «Уплата
    /// налога», а на сайте — шаг 7 руководства подачи. Года нет, как у него.
    Pay,
    /// Как выписать расчётный документ за услугу в системе ՊԵԿ (задача 162):
    /// файл Kvartik ([`SETTLE_SHOT`]), вход, загрузка черновиком, подпись
    /// и отметка; снимки системы ([`SETTLING`]) — с первой настоящей
    /// загрузки человека. Адрес знает и программа (`release::settling_path`):
    /// её открывает блок расчётного документа в карточке документа. Года нет.
    Settle,
}

impl Guide {
    pub const ALL: [Guide; 5] = [
        Guide::Deadlines,
        Guide::Health,
        Guide::File,
        Guide::Pay,
        Guide::Settle,
    ];

    /// Папка руководства — часть адреса навсегда.
    const fn slug(self) -> &'static str {
        match self {
            Guide::Deadlines => "deadlines",
            Guide::Health => "health-insurance",
            Guide::File => "file-turnover",
            Guide::Pay => "pay-turnover",
            Guide::Settle => "settlement-document",
        }
    }
}

/// Адрес руководства `guide` на языке `lang` от корня сайта —
/// `/deadlines/`, `/ru/deadlines/`, `/en/health-insurance/`: в папке страницы
/// языка, как «Купить» и «о налоге».
pub fn guide_path(lang: Lang, guide: Guide) -> String {
    format!("{}{}/", url(lang), guide.slug())
}

/// Год страницы сроков (задача 128) по дню последней сверки правил
/// `checked`: сверка в ноябре или декабре — следующий год, иначе — тот же.
/// В ноябре ИП ищет уже сроки следующего года, а правила сверки их держат:
/// общий календарь с того же дня идёт по конец следующего года
/// (`tax::calendar`). День — из данных, а не из часов сборки: те же правила —
/// те же байты. Предложение человека; лучшего правила не нашлось — «год,
/// у которого впереди больше сроков» дал бы то же самое, только сложнее.
fn guide_year(checked: Date) -> Option<u16> {
    if checked.month() >= 11 {
        checked.year().checked_add(1)
    } else {
        Some(checked.year())
    }
}

/// Запись медстраховки, о которой руководство «Медстраховка»: та, что
/// действует весь год `year`, и только помесячная (`HealthBy::Month`) —
/// с её числом месяца. Годовой ставки одной суммой страница не описывает:
/// она о взносе, который платят каждый месяц. `None` — такой записи нет.
fn monthly_health(all: &rules::Rules, year: u16) -> Option<(&rules::HealthInsurance, u8)> {
    let rule = rules::for_year(all.health_insurance(), year)?;
    match rule.by {
        rules::HealthBy::Month { due_day } => Some((rule, due_day)),
        rules::HealthBy::Year { .. } => None,
    }
}

/// Пометка под днём срока в таблицах руководств — готовой разметкой. У
/// первого взноса помесячной медстраховки (`deadlines::safe`: день у него
/// — по прочтению программы, без переноса) — «заплатите до …, чтобы не
/// опоздать при любом прочтении закона» и где об этом сказано (`answer`, уже разметкой: на странице
/// медстраховки — словами, в таблице сроков — ссылкой на неё), в согласии
/// с ответом сверху; у остальных — слова переноса ядра (`deadlines::moved`).
/// `full` — и остальные строки ядра под первым взносом (с 0.0.210): что
/// заплатившему в январе нельзя пропускать февральский платёж (задача 185)
/// и о годовой ставке прошлого года. Они — в списке взносов страницы медстраховки, во всю
/// ширину, а в таблице сроков узкий столбец дня вытянули бы в столб текста:
/// там — одна строка со ссылкой на ответ той страницы (решение агента
/// 2026-11-26, Правило 14).
fn row_note(
    lang: Lang,
    deadline: &deadlines::Deadline,
    answer: &str,
    full: bool,
) -> Option<String> {
    let Some(safe) = deadlines::safe(deadline.kind) else {
        return deadlines::moved(lang, deadline.kind, deadline.by_law).map(|words| escape(&words));
    };
    let mut lines = vec![fill(
        &escape(t(lang, Key::GuideHealthFirstSafe)),
        &[&escape(&i18n::date(lang, safe)), answer],
    )];
    if full {
        // Дня у страницы нет — строки ядра все (`deadlines::notes` с `None`),
        // а первая — своя, со ссылкой на ответ.
        lines.extend(
            deadlines::notes(lang, deadline.kind, deadline.by_law, None)
                .iter()
                .skip(1)
                .map(|line| escape(line)),
        );
    }
    Some(lines.join("<br />"))
}

/// Имя руководства — заголовок, имя ссылки (подвал, хлебные крошки)
/// и описание для поисковиков — на языке `lang`, ещё не экранированные.
/// Год — из правил дня сверки `checked`: у сроков — `guide_year`, у
/// медстраховки — год, с которого её запись действует для ИП (`starts`).
/// `None` — дня сверки или записи нет: тогда нет и страницы, и ссылок на неё.
struct GuideName {
    title: String,
    link: String,
    description: String,
}

fn guide_name(lang: Lang, guide: Guide, checked: Option<Date>) -> Option<GuideName> {
    let year = guide_year(checked?)?;
    match guide {
        Guide::File => {
            filing(rules::armenia(), checked?)?;
            Some(GuideName {
                title: t(lang, Key::GuideFileTitle).to_owned(),
                link: t(lang, Key::GuideFileLink).to_owned(),
                description: t(lang, Key::GuideFileDescription).to_owned(),
            })
        }
        Guide::Pay => {
            paying(rules::armenia(), checked?)?;
            Some(GuideName {
                title: t(lang, Key::GuidePayTitle).to_owned(),
                link: t(lang, Key::GuidePayLink).to_owned(),
                description: t(lang, Key::GuidePayDescription).to_owned(),
            })
        }
        Guide::Settle => {
            settling(rules::armenia(), checked?)?;
            Some(GuideName {
                title: t(lang, Key::GuideSettleTitle).to_owned(),
                link: t(lang, Key::GuideSettleLink).to_owned(),
                description: t(lang, Key::GuideSettleDescription).to_owned(),
            })
        }
        Guide::Deadlines => Some(GuideName {
            title: fill(t(lang, Key::GuideDeadlinesTitle), &[&year.to_string()]),
            link: fill(t(lang, Key::GuideDeadlinesLink), &[&year.to_string()]),
            description: fill(
                t(lang, Key::GuideDeadlinesDescription),
                &[&year.to_string()],
            ),
        }),
        Guide::Health => {
            let (rule, due_day) = monthly_health(rules::armenia(), year)?;
            let start = rule.starts.year().to_string();
            Some(GuideName {
                title: fill(t(lang, Key::GuideHealthTitle), &[&start]),
                link: fill(t(lang, Key::GuideHealthLink), &[&start]),
                description: fill(
                    t(lang, Key::GuideHealthDescription),
                    &[
                        &start,
                        &i18n::money(lang, Money::new(rule.monthly, Currency::Amd)),
                        &i18n::month_day(lang, due_day),
                    ],
                ),
            })
        }
    }
}

/// Файл страницы в сборке: её адрес от корня плюс `index.html`.
fn page_file(path: &str) -> String {
    format!("{}index.html", path.trim_start_matches('/'))
}

/// Лендинг в папку сборки `staging`: оформление и скрипт с хэшем в имени,
/// страницы трёх языков и юридические тексты к каждой, `robots.txt`
/// и `sitemap.xml`. Источники — из папки `site`, оформление окна — из `style`,
/// утверждённые тексты — из `legal`, адрес программы — `app` (`/app/`),
/// `calc` — модуль калькулятора в корне (`wasm::calculator`). Файл на месте
/// любого из них — ошибка, а не молча затёртый файл.
///
/// Рядом, в свою папку `accounts`, — накладка с учётной записью покупателя
/// (задача 179, `account.rs`): те же страницы с «Войти» и страница
/// `/account/`. В самом сайте о ней нет ничего — на него накладку кладёт
/// выкладка, когда учётная запись включена. И в папку `check` — строка «это
/// адрес проверки» (`check_address.rs`): её выкладка кладёт только
/// предпросмотрам.
#[allow(clippy::too_many_arguments)]
pub fn write(
    staging: &Path,
    site: &Path,
    style: &Path,
    legal: &Path,
    app: &str,
    calc: &Calc,
    accounts: &Path,
    check: &Path,
) -> Result<String, String> {
    let read = |path: &Path| {
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let css = stylesheet(
        &read(&style.join(TOKENS))?,
        &read(&style.join(FONTS))?,
        &read(&site.join(STYLE))?,
        app,
    )?;
    let js = read(&site.join(SCRIPT))?;
    let css_name = format!("kvartik-site-{}.css", digest([(STYLE, css.as_bytes())]));
    let js_name = format!("kvartik-site-{}.js", digest([(SCRIPT, js.as_bytes())]));
    let checked = rules::armenia().checked();
    let (mut media_files, media) = media(&site.join(MEDIA))?;
    let (mark_files, marks) = marks(&site.join(PAY))?;
    let pictures = media_files.len();
    media_files.extend(mark_files);
    let mut files = Vec::new();
    for (lang, media) in &media {
        files.push((
            page_file(url(*lang)),
            page(
                *lang, &css_name, &js_name, app, calc, media, checked, &marks,
            ),
        ));
    }
    let mut editions = 0;
    let mut guides = 0;
    let mut terms_day = None;
    let mut privacy_day = None;
    for doc in Legal::ALL {
        // Действующая редакция и прежние (задача 93; условия, п. 11) —
        // каждая на трёх языках, и переводы одной редакции держатся друг
        // друга.
        let earlier = doc.earlier();
        for edition in std::iter::once(Edition::Current(earlier))
            .chain(earlier.iter().map(|&day| Edition::Earlier(day)))
        {
            let day = match edition {
                Edition::Current(_) => None,
                Edition::Earlier(day) => Some(day),
            };
            let mut texts = Vec::new();
            for lang in Lang::ALL {
                let name = legal::file_name(doc, lang, day);
                texts.push((lang, legal::parse(&name, &read(&legal.join(&name))?)?));
            }
            let pairs: Vec<(Lang, &legal::Doc)> =
                texts.iter().map(|(lang, text)| (*lang, text)).collect();
            legal::same_shape(&legal::file_name(doc, Lang::Ru, day), &pairs)?;
            if doc == Legal::Terms && day.is_none() {
                agreed(&texts)?;
                refunds(&texts)?;
                terms_day = Some(edition_day(doc, &texts)?);
            }
            if doc == Legal::Privacy && day.is_none() {
                privacy_day = Some(edition_day(doc, &texts)?);
            }
            for (lang, text) in &texts {
                let html = legal_page(
                    *lang, doc, text, edition, &css_name, &js_name, app, checked, &marks,
                );
                let path = match day {
                    None => doc.path(*lang).to_owned(),
                    Some(day) => doc.earlier_path(*lang, day),
                };
                files.push((page_file(&path), html));
            }
            editions += 1;
        }
    }
    let terms_day = terms_day.ok_or("нет действующей редакции условий лицензии")?;
    let privacy_day = privacy_day.ok_or("нет действующей редакции политики")?;
    for lang in Lang::ALL {
        files.push((
            page_file(buy_path(lang)),
            buy_page(lang, &css_name, &js_name, app, checked, &marks, &terms_day),
        ));
        files.push((
            page_file(&order_path(lang)),
            order_page(lang, &css_name, &js_name, app, checked, &marks),
        ));
        files.push((
            page_file(feedback_path(lang)),
            feedback_page(lang, &css_name, &js_name, app, checked, &marks),
        ));
        files.push((
            page_file(accountants_path(lang)),
            accountants_page(lang, &css_name, &js_name, app, checked, &marks),
        ));
        files.push((
            page_file(tax_path(lang)),
            tax_page(lang, &css_name, &js_name, app, checked, &marks),
        ));
        files.push((
            missing_file(lang),
            missing_page(lang, &css_name, &js_name, app, checked, &marks),
        ));
        let own = media
            .iter()
            .find(|(of, _)| *of == lang)
            .map(|(_, own)| own)
            .ok_or_else(|| format!("нет медиа страницы {lang:?}"))?;
        for guide in Guide::ALL {
            if let Some(html) =
                guide_page(lang, guide, &css_name, &js_name, app, checked, own, &marks)
            {
                files.push((page_file(&guide_path(lang, guide)), html));
                guides += 1;
            }
        }
    }
    let overlay = account::overlay(
        &files,
        site,
        &css_name,
        &js_name,
        app,
        checked,
        &marks,
        &privacy_day,
    )?;
    let notices = check_address::file(&files, &overlay)?;
    files.push(("robots.txt".to_owned(), robots()));
    files.push(("sitemap.xml".to_owned(), sitemap(checked)));
    files.push((format!("{INDEXNOW_KEY}.txt"), INDEXNOW_KEY.to_owned()));
    files.push((css_name, css));
    files.push((js_name, js));
    let names = files
        .iter()
        .map(|(name, _)| name)
        .chain(media_files.iter().map(|(name, _)| name));
    if let Some(name) = names.into_iter().find(|name| staging.join(name).exists()) {
        return Err(format!(
            "{}: файл корня лёг бы на файл лендинга",
            staging.join(name).display()
        ));
    }
    let bytes = files.iter().map(|(name, text)| (name, text.as_bytes()));
    for (name, bytes) in bytes.chain(
        media_files
            .iter()
            .map(|(name, bytes)| (name, bytes.as_slice())),
    ) {
        put_file(&staging.join(name), bytes)?;
    }
    // Папки накладки и строки адреса проверки — только их: прежняя сборка
    // в них — стереть, иначе выкладка увезла бы и прежние файлы.
    for folder in [accounts, check] {
        if folder.exists() {
            fs::remove_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        }
    }
    for (name, text) in &overlay {
        put_file(&accounts.join(name), text.as_bytes())?;
    }
    put_file(&check.join(check_address::FILE), notices.as_bytes())?;
    Ok(format!(
        "лендинг: страниц {}, «Купить» {}, заказа {}, отзывов {}, для бухгалтеров {}, о налоге {}, «не найдено» {}, руководств {guides}, юридических текстов {}, снимков и роликов {pictures}, логотипов {}, накладка учётной записи: {} файлов в {}, строка адреса проверки в {}",
        Lang::ALL.len(),
        Lang::ALL.len(),
        Lang::ALL.len(),
        Lang::ALL.len(),
        Lang::ALL.len(),
        Lang::ALL.len(),
        Lang::ALL.len(),
        editions * Lang::ALL.len(),
        MARKS.len(),
        overlay.len(),
        accounts.display(),
        check.display()
    ))
}

/// Записать файл сборки, заведя его папку.
fn put_file(target: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    }
    fs::write(target, bytes).map_err(|error| format!("{}: {error}", target.display()))
}

/// Какая редакция юридического текста на странице (задача 93; условия,
/// п. 11): действующая называет прежние днями ссылками, а прежняя говорит,
/// что она прежняя, и ведёт на действующую. Прежнюю поисковики не
/// показывают (`noindex`, и в карте сайта её нет): искавший условия должен
/// найти действующие, а прочесть свои — по ссылке.
#[derive(Clone, Copy)]
enum Edition {
    /// Действующая; дни прежних редакций — от новой к старой.
    Current(&'static [Date]),
    /// Прежняя редакция этого дня.
    Earlier(Date),
}

/// Слова согласия, которые просит написать страница «Купить»
/// (`Key::BuyAccept`), — в условиях лицензии того же языка (п. 2.1), иначе
/// сборка останавливается: покупатель написал бы согласие с редакцией,
/// которой на сайте нет. `terms` — разобранные условия трёх языков.
fn agreed(terms: &[(Lang, legal::Doc)]) -> Result<(), String> {
    for (lang, text) in terms {
        let words = t(*lang, Key::BuyAccept);
        if !legal::contains(text, words) {
            return Err(format!(
                "{}.{}.md: нет слов согласия «{words}», которые просит написать страница «Купить» — \
                 новая редакция условий? Тогда и новые слова в Key::BuyAccept (crates/core/src/i18n/)",
                Legal::Terms.name(),
                lang.code()
            ));
        }
    }
    Ok(())
}

/// День действующей редакции текста `doc` — `ГГГГ-ММ-ДД` из строки редакции
/// русского текста («Редакция от 01.12.2026»): у условий его шлёт в заказе
/// форма оплаты (`data-terms`), у политики — регистрация покупателя
/// (`data-privacy`, `account.rs`), а функция сайта принимает только редакцию,
/// что на сайте (`TERMS` и `PRIVACY` в `_worker.js`; ту же строку сверяет
/// тест `crates/app/tests/server.rs`). Нет дня — сборка останавливается.
fn edition_day(doc: Legal, texts: &[(Lang, legal::Doc)]) -> Result<String, String> {
    let edition = texts
        .iter()
        .filter(|(lang, _)| *lang == Lang::Ru)
        .flat_map(|(_, doc)| doc.blocks.iter())
        .find_map(|block| match block {
            legal::Block::Edition(text) => Some(text.as_str()),
            _ => None,
        });
    // По байтам: в строке редакции армянские и русские буквы, а день — ASCII.
    let day = edition.and_then(|text| {
        text.as_bytes().windows(10).find_map(|piece| {
            let shape = piece.iter().enumerate().all(|(at, byte)| match at {
                2 | 5 => *byte == b'.',
                _ => byte.is_ascii_digit(),
            });
            shape.then(|| {
                let part = |range: std::ops::Range<usize>| {
                    String::from_utf8_lossy(&piece[range]).into_owned()
                };
                format!("{}-{}-{}", part(6..10), part(3..5), part(0..2))
            })
        })
    });
    day.ok_or_else(|| {
        format!(
            "{}.ru.md: в строке редакции {edition:?} нет дня ДД.ММ.ГГГГ — его шлёт форма сайта",
            doc.name()
        )
    })
}

/// Раздел о возврате денег (`REFUND_SECTION`) — в условиях каждого языка,
/// иначе сборка останавливается: ссылка «Возврат» на «Купить» вела бы мимо
/// него (задача 90). `terms` — разобранные условия трёх языков.
fn refunds(terms: &[(Lang, legal::Doc)]) -> Result<(), String> {
    for (lang, text) in terms {
        if !legal::has_section(text, REFUND_SECTION) {
            return Err(format!(
                "{}.{}.md: нет раздела {REFUND_SECTION}, на который ведёт ссылка «Возврат» страницы «Купить» — \
                 новая нумерация условий? Тогда и REFUND_SECTION (crates/sw/src/landing.rs)",
                Legal::Terms.name(),
                lang.code()
            ));
        }
    }
    Ok(())
}

/// Оформление лендинга одним файлом: переменные, шрифты, свои правила —
/// в этом порядке, как у окна (`crates/app/index.html`). Адреса шрифтов —
/// на файлы программы. Адрес, который сборка не узнала, — ошибка, а не
/// системный шрифт вместо своего, о котором браузер промолчал бы
/// (Правило 4).
fn stylesheet(tokens: &str, fonts: &str, landing: &str, app: &str) -> Result<String, String> {
    let all = fonts.matches("url(").count();
    let known = fonts.matches(FONT_URL).count();
    if all == 0 || all != known {
        return Err(format!(
            "{FONTS}: адресов шрифтов {all}, из них вида {FONT_URL}…\") — {known}, а сборка лендинга \
             переписывает только их (crates/sw/src/landing.rs)"
        ));
    }
    let fonts = fonts.replace(FONT_URL, &format!("url(\"{app}fonts/"));
    Ok(uncommented(&format!("{tokens}\n{fonts}\n{landing}")))
}

/// Стили сайта без комментариев (задача 173): причины правил живут
/// в исходных `tokens.css` и `landing.css`, а на сайт шли целиком — больше
/// половины файла, который держит первый текст каждой страницы (замер
/// задачи 173: 105,8 КБ, 27,6 КБ после brotli, а без комментариев — 51,4
/// и 9,9). Строки в кавычках — как есть: `/*` в них — не комментарий.
/// Пустые строки, оставшиеся от комментариев, уходят тоже.
fn uncommented(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut chars = css.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(c) = chars.next() {
        if let Some(open) = quote {
            out.push(c);
            if c == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if c == open {
                quote = None;
            }
        } else if c == '"' || c == '\'' {
            quote = Some(c);
            out.push(c);
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut last = ' ';
            for inner in chars.by_ref() {
                if last == '*' && inner == '/' {
                    break;
                }
                last = inner;
            }
        } else {
            out.push(c);
        }
    }
    let mut lines: Vec<&str> = out.lines().filter(|line| !line.trim().is_empty()).collect();
    lines.push("");
    lines.join("\n")
}

/// Калькулятор (задача 34): форма — готовым HTML, а считает её wasm
/// `calc`, который скрипт лендинга грузит при первом касании формы
/// (`site/landing.js`). Без wasm форма видна, но не считает. Имена полей —
/// те, что разбирает ядро (`tax::example::Raw`), имена строк и гражданства —
/// как в данных (`example::kind_id`, `residency_id`). Поля, которые нужны не
/// всегда, спрятаны, пока ответ ядра не попросит их (`Fields`), а ошибки
/// поля и слова о загрузке лежат в разметке: свои тексты скрипту не нужны.
/// Ссылки в программу — с `data-handoff`: по нажатию скрипт отдаёт поля wasm,
/// и тот оставляет программе введённое (`example::handoff`).
fn calculator(lang: Lang, calc: &Calc, app: &str) -> String {
    let text = |key: Key| escape(t(lang, key));
    let choose = format!("<option value=\"\">{}</option>", text(Key::NotChosen));
    let mut kinds = String::new();
    for kind in example::KINDS {
        kinds.push_str(&format!(
            "<option value=\"{}\">{}</option>",
            escape(&example::kind_id(kind)),
            text(turnover::kind_key(kind))
        ));
    }
    // Гражданство — сегментами (задача 173, стр. 7): то же поле `residency`
    // с теми же значениями, одним касанием вместо списка; не выбрано —
    // пустое значение, как «Не выбрано» прежнего списка.
    let mut residencies = String::new();
    for (residency, key) in example::RESIDENCIES.into_iter().zip([
        Key::ResidencyCitizen,
        Key::ResidencyForeignWithStatus,
        Key::ResidencyForeignWithoutStatus,
    ]) {
        residencies.push_str(&format!(
            "              <label><input type=\"radio\" name=\"residency\" value=\"{}\" aria-describedby=\"calc-residency-error\" /><span>{}</span></label>\n",
            escape(&example::residency_id(residency)),
            text(key)
        ));
    }
    let yes_no = format!(
        "{choose}<option value=\"yes\">{}</option><option value=\"no\">{}</option>",
        text(Key::Yes),
        text(Key::No)
    );
    // Поле: подпись, само поле и место для ошибки под ним, связанное с полем
    // для экранного диктора. `optional` — поле спрятано, пока не нужно.
    let field = |name: &str, label: Key, control: String, optional: bool| {
        let hidden = if optional {
            format!(" data-field=\"{name}\" hidden")
        } else {
            String::new()
        };
        format!(
            "          <label class=\"field\"{hidden}>\n            <span>{}</span>\n            {control}\n            \
             <span class=\"error\" id=\"calc-{name}-error\" data-error=\"{name}\" hidden></span>\n          </label>\n",
            text(label)
        )
    };
    let input = |name: &str, mode: &str, extra: &str| {
        format!(
            "<input name=\"{name}\" inputmode=\"{mode}\" autocomplete=\"off\"{extra} \
             aria-describedby=\"calc-{name}-error\" />"
        )
    };
    let select = |name: &str, options: &str| {
        format!("<select name=\"{name}\" aria-describedby=\"calc-{name}-error\">{options}</select>")
    };
    let mut fields = String::new();
    fields.push_str(&field(
        "kind",
        Key::StepActivity,
        select("kind", &kinds),
        false,
    ));
    fields.push_str(&field(
        "turnover",
        Key::CalcTurnover,
        input("turnover", "decimal", ""),
        false,
    ));
    fields.push_str(&field(
        "expenses",
        Key::CalcExpenses,
        input("expenses", "decimal", ""),
        true,
    ));
    fields.push_str(&field(
        "birth",
        Key::BirthYear,
        input("birth", "numeric", " maxlength=\"4\""),
        false,
    ));
    fields.push_str(&format!(
        "          <fieldset class=\"field segments\">\n            <legend>{}</legend>\n            <div class=\"segmented\">\n{residencies}            </div>\n            \
         <span class=\"error\" id=\"calc-residency-error\" data-error=\"residency\" hidden></span>\n          </fieldset>\n",
        text(Key::ProfileResidency)
    ));
    fields.push_str(&field(
        "pension",
        Key::PensionJoined,
        select("pension", &yes_no),
        true,
    ));
    fields.push_str(&field(
        "resident",
        Key::ResidentQuestion,
        select("resident", &yes_no),
        true,
    ));
    format!(
        r#"      <section class="card calc" aria-labelledby="calc" data-module="/{module}" data-wasm="/{wasm}">
        <h2 id="calc">{title}</h2>
        <p>{about}</p>
        <div class="fields">
{fields}        </div>
        <div class="outcome">
        <div class="result" aria-live="polite" data-show="{show}">
          <p class="note">{prompt}</p>
        </div>
        <p class="note" data-state="loading" hidden>{loading}</p>
        <p class="note" data-state="failed" role="alert" hidden>{failed}</p>
        <p class="actions"><a class="button" href="{link}" data-handoff><span class="label">{open}</span></a></p>
        <p class="hint">{handoff}</p>
        </div>
      </section>
"#,
        show = text(Key::CalcShow),
        module = escape(calc.module),
        wasm = escape(calc.wasm),
        title = text(Key::CalcTitle),
        about = text(Key::CalcAbout),
        prompt = text(Key::CalcPrompt),
        loading = text(Key::PartLoading),
        failed = text(Key::CalcFailed),
        open = text(Key::CalcMove),
        handoff = text(Key::CalcHandoffHint),
        link = app_link(app, lang),
    )
}

/// Адрес ссылки «Открыть Kvartik» со страницы языка `lang` — с языком
/// страницы строкой запроса: `/app/?lang=ru` (полный прогон 2026-11-10,
/// п. 11). Экран первого запуска открывается на нём, а запоминает язык
/// человек — «Продолжить» или переключатель (`ui/lang.rs`); выбравшему
/// язык раньше строка ничего не меняет. Страницу программы со строкой
/// запроса отдают и хостинг, и service worker (`ignoreSearch` у переходов,
/// `crates/app/public/sw.js`).
fn app_link(app: &str, lang: Lang) -> String {
    format!("{app}?lang={}", lang.code())
}

/// Страница языка `lang`. `css` и `js` — имена файлов оформления и скрипта
/// в корне, `app` — адрес программы, `calc` — модуль калькулятора, `media` —
/// снимки и ролик её языка, `checked` — день последней сверки правил: нет
/// его — нет и строки о нём. Снимки — после карточек «Что умеет Kvartik»:
/// сразу под первым экраном Chrome качал их вместе со страницей (ленивая
/// картинка ближе ~1250 точек к окну грузится сразу), и открытый лендинг
/// весил 432 КБ вместо 128 (замер задачи 119), а ниже их качает тот, кто
/// долистал. Ближе к концу (задача 134) — доверие и деньги: «Где ваши
/// данные», ключи с ценами и «Вопросы»; вопросы — ещё и в описании для
/// поисковиков (`described`), теми же словами.
///
/// Первый экран (задача 173, стр. 6 «Kvartik Night»): метка «для кого» над
/// заголовком — вместо первой фразы под ним, — «Открыть Kvartik» и письмо
/// о пробном ключе (`trial_mail`, то же, что у «Месяца бесплатно»), а под
/// кнопками — три обещания значками. Первые документы и пробный ключ — в
/// «Месяце бесплатно» рядом и под ценами: на первом экране их больше нет.
/// Под карточками «Месяца бесплатно» — квартал примера (`quarter_look`).
#[allow(clippy::too_many_arguments)]
fn page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    calc: &Calc,
    media: &Media,
    checked: Option<Date>,
    marks: &[Picture],
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let own = url(lang);
    let mut features = String::new();
    for (title, about) in FEATURES {
        features.push_str(&format!(
            "          <li data-tilt>\n            <h3>{}</h3>\n            <p>{}</p>\n          </li>\n",
            text(title),
            text(about)
        ));
    }
    let title = text(Key::LandingTitle);
    let description = text(Key::LandingDescription);
    let faq = landing_faq(lang, checked);
    let meta = format!(
        "    <meta name=\"description\" content=\"{description}\" />\n{}{}",
        preview(lang, &title, &description, own, app),
        described(lang, app, &faq),
    );
    format!(
        r#"{head}  <body>
{top}    <main id="main">
      <section class="hero">
        <p class="kicker">{kicker_icon}<span>{kicker}</span></p>
        <h1>{headline}</h1>
        <p class="lead">{lead}</p>
        <p class="actions"><a class="button" href="{link}" data-handoff><span class="label">{open}</span></a> <a class="button secondary" href="{mail}"><span class="label">{month}</span></a></p>
        <ul class="promises">
          <li>{shield}<span>{local}</span></li>
          <li>{check}<span>{no_sign_up}</span></li>
          <li>{offline_icon}<span>{offline}</span></li>
        </ul>
      </section>
{offers}{quarter}{calculator}      <section aria-labelledby="features">
        <h2 id="features">{features_title}</h2>
        <ul class="cards">
{features}        </ul>
      </section>
{look}      <section class="card" aria-labelledby="tax" data-tilt>
        <h2 id="tax">{tax_title}</h2>
        <p>{tax_text}</p>
        <p class="actions"><a class="button secondary" href="{tax_link}"><span class="label">{tax_open}</span></a></p>
{filing}      </section>
      <section class="card" aria-labelledby="calendar" data-tilt>
        <h2 id="calendar">{calendar_title}</h2>
        <p>{calendar_text}</p>
{subscription}      </section>
      <section class="card" aria-labelledby="fit" data-tilt>
        <h2 id="fit">{fit_title}</h2>
        <p>{fit_text}</p>
        <p class="actions"><a class="button" href="{link}" data-handoff><span class="label">{open}</span></a></p>
      </section>
{data}{price}      <section aria-labelledby="faq">
{questions}      </section>
{author}    </main>
{footer}  </body>
</html>
"#,
        head = head(lang, &title, url, &meta, css, js),
        top = top(lang, app, checked, url),
        footer = footer(lang, app, checked, marks),
        offers = offers(lang),
        quarter = quarter_look(lang),
        calculator = calculator(lang, calc, app),
        look = look(lang, media),
        link = app_link(app, lang),
        price = plans(lang),
        data = data(lang),
        questions = faq_html(lang, &faq),
        author = author(lang),
        headline = text(Key::WelcomeHeadline),
        lead = text(Key::LandingLead),
        open = text(Key::LandingOpen),
        kicker_icon = glyph(ICON_PERCENT, ""),
        kicker = text(Key::LandingKicker),
        mail = escape(&trial_mail(lang)),
        month = text(Key::LandingFreeWrite),
        shield = glyph(ICON_SHIELD, ""),
        local = text(Key::LandingPromiseLocal),
        check = glyph(ICON_CHECK, ""),
        no_sign_up = text(Key::LandingPromiseNoSignUp),
        offline_icon = glyph(ICON_OFFLINE, ""),
        offline = text(Key::LandingPromiseOffline),
        features_title = text(Key::LandingFeaturesTitle),
        calendar_title = text(Key::LandingCalendarTitle),
        calendar_text = text(Key::LandingCalendarText),
        subscription = subscription(lang),
        fit_title = text(Key::LandingFitTitle),
        fit_text = text(Key::LandingFitText),
        tax_title = text(Key::TaxPageLink),
        tax_text = text(Key::LandingTaxPage),
        tax_open = text(Key::LandingTaxPageOpen),
        tax_link = tax_path(lang),
        filing = filing_button(lang, checked),
    )
}

/// Кнопка руководства подачи (задача 156) — в карточке страницы о налоге на
/// лендинге и под сроками страницы о налоге: оно о том, что делать к сроку.
/// Нет руководства — нет и кнопки.
fn filing_button(lang: Lang, checked: Option<Date>) -> String {
    guide_name(lang, Guide::File, checked)
        .map(|name| {
            format!(
                "        <p class=\"actions\"><a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a></p>\n",
                guide_path(lang, Guide::File),
                escape(&name.link)
            )
        })
        .unwrap_or_default()
}

/// Страница юридического текста `doc` на языке `lang` — рядом со страницей
/// языка: та же шапка, оформление и подвал, а языки ведут к тому же тексту
/// той же редакции на другом языке. Описания для поисковиков нет — его
/// заменит сам текст. Какая это редакция и куда от неё вести — `edition`.
#[allow(clippy::too_many_arguments)]
fn legal_page(
    lang: Lang,
    doc: Legal,
    text: &legal::Doc,
    edition: Edition,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
) -> String {
    let path = move |other: Lang| match edition {
        Edition::Current(_) => doc.path(other).to_owned(),
        Edition::Earlier(day) => doc.earlier_path(other, day),
    };
    let (meta, before, after) = match edition {
        Edition::Current([]) => (String::new(), String::new(), String::new()),
        Edition::Current(earlier) => {
            let links: Vec<String> = earlier
                .iter()
                .map(|&day| {
                    format!(
                        "<a href=\"{}\">{}</a>",
                        doc.earlier_path(lang, day),
                        escape(&i18n::date(lang, day))
                    )
                })
                .collect();
            let after = format!(
                "        <p class=\"editions\">{} {}</p>\n",
                escape(t(lang, Key::LegalEditions)),
                links.join(", ")
            );
            (String::new(), String::new(), after)
        }
        Edition::Earlier(_) => (
            "    <meta name=\"robots\" content=\"noindex\" />\n".to_owned(),
            format!(
                "        <p class=\"edition-note\">{} <a href=\"{}\">{}</a></p>\n",
                escape(t(lang, Key::LegalOldEdition)),
                doc.path(lang),
                escape(t(lang, Key::LegalCurrentEdition))
            ),
            String::new(),
        ),
    };
    format!(
        "{head}  <body>\n{top}    <main id=\"main\">\n      <article class=\"legal\">\n{before}{body}{after}      </article>\n    </main>\n{footer}  </body>\n</html>\n",
        head = head(lang, &escape(&text.title), path, &meta, css, js),
        top = top(lang, app, checked, path),
        body = legal::html(text, escape),
        footer = footer(lang, app, checked, marks),
    )
}

/// Пробный ключ словами — «Первые 3 документа у каждого ИП — без ключа,
/// а пробный ключ на 30 дней — бесплатно…» (задачи 113 и 135), — числа из
/// ядра (`license::FREE_DOCUMENTS`, `TRIAL_KEY_DAYS`), экранирован.
fn trial(lang: Lang) -> String {
    escape(&trial_text(lang))
}

/// То же, что `trial`, не экранировано: для ответа «Вопросов» (задача 134).
fn trial_text(lang: Lang) -> String {
    fill(
        t(lang, Key::WelcomeTrial),
        &[&free_documents(lang), &days(lang, TRIAL_KEY_DAYS)],
    )
}

/// «30 дней» — число дней словами языка; не экранировано.
fn days(lang: Lang, count: i32) -> String {
    let count = u64::from(count.unsigned_abs());
    fill(
        plural(lang, count, Key::DaysOne, Key::DaysFew, Key::DaysMany),
        &[&count.to_string()],
    )
}

/// Карточка копии «Где ваши данные» (задача 134): пароль — раз в столько
/// дней, напоминание — через столько дней без копии, числа из ядра;
/// не экранировано.
fn backup_text(lang: Lang) -> String {
    fill(
        t(lang, Key::LandingDataBackupText),
        &[
            &days(lang, CHECK_AFTER_DAYS),
            &days(lang, REMIND_AFTER_DAYS),
        ],
    )
}

/// «3 документа» — первые документы без ключа (задача 135), число из ядра
/// (`license::FREE_DOCUMENTS`); не экранировано.
fn free_documents(lang: Lang) -> String {
    let count = FREE_DOCUMENTS as u64;
    fill(
        plural(
            lang,
            count,
            Key::DocumentsOne,
            Key::DocumentsFew,
            Key::DocumentsMany,
        ),
        &[&count.to_string()],
    )
}

/// Письмо пробного ключа ИП с сайта (задача 159): тема и строки письма
/// программы (`TrialMailSubject`, `TrialMailBody`) — ՀՎՀՀ и имя пустые, их
/// впишет человек, — а под ними «Откуда вы узнали о Kvartik:» (`TrialMailSource`)
/// перед словами согласия (`BuyAccept`): пробный ключ — тот же договор
/// (условия, п. 3). «Откуда» — только строкой письма, без меток в адресе
/// (Правило 13). Адрес `mailto:`, не экранирован.
fn trial_mail(lang: Lang) -> String {
    let below = format!(
        "{}\n\n{}",
        t(lang, Key::TrialMailSource),
        t(lang, Key::BuyAccept)
    );
    mailto(
        t(lang, Key::TrialMailSubject),
        &fill(t(lang, Key::TrialMailBody), &["", "", &below]),
    )
}

/// Письмо пробного ключа «Pro» бухгалтеру (задача 159): ՀՎՀՀ — если есть
/// (условия, п. 3: бухгалтеру «Pro» можно и без него), имя или название,
/// сколько ИП он ведёт, куда прислать ключ, «откуда узнали» и слова
/// согласия. Адрес `mailto:`, не экранирован.
fn accountants_mail(lang: Lang) -> String {
    let pro = t(lang, Key::PlanPro);
    mailto(
        &fill(t(lang, Key::AccountantsMailSubject), &[pro]),
        &fill(
            t(lang, Key::AccountantsMailBody),
            &[pro, t(lang, Key::TrialMailSource), t(lang, Key::BuyAccept)],
        ),
    )
}

/// «Месяц бесплатно» на главной (задача 159; решение человека 2026-12-07):
/// реклама до оплаты картой ведёт сюда — ИП к пробному ключу письмом
/// продавцу (`trial_mail`), бухгалтера — на его страницу
/// (`accountants_path`). Сразу под первым экраном: пришедший по рекламе
/// видит предложение, не листая. Две карточки, как ключи (`plans`): на
/// телефоне одна под другой, с 48rem — рядом (`.offers` в `site/landing.css`).
/// Якоря `#free` и `#accountants` — навсегда: на них ведут реклама, посты
/// и руководство подачи. Числа — из ядра (`TRIAL_KEY_DAYS`, `FREE_DOCUMENTS`,
/// `PRO_SEATS`), как у первого экрана, и обещано только то, что в условиях
/// (п. 3): ключ присылает продавец в течение рабочего дня, один раз на ՀՎՀՀ.
/// С задачи 173 (стр. 6) как получить — галочками, а кнопка — «Написать
/// продавцу»: «Получить месяц бесплатно» с тем же письмом — у первого экрана.
fn offers(lang: Lang) -> String {
    let text = |key: Key| escape(t(lang, key));
    let pro = t(lang, Key::PlanPro);
    format!(
        r#"      <div class="offers">
      <section class="card" aria-labelledby="free" data-tilt>
        <h2 id="free">{free_title}</h2>
        <p>{free_text}</p>
{checks}        <p class="actions"><a class="button" href="{mail}"><span class="label">{write}</span></a></p>
      </section>
      <section class="card" aria-labelledby="accountants" data-tilt>
        <h2 id="accountants">{accountants_title}</h2>
        <p>{accountants_text}</p>
        <p class="actions"><a class="button secondary" href="{accountants}"><span class="label">{accountants_open}</span></a></p>
      </section>
      </div>
"#,
        free_title = text(Key::LandingFreeTitle),
        free_text = escape(&fill(
            t(lang, Key::LandingFreeText),
            &[&days(lang, TRIAL_KEY_DAYS), &free_documents(lang)]
        )),
        checks = checks(&[
            text(Key::LandingFreeDay),
            text(Key::LandingFreeOnce),
            text(Key::LandingFreeNoCard),
        ]),
        mail = escape(&trial_mail(lang)),
        write = text(Key::LicenseTrialKeyWrite),
        accountants_title = escape(&fill(t(lang, Key::LandingAccountantsTitle), &[pro])),
        accountants_text = escape(&fill(
            t(lang, Key::LandingAccountantsText),
            &[pro, &PRO_SEATS.to_string()]
        )),
        accountants = accountants_path(lang),
        accountants_open = text(Key::AccountantsLink),
    )
}

/// Галочки карточки (задача 173): слова — уже экранированные — пунктами
/// списка, галочка — значком окна (`ICON_CHECK`), диктору — только слова.
fn checks(items: &[String]) -> String {
    let mut out = String::from("        <ul class=\"checks\">\n");
    for item in items {
        out.push_str(&format!(
            "          <li>{}<span>{item}</span></li>\n",
            glyph(ICON_CHECK, "")
        ));
    }
    out.push_str("        </ul>\n");
    out
}

/// «Так выглядит квартал в Kvartik» (задача 173, стр. 6): четыре карточки
/// с числами примера ядра — того же, что у страницы о налоге (`TAX_EXAMPLE`,
/// `example::example` в день сверки правил), — налог квартала со ставкой
/// и строкой налога, доход квартала, ждут оплаты и срок расчёта по записи
/// `turnover_due` — днём по закону, без года (`deadlines::turnover`).
/// У «Ждут оплаты» числа нет: счетов в примере нет, а выдуманное сайт не
/// показывает. Не из дизайна и рост к прошлому кварталу (в примере оборот
/// каждого квартала тот же), и «дней до срока» (страница — готовый HTML,
/// счёт устарел бы назавтра), и просроченный счёт (решение человека
/// 2026-12-13: в образцах — живой квартал). Метка «пример» — Правило 2,
/// «Образец назван образцом»; ссылка — к снимкам программы (`#look`).
/// Правил дня или срока нет — нет и блока.
fn quarter_look(lang: Lang) -> String {
    let text = |key: Key| escape(t(lang, key));
    let Some(today) = example::today(None) else {
        return String::new();
    };
    let (kind, turnover, residency, born) = TAX_EXAMPLE;
    let got = example::example(
        &example::Input {
            kind,
            turnover,
            expenses: 0,
            birth_year: Some(born),
            residency: Some(residency),
            pension_joined: None,
            resident: None,
        },
        today,
    );
    let quarter = got.quarter.quarter;
    let (Some(tax), Some(line), Some(due)) = (
        got.quarter.known(),
        got.quarter.lines.first(),
        deadlines::turnover(quarter),
    ) else {
        return String::new();
    };
    let money = |drams: i64| escape(&i18n::money(lang, Money::new(drams, Currency::Amd)));
    let card = |icon: &str, name: String, value: String, note: String| {
        let note = if note.is_empty() {
            note
        } else {
            format!("            <p class=\"note\">{note}</p>\n")
        };
        format!(
            "          <li>\n            <p class=\"stat-name\">{}<span>{name}</span></p>\n{value}{note}          </li>\n",
            glyph(icon, "")
        )
    };
    let value = |sum: String, badge: Option<String>| {
        let badge = badge
            .map(|badge| format!(" <span class=\"badge\">{badge}</span>"))
            .unwrap_or_default();
        format!("            <p class=\"stat\"><span>{sum}</span>{badge}</p>\n")
    };
    let cards = [
        card(
            ICON_PERCENT,
            escape(&fill(
                t(lang, Key::LandingQuarterTax),
                &[&i18n::quarter_mark(lang, quarter.number())],
            )),
            value(
                money(tax),
                Some(escape(&i18n::percent(
                    lang,
                    i64::from(line.rate.hundredths()),
                ))),
            ),
            text(turnover::kind_key(line.kind)),
        ),
        card(
            ICON_UP,
            text(Key::LandingQuarterIncome),
            value(money(line.income), None),
            text(Key::LandingQuarterIncomeNote),
        ),
        // Числа нет — слова стоят на его месте, а не мелко под пустым.
        card(
            ICON_CLOCK,
            text(Key::HomeAwaiting),
            format!(
                "            <p class=\"stat words\">{}</p>\n",
                text(Key::LandingQuarterWaitingNote)
            ),
            String::new(),
        ),
        card(
            ICON_CALENDAR,
            text(Key::LandingQuarterDue),
            // По-армянски «20-ը» — неразрывным дефисом: в узкой карточке
            // телефона строка рвалась после дефиса (`pitfalls/css.md`).
            value(
                escape(
                    &i18n::deadline_day(lang, due.by_law.month(), due.by_law.day())
                        .replace('-', "\u{2011}"),
                ),
                None,
            ),
            text(Key::LandingQuarterDueNote),
        ),
    ]
    .concat();
    format!(
        r##"      <section class="quarter" aria-labelledby="quarter">
        <div class="head">
          <h2 id="quarter">{title} <span class="tag">{example}</span></h2>
          <a href="#look">{look}{forward}</a>
        </div>
        <ul class="stats">
{cards}        </ul>
      </section>
"##,
        title = text(Key::LandingQuarterTitle),
        example = text(Key::LandingQuarterExample),
        look = text(Key::LandingLookTitle),
        forward = glyph(ICON_FORWARD, ""),
    )
}

/// Описание программы для поисковиков (задача 118) — JSON-LD по словарю
/// schema.org у страницы языка `lang`: программа (`SoftwareApplication`) —
/// имя, страница, описание, языки, что умеет, ключи «Стандарт» и «Pro»
/// с ценами и страницей «Купить» — и продавец (`Organization`): имя, сайт,
/// значок, почта. Текст — из таблицы строк, числа — из ядра (цены
/// `release::PRICE` и `PRO_PRICE`, валюта — её кодом в данных), как у
/// видимой страницы: описание не обещает того, чего на ней нет.
///
/// Звёзд в выдаче Google это не даёт: карточке программы ему нужны ещё
/// оценки или отзывы (`aggregateRating` или `review`; Search Central,
/// «Software App structured data», сверено 2026-11-22), а выдумывать их
/// нельзя. Зато поисковики и ИИ-ответы читают, что это за программа, сколько
/// стоит и кто продаёт, — не угадывая по тексту.
///
/// Блок данных, а не скрипт: браузер его не исполняет, и CSP его не касается
/// (шапка файла). `<`, `>` и `&` — escape-последовательностями JSON: строка
/// таблицы не закроет элемент `</script>` и не станет разметкой
/// (Правило 13). Ключи serde_json кладёт по алфавиту — те же байты на
/// каждой сборке.
///
/// И вопросы страницы (`FAQPage`, задача 134) — только видимые на ней, теми
/// же словами (`Faq::text`). Раскрывающихся ответов в выдаче Google это не
/// даёт: их он не показывает с 2026-05-07 (Search Central, «FAQPage», сверено
/// 2026-11-30), — а Bing и ИИ-ответы читают вопросы и ответы, не угадывая
/// по разметке.
fn described(lang: Lang, app: &str, faq: &[Faq]) -> String {
    let questions: Vec<serde_json::Value> = faq
        .iter()
        .map(|item| {
            serde_json::json!({
                "@type": "Question",
                "name": t(lang, item.question),
                "acceptedAnswer": { "@type": "Answer", "text": item.text(lang) },
            })
        })
        .collect();
    let offer = |tariff: Tariff| {
        serde_json::json!({
            "@type": "Offer",
            "name": fill(t(lang, Key::BuyPlan), &[tariff.name(lang)]),
            "price": tariff.price().minor().to_string(),
            "priceCurrency": tariff.price().currency(),
            "url": format!("{SITE}{}", buy_path(lang)),
        })
    };
    let data = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "SoftwareApplication",
                "@id": format!("{SITE}/#app"),
                "name": t(lang, Key::AppName),
                "url": format!("{SITE}{}", url(lang)),
                "description": t(lang, Key::LandingDescription),
                "applicationCategory": "BusinessApplication",
                "operatingSystem": "Web",
                "inLanguage": Lang::ALL.map(Lang::code),
                "image": icon(app),
                "featureList": FEATURES.map(|(title, _)| t(lang, title)),
                "offers": [offer(Tariff::Standard), offer(Tariff::Pro)],
                "publisher": { "@id": seller_id() },
            },
            seller(lang, app),
            {
                "@type": "FAQPage",
                "@id": format!("{SITE}{}#faq", url(lang)),
                "inLanguage": lang.code(),
                "mainEntity": questions,
            },
        ],
    });
    data_block(&data)
}

/// Продавец в данных для поисковиков (`Organization`) — один у страниц
/// языков и страниц о налоге (задача 126): имя, сайт, значок, почта ядра,
/// а с задачи 90 — телефон, тот же, что в подвале, и из адреса — только
/// город и страна. Адрес целиком банк требует на странице, а не в разметке:
/// там его видит человек в строке о продавце (`Key::Seller`), а из JSON-LD
/// машины легче всего берут полный домашний адрес и связывают его с именем
/// продавца (решение человека 2026-11-26). Адрес `@id` — один на сайте,
/// и страница о налоге называет издателем того же продавца, что и программа.
fn seller(lang: Lang, app: &str) -> serde_json::Value {
    serde_json::json!({
        "@type": "Organization",
        "@id": seller_id(),
        "name": t(lang, Key::AppName),
        "url": format!("{SITE}/"),
        "logo": icon(app),
        "email": EMAIL,
        "telephone": PHONE,
        "address": {
            "@type": "PostalAddress",
            "addressLocality": t(lang, Key::SellerCity),
            "addressCountry": "AM",
        },
    })
}

/// `@id` продавца в данных для поисковиков: адрес навсегда, как сам сайт.
fn seller_id() -> String {
    format!("{SITE}/#seller")
}

/// День записью ISO 8601 — `2026-11-25`: так его ждут schema.org
/// (`dateModified`) и карта сайта (`lastmod`).
fn iso(day: Date) -> String {
    format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day())
}

/// Значок программы для поисковиков и превью в чатах — пока единственная
/// картинка сайта в полный размер.
fn icon(app: &str) -> String {
    format!("{SITE}{app}icons/icon-512.png")
}

/// Описание страницы о налоге для поисковиков (задача 126) — JSON-LD
/// у страницы `lang`: сама страница (`WebPage`) — заголовок, описание,
/// язык, день последней сверки правил (`dateModified`, `Rules::checked`:
/// числа на ней меняются только с правилами) и издатель — продавец, тот же
/// узел, что у страницы языка (`seller`), — и путь к ней хлебными крошками
/// (`BreadcrumbList`): страница языка → о налоге. ИИ-ответы и поисковики
/// цитируют такие страницы, и день сверки им виден без разбора текста.
/// Нет дня сверки — нет и `dateModified`: страница не называет дня, которого
/// у правил нет. Блок данных, а не скрипт (`data_block`, шапка файла).
fn described_tax(lang: Lang, app: &str, checked: Option<Date>) -> String {
    described_page(
        lang,
        app,
        checked,
        tax_path(lang),
        t(lang, Key::TaxPageTitle),
        t(lang, Key::TaxPageDescription),
        t(lang, Key::TaxPageLink),
        true,
    )
}

/// Описание страницы сайта `path` для поисковиков — JSON-LD у страницы о
/// налоге (`described_tax`) и руководств (задача 128): `WebPage` с
/// заголовком `name`, описанием `description`, языком, днём последней
/// сверки правил и издателем-продавцом, и хлебные крошки «страница языка →
/// `crumb`». Строки — ещё не экранированные: экранирует `data_block`.
///
/// `byline` — на странице есть строка автора (`byline`, задача 158): тогда
/// у `WebPage` и `author` — тот же человек, что продаёт ключи, только имя
/// и ссылка на блок «Кто делает Kvartik», без реквизитов: они в подвале
/// и у продавца. Без строки на странице нет и `author`: данные для
/// поисковиков — только видимое.
#[allow(clippy::too_many_arguments)]
fn described_page(
    lang: Lang,
    app: &str,
    checked: Option<Date>,
    path: &str,
    name: &str,
    description: &str,
    crumb: &str,
    byline: bool,
) -> String {
    let page = format!("{SITE}{path}");
    let mut web_page = serde_json::json!({
        "@type": "WebPage",
        "@id": format!("{page}#page"),
        "url": page,
        "name": name,
        "description": description,
        "inLanguage": lang.code(),
        "publisher": { "@id": seller_id() },
        "breadcrumb": { "@id": format!("{page}#breadcrumb") },
    });
    if byline {
        web_page["author"] = serde_json::json!({
            "@type": "Person",
            "name": t(lang, Key::LandingAuthorName),
            "url": format!("{SITE}{}", author_link(lang)),
        });
    }
    if let Some(day) = checked {
        web_page["dateModified"] = serde_json::Value::from(iso(day));
    }
    let crumb_name = crumb;
    let crumb = |position: u8, name: &str, path: &str| {
        serde_json::json!({
            "@type": "ListItem",
            "position": position,
            "name": name,
            "item": format!("{SITE}{path}"),
        })
    };
    let data = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            web_page,
            {
                "@type": "BreadcrumbList",
                "@id": format!("{page}#breadcrumb"),
                "itemListElement": [
                    crumb(1, t(lang, Key::AppName), url(lang)),
                    crumb(2, crumb_name, path),
                ],
            },
            seller(lang, app),
        ],
    });
    data_block(&data)
}

/// Превью страницы в чатах и соцсетях (Open Graph): заголовок, описание,
/// адрес `path`, картинка (пока значок программы) и язык. `title`
/// и `description` уже экранированы. Одна функция у лендинга и страниц
/// о налоге (задача 126) — а у «Купить», «Отзывов» и юридических текстов
/// превью нет: их тесты держат, что `og:` там не появится.
fn preview(lang: Lang, title: &str, description: &str, path: &str, app: &str) -> String {
    let locale = match lang {
        Lang::Am => "hy_AM",
        Lang::Ru => "ru_RU",
        Lang::En => "en_US",
    };
    format!(
        r#"    <meta property="og:type" content="website" />
    <meta property="og:site_name" content="{name}" />
    <meta property="og:title" content="{title}" />
    <meta property="og:description" content="{description}" />
    <meta property="og:url" content="{SITE}{path}" />
    <meta property="og:image" content="{image}" />
    <meta property="og:locale" content="{locale}" />
"#,
        name = escape(t(lang, Key::AppName)),
        image = icon(app),
    )
}

/// Данные JSON блоком `<script type="application/ld+json">`: `<`, `>` и `&`
/// — escape-последовательностями JSON (`\u003c`…), и ни `</script>`, ни
/// `<!--` внутри не встанут, а разбор JSON вернёт те же строки.
fn data_block(data: &serde_json::Value) -> String {
    let json = data
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026");
    format!("    <script type=\"application/ld+json\">{json}</script>\n")
}

/// Тариф на карточке (задачи 35 и 103): «Стандарт» — один ИП, «Pro» —
/// бухгалтеру на `release::PRO_SEATS` ИП. Цены и места — из ядра: условия
/// берут их со страницы «Купить» (п. 4 и 5).
#[derive(Clone, Copy)]
enum Tariff {
    Standard,
    Pro,
}

impl Tariff {
    /// Имя тарифа, как его зовут окно и условия.
    fn name(self, lang: Lang) -> &'static str {
        match self {
            Tariff::Standard => t(lang, Key::PlanStandard),
            Tariff::Pro => t(lang, Key::PlanPro),
        }
    }

    /// Якорь карточки тарифа на странице «Купить»: на него ведёт и кнопка
    /// карточки «Pro» лендинга (задача 127) — одно имя, и ссылка с ним не
    /// разойдётся.
    const fn buy_id(self) -> &'static str {
        match self {
            Tariff::Standard => "plan",
            Tariff::Pro => "plan-pro",
        }
    }

    /// Цена на год.
    const fn price(self) -> Money {
        match self {
            Tariff::Standard => PRICE,
            Tariff::Pro => PRO_PRICE,
        }
    }

    /// Кому тариф — меткой у названия (задача 173, стр. 7).
    fn audience(self, lang: Lang) -> &'static str {
        match self {
            Tariff::Standard => t(lang, Key::PlanForIe),
            Tariff::Pro => t(lang, Key::PlanForAccountants),
        }
    }

    /// Галочки карточки (задача 173, стр. 7), уже экранированные: у «Pro» —
    /// сводка конторы, копия всех ИП или одного и пробный месяц «Pro»
    /// (условия, п. 3).
    fn checks(self, lang: Lang) -> [String; 3] {
        match self {
            Tariff::Standard => [
                escape(t(lang, Key::PlanStandardAll)),
                escape(t(lang, Key::PlanStandardDocs)),
                escape(t(lang, Key::PlanStandardNumbers)),
            ],
            Tariff::Pro => [
                escape(t(lang, Key::PlanProSummary)),
                escape(t(lang, Key::PlanProBackup)),
                escape(&fill(t(lang, Key::PlanProMonth), &[self.name(lang)])),
            ],
        }
    }

    /// Что даёт ключ: у «Pro» — сколько ИП и почём каждый.
    fn about(self, lang: Lang) -> String {
        match self {
            Tariff::Standard => t(lang, Key::BuyPlanText).to_owned(),
            Tariff::Pro => fill(
                t(lang, Key::BuyPlanProText),
                &[
                    &PRO_SEATS.to_string(),
                    &i18n::money(lang, per_ip()),
                    t(lang, Key::OfficeTitle),
                    t(lang, Key::PlanStandard),
                ],
            ),
        }
    }
}

/// Цена «Pro» за одно место: столько стоит ИП в ключе «Pro».
fn per_ip() -> Money {
    Money::new(PRO_PRICE.minor() / i64::from(PRO_SEATS), Currency::Amd)
}

/// Карточка тарифа `tariff` (задача 35): «Ключ «Стандарт» на год», цена из
/// ядра крупно и что даёт ключ, а под ними `below` — готовая разметка: на
/// лендинге — ссылка на страницу «Купить». `id` — якорь заголовка. С задачи
/// 173 (стр. 7) у названия — кому тариф, а под словами — галочки: карточка
/// одна у лендинга, «Купить» и страницы бухгалтеров, и слова не разойдутся.
fn plan_card(lang: Lang, tariff: Tariff, id: &str, below: &str) -> String {
    format!(
        r#"      <section class="card plan" aria-labelledby="{id}" data-tilt>
        <div class="plan-head">
          <h2 id="{id}">{title}</h2>
          <p class="tag">{audience}</p>
        </div>
        <p class="price">{price}</p>
        <p>{about}</p>
{checks}{below}      </section>
"#,
        title = escape(&fill(t(lang, Key::BuyPlan), &[tariff.name(lang)])),
        audience = escape(tariff.audience(lang)),
        price = escape(&i18n::money(lang, tariff.price())),
        about = escape(&tariff.about(lang)),
        checks = checks(&tariff.checks(lang)),
    )
}

/// Карточки ключей лендинга (задача 127): «Стандарт» и «Pro» рядом —
/// бухгалтер и организация видят цену «Pro» и за ключ, и за ИП, не уходя на
/// «Купить», а цены описания для поисковиков (`described`) видны на самой
/// странице, как того требует Google. Карточки — те же, что на «Купить»
/// (`plan_card`): слова и цены не разойдутся. Кнопка ведёт на «Купить» своего
/// языка, а у «Pro» — к его карточке там (`Tariff::buy_id`). Рядом
/// карточки стоят с 48rem, уже — одна под другой (`site/landing.css`).
fn plans(lang: Lang) -> String {
    let text = |key: Key| escape(t(lang, key));
    let card = |tariff: Tariff, id: &str, href: &str| {
        plan_card(
            lang,
            tariff,
            id,
            &format!(
                "        <p class=\"actions\"><a class=\"button\" href=\"{href}\"><span class=\"label\">{}</span></a></p>\n",
                escape(t(lang, Key::BuyLink))
            ),
        )
    };
    // Над карточками (задача 173, стр. 7) — «Цены» и строка о сроке ключа
    // и данных без него; заголовок держит якорь `#price` меню. Третья
    // карточка — пробный месяц: письмо продавцу, как у «Месяца бесплатно»
    // (`trial_mail`), и галочки по условиям, п. 3 — числа из ядра
    // (`FREE_DOCUMENTS`, `TRIAL_KEY_DAYS`). Под карточками — что до покупки
    // (задача 135): первые документы без ключа и пробный ключ, а с задачи
    // 134 и что данные без ключа не запираются, — теми же строками, что
    // «Купить».
    let free = format!(
        r#"      <section class="card free-plan" aria-labelledby="price-free" data-tilt>
        <div class="plan-head">
          <h2 id="price-free">{title}</h2>
        </div>
        <p class="price">{price}</p>
        <p>{how}</p>
{checks}        <p class="actions"><a class="button" href="{mail}"><span class="label">{write}</span></a></p>
      </section>
"#,
        title = text(Key::SiteMenuFree),
        price = escape(&fill(
            t(lang, Key::PlanFreePrice),
            &[
                &i18n::money(lang, Money::new(0, Currency::Amd)),
                &days(lang, TRIAL_KEY_DAYS),
            ]
        )),
        how = text(Key::PlanFreeHow),
        checks = checks(&[
            escape(&fill(t(lang, Key::PlanFreeDocs), &[&free_documents(lang)])),
            text(Key::PlanFreeDay),
            text(Key::LandingFreeOnce),
        ]),
        mail = escape(&trial_mail(lang)),
        write = text(Key::LandingFreeWrite),
    );
    format!(
        "      <div class=\"plans\">\n        <h2 id=\"price\">{}</h2>\n        <p class=\"lead\">{}</p>\n{}{}{free}        <p class=\"trial\">{} {}</p>\n      </div>\n",
        text(Key::LandingMenuPrice),
        escape(&fill(
            t(lang, Key::LandingPriceLead),
            &[t(lang, Key::LandingFaqKeyEndsText)]
        )),
        card(Tariff::Standard, "price-standard", buy_path(lang)),
        card(
            Tariff::Pro,
            "price-pro",
            &format!("{}#{}", buy_path(lang), Tariff::Pro.buy_id())
        ),
        trial(lang),
        escape(t(lang, Key::WelcomeWithoutKey)),
    )
}

/// Страница «Купить» на языке `lang` (задача 35) — рядом со страницей языка,
/// с её шапкой, оформлением и подвалом: карточки тарифов — «Стандарт» и «Pro»
/// (задача 103) — и пробный период под ними, шаги покупки — те, что
/// в условиях лицензии (п. 2), — и реквизиты перевода с суммой каждого тарифа. «Написать
/// письмо» открывает почту покупателя с темой, строками, которые он
/// дополнит, и словами согласия: страница сама ничего не отправляет.
/// Реквизиты — как их выдал банк, а владелец счёта и банк — по-армянски
/// (`lang="hy"`): их и вписывают в перевод, и выделяются они целиком одним
/// касанием (`copy`).
///
/// Над шагами — оплата картой (задача 90): кнопка, логотипы `marks`
/// (`MARKS`) и ссылка на возврат денег (`REFUND_SECTION`). Банк проверяет
/// сайт с кнопкой на месте, а работу оплаты даёт после проверки (специалист
/// IDBank, 2026-11-26): до того кнопка выключена, а слова под ней говорят
/// почему и что пока купить можно переводом. Логотипы — без `alt`: системы
/// названы словами рядом, и диктор не прочтёт их дважды.
///
/// Форма заказа (`order_form`, сессия 3) спрятана, а кнопка выключена, пока
/// сайт не принимает заказы: скрипт страницы спрашивает `GET /api/order`
/// и только при `open` показывает форму и включает кнопку — на kvartik.com до
/// запуска оплаты картой страница та же, что прежде (`site/landing.js`).
/// `terms_day` — день действующей редакции условий (`edition_day`).
///
/// Вид — стр. 8 «Kvartik Night» (задача 173): под заголовком — срок ключа
/// словами условий (п. 2.1, 4.1), справа — «Мои заказы» (видна, когда
/// видны заказы); форма — шагами с номерами (тариф, ИНН, согласие), а рядом,
/// с 64rem, — «К оплате» (сумма ядра выбранного тарифа и мест, видна
/// с формой), оплата картой и перевод на счёт ИП с меткой «работает» —
/// счёт, назначение и как приходит ключ; полные шаги перевода — ниже, как
/// прежде. Метки «скоро» у оплаты картой нет (слово человека 2026-12-16):
/// почему кнопка выключена, говорят слова под ней.
fn buy_page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
    terms_day: &str,
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let logos: String = marks
        .iter()
        .map(|mark| {
            format!(
                "<img src=\"/{}\" width=\"{}\" height=\"{}\" alt=\"\" />",
                mark.url, mark.width, mark.height
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let (standard, pro) = (Tariff::Standard, Tariff::Pro);
    let meta = format!(
        "    <meta name=\"description\" content=\"{}\" />\n",
        escape(&fill(
            t(lang, Key::BuyDescription),
            &[
                standard.name(lang),
                &i18n::money(lang, standard.price()),
                pro.name(lang),
                &PRO_SEATS.to_string(),
                &i18n::money(lang, pro.price()),
            ]
        ))
    );
    let mail = mailto(
        t(lang, Key::BuyMailSubject),
        &fill(
            t(lang, Key::BuyMailBody),
            &[standard.name(lang), pro.name(lang), t(lang, Key::BuyAccept)],
        ),
    );
    let write = linked(
        t(lang, Key::BuyStepWrite),
        &format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>"),
    );
    let pay = text(Key::BuyStepPay);
    let amount = |tariff: Tariff| {
        escape(&fill(
            t(lang, Key::BuyAmountPlan),
            &[tariff.name(lang), &i18n::money(lang, tariff.price())],
        ))
    };
    let key = escape(&fill(
        t(lang, Key::BuyStepKey),
        &[t(lang, Key::NavProfile), t(lang, Key::LicenseTitle)],
    ));
    let holder_note = escape(&fill(t(lang, Key::BuyHolderNote), &[SELLER_TIN]));
    format!(
        r##"{head}  <body>
{top}    <main id="main">
      <article class="legal buy">
        <div class="buy-head">
          <h1>{title}</h1>
          <p class="actions" data-orders-link hidden><a class="button secondary" href="#orders"><span class="label">{orders}</span></a></p>
          <p class="lead">{lead}</p>
        </div>
{standard_card}{pro_card}        <p class="hint">{trial} {after_trial}</p>
        <section class="pay" aria-labelledby="pay">
          <div class="pay-main">
{form}{mine}          </div>
          <div class="pay-side">
            <div class="box to-pay" data-to-pay hidden>
              <p class="note">{to_pay}</p>
              <p class="sum" data-to-pay-value></p>
              <p class="hint" data-to-pay-what hidden></p>
            </div>
            <div class="box card-pay">
              <h2 id="pay">{card_title}</h2>
              <p class="marks">{logos}</p>
              <p class="actions"><button class="button" type="submit" form="order" disabled aria-describedby="pay-soon"><span class="label">{card}</span></button></p>
              <p class="hint" id="pay-soon">{card_soon}</p>
              <p class="hint" id="pay-now">{card_now}</p>
              <p><a href="{terms}#p{REFUND_SECTION}">{refund}</a></p>
            </div>
            <div class="box transfer">
              <h3>{transfer} <span class="tag ok">{works}</span></h3>
              <dl class="rows">
                <dt>{account_label}</dt>
                <dd>{ACCOUNT}</dd>
                <dt>{purpose_label}</dt>
                <dd>{purpose}</dd>
                <dt>{key_label}</dt>
                <dd>{key_by_mail}</dd>
              </dl>
            </div>
          </div>
        </section>
        <h2>{how}</h2>
        <ol class="steps">
          <li>
            <p>{write}</p>
            <p class="phrase">{accept}</p>
            <p class="actions"><a class="button" href="{mail}"><span class="label">{write_button}</span></a> <a class="button secondary" href="{terms}"><span class="label">{terms_label}</span></a></p>
          </li>
          <li>
            <p>{pay}</p>
            <dl class="requisites">
              <dt>{bank_label}</dt>
              <dd><span class="copy" lang="hy">{bank}</span> <span class="note">{bank_note}</span></dd>
              <dt>{holder_label}</dt>
              <dd><span class="copy" lang="hy">{holder}</span> <span class="note">{holder_note}</span></dd>
              <dt>{account_label}</dt>
              <dd><span class="copy">{ACCOUNT}</span></dd>
              <dt>{amount_label}</dt>
              <dd>{standard_amount}</dd>
              <dd>{pro_amount}</dd>
              <dt>{purpose_label}</dt>
              <dd>{purpose}</dd>
            </dl>
          </li>
          <li>
            <p>{key}</p>
          </li>
        </ol>
{faq}        <p class="hint">{only}</p>
      </article>
    </main>
{footer}  </body>
</html>
"##,
        head = head(lang, &text(Key::BuyTitle), buy_path, &meta, css, js),
        top = top(lang, app, checked, buy_path),
        footer = footer(lang, app, checked, marks),
        title = text(Key::BuyTitle),
        orders = text(Key::SiteMenuOrders),
        lead = text(Key::BuyLead),
        to_pay = text(Key::BuyToPay),
        transfer = text(Key::BuyTransferTitle),
        works = text(Key::BuyTransferWorks),
        key_label = text(Key::BuyKey),
        key_by_mail = text(Key::BuyKeyByMail),
        standard_card = plan_card(lang, standard, standard.buy_id(), ""),
        pro_card = plan_card(lang, pro, pro.buy_id(), ""),
        trial = trial(lang),
        after_trial = text(Key::WelcomeWithoutKey),
        faq = faq_html(lang, &buy_faq(lang)),
        card_title = text(Key::BuyCardTitle),
        card = text(Key::BuyCard),
        card_soon = text(Key::BuyCardSoon),
        card_now = text(Key::BuyCardNow),
        form = order_form(lang, terms_day),
        mine = mine(lang),
        refund = text(Key::BuyRefund),
        how = text(Key::BuyHow),
        accept = text(Key::BuyAccept),
        mail = escape(&mail),
        write_button = text(Key::BuyWrite),
        terms = Legal::Terms.path(lang),
        terms_label = text(Key::LegalTerms),
        bank_label = text(Key::BuyBank),
        bank = escape(BANK),
        bank_note = text(Key::BuyBankNote),
        holder_label = text(Key::BuyHolder),
        holder = escape(HOLDER),
        account_label = text(Key::BuyAccount),
        amount_label = text(Key::BuyAmount),
        standard_amount = amount(standard),
        pro_amount = amount(pro),
        purpose_label = text(Key::BuyPurpose),
        purpose = text(Key::BuyPurposeValue),
        only = text(Key::BuyOnly),
    )
}

/// Шаблон `template` с местами `{}`, на которые встают готовые куски
/// разметки `html` по порядку; остальной текст экранируется. Лишних мест —
/// пусто, лишних кусков — нет.
fn slotted(template: &str, html: &[&str]) -> String {
    let mut out = String::new();
    let mut parts = template.split("{}");
    if let Some(first) = parts.next() {
        out.push_str(&escape(first));
    }
    for (at, part) in parts.enumerate() {
        out.push_str(html.get(at).copied().unwrap_or_default());
        out.push_str(&escape(part));
    }
    out
}

/// Адрес страницы заказа после оплаты (задача 90, сессия 3) — в папке
/// «Купить» своего языка: `/buy/order/`, `/ru/buy/order/`, `/en/buy/order/`.
/// Номер заказа — во фрагменте адреса (`#<номер>`): на него ведёт функция
/// сайта с возврата покупателя (`ORDER_PAGES` в `_worker.js`; сверяет тест
/// `crates/app/tests/server.rs`).
pub fn order_path(lang: Lang) -> String {
    format!("{}order/", buy_path(lang))
}

/// Что за ключ — «Ключ «Стандарт» на ИНН (ՀՎՀՀ) …» — шаблоном `<template>`
/// с местами для ՀՎՀՀ и мест (`data-tin`, `data-seats`): скрипт заполняет их
/// текстом, а слов в нём нет. `id` — имя шаблона «Стандарта», у «Pro» —
/// с `-pro`; `wrap` — во что обёрнута строка (`a` — ссылкой на заказ).
fn what_templates(lang: Lang, id: &str, wrap: (&str, &str)) -> String {
    let tin = "<span data-tin></span>";
    let seats = "<span data-seats></span>";
    let standard = slotted(
        t(lang, Key::OrderWhatStandard),
        &[&escape(t(lang, Key::PlanStandard)), tin],
    );
    let pro = slotted(
        t(lang, Key::OrderWhatPro),
        &[&escape(t(lang, Key::PlanPro)), seats, tin],
    );
    let (open, close) = wrap;
    format!(
        "          <template id=\"{id}\">{open}{standard}{close}</template>\n          <template id=\"{id}-pro\">{open}{pro}{close}</template>\n"
    )
}

/// На кого чек — «Чек на ИНН (ՀՎՀՀ) …» и «Чек — физлицу», обе строки
/// спрятаны: какая верна, решает скрипт (`receiptFor` в `site/landing.js`)
/// и вставляет ՀՎՀՀ текстом. Одна разметка у подтверждения перед оплатой,
/// страницы заказа и «Моих покупок» (`account.rs`): слова у них не разойдутся.
/// `class` — вид абзаца, `indent` — отступ разметки.
fn receipt_for(lang: Lang, class: &str, indent: &str) -> String {
    let tin = slotted(
        t(lang, Key::OrderReceiptTin),
        &["<span data-receipt-tin></span>"],
    );
    let person = escape(t(lang, Key::OrderReceiptPerson));
    [("tin", tin), ("person", person)]
        .iter()
        .map(|(whom, words)| {
            format!("{indent}<p{class} data-receipt-for=\"{whom}\" hidden>{words}</p>\n")
        })
        .collect()
}

/// Форма заказа ключа (задача 90, сессия 3): ՀՎՀՀ, тариф, места у «Pro» —
/// от `release::PRO_SEATS` до `license::MAX_SEATS` с суммой ядра у каждого
/// числа, — на кого чек, ключ, который покупатель продлевает (по желанию; ключ —
/// в теле запроса, а не в адресе), и согласие с условиями — словами `BuyAccept`,
/// которые сборка сверяет с условиями (`agreed`). Что не так — словами под
/// формой: код ответа функции сайта ведёт к абзацу `data-problem` (несколько
/// кодов — через `|`, остальное — `other`), и в скрипте слов нет. Сама форма
/// никуда не отправляется — `form-action 'none'` (CSP): заказ шлёт скрипт.
/// Перед заказом — подтверждение ՀՎՀՀ (`data-confirm`, задача 147): ключ
/// выдаётся на ՀՎՀՀ заказа, а выданный не отозвать, поэтому заказ уходит,
/// только когда покупатель увидел номер крупно и сказал «верный»; слова —
/// здесь, а скрипт вставляет только сам номер текстом.
///
/// На кого чек (решение человека 2026-12-21): флажок «как ИП или организация»
/// и ՀՎՀՀ покупателя под ним — у ключа есть ՀՎՀՀ, и скрипт включает флажок
/// и вписывает этот номер, пока человек не поправил его сам; снят флажок —
/// чек частному лицу. Подтверждение называет и это: после оплаты ՀՎՀՀ в чеке
/// не поменять.
fn order_form(lang: Lang, terms_day: &str) -> String {
    let text = |key: Key| escape(t(lang, key));
    let standard = escape(&fill(
        t(lang, Key::BuyAmountPlan),
        &[t(lang, Key::PlanStandard), &i18n::money(lang, PRICE)],
    ));
    let pro = escape(&fill(
        t(lang, Key::BuyFormPro),
        &[
            t(lang, Key::PlanPro),
            &i18n::money(lang, per_ip()),
            &PRO_SEATS.to_string(),
            &MAX_SEATS.to_string(),
        ],
    ));
    let options: String = (PRO_SEATS..=MAX_SEATS)
        .map(|seats| {
            let sum = Money::new(per_ip().minor() * i64::from(seats), Currency::Amd);
            format!(
                "<option value=\"{seats}\" data-sum=\"{}\">{}</option>",
                escape(&i18n::money(lang, sum)),
                escape(&fill(
                    t(lang, Key::BuyFormSeatsOption),
                    &[&seats.to_string(), &i18n::money(lang, sum)]
                ))
            )
        })
        .collect();
    let hint = escape(&fill(
        t(lang, Key::BuyFormRenewHint),
        &[
            t(lang, Key::NavProfile),
            t(lang, Key::LicenseTitle),
            t(lang, Key::LicenseCopy),
        ],
    ));
    let problems: String = [
        ("tin", Key::BuyProblemTin),
        ("buyer_tin", Key::BuyProblemBuyerTin),
        ("accept", Key::BuyProblemAccept),
        ("renew", Key::BuyProblemRenew),
        ("terms", Key::BuyProblemTerms),
        ("busy", Key::BuyProblemBusy),
        ("closed|not configured", Key::BuyProblemClosed),
        ("bank", Key::BuyProblemBank),
        ("other", Key::BuyProblemOther),
    ]
    .iter()
    .map(|(codes, key)| {
        format!(
            "              <p class=\"error\" data-problem=\"{codes}\" hidden>{}</p>\n",
            text(*key)
        )
    })
    .collect();
    // Шаги — номерами (задача 173, стр. 8): тариф, ИНН (ՀՎՀՀ) — с ключом
    // продления — и согласие. Поля и их имена — прежние; сумма тарифа
    // и мест — у выбора (`data-sum`, из ядра), и «К оплате» рядом берёт её
    // оттуда, а скрипт слов не пишет.
    format!(
        r#"          <form class="order" id="order" hidden novalidate data-lang="{code}" data-terms="{terms_day}">
            <ol class="form-steps">
              <li>
                <fieldset class="field">
                  <legend>{plan}</legend>
                  <label class="choice"><input type="radio" name="plan" value="standard" data-sum="{standard_sum}" checked /> <span>{standard}</span></label>
                  <label class="choice"><input type="radio" name="plan" value="pro" /> <span>{pro}</span></label>
                </fieldset>
                <label class="field" data-pro hidden><span>{seats}</span>
                  <select name="seats">{options}</select></label>
              </li>
              <li>
                <label class="field"><span>{tin}</span>
                  <input name="tin" inputmode="numeric" autocomplete="off" maxlength="8" aria-describedby="order-tin-hint" />
                  <span class="hint" id="order-tin-hint">{tin_hint}</span></label>
                <label class="choice"><input type="checkbox" name="business" autocomplete="off" /> <span>{business}</span></label>
                <label class="field" data-buyer hidden><span>{buyer_tin}</span>
                  <input name="buyer_tin" inputmode="numeric" autocomplete="off" maxlength="8" aria-describedby="order-buyer-hint" />
                  <span class="hint" id="order-buyer-hint">{buyer_hint}</span></label>
                <label class="field"><span>{renew}</span>
                  <textarea name="renew" rows="3" autocomplete="off" spellcheck="false" aria-describedby="order-renew-hint"></textarea>
                  <span class="hint" id="order-renew-hint">{hint}</span></label>
              </li>
              <li>
                <p class="step-title">{consent}</p>
                <p class="field"><label class="choice"><input type="checkbox" name="accept" /> <span>{accept}</span></label> <a href="{terms}">{terms_label}</a></p>
              </li>
            </ol>
{sum_templates}            <div class="problems" role="status">
{problems}            </div>
            <div class="confirm" data-confirm hidden>
              <p id="order-confirm-what">{confirm_what}</p>
              <div class="confirm-number" id="order-confirm-key">
                <p class="confirm-tin" data-confirm-tin></p>
                <p class="warning" data-typo="tin" hidden>{typo_tin}</p>
              </div>
              <p class="hint" id="order-confirm-hint">{confirm_hint}</p>
              <div class="confirm-number" id="order-confirm-receipt">
{confirm_receipt}                <p class="warning" data-typo="buyer_tin" hidden>{typo_buyer}</p>
              </div>
              <p class="actions"><button class="button" type="button" data-confirm-yes aria-describedby="order-confirm-what order-confirm-key order-confirm-hint order-confirm-receipt"><span class="label">{confirm_yes}</span></button> <button class="button secondary" type="button" data-confirm-fix><span class="label">{confirm_fix}</span></button></p>
            </div>
          </form>
"#,
        code = lang.code(),
        standard_sum = escape(&i18n::money(lang, PRICE)),
        consent = text(Key::BuyFormConsent),
        sum_templates = what_templates(lang, "sum", ("", "")),
        tin = text(Key::BuyFormTin),
        tin_hint = text(Key::BuyFormTinHint),
        business = text(Key::BuyFormBusiness),
        buyer_tin = text(Key::BuyFormBuyerTin),
        buyer_hint = text(Key::BuyFormBuyerTinHint),
        confirm_receipt = receipt_for(lang, "", "                "),
        plan = text(Key::BuyFormPlan),
        seats = text(Key::BuyFormSeats),
        renew = text(Key::BuyFormRenew),
        accept = text(Key::BuyAccept),
        terms = Legal::Terms.path(lang),
        terms_label = text(Key::LegalTerms),
        confirm_what = text(Key::BuyConfirmWhat),
        confirm_hint = text(Key::BuyConfirmHint),
        confirm_yes = text(Key::BuyConfirmYes),
        confirm_fix = text(Key::BuyConfirmFix),
        typo_tin = text(Key::BuyTypoTin),
        typo_buyer = text(Key::BuyTypoBuyerTin),
    )
}

/// Заказы этого браузера (решение человека 2026-12-03: так покупатель
/// возвращается к ключу без почты): скрипт кладёт номер, ՀՎՀՀ, тариф и места
/// каждого заказа в `localStorage` сайта (`kvartik.orders`) и показывает их
/// здесь ссылками на страницу заказа — из шаблонов `what_templates`. Раздел
/// виден, когда заказы есть или сайт их принимает (`open`), а пустой —
/// словами, что заказ и ключ появятся здесь после оплаты (задача 173,
/// стр. 8): пока оплата картой закрыта, перевод сюда заказа не кладёт,
/// и этих слов нет.
fn mine(lang: Lang) -> String {
    let link = format!("<li><a href=\"{}\">", order_path(lang));
    format!(
        "          <div class=\"mine\" id=\"orders\" hidden>\n            <h3>{}</h3>\n            <ul></ul>\n            <p class=\"empty\" data-empty>{}</p>\n{}          </div>\n",
        escape(t(lang, Key::BuyMineTitle)),
        escape(t(lang, Key::BuyMineEmpty)),
        what_templates(lang, "mine", (&link, "</a></li>")),
    )
}

/// Страница заказа после оплаты на языке `lang` (задача 90, сессия 3) —
/// рядом с «Купить», с её шапкой, оформлением и подвалом: сюда функция сайта
/// ведёт покупателя со шлюза (`/api/order/<номер>/back`), номер — во
/// фрагменте адреса. Всё, что она может сказать, — в разметке спрятанными
/// блоками `data-show`, а какой показать, решает скрипт по ответу
/// `/api/order/<номер>` (`site/landing.js`): проверка, нет заказа, ждём банк,
/// не прошла, возвращена, разберётся продавец, оплачена — ключ с
/// «Скопировать», у тестового — что программа его не примет, и чек: на кого
/// он (`receipt_for`), ссылка на страницу чека VCR и его PDF, а пока ՊԵԿ его не принял — «чек ждёт
/// налоговую»; чек, который сам не выпишется, — «с чеком разберётся
/// продавец» и его почта (с 0.0.307), без причины отказа. И всегда — как вернуться к ключу (решение человека
/// 2026-12-03): адрес страницы, «Купить» этого браузера, письмо продавцу.
/// Поисковики её не показывают (`noindex`), и в карте сайта её нет.
fn order_page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let meta = "    <meta name=\"robots\" content=\"noindex\" />\n";
    let mail = format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>");
    let buy = buy_path(lang);
    let buy_link = format!("<a href=\"{buy}\">{}</a>", text(Key::BuyLink));
    let enter = escape(&fill(
        t(lang, Key::OrderEnter),
        &[t(lang, Key::NavProfile), t(lang, Key::LicenseTitle)],
    ));
    format!(
        r#"{head}  <body>
{top}    <main id="main">
      <article class="legal buy ordered" data-order>
        <h1>{title}</h1>
        <p class="hint" data-show="loading">{loading}</p>
        <p class="error" data-show="error" hidden>{error}</p>
        <div data-show="none" hidden>
          <p>{none}</p>
          <p class="actions"><a class="button" href="{buy}"><span class="label">{buy_label}</span></a></p>
        </div>
        <div data-show="waiting" hidden>
          <p>{waiting}</p>
        </div>
        <div data-show="failed" hidden>
          <p>{failed}</p>
          <p class="actions"><a class="button" href="{buy}"><span class="label">{again}</span></a></p>
        </div>
        <div data-show="refunded" hidden>
          <p>{refunded}</p>
        </div>
        <div data-show="check" hidden>
          <p>{check}</p>
        </div>
        <div data-show="paid" hidden>
          <p class="what" data-what></p>
{what}          <p data-show="key-wait">{key_wait}</p>
          <div data-show="key" hidden>
            <h2>{key_title}</h2>
            <p class="key"><span class="copy" data-key></span></p>
            <p class="actions"><button class="button" type="button" data-copy><span class="label">{copy}</span></button> <a class="button secondary" href="{open_app}"><span class="label">{open}</span></a></p>
            <p class="hint" data-copied hidden>{copied}</p>
            <p class="error" data-copy-failed hidden>{copy_failed}</p>
            <p class="note" data-test hidden>{test}</p>
            <p>{enter}</p>
          </div>
          <h2>{receipt_title}</h2>
{receipt_whom}          <p data-show="receipt-wait">{receipt_wait}</p>
          <p data-show="receipt-stuck" hidden>{receipt_stuck}</p>
          <p class="actions" data-show="receipt" hidden><a class="button" data-receipt target="_blank" rel="noopener noreferrer"><span class="label">{receipt}</span></a> <a class="button secondary" data-pdf target="_blank" rel="noopener noreferrer"><span class="label">{pdf}</span></a></p>
        </div>
        <section class="keep" aria-labelledby="keep">
          <h2 id="keep">{keep_title}</h2>
          <ul>
            <li>{keep_address}</li>
            <li>{keep_browser}</li>
            <li>{keep_write}</li>
          </ul>
        </section>
      </article>
    </main>
{footer}  </body>
</html>
"#,
        head = head(lang, &text(Key::OrderTitle), order_path, meta, css, js),
        top = top(lang, app, checked, order_path),
        footer = footer(lang, app, checked, marks),
        title = text(Key::OrderTitle),
        loading = text(Key::OrderLoading),
        error = text(Key::OrderError),
        none = text(Key::OrderNone),
        buy_label = text(Key::BuyLink),
        waiting = text(Key::OrderWaiting),
        failed = text(Key::OrderFailed),
        again = text(Key::OrderAgain),
        refunded = text(Key::OrderRefunded),
        check = linked(t(lang, Key::OrderCheck), &mail),
        what = what_templates(lang, "what", ("", "")),
        key_wait = text(Key::OrderKeyWait),
        key_title = text(Key::OrderKey),
        copy = text(Key::LicenseCopy),
        open_app = app_link(app, lang),
        open = text(Key::LandingOpen),
        copied = text(Key::ReportCopied),
        copy_failed = text(Key::LicenseCopyFailed),
        test = text(Key::OrderTestKey),
        receipt_title = text(Key::OrderReceiptTitle),
        receipt_whom = receipt_for(lang, "", "          "),
        receipt_wait = text(Key::OrderReceiptWait),
        receipt_stuck = linked(t(lang, Key::OrderReceiptStuck), &mail),
        receipt = text(Key::OrderReceipt),
        pdf = text(Key::OrderReceiptPdf),
        keep_title = text(Key::OrderKeepTitle),
        keep_address = text(Key::OrderKeepAddress),
        keep_browser = linked(t(lang, Key::OrderKeepBrowser), &buy_link),
        keep_write = linked(t(lang, Key::OrderKeepWrite), &mail),
    )
}

/// Страница «Отзывы и предложения» на языке `lang` (задача 114) — рядом со
/// страницей языка, с её шапкой, оформлением и подвалом: зачем писать,
/// «Написать письмо» — почта человека открывается с темой и строками,
/// которые он дополнит (версия программы, устройство и браузер, что
/// случилось), — Telegram продавца, что приложить и чего не присылать. Сама
/// страница ничего не отправляет. Адрес почты — и словами под кнопками:
/// без почтовой программы `mailto:` не открывает ничего.
fn feedback_page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let where_version = [t(lang, Key::NavProfile), t(lang, Key::AboutTitle)];
    let meta = format!(
        "    <meta name=\"description\" content=\"{}\" />\n",
        text(Key::FeedbackDescription)
    );
    let mail = mailto(
        t(lang, Key::FeedbackMailSubject),
        &fill(t(lang, Key::FeedbackMailBody), &where_version),
    );
    let items: String = [
        escape(&fill(t(lang, Key::FeedbackVersion), &where_version)),
        text(Key::FeedbackDevice),
        text(Key::FeedbackSteps),
        text(Key::FeedbackScreenshot),
    ]
    .iter()
    .map(|item| format!("          <li>{item}</li>\n"))
    .collect();
    format!(
        r#"{head}  <body>
{top}    <main id="main">
      <article class="legal feedback">
        <h1>{title}</h1>
        <p>{about}</p>
        <p class="actions"><a class="button" href="{mail}"><span class="label">{write}</span></a> <a class="button secondary" href="{TELEGRAM}"><span class="label">{telegram}</span></a></p>
        <p class="hint">{mail_hint}</p>
        <p class="hint">{phone}</p>
        <h2>{what}</h2>
        <ul>
{items}        </ul>
        <h2>{not}</h2>
        <p>{not_text}</p>
      </article>
    </main>
{footer}  </body>
</html>
"#,
        head = head(
            lang,
            &text(Key::FeedbackTitle),
            feedback_path,
            &meta,
            css,
            js
        ),
        top = top(lang, app, checked, feedback_path),
        footer = footer(lang, app, checked, marks),
        title = text(Key::FeedbackTitle),
        about = text(Key::FeedbackAbout),
        mail = escape(&mail),
        write = text(Key::BuyWrite),
        telegram = text(Key::FeedbackTelegram),
        mail_hint = linked(
            t(lang, Key::FeedbackMailHint),
            &format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>")
        ),
        phone = linked(
            t(lang, Key::FeedbackPhone),
            &format!("<a class=\"phone\" href=\"{PHONE_LINK}\">{PHONE}</a>")
        ),
        what = text(Key::FeedbackWhat),
        not = text(Key::FeedbackNot),
        not_text = text(Key::FeedbackNotText),
    )
}

/// Файл страницы на неизвестный адрес своего языка: `404.html` в папке
/// страницы языка — `404.html`, `ru/404.html`, `en/404.html`. Pages отдаёт на
/// неизвестный адрес ближайший `404.html` вверх по папкам, с кодом 404 и без
/// кэша (проверено `wrangler pages dev` 4.149.0, 2026-10-16): `/ru/…` —
/// русскую, а корень и `/app/…` — армянскую.
pub fn missing_file(lang: Lang) -> String {
    format!("{}404.html", url(lang).trim_start_matches('/'))
}

/// Страница на неизвестный адрес на языке `lang` (до 0.0.302 — файл корня
/// без слов, сразу уводивший на лендинг): меню, «Страница не найдена»,
/// кнопки «На главную» и «Открыть Kvartik» и подвал с данными продавца, как
/// у каждой страницы сайта (решение 1976-Ն, приложение 8, п. 2; решение
/// человека 2026-12-21). Сама не уводит: подвала тогда никто бы не увидел.
/// Её отдают по любому адресу, поэтому все ссылки — от корня сайта, своего
/// адреса и `canonical` у неё нет, а поисковикам — `noindex`; в карте сайта
/// её нет. В кэш service worker она не идёт (`kvartik-sw`, `precached`).
fn missing_page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let title = format!("{}\u{a0}— {}", text(Key::NotFoundTitle), text(Key::Brand));
    format!(
        r#"{head}  <body>
{top}    <main id="main">
      <article class="legal missing">
        <h1>{heading}</h1>
        <p>{about}</p>
        <p class="actions"><a class="button" href="{home}"><span class="label">{home_label}</span></a> <a class="button secondary" href="{open}"><span class="label">{open_label}</span></a></p>
      </article>
    </main>
{footer}  </body>
</html>
"#,
        head = head_with(
            lang,
            &title,
            "",
            "    <meta name=\"robots\" content=\"noindex\" />\n",
            css,
            js
        ),
        top = top_at(lang, app, checked, "", url),
        footer = footer(lang, app, checked, marks),
        heading = text(Key::NotFoundTitle),
        about = text(Key::NotFoundAbout),
        home = url(lang),
        home_label = text(Key::NotFoundHome),
        open = app_link(app, lang),
        open_label = text(Key::LandingOpen),
    )
}

/// Страница для бухгалтеров на языке `lang` (задача 159; решение человека
/// 2026-12-07) — рядом со страницей языка, с её шапкой, оформлением
/// и подвалом: первый экран с письмом о пробном «Pro» (`accountants_mail`),
/// что даёт «Pro» карточками, «Месяц «Pro» бесплатно» — как его получить —
/// и карточка «Pro» с ценой, та же, что на главной и «Купить» (`plan_card`):
/// слова и цены не разойдутся. Обещает только то, что есть: пробный «Pro» —
/// на `TRIAL_KEY_DAYS` дней и `PRO_SEATS` мест (`kvartik-keygen issue --trial`
/// без `--seats`), ключ присылает продавец в течение рабочего дня, бухгалтеру
/// — и без ՀՎՀՀ (условия, п. 3); сводка — словами экрана ИП
/// (`OfficeSummaryAbout`), а выгрузку лицензия не запирает (задача 30), и
/// преимуществом «Pro» она не названа. Превью в чатах и JSON-LD — как у
/// страницы о налоге (`preview`, `described_page`): на неё ведут посты
/// и реклама. Дня изменения у неё нет: её слова — не правила налога.
fn accountants_page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let pro = t(lang, Key::PlanPro);
    let seats = PRO_SEATS.to_string();
    let with_pro = |key: Key| escape(&fill(t(lang, key), &[pro]));
    let own = accountants_path(lang);
    let name = fill(t(lang, Key::AccountantsTitle), &[pro]);
    let about = fill(t(lang, Key::AccountantsDescription), &[pro, &seats]);
    let (title, description) = (escape(&name), escape(&about));
    let meta = format!(
        "    <meta name=\"description\" content=\"{description}\" />\n{}{}",
        preview(lang, &title, &description, own, app),
        described_page(
            lang,
            app,
            None,
            own,
            &name,
            &about,
            t(lang, Key::AccountantsLink),
            false,
        ),
    );
    let cards: String = [
        (
            escape(&fill(t(lang, Key::AccountantsSeatsTitle), &[&seats])),
            escape(&fill(
                t(lang, Key::AccountantsSeatsText),
                &[t(lang, Key::OfficeTitle)],
            )),
        ),
        (
            text(Key::AccountantsSummaryTitle),
            text(Key::OfficeSummaryAbout),
        ),
        (
            text(Key::AccountantsNumbersTitle),
            text(Key::AccountantsNumbersText),
        ),
        (
            text(Key::AccountantsBackupTitle),
            text(Key::AccountantsBackupText),
        ),
    ]
    .iter()
    .map(|(title, about)| {
        format!(
            "          <li data-tilt>\n            <h3>{title}</h3>\n            <p>{about}</p>\n          </li>\n"
        )
    })
    .collect();
    let price = plan_card(
        lang,
        Tariff::Pro,
        "price-pro",
        &format!(
            "        <p class=\"actions\"><a class=\"button secondary\" href=\"{}#{}\"><span class=\"label\">{}</span></a></p>\n",
            buy_path(lang),
            Tariff::Pro.buy_id(),
            text(Key::BuyLink)
        ),
    );
    format!(
        r#"{head}  <body>
{top}    <main id="main">
      <section class="hero">
        <h1>{title}</h1>
        <p class="lead">{lead}</p>
        <p class="actions"><a class="button" href="{mail}"><span class="label">{write}</span></a></p>
      </section>
      <section aria-labelledby="pro">
        <h2 id="pro">{what}</h2>
        <ul class="cards pair">
{cards}        </ul>
      </section>
      <section class="card" aria-labelledby="free" data-tilt>
        <h2 id="free">{free_title}</h2>
        <p>{free_text}</p>
        <p class="actions"><a class="button" href="{mail}"><span class="label">{write}</span></a></p>
      </section>
{price}    </main>
{footer}  </body>
</html>
"#,
        head = head(lang, &title, accountants_path, &meta, css, js),
        top = top(lang, app, checked, accountants_path),
        footer = footer_with(lang, app, checked, Key::AccountantsDisclaimer, marks),
        lead = with_pro(Key::AccountantsLead),
        mail = escape(&accountants_mail(lang)),
        write = with_pro(Key::AccountantsWrite),
        what = with_pro(Key::AccountantsWhatTitle),
        free_title = with_pro(Key::AccountantsFreeTitle),
        free_text = escape(&fill(
            t(lang, Key::AccountantsFreeText),
            &[pro, &days(lang, TRIAL_KEY_DAYS), &seats]
        )),
    )
}

/// Пример страницы о налоге (задача 118): IT — строка высоких технологий,
/// у большинства, кто ищет «налог с оборота ИП», — с оборотом три миллиона
/// драмов в квартал, гражданин Армении 1990 года рождения: у него нет
/// вопросов о пенсии и резидентстве, и годовые платежи посчитаны целиком.
/// Считает его калькулятор (`example::answer`) в день сверки правил
/// (`example::today`): страница — из тех же байтов при каждой сборке.
const TAX_EXAMPLE: (IncomeKind, i64, Residency, u16) =
    (IncomeKind::HighTech, 3_000_000, Residency::Citizen, 1990);

/// Страница о налоге с оборота на языке `lang` (задача 118) — рядом со
/// страницей языка, с её шапкой, оформлением и подвалом. Всё — по правилам
/// дня последней сверки (`checked`): ставки строк налога, порог, сроки
/// всех ИП с этого дня по конец следующего года (`deadlines::general`, как
/// общий календарь), пример калькулятора и курс ЦБ для дохода в валюте.
/// У каждого правила — акт, статья ссылкой на текст и день сверки
/// (`rules::Source`), по-армянски, как в законе (`lang="hy"`). Правил дня
/// нет — нет и раздела: страница не обещает того, чего нет в ядре.
///
/// Сразу под заголовком — ответ двумя предложениями (задача 126): ставки
/// «от … до …», порог и ближайший срок квартала (`tax_answer`). Его цитируют
/// поисковики и ИИ-ответы, и абзац должен отвечать сам, без остальной
/// страницы. Под ним — оглавление разделов, которые есть на странице, по их
/// якорям: адреса `#rates`, `#deadlines`, `#example`, `#currency` — навсегда,
/// на них ведут поисковики. Превью в чатах — та же функция, что у лендинга
/// (`preview`), описание для поисковиков — `described_tax`.
fn tax_page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let all = rules::armenia();
    let title = text(Key::TaxPageTitle);
    let description = text(Key::TaxPageDescription);
    let meta = format!(
        "    <meta name=\"description\" content=\"{description}\" />\n{}{}",
        preview(lang, &title, &description, tax_path(lang), app),
        described_tax(lang, app, checked),
    );
    let mut body = String::new();
    if let Some(day) = checked {
        let sections = [
            ("rates", Key::TaxPageRates, tax_rates(lang, all, day)),
            ("deadlines", Key::TaxPageDeadlines, tax_deadlines(lang, day)),
            ("example", Key::TaxPageExample, tax_example(lang, day)),
            (
                "currency",
                Key::TaxPageCurrency,
                tax_currency(lang, all, day),
            ),
        ];
        let present: Vec<_> = sections
            .iter()
            .filter(|(_, _, html)| !html.is_empty())
            .collect();
        let answer = tax_answer(lang, all, day);
        body.push_str(&answer);
        body.push_str(&byline(lang));
        if !present.is_empty() {
            body.push_str(&format!(
                "        <nav class=\"contents\" aria-label=\"{}\">\n          <ul>\n",
                text(Key::TaxPageContents)
            ));
            for (id, heading, _) in &present {
                body.push_str(&format!(
                    "            <li><a href=\"#{id}\">{}</a></li>\n",
                    text(*heading)
                ));
            }
            body.push_str("          </ul>\n        </nav>\n");
        }
        // «Числа здесь — из файла правил», а 20 % ответа — слова по тексту НК
        // со своим днём сверки (задача 154, решение человека 2026-12-05):
        // говорит это тот же абзац последним предложением, и только
        // когда доля на странице есть — в ответе.
        let mut lead = fill(t(lang, Key::TaxPageLead), &[&i18n::date(lang, day)]);
        if !answer.is_empty() {
            lead.push(' ');
            lead.push_str(&fill(
                t(lang, Key::TaxPageLeadShare),
                &[&i18n::date(lang, turnover::SHARE_CHECKED)],
            ));
        }
        body.push_str(&format!("        <p>{}</p>\n", escape(&lead)));
        for (id, heading, html) in present {
            body.push_str(&format!(
                "        <h2 id=\"{id}\">{}</h2>\n{html}",
                text(*heading)
            ));
        }
    }
    format!(
        r#"{head}  <body>
{top}    <main id="main">
      <article class="legal tax">
        <h1>{title}</h1>
{body}        <p class="actions"><a class="button" href="{link}" data-handoff><span class="label">{open}</span></a></p>
        <p class="hint">{trial} {after_trial}</p>
      </article>
    </main>
{footer}  </body>
</html>
"#,
        head = head(lang, &title, tax_path, &meta, css, js),
        top = top(lang, app, checked, tax_path),
        footer = footer(lang, app, checked, marks),
        link = app_link(app, lang),
        open = text(Key::LandingOpen),
        trial = trial(lang),
        after_trial = text(Key::WelcomeWithoutKey),
    )
}

/// Строки налога, действующие в день `day`, — в порядке таблицы ст. 258,
/// ч. 1, как в файле правил.
fn rates_on(all: &rules::Rules, day: Date) -> impl Iterator<Item = &rules::Rate> {
    all.turnover_rates()
        .iter()
        .filter(move |rate| rate.from <= day && rate.until.is_none_or(|until| day <= until))
}

/// Конец списка сроков страницы, начатого днём `day`, — 31 декабря
/// следующего года, как у общего календаря. `None` — календарь кончился.
fn deadlines_until(day: Date) -> Option<Date> {
    day.year()
        .checked_add(1)
        .and_then(|year| Date::new(year, 12, 31))
}

/// Ответ сверху (задача 126): что налог с оборота выбирают заявлением при
/// обороте не больше порога и что часть видов деятельности он закрывает —
/// с днём и кодами записи `turnover_exclusions` (правка человека
/// 2026-11-25), а сразу после условий — что налог закрыт и тому, у кого
/// доля 20 % и больше в фирме (`TaxPageShare`, с источником; задача 153,
/// решение человека 2026-12-05): без этого условия читались бы
/// достаточными, а абзац цитируют без остальной страницы, — ставки строк
/// налога, действующих в день `day`, «от … до …» — только сама ставка
/// (`Rate::rate`), без нижнего предела
/// после вычета: предел — не ставка строки, — и четыре дня срока расчёта
/// и уплаты в году. Числа — из того же ядра, что разделы ниже. Чего-то из
/// этого в правилах дня нет — нет и абзаца: половина ответа читалась бы
/// целым.
fn tax_answer(lang: Lang, all: &rules::Rules, day: Date) -> String {
    let percent = |value: rules::Percent| i18n::percent(lang, i64::from(value.hundredths()));
    let lowest = rates_on(all, day).map(|rate| rate.rate).min();
    let highest = rates_on(all, day).map(|rate| rate.rate).max();
    let threshold = rules::on(all.turnover_threshold(), day);
    // Срок квартала — четыре дня года, а не ближайший: страница стоит на дне
    // сверки правил (`Rules::checked`), а не на дне сборки, и «ближайший»
    // через месяц стал бы прошлым (решение человека 2026-11-25). Число —
    // запись `turnover_due` дня `day`, месяцы — первые месяцы кварталов,
    // с января. День — по закону, без переноса с нерабочего: абзац цитируют
    // без списка ниже, где у перенесённого стоит «заплатить надёжнее до
    // него» (`deadlines::moved`), а перенос уплаты ՊԵԿ не подтверждал.
    let due = turnover_days(lang, all, day);
    // Коды, закрывающие налог с оборота (НК 254(3)(3.1)), — последней по дню
    // начала записью, действующей в день `day`: «в том числе с … — коды …».
    let excluded = all
        .turnover_exclusions()
        .iter()
        .filter(|record| rules::Rule::period(*record).contains(day))
        .max_by_key(|record| record.from);
    let (Some(lowest), Some(highest), Some(threshold), Some(due), Some(excluded)) =
        (lowest, highest, threshold, due, excluded)
    else {
        return String::new();
    };
    let codes: Vec<&str> = excluded.codes.iter().map(String::as_str).collect();
    format!(
        "        <p class=\"answer\">{}</p>\n",
        escape(&fill(
            t(lang, Key::TaxPageAnswer),
            &[
                &i18n::money(lang, Money::new(threshold.amount, Currency::Amd)),
                &i18n::date(lang, excluded.from),
                &i18n::and_list(lang, &codes),
                t(lang, Key::TaxPageShare),
                &percent(lowest),
                &percent(highest),
                &due,
            ],
        ))
    )
}

/// Ссылки на тексты записи правил: акт и статья ссылкой — у записи и у
/// каждого другого её акта (`Source::also`, задача 126), через запятую.
/// Акт — по-армянски, как в законе (`lang="hy"`); ссылка — arlis.am или
/// src.am (других `rules` не примет).
fn source_links(source: &rules::Source) -> String {
    let link = |url: &str, law: &str, article: &str| {
        format!(
            "<a href=\"{}\" lang=\"hy\">{}, {}</a>",
            escape(url),
            escape(law),
            escape(article)
        )
    };
    std::iter::once(link(&source.url, &source.law, &source.article))
        .chain(
            source
                .also
                .iter()
                .map(|also| link(&also.url, &also.law, &also.article)),
        )
        .collect::<Vec<_>>()
        .join(", ")
}

/// День сверки записи правил, а за ним через «; » — письма ՊԵԿ на запросы
/// автора программы, на которых она стоит (`Source::letters`, задача 138):
/// «сверено 25.11.2026; ответ … от 01.12.2026 (вопрос 16)». Письмо — после
/// дня сверки: сверяли текст закона, а у письма свой день, и перед
/// «сверено» оно читалось бы сверенным раньше, чем написано. Текстом, без
/// ссылки: ответы не опубликованы, — рядом с законом, а не вместо него.
fn source_checked(lang: Lang, source: &rules::Source) -> String {
    let checked = escape(&fill(
        t(lang, Key::TaxPageChecked),
        &[&i18n::date(lang, source.checked)],
    ));
    // Номер письма — армянскими буквами (`ԿՊ//…`): своим `lang`, как акт.
    // Шаблон и подстановки экранированы порознь: разметка — только своя.
    // Вопрос один — свои слова: «вопрос 16», а не «вопросы 16».
    let letter = |letter: &rules::Letter| {
        let key = if letter.questions.contains(',') {
            Key::TaxPageLetter
        } else {
            Key::TaxPageLetterOne
        };
        fill(
            &escape(t(lang, key)),
            &[
                &format!("<span lang=\"hy\">{}</span>", escape(&letter.number)),
                &escape(&i18n::date(lang, letter.date)),
                &escape(&letter.questions),
            ],
        )
    };
    std::iter::once(checked)
        .chain(source.letters.iter().map(letter))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Откуда правило — строкой под ним: «Источник:», ссылки на тексты
/// (`source_links`) и день сверки с письмами (`source_checked`).
fn tax_source(lang: Lang, source: &rules::Source) -> String {
    format!(
        "          <span class=\"note source\">{} {}; {}</span>\n",
        escape(t(lang, Key::TaxPageSource)),
        source_links(source),
        source_checked(lang, source)
    )
}

/// Ставки строк налога, действующие в день `day`, — таблицей (задача 126):
/// строка налога, ставка (и до какого дня действует), вычет расходов
/// с нижним пределом и источник. Подписи столбцов — те же, что у окна
/// (`ActivityKind`, `TaxLineRate`). На телефоне строки складываются
/// в карточки (`site/landing.css`): разметка та же, а подпись столбца у
/// ячейки — из `data-label`. Под таблицей — порог оборота за год. Ставок
/// дня нет — нет и раздела.
fn tax_rates(lang: Lang, all: &rules::Rules, day: Date) -> String {
    // Что с 2027 года не вычитается у микропредпринимателей (KV-188) — под
    // таблицей: слова над ней и в столбце вычета говорят о документе продавца.
    let micro_services = rules::on(all.turnover_expenses(), day)
        .filter(|rule| rule.excluded.contains(&Nature::MicroServices))
        .map(|rule| {
            format!(
                "        <p>{}<br />\n{}        </p>\n",
                escape(&fill(
                    t(lang, Key::TaxPageMicroServices),
                    &[&i18n::date(lang, rule.from)]
                )),
                tax_source(lang, &rule.source)
            )
        })
        .unwrap_or_default();
    if rates_on(all, day).next().is_none() {
        return String::new();
    }
    let text = |key: Key| escape(t(lang, key));
    let percent = |value: rules::Percent| i18n::percent(lang, i64::from(value.hundredths()));
    let (kind, rate_label, deduction_label, source_label) = (
        text(Key::ActivityKind),
        text(Key::TaxLineRate),
        text(Key::TaxPageRateDeduction),
        text(Key::TaxPageSourceColumn),
    );
    let mut out = format!(
        "        <p>{}</p>\n        <table class=\"rates\">\n          <thead>\n            <tr><th scope=\"col\">{kind}</th><th scope=\"col\">{rate_label}</th><th scope=\"col\">{deduction_label}</th><th scope=\"col\">{source_label}</th></tr>\n          </thead>\n          <tbody>\n",
        text(Key::TaxPageRatesAbout)
    );
    for rate in rates_on(all, day) {
        let mut flat = fill(t(lang, Key::TaxRateFlat), &[&percent(rate.rate)]);
        if let Some(until) = rate.until {
            flat.push_str("; ");
            flat.push_str(&fill(
                t(lang, Key::TaxRateUntil),
                &[&i18n::date(lang, until)],
            ));
        }
        let deduction = match (rate.deduction, rate.floor) {
            (Some(deduction), Some(floor)) => fill(
                t(lang, Key::TaxRateDeduction),
                &[&percent(deduction), &percent(floor)],
            ),
            _ => t(lang, Key::TaxRateNoDeduction).to_owned(),
        };
        out.push_str(&format!(
            "            <tr>\n              <th scope=\"row\">{}</th>\n              <td data-label=\"{rate_label}\">{}</td>\n              <td data-label=\"{deduction_label}\">{}</td>\n              <td data-label=\"{source_label}\" class=\"source\">{}; {}</td>\n            </tr>\n",
            escape(t(lang, turnover::kind_key(rate.kind))),
            escape(&flat),
            escape(&deduction),
            source_links(&rate.source),
            source_checked(lang, &rate.source)
        ));
    }
    out.push_str("          </tbody>\n        </table>\n");
    out.push_str(&micro_services);
    if let Some(threshold) = rules::on(all.turnover_threshold(), day) {
        let amount = i18n::money(lang, Money::new(threshold.amount, Currency::Amd));
        out.push_str(&format!(
            "        <p>{}<br />\n{}        </p>\n",
            escape(&fill(t(lang, Key::TaxPageThreshold), &[&amount])),
            tax_source(lang, &threshold.source)
        ));
    }
    // Чем ещё кончается режим: актом ՊԵԿ (KV-188) — словами окна и с источником.
    if let Some(ban) = rules::on(all.regime_bans(), day) {
        out.push_str(&format!(
            "        <p>{}<br />\n{}        </p>\n",
            escape(&fill(
                t(lang, Key::RegimeBans),
                &[&i18n::date(lang, ban.from)]
            )),
            tax_source(lang, &ban.source)
        ));
    }
    out
}

/// Сроки всех ИП на налоге с оборота с дня `day` по конец следующего года —
/// те же, что в общем календаре (`deadlines::general`), — с переносом
/// с нерабочего дня словами экрана сроков (`deadlines::moved`), у каждого —
/// источники его дня по закону (`deadlines::sources`, задача 126), — и ссылка
/// на подписку. Перенос — одной строкой под списком, с источниками каждого
/// переноса списка по разу (`deadlines::moved_sources`): у дюжины строк одна
/// и та же статья читалась бы шумом.
fn tax_deadlines(lang: Lang, day: Date) -> String {
    let Some(until) = deadlines_until(day) else {
        return String::new();
    };
    let mut out = format!(
        "        <p>{}</p>\n        <ul class=\"deadlines\">\n",
        escape(&fill(
            t(lang, Key::TaxPageDeadlinesAbout),
            &[&i18n::date(lang, day), &i18n::date(lang, until)]
        ))
    );
    let terms = deadlines::general(day, until);
    let health = guide_name(lang, Guide::Health, Some(day)).is_some();
    for deadline in &terms {
        let moved = deadlines::moved(lang, deadline.kind, deadline.by_law)
            .map(|words| {
                format!(
                    "<br />\n          <span class=\"note\">{}</span>",
                    escape(&words)
                )
            })
            .unwrap_or_default();
        let source: String = deadlines::sources(deadline.kind)
            .into_iter()
            .map(|source| format!("<br />\n{}", tax_source(lang, source).trim_end()))
            .collect();
        out.push_str(&format!(
            "          <li><strong>{}</strong>\u{a0}— {}{moved}{source}</li>\n",
            escape(&i18n::date(lang, deadline.day)),
            deadline_what(lang, deadline.kind, health)
        ));
    }
    out.push_str("        </ul>\n");
    out.push_str(&shift_note(lang, &terms));
    // Все сроки года по месяцам — руководство сроков (задача 128).
    if let Some(year) = guide_year(day) {
        out.push_str(&format!(
            "        <p class=\"actions\"><a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a></p>\n",
            guide_path(lang, Guide::Deadlines),
            escape(&fill(t(lang, Key::GuideDeadlinesAll), &[&year.to_string()]))
        ));
    }
    // Как подать расчёт к этим срокам — руководство подачи (задача 156).
    out.push_str(&filing_button(lang, Some(day)));
    out.push_str(&format!(
        "        <p class=\"actions\"><a class=\"button secondary\" href=\"{}#calendar\"><span class=\"label\">{}</span></a></p>\n",
        url(lang),
        escape(t(lang, Key::TaxPageCalendar))
    ));
    out
}

/// Пример (`TAX_EXAMPLE`) — ответ калькулятора лендинга словами: те же
/// блоки, что кладёт в разметку скрипт лендинга (`site/landing.js`), —
/// заголовок, сумма, строка, слова о допущениях, и «пример» в каждом
/// заголовке (CLAUDE.md, Правило 2, «Образец назван образцом»).
fn tax_example(lang: Lang, day: Date) -> String {
    let (kind, turnover, residency, born) = TAX_EXAMPLE;
    let raw = example::Raw {
        kind: example::kind_id(kind),
        turnover: turnover.to_string(),
        birth: born.to_string(),
        residency: example::residency_id(residency),
        ..example::Raw::default()
    };
    let today = example::today(None).unwrap_or(day);
    let answer = example::answer(lang, &raw, today);
    let residency_text = match residency {
        Residency::Citizen => t(lang, Key::ResidencyCitizen),
        Residency::ForeignWithStatus => t(lang, Key::ResidencyForeignWithStatus),
        Residency::ForeignWithoutStatus => t(lang, Key::ResidencyForeignWithoutStatus),
    };
    let about = fill(
        t(lang, Key::TaxPageExampleAbout),
        &[
            t(lang, turnover::kind_key(kind)),
            &i18n::money(lang, Money::new(turnover, Currency::Amd)),
            residency_text,
            &born.to_string(),
        ],
    );
    let mut out = format!(
        "        <p>{}</p>\n        <div class=\"result\">\n",
        escape(&about)
    );
    // Свёртка калькулятора (задача 173) здесь раскрыта: её заголовок —
    // заголовком части, как до свёрток, а блоки — следом.
    for block in answer.flat() {
        let (tag, class) = match block.kind {
            example::BlockKind::Head | example::BlockKind::Fold => ("h3", "head"),
            example::BlockKind::Sum => ("p", "sum"),
            example::BlockKind::Line => ("p", "line"),
            example::BlockKind::Note => ("p", "note"),
        };
        out.push_str(&format!(
            "          <{tag} class=\"{class}\">{}</{tag}>\n",
            escape(&block.text)
        ));
    }
    out.push_str("        </div>\n");
    out
}

/// Курс ЦБ для дохода в валюте — по записи `rate_day` дня `day`: с какого
/// дня и откуда — закон и переходное положение закона о поправке, каждый
/// своей ссылкой (`Source::also`). Записи нет — нет и раздела.
fn tax_currency(lang: Lang, all: &rules::Rules, day: Date) -> String {
    let Some(rule) = rules::on(all.rate_day(), day) else {
        return String::new();
    };
    let kind = match rule.day {
        rules::RateDayKind::PreviousWorkingDay => Key::TaxPageCurrencyAbout,
    };
    format!(
        "        <p>{}<br />\n{}        </p>\n",
        escape(&fill(t(lang, kind), &[&i18n::date(lang, rule.from)])),
        tax_source(lang, &rule.source)
    )
}

/// Четыре дня срока расчёта и уплаты налога с оборота в году дня `day` —
/// «20 января, 20 апреля, 20 июля и 20 октября»: число — запись
/// `turnover_due` дня `day`, месяцы — первые месяцы кварталов, с января.
/// День — по закону, без переноса (`tax_answer`). Одни слова у ответа
/// страницы о налоге и ответа руководства сроков (задача 128). `None` —
/// записи нет.
fn turnover_days(lang: Lang, all: &rules::Rules, day: Date) -> Option<String> {
    rules::on(all.turnover_due(), day).map(|rule| {
        let mut months: Vec<u8> = (1..=4)
            .filter_map(|number| Quarter::new(day.year(), number)?.next())
            .map(|next| next.first_day().month())
            .collect();
        months.sort_unstable();
        let days: Vec<String> = months
            .into_iter()
            .map(|month| i18n::deadline_day(lang, month, rule.day))
            .collect();
        i18n::and_list(lang, &days.iter().map(String::as_str).collect::<Vec<_>>())
    })
}

/// Что сделать к сроку `kind` — разметкой списка и таблицы сроков: слова
/// экрана сроков (`deadlines::what`), экранированные, а у взноса
/// медстраховки — ссылкой на её руководство (задача 128), когда оно есть
/// (`health`): так сроки медстраховки ведут к тому, кто её платит и сколько.
fn deadline_what(lang: Lang, kind: Kind, health: bool) -> String {
    let what = escape(&deadlines::what(lang, kind));
    match kind {
        Kind::HealthYear(_) | Kind::HealthMonth { .. } if health => {
            format!("<a href=\"{}\">{what}</a>", guide_path(lang, Guide::Health))
        }
        Kind::Turnover(_)
        | Kind::Application(_)
        | Kind::MicroApplication(_)
        | Kind::MicroReport(_)
        | Kind::ProfitReturn { .. }
        | Kind::Annual(_)
        | Kind::MicroAnnual(_)
        | Kind::HealthYear(_)
        | Kind::HealthMonth { .. }
        | Kind::Payroll { .. }
        | Kind::Declaration(_) => what,
    }
}

/// Кого касается срок `kind` — столбец «Кто» руководства сроков (задача 128),
/// экранированный: общий календарь — сроки всех ИП на налоге с оборота
/// (`deadlines::general`), а кого из них касается срок, говорят эти слова;
/// точно — программа по профилю. Числа в словах — из записей правил года
/// срока: с какого дня рождения соцплатёж обязателен (`funded_pension`),
/// с какого возраста взнос медстраховки платит государство
/// (`health_insurance`), через сколько дней после учёта заявление нового
/// ИП (`turnover_application`). Записи нет — нет и слов с её числом.
fn deadline_who(lang: Lang, all: &rules::Rules, kind: Kind) -> String {
    let text = |key: Key| escape(t(lang, key));
    match kind {
        Kind::Turnover(_) => text(Key::GuideWhoTurnover),
        Kind::Application(year) => {
            let mut out = escape(&fill(
                t(lang, Key::GuideWhoApplication),
                &[&year.to_string()],
            ));
            let rule = Date::new(year, 1, 1)
                .and_then(|start| rules::on(all.turnover_application(), start));
            if let Some(rule) = rule {
                let days = u64::from(rule.after_days);
                let count = fill(
                    plural(lang, days, Key::DaysOne, Key::DaysFew, Key::DaysMany),
                    &[&i18n::integer(lang, i64::from(rule.after_days))],
                );
                out.push_str(&format!(
                    "<br />\n                <span class=\"note\">{}</span>",
                    escape(&fill(t(lang, Key::CalendarApplicationNew), &[&count]))
                ));
            }
            out
        }
        Kind::Annual(year) => match rules::for_year(all.funded_pension(), year) {
            Some(pension) => escape(&fill(
                t(lang, Key::GuideWhoAnnual),
                &[&pension.mandatory_born_from.year().to_string()],
            )),
            None => String::new(),
        },
        Kind::HealthYear(year) | Kind::HealthMonth { year, .. } => {
            match rules::for_year(all.health_insurance(), year) {
                Some(rule) => escape(&fill(
                    t(lang, Key::GuideWhoHealth),
                    &[
                        &health_income_year(rule).to_string(),
                        &rule.state_pays_from_age.to_string(),
                    ],
                )),
                None => String::new(),
            }
        }
        Kind::Declaration(_) => text(Key::GuideWhoDeclaration),
        // Сроков микропредпринимательства и организаций в общем календаре
        // нет (`deadlines::general`): этих слов страница не пишет.
        Kind::MicroApplication(_)
        | Kind::MicroReport(_)
        | Kind::ProfitReturn { .. }
        | Kind::Payroll { .. }
        | Kind::MicroAnnual(_) => String::new(),
    }
}

/// Первая буква — заглавной: имя месяца заголовком группы таблицы сроков —
/// «Январь», «Հունվար», — а CLDR пишет его со строчной, как в середине фразы
/// (`i18n::month_heading`).
fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// Источники срока `kind` — у каждой его записи правил ссылки на тексты
/// и день сверки (`deadlines::sources`), строками одна под другой.
fn deadline_sources(lang: Lang, kind: Kind) -> String {
    deadlines::sources(kind)
        .into_iter()
        .map(|source| format!("{}; {}", source_links(source), source_checked(lang, source)))
        .collect::<Vec<_>>()
        .join("<br />\n                ")
}

/// Строка о переносе с нерабочего дня под списком сроков `terms` — с
/// источниками каждого их переноса по разу (`deadlines::moved_sources`): у
/// дюжины строк одна и та же статья читалась бы шумом. Переноса нет — нет
/// и строки. Одна у страницы о налоге и руководств (задача 128).
fn shift_note(lang: Lang, terms: &[deadlines::Deadline]) -> String {
    let mut shifts: Vec<&rules::Source> = Vec::new();
    // У первого взноса медстраховки переноса нет (`deadlines::safe`), хоть
    // его день по закону и нерабочий.
    for deadline in terms
        .iter()
        .filter(|deadline| deadlines::safe(deadline.kind).is_none())
    {
        for shift in deadlines::moved_sources(deadline.by_law) {
            if !shifts.iter().any(|known| std::ptr::eq(*known, shift)) {
                shifts.push(shift);
            }
        }
    }
    let mut out = String::new();
    if !shifts.is_empty() {
        let sources: Vec<String> = shifts
            .iter()
            .map(|source| tax_source(lang, source))
            .collect();
        out.push_str(&format!(
            "        <p>{}<br />\n{}        </p>\n",
            escape(t(lang, Key::TaxPageShift)),
            sources.join("          <br />\n")
        ));
    }
    // А у первого взноса медстраховки день указан без переноса — строкой под
    // словами о переносе, как под списком программы (`deadlines::no_shift`).
    if let Some(line) = terms
        .iter()
        .find_map(|deadline| deadlines::no_shift(lang, deadline.kind))
    {
        out.push_str(&format!("        <p>{}</p>\n", escape(&line)));
    }
    out
}

/// Подписка на общий календарь сроков языка `lang` (задача 22): кнопка
/// `webcal:`, подсказка и адрес `https:`, который выделяется целиком, — на
/// Windows скрипт снимает кнопку (`site/landing.js`, задача 75), и
/// подписываются адресом. Одна разметка у карточки лендинга и руководства
/// сроков (задача 128).
fn subscription(lang: Lang) -> String {
    let calendar = format!("{SITE}/{}", calendar::path(lang));
    let webcal = calendar.replacen("https://", "webcal://", 1);
    format!(
        "        <p class=\"actions\"><a class=\"button secondary\" href=\"{webcal}\"><span class=\"label\">{}</span></a></p>\n        <p class=\"hint\">{}</p>\n        <p class=\"address\">{calendar}</p>\n",
        escape(t(lang, Key::CalendarSubscribe)),
        escape(t(lang, Key::CalendarSubscribeHint)),
    )
}

/// Руководство `guide` на языке `lang` (задача 128) — рядом со страницей
/// языка, с её шапкой, оформлением и подвалом, устроенное, как страница
/// о налоге (`article.tax`): заголовок с годом, ответ сверху, разделы
/// (`guide_body`), «Открыть Kvartik» и пробный ключ. Всё — по правилам дня
/// последней сверки `checked`. Нет дня или записи, о которой руководство,
/// — нет и страницы (`guide_name`). Снимки руководства подачи — из `media`
/// страницы языка.
#[allow(clippy::too_many_arguments)]
fn guide_page(
    lang: Lang,
    guide: Guide,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    media: &Media,
    marks: &[Picture],
) -> Option<String> {
    let name = guide_name(lang, guide, checked)?;
    let day = checked?;
    let own = guide_path(lang, guide);
    let (title, description) = (escape(&name.title), escape(&name.description));
    let meta = format!(
        "    <meta name=\"description\" content=\"{description}\" />\n{}{}",
        preview(lang, &title, &description, &own, app),
        described_page(
            lang,
            app,
            checked,
            &own,
            &name.title,
            &name.description,
            &name.link,
            true,
        ),
    );
    let path = |other: Lang| guide_path(other, guide);
    Some(format!(
        r#"{head}  <body>
{top}    <main id="main">
      <article class="legal tax guide">
        <h1>{title}</h1>
{body}        <p class="actions"><a class="button" href="{link}" data-handoff><span class="label">{open}</span></a></p>
        <p class="hint">{trial} {after_trial}</p>
      </article>
    </main>
{footer}  </body>
</html>
"#,
        head = head(lang, &title, path, &meta, css, js),
        top = top(lang, app, checked, path),
        body = guide_body(lang, guide, day, media),
        footer = footer(lang, app, checked, marks),
        link = app_link(app, lang),
        open = escape(t(lang, Key::LandingOpen)),
        trial = trial(lang),
        after_trial = escape(t(lang, Key::WelcomeWithoutKey)),
    ))
}

/// Разделы руководства `guide` по правилам дня сверки `day`.
fn guide_body(lang: Lang, guide: Guide, day: Date, media: &Media) -> String {
    let all = rules::armenia();
    let Some(year) = guide_year(day) else {
        return String::new();
    };
    match guide {
        Guide::Deadlines => deadlines_guide(lang, all, year, day),
        Guide::Health => health_guide(lang, all, year, day),
        Guide::File => filing_guide(lang, all, day, media),
        Guide::Pay => paying_guide(lang, all, day, media),
        Guide::Settle => settling_guide(lang, all, day, media),
    }
}

/// Руководство «Сроки ИП на год» (задача 128) для года `year`: ответ —
/// сколько сроков в году и главные из них; таблица по месяцам — те же сроки,
/// что в общем календаре (`deadlines::general` с 1 января по 31 декабря),
/// у каждого — последний день с переносом, что сделать, кого касается и
/// источники его записей (`deadlines::sources`); под ней — взнос
/// медстраховки за декабрь, который платят уже в следующем году, перенос
/// с источниками и подписка на общий календарь. Сроков года нет — нет
/// и разделов.
fn deadlines_guide(lang: Lang, all: &rules::Rules, year: u16, checked: Date) -> String {
    let (Some(from), Some(until)) = (Date::new(year, 1, 1), Date::new(year, 12, 31)) else {
        return String::new();
    };
    let terms = deadlines::general(from, until);
    if terms.is_empty() {
        return String::new();
    }
    let text = |key: Key| escape(t(lang, key));
    let health = guide_name(lang, Guide::Health, Some(checked)).is_some();
    let mut out = deadlines_answer(lang, all, year, terms.len());
    out.push_str(&byline(lang));
    out.push_str(&format!(
        "        <p>{}</p>\n",
        escape(&fill(
            t(lang, Key::TaxPageLead),
            &[&i18n::date(lang, checked)]
        ))
    ));
    let (date, what, who, source) = (
        text(Key::GuideColumnDate),
        text(Key::GuideColumnWhat),
        text(Key::GuideColumnWho),
        text(Key::TaxPageSourceColumn),
    );
    out.push_str(&format!(
        "        <p>{}</p>\n        <table class=\"rates terms\">\n          <thead>\n            <tr><th scope=\"col\">{date}</th><th scope=\"col\">{what}</th><th scope=\"col\">{who}</th><th scope=\"col\">{source}</th></tr>\n          </thead>\n",
        escape(&fill(t(lang, Key::GuideDeadlinesAbout), &[&year.to_string()]))
    ));
    // Первый взнос медстраховки — днём по прочтению программы (ядро,
    // `deadlines::safe`: январский взнос 20.02 — раньше заявления,
    // перенесённого на 22.02), со ссылкой на ответ её руководства (`row_note`).
    let answer = if health {
        format!(
            "<a href=\"{}\">{}</a>",
            guide_path(lang, Guide::Health),
            text(Key::GuideHealthAnswerThere)
        )
    } else {
        text(Key::GuideHealthAnswerThere)
    };
    for month in 1..=12 {
        let rows: Vec<&deadlines::Deadline> = terms
            .iter()
            .filter(|deadline| deadline.day.month() == month)
            .collect();
        if rows.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "          <tbody>\n            <tr class=\"month\"><th scope=\"rowgroup\" colspan=\"4\">{}</th></tr>\n",
            escape(&capitalized(&i18n::month_heading(lang, year, month, year)))
        ));
        for deadline in rows {
            let moved = row_note(lang, deadline, &answer, false)
                .map(|note| format!("<br />\n                <span class=\"note\">{note}</span>"))
                .unwrap_or_default();
            out.push_str(&format!(
                "            <tr>\n              <th scope=\"row\">{}{moved}</th>\n              <td data-label=\"{what}\">{}</td>\n              <td data-label=\"{who}\">{}</td>\n              <td data-label=\"{source}\" class=\"source\">{}</td>\n            </tr>\n",
                escape(&i18n::date(lang, deadline.day)),
                deadline_what(lang, deadline.kind, health),
                deadline_who(lang, all, deadline.kind),
                deadline_sources(lang, deadline.kind),
            ));
        }
        out.push_str("          </tbody>\n");
    }
    out.push_str("        </table>\n");
    // Взнос за декабрь платят уже в январе следующего года: в таблице года
    // его нет, а без этой строки декабрь выглядел бы месяцем без взноса.
    let december = year
        .checked_add(1)
        .and_then(|next| Some((Date::new(next, 1, 1)?, Date::new(next, 1, 31)?)));
    if let Some((first, last)) = december
        && let Some(due) = deadlines::general(first, last)
            .into_iter()
            .find(|deadline| deadline.kind == Kind::HealthMonth { year, month: 12 })
    {
        let moved = deadlines::moved(lang, due.kind, due.by_law)
            .map(|words| {
                format!(
                    "<br />\n          <span class=\"note\">{}</span>",
                    escape(&words)
                )
            })
            .unwrap_or_default();
        out.push_str(&format!(
            "        <p>{}{moved}</p>\n",
            escape(&fill(
                t(lang, Key::GuideDeadlinesDecember),
                &[&year.to_string(), &i18n::date(lang, due.day)]
            ))
        ));
    }
    if let Some(reading) =
        monthly_health(all, year).and_then(|(rule, due_day)| health_reading(lang, rule, due_day))
    {
        out.push_str(&format!("        <p>{}</p>\n", escape(&reading)));
    }
    out.push_str(&shift_note(lang, &terms));
    out.push_str(&subscription(lang));
    out
}

/// Ответ сверху руководства сроков (задача 128): сколько сроков в году
/// `year` (`count` — у `deadlines::general` этого года) и главные из них —
/// четыре дня квартала (`turnover_days`), день заявления (`turnover_application`),
/// день годовых платежей за прошлый год (`profit_tax`, как у
/// `deadlines::general`), число месяца взноса медстраховки с года, с
/// которого его платят помесячно (`monthly_health`), и день, до которого
/// заплатить первый (`deadlines::safe`). Дни — по закону, без
/// переноса: абзац цитируют без таблицы ниже, где у перенесённого
/// «заплатить надёжнее до него». Чего-то нет в правилах года — нет и абзаца:
/// половина ответа читалась бы целым.
fn deadlines_answer(lang: Lang, all: &rules::Rules, year: u16, count: usize) -> String {
    let Some(start) = Date::new(year, 1, 1) else {
        return String::new();
    };
    let quarters = turnover_days(lang, all, start);
    let application = rules::on(all.turnover_application(), start).map(|rule| rule.due);
    let annual = year
        .checked_sub(1)
        .and_then(|before| rules::for_year(all.profit_tax(), before));
    let (Some(quarters), Some(application), Some(annual), Some((health, due_day))) =
        (quarters, application, annual, monthly_health(all, year))
    else {
        return String::new();
    };
    let Some((first, _)) = deadlines::first_days(first_premium(health)) else {
        return String::new();
    };
    let count = u64::try_from(count).unwrap_or(u64::MAX);
    let terms = fill(
        plural(
            lang,
            count,
            Key::GuideTermsOne,
            Key::GuideTermsFew,
            Key::GuideTermsMany,
        ),
        &[&i18n::integer(
            lang,
            i64::try_from(count).unwrap_or(i64::MAX),
        )],
    );
    format!(
        "{}        <p class=\"answer\">{}</p>\n",
        short_mark(lang),
        escape(&fill(
            t(lang, Key::GuideDeadlinesAnswer),
            &[
                &year.to_string(),
                &terms,
                &quarters,
                &year.to_string(),
                &i18n::deadline_day(lang, application.month, application.day),
                &(year - 1).to_string(),
                &i18n::deadline_day(lang, annual.due.month, annual.due.day),
                &health.starts.year().to_string(),
                &i18n::month_day(lang, due_day),
                &i18n::date(lang, first),
            ],
        ))
    )
}

/// Год, за который ИП декларировал доход, чтобы платить взнос по записи
/// `rule`: год до её начала — ՀՕ-459-Ն, ст. 45, ч. 1, п. 5 (за 2025-й —
/// годовая ставка 2026-го) и п. 6, «բ» (за 2026-й — помесячно с 2027-го).
fn health_income_year(rule: &rules::HealthInsurance) -> u16 {
    rule.starts.year().saturating_sub(1)
}

/// Первый взнос помесячной записи `rule` — за январь года, с которого она
/// действует: у него одного два дня (`deadlines::first_days`).
fn first_premium(rule: &rules::HealthInsurance) -> Kind {
    Kind::HealthMonth {
        year: rule.starts.year(),
        month: 1,
    }
}

/// Почему у первого взноса две даты и чьё прочтение — сроки страниц
/// (`Key::GuideHealthReading`): под ответом руководства медстраховки и под
/// таблицей сроков. `due_day` — число месяца срока.
fn health_reading(lang: Lang, rule: &rules::HealthInsurance, due_day: u8) -> Option<String> {
    let (safe, by_law) = deadlines::first_days(first_premium(rule))?;
    let day = i18n::month_day(lang, due_day);
    Some(fill(
        t(lang, Key::GuideHealthReading),
        &[
            &day,
            &i18n::date(lang, by_law),
            &i18n::date(lang, safe),
            &day,
        ],
    ))
}

/// Руководство «Медстраховка ИП» (задача 128) по помесячной записи
/// `health_insurance` года `year` (`monthly_health`): ответ сверху — с
/// какого дня, сколько в месяц и за год, за кого платит государство, до
/// какого дня заплатить первый взнос и какие у закона прочтения — днём
/// с безопасной стороны и днём по прочтению программы, оба без переноса;
/// под ним — почему два дня, оглавление и разделы: кто платит (и кого закон
/// прямо не называет), сколько и когда (взносы года по месяцам — те же
/// сроки, что в общем календаре), чем этот год отличается от года годовой
/// ставки (запись года до `starts`), приостановка деятельности. Каждый
/// раздел — с источником записи. Записи нет — нет и разделов.
fn health_guide(lang: Lang, all: &rules::Rules, year: u16, checked: Date) -> String {
    let Some((rule, due_day)) = monthly_health(all, year) else {
        return String::new();
    };
    let (Some(from), Some(until)) = (
        Date::new(year, 1, 1),
        year.checked_add(1).and_then(|next| Date::new(next, 12, 31)),
    ) else {
        return String::new();
    };
    let months: Vec<deadlines::Deadline> = deadlines::general(from, until)
        .into_iter()
        .filter(
            |deadline| matches!(deadline.kind, Kind::HealthMonth { year: of, .. } if of == year),
        )
        .collect();
    let Some(first) = months.first() else {
        return String::new();
    };
    let text = |key: Key| escape(t(lang, key));
    let money = |drams: i64| i18n::money(lang, Money::new(drams, Currency::Amd));
    let monthly = money(rule.monthly);
    let yearly = money(rule.monthly.saturating_mul(12));
    let age = rule.state_pays_from_age.to_string();
    let source = tax_source(lang, &rule.source);
    // Первый взнос года — в ответе двумя днями по закону, без переноса: день
    // с безопасной стороны (`deadlines::safe`; ст. 46, ч. 12 в редакции
    // ՀՕ-500-Ն) и день по прочтению программы («за месяц — до числа
    // следующего», ст. 14, ч. 4 — `by_law` срока ядра). Совет — заплатить до
    // первого, а дальше каждый месяц, и в феврале тоже: по ст. 46, ч. 12
    // февральский платёж — уже за февраль (решения человека 2026-12-28).
    // Перенесённый с нерабочего дня ответ сроком не называет: перенос уплаты
    // ՊԵԿ не подтверждал, а ответ цитируют без слов под ним (решение человека
    // 2026-11-26). Январская строка взносов ниже, программа и календарь —
    // так же: правило — в ядре.
    let Some(safe) = deadlines::safe(first.kind) else {
        return String::new();
    };
    // Почему два дня и что сроки страницы — прочтение программы, сказано
    // сразу под ответом (сверка закона задач 128 и 185).
    let Some(reading) = health_reading(lang, rule, due_day) else {
        return String::new();
    };
    let reading = escape(&reading);
    let income = health_income_year(rule).to_string();
    let safe_date = i18n::date(lang, safe);
    let mut out = format!(
        "{}        <p class=\"answer\">{}</p>\n{}        <p class=\"note\">{reading}</p>\n",
        short_mark(lang),
        escape(&fill(
            t(lang, Key::GuideHealthAnswer),
            &[
                &i18n::date(lang, rule.starts),
                &income,
                &monthly,
                &yearly,
                &age,
                &safe_date,
                &safe_date,
                &i18n::date(lang, first.by_law),
                &i18n::deadline_day(lang, safe.month(), safe.day()),
                &i18n::month_day(lang, due_day),
            ],
        )),
        byline(lang),
    );
    // Год до помесячного взноса — годовой ставкой одной суммой с порогом
    // дохода прошлого года (`HealthBy::Year`): раздел «чем отличается» есть,
    // только когда такая запись есть.
    let before = rule.starts.year().checked_sub(1).and_then(|before| {
        let earlier = rules::for_year(all.health_insurance(), before)?;
        match earlier.by {
            rules::HealthBy::Year { income_over, due } => Some((before, earlier, income_over, due)),
            rules::HealthBy::Month { .. } => None,
        }
    });
    let mut sections = vec![
        (
            "who",
            text(Key::GuideHealthWho),
            format!(
                "        <p>{}</p>\n        <p>{}</p>\n        <p>{}</p>\n        <p>{}</p>\n        <p>{}</p>\n        <p>{}</p>\n        <p>{}</p>\n",
                text(Key::GuideHealthPayer),
                escape(&fill(
                    t(lang, Key::GuideHealthNoIncome),
                    &[&income, &rule.starts.year().to_string(), &income]
                )),
                escape(&fill(t(lang, Key::GuideHealthState), &[&age, &age])),
                text(Key::GuideHealthStateOthers),
                text(Key::AnnualHealthEmployed),
                text(Key::AnnualHealthStateless),
                source.trim_start(),
            ),
        ),
        (
            "amount",
            text(Key::GuideHealthAmount),
            health_months(
                lang,
                &months,
                &monthly,
                &yearly,
                due_day,
                year,
                Some(checked),
                &source,
            ),
        ),
    ];
    if let Some((before, earlier, income_over, due)) = before {
        sections.push((
            "before",
            escape(&fill(
                t(lang, Key::GuideHealthBefore),
                &[&rule.starts.year().to_string(), &before.to_string()],
            )),
            format!(
                "        <p>{}<br />\n{}        </p>\n        <p>{}</p>\n        <p>{}</p>\n",
                escape(&fill(
                    t(lang, Key::GuideHealthBeforeText),
                    &[
                        &before.to_string(),
                        &(before - 1).to_string(),
                        &money(income_over),
                        &money(earlier.monthly.saturating_mul(12)),
                        &i18n::date(lang, due),
                        &rule.starts.year().to_string(),
                        &income,
                    ],
                )),
                tax_source(lang, &earlier.source),
                escape(&fill(
                    t(lang, Key::GuideHealthAfterYear),
                    &[&before.to_string(), &rule.starts.year().to_string()]
                )),
                escape(&fill(
                    t(lang, Key::GuideHealthNewIe),
                    &[
                        &before.to_string(),
                        &(before - 1).to_string(),
                        &before.to_string(),
                        &rule.starts.year().to_string(),
                        &income
                    ]
                )),
            ),
        ));
    }
    sections.push((
        "stopped",
        text(Key::GuideHealthStopped),
        format!(
            "        <p>{}<br />\n{source}        </p>\n",
            escape(&fill(
                t(lang, Key::GuideHealthStoppedText),
                &[
                    &i18n::date(lang, rule.starts),
                    &i18n::date(lang, rule.starts),
                    &rule.starts.year().saturating_sub(1).to_string(),
                ],
            ))
        ),
    ));
    // «На этой странице» — как у руководств с шагами (`on_page`, задача 173).
    out.push_str(&format!(
        "        <nav class=\"contents\" aria-labelledby=\"on-page\">\n          <p class=\"on-page\" id=\"on-page\">{}</p>\n          <ul>\n",
        text(Key::GuideOnPage)
    ));
    for (id, heading, _) in &sections {
        out.push_str(&format!(
            "            <li><a href=\"#{id}\">{heading}</a></li>\n"
        ));
    }
    out.push_str("          </ul>\n        </nav>\n");
    out.push_str(&format!(
        "        <p>{}</p>\n",
        escape(&fill(
            t(lang, Key::TaxPageLead),
            &[&i18n::date(lang, checked)]
        ))
    ));
    for (id, heading, html) in sections {
        out.push_str(&format!("        <h2 id=\"{id}\">{heading}</h2>\n{html}"));
    }
    out
}

/// «Сколько и когда» руководства медстраховки: ставка за месяц и за год,
/// число месяца — и взносы года `year` по месяцам (`months` — те же сроки,
/// что в общем календаре, с переносом словами экрана сроков, а первый
/// взнос года — как в ответе сверху, `row_note`), как платить, чтобы взнос
/// был уплачен в срок (`Key::GuideHealthPayment`), строка о
/// переносе с источниками, источник записи и ссылка на все сроки года
/// (руководство сроков, когда оно есть на день сверки `checked`).
#[allow(clippy::too_many_arguments)]
fn health_months(
    lang: Lang,
    months: &[deadlines::Deadline],
    monthly: &str,
    yearly: &str,
    due_day: u8,
    year: u16,
    checked: Option<Date>,
    source: &str,
) -> String {
    let mut out = format!(
        "        <p>{}</p>\n        <ul class=\"deadlines\">\n",
        escape(&fill(
            t(lang, Key::GuideHealthAmountText),
            &[
                monthly,
                yearly,
                &i18n::month_day(lang, due_day),
                &year.to_string()
            ]
        ))
    );
    // Январский взнос — в согласии с ответом сверху (`row_note`).
    let answer = escape(t(lang, Key::GuideHealthAnswerHere));
    for deadline in months {
        let moved = row_note(lang, deadline, &answer, true)
            .map(|note| format!("<br />\n          <span class=\"note\">{note}</span>"))
            .unwrap_or_default();
        out.push_str(&format!(
            "          <li><strong>{}</strong>\u{a0}— {}{moved}</li>\n",
            escape(&i18n::date(lang, deadline.day)),
            deadline_what(lang, deadline.kind, false)
        ));
    }
    out.push_str("        </ul>\n");
    out.push_str(&format!(
        "        <p>{}</p>\n",
        escape(t(lang, Key::GuideHealthPayment))
    ));
    out.push_str(&format!("        <p>{}</p>\n", source.trim()));
    out.push_str(&shift_note(lang, months));
    if let Some(name) = guide_name(lang, Guide::Deadlines, checked) {
        out.push_str(&format!(
            "        <p class=\"actions\"><a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a></p>\n",
            guide_path(lang, Guide::Deadlines),
            escape(&name.link)
        ));
    }
    out
}

/// Что руководство подачи (задача 156) берёт из файла правил на день сверки:
/// запись срока расчёта и уплаты (`turnover_due` — источник шага уплаты),
/// запись формы (`turnover_form` — номера строк и источник полей) и строку
/// высоких технологий в ней. Чего-то нет — нет и страницы: шаги без номеров
/// строк и срока читались бы целым руководством.
struct Filing<'a> {
    due: &'a rules::Source,
    form: &'a rules::TurnoverForm,
    high_tech: &'a str,
}

fn filing(all: &rules::Rules, day: Date) -> Option<Filing<'_>> {
    let due = rules::on(all.turnover_due(), day)?;
    let form = rules::on(all.turnover_form(), day)?;
    let high_tech = form
        .lines
        .iter()
        .find(|line| line.kind == IncomeKind::HighTech)?;
    Some(Filing {
        due: &due.source,
        form,
        high_tech: &high_tech.row,
    })
}

/// Источники слов руководства подачи (задача 156), которых нет в файле
/// правил: программа по ним ничего не считает, а страница их говорит — что
/// расчёт подают электронно (НК, ст. 53, ч. 5; ст. 261, ч. 1 отсылает к ней)
/// с электронной подписью (ст. 4, ч. 1, п. 59), днём подачи — днём
/// уведомления системы (ст. 53, ч. 7), и что налог платят на единый счёт:
/// уплаченное учитывается днём зачисления, а в день срока гасится само
/// (ст. 325, ч. 1 и 4.2). Записью файла правил они не стали (как условие
/// о доле, `turnover::SHARE_CHECKED`, задача 154): версия правил от слов
/// страницы не растёт. Тексты сверены дословно по arlis.am (разведка задачи
/// 156) и 2027-01-01 с редакцией «Գործում է (01.01.2027-մինչ օրս)»: в ней они те
/// же (KV-188); сверили снова — сдвинуть `FILING_CHECKED`.
/// Носителей подписи — ID-карты и Mobile ID — закон не называет: их
/// предлагает страница входа file-online (снимок 01), а Mobile ID
/// подписывал в file-online сам автор (заявление 101, 2026-12-06).
struct FilingSources {
    /// Расчёт — электронно, с электронной подписью.
    efiling: rules::Source,
    /// Единый счёт и день уплаты.
    account: rules::Source,
}

fn filing_sources() -> FilingSources {
    let code = "ՀՕ-165-Ն ՀՀ հարկային օրենսգիրք";
    let url = "https://www.arlis.am/hy/acts/236071";
    let source = |article: &str| rules::Source {
        law: code.to_owned(),
        article: article.to_owned(),
        url: url.to_owned(),
        checked: FILING_CHECKED,
        also: Vec::new(),
        letters: Vec::new(),
    };
    FilingSources {
        efiling: source(FILING_EFILING),
        account: source(FILING_ACCOUNT),
    }
}

/// Статьи НК для [`filing_sources`]: подача расчёта электронно
/// с электронной подписью и единый счёт с днём уплаты — и день, когда их
/// текст сверен по arlis.am (редакция на этот день).
const FILING_CHECKED: Date = Date::new(2027, 1, 1).expect("1 января 2027 года в календаре есть");
const FILING_EFILING: &str = "հոդված 53, մասեր 5, 7; հոդված 4, մաս 1, կետ 59; հոդված 261, մաս 1";
const FILING_ACCOUNT: &str = "հոդված 325, մասեր 1, 4.2";

/// Руководство «Как подать расчёт налога с оборота самому» (задача 156) по
/// правилам дня сверки `checked`: ответ сверху — где подают, до какого дня
/// (`turnover_days`, как у страницы о налоге), что вписывают и что нужно
/// заранее; под ним — что это руководство Kvartik, а не ՊԵԿ, и что числа на
/// снимках — пример; оглавление; шаги со снимками кабинета ([`CABINET`]) и
/// программы ([`REPORT_SHOT`]) и источником у каждого правила — электронная
/// подача и подпись (`filing_sources`), поля формы (запись `turnover_form`),
/// срок уплаты (`turnover_due`) и единый счёт; раздел для тех, у кого
/// бухгалтер; день снимков. Номера строк — из записи формы, а не текстом.
fn filing_guide(lang: Lang, all: &rules::Rules, checked: Date, media: &Media) -> String {
    let (Some(filing), Some(days)) = (filing(all, checked), turnover_days(lang, all, checked))
    else {
        return String::new();
    };
    let text = |key: Key| escape(t(lang, key));
    let money = |drams: i64| i18n::money(lang, Money::new(drams, Currency::Amd));
    let sources = filing_sources();
    // Ставка строки высоких технологий на день снимков — в подписи снимка
    // строки 19: налог примера посчитан по ней.
    let rate = rates_on(all, CABINET_DAY)
        .find(|rate| rate.kind == IncomeKind::HighTech)
        .map(|rate| i18n::percent(lang, i64::from(rate.rate.hundredths())))
        .unwrap_or_default();
    let shot = |index: usize| {
        let (_, caption, alt) = CABINET[index];
        let caption = match caption {
            Key::GuideFileShotIncome => fill(
                t(lang, caption),
                &[&money(FILING_INCOME), &rate, &money(FILING_TAX)],
            ),
            _ => t(lang, caption).to_owned(),
        };
        media
            .cabinet
            .get(index)
            .map(|(full, phone)| {
                cabinet_figure(
                    full,
                    phone,
                    t(lang, alt),
                    &caption,
                    &shot_day(lang, CABINET_DAY),
                )
            })
            .unwrap_or_default()
    };
    let report = format!(
        r#"        <figure class="app">
          <img src="/{url}" width="{w}" height="{h}" alt="{alt}" loading="lazy" decoding="async" />
          <figcaption>{caption}</figcaption>
        </figure>
"#,
        url = media.report.url,
        w = media.report.width,
        h = media.report.height,
        alt = text(Key::GuideFileShotReportAlt),
        caption = escape(&fill(
            t(lang, Key::GuideFileShotReport),
            &[&money(FILING_INCOME), &money(FILING_TAX)]
        )),
    );
    let paragraph = |key: Key| format!("        <p>{}</p>\n", text(key));
    let sourced = |words: &str, source: &rules::Source| {
        format!(
            "        <p>{}<br />\n{}        </p>\n",
            escape(words),
            tax_source(lang, source)
        )
    };
    let fields = fill(
        t(lang, Key::GuideFileFieldsText),
        &[filing.high_tech, &filing.form.total, &filing.form.turnover],
    );
    // Файл для формы 286 (задача 157): кнопка — словами окна, начало имени
    // файла и день сверки окна загрузки — из ядра; следом — сверить числа
    // и только потом «Գրանցել» (решение человека 2026-12-17).
    let xml = format!(
        "        <p>{}</p>\n",
        escape(&fill(
            t(lang, Key::GuideFileXmlText),
            &[
                t(lang, Key::ReportFile),
                form286::FILE_PREFIX,
                &i18n::date(lang, form286::CHECKED),
            ],
        ))
    );
    let sections = [
        (
            "before",
            Key::GuideFileBefore,
            sourced(t(lang, Key::GuideFileBeforeText), &sources.efiling),
        ),
        (
            "numbers",
            Key::GuideFileNumbers,
            format!("{}{report}", paragraph(Key::GuideFileNumbersText)),
        ),
        (
            "form",
            Key::GuideFileForm,
            format!(
                "{}{}{}{}{}{}",
                paragraph(Key::GuideFileFormText),
                shot(0),
                shot(1),
                paragraph(Key::GuideFilePeriodText),
                shot(2),
                shot(3),
            ),
        ),
        (
            "prefill",
            Key::GuideFilePrefill,
            format!("{}{}", paragraph(Key::GuideFilePrefillText), shot(4)),
        ),
        (
            "fields",
            Key::GuideFileFields,
            format!(
                "{}{}{}{}{xml}{}",
                sourced(&fields, &filing.form.source),
                shot(5),
                paragraph(Key::GuideFileCodeText),
                shot(6),
                paragraph(Key::GuideFileXmlCheck),
            ),
        ),
        (
            "send",
            Key::GuideFileSend,
            sourced(t(lang, Key::GuideFileSendText), &sources.efiling),
        ),
        (
            "pay",
            Key::GuideFilePay,
            // Как платить по шагам — руководство уплаты (задача 163), если
            // его страница есть.
            format!(
                "{}{}{}",
                sourced(&fill(t(lang, Key::GuideFilePayText), &[&days]), filing.due),
                sourced(
                    &fill(t(lang, Key::GuideFilePayHow), &[PAY_BEFORE]),
                    &sources.account
                ),
                guide_name(lang, Guide::Pay, Some(checked))
                    .map(|name| format!(
                        "        <p><a href=\"{}\">{}</a></p>\n",
                        guide_path(lang, Guide::Pay),
                        escape(&name.link)
                    ))
                    .unwrap_or_default(),
            ),
        ),
        (
            "accountant",
            Key::GuideFileAccountant,
            // Бухгалтеру — и текст, и файл для формы 286: кнопки словами окна
            // (решение человека 2026-12-20).
            format!(
                "{}        <p>{}</p>\n",
                paragraph(Key::GuideFileAccountantText),
                escape(&fill(
                    t(lang, Key::GuideFileAccountantFile),
                    &[t(lang, Key::ReportCopyAll), t(lang, Key::ReportFile)],
                ))
            ),
        ),
    ];
    // Под оговоркой — то же предложение, что на главной (задача 159): у кого
    // Kvartik ещё нет, — ссылкой на блок «Месяц бесплатно» страницы языка.
    let mut out = guide_head(
        lang,
        &escape(&fill(t(lang, Key::GuideFileAnswer), &[&days])),
        Key::GuideFileNotSrc,
        &sections,
        !CABINET.is_empty(),
        &next_guide(lang, Guide::File, Some(checked)),
    );
    out.push_str(&format!(
        "        <p>{}</p>\n",
        escape(&fill(
            t(lang, Key::TaxPageLead),
            &[&i18n::date(lang, checked)]
        ))
    ));
    for (id, heading, html) in sections {
        out.push_str(&format!(
            "        <h2 id=\"{id}\">{}</h2>\n{html}",
            text(heading)
        ));
    }
    out.push_str(&format!(
        "        <p class=\"hint\">{}</p>\n",
        escape(&fill(
            t(lang, Key::GuideFileShotsDay),
            &[&i18n::date(lang, CABINET_DAY)]
        ))
    ));
    out
}

/// Метки руководства под заголовком (задача 173, стр. 9): сколько шагов и,
/// когда у шагов есть снимки кабинета или банка, — что они есть и что день
/// съёмки стоит под каждым (`shot_day`).
fn guide_tags(lang: Lang, steps: usize, shots: bool) -> String {
    let count = steps as u64;
    let mut tags = format!(
        "<span class=\"tag\">{}</span>",
        escape(&fill(
            plural(
                lang,
                count,
                Key::GuideStepsOne,
                Key::GuideStepsFew,
                Key::GuideStepsMany
            ),
            &[&count.to_string()]
        ))
    );
    if shots {
        tags.push_str(&format!(
            " <span class=\"tag\">{}</span> <span>{}</span>",
            escape(t(lang, Key::GuideWithShots)),
            escape(t(lang, Key::GuideShotDay))
        ));
    }
    format!("        <p class=\"tags\">{tags}</p>\n")
}

/// «Коротко» над ответом руководства (задача 173, стр. 9): ответ —
/// по-прежнему `p.answer`, а метка — свой абзац прямо над ним.
fn short_mark(lang: Lang) -> String {
    format!(
        "        <p class=\"short\">{}<span>{}</span></p>\n",
        glyph(ICON_INFO, ""),
        escape(t(lang, Key::GuideShort))
    )
}

/// Оглавление руководства — «На этой странице» видимым заголовком (задача
/// 173, стр. 9), а не только для диктора, как «Содержание» у страницы
/// о налоге; пункты — по якорям разделов `sections`.
fn on_page(lang: Lang, sections: &[(&str, Key, String)]) -> String {
    let mut out = format!(
        "        <nav class=\"contents\" aria-labelledby=\"on-page\">\n          <p class=\"on-page\" id=\"on-page\">{}</p>\n          <ul>\n",
        escape(t(lang, Key::GuideOnPage))
    );
    for (id, heading, _) in sections {
        out.push_str(&format!(
            "            <li><a href=\"#{id}\">{}</a></li>\n",
            escape(t(lang, *heading))
        ));
    }
    out.push_str("          </ul>\n        </nav>\n");
    out
}

/// Начало руководства с шагами (задачи 156, 162 и 163; вид — задача 173):
/// метки, «Коротко» над ответом `answer` (уже экранирован), строка автора,
/// оговорка `note`, «Месяц бесплатно» и «На этой странице». Шагов — разделов
/// без «у кого бухгалтер»: так их считает `features/site.md` («семь шагов
/// и раздел»). `shots` — у шагов есть снимки кабинета или банка, `next` —
/// карточка следующего руководства (`next_guide`): она стоит рядом
/// с оглавлением (`.side`), и с 80rem обе — справа от текста (стр. 9).
fn guide_head(
    lang: Lang,
    answer: &str,
    note: Key,
    sections: &[(&str, Key, String)],
    shots: bool,
    next: &str,
) -> String {
    let steps = sections
        .iter()
        .filter(|(id, _, _)| *id != "accountant")
        .count();
    // Под оговоркой — то же предложение, что на главной (задача 159): у кого
    // Kvartik ещё нет, — ссылкой на блок «Месяц бесплатно» страницы языка.
    format!(
        "{}{}        <p class=\"answer\">{answer}</p>\n{}        <p class=\"note\">{}</p>\n        <p class=\"free\"><a href=\"{}#free\">{}</a></p>\n        <div class=\"side\">\n{}{next}        </div>\n",
        guide_tags(lang, steps, shots),
        short_mark(lang),
        byline(lang),
        escape(t(lang, note)),
        url(lang),
        escape(t(lang, Key::GuideFileFree)),
        on_page(lang, sections),
    )
}

/// Следующее руководство (задача 173, стр. 9): подача → уплата → расчётный
/// документ. Нет следующего или его страницы — нет и карточки.
fn next_guide(lang: Lang, guide: Guide, checked: Option<Date>) -> String {
    let next = match guide {
        Guide::File => Guide::Pay,
        Guide::Pay => Guide::Settle,
        Guide::Deadlines | Guide::Health | Guide::Settle => return String::new(),
    };
    guide_name(lang, next, checked)
        .map(|name| {
            let path = guide_path(lang, next);
            format!(
                "        <aside class=\"next\" aria-labelledby=\"next\">\n          <p class=\"on-page\" id=\"next\">{}</p>\n          <p><a href=\"{path}\">{}{}</a></p>\n          <p class=\"note\">{path}</p>\n        </aside>\n",
                escape(t(lang, Key::GuideNext)),
                escape(&name.link),
                glyph(ICON_FORWARD, ""),
            )
        })
        .unwrap_or_default()
}

/// День съёмки под снимком кабинета или банка (задача 173, стр. 9: «День
/// съёмки — под каждым снимком», `guide_tags`) — числом в конце подписи, уже
/// размеченным; `day` — день снимков руководства.
fn shot_day(lang: Lang, day: Date) -> String {
    format!(
        " <span class=\"day\">{}</span>",
        escape(&i18n::date(lang, day))
    )
}

/// Снимок кабинета (задача 156): ссылкой на полный файл — на телефоне его
/// открывают и увеличивают, — с выбором ширины по плотности экрана
/// (`srcset`: телефон с плотностью 2 и выше берёт полный, с 1 — 360 точек)
/// и размером в разметке, по мере прокрутки; не шире своих точек — снимок
/// не растягивается. Подпись — расшифровка номеров меток.
fn cabinet_figure(full: &Picture, phone: &Picture, alt: &str, caption: &str, day: &str) -> String {
    format!(
        r#"        <figure class="cabinet">
          <a href="/{full}"><img src="/{full}" srcset="/{phone} {pw}w, /{full} {fw}w" sizes="(max-width: {fw}px) 100vw, {fw}px" width="{fw}" height="{fh}" alt="{alt}" loading="lazy" decoding="async" /></a>
          <figcaption>{caption}{day}</figcaption>
        </figure>
"#,
        full = full.url,
        phone = phone.url,
        pw = phone.width,
        fw = full.width,
        fh = full.height,
        alt = escape(alt),
        caption = escape(caption),
    )
}

/// Снимок экрана телефона (руководство уплаты, задача 163): узкой колонкой
/// телефона, как экран Kvartik у подачи (`.guide figure.app`, 18rem), —
/// ссылкой на полный файл (его открывают и увеличивают), с выбором ширины по
/// плотности экрана (`srcset`: 360 точек и полный, 540) и размером
/// в разметке, по мере прокрутки. Подпись — расшифровка номеров меток.
fn phone_figure(full: &Picture, phone: &Picture, alt: &str, caption: &str, day: &str) -> String {
    format!(
        r#"        <figure class="app">
          <a href="/{full}"><img src="/{full}" srcset="/{phone} {pw}w, /{full} {fw}w" sizes="18rem" width="{fw}" height="{fh}" alt="{alt}" loading="lazy" decoding="async" /></a>
          <figcaption>{caption}{day}</figcaption>
        </figure>
"#,
        full = full.url,
        phone = phone.url,
        pw = phone.width,
        fw = full.width,
        fh = full.height,
        alt = escape(alt),
        caption = escape(caption),
    )
}

/// Запись срока расчёта и уплаты (`turnover_due`) на день сверки — её дни
/// говорит ответ руководства уплаты (задача 163), а источник стоит у шага
/// «Сколько и до какого дня». Нет записи — нет и страницы: руководство без
/// срока читалось бы целым.
fn paying(all: &rules::Rules, day: Date) -> Option<&rules::Source> {
    rules::on(all.turnover_due(), day).map(|due| &due.source)
}

/// Источники слов руководства уплаты (задача 163), которых нет в файле
/// правил: программа по ним ничего не считает, а страница их говорит, —
/// как у руководства подачи (`filing_sources`). Сверены по тексту НК на
/// arlis.am, скачанному `/print/act` 2026-12-11, и 2027-01-01 — с редакцией
/// «Գործում է (01.01.2027-մինչ օրս)» (`PAY_CHECKED`; KV-188): ст. 18 и 325 в ней
/// те же; сверили снова — сдвинуть день.
struct PayingSources {
    /// Уплата налога — день зачисления на единый счёт (НК, ст. 18, ч. 4):
    /// главная статья страницы (решение человека 2026-12-11).
    day: rules::Source,
    /// Платят на единый счёт, назначение платежа не учитывается,
    /// плательщика узнают прежде всего по ՀՎՀՀ, а чужой ՀՎՀՀ гасит чужой
    /// налог без возврата (ст. 18, ч. 5, п. 1 и 2; ч. 6; п. 1 — с ревью
    /// налога задачи 163: на нём стоит первое предложение абзаца), и ՀՎՀՀ —
    /// в его поле, а не в назначении: так просит ՊԵԿ
    /// (новость src.am от 22.08.2025, `getNews/1154` — о налоге с аренды
    /// у физлиц, но о том же поле банка).
    payer: rules::Source,
    /// Другие долги гасятся раньше (ст. 325, ч. 5 и 6) — одной фразой
    /// (решение человека 2026-12-11).
    debts: rules::Source,
}

fn paying_sources() -> PayingSources {
    let code = "ՀՕ-165-Ն ՀՀ հարկային օրենսգիրք";
    let url = "https://www.arlis.am/hy/acts/236071";
    let source = |article: &str, also: Vec<rules::Also>| rules::Source {
        law: code.to_owned(),
        article: article.to_owned(),
        url: url.to_owned(),
        checked: PAY_CHECKED,
        also,
        letters: Vec::new(),
    };
    PayingSources {
        day: source(PAY_DAY, Vec::new()),
        payer: source(
            PAY_PAYER,
            vec![rules::Also {
                law: "ՀՀ պետական եկամուտների կոմիտե".to_owned(),
                article: "նորություն, 22.08.2025".to_owned(),
                url: "https://www.src.am/am/getNews/1154".to_owned(),
            }],
        ),
        debts: source(PAY_DEBTS, Vec::new()),
    }
}

/// Статьи НК для [`paying_sources`] и день, когда их текст и новость ՊԵԿ
/// сверены.
const PAY_CHECKED: Date = Date::new(2027, 1, 1).expect("1 января 2027 года в календаре есть");
const PAY_DAY: &str = "հոդված 18, մաս 4";
const PAY_PAYER: &str = "հոդված 18, մաս 5, կետեր 1, 2; մաս 6";
const PAY_DEBTS: &str = "հոդված 325, մասեր 5, 6";

/// Руководство «Как уплатить налог с оборота» (задача 163) по правилам дня
/// сверки `checked`: ответ сверху — дни срока (`turnover_days`, как у
/// подачи), единый счёт (`UNIFIED_ACCOUNT`, из ядра) и день уплаты — день
/// зачисления; под ним — что это руководство Kvartik, а не ՊԵԿ и не банка,
/// и что на снимках пример и личное закрыто; оглавление; семь шагов:
/// сумма и срок в Kvartik (срок — с источником записи `turnover_due`), куда
/// и с каким ՀՎՀՀ (ст. 18, ч. 5–6, новость ՊԵԿ; другие долги — ст. 325),
/// когда (ст. 18, ч. 4), кабинет ՊԵԿ и Fastbank — по снимкам ([`PAYING`]),
/// другой банк — без шагов, отметка уплаты в Kvartik; день снимков.
/// Строки о дне сверки правил (`TaxPageLead`) у страницы нет: её числа —
/// не только из файла правил (счёт — ՊԵԿ, комиссия — кабинет), а у каждого
/// правила свой источник с днём.
fn paying_guide(lang: Lang, all: &rules::Rules, checked: Date, media: &Media) -> String {
    let (Some(due), Some(days)) = (paying(all, checked), turnover_days(lang, all, checked)) else {
        return String::new();
    };
    let text = |key: Key| escape(t(lang, key));
    let sources = paying_sources();
    let money = |drams: i64| i18n::money(lang, Money::new(drams, Currency::Amd));
    // Налог на снимке поручения и сумма к списанию с комиссией сверху — шаг 4
    // и подпись снимка (решение человека 2026-12-11).
    let (fee_tax, fee_charge) = (money(PAY_FEE_SHOT), money(cabinet_charge(PAY_FEE_SHOT)));
    let day = shot_day(lang, PAY_SHOTS_DAY);
    let shot = |index: usize| {
        let (_, caption, alt, screen) = PAYING[index];
        let caption = match caption {
            Key::GuidePayShotForm => fill(t(lang, caption), &[UNIFIED_ACCOUNT]),
            Key::GuidePayShotOrder => fill(t(lang, caption), &[&fee_tax, &fee_charge]),
            _ => t(lang, caption).to_owned(),
        };
        media
            .paying
            .get(index)
            .map(|(full, phone)| match screen {
                Screen::Desktop => cabinet_figure(full, phone, t(lang, alt), &caption, &day),
                Screen::Phone => phone_figure(full, phone, t(lang, alt), &caption, &day),
            })
            .unwrap_or_default()
    };
    let paragraph = |key: Key| format!("        <p>{}</p>\n", text(key));
    let filled =
        |key: Key, with: &[&str]| format!("        <p>{}</p>\n", escape(&fill(t(lang, key), with)));
    let sourced = |words: &str, source: &rules::Source| {
        format!(
            "        <p>{}<br />\n{}        </p>\n",
            escape(words),
            tax_source(lang, source)
        )
    };
    let fee = i18n::percent(lang, PAY_CABINET_FEE);
    let sections = [
        (
            "amount",
            Key::GuidePayAmount,
            format!(
                "{}{}",
                paragraph(Key::GuidePayAmountText),
                sourced(&fill(t(lang, Key::GuideFilePayText), &[&days]), due),
            ),
        ),
        (
            "account",
            Key::GuidePayAccount,
            format!(
                "{}{}",
                sourced(
                    &fill(t(lang, Key::GuidePayAccountText), &[UNIFIED_ACCOUNT]),
                    &sources.payer
                ),
                sourced(t(lang, Key::GuidePayDebtsText), &sources.debts),
            ),
        ),
        (
            "when",
            Key::GuidePayWhen,
            sourced(
                &fill(t(lang, Key::GuidePayWhenText), &[PAY_BEFORE, PAY_BEFORE]),
                &sources.day,
            ),
        ),
        (
            "cabinet",
            Key::GuidePayCabinet,
            format!(
                "{}{}{}{}{}",
                paragraph(Key::GuidePayCabinetText),
                shot(0),
                filled(Key::GuidePayOrderText, &[UNIFIED_ACCOUNT]),
                filled(
                    Key::GuidePayCabinetNotes,
                    &[&fee, &fee_tax, &fee_charge, PAY_BEFORE]
                ),
                shot(1),
            ),
        ),
        (
            "bank",
            Key::GuidePayBank,
            format!(
                "{}{}{}{}{}{}{}{}{}{}{}",
                paragraph(Key::GuidePayBankText),
                shot(2),
                shot(3),
                paragraph(Key::GuidePayBankNotHere),
                paragraph(Key::GuidePayBankOffice),
                shot(4),
                filled(Key::GuidePayBankForm, &[UNIFIED_ACCOUNT]),
                shot(5),
                paragraph(Key::GuidePayBankPayer),
                shot(6),
                paragraph(Key::GuidePayBankLater),
            ),
        ),
        (
            "other",
            Key::GuidePayOther,
            filled(Key::GuidePayOtherText, &[UNIFIED_ACCOUNT]),
        ),
        (
            "after",
            Key::GuidePayAfter,
            paragraph(Key::GuidePayAfterText),
        ),
    ];
    // Под оговоркой — то же предложение, что у руководства подачи: у кого
    // Kvartik ещё нет, — ссылкой на блок «Месяц бесплатно» страницы языка.
    let mut out = guide_head(
        lang,
        &escape(&fill(
            t(lang, Key::GuidePayAnswer),
            &[&days, UNIFIED_ACCOUNT, PAY_BEFORE],
        )),
        Key::GuidePayNotSrc,
        &sections,
        !PAYING.is_empty(),
        &next_guide(lang, Guide::Pay, Some(checked)),
    );
    for (id, heading, html) in sections {
        out.push_str(&format!(
            "        <h2 id=\"{id}\">{}</h2>\n{html}",
            text(heading)
        ));
    }
    out.push_str(&format!(
        "        <p class=\"hint\">{}</p>\n",
        escape(&fill(
            t(lang, Key::GuidePayShotsDay),
            &[&i18n::date(lang, PAY_SHOTS_DAY)]
        ))
    ));
    out
}

/// Запись срока расчётного документа (`settlement_due`) на день сверки —
/// её источник стоит у шага «Кто, кому и когда» руководства расчётного
/// документа (задача 162). Нет записи — нет и страницы: шаги без срока
/// читались бы целым руководством.
fn settling(all: &rules::Rules, day: Date) -> Option<&rules::Source> {
    rules::on(all.settlement_due(), day).map(|due| &due.source)
}

/// Источники слов руководства расчётного документа (задача 162), которых
/// нет в файле правил: программа по ним ничего не считает, а страница их
/// говорит, — как у руководства уплаты (`paying_sources`). Сверены дословно
/// по тексту arlis.am, скачанному `/print/act` 2026-12-11, и 2027-01-01
/// (`SETTLE_CHECKED`; KV-188) — с редакциями НК и постановления 1257-Ն
/// «Գործում է (01.01.2027-մինչ օրս)»: названные пункты в них те же. N 1643-Ն
/// добавил в прил. 1, п. 1, 10 и 73 электронный чек рядом с чеком ККМ, N 1560-Ն
/// — п. 6 прил. 2 о новом налоговом счёте (НДС) вместо отменённого; об услугах
/// ИП без НДС в них нет. Сверили снова — сдвинуть день.
struct SettlingSources {
    /// ИП выписывает расчётные документы (НК, ст. 56, ч. 1) электронно
    /// (ч. 3); не плательщик НДС налоговых счетов не выписывает, а вместо
    /// них — «հաշիվ վավերագիր» (ст. 67, ч. 1, п. 1 и ч. 2: ч. 2 отсылает
    /// к ч. 1; находка refuter ревью задачи 162).
    who: rules::Source,
    /// Чек ККМ вместо документа при услугах населению (ст. 56, ч. 2).
    receipt: rules::Source,
    /// Кто вправе выписывать и что документ — от имени того, кто вошёл
    /// через систему подачи отчётности (1257-Ն, прил. 1, п. 6, 24).
    login: rules::Source,
    /// Документ по данным другой программы в формате ՊԵԿ (прил. 1, п. 31).
    upload: rules::Source,
    /// Подпись, серия-номер, неизменность подписанного, подтверждение
    /// покупателем (прил. 1, п. 6, 12, 29, 33).
    issue: rules::Source,
    /// Отмена по инициативе исполнителя (НК, ст. 56, ч. 10) и её порядок
    /// с 15 днями покупателю (1257-Ն, прил. 2, п. 5).
    cancel: rules::Source,
}

fn settling_sources() -> SettlingSources {
    let code = |article: &str, also: Vec<rules::Also>| rules::Source {
        law: SETTLE_CODE.to_owned(),
        article: article.to_owned(),
        url: SETTLE_CODE_URL.to_owned(),
        checked: SETTLE_CHECKED,
        also,
        letters: Vec::new(),
    };
    let decision = |article: &str| rules::Source {
        law: SETTLE_DECISION.to_owned(),
        article: article.to_owned(),
        url: SETTLE_DECISION_URL.to_owned(),
        checked: SETTLE_CHECKED,
        also: Vec::new(),
        letters: Vec::new(),
    };
    SettlingSources {
        who: code(SETTLE_WHO, Vec::new()),
        receipt: code(SETTLE_RECEIPT, Vec::new()),
        login: decision(SETTLE_LOGIN),
        upload: decision(SETTLE_UPLOAD),
        issue: decision(SETTLE_ISSUE),
        cancel: code(
            SETTLE_CANCEL,
            vec![rules::Also {
                law: SETTLE_DECISION.to_owned(),
                article: SETTLE_CANCEL_ORDER.to_owned(),
                url: SETTLE_DECISION_URL.to_owned(),
            }],
        ),
    }
}

/// Акты и статьи для [`settling_sources`] и день, когда их текст сверен.
const SETTLE_CHECKED: Date = Date::new(2027, 1, 1).expect("1 января 2027 года в календаре есть");
const SETTLE_CODE: &str = "ՀՕ-165-Ն ՀՀ հարկային օրենսգիրք";
const SETTLE_CODE_URL: &str = "https://www.arlis.am/hy/acts/236071";
const SETTLE_DECISION: &str = "ՀՀ կառավարության 05.10.2017 N 1257-Ն որոշում";
const SETTLE_DECISION_URL: &str = "https://www.arlis.am/hy/acts/235389";
const SETTLE_WHO: &str = "հոդված 56, մասեր 1, 3; հոդված 67, մաս 1, կետ 1; մաս 2";
const SETTLE_RECEIPT: &str = "հոդված 56, մաս 2";
const SETTLE_LOGIN: &str = "հավելված 1, կետեր 6, 24";
const SETTLE_UPLOAD: &str = "հավելված 1, կետ 31";
const SETTLE_ISSUE: &str = "հավելված 1, կետեր 6, 12, 29, 33";
const SETTLE_CANCEL: &str = "հոդված 56, մաս 10";
const SETTLE_CANCEL_ORDER: &str = "հավելված 2, կետ 5";

/// Руководство «Как выписать расчётный документ за услугу в системе ՊԵԿ»
/// (задача 162) по правилам дня сверки `checked`: ответ сверху, строка
/// автора, «руководство Kvartik, а не ՊԵԿ; снимков системы пока нет»,
/// «Месяц бесплатно», оглавление, семь шагов и раздел для того, у кого
/// документы выписывает бухгалтер. Источник — у каждого правила: кто
/// и какой документ (НК, ст. 56, 67), срок (запись `settlement_due`), чек
/// ККМ (ст. 56, ч. 2), вход, загрузка и подпись (1257-Ն, прил. 1), отмена
/// (ст. 56, ч. 10 и 1257-Ն, прил. 2). Экран программы — карточка акта
/// ([`SETTLE_SHOT`]); снимки системы ([`SETTLING`]) встают под свои шаги.
/// Строки о дне сверки правил (`TaxPageLead`) нет: слова страницы — не
/// только из файла правил, как у руководства уплаты.
fn settling_guide(lang: Lang, all: &rules::Rules, checked: Date, media: &Media) -> String {
    let Some(due) = settling(all, checked) else {
        return String::new();
    };
    let text = |key: Key| escape(t(lang, key));
    let sources = settling_sources();
    let paragraph = |key: Key| format!("        <p>{}</p>\n", text(key));
    let sourced = |words: &str, source: &rules::Source| {
        format!(
            "        <p>{}<br />\n{}        </p>\n",
            escape(words),
            tax_source(lang, source)
        )
    };
    // Снимки системы ՊԵԿ шага `step` — по порядку [`SETTLING`].
    let system = |step: &str| -> String {
        SETTLING
            .iter()
            .zip(&media.settling)
            .filter(|((_, at, _, _), _)| *at == step)
            .map(|((_, _, caption, alt), (full, phone))| {
                cabinet_figure(full, phone, t(lang, *alt), t(lang, *caption), "")
            })
            .collect()
    };
    let card = format!(
        r#"        <figure class="app">
          <img src="/{url}" width="{w}" height="{h}" alt="{alt}" loading="lazy" decoding="async" />
          <figcaption>{caption}</figcaption>
        </figure>
"#,
        url = media.settle.url,
        w = media.settle.width,
        h = media.settle.height,
        alt = text(Key::GuideSettleShotCardAlt),
        caption = text(Key::GuideSettleShotCard),
    );
    let sections = [
        (
            "who",
            Key::GuideSettleWho,
            format!(
                "{}{}{}",
                sourced(t(lang, Key::GuideSettleWhoText), &sources.who),
                sourced(t(lang, Key::GuideSettleDueText), due),
                sourced(t(lang, Key::GuideSettleReceiptText), &sources.receipt),
            ),
        ),
        (
            "file",
            Key::GuideSettleFile,
            format!(
                "        <p>{}</p>\n{card}{}",
                escape(&fill(t(lang, Key::GuideSettleFileText), &[FILE_PREFIX])),
                paragraph(Key::GuideSettleFileNone),
            ),
        ),
        (
            "login",
            Key::GuideSettleLogin,
            format!(
                "{}{}",
                sourced(t(lang, Key::GuideSettleLoginText), &sources.login),
                system("login"),
            ),
        ),
        (
            "upload",
            Key::GuideSettleUpload,
            format!(
                "{}{}",
                sourced(t(lang, Key::GuideSettleUploadText), &sources.upload),
                system("upload"),
            ),
        ),
        (
            "issue",
            Key::GuideSettleIssue,
            format!(
                "{}{}",
                sourced(t(lang, Key::GuideSettleIssueText), &sources.issue),
                system("issue"),
            ),
        ),
        (
            "mark",
            Key::GuideSettleMark,
            paragraph(Key::GuideSettleMarkText),
        ),
        (
            "mistake",
            Key::GuideSettleMistake,
            sourced(t(lang, Key::GuideSettleMistakeText), &sources.cancel),
        ),
        (
            "accountant",
            Key::GuideSettleAccountant,
            paragraph(Key::GuideSettleAccountantText),
        ),
    ];
    // Под оговоркой — то же предложение, что у руководств подачи и уплаты:
    // у кого Kvartik ещё нет, — ссылкой на блок «Месяц бесплатно».
    let mut out = guide_head(
        lang,
        &text(Key::GuideSettleAnswer),
        Key::GuideSettleNotSrc,
        &sections,
        !SETTLING.is_empty(),
        &next_guide(lang, Guide::Settle, Some(checked)),
    );
    for (id, heading, html) in sections {
        out.push_str(&format!(
            "        <h2 id=\"{id}\">{}</h2>\n{html}",
            text(heading)
        ));
    }
    out
}

/// Вопрос раздела «Вопросы» и ответ на него частями (задачи 93 и 134). Из
/// одних частей пишутся и разметка (`faq_html`), и текст ответа в описании
/// для поисковиков (`Faq::text`, JSON-LD `FAQPage` лендинга): в данных — ровно
/// видимые слова, и разойтись им не на чем.
struct Faq {
    question: Key,
    answer: Vec<Part>,
}

/// Часть ответа. Текст в ней ещё не экранирован: экранирует разметка.
enum Part {
    /// Абзац.
    Text(String),
    /// Абзац-шаблон с ссылкой на месте `{}`: адрес от корня сайта и её слова.
    Link {
        template: &'static str,
        href: String,
        label: &'static str,
    },
    /// Список с подписью над ним — «что даёт ключ» (`i18n::LICENSE_WITH_TERM`,
    /// `LICENSE_ALWAYS`).
    List { title: Key, items: &'static [Key] },
}

impl Faq {
    /// Ответ текстом для описания поисковикам: абзацы — через пустую строку,
    /// пункты списка — каждый своей строкой под подписью, у ссылки — её слова.
    fn text(&self, lang: Lang) -> String {
        let parts: Vec<String> = self
            .answer
            .iter()
            .map(|part| match part {
                Part::Text(text) => text.clone(),
                Part::Link {
                    template, label, ..
                } => fill(template, &[*label]),
                Part::List { title, items } => {
                    let mut lines = vec![t(lang, *title)];
                    lines.extend(items.iter().map(|&item| t(lang, item)));
                    lines.join("\n")
                }
            })
            .collect();
        parts.join("\n\n")
    }
}

/// «Вопросы» — каждый раскрывается сам, без скрипта (`<details>`: CSP
/// встроенных скриптов не пускает), под заголовком с якорем `#faq`: на него
/// ведут меню шапки и ссылки «Купить». Отступы — как у страницы «Купить»,
/// где раздел стоит в статье.
fn faq_html(lang: Lang, items: &[Faq]) -> String {
    let mut out = format!(
        "        <h2 id=\"faq\">{}</h2>\n        <div class=\"faq\">\n",
        escape(t(lang, Key::BuyFaq))
    );
    for item in items {
        out.push_str(&format!(
            "          <details>\n            <summary>{}</summary>\n",
            escape(t(lang, item.question))
        ));
        for part in &item.answer {
            match part {
                Part::Text(text) => out.push_str(&format!("            <p>{}</p>\n", escape(text))),
                Part::Link {
                    template,
                    href,
                    label,
                } => out.push_str(&format!(
                    "            <p>{}</p>\n",
                    linked(
                        template,
                        &format!("<a href=\"{href}\">{}</a>", escape(label))
                    )
                )),
                Part::List { title, items } => {
                    out.push_str(&format!(
                        "            <p class=\"list-title\">{}</p>\n            <ul>\n",
                        escape(t(lang, *title))
                    ));
                    for &item in *items {
                        out.push_str(&format!(
                            "              <li>{}</li>\n",
                            escape(t(lang, item))
                        ));
                    }
                    out.push_str("            </ul>\n");
                }
            }
        }
        out.push_str("          </details>\n");
    }
    out.push_str("        </div>\n");
    out
}

/// Списки «что даёт ключ» — те же, что на экране лицензии (задача 93).
fn key_lists() -> [Part; 2] {
    [
        Part::List {
            title: Key::LicenseWithTerm,
            items: &i18n::LICENSE_WITH_TERM,
        },
        Part::List {
            title: Key::LicenseAlways,
            items: &i18n::LICENSE_ALWAYS,
        },
    ]
}

/// «Вопросы» страницы «Купить» (задача 93): сколько устройств, как перенести
/// ключ, что без него, несколько ИП и когда продлевать. Ответы — те же
/// строки, что на экране лицензии и экране ИП программы, и списки «что даёт
/// ключ» — те же: тексты не разойдутся. Числа — у карточки тарифа выше, из
/// ядра.
fn buy_faq(lang: Lang) -> Vec<Faq> {
    let text = |key: Key| t(lang, key).to_owned();
    let move_backup = fill(
        t(lang, Key::LicenseMoveBackup),
        &[
            t(lang, Key::BackupMake),
            t(lang, Key::WelcomeHaveBackup),
            t(lang, Key::BackupRestore),
        ],
    );
    let move_key = fill(
        t(lang, Key::LicenseMoveKey),
        &[
            t(lang, Key::NavProfile),
            t(lang, Key::LicenseTitle),
            t(lang, Key::LicenseCopy),
        ],
    );
    let mut without = vec![Part::Text(fill(
        t(lang, Key::LicenseFreeDocuments),
        &[&free_documents(lang)],
    ))];
    without.extend(key_lists());
    vec![
        Faq {
            question: Key::BuyFaqDevices,
            answer: vec![
                Part::Text(text(Key::LicenseDevicesKey)),
                Part::Text(text(Key::LicenseDevicesData)),
            ],
        },
        Faq {
            question: Key::BuyFaqMove,
            answer: vec![
                Part::Text(move_backup),
                Part::Text(move_key),
                Part::Text(text(Key::LicenseDevicesApple)),
            ],
        },
        Faq {
            question: Key::BuyFaqWithout,
            answer: without,
        },
        Faq {
            question: Key::BuyFaqOffice,
            answer: vec![Part::Text(format!(
                "{} {}",
                t(lang, Key::OfficeKeyEach),
                office_pro(lang)
            ))],
        },
        Faq {
            question: Key::BuyFaqRenew,
            answer: vec![Part::Text(format!(
                "{} {}",
                t(lang, Key::BuyFaqRenewWhen),
                t(lang, Key::LicenseRenewKeeps)
            ))],
        },
    ]
}

/// «Вопросы» лендинга (задача 134) — главные сомнения человека из поста:
/// что с данными, что после ключа, правильно ли считает. Ответы — строками,
/// которые уже есть, где они есть: карточками «Где ваши данные», словами
/// первого экрана о ключе, списками «что даёт ключ», оговоркой и днём сверки
/// подвала (`checked`; нет его — нет и абзаца), — и только о том, что
/// программа делает в своей версии: страница, обещающая другое, — дефект.
fn landing_faq(lang: Lang, checked: Option<Date>) -> Vec<Faq> {
    let text = |key: Key| t(lang, key).to_owned();
    let mut key_ends = vec![Part::Text(text(Key::LandingFaqKeyEndsText))];
    key_ends.extend(key_lists());
    let mut right = vec![Part::Text(fill(
        t(lang, Key::LandingFaqRightText),
        &[t(lang, Key::TaxTitle), t(lang, Key::TaxHow)],
    ))];
    if let Some(day) = checked {
        right.push(Part::Text(fill(
            t(lang, Key::LandingRulesChecked),
            &[&i18n::date(lang, day)],
        )));
    }
    right.push(Part::Link {
        template: t(lang, Key::LandingFaqTaxPage),
        href: tax_path(lang).to_owned(),
        label: t(lang, Key::TaxPageLink),
    });
    right.push(Part::Text(text(Key::LandingDisclaimer)));
    vec![
        Faq {
            question: Key::LandingFaqWhere,
            answer: vec![
                Part::Text(text(Key::LandingDataDeviceText)),
                Part::Text(text(Key::LandingDataLeaves)),
                Part::Text(text(Key::LandingDataOrder)),
                Part::Link {
                    template: t(lang, Key::LandingFaqPrivacy),
                    href: Legal::Privacy.path(lang).to_owned(),
                    label: t(lang, Key::LandingFaqPrivacyLink),
                },
            ],
        },
        Faq {
            question: Key::LandingFaqLost,
            answer: vec![
                Part::Text(backup_text(lang)),
                Part::Text(text(Key::LandingDataCloudText)),
                Part::Text(fill(
                    t(lang, Key::LandingFaqLostText),
                    &[t(lang, Key::WelcomeHaveBackup)],
                )),
            ],
        },
        Faq {
            question: Key::LandingFaqOffline,
            answer: vec![Part::Text(text(Key::LandingFaqOfflineText))],
        },
        Faq {
            question: Key::LandingFaqTry,
            answer: vec![
                Part::Text(trial_text(lang)),
                Part::Text(text(Key::WelcomeWithoutKey)),
            ],
        },
        Faq {
            question: Key::LandingFaqKeyEnds,
            answer: key_ends,
        },
        Faq {
            question: Key::LandingFaqRight,
            answer: right,
        },
        Faq {
            question: Key::LandingFaqAccountant,
            answer: vec![Part::Text(text(Key::LandingFaqAccountantText))],
        },
    ]
}

/// «Или один ключ «Pro» на 10 ИП…» (задача 103) — после «ключ у каждого ИП
/// свой» в ответе «У меня несколько ИП», не экранирован.
fn office_pro(lang: Lang) -> String {
    fill(
        t(lang, Key::OfficeKeyPro),
        &[
            t(lang, Key::PlanPro),
            &PRO_SEATS.to_string(),
            t(lang, Key::OfficeTitle),
        ],
    )
}

/// Шаблон с одним `{}`, на месте которого — готовая разметка `link`:
/// текст вокруг экранирован, а сама ссылка — нет.
fn linked(template: &str, link: &str) -> String {
    match template.split_once("{}") {
        Some((before, after)) => format!("{}{link}{}", escape(before), escape(after)),
        None => escape(template),
    }
}

/// Начало документа до `<body>`: язык, заголовок, та же страница на каждом
/// языке (`path`) — своя каноническая, армянская «по умолчанию», — `meta` —
/// описание страницы, если оно есть, значки, оформление и скрипт. `title`
/// уже экранирован. Значок вкладки — файлами корня сайта (задача 176):
/// `/favicon-2.ico` (16, 32 и 48 точек; `sizes`, чтобы Chrome не брал его
/// вместо SVG) и `/favicon-2.svg` (`tools/icons.py`) — Яндекс ищет значок
/// в корне, — а для экрана «Домой» и крупных мест — `/icon-192-2.png`
/// и `/apple-touch-icon-2.png`, копии значков программы. Имена с `-2`
/// (с 0.0.300; заказ человека 2026-12-20): значок сменился в 0.0.272
/// и 0.0.290, а Google и Яндекс держали старый по прежним адресам и после
/// переобхода; новый адрес они скачают заново. Прежние адреса — те же
/// байты и остаются: `/favicon.ico` браузеры и Яндекс просят сами.
fn head<P: std::fmt::Display>(
    lang: Lang,
    title: &str,
    path: impl Fn(Lang) -> P,
    meta: &str,
    css: &str,
    js: &str,
) -> String {
    let own = path(lang);
    let mut alternates = String::new();
    for other in Lang::ALL {
        alternates.push_str(&format!(
            "    <link rel=\"alternate\" hreflang=\"{}\" href=\"{SITE}{}\" />\n",
            other.code(),
            path(other)
        ));
    }
    alternates.push_str(&format!(
        "    <link rel=\"alternate\" hreflang=\"x-default\" href=\"{SITE}{}\" />\n",
        path(Lang::Am)
    ));
    let addresses = format!("    <link rel=\"canonical\" href=\"{SITE}{own}\" />\n{alternates}");
    head_with(lang, title, &addresses, meta, css, js)
}

/// Начало документа (`head`) со своими строками адресов страницы
/// (`addresses`: каноническая и та же на других языках). У страницы на
/// неизвестный адрес (`missing_page`) их нет: у неё нет своего адреса.
fn head_with(lang: Lang, title: &str, addresses: &str, meta: &str, css: &str, js: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="{code}">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <meta name="color-scheme" content="light dark" />
    <title>{title}</title>
{addresses}{meta}    <link rel="icon" href="/favicon-2.ico" sizes="32x32" />
    <link rel="icon" href="/favicon-2.svg" type="image/svg+xml" />
    <link rel="icon" href="/icon-192-2.png" sizes="192x192" type="image/png" />
    <link rel="apple-touch-icon" href="/apple-touch-icon-2.png" />
    <link rel="stylesheet" href="/{css}" />
    <script src="/{js}" defer></script>
  </head>
"#,
        code = lang.code(),
    )
}

/// Разделы страницы языка в боковом меню сайта (задача 134; «Kvartik Night»,
/// задача 168, этап 4, стр. 5 дизайна): якорь и подпись — под «Обзором»
/// (первый экран, сама страница языка), в порядке разделов на странице, чтобы
/// подсветка шла по меню вниз вместе с прокруткой (`site/landing.js`). Якоря
/// — навсегда, как `#rates` страницы о налоге: на них ведут посты, поисковики
/// и реклама. `#price` — карточка «Стандарта» (`plans`).
const MENU: [(&str, Key); 11] = [
    ("free", Key::SiteMenuFree),
    ("calc", Key::LandingMenuCalc),
    ("features", Key::LandingMenuFeatures),
    ("look", Key::LandingLookTitle),
    ("tax", Key::SiteMenuTax),
    ("calendar", Key::SiteMenuCalendar),
    ("fit", Key::LandingFitTitle),
    ("data", Key::LandingDataTitle),
    ("price", Key::LandingMenuPrice),
    ("faq", Key::BuyFaq),
    ("author", Key::LandingAuthorTitle),
];

/// Значки сайта — те же рисунки, что у окна (`ui/icon.rs` крейта окна):
/// линии на сетке 24×24 цветом текста рядом (`currentColor`). Разметкой SVG
/// в самой странице: атрибуты рисунка — не стиль, и CSP их не касается
/// (`pitfalls/css.md`, «Атрибут style»). Портфель, корзина, вопрос и выход
/// наружу — свои, той же манерой: у окна их нет.
const ICON_HOME: &str =
    "<path d=\"M4 10.5 12 4l8 6.5V20a1 1 0 0 1-1 1h-4v-6h-6v6H5a1 1 0 0 1-1-1z\" />";
const ICON_PERCENT: &str = "<path d=\"M19 5 5 19\" /><circle cx=\"6.5\" cy=\"6.5\" r=\"2.5\" /><circle cx=\"17.5\" cy=\"17.5\" r=\"2.5\" />";
const ICON_BOOK: &str = "<path d=\"M12 6.5C10.3 5 7.8 4.5 4 4.5v13c3.8 0 6.3.5 8 2 1.7-1.5 4.2-2 8-2v-13c-3.8 0-6.3.5-8 2z\" /><path d=\"M12 6.5v13\" />";
const ICON_CASE: &str = "<rect x=\"3\" y=\"7\" width=\"18\" height=\"13\" rx=\"2\" /><path d=\"M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M3 13h18\" />";
const ICON_CART: &str = "<path d=\"M3 4h2l2.4 11h10.2L20 8H6.3\" /><circle cx=\"9\" cy=\"19.5\" r=\"1.5\" /><circle cx=\"17\" cy=\"19.5\" r=\"1.5\" />";
const ICON_HELP: &str = "<circle cx=\"12\" cy=\"12\" r=\"9\" /><path d=\"M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .8-1 1.5V14M12 17.5v.01\" />";
const ICON_MENU: &str = "<path d=\"M4 6h16M4 12h16M4 18h16\" />";
const ICON_CLOSE: &str = "<path d=\"M6 6l12 12M18 6 6 18\" />";
const ICON_CHEVRON: &str = "<path d=\"m6 9 6 6 6-6\" />";
const ICON_OUT: &str =
    "<path d=\"M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5\" />";
/// Блоки задачи 173 — те же рисунки окна: галочка, щит, рост, часы,
/// календарь и «вперёд»; сеть — своя, той же манерой (у окна её нет).
const ICON_CHECK: &str = "<path d=\"M20 6 9 17l-5-5\" />";
const ICON_SHIELD: &str = "<path d=\"M12 3 5 6v6c0 4.5 3 7.8 7 9 4-1.2 7-4.5 7-9V6z\" />";
const ICON_UP: &str = "<path d=\"M7 17 17 7M9 7h8v8\" />";
const ICON_CLOCK: &str = "<circle cx=\"12\" cy=\"12\" r=\"8\" /><path d=\"M12 8v4l3 2\" />";
const ICON_CALENDAR: &str = "<rect x=\"4\" y=\"5\" width=\"16\" height=\"16\" rx=\"2\" /><path d=\"M8 3v4M16 3v4M4 10h16\" />";
const ICON_FORWARD: &str = "<path d=\"m9 18 6-6-6-6\" />";
const ICON_INFO: &str = "<circle cx=\"12\" cy=\"12\" r=\"9\" /><path d=\"M12 11v5M12 7.5v.01\" />";
const ICON_OFFLINE: &str =
    "<path d=\"M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M12 19.5v.01\" />";

/// Значок разметкой: только украшает — что делает ссылка, говорит подпись
/// рядом, — поэтому диктору не читается (`aria-hidden`). `class` — свой
/// класс рядом с `icon`.
fn glyph(shape: &str, class: &str) -> String {
    let class = if class.is_empty() {
        "icon".to_owned()
    } else {
        format!("icon {class}")
    };
    format!(
        "<svg class=\"{class}\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.5\" \
         stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">{shape}</svg>"
    )
}

/// Знак Kvartik — четыре квадрата, светится один (стр. 2 дизайна): CSS, как
/// у окна (`.logo`), без шрифта и картинки. Рядом всегда слово «Kvartik»,
/// поэтому диктору знак не читается.
const LOGO: &str = "<span class=\"logo\" aria-hidden=\"true\"><span></span><span></span><span></span><span></span></span>";

/// Пункт бокового меню сайта: подпись (не экранирована) и адрес — страница
/// сайта или раздел страницы по якорю. `outside` — не страница сайта:
/// подписка на общий календарь открывается в программе календаря.
struct MenuItem {
    label: String,
    href: String,
    outside: bool,
}

impl MenuItem {
    fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        MenuItem {
            label: label.into(),
            href: href.into(),
            outside: false,
        }
    }

    /// Адрес страницы пункта — без якоря.
    fn page(&self) -> &str {
        self.href.split('#').next().unwrap_or(&self.href)
    }
}

/// Группа бокового меню сайта (стр. 5): значок, подпись, своя страница — она
/// звено пути над страницей (`top`), — метка «Pro» и пункты.
struct MenuGroup {
    icon: &'static str,
    label: String,
    page: Option<String>,
    pro: bool,
    items: Vec<MenuItem>,
}

impl MenuGroup {
    /// Группа страницы `here`: в ней пункт этой страницы или страницы, в чьей
    /// папке она лежит (заказ — в «Купить», прежняя редакция условий —
    /// у условий). Страница языка `home` — только сама: её адрес — начало
    /// всех адресов своего языка.
    fn holds(&self, here: &str, home: &str) -> bool {
        self.items.iter().any(|item| {
            let page = item.page();
            !item.outside && (page == here || (page != home && here.starts_with(page)))
        })
    }

    /// Пункт-страница группы, к которой относится `here`, — звено пути после
    /// группы: сама страница или та, в чьей папке она лежит. Не раздел по
    /// якорю и не своя страница группы: она уже звено пути.
    fn item_of(&self, here: &str, home: &str) -> Option<&MenuItem> {
        let pages = || {
            self.items.iter().filter(|item| {
                !item.outside
                    && !item.href.contains('#')
                    && Some(item.href.as_str()) != self.page.as_deref()
            })
        };
        pages()
            .find(|item| item.href == here)
            .or_else(|| pages().find(|item| item.href != home && here.starts_with(&item.href)))
    }
}

/// Боковое меню сайта на языке `lang` — все адреса сайта (стр. 5 дизайна):
/// «Главная» — первый экран и разделы страницы языка (`MENU`); «Налог
/// с оборота» — ставки и пример страницы о налоге; «Руководства» — те, что
/// есть на день сверки `checked` (`guide_name`: нет страницы — нет пункта);
/// «Бухгалтерам» с меткой «Pro» — что даёт ключ и пробный месяц; «Купить»
/// — оплата, заказы этого браузера и вопросы; «Помощь и документы» — подписка
/// на общий календарь, отзывы, условия и политика. Подписи — таблица строк:
/// заголовки разделов, где они короткие, и короткие пункты меню, где нет.
fn site_menu(lang: Lang, checked: Option<Date>) -> Vec<MenuGroup> {
    let home = url(lang);
    let pro = t(lang, Key::PlanPro);
    let mut overview = vec![MenuItem::new(t(lang, Key::SiteMenuOverview), home)];
    overview.extend(
        MENU.iter()
            .map(|&(id, key)| MenuItem::new(t(lang, key), format!("{home}#{id}"))),
    );
    let guides = Guide::ALL
        .into_iter()
        .filter_map(|guide| {
            let name = guide_name(lang, guide, checked)?;
            Some(MenuItem::new(name.link, guide_path(lang, guide)))
        })
        .collect();
    let tax = tax_path(lang);
    let accountants = accountants_path(lang);
    let buy = buy_path(lang);
    vec![
        MenuGroup {
            icon: ICON_HOME,
            label: t(lang, Key::NavHome).to_owned(),
            page: Some(home.to_owned()),
            pro: false,
            items: overview,
        },
        MenuGroup {
            icon: ICON_PERCENT,
            label: t(lang, Key::TaxTurnover).to_owned(),
            page: Some(tax.to_owned()),
            pro: false,
            items: vec![
                MenuItem::new(t(lang, Key::TaxPageRates), format!("{tax}#rates")),
                MenuItem::new(t(lang, Key::SiteMenuExample), format!("{tax}#example")),
            ],
        },
        MenuGroup {
            icon: ICON_BOOK,
            label: t(lang, Key::SiteMenuGuides).to_owned(),
            page: None,
            pro: false,
            items: guides,
        },
        MenuGroup {
            icon: ICON_CASE,
            label: t(lang, Key::SiteMenuAccountants).to_owned(),
            page: Some(accountants.to_owned()),
            pro: true,
            items: vec![
                MenuItem::new(
                    fill(t(lang, Key::AccountantsWhatTitle), &[pro]),
                    format!("{accountants}#pro"),
                ),
                MenuItem::new(
                    fill(t(lang, Key::AccountantsFreeTitle), &[pro]),
                    format!("{accountants}#free"),
                ),
            ],
        },
        MenuGroup {
            icon: ICON_CART,
            label: t(lang, Key::BuyLink).to_owned(),
            page: Some(buy.to_owned()),
            pro: false,
            items: vec![
                MenuItem::new(t(lang, Key::SiteMenuPay), format!("{buy}#pay")),
                MenuItem::new(t(lang, Key::SiteMenuOrders), format!("{buy}#orders")),
                MenuItem::new(t(lang, Key::SiteMenuBuyFaq), format!("{buy}#faq")),
            ],
        },
        MenuGroup {
            icon: ICON_HELP,
            label: t(lang, Key::SiteMenuHelp).to_owned(),
            page: None,
            pro: false,
            items: vec![
                MenuItem {
                    label: t(lang, Key::SiteMenuCalendar).to_owned(),
                    href: format!("/{}", calendar::path(lang)),
                    outside: true,
                },
                MenuItem::new(t(lang, Key::FeedbackTitle), feedback_path(lang)),
                MenuItem::new(t(lang, Key::LegalTerms), Legal::Terms.path(lang)),
                MenuItem::new(t(lang, Key::LegalPrivacy), Legal::Privacy.path(lang)),
            ],
        },
    ]
}

/// Начало страницы до `<main>`: «К содержимому», боковое меню сайта
/// (`site_menu`), а в колонке страницы — строка с ☰, знаком, «Купить»
/// и «Открыть Kvartik» и путь «kvartik.com › Главная › …» («Kvartik Night»,
/// задача 168, этап 4, стр. 5–10 дизайна; до него — шапка со знаком
/// и языками и строка из четырёх разделов страницы языка, задача 134).
///
/// Меню одно на каждой странице: с 64rem — колонкой слева во всю высоту окна,
/// уже — выдвижной панелью по ☰. Открывает и закрывает её браузер, без
/// скрипта (`popover`: ✕, нажатие мимо панели и Esc), а скрипт сайта
/// закрывает её ещё свайпом влево и переходом по пункту (`site/landing.js`).
/// Группы раскрываются тоже без скрипта (`details`), и группа открытой
/// страницы раскрыта с первого кадра, а её пункт — `aria-current`. Внизу меню
/// — языки ссылками на ту же страницу на каждом (`path`) и «Открыть Kvartik».
///
/// «Открыть Kvartik» — сразу в программу с языком страницы (`app_link`:
/// переадресация — круг сети) и с `data-handoff`: на странице языка
/// калькулятор отдаёт введённое. Колонку страницы (`<div class="page">`)
/// закрывает подвал (`footer_with`).
fn top<P: std::fmt::Display>(
    lang: Lang,
    app: &str,
    checked: Option<Date>,
    path: impl Fn(Lang) -> P,
) -> String {
    top_at(lang, app, checked, &path(lang).to_string(), path)
}

/// Начало страницы (`top`) для страницы по адресу `here`: его пункт меню
/// отмечен, а путь над страницей ведёт к нему; языки — ссылками `path`.
/// У страницы на неизвестный адрес `here` пуст: ни пункта, ни звена пути,
/// а языки ведут на главную каждого.
fn top_at<P: std::fmt::Display>(
    lang: Lang,
    app: &str,
    checked: Option<Date>,
    here: &str,
    path: impl Fn(Lang) -> P,
) -> String {
    top_with(lang, app, site_menu(lang, checked), here, path)
}

/// Начало страницы (`top_at`) с меню `groups`: у страницы учётной записи
/// (`account.rs`) в нём есть «Войти», которого у остальных страниц сайта нет.
fn top_with<P: std::fmt::Display>(
    lang: Lang,
    app: &str,
    groups: Vec<MenuGroup>,
    here: &str,
    path: impl Fn(Lang) -> P,
) -> String {
    let text = |key: Key| escape(t(lang, key));
    let home = url(lang);
    let here = here.to_owned();
    let mut tree = String::new();
    let mut crumbs = format!(
        "<li><a href=\"{home}\">{}</a></li>",
        escape(SITE.trim_start_matches("https://"))
    );
    for group in groups {
        if group.items.is_empty() {
            continue;
        }
        let holds = group.holds(&here, home);
        let mut items = String::new();
        for item in &group.items {
            let current = if item.href == here {
                " aria-current=\"page\""
            } else {
                ""
            };
            let out = if item.outside {
                glyph(ICON_OUT, "out")
            } else {
                String::new()
            };
            items.push_str(&format!(
                "              <li><a href=\"{}\"{current}><span class=\"label\">{}</span>{out}</a></li>\n",
                item.href,
                escape(&item.label)
            ));
        }
        let pro = if group.pro {
            format!("<span class=\"count\">{}</span>", text(Key::PlanPro))
        } else {
            String::new()
        };
        let label = escape(&group.label);
        tree.push_str(&format!(
            "        <li>\n          <details{open}>\n            <summary{class}>{icon}<span class=\"label\">{label}</span>{pro}{chevron}</summary>\n            <ul>\n{items}            </ul>\n          </details>\n        </li>\n",
            open = if holds { " open" } else { "" },
            class = if holds { " class=\"here\"" } else { "" },
            icon = glyph(group.icon, ""),
            chevron = glyph(ICON_CHEVRON, "chevron"),
        ));
        if holds {
            crumbs.push_str(&match group.page.as_deref().filter(|page| *page != here) {
                Some(page) => format!("<li><a href=\"{page}\">{label}</a></li>"),
                None => format!("<li>{label}</li>"),
            });
            if let Some(item) = group.item_of(&here, home) {
                crumbs.push_str(&if item.href == here {
                    format!("<li>{}</li>", escape(&item.label))
                } else {
                    format!(
                        "<li><a href=\"{}\">{}</a></li>",
                        item.href,
                        escape(&item.label)
                    )
                });
            }
        }
    }
    // Язык — ссылкой на свою страницу, именем на нём самом (как
    // переключатель окна, `Lang::native_name`). Текущий — `aria-current`:
    // им же его выделяет оформление, не одним цветом (Правило 4).
    let mut langs = String::new();
    for other in Lang::ALL {
        let current = if other == lang {
            " aria-current=\"page\""
        } else {
            ""
        };
        langs.push_str(&format!(
            "<a href=\"{}\" hreflang=\"{c}\" lang=\"{c}\"{current}>{}</a>",
            path(other),
            escape(other.native_name()),
            c = other.code()
        ));
    }
    let open = format!(
        "<a class=\"button\" href=\"{}\" data-handoff><span class=\"label\">{}</span></a>",
        app_link(app, lang),
        text(Key::LandingOpen)
    );
    let brand = format!(
        "<a class=\"brand\" href=\"{home}\">{LOGO}<span>{}</span></a>",
        text(Key::Brand)
    );
    format!(
        r##"    <a class="skip" href="#main">{skip}</a>
    <nav class="menu" id="menu" popover aria-label="{sections}">
      <div class="menu-head">
        {brand}
        <button class="round menu-close" type="button" popovertarget="menu" popovertargetaction="hide" aria-label="{close}">{close_icon}</button>
      </div>
      <ul class="tree">
{tree}      </ul>
      <div class="menu-foot">
        <nav class="langs" aria-label="{language}">{langs}</nav>
        {open}
      </div>
    </nav>
    <div class="page">
    <header class="bar">
      <button class="round menu-open" type="button" popovertarget="menu" aria-label="{menu}">{menu_icon}</button>
      {brand}
      <a class="button secondary buy" href="{buy}">{cart}<span class="label">{buy_label}</span></a>
      {open}
    </header>
    <nav class="crumbs" aria-label="{crumbs_label}"><ol>{crumbs}<li data-section hidden></li></ol></nav>
"##,
        skip = text(Key::SkipToContent),
        sections = text(Key::NavSections),
        close = text(Key::NavClose),
        close_icon = glyph(ICON_CLOSE, ""),
        language = text(Key::Language),
        menu = text(Key::NavOpen),
        menu_icon = glyph(ICON_MENU, ""),
        buy = buy_path(lang),
        cart = glyph(ICON_CART, ""),
        buy_label = text(Key::BuyLink),
        crumbs_label = text(Key::SiteCrumbs),
    )
}

/// Подвал каждой страницы: оговорка о расчёте, день сверки правил (нет его —
/// нет и строки), страница «Купить» и юридические тексты своего языка —
/// условия зовут её по имени, и с их страницы до неё один шаг (задача 35), —
/// тексты лицензий рядом с программой и как написать продавцу — почтой,
/// в Telegram (`release::EMAIL`, `release::TELEGRAM`) и страницей «Отзывы
/// и предложения» (задача 114).
fn footer(lang: Lang, app: &str, checked: Option<Date>, marks: &[Picture]) -> String {
    footer_with(lang, app, checked, Key::LandingDisclaimer, marks)
}

/// Подвал (`footer`) с оговоркой `disclaimer`: у страницы для бухгалтеров
/// она без совета сверить числа с бухгалтером — её читает сам бухгалтер
/// (`AccountantsDisclaimer`, решение человека 2026-12-07); у остальных
/// страниц — `LandingDisclaimer`.
fn footer_with(
    lang: Lang,
    app: &str,
    checked: Option<Date>,
    disclaimer: Key,
    marks: &[Picture],
) -> String {
    let text = |key: Key| escape(t(lang, key));
    // Руководства (задача 128) — сразу за страницей о налоге: о том же.
    let guides: String = Guide::ALL
        .into_iter()
        .filter_map(|guide| {
            let name = guide_name(lang, guide, checked)?;
            Some(format!(
                " <a href=\"{}\">{}</a>",
                guide_path(lang, guide),
                escape(&name.link)
            ))
        })
        .collect();
    // Логотипы платёжных систем — в подвале каждой страницы (решение
    // человека 2026-12-15 по письму IDBank 2026-12-14: не ждать просьбы
    // банка), теми же файлами и плашками, что на «Купить».
    let logos: String = marks
        .iter()
        .zip(MARK_NAMES)
        .map(|(mark, name)| {
            format!(
                "<img src=\"/{}\" width=\"{}\" height=\"{}\" alt=\"{name}\" />",
                mark.url, mark.width, mark.height
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let logos = if logos.is_empty() {
        String::new()
    } else {
        format!("      <p class=\"marks\">{logos}</p>\n")
    };
    let rules = checked
        .map(|day| {
            let line = fill(t(lang, Key::LandingRulesChecked), &[&i18n::date(lang, day)]);
            format!("      <p>{}</p>\n", escape(&line))
        })
        .unwrap_or_default();
    format!(
        r#"    <footer>
      <p>{disclaimer}</p>
{rules}      <p class="links"><a href="{tax}">{tax_label}</a>{guides} <a href="{buy}">{buy_label}</a> <a href="{accountants}">{accountants_label}</a> <a href="{terms}">{terms_label}</a> <a href="{privacy}">{privacy_label}</a> <a href="{app}{LICENSES}">{licenses}</a></p>
      <p class="links"><span>{contact}</span> <a class="phone" href="{PHONE_LINK}">{PHONE}</a> <a href="mailto:{EMAIL}">{EMAIL}</a> <a href="{TELEGRAM}">{telegram}</a> <a href="{feedback}">{feedback_label}</a></p>
{logos}      <p>{seller}</p>
    </footer>
    </div>
"#,
        seller = escape(&fill(
            t(lang, Key::Seller),
            &[SELLER_TIN, t(lang, Key::SellerAddress)]
        )),
        tax = tax_path(lang),
        tax_label = text(Key::TaxPageLink),
        buy = buy_path(lang),
        accountants = accountants_path(lang),
        accountants_label = text(Key::AccountantsLink),
        feedback = feedback_path(lang),
        feedback_label = text(Key::FeedbackTitle),
        buy_label = text(Key::BuyLink),
        telegram = text(Key::ContactTelegram),
        disclaimer = text(disclaimer),
        terms = Legal::Terms.path(lang),
        terms_label = text(Key::LegalTerms),
        privacy = Legal::Privacy.path(lang),
        privacy_label = text(Key::LegalPrivacy),
        licenses = text(Key::LandingLicenses),
        contact = text(Key::Contact),
    )
}

/// Поисковикам — всё, и где карта сайта. Программа не закрыта: её страница
/// сама просит её не показывать (`noindex` в `crates/app/index.html`), а
/// закрытую здесь поисковик не прочёл бы и этого.
fn robots() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n")
}

/// Карта сайта: страницы трёх языков, страницы о налоге (задача 118),
/// «Купить» и «Отзывы и предложения» и юридические тексты к ним, у каждой — она же на всех
/// трёх и «по умолчанию» армянская (как
/// `hreflang` в самих страницах). Дня сборки в ней нет, иначе одна и та же
/// сборка давала бы разные байты. А у страниц о налоге `lastmod` — день
/// последней сверки правил `checked` (задача 126): их числа меняются только
/// с правилами, и день берётся из данных, а не из часов, — те же байты на
/// каждой сборке. Нет дня — нет и `lastmod`.
fn sitemap(checked: Option<Date>) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    let terms = |lang: Lang| Legal::Terms.path(lang);
    let privacy = |lang: Lang| Legal::Privacy.path(lang);
    let ruled = checked
        .map(|day| format!("    <lastmod>{}</lastmod>\n", iso(day)))
        .unwrap_or_default();
    type Path = Box<dyn Fn(Lang) -> String>;
    let fixed = |path: fn(Lang) -> &'static str| -> Path {
        Box::new(move |lang: Lang| path(lang).to_owned())
    };
    let mut pages: Vec<(Path, &str)> = vec![(fixed(url), ""), (fixed(tax_path), &ruled)];
    // Руководства (задача 128) — с тем же днём сверки: их числа тоже из
    // правил. Нет страницы — нет и строки карты (`guide_name`).
    for guide in Guide::ALL {
        if guide_name(Lang::Am, guide, checked).is_some() {
            pages.push((Box::new(move |lang: Lang| guide_path(lang, guide)), &ruled));
        }
    }
    pages.extend([
        (fixed(buy_path), ""),
        (fixed(accountants_path), ""),
        (fixed(feedback_path), ""),
        (fixed(terms), ""),
        (fixed(privacy), ""),
    ]);
    for (path, lastmod) in pages {
        for lang in Lang::ALL {
            out.push_str(&format!(
                "  <url>\n    <loc>{SITE}{}</loc>\n{lastmod}",
                path(lang)
            ));
            for other in Lang::ALL {
                out.push_str(&format!(
                    "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{SITE}{}\" />\n",
                    other.code(),
                    path(other)
                ));
            }
            out.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{SITE}{}\" />\n  </url>\n",
                path(Lang::Am)
            ));
        }
    }
    out.push_str("</urlset>\n");
    out
}

/// Текст в HTML — только текстом (Правило 13): `&`, `<`, `>` и кавычки —
/// ссылками на знаки, и строка таблицы не станет разметкой ни в тексте,
/// ни в значении атрибута.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use kvartik_core::release::mailto_part;
    use std::path::PathBuf;

    /// Настоящие файлы: проверка ловит правку, после которой сборка их не
    /// узнала бы.
    const TOKENS_CSS: &str = include_str!("../../app/style/tokens.css");
    const FONTS_CSS: &str = include_str!("../../app/style/fonts.css");
    const LANDING_CSS: &str = include_str!("../../app/site/landing.css");
    const LANDING_JS: &str = include_str!("../../app/site/landing.js");
    const ACCOUNT_CSS: &str = include_str!("../../app/site/account.css");
    const ACCOUNT_JS: &str = include_str!("../../app/site/account.js");
    /// Утверждённые юридические тексты (задача 32) и прежние редакции условий
    /// (задачи 93, 99, 103, 106, 102, 113, 33 и 135) и политики (задачи 106,
    /// 102, 113 и 115) — те, что берёт сборка.
    const LEGAL: [(&str, &str); 48] = [
        (
            "terms.hy.md",
            include_str!("../../../docs/legal/terms.hy.md"),
        ),
        (
            "terms.ru.md",
            include_str!("../../../docs/legal/terms.ru.md"),
        ),
        (
            "terms.en.md",
            include_str!("../../../docs/legal/terms.en.md"),
        ),
        (
            "terms.2026-12-01.hy.md",
            include_str!("../../../docs/legal/terms.2026-12-01.hy.md"),
        ),
        (
            "terms.2026-12-01.ru.md",
            include_str!("../../../docs/legal/terms.2026-12-01.ru.md"),
        ),
        (
            "terms.2026-12-01.en.md",
            include_str!("../../../docs/legal/terms.2026-12-01.en.md"),
        ),
        (
            "terms.2026-11-28.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-28.hy.md"),
        ),
        (
            "terms.2026-11-28.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-28.ru.md"),
        ),
        (
            "terms.2026-11-28.en.md",
            include_str!("../../../docs/legal/terms.2026-11-28.en.md"),
        ),
        (
            "terms.2026-11-21.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-21.hy.md"),
        ),
        (
            "terms.2026-11-21.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-21.ru.md"),
        ),
        (
            "terms.2026-11-21.en.md",
            include_str!("../../../docs/legal/terms.2026-11-21.en.md"),
        ),
        (
            "terms.2026-11-20.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-20.hy.md"),
        ),
        (
            "terms.2026-11-20.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-20.ru.md"),
        ),
        (
            "terms.2026-11-20.en.md",
            include_str!("../../../docs/legal/terms.2026-11-20.en.md"),
        ),
        (
            "terms.2026-11-18.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-18.hy.md"),
        ),
        (
            "terms.2026-11-18.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-18.ru.md"),
        ),
        (
            "terms.2026-11-18.en.md",
            include_str!("../../../docs/legal/terms.2026-11-18.en.md"),
        ),
        (
            "terms.2026-11-17.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-17.hy.md"),
        ),
        (
            "terms.2026-11-17.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-17.ru.md"),
        ),
        (
            "terms.2026-11-17.en.md",
            include_str!("../../../docs/legal/terms.2026-11-17.en.md"),
        ),
        (
            "terms.2026-11-15.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-15.hy.md"),
        ),
        (
            "terms.2026-11-15.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-15.ru.md"),
        ),
        (
            "terms.2026-11-15.en.md",
            include_str!("../../../docs/legal/terms.2026-11-15.en.md"),
        ),
        (
            "terms.2026-11-13.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-13.hy.md"),
        ),
        (
            "terms.2026-11-13.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-13.ru.md"),
        ),
        (
            "terms.2026-11-13.en.md",
            include_str!("../../../docs/legal/terms.2026-11-13.en.md"),
        ),
        (
            "terms.2026-11-09.hy.md",
            include_str!("../../../docs/legal/terms.2026-11-09.hy.md"),
        ),
        (
            "terms.2026-11-09.ru.md",
            include_str!("../../../docs/legal/terms.2026-11-09.ru.md"),
        ),
        (
            "terms.2026-11-09.en.md",
            include_str!("../../../docs/legal/terms.2026-11-09.en.md"),
        ),
        (
            "privacy.hy.md",
            include_str!("../../../docs/legal/privacy.hy.md"),
        ),
        (
            "privacy.ru.md",
            include_str!("../../../docs/legal/privacy.ru.md"),
        ),
        (
            "privacy.en.md",
            include_str!("../../../docs/legal/privacy.en.md"),
        ),
        (
            "privacy.2026-11-22.hy.md",
            include_str!("../../../docs/legal/privacy.2026-11-22.hy.md"),
        ),
        (
            "privacy.2026-11-22.ru.md",
            include_str!("../../../docs/legal/privacy.2026-11-22.ru.md"),
        ),
        (
            "privacy.2026-11-22.en.md",
            include_str!("../../../docs/legal/privacy.2026-11-22.en.md"),
        ),
        (
            "privacy.2026-11-21.hy.md",
            include_str!("../../../docs/legal/privacy.2026-11-21.hy.md"),
        ),
        (
            "privacy.2026-11-21.ru.md",
            include_str!("../../../docs/legal/privacy.2026-11-21.ru.md"),
        ),
        (
            "privacy.2026-11-21.en.md",
            include_str!("../../../docs/legal/privacy.2026-11-21.en.md"),
        ),
        (
            "privacy.2026-11-20.hy.md",
            include_str!("../../../docs/legal/privacy.2026-11-20.hy.md"),
        ),
        (
            "privacy.2026-11-20.ru.md",
            include_str!("../../../docs/legal/privacy.2026-11-20.ru.md"),
        ),
        (
            "privacy.2026-11-20.en.md",
            include_str!("../../../docs/legal/privacy.2026-11-20.en.md"),
        ),
        (
            "privacy.2026-11-18.hy.md",
            include_str!("../../../docs/legal/privacy.2026-11-18.hy.md"),
        ),
        (
            "privacy.2026-11-18.ru.md",
            include_str!("../../../docs/legal/privacy.2026-11-18.ru.md"),
        ),
        (
            "privacy.2026-11-18.en.md",
            include_str!("../../../docs/legal/privacy.2026-11-18.en.md"),
        ),
        (
            "privacy.2026-11-09.hy.md",
            include_str!("../../../docs/legal/privacy.2026-11-09.hy.md"),
        ),
        (
            "privacy.2026-11-09.ru.md",
            include_str!("../../../docs/legal/privacy.2026-11-09.ru.md"),
        ),
        (
            "privacy.2026-11-09.en.md",
            include_str!("../../../docs/legal/privacy.2026-11-09.en.md"),
        ),
    ];

    /// Страница юридического текста из утверждённого файла: действующей
    /// редакции или прежней дня `day`.
    fn legal_sample(doc: Legal, lang: Lang, day: Option<Date>) -> String {
        let name = legal::file_name(doc, lang, day);
        let (_, source) = LEGAL
            .iter()
            .find(|(file, _)| *file == name)
            .expect("текст есть");
        let text = legal::parse(&name, source).expect("текст разбирается");
        let edition = day.map_or(Edition::Current(doc.earlier()), Edition::Earlier);
        legal_page(
            lang,
            doc,
            &text,
            edition,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &marks_sample(),
        )
    }

    /// Все страницы сайта: три страницы языков, три «Купить», три страницы
    /// отзывов, три о налоге, по три каждого руководства (задача 128), шесть
    /// юридических и прежние редакции и три страницы на неизвестный адрес
    /// (0.0.302) — именем её файла.
    fn every_page() -> Vec<(String, String)> {
        let mut out = Vec::new();
        for lang in Lang::ALL {
            out.push((format!("{lang:?} {}", url(lang)), sample(lang)));
            out.push((
                format!("{lang:?} /{}", missing_file(lang)),
                missing_sample(lang),
            ));
            out.push((format!("{lang:?} {}", buy_path(lang)), buy_sample(lang)));
            out.push((
                format!("{lang:?} {}", feedback_path(lang)),
                feedback_sample(lang),
            ));
            out.push((
                format!("{lang:?} {}", accountants_path(lang)),
                accountants_sample(lang),
            ));
            out.push((format!("{lang:?} {}", tax_path(lang)), tax_sample(lang)));
            for guide in Guide::ALL {
                out.push((
                    format!("{lang:?} {}", guide_path(lang, guide)),
                    guide_sample(lang, guide),
                ));
            }
            for doc in Legal::ALL {
                out.push((
                    format!("{lang:?} {}", doc.path(lang)),
                    legal_sample(doc, lang, None),
                ));
                for &day in doc.earlier() {
                    out.push((
                        format!("{lang:?} {}", doc.earlier_path(lang, day)),
                        legal_sample(doc, lang, Some(day)),
                    ));
                }
            }
        }
        out
    }

    /// Описание для поисковиков — не длиннее `DESCRIPTION_MAX` знаков и не
    /// короче `DESCRIPTION_MIN` у каждой страницы, которую поисковики
    /// показывают (Bing Webmaster Tools, «Meta Description too long or too
    /// short»: 25–160; ошибка у главной 2026-12-07, при 174 знаках; Google
    /// обрезает длиннее в выдаче на полуслове). Длина — в знаках текста, а не
    /// в байтах и не в сущностях HTML. Без описания — только юридические
    /// тексты (`legal_page`: его заменит сам текст) и страницы с `noindex`.
    /// Числа в описаниях — из ядра (год, взнос, цены): выросли они — тест
    /// напомнит укоротить слова.
    #[test]
    fn every_description_fits_the_snippet() {
        const DESCRIPTION_MIN: usize = 25;
        const DESCRIPTION_MAX: usize = 160;
        let legal: Vec<String> = Lang::ALL
            .into_iter()
            .flat_map(|lang| {
                Legal::ALL
                    .into_iter()
                    .map(move |doc| doc.path(lang).to_owned())
            })
            .collect();
        let mut wrong = Vec::new();
        for (name, html) in every_page() {
            if html.contains("<meta name=\"robots\" content=\"noindex\" />") {
                continue;
            }
            let found = html
                .split_once("<meta name=\"description\" content=\"")
                .and_then(|(_, rest)| rest.split_once('"'))
                .map(|(content, _)| {
                    content
                        .replace("&quot;", "\"")
                        .replace("&#39;", "'")
                        .replace("&lt;", "<")
                        .replace("&gt;", ">")
                        .replace("&amp;", "&")
                });
            let is_legal = legal.iter().any(|path| name.ends_with(&format!(" {path}")));
            match found {
                None if is_legal => {}
                None => wrong.push(format!("{name}: нет описания")),
                Some(_) if is_legal => {
                    wrong.push(format!("{name}: у юридического текста описание"))
                }
                Some(text) => {
                    let len = text.chars().count();
                    if !(DESCRIPTION_MIN..=DESCRIPTION_MAX).contains(&len) {
                        wrong.push(format!("{name}: {len} знаков — {text}"));
                    }
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "описания не по длине:\n{}",
            wrong.join("\n")
        );
    }

    /// Прежняя редакция (задача 93; условия, п. 11) — по своему адресу на
    /// каждом языке: канонический адрес и переводы — её же, а не
    /// действующей; страница говорит, что она прежняя, ведёт на действующую
    /// и просит поисковики её не показывать. Действующая называет прежние
    /// днями ссылками, а в карте сайта прежних нет. У условий и, с задачи
    /// 106, у политики конфиденциальности.
    #[test]
    fn earlier_editions_stay_at_their_own_addresses() {
        let mut wrong = Vec::new();
        for doc in Legal::ALL {
            let days = doc.earlier();
            assert!(!days.is_empty(), "у {doc:?} есть прежняя редакция");
            for lang in Lang::ALL {
                let current = legal_sample(doc, lang, None);
                for &day in days {
                    let at = doc.earlier_path(lang, day);
                    let link = format!("<a href=\"{at}\">{}</a>", escape(&i18n::date(lang, day)));
                    if !current.contains(&format!(
                        "<p class=\"editions\">{} ",
                        escape(t(lang, Key::LegalEditions))
                    )) || !current.contains(&link)
                    {
                        wrong.push(format!(
                            "{doc:?} {lang:?}: действующая не ведёт на прежнюю {link}"
                        ));
                    }
                    let old = legal_sample(doc, lang, Some(day));
                    let mut need = vec![
                        format!("<link rel=\"canonical\" href=\"https://kvartik.com{at}\" />"),
                        "<meta name=\"robots\" content=\"noindex\" />".to_owned(),
                        format!(
                            "<p class=\"edition-note\">{} <a href=\"{}\">{}</a></p>",
                            escape(t(lang, Key::LegalOldEdition)),
                            doc.path(lang),
                            escape(t(lang, Key::LegalCurrentEdition))
                        ),
                    ];
                    for other in Lang::ALL {
                        let there = doc.earlier_path(other, day);
                        need.push(format!("<link rel=\"alternate\" hreflang=\"{}\" href=\"https://kvartik.com{there}\" />", other.code()));
                        need.push(format!("<a href=\"{there}\" hreflang=\"{}\"", other.code()));
                    }
                    for piece in need {
                        if !old.contains(&piece) {
                            wrong.push(format!("{lang:?} {at}: нет {piece}"));
                        }
                    }
                    if old.contains("class=\"editions\"")
                        || current.contains("noindex")
                        || current.contains("edition-note")
                    {
                        wrong.push(format!(
                            "{doc:?} {lang:?}: прежняя и действующая перепутали свои слова"
                        ));
                    }
                    if sitemap(checked()).contains(&at) {
                        wrong.push(format!("{at}: прежняя редакция в карте сайта"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// «Вопросы» страницы «Купить» (задача 93) — пять, каждый раскрывается
    /// без скрипта, а ответы — те же строки, что в программе: экрана лицензии
    /// (ключ на ИНН, данные не переходят сами, перенос копией и ключом,
    /// Safari и программа с «Домой» — два места, оба списка «что даёт ключ»)
    /// и экрана ИП. «Когда продлевать?» — с днями прежнего ключа (условия,
    /// п. 4.1, редакция от 13.11.2026). Под карточкой тарифа — что работает
    /// после пробного периода.
    #[test]
    fn the_buy_page_answers_the_questions_in_the_app_s_words() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = buy_sample(lang);
            let Some(at) = html.find("<h2 id=\"faq\">") else {
                wrong.push(format!("{lang:?}: нет вопросов"));
                continue;
            };
            let faq = &html[at..];
            if faq.matches("<details>").count() != 5 || faq.matches("<summary>").count() != 5 {
                wrong.push(format!("{lang:?}: вопросов не пять"));
            }
            let text = |key: Key| escape(t(lang, key));
            let mut need = vec![
                format!("<h2 id=\"faq\">{}</h2>", text(Key::BuyFaq)),
                escape(&fill(
                    t(lang, Key::LicenseMoveBackup),
                    &[
                        t(lang, Key::BackupMake),
                        t(lang, Key::WelcomeHaveBackup),
                        t(lang, Key::BackupRestore),
                    ],
                )),
                escape(&fill(
                    t(lang, Key::LicenseMoveKey),
                    &[
                        t(lang, Key::NavProfile),
                        t(lang, Key::LicenseTitle),
                        t(lang, Key::LicenseCopy),
                    ],
                )),
                format!("{} {}", text(Key::OfficeKeyEach), escape(&office_pro(lang))),
                format!(
                    "{} {}",
                    text(Key::BuyFaqRenewWhen),
                    text(Key::LicenseRenewKeeps)
                ),
                // Первые документы без ключа (задача 135) — словами экрана
                // лицензии, с числом из ядра.
                format!(
                    "<p>{}</p>",
                    escape(&fill(
                        t(lang, Key::LicenseFreeDocuments),
                        &[&fill(
                            plural(
                                lang,
                                FREE_DOCUMENTS as u64,
                                Key::DocumentsOne,
                                Key::DocumentsFew,
                                Key::DocumentsMany
                            ),
                            &[&FREE_DOCUMENTS.to_string()],
                        )],
                    ))
                ),
            ];
            for question in [
                Key::BuyFaqDevices,
                Key::BuyFaqMove,
                Key::BuyFaqWithout,
                Key::BuyFaqOffice,
                Key::BuyFaqRenew,
            ] {
                need.push(format!("<summary>{}</summary>", text(question)));
            }
            for key in [
                Key::LicenseDevicesKey,
                Key::LicenseDevicesData,
                Key::LicenseDevicesApple,
                Key::LicenseWithTerm,
                Key::LicenseAlways,
            ] {
                need.push(text(key));
            }
            for key in i18n::LICENSE_WITH_TERM
                .into_iter()
                .chain(i18n::LICENSE_ALWAYS)
            {
                need.push(format!("<li>{}</li>", text(key)));
            }
            for piece in need {
                if !faq.contains(&piece) {
                    wrong.push(format!("{lang:?}: в вопросах нет {piece}"));
                }
            }
            let plan = &html[html
                .find("<section class=\"card plan\"")
                .expect("карточка тарифа")..at];
            if !plan.contains(&format!("{} {}", trial(lang), text(Key::WelcomeWithoutKey))) {
                wrong.push(format!(
                    "{lang:?}: под тарифом не сказано о пробном ключе и что без ключа"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Логотипы платёжных систем (задача 90), как их вписывает сборка, —
    /// из настоящих файлов `site/pay/`.
    fn marks_sample() -> Vec<Picture> {
        marks(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../app/site")
                .join(PAY),
        )
        .expect("логотипы читаются")
        .1
    }

    /// Страница «Купить».
    fn buy_sample(lang: Lang) -> String {
        buy_page(
            lang,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &marks_sample(),
            "2026-12-01",
        )
    }

    /// Страница заказа после оплаты (задача 90, сессия 3).
    fn order_sample(lang: Lang) -> String {
        order_page(
            lang,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &marks_sample(),
        )
    }

    /// Страница «Отзывы и предложения» (задача 114).
    fn feedback_sample(lang: Lang) -> String {
        feedback_page(
            lang,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &marks_sample(),
        )
    }

    /// Страница на неизвестный адрес (0.0.302).
    fn missing_sample(lang: Lang) -> String {
        missing_page(
            lang,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &marks_sample(),
        )
    }

    /// Страница для бухгалтеров (задача 159).
    fn accountants_sample(lang: Lang) -> String {
        accountants_page(
            lang,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &marks_sample(),
        )
    }

    /// «Месяц бесплатно» на главной (задача 159): блок для ИП с числами ядра
    /// и письмом пробного ключа — тема и строки письма программы, «откуда
    /// узнали» и слова согласия, — и карточка для бухгалтеров со ссылкой на
    /// их страницу; оба — сразу под первым экраном, до калькулятора.
    #[test]
    fn the_landing_offers_a_free_month_to_ies_and_bookkeepers() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let mail = trial_mail(lang);
            let pro = t(lang, Key::PlanPro);
            let need = [
                "<div class=\"offers\">".to_owned(),
                format!(
                    "<h2 id=\"free\">{}</h2>",
                    escape(t(lang, Key::LandingFreeTitle))
                ),
                format!(
                    "<p>{}</p>",
                    escape(&fill(
                        t(lang, Key::LandingFreeText),
                        &[&days(lang, TRIAL_KEY_DAYS), &free_documents(lang)]
                    ))
                ),
                // Как получить — галочками (задача 173), кнопка карточки —
                // «Написать продавцу», а «Получить месяц бесплатно» с тем же
                // письмом — у первого экрана и у пробного месяца «Цен».
                format!("<span>{}</span>", escape(t(lang, Key::LandingFreeDay))),
                format!("<span>{}</span>", escape(t(lang, Key::LandingFreeOnce))),
                format!("<span>{}</span>", escape(t(lang, Key::LandingFreeNoCard))),
                format!(
                    "<a class=\"button\" href=\"{}\"><span class=\"label\">{}</span></a>",
                    escape(&mail),
                    escape(t(lang, Key::LicenseTrialKeyWrite))
                ),
                format!(
                    "<a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a>",
                    escape(&mail),
                    escape(t(lang, Key::LandingFreeWrite))
                ),
                format!(
                    "<h2 id=\"accountants\">{}</h2>",
                    escape(&fill(t(lang, Key::LandingAccountantsTitle), &[pro]))
                ),
                format!(
                    "<p>{}</p>",
                    escape(&fill(
                        t(lang, Key::LandingAccountantsText),
                        &[pro, &PRO_SEATS.to_string()]
                    ))
                ),
                format!(
                    "<a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a>",
                    accountants_path(lang),
                    escape(t(lang, Key::AccountantsLink))
                ),
            ];
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            for words in [
                t(lang, Key::TrialMailSubject),
                t(lang, Key::TrialMailSource),
                t(lang, Key::BuyAccept),
            ] {
                if !mail.contains(&mailto_part(words)) {
                    wrong.push(format!("{lang:?}: в письме нет «{words}»"));
                }
            }
            let at = |piece: &str| html.find(piece);
            if !(at("class=\"hero\"") < at("<div class=\"offers\">")
                && at("<div class=\"offers\">") < at("data-module"))
            {
                wrong.push(format!("{lang:?}: блоки не сразу под первым экраном"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Страница для бухгалтеров (задача 159) — на своём языке, рядом со
    /// страницей языка: заголовок, описание, превью и JSON-LD, что даёт
    /// «Pro» карточками со словами сводки экрана ИП, месяц «Pro» бесплатно —
    /// дни и места из ядра — с письмом продавцу (ՀՎՀՀ, если есть, «откуда
    /// узнали» и слова согласия) и карточка «Pro» с ценой и «Купить». На неё
    /// ведут карточка главной и подвал каждой страницы.
    #[test]
    fn the_bookkeepers_page_offers_the_pro_month_in_the_core_s_numbers() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = accountants_sample(lang);
            let pro = t(lang, Key::PlanPro);
            let mail = accountants_mail(lang);
            let at = accountants_path(lang);
            let need = [
                format!("<html lang=\"{}\">", lang.code()),
                format!(
                    "<title>{}</title>",
                    escape(&fill(t(lang, Key::AccountantsTitle), &[pro]))
                ),
                format!(
                    "<h1>{}</h1>",
                    escape(&fill(t(lang, Key::AccountantsTitle), &[pro]))
                ),
                format!(
                    "<meta name=\"description\" content=\"{}\" />",
                    escape(&fill(
                        t(lang, Key::AccountantsDescription),
                        &[pro, &PRO_SEATS.to_string()]
                    ))
                ),
                format!("<link rel=\"canonical\" href=\"https://kvartik.com{at}\" />"),
                "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://kvartik.com/accountants/\" />"
                    .to_owned(),
                format!("<meta property=\"og:url\" content=\"https://kvartik.com{at}\" />"),
                "\"@type\":\"WebPage\"".to_owned(),
                format!(
                    "<h3>{}</h3>",
                    escape(&fill(
                        t(lang, Key::AccountantsSeatsTitle),
                        &[&PRO_SEATS.to_string()]
                    ))
                ),
                format!("<p>{}</p>", escape(t(lang, Key::OfficeSummaryAbout))),
                format!(
                    "<p>{}</p>",
                    escape(&fill(
                        t(lang, Key::AccountantsFreeText),
                        &[pro, &days(lang, TRIAL_KEY_DAYS), &PRO_SEATS.to_string()]
                    ))
                ),
                format!("href=\"{}\"", escape(&mail)),
                format!("href=\"{}#{}\"", buy_path(lang), Tariff::Pro.buy_id()),
                escape(&i18n::money(lang, PRO_PRICE)),
            ];
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            if html.matches(&format!("href=\"{}\"", escape(&mail))).count() != 2 {
                wrong.push(format!(
                    "{lang:?}: письмо не у первого экрана и не у месяца «Pro»"
                ));
            }
            for words in [
                fill(t(lang, Key::AccountantsMailSubject), &[pro]),
                t(lang, Key::TrialMailSource).to_owned(),
                t(lang, Key::BuyAccept).to_owned(),
            ] {
                if !mail.contains(&mailto_part(&words)) {
                    wrong.push(format!("{lang:?}: в письме нет «{words}»"));
                }
            }
            let link = format!(
                "<a href=\"{at}\">{}</a>",
                escape(t(lang, Key::AccountantsLink))
            );
            for (name, page) in [("лендинг", sample(lang)), ("отзывы", feedback_sample(lang))]
            {
                if !page.contains(&link) {
                    wrong.push(format!("{lang:?} {name}: подвал не ведёт к бухгалтерам"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Руководство подачи (задача 159): под оговоркой — строка «Месяц
    /// бесплатно» ссылкой на блок главной своего языка.
    #[test]
    fn the_filing_guide_offers_the_free_month() {
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::File);
            let line = format!(
                "<p class=\"free\"><a href=\"{}#free\">{}</a></p>",
                url(lang),
                escape(t(lang, Key::GuideFileFree))
            );
            assert!(html.contains(&line), "{lang:?}: нет {line}");
            assert!(
                sample(lang).contains("<h2 id=\"free\">"),
                "{lang:?}: нет #free"
            );
        }
    }

    /// Страница «Отзывы и предложения» (задача 114) — на своём языке, рядом
    /// со страницей языка: зачем писать, письмо продавцу с темой и строками,
    /// которые человек дополнит, — версия программы с тем, где её найти, —
    /// Telegram продавца, адрес почты словами, что приложить и чего не
    /// присылать.
    #[test]
    fn the_feedback_page_leads_to_the_seller_with_the_version() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = feedback_sample(lang);
            let text = |key: Key| escape(t(lang, key));
            let where_version = [t(lang, Key::NavProfile), t(lang, Key::AboutTitle)];
            let mut need = vec![
                format!("<html lang=\"{}\">", lang.code()),
                format!("<title>{}</title>", text(Key::FeedbackTitle)),
                format!("<h1>{}</h1>", text(Key::FeedbackTitle)),
                format!("<meta name=\"description\" content=\"{}\" />", text(Key::FeedbackDescription)),
                format!("<link rel=\"canonical\" href=\"https://kvartik.com{}\" />", feedback_path(lang)),
                "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://kvartik.com/feedback/\" />".to_owned(),
                format!("<a class=\"brand\" href=\"{}\">", url(lang)),
                "<article class=\"legal feedback\">".to_owned(),
                format!("<p>{}</p>", text(Key::FeedbackAbout)),
                format!(
                    "<a class=\"button secondary\" href=\"{TELEGRAM}\"><span class=\"label\">{}</span></a>",
                    text(Key::FeedbackTelegram)
                ),
                linked(t(lang, Key::FeedbackMailHint), &format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>")),
                format!(
                    "<p class=\"hint\">{}</p>",
                    linked(t(lang, Key::FeedbackPhone), &format!("<a class=\"phone\" href=\"{PHONE_LINK}\">{PHONE}</a>"))
                ),
                format!("<h2>{}</h2>", text(Key::FeedbackWhat)),
                format!("<li>{}</li>", escape(&fill(t(lang, Key::FeedbackVersion), &where_version))),
                format!("<li>{}</li>", text(Key::FeedbackDevice)),
                format!("<li>{}</li>", text(Key::FeedbackSteps)),
                format!("<li>{}</li>", text(Key::FeedbackScreenshot)),
                format!("<h2>{}</h2>", text(Key::FeedbackNot)),
                format!("<p>{}</p>", text(Key::FeedbackNotText)),
            ];
            for other in Lang::ALL {
                need.push(format!(
                    "<link rel=\"alternate\" hreflang=\"{}\" href=\"https://kvartik.com{}\" />",
                    other.code(),
                    feedback_path(other)
                ));
                need.push(format!(
                    "<a href=\"{}\" hreflang=\"{}\"",
                    feedback_path(other),
                    other.code()
                ));
            }
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            if current_langs(&html) != 1 {
                wrong.push(format!("{lang:?}: текущий язык не один"));
            }
            // Письмо — адресом продавца, с темой и строками, первая из
            // которых — версия и где её найти; `&` между ними — ссылкой на
            // знак (Правило 13).
            let mail = format!(
                "<a class=\"button\" href=\"mailto:{EMAIL}?subject={}&amp;body={}\"><span class=\"label\">{}</span></a>",
                mailto_part(t(lang, Key::FeedbackMailSubject)),
                mailto_part(&fill(t(lang, Key::FeedbackMailBody), &where_version)),
                text(Key::BuyWrite)
            );
            if !html.contains(&mail) {
                wrong.push(format!("{lang:?}: нет письма {mail}"));
            }
            let body = fill(t(lang, Key::FeedbackMailBody), &where_version);
            if !body.contains(t(lang, Key::NavProfile))
                || !body.contains(t(lang, Key::AboutTitle))
                || body.lines().count() != 3
            {
                wrong.push(format!(
                    "{lang:?}: в письме не три строки или не сказано, где версия: {body}"
                ));
            }
            if html.contains("og:") || html.contains("{}") || html.contains("<form") {
                wrong.push(format!(
                    "{lang:?}: разметка лендинга, незаполненный шаблон или форма"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Модуль калькулятора в тестах страниц.
    const CALC: Calc = Calc {
        module: "kvartik-site-calc-c.js",
        wasm: "kvartik-site-calc-c_bg.wasm",
    };

    /// Медиа страницы для проверок разметки — имена, как у сборки.
    static MEDIA_SAMPLE: std::sync::LazyLock<Media> = std::sync::LazyLock::new(|| {
        let picture = |n: u8, width, height| Picture {
            url: format!("kvartik-site-{n:016x}.webp"),
            width,
            height,
        };
        Media {
            webm: "kvartik-site-00000000000000aa.webm".to_owned(),
            mp4: "kvartik-site-00000000000000bb.mp4".to_owned(),
            poster: picture(0, 720, 1560),
            shots: (1..=4)
                .map(|n| (picture(n, 720, 1560), picture(n + 10, 1280, 800)))
                .collect(),
            report: picture(20, 720, 1560),
            cabinet: (0..u8::try_from(CABINET.len()).expect("снимков меньше 256"))
                .map(|n| (picture(30 + n, 800, 400), picture(50 + n, 360, 180)))
                .collect(),
            paying: (0..u8::try_from(PAYING.len()).expect("снимков меньше 256"))
                .map(|n| (picture(70 + n, 540, 600), picture(90 + n, 360, 400)))
                .collect(),
            settle: picture(21, 720, 1560),
            settling: (0..u8::try_from(SETTLING.len()).expect("снимков меньше 256"))
                .map(|n| (picture(110 + n, 800, 400), picture(130 + n, 360, 180)))
                .collect(),
        }
    });

    fn checked() -> Option<Date> {
        rules::armenia().checked()
    }

    /// Калькулятор (задача 34): модуль — по адресу от корня, у каждой строки
    /// и гражданства — вариант с именем, как в данных, поля — с именами,
    /// которые разбирает ядро (`example::Raw`), а поля, нужные не всегда,
    /// спрятаны, пока их не попросит ответ.
    #[test]
    fn the_calculator_form_matches_the_core() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let mut need = vec![
                format!(
                    "data-module=\"/{}\" data-wasm=\"/{}\"",
                    CALC.module, CALC.wasm
                ),
                escape(t(lang, Key::CalcTitle)),
                escape(t(lang, Key::CalcPrompt)),
            ];
            for kind in example::KINDS {
                need.push(format!(
                    "<option value=\"{}\">{}</option>",
                    example::kind_id(kind),
                    escape(t(lang, turnover::kind_key(kind)))
                ));
            }
            // Гражданство — сегментами (задача 173): те же значения и подписи
            // профиля; ответ раскрывает свёртки словом страницы, а кнопка —
            // «Перенести в Kvartik».
            for (residency, key) in example::RESIDENCIES.into_iter().zip([
                Key::ResidencyCitizen,
                Key::ResidencyForeignWithStatus,
                Key::ResidencyForeignWithoutStatus,
            ]) {
                need.push(format!(
                    "<input type=\"radio\" name=\"residency\" value=\"{}\" aria-describedby=\"calc-residency-error\" /><span>{}</span>",
                    example::residency_id(residency),
                    escape(t(lang, key))
                ));
            }
            need.push(format!("data-show=\"{}\"", escape(t(lang, Key::CalcShow))));
            need.push(format!(
                "data-handoff><span class=\"label\">{}</span></a></p>\n        <p class=\"hint\">{}</p>",
                escape(t(lang, Key::CalcMove)),
                escape(t(lang, Key::CalcHandoffHint))
            ));
            for name in [
                "kind",
                "turnover",
                "expenses",
                "birth",
                "residency",
                "pension",
                "resident",
            ] {
                need.push(format!("name=\"{name}\""));
                need.push(format!("data-error=\"{name}\""));
            }
            for optional in ["expenses", "pension", "resident"] {
                need.push(format!("data-field=\"{optional}\" hidden"));
            }
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            if html.matches("<input name=\"").count() + html.matches("<select name=\"").count() != 6
                || html
                    .matches("<input type=\"radio\" name=\"residency\"")
                    .count()
                    != 3
            {
                wrong.push(format!(
                    "{lang:?}: полей не семь — шесть и гражданство тремя сегментами"
                ));
            }
            // Введённое берёт с собой любая ссылка в программу, а под
            // ссылкой калькулятора сказано, что она возьмёт (задача 34).
            if !html.contains(&escape(t(lang, Key::CalcHandoffHint))) {
                wrong.push(format!("{lang:?}: не сказано, что ссылка возьмёт с собой"));
            }
            // Ссылка в программу — с языком страницы (полный прогон
            // 2026-11-10, п. 11), и голой `/app/` не осталось. Ссылок пять:
            // низ бокового меню и строка телефона (задача 168, этап 4; до
            // него — строка меню, задача 134), первый экран, калькулятор
            // и «Кому подходит».
            let link = format!("href=\"/app/?lang={}\"", lang.code());
            let links = html.matches(&link).count();
            if links != 5 || html.matches(&format!("{link} data-handoff>")).count() != links {
                wrong.push(format!(
                    "{lang:?}: не у всех пяти ссылок в программу есть data-handoff и язык"
                ));
            }
            if html.contains("href=\"/app/\"") {
                wrong.push(format!("{lang:?}: ссылка в программу без языка страницы"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    fn sample(lang: Lang) -> String {
        page(
            lang,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            &CALC,
            &MEDIA_SAMPLE,
            checked(),
            &marks_sample(),
        )
    }

    /// Каждая страница — на своём языке, называет себя канонической, все
    /// три языка и армянскую «по умолчанию», ведёт в программу, на своё
    /// оформление и скрипт и на календарь своего языка, а текущий язык
    /// у переключателя — ровно один, свой.
    #[test]
    fn pages_name_every_language_and_lead_into_the_app() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let mut need = vec![
                format!("<html lang=\"{}\">", lang.code()),
                format!(
                    "<link rel=\"canonical\" href=\"https://kvartik.com{}\" />",
                    url(lang)
                ),
                "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://kvartik.com/\" />"
                    .to_owned(),
                "<link rel=\"stylesheet\" href=\"/kvartik-site-a.css\" />".to_owned(),
                "<script src=\"/kvartik-site-b.js\" defer></script>".to_owned(),
                format!(
                    "<a class=\"button\" href=\"/app/?lang={}\" data-handoff>",
                    lang.code()
                ),
                format!("href=\"webcal://kvartik.com/calendar/{}.ics\"", lang.code()),
                format!("<a href=\"/app/{LICENSES}\">"),
                escape(t(lang, Key::WelcomeHeadline)),
                escape(t(lang, Key::LandingDisclaimer)),
                format!(
                    "hreflang=\"{0}\" lang=\"{0}\" aria-current=\"page\"",
                    lang.code()
                ),
            ];
            for other in Lang::ALL {
                need.push(format!(
                    "<link rel=\"alternate\" hreflang=\"{}\" href=\"https://kvartik.com{}\" />",
                    other.code(),
                    url(other)
                ));
            }
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            if current_langs(&html) != 1 {
                wrong.push(format!("{lang:?}: текущий язык не один"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Юридический текст (задача 32) — на своём языке, рядом со страницей
    /// этого языка: канонический адрес — свой, переводы и языки шапки ведут
    /// к тому же тексту на другом языке, «Kvartik» — на страницу языка,
    /// заголовок — название из файла, а заметок для человека на странице нет.
    #[test]
    fn legal_pages_link_their_translations() {
        let mut wrong = Vec::new();
        for doc in Legal::ALL {
            for lang in Lang::ALL {
                let html = legal_sample(doc, lang, None);
                let name = format!("{}.{}.md", doc.name(), lang.code());
                let (_, source) = LEGAL
                    .iter()
                    .find(|(file, _)| *file == name)
                    .expect("текст есть");
                let title = source
                    .lines()
                    .next()
                    .and_then(|line| line.strip_prefix("# "))
                    .expect("название");
                let mut need = vec![
                    format!("<html lang=\"{}\">", lang.code()),
                    format!("<title>{}</title>", escape(title)),
                    format!(
                        "<link rel=\"canonical\" href=\"https://kvartik.com{}\" />",
                        doc.path(lang)
                    ),
                    format!(
                        "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://kvartik.com{}\" />",
                        doc.path(Lang::Am)
                    ),
                    format!("<a class=\"brand\" href=\"{}\">", url(lang)),
                    format!("<h1>{}</h1>", escape(title)),
                    "<article class=\"legal\">".to_owned(),
                    format!("<a href=\"mailto:{EMAIL}\">"),
                ];
                for other in Lang::ALL {
                    need.push(format!(
                        "<link rel=\"alternate\" hreflang=\"{}\" href=\"https://kvartik.com{}\" />",
                        other.code(),
                        doc.path(other)
                    ));
                    need.push(format!(
                        "<a href=\"{}\" hreflang=\"{}\"",
                        doc.path(other),
                        other.code()
                    ));
                }
                for piece in need {
                    if !html.contains(&piece) {
                        wrong.push(format!("{name}: нет {piece}"));
                    }
                }
                if current_langs(&html) != 1 {
                    wrong.push(format!("{name}: текущий язык не один"));
                }
                if html.contains("Для проверки") || html.contains("og:") {
                    wrong.push(format!(
                        "{name}: заметка для человека или разметка лендинга"
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Подвал каждой страницы ведёт на страницу «Купить» и оба юридических
    /// текста своего языка, на тексты лицензий и к продавцу — почтой,
    /// в Telegram и страницей отзывов (задача 114), на страницу о налоге и оба
    /// руководства (задача 128) — с годом правил версии 2026.12, написанным
    /// рукой: сверка 25.11.2026 — сроки 2027 года, медстраховка помесячно
    /// с 2027 года. Оговорка о расчёте — у каждой, а у страницы для
    /// бухгалтеров — своя, без совета сверить с бухгалтером (задача 158).
    #[test]
    fn every_footer_leads_to_the_terms_and_the_seller() {
        let mut wrong = Vec::new();
        for (name, html) in every_page() {
            let lang = Lang::ALL
                .into_iter()
                .find(|lang| html.contains(&format!("<html lang=\"{}\">", lang.code())))
                .expect("язык страницы");
            let footer = &html[html.find("<footer>").expect("подвал")..];
            let disclaimer = if name == format!("{lang:?} {}", accountants_path(lang)) {
                Key::AccountantsDisclaimer
            } else {
                Key::LandingDisclaimer
            };
            for piece in [
                format!(
                    "<a href=\"{}\">{}</a>",
                    buy_path(lang),
                    escape(t(lang, Key::BuyLink))
                ),
                format!(
                    "<a href=\"{}\">{}</a>",
                    Legal::Terms.path(lang),
                    escape(t(lang, Key::LegalTerms))
                ),
                format!(
                    "<a href=\"{}\">{}</a>",
                    Legal::Privacy.path(lang),
                    escape(t(lang, Key::LegalPrivacy))
                ),
                format!("<a href=\"/app/{LICENSES}\">"),
                format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>"),
                format!(
                    "<a href=\"{TELEGRAM}\">{}</a>",
                    escape(t(lang, Key::ContactTelegram))
                ),
                format!(
                    "<a href=\"{}\">{}</a>",
                    feedback_path(lang),
                    escape(t(lang, Key::FeedbackTitle))
                ),
                // Телефон и адрес продавца (задача 90): банк требует их на
                // сайте магазина, принимающего карты.
                format!("<a class=\"phone\" href=\"{PHONE_LINK}\">{PHONE}</a>"),
                format!(
                    "<p>{}</p>",
                    escape(&fill(
                        t(lang, Key::Seller),
                        &[SELLER_TIN, t(lang, Key::SellerAddress)]
                    ))
                ),
                format!(
                    "<a href=\"{}\">{}</a>",
                    tax_path(lang),
                    escape(t(lang, Key::TaxPageLink))
                ),
                format!(
                    "<a href=\"{}\">{}</a>",
                    guide_path(lang, Guide::Deadlines),
                    escape(&fill(t(lang, Key::GuideDeadlinesLink), &["2027"]))
                ),
                format!(
                    "<a href=\"{}\">{}</a>",
                    guide_path(lang, Guide::Health),
                    escape(&fill(t(lang, Key::GuideHealthLink), &["2027"]))
                ),
                format!("<p>{}</p>", escape(t(lang, disclaimer))),
            ] {
                if !footer.contains(&piece) {
                    wrong.push(format!("{name}: в подвале нет {piece}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Страница о налоге на языке `lang`, как её пишет сборка.
    fn tax_sample(lang: Lang) -> String {
        tax_page(
            lang,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &marks_sample(),
        )
    }

    /// Сколько языков переключатель страницы называет текущим
    /// (`aria-current` в `nav.langs`): ровно один — свой. Пункт открытой
    /// страницы в боковом меню (задача 168, этап 4) — тоже `aria-current`,
    /// но он не язык.
    fn current_langs(html: &str) -> usize {
        piece(html, "<nav class=\"langs\"", "</nav>")
            .map_or(0, |langs| langs.matches("aria-current=\"page\"").count())
    }

    /// Кусок `html` от первого `start` до ближайшего после него `end`
    /// включительно — строка таблицы или пункт списка, чтобы искать в нём,
    /// а не во всей странице.
    fn piece<'a>(html: &'a str, start: &str, end: &str) -> Option<&'a str> {
        let at = html.find(start)?;
        let to = html[at..].find(end)? + at + end.len();
        Some(&html[at..to])
    }

    /// Ссылка страницы на текст акта записи правил — как её пишет
    /// `source_links`, без него.
    fn law_link(url: &str, law: &str, article: &str) -> String {
        format!(
            "<a href=\"{}\" lang=\"hy\">{}, {}</a>",
            escape(url),
            escape(law),
            escape(article)
        )
    }

    /// Письмо ՊԵԿ записи правил (задача 138) так, как его ждёт тест, —
    /// своей записью шаблона, а не через `source_checked`: у записей файла
    /// правил вопрос один — «16» — или их несколько через запятую.
    fn letter_text(lang: Lang, letter: &rules::Letter) -> String {
        let key = if letter.questions.contains(", ") {
            Key::TaxPageLetter
        } else {
            Key::TaxPageLetterOne
        };
        fill(
            &escape(t(lang, key)),
            &[
                &format!("<span lang=\"hy\">{}</span>", escape(&letter.number)),
                &escape(&i18n::date(lang, letter.date)),
                &escape(&letter.questions),
            ],
        )
    }

    /// Страница о налоге говорит, что услуги микропредпринимателей с 2027 года не
    /// вычитаются (KV-188): под таблицей ставок, с днём и законом ՀՕ-545-Ն, а
    /// страница дня до него — нет.
    #[test]
    fn the_tax_page_says_what_micro_entrepreneurs_change() {
        let all = rules::armenia();
        let (last, first) = (
            Date::new(2026, 12, 31).expect("день"),
            Date::new(2027, 1, 1).expect("день"),
        );
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let words = escape(&fill(
                t(lang, Key::TaxPageMicroServices),
                &[&i18n::date(lang, first)],
            ));
            let now = tax_rates(lang, all, first);
            if !now.contains(&format!("</table>\n        <p>{words}<br />"))
                || !now.contains("https://www.arlis.am/hy/acts/235961")
            {
                wrong.push(format!("{lang:?}: нет слов или закона ՀՕ-545-Ն"));
            }
            let before = tax_rates(lang, all, last);
            if before.is_empty() || before.contains(&words) {
                wrong.push(format!("{lang:?}: слова раньше своего дня"));
            }
            if !tax_sample(lang).contains(&words) {
                wrong.push(format!("{lang:?}: на странице слов нет"));
            }
        }
        assert!(wrong.is_empty(), "услуги микропредпринимателей: {wrong:#?}");
    }

    /// Страница о налоге говорит, что с 2027 года акт ՊԵԿ о некоторых
    /// нарушениях закрывает оба режима (KV-188; решение человека 2027-01-01 —
    /// одной фразой): сразу под порогом, который тоже кончает режим, со ссылками
    /// на четыре статьи НК и на ՀՕ-545-Ն, ст. 19, ч. 9; страница дня до
    /// правила — молчит.
    #[test]
    fn the_tax_page_says_what_acts_close_both_regimes() {
        let all = rules::armenia();
        let (last, first) = (
            Date::new(2026, 12, 31).expect("день"),
            Date::new(2027, 1, 1).expect("день"),
        );
        let threshold = rules::on(all.turnover_threshold(), first).expect("порог есть");
        let limit = Money::new(threshold.amount, Currency::Amd);
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let words = escape(&fill(t(lang, Key::RegimeBans), &[&i18n::date(lang, first)]));
            let above = escape(&fill(
                t(lang, Key::TaxPageThreshold),
                &[&i18n::money(lang, limit)],
            ));
            let now = tax_rates(lang, all, first);
            let Some(said) = piece(&now, &format!("<p>{words}<br />"), "</p>") else {
                wrong.push(format!("{lang:?}: слов о запрете нет"));
                continue;
            };
            for law in [
                "https://www.arlis.am/hy/acts/236071",
                "հոդված 254, մաս 3, կետեր 9–12; հոդված 255, մաս 1, կետ 6; հոդված 267, մաս 5, կետեր 13–16; հոդված 268, մաս 1, կետ 6",
                "https://www.arlis.am/hy/acts/235961",
                "հոդված 19, մաս 9",
            ] {
                if !said.contains(law) {
                    wrong.push(format!("{lang:?}: нет источника «{law}»"));
                }
            }
            let next = now
                .split_once(&format!("<p>{above}<br />"))
                .and_then(|(_, rest)| rest.split_once("</p>"))
                .map(|(_, rest)| rest.trim_start());
            if !next.is_some_and(|next| next.starts_with(said)) {
                wrong.push(format!("{lang:?}: слова не под порогом"));
            }
            // Начало слов — до дня правила: днём они и отличались бы.
            let (start, _) = t(lang, Key::RegimeBans)
                .split_once("{}")
                .expect("день в словах есть");
            let before = tax_rates(lang, all, last);
            if before.is_empty() || before.contains(&escape(start)) {
                wrong.push(format!("{lang:?}: слова раньше своего дня"));
            }
            if !now.contains(&escape(start)) {
                wrong.push(format!("{lang:?}: начала слов на странице нет"));
            }
            if tax_sample(lang).matches(said).count() != 1 {
                wrong.push(format!("{lang:?}: на странице слова не один раз"));
            }
        }
        assert!(wrong.is_empty(), "запреты обоих режимов: {wrong:#?}");
    }

    /// Страница о налоге (задачи 118 и 126) — на своём языке, по адресу
    /// в папке страницы языка, и всё на ней — из ядра. Сразу под заголовком —
    /// ответ: самая низкая и самая высокая ставка строк дня сверки, порог
    /// и ближайший срок квартала с кварталом; под ним — оглавление по якорям
    /// разделов, которые есть на странице. Ставки — таблицей: у строки
    /// налога — ставка, вычет с нижним пределом из файла правил и ссылка на
    /// свой источник; порог — суммой правил; сроки — те же, что у общего
    /// календаря, у каждого — ссылки на источники его записей
    /// (`deadlines::sources`), а у перенесённых — строка о переносе с его
    /// источниками; пример — ответ калькулятора на тот же ввод; курс ЦБ —
    /// со ссылками на кодекс и на закон о поправке. Превью в чатах — её
    /// заголовок и адрес. Лендинг ведёт на неё карточкой. Без дня сверки нет
    /// ни ответа, ни оглавления, ни разделов: нет и правил, по которым их
    /// писать.
    #[test]
    fn the_tax_page_takes_every_number_from_the_core() {
        let all = rules::armenia();
        let day = checked().expect("правила сверены");
        let until = Date::new(day.year() + 1, 12, 31).expect("день");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = tax_sample(lang);
            let percent =
                |value: rules::Percent| i18n::percent(lang, i64::from(value.hundredths()));
            let text = |key: Key| escape(t(lang, key));
            let mut need = vec![
                format!("<html lang=\"{}\">", lang.code()),
                format!("<link rel=\"canonical\" href=\"https://kvartik.com{}\" />", tax_path(lang)),
                // День сверки правил, а сразу за ним в том же абзаце — что доля
                // ответа не из файла правил, со своими статьями и днём сверки
                // (задача 154).
                format!(
                    "<p>{} {}</p>",
                    escape(&fill(t(lang, Key::TaxPageLead), &[&i18n::date(lang, day)])),
                    escape(&fill(
                        t(lang, Key::TaxPageLeadShare),
                        &[&i18n::date(lang, turnover::SHARE_CHECKED)]
                    ))
                ),
                format!("<meta property=\"og:url\" content=\"https://kvartik.com{}\" />", tax_path(lang)),
                format!("<meta property=\"og:title\" content=\"{}\" />", text(Key::TaxPageTitle)),
                format!("<meta property=\"og:description\" content=\"{}\" />", text(Key::TaxPageDescription)),
                "<meta property=\"og:image\" content=\"https://kvartik.com/app/icons/icon-512.png\" />".to_owned(),
            ];
            let mut rates: Vec<_> = all
                .turnover_rates()
                .iter()
                .filter(|r| r.from <= day && r.until.is_none_or(|u| day <= u))
                .collect();
            if rates.len() < 10 {
                wrong.push(format!(
                    "{lang:?}: ставок дня сверки {} — меньше строк таблицы",
                    rates.len()
                ));
            }
            // Ответ сверху — первым абзацем под заголовком, а под ним
            // оглавление: «от» — самая низкая ставка строк, «до» — самая
            // высокая, срок — четыре дня года по записи `turnover_due`.
            let terms = deadlines::general(day, until);
            let mut by_rate = rates.clone();
            by_rate.sort_by_key(|rate| rate.rate);
            let threshold = rules::on(all.turnover_threshold(), day).expect("порог");
            let amount = i18n::money(lang, Money::new(threshold.amount, Currency::Amd));
            let due_day = rules::on(all.turnover_due(), day)
                .expect("срок квартала")
                .day;
            let days: Vec<String> = [1, 4, 7, 10]
                .map(|month| i18n::deadline_day(lang, month, due_day))
                .to_vec();
            let excluded = all
                .turnover_exclusions()
                .last()
                .expect("коды, закрывающие налог с оборота");
            let codes: Vec<&str> = excluded.codes.iter().map(String::as_str).collect();
            let answer = escape(&fill(
                t(lang, Key::TaxPageAnswer),
                &[
                    &amount,
                    &i18n::date(lang, excluded.from),
                    &i18n::and_list(lang, &codes),
                    t(lang, Key::TaxPageShare),
                    &percent(by_rate[0].rate),
                    &percent(by_rate[by_rate.len() - 1].rate),
                    &i18n::and_list(lang, &days.iter().map(String::as_str).collect::<Vec<_>>()),
                ],
            ));
            // Под ответом — кто подготовил страницу (задача 158).
            need.push(format!(
                "<h1>{}</h1>\n        <p class=\"answer\">{answer}</p>\n{}        <nav class=\"contents\" aria-label=\"{}\">",
                text(Key::TaxPageTitle),
                byline(lang),
                text(Key::TaxPageContents)
            ));
            for (id, heading) in [
                ("rates", Key::TaxPageRates),
                ("deadlines", Key::TaxPageDeadlines),
                ("example", Key::TaxPageExample),
                ("currency", Key::TaxPageCurrency),
            ] {
                need.push(format!("<li><a href=\"#{id}\">{}</a></li>", text(heading)));
                need.push(format!("<h2 id=\"{id}\">{}</h2>", text(heading)));
            }
            need.push(format!(
                "<tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr>",
                text(Key::ActivityKind),
                text(Key::TaxLineRate),
                text(Key::TaxPageRateDeduction),
                text(Key::TaxPageSourceColumn)
            ));
            // Строка таблицы — у каждой ставки дня, в порядке файла правил.
            let mut after = 0;
            for rate in rates.drain(..) {
                let head = format!(
                    "<th scope=\"row\">{}</th>",
                    escape(t(lang, turnover::kind_key(rate.kind)))
                );
                let Some(row) = piece(&html[after..], &head, "</tr>") else {
                    wrong.push(format!("{lang:?}: нет строки {head} после прежней"));
                    continue;
                };
                after += html[after..].find(&head).unwrap_or_default();
                let mut flat = fill(t(lang, Key::TaxRateFlat), &[&percent(rate.rate)]);
                if let Some(until) = rate.until {
                    flat = format!(
                        "{flat}; {}",
                        fill(t(lang, Key::TaxRateUntil), &[&i18n::date(lang, until)])
                    );
                }
                let deduction = match (rate.deduction, rate.floor) {
                    (Some(deduction), Some(floor)) => fill(
                        t(lang, Key::TaxRateDeduction),
                        &[&percent(deduction), &percent(floor)],
                    ),
                    _ => t(lang, Key::TaxRateNoDeduction).to_owned(),
                };
                let cells = [
                    format!(
                        "<td data-label=\"{}\">{}</td>",
                        text(Key::TaxLineRate),
                        escape(&flat)
                    ),
                    format!(
                        "<td data-label=\"{}\">{}</td>",
                        text(Key::TaxPageRateDeduction),
                        escape(&deduction)
                    ),
                    format!(
                        "<td data-label=\"{}\" class=\"source\">{}; {}</td>",
                        text(Key::TaxPageSourceColumn),
                        std::iter::once(law_link(
                            &rate.source.url,
                            &rate.source.law,
                            &rate.source.article
                        ))
                        .chain(rate.source.also.iter().map(|also| law_link(
                            &also.url,
                            &also.law,
                            &also.article
                        )))
                        .collect::<Vec<_>>()
                        .join(", "),
                        escape(&fill(
                            t(lang, Key::TaxPageChecked),
                            &[&i18n::date(lang, rate.source.checked)]
                        ))
                    ),
                ];
                for cell in cells {
                    if !row.contains(&cell) {
                        wrong.push(format!("{lang:?}: в строке {head} нет {cell}"));
                    }
                }
            }
            need.push(escape(&fill(t(lang, Key::TaxPageThreshold), &[&amount])));
            // Сроки — у каждого ссылка на источник его записи, а перенос —
            // строкой под списком с источниками каждого переноса.
            if terms.len() < 4 {
                wrong.push(format!(
                    "{lang:?}: сроков {} — меньше четырёх кварталов",
                    terms.len()
                ));
            }
            let mut shifts = Vec::new();
            for deadline in &terms {
                let head = format!(
                    "<li><strong>{}</strong>\u{a0}— {}",
                    escape(&i18n::date(lang, deadline.day)),
                    deadline_what(lang, deadline.kind, true)
                );
                // У взноса медстраховки — ссылка на её руководство (задача 128).
                let health = matches!(
                    deadline.kind,
                    deadlines::Kind::HealthMonth { .. } | deadlines::Kind::HealthYear(_)
                );
                if health
                    != head.contains(&format!("<a href=\"{}\">", guide_path(lang, Guide::Health)))
                {
                    wrong.push(format!(
                        "{lang:?}: у срока {head} ссылка на руководство медстраховки не та"
                    ));
                }
                let Some(item) = piece(&html, &head, "</li>") else {
                    wrong.push(format!("{lang:?}: нет срока {head}"));
                    continue;
                };
                let sources = deadlines::sources(deadline.kind);
                if sources.is_empty() {
                    wrong.push(format!(
                        "{lang:?}: у срока {:?} нет записи правил",
                        deadline.kind
                    ));
                }
                if item.matches("<span class=\"note source\">").count() != sources.len() {
                    wrong.push(format!(
                        "{lang:?}: у срока {head} источников не {}",
                        sources.len()
                    ));
                }
                for source in sources {
                    let link = law_link(&source.url, &source.law, &source.article);
                    if !item.contains(&link) {
                        wrong.push(format!("{lang:?}: у срока {head} нет источника {link}"));
                    }
                }
                shifts.extend(deadlines::moved_sources(deadline.by_law));
            }
            if shifts.is_empty() {
                wrong.push(format!(
                    "{lang:?}: ни один срок не перенесён — проверка переноса ничего не проверила"
                ));
            }
            need.push(format!("<p>{}<br />", text(Key::TaxPageShift)));
            // Под списком — все сроки года по месяцам (задача 128).
            need.push(format!(
                "<a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a>",
                guide_path(lang, Guide::Deadlines),
                escape(&fill(t(lang, Key::GuideDeadlinesAll), &["2027"]))
            ));
            for source in shifts {
                need.push(law_link(&source.url, &source.law, &source.article));
                for also in &source.also {
                    need.push(law_link(&also.url, &also.law, &also.article));
                }
            }
            let (kind, turnover, residency, born) = TAX_EXAMPLE;
            let raw = example::Raw {
                kind: example::kind_id(kind),
                turnover: turnover.to_string(),
                birth: born.to_string(),
                residency: example::residency_id(residency),
                ..example::Raw::default()
            };
            let answer = example::answer(lang, &raw, example::today(None).expect("день"));
            if !answer.errors.is_empty() || answer.blocks.len() < 4 {
                wrong.push(format!(
                    "{lang:?}: пример не посчитан — {:?}",
                    answer.errors
                ));
            }
            for block in answer.blocks {
                need.push(format!(">{}</", escape(&block.text)));
            }
            // Курс ЦБ — кодекс и закон о поправке, каждый своей ссылкой.
            let rate_day = rules::on(all.rate_day(), day).expect("курс ЦБ");
            need.push(escape(&fill(
                t(lang, Key::TaxPageCurrencyAbout),
                &[&i18n::date(lang, rate_day.from)],
            )));
            let source = &rate_day.source;
            if source.also.is_empty() {
                wrong.push("у курса ЦБ нет закона о поправке отдельной ссылкой".to_owned());
            }
            let mut links = vec![law_link(&source.url, &source.law, &source.article)];
            links.extend(
                source
                    .also
                    .iter()
                    .map(|also| law_link(&also.url, &also.law, &also.article)),
            );
            need.push(links.join(", "));
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            // Ни одна ссылка на закон не несёт адреса в своём тексте.
            if html.contains(", https://") || html.contains("(https://") {
                wrong.push(format!("{lang:?}: адрес в тексте ссылки на закон"));
            }
            if !sample(lang).contains(&format!(
                "<a class=\"button secondary\" href=\"{}\">",
                tax_path(lang)
            )) {
                wrong.push(format!("{lang:?}: лендинг не ведёт на страницу о налоге"));
            }
        }
        let bare = tax_page(Lang::Ru, "a.css", "b.js", "/app/", None, &marks_sample());
        for absent in [
            "id=\"rates\"",
            "id=\"example\"",
            "class=\"answer\"",
            "class=\"contents\"",
            "dateModified",
        ] {
            if bare.contains(absent) {
                wrong.push(format!("без сверки на странице {absent}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Ответ сверху (задача 126) — числами, написанными рукой по файлу правил
    /// версии 2026.12, а не теми же вызовами, что у страницы: заявление
    /// в КГД (ՊԵԿ), порог 115 000 000 ֏, коды 69, 70, 78.2 и 78.3 с 01.07.2025
    /// (НК 254(3)(3.1)), сразу за ними — доля 20 % и больше в фирме
    /// с источником, НК 30(1) и 254(3)(5) (задача 153), ставки строк от 1 %
    /// (высокие технологии) до 20 %
    /// (прочие доходы при заявлении об общепите) и четыре дня срока — 20 января,
    /// апреля, июля и октября (НК 261(1), 262(1)) — по закону, без переноса.
    /// Ближайшего квартала в нём нет: страница стоит на дне сверки правил,
    /// и абзац одинаков в любой день одних правил (решение человека
    /// 2026-11-25). Чего-то нет в правилах дня — до 01.07.2025 кодов, до
    /// 2025 года ставок, — нет и абзаца, а не его половины.
    #[test]
    fn the_answer_names_four_days_by_law() {
        let all = rules::armenia();
        let answer = |lang, year, month, day| {
            tax_answer(lang, all, Date::new(year, month, day).expect("день"))
        };
        let russian = answer(Lang::Ru, 2026, 11, 25);
        for piece in [
            "<p class=\"answer\">Налог с оборота\u{a0}— режим, который ИП в Армении выбирает заявлением в КГД (ՊԵԿ), \
             если оборот и за прошлый, и за текущий год не больше 115\u{a0}000\u{a0}000\u{a0}֏",
            "(ст.\u{a0}254 НК; в том числе с 01.07.2025\u{a0}— коды 69, 70, 78.2 и 78.3). \
             Есть доля 20\u{a0}% и больше в фирме? Тогда налог с оборота вам закрыт \
             (ст.\u{a0}30, ч.\u{a0}1 и ст.\u{a0}254, ч.\u{a0}3, п.\u{a0}5 НК)\u{a0}— сверьте с бухгалтером. \
             Ставка\u{a0}— от 1\u{a0}% до 20\u{a0}% дохода квартала",
            "не позднее 20 января, 20 апреля, 20 июля и 20 октября\u{a0}— за квартал, который закончился перед этим месяцем.</p>",
        ] {
            assert!(russian.contains(piece), "нет «{piece}» в {russian}");
        }
        let english = answer(Lang::En, 2026, 11, 25);
        for piece in [
            "codes 69, 70, 78.2 and 78.3). Do you own 20% or more of a company? \
             Then you can&#39;t be a turnover tax payer (Art.\u{a0}30(1) and Art.\u{a0}254(3)(5) \
             of the Tax Code)\u{a0}— check with your accountant. The rate is",
            "no later than January 20, April 20, July 20 and October 20",
        ] {
            assert!(english.contains(piece), "нет «{piece}» в {english}");
        }
        let armenian = answer(Lang::Am, 2026, 11, 25);
        for piece in [
            "69, 70, 78.2 և 78.3 կոդերով գործունեությունը)։ Ունե՞ք 20% և ավելի բաժնեմաս \
             կազմակերպությունում։ Այդ դեպքում դուք չեք կարող լինել շրջանառության հարկ վճարող \
             (Հարկային օրենսգրքի 30-րդ հոդվածի 1-ին մաս և 254-րդ հոդվածի 3-րդ մասի 5-րդ կետ)՝ \
             ճշտեք հաշվապահի հետ։ Դրույքաչափը",
            "ոչ ուշ, քան հունվարի 20-ը, ապրիլի 20-ը, հուլիսի 20-ը և հոկտեմբերի 20-ը",
        ] {
            assert!(armenian.contains(piece), "нет «{piece}» в {armenian}");
        }
        assert!(
            !armenian.contains(". "),
            "латинская точка в армянском ответе: {armenian}"
        );
        // Ни квартала, ни года срока: абзац одинаков в любой день одних правил.
        assert_eq!(
            russian,
            answer(Lang::Ru, 2027, 3, 1),
            "ответ зависит от дня"
        );
        assert!(
            !russian.contains("квартал 20"),
            "в ответе назван квартал: {russian}"
        );
        assert_eq!(answer(Lang::Ru, 2025, 6, 30), "", "до кодов 254(3)(3.1)");
        assert_eq!(answer(Lang::Ru, 2024, 6, 1), "", "до ставок 2025 года");
    }

    /// По-русски ищут «КГД» (решение человека 2026-11-25): на каждой русской
    /// странице сайта, где есть ՊԵԿ, первое упоминание — «КГД (ՊԵԿ)».
    /// Юридические тексты — утверждённые файлы, и ՊԵԿ в них нет: правка
    /// текста была бы новой редакцией.
    #[test]
    fn russian_pages_name_the_src_kgd_first() {
        let mut wrong = Vec::new();
        let mut seen = 0;
        for (page, html) in every_page() {
            if !page.starts_with("Ru ") {
                continue;
            }
            let Some(at) = html.find("ՊԵԿ") else {
                continue;
            };
            seen += 1;
            if !html[..at].ends_with("КГД (") {
                wrong.push(format!(
                    "{page}: первое ՊԵԿ — без «КГД»: …{}…",
                    // Срез — по границе знака: за 80 байтов до ՊԵԿ бывает
                    // середина кириллической буквы, и тест падал паникой
                    // вместо слов (найдено задачей 82).
                    &html[html.floor_char_boundary(at.saturating_sub(80))..at + 6]
                ));
            }
        }
        if seen < 3 {
            wrong.push(format!(
                "ՊԵԿ — только на {seen} русских страницах: проверка ничего не проверила"
            ));
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Ссылки на законы (задача 126) — только текстом: адрес, акт и статья
    /// записи правил экранированы и в `href`, и в тексте, у записи и у её
    /// другого акта (`also`), а номер и вопросы писем ՊԵԿ (`letters`, задача
    /// 138) — в своём тексте после дня сверки: «сверено …; ответ …», у одного
    /// вопроса — «вопрос», у нескольких — «вопросы». Сегодня в файле правил
    /// таких знаков нет, и без этой проверки `escape`, убранный из
    /// `source_links` или `source_checked`, прошёл бы молча.
    #[test]
    fn law_links_are_text() {
        let letter = |number: &str, questions: &str| rules::Letter {
            number: number.to_owned(),
            date: Date::new(2026, 12, 1).expect("день"),
            signed: "Ա".to_owned(),
            questions: questions.to_owned(),
        };
        let source = rules::Source {
            law: "ՀՕ-1-Ն \"A\" & <b>".to_owned(),
            article: "հոդված 1 <i>".to_owned(),
            url: "https://www.arlis.am/hy/acts/1?a=1&b=\"2\"".to_owned(),
            checked: Date::new(2026, 11, 25).expect("день"),
            also: vec![rules::Also {
                law: "ՀՕ-2-Ն 'x'".to_owned(),
                article: "<script>".to_owned(),
                url: "https://www.arlis.am/hy/acts/2?c=3&d=4".to_owned(),
            }],
            letters: vec![
                letter("ԿՊ//<b>-2026", "1, <i>2</i>"),
                letter("ԿՊ//&-2026", "3"),
            ],
        };
        let html = source_links(&source);
        assert_eq!(
            html,
            "<a href=\"https://www.arlis.am/hy/acts/1?a=1&amp;b=&quot;2&quot;\" lang=\"hy\">ՀՕ-1-Ն &quot;A&quot; &amp; &lt;b&gt;, \
             հոդված 1 &lt;i&gt;</a>, <a href=\"https://www.arlis.am/hy/acts/2?c=3&amp;d=4\" lang=\"hy\">ՀՕ-2-Ն &#39;x&#39;, \
             &lt;script&gt;</a>"
        );
        let line = tax_source(Lang::Ru, &source);
        let tail = "; сверено 25.11.2026; ответ КГД (ՊԵԿ) на запрос автора программы, \
                    <span lang=\"hy\">ԿՊ//&lt;b&gt;-2026</span> от 01.12.2026 (вопросы 1, &lt;i&gt;2&lt;/i&gt;); \
                    ответ КГД (ՊԵԿ) на запрос автора программы, <span lang=\"hy\">ԿՊ//&amp;-2026</span> \
                    от 01.12.2026 (вопрос 3)</span>";
        assert!(
            line.contains(&format!("{html}{tail}"))
                && !line.contains("<script>")
                && !line.contains("<b>"),
            "{line}"
        );
    }

    /// Описание страницы о налоге для поисковиков (задача 126) — один блок
    /// JSON-LD, и он разбирается как JSON: сама страница (`WebPage`) с её
    /// адресом, заголовком, описанием, языком, днём последней сверки правил
    /// (`dateModified`) и издателем — тем же продавцом, что у страницы языка;
    /// хлебные крошки ведут со страницы своего языка на неё. `<`, `>` и `&`
    /// строк таблицы элемент не закроют. Без дня сверки дня изменения нет.
    #[test]
    fn the_tax_page_describes_itself_for_search_engines() {
        let day = checked().expect("правила сверены");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = tax_sample(lang);
            if html
                .matches("<script type=\"application/ld+json\">")
                .count()
                != 1
            {
                wrong.push(format!("{lang:?}: блоков JSON-LD не один"));
                continue;
            }
            let Some(json) = json_ld(&html) else {
                wrong.push(format!("{lang:?}: нет JSON-LD"));
                continue;
            };
            if json.contains('<') || json.contains('>') || json.contains('&') {
                wrong.push(format!("{lang:?}: <, > или & в блоке как есть"));
            }
            let data: serde_json::Value = match serde_json::from_str(&json) {
                Ok(data) => data,
                Err(error) => {
                    wrong.push(format!("{lang:?}: не JSON — {error}"));
                    continue;
                }
            };
            let site = |path: &str| serde_json::Value::from(format!("https://kvartik.com{path}"));
            let page = &data["@graph"][0];
            let crumbs = &data["@graph"][1];
            let seller = &data["@graph"][2];
            let date = format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day());
            let items = &crumbs["itemListElement"];
            let checks = [
                (
                    data["@context"] == "https://schema.org",
                    "словарь schema.org",
                ),
                (
                    page["@type"] == "WebPage" && page["url"] == site(tax_path(lang)),
                    "страница со своим адресом",
                ),
                (
                    page["name"] == t(lang, Key::TaxPageTitle),
                    "заголовок — как у страницы",
                ),
                (
                    page["description"] == t(lang, Key::TaxPageDescription),
                    "описание — как у страницы",
                ),
                (page["inLanguage"] == lang.code(), "язык страницы"),
                (
                    page["dateModified"] == date.as_str(),
                    "день изменения — день сверки правил",
                ),
                (
                    page["publisher"]["@id"] == seller["@id"],
                    "издатель — продавец",
                ),
                (
                    seller["@type"] == "Organization" && seller["email"] == EMAIL,
                    "продавец с почтой",
                ),
                (
                    seller["@id"] == "https://kvartik.com/#seller",
                    "тот же продавец, что у страницы языка",
                ),
                (
                    page["breadcrumb"]["@id"] == crumbs["@id"]
                        && crumbs["@type"] == "BreadcrumbList",
                    "хлебные крошки",
                ),
                (items.as_array().map(Vec::len) == Some(2), "две ступени"),
                (
                    items[0]["position"] == 1 && items[0]["item"] == site(url(lang)),
                    "первая — страница своего языка",
                ),
                (
                    items[0]["name"] == t(lang, Key::AppName),
                    "имя страницы языка",
                ),
                (
                    items[1]["position"] == 2 && items[1]["item"] == site(tax_path(lang)),
                    "вторая — о налоге",
                ),
                (
                    items[1]["name"] == t(lang, Key::TaxPageLink),
                    "имя страницы о налоге",
                ),
            ];
            for (ok, what) in checks {
                if !ok {
                    wrong.push(format!("{lang:?}: {what}"));
                }
            }
        }
        // Продавец страницы о налоге — тот же узел, что у страницы языка.
        let landing: serde_json::Value =
            serde_json::from_str(&json_ld(&sample(Lang::Ru)).expect("блок")).expect("JSON");
        let tax: serde_json::Value =
            serde_json::from_str(&json_ld(&tax_sample(Lang::Ru)).expect("блок")).expect("JSON");
        if landing["@graph"][1] != tax["@graph"][2] {
            wrong.push("продавец у страницы о налоге другой".to_owned());
        }
        let bare = tax_page(Lang::Ru, "a.css", "b.js", "/app/", None, &marks_sample());
        let data: serde_json::Value =
            serde_json::from_str(&json_ld(&bare).expect("блок")).expect("JSON");
        if !data["@graph"][0]["dateModified"].is_null() {
            wrong.push("без сверки — день изменения".to_owned());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Письма ՊԵԿ записей правил (задача 138) — рядом со ссылками на закон,
    /// а не вместо них, на трёх языках: на странице о налоге — ответ о курсе
    /// ЦБ дня услуги в источнике курса, в руководстве сроков — ответ о годовых
    /// платежах, в руководстве медстраховки — он же о помесячном взносе.
    /// Номер — своим `lang`, ссылки на него нет: ответы не опубликованы.
    #[test]
    fn letters_of_the_src_stand_next_to_the_law() {
        let span = |number: &str| format!("<span lang=\"hy\">{number}</span>");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let pages = [
                ("о налоге", tax_sample(lang), "ԿՊ//3-3/15942-2026"),
                (
                    "сроки",
                    guide_sample(lang, Guide::Deadlines),
                    "ԿՊ//3-3/16168-2026",
                ),
                (
                    "медстраховка",
                    guide_sample(lang, Guide::Health),
                    "ԿՊ//3-3/16168-2026",
                ),
            ];
            for (page, html, number) in pages {
                let Some(at) = html.find(&span(number)) else {
                    wrong.push(format!("{lang:?}, {page}: нет письма {number}"));
                    continue;
                };
                // Перед письмом в той же строке — ссылка на закон.
                let line = &html[html[..at].rfind('\n').unwrap_or(0)..at];
                if !line.contains("<a href=\"https://www.arlis.am/") {
                    wrong.push(format!(
                        "{lang:?}, {page}: письмо {number} без закона рядом: {line}"
                    ));
                }
                if html.contains(&format!("href=\"{number}")) {
                    wrong.push(format!("{lang:?}, {page}: у письма {number} ссылка"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство `guide` на языке `lang` (задача 128), как его пишет сборка.
    fn guide_sample(lang: Lang, guide: Guide) -> String {
        guide_page(
            lang,
            guide,
            "kvartik-site-a.css",
            "kvartik-site-b.js",
            "/app/",
            checked(),
            &MEDIA_SAMPLE,
            &marks_sample(),
        )
        .expect("руководство есть")
    }

    /// Год страницы сроков — по дню сверки: ноябрь и декабрь — следующий,
    /// остальные месяцы — тот же; часов здесь нет.
    #[test]
    fn the_guide_year_follows_the_check_day() {
        let year = |y, m, d| guide_year(Date::new(y, m, d).expect("день"));
        assert_eq!(year(2026, 11, 25), Some(2027));
        assert_eq!(year(2026, 11, 1), Some(2027));
        assert_eq!(year(2026, 12, 31), Some(2027));
        assert_eq!(year(2026, 10, 31), Some(2026));
        assert_eq!(year(2027, 1, 1), Some(2027));
        assert_eq!(
            guide_year(checked().expect("правила сверены")),
            Some(2027),
            "правила 2026.12 — сроки 2027 года"
        );
    }

    /// Руководство сроков (задача 128) — на своём языке, по адресу без года,
    /// и всё на нём — из ядра: ответ — число сроков года и главные из них
    /// днями правил; таблица — те же сроки, что у общего календаря за год
    /// (`deadlines::general`), по месяцам, у каждого — день с переносом, что
    /// сделать (у медстраховки — ссылкой на её руководство), кто и ссылки на
    /// источники его записей; под таблицей — взнос за декабрь, который платят
    /// в следующем году, перенос с источниками и подписка на календарь.
    /// Превью — его заголовок и адрес.
    #[test]
    fn the_deadlines_guide_takes_every_number_from_the_core() {
        let all = rules::armenia();
        let day = checked().expect("правила сверены");
        let year = guide_year(day).expect("год");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Deadlines);
            let text = |key: Key| escape(t(lang, key));
            let path = guide_path(lang, Guide::Deadlines);
            let title = escape(&fill(
                t(lang, Key::GuideDeadlinesTitle),
                &[&year.to_string()],
            ));
            let terms = deadlines::general(
                Date::new(year, 1, 1).expect("день"),
                Date::new(year, 12, 31).expect("день"),
            );
            if terms.len() < 12 {
                wrong.push(format!(
                    "{lang:?}: сроков года {} — меньше месяцев",
                    terms.len()
                ));
            }
            let mut need = vec![
                format!("<html lang=\"{}\">", lang.code()),
                format!("<title>{title}</title>"),
                format!("<link rel=\"canonical\" href=\"https://kvartik.com{path}\" />"),
                "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://kvartik.com/deadlines/\" />".to_owned(),
                format!("<meta property=\"og:url\" content=\"https://kvartik.com{path}\" />"),
                format!("<meta property=\"og:title\" content=\"{title}\" />"),
                // Над ответом — «Коротко» (задача 173).
                format!("<h1>{title}</h1>\n{}        <p class=\"answer\">", short_mark(lang)),
                format!("href=\"webcal://kvartik.com/calendar/{}.ics\"", lang.code()),
                format!("<p class=\"address\">https://kvartik.com/calendar/{}.ics</p>", lang.code()),
                // Абзац кончается днём сверки правил: доли у руководства нет —
                // нет и слов о ней (`TaxPageLeadShare`, задача 154).
                format!(
                    "<p>{}</p>",
                    escape(&fill(t(lang, Key::TaxPageLead), &[&i18n::date(lang, day)]))
                ),
                format!("<p>{}<br />", text(Key::TaxPageShift)),
            ];
            for other in Lang::ALL {
                need.push(format!(
                    "<link rel=\"alternate\" hreflang=\"{}\" href=\"https://kvartik.com{}\" />",
                    other.code(),
                    guide_path(other, Guide::Deadlines)
                ));
            }
            // Ответ — из тех же записей, что сроки.
            let count = u64::try_from(terms.len()).expect("число");
            let count = fill(
                plural(
                    lang,
                    count,
                    Key::GuideTermsOne,
                    Key::GuideTermsFew,
                    Key::GuideTermsMany,
                ),
                &[&i18n::integer(
                    lang,
                    i64::try_from(terms.len()).expect("число"),
                )],
            );
            let start = Date::new(year, 1, 1).expect("день");
            let application = rules::on(all.turnover_application(), start)
                .expect("заявление")
                .due;
            let annual = rules::for_year(all.profit_tax(), year - 1)
                .expect("налог на прибыль")
                .due;
            let (health, due_day) = monthly_health(all, year).expect("медстраховка помесячно");
            need.push(escape(&fill(
                t(lang, Key::GuideDeadlinesAnswer),
                &[
                    &year.to_string(),
                    &count,
                    &turnover_days(lang, all, start).expect("срок квартала"),
                    &year.to_string(),
                    &i18n::deadline_day(lang, application.month, application.day),
                    &(year - 1).to_string(),
                    &i18n::deadline_day(lang, annual.month, annual.day),
                    &health.starts.year().to_string(),
                    &i18n::month_day(lang, due_day),
                    // День с безопасной стороны — то же число самого января.
                    &i18n::date(
                        lang,
                        Date::new(health.starts.year(), 1, due_day).expect("день"),
                    ),
                ],
            )));
            // Строка таблицы — у каждого срока, по порядку дней ядра (у первого
            // взноса медстраховки — по прочтению, `deadlines::safe`), а
            // месяцы — заголовками групп.
            let answer = format!(
                "<a href=\"{}\">{}</a>",
                guide_path(lang, Guide::Health),
                text(Key::GuideHealthAnswerThere)
            );
            let mut after = 0;
            let mut months = Vec::new();
            for deadline in &terms {
                if !months.contains(&deadline.day.month()) {
                    months.push(deadline.day.month());
                }
                let head = format!(
                    "<th scope=\"row\">{}",
                    escape(&i18n::date(lang, deadline.day))
                );
                let what = format!(
                    "<td data-label=\"{}\">{}</td>",
                    text(Key::GuideColumnWhat),
                    deadline_what(lang, deadline.kind, true)
                );
                let Some(at) = html[after..].find(&what) else {
                    wrong.push(format!("{lang:?}: нет строки {what} после прежней"));
                    continue;
                };
                let start = html[..after + at].rfind("<tr>").unwrap_or(0);
                let row = piece(&html[start..], "<tr>", "</tr>").unwrap_or_default();
                after += at + what.len();
                // У взноса медстраховки «что» — ссылкой на её руководство, у
                // остальных — без ссылки.
                let health = matches!(
                    deadline.kind,
                    deadlines::Kind::HealthMonth { .. } | deadlines::Kind::HealthYear(_)
                );
                if health
                    != row.contains(&format!("<a href=\"{}\">", guide_path(lang, Guide::Health)))
                {
                    wrong.push(format!(
                        "{lang:?}: у срока {:?} ссылка на руководство медстраховки не та",
                        deadline.kind
                    ));
                }
                let mut cells = vec![
                    head,
                    format!(
                        "<td data-label=\"{}\">{}</td>",
                        text(Key::GuideColumnWho),
                        deadline_who(lang, all, deadline.kind)
                    ),
                ];
                if let Some(note) = row_note(lang, deadline, &answer, false) {
                    cells.push(note);
                }
                let sources = deadlines::sources(deadline.kind);
                if sources.is_empty() {
                    wrong.push(format!(
                        "{lang:?}: у срока {:?} нет записи правил",
                        deadline.kind
                    ));
                }
                // Источник — ссылки на акты записи, через «; » день сверки
                // и за ним её письма ՊԵԿ (задача 138).
                for source in sources {
                    let links =
                        std::iter::once(law_link(&source.url, &source.law, &source.article))
                            .chain(
                                source
                                    .also
                                    .iter()
                                    .map(|also| law_link(&also.url, &also.law, &also.article)),
                            )
                            .collect::<Vec<_>>()
                            .join(", ");
                    let letters: String = source
                        .letters
                        .iter()
                        .map(|letter| format!("; {}", letter_text(lang, letter)))
                        .collect();
                    cells.push(format!(
                        "{links}; {}{letters}",
                        escape(&fill(
                            t(lang, Key::TaxPageChecked),
                            &[&i18n::date(lang, source.checked)]
                        ))
                    ));
                }
                for cell in cells {
                    if !row.contains(&cell) {
                        wrong.push(format!("{lang:?}: в строке {what} нет {cell}"));
                    }
                }
                if deadline_who(lang, all, deadline.kind).is_empty() {
                    wrong.push(format!(
                        "{lang:?}: у срока {:?} не сказано, кого касается",
                        deadline.kind
                    ));
                }
            }
            if html.matches("<tr class=\"month\">").count() != months.len() {
                wrong.push(format!("{lang:?}: месяцев-заголовков не {}", months.len()));
            }
            for month in months {
                need.push(format!(
                    "<tr class=\"month\"><th scope=\"rowgroup\" colspan=\"4\">{}</th></tr>",
                    escape(&capitalized(&i18n::month_heading(lang, year, month, year)))
                ));
            }
            // Взнос за декабрь — в январе следующего года, из тех же правил.
            let december = deadlines::general(
                Date::new(year + 1, 1, 1).expect("день"),
                Date::new(year + 1, 1, 31).expect("день"),
            )
            .into_iter()
            .find(|deadline| deadline.kind == deadlines::Kind::HealthMonth { year, month: 12 })
            .expect("взнос за декабрь");
            need.push(escape(&fill(
                t(lang, Key::GuideDeadlinesDecember),
                &[&year.to_string(), &i18n::date(lang, december.day)],
            )));
            need.push(escape(&fill(
                t(lang, Key::GuideHealthReading),
                &[
                    &i18n::month_day(lang, due_day),
                    &i18n::date(
                        lang,
                        Date::new(health.starts.year(), 2, due_day).expect("день"),
                    ),
                    &i18n::date(
                        lang,
                        Date::new(health.starts.year(), 1, due_day).expect("день"),
                    ),
                    &i18n::month_day(lang, due_day),
                ],
            )));
            let shifts: Vec<&rules::Source> = terms
                .iter()
                .filter(|deadline| deadlines::safe(deadline.kind).is_none())
                .flat_map(|deadline| deadlines::moved_sources(deadline.by_law))
                .collect();
            if shifts.is_empty() {
                wrong.push(format!(
                    "{lang:?}: ни один срок года не перенесён — перенос ничего не проверил"
                ));
            }
            for source in shifts {
                need.push(law_link(&source.url, &source.law, &source.article));
            }
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            if html.contains(", https://") || html.contains("{}") || html.contains("<form") {
                wrong.push(format!(
                    "{lang:?}: адрес в тексте ссылки, незаполненный шаблон или форма"
                ));
            }
        }
        assert!(
            guide_page(
                Lang::Ru,
                Guide::Deadlines,
                "a.css",
                "b.js",
                "/app/",
                None,
                &MEDIA_SAMPLE,
                &marks_sample()
            )
            .is_none(),
            "без сверки — страница"
        );
        assert!(
            !footer(Lang::Ru, "/app/", None, &marks_sample()).contains("/deadlines/"),
            "без сверки — ссылка в подвале"
        );
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Ответ руководства сроков (задача 128) — числами, написанными рукой по
    /// файлу правил версии 2026.12, а не теми же вызовами, что у страницы:
    /// 2027 год, 18 сроков в общем календаре (четыре квартала, заявление,
    /// годовые платежи, декларация и одиннадцать взносов медстраховки — за
    /// декабрь платят в 2028-м), квартал — 20 января, апреля, июля и октября
    /// (НК 261(1), 262(1)), заявление — 20 февраля (254(1)(1)), годовые
    /// платежи за 2026 год — 20 апреля (136(4)), медстраховка с 2027 года —
    /// каждый месяц до 20-го числа, а первый взнос — до 20.01.2027 (ՀՕ-459-Ն,
    /// ст. 14, ч. 4 и ст. 46, ч. 12; решение человека 2026-12-28). Дни — по
    /// закону: 20.02.2027 — суббота, но в ответе перенос не назван. У взноса
    /// в столбце «Кто» — ИП с доходом за 2026 год.
    #[test]
    fn the_deadlines_answer_names_the_year_by_hand() {
        let russian = guide_sample(Lang::Ru, Guide::Deadlines);
        for piece in [
            "<p class=\"answer\">В 2027 году у ИП на налоге с оборота 18 сроков",
            "не позднее 20 января, 20 апреля, 20 июля и 20 октября",
            "на 2027 год не позднее 20 февраля",
            "за 2026 год не позднее 20 апреля",
            "с 2027 года",
            "ИП платит каждый месяц, до 20-го числа, а первый\u{a0}— до 20.01.2027, чтобы не опоздать при любом прочтении закона.",
            "<title>Сроки отчётности и платежей ИП в Армении на 2027 год</title>",
            // 20.02.2027 — суббота: срок — в понедельник, 22.02.2027.
            "<th scope=\"row\">22.02.2027<br />",
            "<tr class=\"month\"><th scope=\"rowgroup\" colspan=\"4\">Февраль</th></tr>",
            "Перенесено с 20.02.2027",
            // Взнос за декабрь 2027 года — 20.01.2028, четверг.
            "20.01.2028",
            "ИП, декларировавший доход за 2026 год,\u{a0}— гражданин Армении, иностранец с видом на жительство, ищущий убежища или беженец; \
             за граждан-резидентов от 65 лет, а также с инвалидностью и ещё нескольких групп платит государство",
        ] {
            assert!(
                russian.contains(piece),
                "нет «{piece}» в руководстве сроков"
            );
        }
        let english = guide_sample(Lang::En, Guide::Deadlines);
        for piece in [
            "18 deadlines",
            "January 20, April 20, July 20 and October 20",
            "February 20",
            "<html lang=\"en\">",
        ] {
            assert!(
                english.contains(piece),
                "нет «{piece}» в английском руководстве сроков"
            );
        }
        let armenian = guide_sample(Lang::Am, Guide::Deadlines);
        let answer = piece(&armenian, "<p class=\"answer\">", "</p>").expect("ответ");
        assert!(answer.contains("18 ժամկետ"), "{answer}");
        assert!(
            !answer.contains(". "),
            "латинская точка в армянском ответе: {answer}"
        );
    }

    /// Руководство медстраховки (задача 128) — на своём языке, по адресу без
    /// года, и всё на нём — из ядра: ответ — с какого дня, сколько в месяц
    /// и за год, до какого числа, с какого возраста платит государство
    /// и первый взнос года — днём с безопасной стороны и днём по прочтению,
    /// без переноса; оглавление по якорям разделов (кто
    /// платит, сколько и когда, чем год отличается от прошлого, приостановка);
    /// взносы года по месяцам — те же, что у общего календаря;
    /// прошлый год — годовая ставка с порогом своей записи; у каждого раздела
    /// с числами — источник его записи. Ведёт на все сроки года.
    #[test]
    fn the_health_guide_takes_every_number_from_the_core() {
        let all = rules::armenia();
        let day = checked().expect("правила сверены");
        let year = guide_year(day).expect("год");
        let (rule, due_day) = monthly_health(all, year).expect("медстраховка помесячно");
        let earlier = rules::for_year(all.health_insurance(), rule.starts.year() - 1)
            .expect("год годовой ставки");
        let rules::HealthBy::Year { income_over, due } = earlier.by else {
            panic!("до помесячного взноса — годовая ставка");
        };
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Health);
            let text = |key: Key| escape(t(lang, key));
            let money = |drams: i64| i18n::money(lang, Money::new(drams, Currency::Amd));
            let path = guide_path(lang, Guide::Health);
            let start = rule.starts.year().to_string();
            let title = escape(&fill(t(lang, Key::GuideHealthTitle), &[&start]));
            let months: Vec<deadlines::Deadline> =
                deadlines::general(Date::new(year, 1, 1).expect("день"), Date::new(year + 1, 12, 31).expect("день"))
                    .into_iter()
                    .filter(|deadline| matches!(deadline.kind, deadlines::Kind::HealthMonth { year: of, .. } if of == year))
                    .collect();
            if months.len() != 12 {
                wrong.push(format!(
                    "{lang:?}: взносов года {} — не двенадцать",
                    months.len()
                ));
            }
            let first = months[0];
            let deadlines::Kind::HealthMonth { month, .. } = first.kind else {
                panic!("взнос месяца");
            };
            let safe = Date::new(year, month, due_day).expect("день");
            let income = (rule.starts.year() - 1).to_string();
            let answer = escape(&fill(
                t(lang, Key::GuideHealthAnswer),
                &[
                    &i18n::date(lang, rule.starts),
                    &income,
                    &money(rule.monthly),
                    &money(rule.monthly * 12),
                    &rule.state_pays_from_age.to_string(),
                    &i18n::date(lang, safe),
                    &i18n::date(lang, safe),
                    &i18n::date(lang, first.by_law),
                    &i18n::deadline_day(lang, safe.month(), safe.day()),
                    &i18n::month_day(lang, due_day),
                ],
            ));
            let reading = format!(
                "        <p class=\"note\">{}</p>\n",
                escape(&fill(
                    t(lang, Key::GuideHealthReading),
                    &[
                        &i18n::month_day(lang, due_day),
                        &i18n::date(lang, first.by_law),
                        &i18n::date(lang, safe),
                        &i18n::month_day(lang, due_day)
                    ]
                ))
            );
            let mut need = vec![
                format!("<html lang=\"{}\">", lang.code()),
                format!("<title>{title}</title>"),
                format!("<link rel=\"canonical\" href=\"https://kvartik.com{path}\" />"),
                "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://kvartik.com/health-insurance/\" />".to_owned(),
                // Доли у руководства нет — нет и слов о ней (задача 154).
                format!(
                    "<p>{}</p>",
                    escape(&fill(t(lang, Key::TaxPageLead), &[&i18n::date(lang, day)]))
                ),
                format!("<meta property=\"og:url\" content=\"https://kvartik.com{path}\" />"),
                // Над ответом — «Коротко», над оглавлением — «На этой странице»
                // (задача 173).
                format!(
                    "<h1>{title}</h1>\n{}        <p class=\"answer\">{answer}</p>\n{}{reading}        <nav class=\"contents\" aria-labelledby=\"on-page\">\n          <p class=\"on-page\" id=\"on-page\">{}</p>",
                    short_mark(lang),
                    byline(lang),
                    text(Key::GuideOnPage)
                ),
                text(Key::GuideHealthPayer),
                escape(&fill(t(lang, Key::GuideHealthNoIncome), &[&income, &start, &income])),
                format!("        </ul>\n        <p>{}</p>\n", text(Key::GuideHealthPayment)),
                escape(&fill(
                    t(lang, Key::GuideHealthState),
                    &[&rule.state_pays_from_age.to_string(), &rule.state_pays_from_age.to_string()],
                )),
                text(Key::GuideHealthStateOthers),
                text(Key::AnnualHealthEmployed),
                text(Key::AnnualHealthStateless),
                escape(&fill(
                    t(lang, Key::GuideHealthAmountText),
                    &[&money(rule.monthly), &money(rule.monthly * 12), &i18n::month_day(lang, due_day), &year.to_string()],
                )),
                escape(&fill(
                    t(lang, Key::GuideHealthBeforeText),
                    &[
                        &(rule.starts.year() - 1).to_string(),
                        &(rule.starts.year() - 2).to_string(),
                        &money(income_over),
                        &money(earlier.monthly * 12),
                        &i18n::date(lang, due),
                        &start,
                        &income,
                    ],
                )),
                escape(&fill(
                    t(lang, Key::GuideHealthStoppedText),
                    &[&i18n::date(lang, rule.starts), &i18n::date(lang, rule.starts), &(rule.starts.year() - 1).to_string()],
                )),
                escape(&fill(t(lang, Key::GuideHealthAfterYear), &[&(rule.starts.year() - 1).to_string(), &start])),
                escape(&fill(
                    t(lang, Key::GuideHealthNewIe),
                    &[&income, &(rule.starts.year() - 2).to_string(), &income, &start, &income],
                )),
                law_link(&rule.source.url, &rule.source.law, &rule.source.article),
                law_link(&earlier.source.url, &earlier.source.law, &earlier.source.article),
                format!(
                    "<a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a>",
                    guide_path(lang, Guide::Deadlines),
                    escape(&fill(t(lang, Key::GuideDeadlinesLink), &[&year.to_string()]))
                ),
            ];
            for (id, heading) in [
                ("who", text(Key::GuideHealthWho)),
                ("amount", text(Key::GuideHealthAmount)),
                (
                    "before",
                    escape(&fill(
                        t(lang, Key::GuideHealthBefore),
                        &[&start, &(rule.starts.year() - 1).to_string()],
                    )),
                ),
                ("stopped", text(Key::GuideHealthStopped)),
            ] {
                need.push(format!("<li><a href=\"#{id}\">{heading}</a></li>"));
                need.push(format!("<h2 id=\"{id}\">{heading}</h2>"));
            }
            for deadline in &months {
                let note = row_note(lang, deadline, &text(Key::GuideHealthAnswerHere), true);
                need.push(format!(
                    "<li><strong>{}</strong>\u{a0}— {}{}",
                    escape(&i18n::date(lang, deadline.day)),
                    escape(&deadlines::what(lang, deadline.kind)),
                    note.map(|note| format!(
                        "<br />\n          <span class=\"note\">{note}</span>"
                    ))
                    .unwrap_or_default()
                ));
            }
            for other in Lang::ALL {
                need.push(format!(
                    "<link rel=\"alternate\" hreflang=\"{}\" href=\"https://kvartik.com{}\" />",
                    other.code(),
                    guide_path(other, Guide::Health)
                ));
            }
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            // Ссылки на самого себя у взносов нет: страница и так о нём (в
            // подвале она есть — он у всех страниц один).
            let article = piece(&html, "<article", "</article>").unwrap_or_default();
            if article.contains(&format!("<a href=\"{path}\">")) {
                wrong.push(format!("{lang:?}: руководство ссылается само на себя"));
            }
            if html.contains("{}") || html.contains("<form") {
                wrong.push(format!("{lang:?}: незаполненный шаблон или форма"));
            }
        }
        assert!(
            guide_page(
                Lang::Ru,
                Guide::Health,
                "a.css",
                "b.js",
                "/app/",
                None,
                &MEDIA_SAMPLE,
                &marks_sample()
            )
            .is_none(),
            "без сверки — страница"
        );
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Ответ руководства медстраховки (задачи 128 и 185) — числами,
    /// написанными рукой по ՀՕ-459-Ն в редакции ՀՕ-500-Ն (arlis 235730,
    /// сверено 2026-12-28): с 01.01.2027 платит ИП, декларировавший доход за
    /// 2026 год (ст. 45, ч. 1, п. 6, «բ»), — 10 800 ֏ в месяц, 129 600 ֏ за
    /// год (ст. 13, ч. 1; ст. 46, ч. 10.1), порога нет, за резидента от 65 лет,
    /// с инвалидностью и ещё нескольких групп платит государство (ст. 11, ч. 2,
    /// п. 2–5 и 8–10; ст. 14, ч. 2). Первый взнос — до 20.01.2027
    /// (ст. 46, ч. 12) или до 20.02.2027 (ст. 14, ч. 4), и 22.02.2027 (20-е —
    /// суббота) сроком не назван — перенос уплаты ՊԵԿ не подтверждал. Совет —
    /// до 20 января и без пропуска в феврале (решение человека 2026-12-28).
    /// За 2026 год — 129 600 ֏ одной суммой до 20.07.2026 при
    /// обороте за 2025 год больше 2 400 000 ֏ (ст. 46, ч. 10, 12).
    /// По-английски число — порядковым: «by the 20th».
    #[test]
    fn the_health_answer_names_the_numbers_by_hand() {
        let mut wrong = Vec::new();
        let russian = guide_sample(Lang::Ru, Guide::Health);
        let answer = piece(&russian, "<p class=\"answer\">", "</p>").expect("ответ");
        for want in [
            "С 01.01.2027",
            "который декларировал доход за 2026 год, платит взнос всеобщего медстрахования каждый месяц: \
             10\u{a0}800\u{a0}֏, за год\u{a0}— 129\u{a0}600\u{a0}֏. Порога дохода нет.",
            "За граждан Армении\u{a0}— резидентов от 65 лет, а также с инвалидностью и ещё нескольких групп взнос платит государство.",
            "Первый взнос заплатите до 20.01.2027: закон можно прочесть и как «до 20.01.2027», и как «до 20.02.2027», \
             и заплативший до 20 января не опоздает при любом прочтении. Дальше платите каждый месяц до 20-го, без \
             пропуска в феврале.",
        ] {
            if !answer.contains(want) {
                wrong.push(format!("нет «{want}» в ответе: {answer}"));
            }
        }
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Health);
            let answer = piece(&html, "<p class=\"answer\">", "</p>").unwrap_or_default();
            if answer.contains("22.02.2027") || answer.contains("Feb 22") {
                wrong.push(format!(
                    "{lang:?}: перенесённый день сроком в ответе: {answer}"
                ));
            }
            if !answer.contains("20.01.2027") && !answer.contains("Jan 20, 2027") {
                wrong.push(format!("{lang:?}: нет дня с безопасной стороны: {answer}"));
            }
            // Конец ответа — слова человека 2026-12-28: важен день, а не
            // «в январе», и февраль не пропускают.
            let end = match lang {
                Lang::Ru => {
                    "и заплативший до 20 января не опоздает при любом прочтении. Дальше платите каждый месяц до 20-го, без \
                     пропуска в феврале."
                }
                Lang::En => {
                    "and paying by January 20 is in time under any reading. After that, pay every month by the 20th, February \
                     included."
                }
                Lang::Am => {
                    "և մինչև հունվարի 20-ը վճարողը ոչ մի ընթերցման դեպքում չի ուշանա։ Այնուհետև վճարեք ամեն ամիս՝ մինչև 20-ը, \
                     առանց փետրվարը բաց թողնելու։"
                }
            };
            if !answer.ends_with(&format!("{end}</p>")) {
                wrong.push(format!("{lang:?}: конец ответа — не «{end}»: {answer}"));
            }
        }
        // У руководства подачи (задача 156) взноса медстраховки нет.
        for guide in [Guide::Deadlines, Guide::Health] {
            let english = guide_sample(Lang::En, guide);
            if !english.contains("by the 20th of each month") {
                wrong.push(format!("{guide:?}: нет «by the 20th of each month»"));
            }
            if english.contains("by day ") {
                wrong.push(format!("{guide:?}: «by day» вместо порядкового числа"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        // Под ответом — почему два дня: по ст. 14, ч. 4 и по ст. 46, ч. 12
        // в новой редакции — и что ответ ՊԵԿ дан до поправок (задача 185).
        for want in [
            "если стал в январе\u{a0}— до 20.02.2027. Ст.\u{a0}46, ч.\u{a0}12 в новой редакции (ՀՕ-500-Ն) называет сам этот \
             месяц\u{a0}— до 20.01.2027 включительно",
            "ԿՊ//3-3/16168-2026 от 01.12.2026, дан до этих поправок",
        ] {
            assert!(russian.contains(want), "под ответом нет «{want}»");
        }
        // Без вида на жительство не подлежат — кроме ищущих убежища и беженцев
        // (ст. 11, ч. 1, п. 2).
        assert!(
            russian.contains("кроме ищущих убежища и беженцев"),
            "не сказано о беженцах"
        );
        assert!(
            russian.contains("Сроки здесь\u{a0}— прочтение Kvartik"),
            "не сказано, что срок за месяц — прочтение"
        );
        // Иностранец с видом на жительство после 65 лет платит сам (ст. 11,
        // ч. 1, п. 2: группа 2(2) — только граждане).
        assert!(
            russian.contains("и после 65 лет он платит сам"),
            "не сказано об иностранце 65+"
        );
        for want in [
            "2\u{a0}400\u{a0}000\u{a0}֏",
            "20.07.2026",
            "<title>Медстраховка ИП в Армении с 2027 года: сколько и когда платить</title>",
        ] {
            assert!(
                russian.contains(want),
                "нет «{want}» в руководстве медстраховки"
            );
        }
        let armenian = guide_sample(Lang::Am, Guide::Health);
        let answer = piece(&armenian, "<p class=\"answer\">", "</p>").expect("ответ");
        assert!(
            !answer.contains(". "),
            "латинская точка в армянском ответе: {answer}"
        );
        assert!(
            guide_sample(Lang::En, Guide::Health).contains("AMD\u{a0}10,800"),
            "сумма в английской записи"
        );
    }

    /// ИП без дохода за 2026 год и ИП, вставший на учёт в 2027-м, названы на
    /// странице медстраховки на трёх языках, слова — рукой: платят ли они,
    /// закон прямо не говорит (ՀՕ-459-Ն, ст. 45, ч. 1, п. 6 в редакции
    /// ՀՕ-500-Ն; решение человека 2026-12-28). Молчание страницы читалось бы
    /// как «не платят».
    #[test]
    fn the_health_guide_names_whom_the_law_is_silent_about() {
        let mut wrong = Vec::new();
        for (lang, want) in [
            (
                Lang::Ru,
                "Дохода за 2026 год не было или ИП встал на учёт в 2027 году\u{a0}— платит ли он, закон прямо не говорит: \
                 он называет только тех, кто декларировал доход за 2026 год (ст.\u{a0}45, ч.\u{a0}1, п.\u{a0}6). Сверьте \
                 с бухгалтером.",
            ),
            (
                Lang::En,
                "If there was no income for 2026, or the IE registered in 2027, the law doesn't say directly whether they \
                 pay: it names only those who declared income for 2026 (Art.\u{a0}45(1)(6)). Check with your accountant.",
            ),
            (
                Lang::Am,
                "Եթե 2026 թվականին եկամուտ չի եղել, կամ ԱՁ-ն հաշվառվել է 2027 թվականին, օրենքն ուղղակիորեն չի \
                 ասում՝ արդյոք նա պետք է վճարի. այն նշում է միայն նրանց, ովքեր 2026 թվականի համար եկամուտ են հայտարարագրել \
                 (հոդված\u{a0}45, մաս\u{a0}1, կետ\u{a0}6)։ Ճշտեք հաշվապահի հետ։",
            ),
        ] {
            let html = guide_sample(lang, Guide::Health);
            let who = piece(&html, "<h2 id=\"who\">", "<h2 id=\"amount\">").unwrap_or_default();
            if !who.contains(&format!("<p>{}</p>", escape(want))) {
                wrong.push(format!("{lang:?}: в «Кто платит» нет {want}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// За кого ещё из ИП платит государство (KV-191, решение человека
    /// 2026-12-29) — абзацем «Кто платит» на трёх языках, слова рукой, сразу
    /// после абзаца о 65 годах: группы ст. 11, ч. 2, п. 3 и 8 — уже сейчас
    /// (ст. 45, ч. 1, п. 2), п. 6 и 7 — с 2028 года (ст. 45, ч. 1, п. 7), более
    /// выгодные условия — ст. 11, ч. 3, возврат — ст. 46, ч. 16, а пока статус не
    /// записан, платить в срок: родителя записывают по его заявлению — ст. 12,
    /// ч. 1, п. 2, и ч. 4 (KV-195; arlis 235730, сверено 2026-12-30). И в ответе сверху, и в столбце «Кого касается»
    /// таблицы сроков — не одни только 65 лет.
    #[test]
    fn the_health_guide_names_the_other_groups_the_state_pays_for() {
        let mut wrong = Vec::new();
        for (lang, want, answer, who) in [
            (
                Lang::Ru,
                "Государство платит и за ИП\u{a0}— гражданина-резидента из других групп ст.\u{a0}11, ч.\u{a0}2 (п.\u{a0}3–10): например, за человека с инвалидностью (п.\u{a0}3) или за одного из родителей ребёнка с инвалидностью (п.\u{a0}8), а с 2028 \
                 года\u{a0}— и за мать ребёнка до двух лет и одного из родителей трёх и более несовершеннолетних детей \
                 (п.\u{a0}6 и\u{a0}7; ст.\u{a0}45, ч.\u{a0}1, п.\u{a0}7). Кто и ИП, и в одной из этих групп, для того действуют более выгодные условия (ст.\u{a0}11, ч.\u{a0}3). Уже уплаченное возвращают по заявлению в Фонд \
                 (ст.\u{a0}46, ч.\u{a0}16). Записан ли ваш статус, уточните в Фонде. Пока статус не записан, платите в срок; \
                 родителя записывают по его заявлению в Фонд (ст.\u{a0}12, ч.\u{a0}1, п.\u{a0}2, и ч.\u{a0}4).",
                "За граждан Армении\u{a0}— резидентов от 65 лет, а также с инвалидностью и ещё нескольких групп взнос платит \
                 государство.",
                "за граждан-резидентов от 65 лет, а также с инвалидностью и ещё нескольких групп платит государство",
            ),
            (
                Lang::En,
                "The state also pays for an IE who is an Armenian citizen and resident and belongs to another group of Art.\u{a0}11(2), items\u{a0}3–10: for example, a person with a disability (item\u{a0}3) or one parent of a child with a disability \
                 (item\u{a0}8), and from 2028 also a mother of a child under two and one parent of three or more minor \
                 children (items\u{a0}6 and\u{a0}7; Art.\u{a0}45(1)(7)). Whoever is both an IE and in one of these groups gets the more favorable terms (Art.\u{a0}11(3)). Money already paid is returned on an application to the Fund \
                 (Art.\u{a0}46(16)). Check with the Fund whether your status is on record. Until the status is on record, pay on \
                 time; a parent is registered on their own application to the Fund (Art.\u{a0}12(1)(2); 12(4)).",
                "For Armenian citizens who are residents and are 65 or over, have a disability or belong to one of several other groups, the state pays.",
                "for citizens who are residents and are 65 or over, have a disability or belong to one of several other groups, the state pays",
            ),
            (
                Lang::Am,
                "Պետությունը վճարում է նաև 11-րդ հոդվածի 2-րդ մասի այլ խմբերում (կետեր\u{a0}3–10) ընդգրկված ՀՀ քաղաքացի ռեզիդենտ ԱՁ-ի փոխարեն, \
                 օրինակ՝ հաշմանդամություն ունեցող անձի (կետ\u{a0}3) կամ հաշմանդամություն ունեցող երեխայի ծնողներից մեկի \
                 (կետ\u{a0}8), իսկ 2028 թվականից՝ նաև մինչև երկու տարեկան երեխա խնամող մոր և երեք կամ ավելի անչափահաս \
                 երեխա խնամող ծնողներից մեկի (կետեր\u{a0}6 և\u{a0}7, հոդված\u{a0}45, մաս\u{a0}1, կետ\u{a0}7)։ Եթե անձը և՛ ԱՁ է, և՛ այս խմբերից մեկում է, նրա համար գործում են առավել բարենպաստ պայմանները (հոդված\u{a0}11, \
                 մաս\u{a0}3)։ Արդեն վճարված գումարը վերադարձվում է Հիմնադրամին ներկայացված դիմումով (հոդված\u{a0}46, \
                 մաս\u{a0}16)։ Ճշտեք Հիմնադրամում՝ արդյոք ձեր կարգավիճակը գրանցված է։ Քանի դեռ կարգավիճակը գրանցված չէ, \
                 վճարեք ժամկետում. ծնողին գրանցում են Հիմնադրամին նրա ներկայացրած դիմումի հիման վրա (հոդված\u{a0}12, մաս\u{a0}1, \
                 կետ\u{a0}2, և մաս\u{a0}4)։",
                "65 և ավելի տարեկան, ինչպես նաև հաշմանդամություն ունեցող և մի քանի այլ խմբերի ՀՀ քաղաքացի ռեզիդենտների փոխարեն \
                 ապահովագրավճարը վճարում է պետությունը։",
                "65 և ավելի տարեկան, ինչպես նաև հաշմանդամություն ունեցող և մի քանի այլ խմբերի ՀՀ քաղաքացի ռեզիդենտների փոխարեն \
                 վճարում է պետությունը",
            ),
        ] {
            let html = guide_sample(lang, Guide::Health);
            let section = piece(&html, "<h2 id=\"who\">", "<h2 id=\"amount\">").unwrap_or_default();
            let elderly = escape(&fill(t(lang, Key::GuideHealthState), &["65", "65"]));
            if !section.contains(&format!(
                "<p>{elderly}</p>\n        <p>{}</p>\n",
                escape(want)
            )) {
                wrong.push(format!(
                    "{lang:?}: после абзаца о 65 годах нет {want}: {section}"
                ));
            }
            let short = piece(&html, "<p class=\"answer\">", "</p>").unwrap_or_default();
            if !short.contains(&escape(answer)) {
                wrong.push(format!("{lang:?}: в ответе нет «{answer}»: {short}"));
            }
            let table = guide_sample(lang, Guide::Deadlines);
            // Одиннадцать взносов 2027 года: за декабрь платят в 2028-м.
            let rows = table.matches(&format!("{}</td>", escape(who))).count();
            if rows != 11 {
                wrong.push(format!(
                    "{lang:?}: «{who}» в таблице сроков — {rows} раз, а не 11"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Слова страницы медстраховки о дне уплаты и о 12 месяцах страховки —
    /// рукой, на трёх языках (решения человека 2026-12-29): платить хотя бы за
    /// рабочий день до срока (ст. 15, ч. 7), а 12 месяцев у ИП — со ссылкой на
    /// ст. 46, ч. 12 (начало) и ч. 20.2 («12-ամսյա ժամանակահատված»), а не на
    /// ст. 12, ч. 6, п. 3: та считает конец от периода уплаты (arlis 235730,
    /// сверено 2026-12-29).
    #[test]
    fn the_health_guide_names_the_working_day_and_the_twelve_months() {
        let mut wrong = Vec::new();
        for (lang, wants, old) in [
            (
                Lang::Ru,
                [
                    "<p>Платите хотя бы за рабочий день до срока: взнос считается уплаченным в день, когда деньги поступили в \
                     бюджет (ст.\u{a0}15, ч.\u{a0}7). Если есть долг",
                    "застрахован 12\u{a0}месяцев с 1-го числа месяца после уплаты (ст.\u{a0}46, ч.\u{a0}12 и\u{a0}20.2), но",
                ],
                "ст.\u{a0}12, ч.\u{a0}6",
            ),
            (
                Lang::En,
                [
                    "<p>Pay at least one working day before the deadline: the premium counts as paid on the day the money \
                     reaches the budget (Art.\u{a0}15(7)). If there is a debt",
                    "is insured for 12\u{a0}months from the 1st of the month after paying (Art.\u{a0}46(12) and\u{a0}(20.2)), but",
                ],
                "12(6)",
            ),
            (
                Lang::Am,
                [
                    "<p>Վճարեք ժամկետից առնվազն մեկ աշխատանքային օր առաջ. ապահովագրավճարը վճարված է համարվում այն օրը, երբ \
                     գումարը մուտքագրվել է բյուջե (հոդված\u{a0}15, մաս\u{a0}7)։ Եթե կա",
                    "ապահովագրված է 12\u{a0}ամիս՝ վճարմանը հաջորդող ամսվա 1-ից (հոդված\u{a0}46, մասեր\u{a0}12 և\u{a0}20.2), բայց",
                ],
                "հոդված\u{a0}12, մաս\u{a0}6",
            ),
        ] {
            let html = guide_sample(lang, Guide::Health);
            for want in wants {
                if !html.contains(want) {
                    wrong.push(format!("{lang:?}: нет «{want}»"));
                }
            }
            for text in [html.as_str(), t(lang, Key::AnnualHealthAfterYear)] {
                if text.contains(old) {
                    wrong.push(format!("{lang:?}: 12 месяцев — со ссылкой на {old}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Закон ՀՕ-500-Ն принят 09.12.2026 и опубликован 24.12.2026 (arlis
    /// 235602): страниц с разделом о законопроекте, его якорем и словами
    /// «окончательно не принят» нет нигде — ни у руководств, ни у страницы
    /// о налоге, ни у лендинга (задача 185).
    #[test]
    fn no_page_calls_the_health_law_a_bill() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let mut pages = vec![("лендинг", sample(lang)), ("о налоге", tax_sample(lang))];
            pages.extend(Guide::ALL.map(|guide| ("руководство", guide_sample(lang, guide))));
            for (page, html) in pages {
                for old in [
                    "id=\"bill\"",
                    "#bill",
                    "Կ-50-30.10.2026",
                    "окончательно он не принят",
                    "Закон могут изменить",
                    "hasn't been finally adopted",
                    "The law may change",
                    "վերջնականապես այն ընդունված չէ",
                    "Օրենքը կարող է փոխվել",
                ] {
                    if html.contains(&escape(old)) || html.contains(old) {
                        wrong.push(format!("{lang:?}, {page}: «{old}»"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Январская строка взносов (правка человека 2026-11-26) — в согласии
    /// с ответом медстраховки, рукой по файлу правил версии 2026.12: день по
    /// прочтению Kvartik — 20.02.2027, без переноса на 22.02.2027, а под ним
    /// «заплатите до 20.01.2027…» и куда смотреть — ответ
    /// сверху; в таблице сроков — ссылкой на ответ руководства медстраховки,
    /// и строка встаёт раньше заявления, перенесённого с субботы 20.02.2027
    /// на 22.02.2027. Под ней (решения человека 2026-11-26 и 2026-12-28) — что
    /// заплатившему в январе февральский платёж пропускать нельзя
    /// и что заплатившему годовую ставку за 2026 год — уточнить у бухгалтера;
    /// под словами о переносе — оба дня этого взноса и что переноса у него
    /// нет. Остальные месяцы — как были: взнос за февраль — 22.03.2027,
    /// перенесён с субботы 20.03.2027.
    #[test]
    fn the_first_premium_row_agrees_with_the_answer() {
        let mut wrong = Vec::new();
        let russian = guide_sample(Lang::Ru, Guide::Health);
        let more = "<br />Если вы уже заплатили в январе, февральский платёж не пропускайте: по одному из прочтений закона до \
                    20.02.2027 платят уже за февраль<br />Если вы заплатили годовую ставку за 2026 год, исключения для вас \
                    закон не называет (ст.\u{a0}45, ч.\u{a0}1, п.\u{a0}6): уточните у бухгалтера, нужен ли вам взнос за \
                    январь</span>";
        let no_shift = "<p>У первого взноса медстраховки 2027 года две даты: закон ՀՕ-459-Ն можно прочесть как «до 20 января» \
                        (ст.\u{a0}46, ч.\u{a0}12) и как «до 20 февраля» (ст.\u{a0}14, ч.\u{a0}4). Здесь стоит более \
                        поздняя, без переноса с нерабочего дня, а заплатить лучше до более ранней. Ответ ՊԵԿ на запрос автора программы, \
                        ԿՊ//3-3/16168-2026 от 01.12.2026, дан до поправок к закону.</p>";
        for want in [
            "<li><strong>20.02.2027</strong>\u{a0}— ",
            &format!(
                "<span class=\"note\">Заплатите до 20.01.2027, чтобы не опоздать при любом прочтении закона,\u{a0}— см. ответ сверху{more}</li>"
            ),
            no_shift,
            "<li><strong>22.03.2027</strong>\u{a0}— ",
            "Перенесено с 20.03.2027\u{a0}— нерабочего дня; заплатить надёжнее до него",
        ] {
            if !russian.contains(want) {
                wrong.push(format!("нет «{want}» в руководстве медстраховки"));
            }
        }
        for (lang, shifted, note) in [
            (
                Lang::Ru,
                "22.02.2027",
                "Заплатите до 20.01.2027, чтобы не опоздать при любом прочтении закона,\u{a0}— см. ответ сверху",
            ),
            (
                Lang::En,
                "Feb 22, 2027",
                "Pay by Jan 20, 2027 to be in time under any reading of the law\u{a0}— see the answer at the top",
            ),
            (
                Lang::Am,
                "22.02.2027",
                "Վճարեք մինչև 20.01.2027, որպեսզի օրենքի ցանկացած ընթերցման դեպքում չուշանաք. մանրամասները՝ վերևի պատասխանում",
            ),
        ] {
            let html = guide_sample(lang, Guide::Health);
            if html.contains(shifted) {
                wrong.push(format!(
                    "{lang:?}: в руководстве медстраховки — перенесённый день январского взноса"
                ));
            }
            if !html.contains(&escape(note)) {
                wrong.push(format!("{lang:?}: нет «{note}»"));
            }
        }
        let table = guide_sample(Lang::Ru, Guide::Deadlines);
        let first = "<th scope=\"row\">20.02.2027<br />\n                <span class=\"note\">Заплатите до 20.01.2027, чтобы не опоздать при любом прочтении закона,\u{a0}— \
                     см. <a href=\"/ru/health-insurance/\">ответ сверху на странице о медстраховке</a></span></th>";
        // Остальные строки — в списке страницы медстраховки, во всю ширину,
        // а не в узком столбце дня таблицы сроков.
        if table.contains("февральский платёж не пропускайте") {
            wrong.push("в узком столбце таблицы сроков — все строки под взносом".to_owned());
        }
        let application = "<th scope=\"row\">22.02.2027<br />";
        if !table.contains(no_shift) {
            wrong.push(
                "под таблицей сроков нет строки о том, что у взноса за январь переноса нет"
                    .to_owned(),
            );
        }
        match (table.find(first), table.find(application)) {
            (Some(first), Some(application)) if first < application => {}
            other => wrong.push(format!(
                "январский взнос и заявление в таблице сроков: {other:?}"
            )),
        }
        // Перенос с 20.02.2027 — только у заявления.
        if table.matches("Перенесено с 20.02.2027").count() != 1 {
            wrong.push("перенос с 20.02.2027 в таблице сроков — не у одного заявления".to_owned());
        }
        for (lang, note) in [
            (
                Lang::En,
                "Pay by Jan 20, 2027 to be in time under any reading of the law\u{a0}— see <a href=\"/en/health-insurance/\">the answer at the top of the health insurance page</a>",
            ),
            (
                Lang::Am,
                "Վճարեք մինչև 20.01.2027, որպեսզի օրենքի ցանկացած ընթերցման դեպքում չուշանաք. մանրամասները՝ <a href=\"/health-insurance/\">առողջության ապահովագրավճարի էջի վերևի պատասխանում</a>",
            ),
        ] {
            if !guide_sample(lang, Guide::Deadlines).contains(note) {
                wrong.push(format!("{lang:?}: в таблице сроков нет «{note}»"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Описание руководств для поисковиков (задача 128) — как у страницы
    /// о налоге: один блок JSON-LD, разбирается как JSON, `WebPage` со своим
    /// адресом, заголовком и описанием страницы, языком и днём сверки правил,
    /// издатель — тот же продавец; хлебные крошки — со страницы своего языка
    /// на руководство его именем ссылки.
    #[test]
    fn guides_describe_themselves_for_search_engines() {
        let day = checked().expect("правила сверены");
        let date = format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day());
        let mut wrong = Vec::new();
        for guide in Guide::ALL {
            for lang in Lang::ALL {
                let html = guide_sample(lang, guide);
                let name = guide_name(lang, guide, Some(day)).expect("имя");
                if html
                    .matches("<script type=\"application/ld+json\">")
                    .count()
                    != 1
                {
                    wrong.push(format!("{guide:?} {lang:?}: блоков JSON-LD не один"));
                    continue;
                }
                let json = json_ld(&html).unwrap_or_default();
                if json.contains('<') || json.contains('>') || json.contains('&') {
                    wrong.push(format!("{guide:?} {lang:?}: <, > или & в блоке как есть"));
                }
                let data: serde_json::Value = match serde_json::from_str(&json) {
                    Ok(data) => data,
                    Err(error) => {
                        wrong.push(format!("{guide:?} {lang:?}: не JSON — {error}"));
                        continue;
                    }
                };
                let site =
                    |path: &str| serde_json::Value::from(format!("https://kvartik.com{path}"));
                let (page, crumbs, seller) =
                    (&data["@graph"][0], &data["@graph"][1], &data["@graph"][2]);
                let items = &crumbs["itemListElement"];
                let path = guide_path(lang, guide);
                for (ok, what) in [
                    (
                        page["@type"] == "WebPage" && page["url"] == site(&path),
                        "страница со своим адресом",
                    ),
                    (
                        page["name"] == name.title.as_str(),
                        "заголовок — как у страницы",
                    ),
                    (
                        page["description"] == name.description.as_str(),
                        "описание — как у страницы",
                    ),
                    (page["inLanguage"] == lang.code(), "язык страницы"),
                    (
                        page["dateModified"] == date.as_str(),
                        "день изменения — день сверки правил",
                    ),
                    (
                        seller["@id"] == "https://kvartik.com/#seller"
                            && page["publisher"]["@id"] == seller["@id"],
                        "издатель — продавец",
                    ),
                    (
                        crumbs["@type"] == "BreadcrumbList"
                            && items.as_array().map(Vec::len) == Some(2),
                        "хлебные крошки",
                    ),
                    (
                        items[0]["item"] == site(url(lang))
                            && items[0]["name"] == t(lang, Key::AppName),
                        "первая — страница языка",
                    ),
                    (
                        items[1]["item"] == site(&path) && items[1]["name"] == name.link.as_str(),
                        "вторая — руководство",
                    ),
                    (
                        html.contains(&format!(
                            "<meta name=\"description\" content=\"{}\" />",
                            escape(&name.description)
                        )),
                        "описание",
                    ),
                ] {
                    if !ok {
                        wrong.push(format!("{guide:?} {lang:?}: {what}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Числа страницы — из ядра, а не написаны ею: срок пробного ключа,
    /// день последней сверки правил и цена ключа — у лендинга и у страницы
    /// «Купить» одна, и лендинг ведёт к ней.
    #[test]
    fn numbers_come_from_the_core() {
        let html = sample(Lang::Ru);
        assert!(
            html.contains(&format!("пробный ключ на {TRIAL_KEY_DAYS}\u{A0}дней")),
            "нет срока пробного ключа"
        );
        assert!(
            html.contains(&format!("Первые {FREE_DOCUMENTS}\u{A0}документа")),
            "нет документов без ключа"
        );
        let day = checked().expect("правила сверены");
        assert!(
            html.contains(&escape(&i18n::date(Lang::Ru, day))),
            "нет дня сверки правил"
        );
        assert!(
            !page(
                Lang::Ru,
                "a.css",
                "b.js",
                "/app/",
                &CALC,
                &MEDIA_SAMPLE,
                None,
                &marks_sample()
            )
            .contains("сверены с законом")
        );
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let price = format!(
                "<p class=\"price\">{}</p>",
                escape(&i18n::money(lang, PRICE))
            );
            if !sample(lang).contains(&price) || !buy_sample(lang).contains(&price) {
                wrong.push(format!("{lang:?}: нет цены {price}"));
            }
            if !sample(lang).contains(&format!("<a class=\"button\" href=\"{}\">", buy_path(lang)))
            {
                wrong.push(format!("{lang:?}: карточка цены не ведёт на «Купить»"));
            }
        }
        assert!(
            sample(Lang::Ru).contains("24\u{A0}000\u{A0}֏"),
            "цена в рублёвой записи"
        );
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Карточки ключей лендинга (задача 127): «Стандарт» и «Pro» рядом, одной
    /// обёрткой `plans`, у каждой — своя цена ядра, свой якорь и те же слова,
    /// что у её карточки на «Купить»; кнопка ведёт на «Купить» своего языка,
    /// а у «Pro» — прямо к его карточке там. Цены описания для поисковиков —
    /// те же, что видны на карточках: Google требует, чтобы цена разметки
    /// была на самой странице.
    #[test]
    fn the_landing_shows_both_keys_with_the_core_prices() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let buy = buy_sample(lang);
            let Some(plans) = piece(&html, "<div class=\"plans\">", "\n      </div>\n") else {
                wrong.push(format!("{lang:?}: нет обёртки карточек ключей"));
                continue;
            };
            // Над карточками (задача 173) — «Цены» с якорем меню `#price`
            // и срок ключа словами о данных без ключа; третья — пробный месяц
            // с числами ядра и письмом пробного ключа.
            let free = format!(
                "<p class=\"price\">{}</p>",
                escape(&fill(
                    t(lang, Key::PlanFreePrice),
                    &[
                        &i18n::money(lang, Money::new(0, Currency::Amd)),
                        &days(lang, TRIAL_KEY_DAYS)
                    ]
                ))
            );
            for need in [
                format!(
                    "<h2 id=\"price\">{}</h2>",
                    escape(t(lang, Key::LandingMenuPrice))
                ),
                format!(
                    "<p class=\"lead\">{}</p>",
                    escape(&fill(
                        t(lang, Key::LandingPriceLead),
                        &[t(lang, Key::LandingFaqKeyEndsText)]
                    ))
                ),
                "<section class=\"card free-plan\" aria-labelledby=\"price-free\" data-tilt>"
                    .to_owned(),
                free,
                format!(
                    "<span>{}</span>",
                    escape(&fill(t(lang, Key::PlanFreeDocs), &[&free_documents(lang)]))
                ),
                format!(
                    "<a class=\"button\" href=\"{}\"><span class=\"label\">{}</span></a>",
                    escape(&trial_mail(lang)),
                    escape(t(lang, Key::LandingFreeWrite))
                ),
            ] {
                if !plans.contains(&need) {
                    wrong.push(format!("{lang:?}: в «Ценах» нет {need}"));
                }
            }
            if plans.matches("<section class=\"card plan\"").count() != 2
                || html.matches("class=\"card plan\"").count() != 2
            {
                wrong.push(format!("{lang:?}: карточек ключей не две"));
            }
            for (tariff, id, href) in [
                (
                    Tariff::Standard,
                    "price-standard",
                    buy_path(lang).to_owned(),
                ),
                (
                    Tariff::Pro,
                    "price-pro",
                    format!("{}#{}", buy_path(lang), Tariff::Pro.buy_id()),
                ),
            ] {
                let head =
                    format!("<section class=\"card plan\" aria-labelledby=\"{id}\" data-tilt>");
                let Some(card) = piece(plans, &head, "</section>") else {
                    wrong.push(format!("{lang:?}: нет карточки {id}"));
                    continue;
                };
                let price = format!(
                    "<p class=\"price\">{}</p>",
                    escape(&i18n::money(lang, tariff.price()))
                );
                let about = format!("<p>{}</p>", escape(&tariff.about(lang)));
                let title = format!(
                    "<h2 id=\"{id}\">{}</h2>",
                    escape(&fill(t(lang, Key::BuyPlan), &[tariff.name(lang)]))
                );
                let button = format!(
                    "<a class=\"button\" href=\"{href}\"><span class=\"label\">{}</span></a>",
                    escape(t(lang, Key::BuyLink))
                );
                let audience = format!("<p class=\"tag\">{}</p>", escape(tariff.audience(lang)));
                let checks = checks(&tariff.checks(lang));
                for need in [&title, &price, &about, &button, &audience, &checks] {
                    if !card.contains(need.as_str()) {
                        wrong.push(format!("{lang:?} {id}: нет {need}"));
                    }
                }
                // Те же слова и цена — у карточки этого тарифа на «Купить».
                if !buy.contains(&about) || !buy.contains(&price) {
                    wrong.push(format!(
                        "{lang:?} {id}: слова или цена не те, что на «Купить»"
                    ));
                }
            }
            if !buy.contains(&format!("<h2 id=\"{}\">", Tariff::Pro.buy_id())) {
                wrong.push(format!("{lang:?}: на «Купить» нет якоря карточки «Pro»"));
            }
            // Цены разметки — те же, что видны на карточках ключей, по
            // порядку; у пробного месяца цены в разметке нет.
            let keys = plans
                .split("<section class=\"card free-plan\"")
                .next()
                .unwrap_or(plans);
            let shown: Vec<String> = keys
                .match_indices("<p class=\"price\">")
                .filter_map(|(at, open)| {
                    let rest = &keys[at + open.len()..];
                    rest.find("</p>").map(|end| rest[..end].to_owned())
                })
                .collect();
            let data: serde_json::Value = json_ld(&html)
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default();
            let offered: Vec<String> = data["@graph"][0]["offers"]
                .as_array()
                .map(|offers| {
                    offers
                        .iter()
                        .filter_map(|offer| offer["price"].as_str()?.parse::<i64>().ok())
                        .map(|price| escape(&i18n::money(lang, Money::new(price, Currency::Amd))))
                        .collect()
                })
                .unwrap_or_default();
            if shown.len() != 2 || shown != offered {
                wrong.push(format!(
                    "{lang:?}: на карточках {shown:?}, а в разметке {offered:?}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Страница «Купить» (задача 35) — на своём языке, рядом со страницей
    /// языка: тарифы «Стандарт» и «Pro» (задача 103) с ценами и местами из
    /// ядра, шаги условий (п. 2) со словами согласия, письмом и ссылкой на
    /// условия своего языка, реквизиты перевода из ядра — банк и владелец
    /// счёта по-армянски, как их выдал банк, счёт, сумма каждого тарифа,
    /// ՀՎՀՀ продавца — и кому продаётся.
    #[test]
    fn the_buy_page_names_the_price_and_the_account() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = buy_sample(lang);
            let mut need = vec![
                format!("<html lang=\"{}\">", lang.code()),
                format!("<title>{}</title>", escape(t(lang, Key::BuyTitle))),
                format!("<h1>{}</h1>", escape(t(lang, Key::BuyTitle))),
                format!("<link rel=\"canonical\" href=\"https://kvartik.com{}\" />", buy_path(lang)),
                "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://kvartik.com/buy/\" />".to_owned(),
                format!("<a class=\"brand\" href=\"{}\">", url(lang)),
                format!("<p class=\"phrase\">{}</p>", escape(t(lang, Key::BuyAccept))),
                format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>"),
                format!("<a class=\"button secondary\" href=\"{}\">", Legal::Terms.path(lang)),
                format!("<span class=\"copy\" lang=\"hy\">{}</span>", escape(BANK)),
                format!("<span class=\"copy\" lang=\"hy\">{}</span>", escape(HOLDER)),
                format!("<span class=\"copy\">{ACCOUNT}</span>"),
                format!(
                    "<dd>{}</dd>",
                    escape(&fill(t(lang, Key::BuyAmountPlan), &[t(lang, Key::PlanStandard), &i18n::money(lang, PRICE)]))
                ),
                format!(
                    "<dd>{}</dd>",
                    escape(&fill(t(lang, Key::BuyAmountPlan), &[t(lang, Key::PlanPro), &i18n::money(lang, PRO_PRICE)]))
                ),
                format!("<p class=\"price\">{}</p>", escape(&i18n::money(lang, PRICE))),
                format!("<p class=\"price\">{}</p>", escape(&i18n::money(lang, PRO_PRICE))),
                escape(&fill(t(lang, Key::BuyPlan), &[t(lang, Key::PlanPro)])),
                escape(&fill(
                    t(lang, Key::BuyPlanProText),
                    &[
                        &PRO_SEATS.to_string(),
                        &i18n::money(lang, per_ip()),
                        t(lang, Key::OfficeTitle),
                        t(lang, Key::PlanStandard),
                    ],
                )),
                escape(&fill(t(lang, Key::BuyHolderNote), &[SELLER_TIN])),
                escape(t(lang, Key::BuyStepPay)),
                escape(t(lang, Key::BuyPurposeValue)),
                escape(t(lang, Key::BuyOnly)),
                escape(&fill(t(lang, Key::BuyStepKey), &[t(lang, Key::NavProfile), t(lang, Key::LicenseTitle)])),
                trial(lang),
                format!(
                    "<meta name=\"description\" content=\"{}\" />",
                    escape(&fill(
                        t(lang, Key::BuyDescription),
                        &[
                            t(lang, Key::PlanStandard),
                            &i18n::money(lang, PRICE),
                            t(lang, Key::PlanPro),
                            &PRO_SEATS.to_string(),
                            &i18n::money(lang, PRO_PRICE),
                        ]
                    ))
                ),
            ];
            for other in Lang::ALL {
                need.push(format!(
                    "<link rel=\"alternate\" hreflang=\"{}\" href=\"https://kvartik.com{}\" />",
                    other.code(),
                    buy_path(other)
                ));
                need.push(format!(
                    "<a href=\"{}\" hreflang=\"{}\"",
                    buy_path(other),
                    other.code()
                ));
            }
            for piece in need {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            if current_langs(&html) != 1 {
                wrong.push(format!("{lang:?}: текущий язык не один"));
            }
            // Письмо — тем же адресом, с темой и текстом, где слова
            // согласия; `&` между ними — ссылкой на знак (Правило 13).
            let mail = format!(
                "href=\"mailto:{EMAIL}?subject={}&amp;body={}\"",
                mailto_part(t(lang, Key::BuyMailSubject)),
                mailto_part(&fill(
                    t(lang, Key::BuyMailBody),
                    &[
                        t(lang, Key::PlanStandard),
                        t(lang, Key::PlanPro),
                        t(lang, Key::BuyAccept)
                    ]
                ))
            );
            if !html.contains(&mail) {
                wrong.push(format!("{lang:?}: нет письма {mail}"));
            }
            if html.contains("og:") || html.contains("{}") {
                wrong.push(format!(
                    "{lang:?}: разметка лендинга или незаполненный шаблон"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Оплата картой на «Купить» (задача 90): кнопка на месте, но выключена,
    /// пока банк не включил оплату, и слова под ней говорят почему; рядом —
    /// логотипы ArCa, Visa и Mastercard с размером файла и ссылка на раздел
    /// условий о возврате денег — того же языка, и раздел этот на странице
    /// условий есть, с якорем, и он о возврате. Раздел оплаты — до шагов
    /// перевода: им покупают, пока карта не работает.
    /// Логотипы ArCa, Visa и Mastercard — в подвале каждой страницы сайта
    /// на трёх языках (решение человека 2026-12-15 по письму IDBank
    /// 2026-12-14): главная, условия и политика, «Купить», заказ, отзывы,
    /// бухгалтерам, о налоге и руководства — теми же файлами, что на
    /// «Купить», с названием в `alt`. А на «Купить» фраза о том, как
    /// получают ключ при оплате картой и что он цифровой, — на виду и при
    /// выключенной кнопке.
    #[test]
    fn every_page_links_the_root_icons() {
        // Задача 176: значок вкладки и поисковиков — файлами корня сайта
        // на каждой странице, а значки программы — рядом. С 0.0.300 — по
        // новым именам с `-2` (заказ человека 2026-12-20: поисковики держали
        // старый значок по прежним адресам), `sizes` и `type` — как были,
        // а прежних адресов в `<head>` нет.
        let links = [
            r#"<link rel="icon" href="/favicon-2.ico" sizes="32x32" />"#,
            r#"<link rel="icon" href="/favicon-2.svg" type="image/svg+xml" />"#,
            r#"<link rel="icon" href="/icon-192-2.png" sizes="192x192" type="image/png" />"#,
            r#"<link rel="apple-touch-icon" href="/apple-touch-icon-2.png" />"#,
        ];
        let old = [
            "/favicon.ico\"",
            "/favicon.svg\"",
            "icons/icon-192.png",
            "icons/apple-touch-icon.png",
        ];
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let mut pages = vec![
                ("главная", sample(lang)),
                ("условия", legal_sample(Legal::Terms, lang, None)),
                ("политика", legal_sample(Legal::Privacy, lang, None)),
                ("«Купить»", buy_sample(lang)),
                ("заказ", order_sample(lang)),
                ("отзывы", feedback_sample(lang)),
                ("бухгалтерам", accountants_sample(lang)),
                ("о налоге", tax_sample(lang)),
            ];
            for guide in Guide::ALL {
                pages.push(("руководство", guide_sample(lang, guide)));
            }
            for (name, html) in pages {
                let head = html.split("</head>").next().unwrap_or_default();
                for link in links {
                    if !head.contains(link) {
                        wrong.push(format!("{lang:?}, {name}: в <head> нет {link}"));
                    }
                }
                if head.contains("icon-32.png") {
                    wrong.push(format!(
                        "{lang:?}, {name}: ссылка на icon-32.png вместо /favicon.ico"
                    ));
                }
                for old in old {
                    if head.contains(old) {
                        wrong.push(format!("{lang:?}, {name}: прежний адрес {old}"));
                    }
                }
            }
        }
        // Страница на неизвестный адрес — с 0.0.302 её пишет сборка
        // (`missing_page`) с той же шапкой, что у остальных страниц.
        for lang in Lang::ALL {
            let missing = missing_sample(lang);
            let head = missing.split("</head>").next().unwrap_or_default();
            for link in links {
                if !head.contains(link) {
                    wrong.push(format!("{lang:?}, 404.html: нет {link}"));
                }
            }
            for old in old {
                if head.contains(old) {
                    wrong.push(format!("{lang:?}, 404.html: прежний адрес {old}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Страница на неизвестный адрес (0.0.302; решение человека 2026-12-21):
    /// на трёх языках, у каждого — своим файлом `404.html` в папке страницы
    /// языка; тот же подвал с данными продавца, что у всех страниц (решение
    /// 1976-Ն, приложение 8, п. 2), меню и кнопки на главную своего языка
    /// и в программу. Сама не уводит (`http-equiv="refresh"` спрятал бы
    /// подвал), своего адреса и `canonical` у неё нет, поисковикам —
    /// `noindex`. Её отдают по любому адресу — и `/app/…`, и `/ru/a/b/c`, —
    /// поэтому ни одной ссылки от папки: только от корня, `https:`,
    /// `mailto:`, `tel:` и якоря.
    #[test]
    fn the_missing_page_shows_the_seller_and_leads_home() {
        let mut wrong = Vec::new();
        let files: Vec<String> = Lang::ALL.into_iter().map(missing_file).collect();
        if files != ["404.html", "ru/404.html", "en/404.html"] {
            wrong.push(format!("файлы: {files:?}"));
        }
        let seller = |lang: Lang| {
            escape(&fill(
                t(lang, Key::Seller),
                &[SELLER_TIN, t(lang, Key::SellerAddress)],
            ))
        };
        for lang in Lang::ALL {
            let html = missing_sample(lang);
            let has = |piece: &str, what: &str, wrong: &mut Vec<String>| {
                if !html.contains(piece) {
                    wrong.push(format!("{lang:?}: нет {what} — {piece}"));
                }
            };
            has(
                &format!("<html lang=\"{}\">", lang.code()),
                "языка",
                &mut wrong,
            );
            has(
                &format!("<h1>{}</h1>", escape(t(lang, Key::NotFoundTitle))),
                "заголовка",
                &mut wrong,
            );
            has(&escape(t(lang, Key::NotFoundAbout)), "слов", &mut wrong);
            has(
                &format!(
                    "<a class=\"button\" href=\"{}\"><span class=\"label\">{}</span></a>",
                    url(lang),
                    escape(t(lang, Key::NotFoundHome))
                ),
                "«На главную»",
                &mut wrong,
            );
            has(
                &format!("href=\"{}\"", app_link("/app/", lang)),
                "«Открыть Kvartik»",
                &mut wrong,
            );
            has(&seller(lang), "строки продавца", &mut wrong);
            has(&format!("href=\"{PHONE_LINK}\""), "телефона", &mut wrong);
            has(&format!("href=\"mailto:{EMAIL}\""), "почты", &mut wrong);
            has("<p class=\"marks\">", "логотипов карт", &mut wrong);
            has(
                "<meta name=\"robots\" content=\"noindex\" />",
                "noindex",
                &mut wrong,
            );
            has(
                "<nav class=\"menu\" id=\"menu\" popover",
                "меню",
                &mut wrong,
            );
            for banned in ["http-equiv", "rel=\"canonical\"", "rel=\"alternate\""] {
                if html.contains(banned) {
                    wrong.push(format!("{lang:?}: лишнее {banned}"));
                }
            }
            // Текущего пункта меню у неё нет: `aria-current` — только у ссылки
            // своего языка, и та ведёт на главную языка.
            let current = html.matches("aria-current=\"page\"").count();
            let own = format!(
                "<a href=\"{}\" hreflang=\"{c}\" lang=\"{c}\" aria-current=\"page\">",
                url(lang),
                c = lang.code()
            );
            if current != 1 || !html.contains(&own) {
                wrong.push(format!(
                    "{lang:?}: aria-current — {current}, а ждали одну, у своего языка"
                ));
            }
            for rest in html
                .split("href=\"")
                .skip(1)
                .chain(html.split("src=\"").skip(1))
            {
                let target = rest.split('"').next().unwrap_or_default();
                let rooted = ["/", "https://", "mailto:", "tel:", "#"]
                    .iter()
                    .any(|start| target.starts_with(start));
                if !rooted {
                    wrong.push(format!("{lang:?}: ссылка от папки — {target}"));
                }
            }
        }
        // Подвал — тот же, что у страницы отзывов того же языка.
        for lang in Lang::ALL {
            let footer = |html: String| html.split("<footer>").nth(1).map(str::to_owned);
            if footer(missing_sample(lang)) != footer(feedback_sample(lang)) {
                wrong.push(format!("{lang:?}: подвал не тот, что у остальных страниц"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn every_page_shows_the_card_marks() {
        let marks = marks_sample();
        let row = format!(
            "<p class=\"marks\">{}</p>",
            marks
                .iter()
                .zip(MARK_NAMES)
                .map(|(mark, name)| format!(
                    "<img src=\"/{}\" width=\"{}\" height=\"{}\" alt=\"{name}\" />",
                    mark.url, mark.width, mark.height
                ))
                .collect::<Vec<_>>()
                .join(" ")
        );
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let mut pages = vec![
                ("главная", sample(lang)),
                ("условия", legal_sample(Legal::Terms, lang, None)),
                ("политика", legal_sample(Legal::Privacy, lang, None)),
                ("«Купить»", buy_sample(lang)),
                ("заказ", order_sample(lang)),
                ("отзывы", feedback_sample(lang)),
                ("бухгалтерам", accountants_sample(lang)),
                ("о налоге", tax_sample(lang)),
            ];
            for guide in Guide::ALL {
                pages.push(("руководство", guide_sample(lang, guide)));
            }
            for (name, html) in pages {
                let footer = html.split("<footer>").nth(1).unwrap_or_default();
                if !footer.contains(&row) {
                    wrong.push(format!("{lang:?}, {name}: в подвале нет логотипов"));
                }
            }
            let buy = buy_sample(lang);
            if !buy.contains(&format!(
                "<p class=\"hint\" id=\"pay-now\">{}</p>",
                escape(t(lang, Key::BuyCardNow))
            )) {
                wrong.push(format!("{lang:?}: фраза о ключе спрятана"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn the_buy_page_offers_the_card_with_the_marks_and_refunds() {
        let mut wrong = Vec::new();
        let refund_words = [
            (Lang::Am, "վերադարձ"),
            (Lang::Ru, "возврат денег"),
            (Lang::En, "refunds"),
        ];
        for lang in Lang::ALL {
            let html = buy_sample(lang);
            let text = |key: Key| escape(t(lang, key));
            let Some(start) = html.find("<section class=\"pay\"") else {
                wrong.push(format!("{lang:?}: нет оплаты картой"));
                continue;
            };
            let pay =
                &html[start..start + html[start..].find("</section>").expect("конец раздела")];
            let mut need = vec![
                format!("<h2 id=\"pay\">{}</h2>", text(Key::BuyCardTitle)),
                format!(
                    "<button class=\"button\" type=\"submit\" form=\"order\" disabled aria-describedby=\"pay-soon\"><span class=\"label\">{}</span></button>",
                    text(Key::BuyCard)
                ),
                format!(
                    "<p class=\"hint\" id=\"pay-soon\">{}</p>",
                    text(Key::BuyCardSoon)
                ),
                format!(
                    "<a href=\"{}#p{REFUND_SECTION}\">{}</a>",
                    Legal::Terms.path(lang),
                    text(Key::BuyRefund)
                ),
            ];
            for mark in marks_sample() {
                need.push(format!(
                    "<img src=\"/{}\" width=\"{}\" height=\"{}\" alt=\"\" />",
                    mark.url, mark.width, mark.height
                ));
            }
            for piece in need {
                if !pay.contains(&piece) {
                    wrong.push(format!("{lang:?}: в оплате картой нет {piece}"));
                }
            }
            if html
                .find(&format!("<h2>{}</h2>", text(Key::BuyHow)))
                .is_none_or(|how| how < start)
            {
                wrong.push(format!("{lang:?}: оплата картой — не над шагами перевода"));
            }
            let terms = legal_sample(Legal::Terms, lang, None);
            let words = refund_words
                .iter()
                .find(|(l, _)| *l == lang)
                .expect("слово языка")
                .1;
            let anchored = format!("<h2 id=\"p{REFUND_SECTION}\">{REFUND_SECTION}. ");
            match terms.find(&anchored) {
                Some(at)
                    if terms[at..]
                        .split("</h2>")
                        .next()
                        .is_some_and(|title| title.contains(words)) => {}
                Some(_) => wrong.push(format!(
                    "{lang:?}: раздел {REFUND_SECTION} условий не о возврате"
                )),
                None => wrong.push(format!(
                    "{lang:?}: у раздела {REFUND_SECTION} условий нет якоря"
                )),
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Адрес продавца — целиком в строке о продавце (`SellerAddress`: её
    /// требует банк, задача 90), а в данных для поисковиков — только город
    /// и страна (решение человека 2026-11-26): полный домашний адрес из
    /// JSON-LD машины легче всего связывают с именем продавца. В каждом блоке
    /// JSON-LD сайта адрес один — `PostalAddress` ровно с городом и страной,
    /// город — тот, что в строке о продавце подвала той же страницы, а частей
    /// адреса с цифрой (улица с домом, подъезд, этаж, квартира) в блоке нет
    /// ни поля `streetAddress`, ни текстом.
    #[test]
    fn the_seller_address_is_one_in_words_and_in_data() {
        fn objects<'a>(
            value: &'a serde_json::Value,
            out: &mut Vec<&'a serde_json::Map<String, serde_json::Value>>,
        ) {
            match value {
                serde_json::Value::Object(map) => {
                    out.push(map);
                    map.values().for_each(|inner| objects(inner, out));
                }
                serde_json::Value::Array(list) => list.iter().for_each(|inner| objects(inner, out)),
                _ => {}
            }
        }
        let mut wrong = Vec::new();
        let mut langs = Vec::new();
        for (page, html) in every_page() {
            let Some(json) = json_ld(&html) else { continue };
            let lang = Lang::ALL
                .into_iter()
                .find(|lang| html.contains(&format!("<html lang=\"{}\">", lang.code())))
                .expect("язык страницы");
            let full = t(lang, Key::SellerAddress);
            let line = escape(&fill(t(lang, Key::Seller), &[SELLER_TIN, full]));
            if !html[html.find("<footer>").expect("подвал")..].contains(&format!("<p>{line}</p>"))
            {
                wrong.push(format!("{page}: в подвале нет строки о продавце"));
            }
            let street: Vec<&str> = full
                .split(", ")
                .filter(|part| part.contains(|c: char| c.is_ascii_digit()))
                .collect();
            assert!(
                !street.is_empty(),
                "{lang:?}: в «{full}» нет частей с цифрой — проверка улицы пуста"
            );
            for part in street {
                if json.contains(part) {
                    wrong.push(format!("{page}: в JSON-LD часть адреса «{part}»"));
                }
            }
            let data: serde_json::Value = serde_json::from_str(&json).expect("JSON-LD — JSON");
            let mut all = Vec::new();
            objects(&data, &mut all);
            let mut addresses = 0;
            for object in all {
                if object.contains_key("streetAddress") {
                    wrong.push(format!("{page}: в JSON-LD поле streetAddress"));
                }
                if object.get("@type").and_then(serde_json::Value::as_str) != Some("PostalAddress")
                {
                    continue;
                }
                addresses += 1;
                let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
                keys.sort_unstable();
                if keys != ["@type", "addressCountry", "addressLocality"] {
                    wrong.push(format!(
                        "{page}: в адресе JSON-LD поля {keys:?}, а ждали только город и страну"
                    ));
                }
                let city = object
                    .get("addressLocality")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                if city.is_empty() || !line.contains(&escape(city)) {
                    wrong.push(format!(
                        "{page}: город JSON-LD «{city}» — не город строки о продавце «{line}»"
                    ));
                }
                if object
                    .get("addressCountry")
                    .and_then(serde_json::Value::as_str)
                    != Some("AM")
                {
                    wrong.push(format!("{page}: страна в адресе JSON-LD — не AM"));
                }
            }
            if addresses != 1 {
                wrong.push(format!(
                    "{page}: адресов в JSON-LD {addresses}, а ждали один — продавца"
                ));
            }
            if !langs.contains(&lang) {
                langs.push(lang);
            }
        }
        assert_eq!(
            langs.len(),
            Lang::ALL.len(),
            "JSON-LD нашёлся не на всех языках: {langs:?}"
        );
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Логотипы — настоящие файлы с размером, который видит сборка, и без
    /// того, что исполняется: SVG со скриптом, ссылкой или обработчиком
    /// события сборку останавливает (задача 90).
    #[test]
    fn marks_are_pictures_and_nothing_else() {
        let sizes: Vec<(u32, u32)> = marks_sample()
            .iter()
            .map(|mark| (mark.width, mark.height))
            .collect();
        assert_eq!(sizes, [(160, 48), (1000, 325), (1000, 618)]);
        for bad in [
            "<svg width=\"1\" height=\"1\"><script>alert(1)</script></svg>",
            "<svg width=\"1\" height=\"1\" onload=\"alert(1)\"></svg>",
            "<svg width=\"1\" height=\"1\"><a href=\"https://example.com\"><path d=\"m0,0\"/></a></svg>",
            "<svg width=\"1\" height=\"1\"><foreignObject></foreignObject></svg>",
        ] {
            assert!(svg_acts(bad), "{bad}");
        }
        assert!(!svg_acts(
            "<svg width=\"1\" height=\"1\"><!-- знак one --><path d=\"m0,0\"/></svg>"
        ));
        assert_eq!(
            mark_size(b"<svg width=\"30\" height=\"20\"></svg>"),
            Some((30, 20))
        );
        assert_eq!(mark_size(b"<svg viewBox=\"0 0 30 20\"></svg>"), None);
        assert_eq!(mark_size(b"GIF89a"), None);
        let temp = Temp::new("marks");
        temp.put_bytes(&format!("{PAY}/arca.png"), b"\x89PNG\r\n\x1a\n");
        temp.put_bytes(
            &format!("{PAY}/visa.svg"),
            b"<svg width=\"1\" height=\"1\"><script/></svg>",
        );
        temp.put_bytes(
            &format!("{PAY}/mastercard.svg"),
            b"<svg width=\"1\" height=\"1\"></svg>",
        );
        assert!(
            marks(&temp.0.join(PAY)).is_err(),
            "PNG без заголовка — ошибка"
        );
    }

    /// Адрес письма: незарезервированные знаки — как есть, остальное —
    /// байтами UTF-8, перенос строки — CRLF (RFC 6068).
    #[test]
    fn mail_text_is_percent_encoded() {
        assert_eq!(mailto_part("Kvartik-1.0_~"), "Kvartik-1.0_~");
        assert_eq!(mailto_part("a b&c=d?e"), "a%20b%26c%3Dd%3Fe");
        assert_eq!(mailto_part("ИП:\n\n֏"), "%D0%98%D0%9F%3A%0D%0A%0D%0A%D6%8F");
        assert_eq!(mailto_part("ՀՎՀՀ\u{A0}"), "%D5%80%D5%8E%D5%80%D5%80%C2%A0");
    }

    /// Ни встроенного скрипта, ни стиля, ни атрибута `style` или
    /// обработчика `on…`: CSP их не пустил бы, и страница молча осталась бы
    /// без них. Блок данных JSON-LD (задача 118) — не скрипт, и он не больше
    /// одного на страницу: у страниц языков и, с задачи 126, у страниц
    /// о налоге.
    #[test]
    fn nothing_inline_for_the_csp_to_block() {
        let mut wrong = Vec::new();
        for (page, html) in every_page() {
            let data = html
                .matches("<script type=\"application/ld+json\">")
                .count();
            if html.matches("<script").count() != html.matches("<script src=").count() + data {
                wrong.push(format!("{page}: встроенный скрипт"));
            }
            if data > 1 {
                wrong.push(format!("{page}: блоков JSON-LD {data}"));
            }
            if html.contains("<style") || html.contains(" style=") {
                wrong.push(format!("{page}: встроенный стиль"));
            }
            for (at, _) in html.match_indices(" on") {
                let rest = &html[at + 3..];
                let name = rest.chars().take_while(char::is_ascii_alphabetic).count();
                if name > 0 && rest[name..].starts_with('=') {
                    wrong.push(format!("{page}: обработчик on{}", &rest[..name]));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Текст первого блока JSON-LD страницы `html`.
    fn json_ld(html: &str) -> Option<String> {
        let open = "<script type=\"application/ld+json\">";
        let at = html.find(open)? + open.len();
        Some(html[at..at + html[at..].find("</script>")?].to_owned())
    }

    /// Описание программы для поисковиков (задача 118) — у каждой страницы
    /// языка, одно, и разбирается как JSON: программа со страницей своего
    /// языка, описанием страницы и ключами с ценами ядра в драмах и страницей
    /// «Купить» своего языка, продавец — с почтой из ядра. `<`, `>` и `&`
    /// строки таблицы элемент не закроют. У страниц о налоге — свой блок
    /// без программы (задача 126), а у остальных страниц нет ни блока, ни
    /// превью в чатах: они не о программе целиком.
    #[test]
    fn language_pages_describe_the_app_for_search_engines() {
        let block = json_ld;
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let Some(json) = block(&html) else {
                wrong.push(format!("{lang:?}: нет JSON-LD"));
                continue;
            };
            if json.contains('<') || json.contains('>') || json.contains('&') {
                wrong.push(format!("{lang:?}: <, > или & в блоке как есть"));
            }
            let data: serde_json::Value = match serde_json::from_str(&json) {
                Ok(data) => data,
                Err(error) => {
                    wrong.push(format!("{lang:?}: не JSON — {error}"));
                    continue;
                }
            };
            let app = &data["@graph"][0];
            let seller = &data["@graph"][1];
            let site = |path: &str| serde_json::Value::from(format!("https://kvartik.com{path}"));
            let checks = [
                (
                    data["@context"] == "https://schema.org",
                    "словарь schema.org",
                ),
                (
                    app["@type"] == "SoftwareApplication" && app["name"] == "Kvartik",
                    "программа",
                ),
                (app["url"] == site(url(lang)), "страница своего языка"),
                (
                    app["description"] == t(lang, Key::LandingDescription),
                    "описание — как у страницы",
                ),
                (
                    app["inLanguage"] == serde_json::json!(["hy", "ru", "en"]),
                    "три языка",
                ),
                (
                    app["featureList"].as_array().map(Vec::len) == Some(FEATURES.len()),
                    "что умеет",
                ),
                (app["publisher"]["@id"] == seller["@id"], "продаёт продавец"),
                (
                    seller["@type"] == "Organization" && seller["email"] == EMAIL,
                    "продавец с почтой",
                ),
                (
                    seller["telephone"] == PHONE
                        && seller["address"]["@type"] == "PostalAddress"
                        && seller["address"].get("streetAddress").is_none()
                        && seller["address"]["addressLocality"] == t(lang, Key::SellerCity)
                        && seller["address"]["addressCountry"] == "AM",
                    "продавец с телефоном, городом и страной, без улицы (задача 90; решение человека 2026-11-26)",
                ),
            ];
            for (ok, what) in checks {
                if !ok {
                    wrong.push(format!("{lang:?}: {what}"));
                }
            }
            for (at, price) in [PRICE, PRO_PRICE].into_iter().enumerate() {
                let offer = &app["offers"][at];
                if offer["price"]
                    .as_str()
                    .and_then(|text| text.parse::<i64>().ok())
                    != Some(price.minor())
                    || offer["priceCurrency"] != "AMD"
                    || offer["url"] != site(buy_path(lang))
                {
                    wrong.push(format!("{lang:?}: ключ {at} — не цена ядра {offer}"));
                }
            }
        }
        // Блок — у страниц языков, страниц о налоге (задача 126, у неё свой:
        // `the_tax_page_describes_itself_for_search_engines`), руководств
        // (задача 128, `guides_describe_themselves_for_search_engines`)
        // и страницы для бухгалтеров (задача 159: на неё ведут посты
        // и реклама), а программа — только у страниц языков. У остальных —
        // ни блока, ни превью.
        for (page, html) in every_page() {
            let language_page = Lang::ALL
                .into_iter()
                .any(|lang| page == format!("{lang:?} {}", url(lang)));
            let tax_page = Lang::ALL.into_iter().any(|lang| {
                page == format!("{lang:?} {}", tax_path(lang))
                    || page == format!("{lang:?} {}", accountants_path(lang))
                    || Guide::ALL
                        .into_iter()
                        .any(|guide| page == format!("{lang:?} {}", guide_path(lang, guide)))
            });
            let found = block(&html);
            if !language_page && !tax_page && (found.is_some() || html.contains("og:")) {
                wrong.push(format!(
                    "{page}: JSON-LD или превью не у страницы языка и не о налоге"
                ));
            }
            if (language_page || tax_page)
                && (found.is_none() || !html.contains("<meta property=\"og:url\""))
            {
                wrong.push(format!("{page}: нет JSON-LD или превью"));
            }
            if tax_page && found.is_some_and(|json| json.contains("SoftwareApplication")) {
                wrong.push(format!("{page}: страница о налоге описывает программу"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        // Строка с `</script>`, `<!--` и `&` элемент не закроет и не станет
        // разметкой, а разбор вернёт её как была.
        let text = "</script><!-- & <b>";
        let html = data_block(&serde_json::json!({ "name": text }));
        assert_eq!(html.matches("</script>").count(), 1, "{html}");
        assert!(
            !html.contains("<!--") && !html.contains("<b>") && !html.contains(" & "),
            "{html}"
        );
        let back: serde_json::Value =
            serde_json::from_str(&block(&html).expect("блок на месте")).expect("JSON");
        assert_eq!(back["name"], text);
    }

    /// Ключ IndexNow (задача 118) — из знаков, которые принимают оба прочтения
    /// документации: от 8 до 128 цифр и букв a–f.
    #[test]
    fn the_indexnow_key_has_a_valid_shape() {
        assert!((8..=128).contains(&INDEXNOW_KEY.len()));
        assert!(
            INDEXNOW_KEY
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "{INDEXNOW_KEY}"
        );
    }

    /// Текст — только текстом (Правило 13).
    #[test]
    fn text_is_escaped() {
        assert_eq!(
            escape(r#"<a href="x">Tom's & co</a>"#),
            "&lt;a href=&quot;x&quot;&gt;Tom&#39;s &amp; co&lt;/a&gt;"
        );
    }

    /// Шрифты — файлы программы: адресов от папки CSS окна не осталось,
    /// а незнакомый адрес или файл без адресов — ошибка сборки, а не
    /// системный шрифт.
    #[test]
    fn fonts_point_into_the_app() {
        let css =
            stylesheet(TOKENS_CSS, FONTS_CSS, LANDING_CSS, "/app/").expect("адреса шрифтов узнаны");
        assert!(!css.contains(FONT_URL));
        assert_eq!(
            css.matches("url(\"/app/fonts/").count(),
            FONTS_CSS.matches("url(").count()
        );
        // Те же файлы по порядку, только без комментариев (задача 173).
        assert!(
            css.starts_with(&uncommented(TOKENS_CSS)) && css.ends_with(&uncommented(LANDING_CSS))
        );
        assert!(
            stylesheet(
                TOKENS_CSS,
                "src: url(\"other/a.ttf\");",
                LANDING_CSS,
                "/app/"
            )
            .is_err()
        );
        assert!(
            stylesheet(
                TOKENS_CSS,
                FONTS_CSS.replace(FONT_URL, "url(fonts/").as_str(),
                LANDING_CSS,
                "/app/"
            )
            .is_err()
        );
        assert!(stylesheet(TOKENS_CSS, "", LANDING_CSS, "/app/").is_err());
    }

    /// Карта сайта называет все страницы, а `robots.txt` — карту. У страниц
    /// о налоге (задача 126) и руководств (задача 128) — `lastmod`, день
    /// последней сверки правил, у остальных — нет: дня их правки сборка не
    /// знает. Без дня сверки `lastmod` нет ни у кого, и руководств — тоже.
    #[test]
    fn robots_and_sitemap_point_at_every_page() {
        let day = checked().expect("правила сверены");
        let lastmod = format!(
            "<lastmod>{:04}-{:02}-{:02}</lastmod>",
            day.year(),
            day.month(),
            day.day()
        );
        let map = sitemap(checked());
        for lang in Lang::ALL {
            let entry = format!(
                "<loc>https://kvartik.com{}</loc>\n    {lastmod}\n",
                tax_path(lang)
            );
            assert!(map.contains(&entry), "lastmod о налоге {lang:?}:\n{map}");
            for guide in Guide::ALL {
                let entry = format!(
                    "<loc>https://kvartik.com{}</loc>\n    {lastmod}\n",
                    guide_path(lang, guide)
                );
                assert!(
                    map.contains(&entry),
                    "lastmod руководства {guide:?} {lang:?}:\n{map}"
                );
            }
        }
        assert_eq!(
            map.matches("<lastmod>").count(),
            Lang::ALL.len() * (1 + Guide::ALL.len()),
            "lastmod — только у страниц о налоге и руководств"
        );
        assert!(
            !sitemap(None).contains("<lastmod>"),
            "без сверки — без lastmod"
        );
        assert!(
            !sitemap(None).contains("/deadlines/"),
            "без сверки — без руководств"
        );
        for lang in Lang::ALL {
            assert!(
                map.contains(&format!("<loc>https://kvartik.com{}</loc>", url(lang))),
                "{lang:?}"
            );
            assert!(
                map.contains(&format!("<loc>https://kvartik.com{}</loc>", buy_path(lang))),
                "«Купить» {lang:?}"
            );
            assert!(
                map.contains(&format!(
                    "<loc>https://kvartik.com{}</loc>",
                    feedback_path(lang)
                )),
                "отзывы {lang:?}"
            );
            assert!(
                map.contains(&format!(
                    "<loc>https://kvartik.com{}</loc>",
                    accountants_path(lang)
                )),
                "бухгалтерам {lang:?}"
            );
            assert!(
                map.contains(&format!("<loc>https://kvartik.com{}</loc>", tax_path(lang))),
                "о налоге {lang:?}"
            );
            for doc in Legal::ALL {
                assert!(
                    map.contains(&format!("<loc>https://kvartik.com{}</loc>", doc.path(lang))),
                    "{doc:?} {lang:?}"
                );
            }
        }
        assert_eq!(
            map.matches("<url>").count(),
            Lang::ALL.len() * (5 + Guide::ALL.len() + Legal::ALL.len())
        );
        assert!(robots().contains("Sitemap: https://kvartik.com/sitemap.xml\n"));
    }

    /// Папка во временной папке системы — своя у каждого теста.
    pub(super) struct Temp(pub(super) PathBuf);

    impl Temp {
        pub(super) fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("kvartik-landing-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("временная папка создаётся");
            Self(dir)
        }

        fn put(&self, path: &str, text: &str) {
            self.put_bytes(path, text.as_bytes());
        }

        fn put_bytes(&self, path: &str, bytes: &[u8]) {
            let full = self.0.join(path);
            fs::create_dir_all(full.parent().expect("у файла есть папка"))
                .expect("папка создаётся");
            fs::write(full, bytes).expect("файл пишется");
        }
    }

    /// Заголовок WebP расширенного вида (`VP8X`) с холстом `width`×`height`:
    /// сборке картинка нужна только ради размера.
    fn webp(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0".to_vec();
        bytes.extend_from_slice(&(width - 1).to_le_bytes()[..3]);
        bytes.extend_from_slice(&(height - 1).to_le_bytes()[..3]);
        bytes
    }

    /// Снимков и роликов на язык: постер, четыре экрана на двух ширинах,
    /// экран «Числа для расчёта» руководства подачи, карточка акта
    /// руководства расчётного документа, WebM и MP4.
    const MEDIA_PER_LANG: usize = 1 + 2 * SHOTS.len() + 1 + 1 + 2;

    /// Снимков кабинета — на все языки одни: во всю ширину и на 360.
    const CABINET_FILES: usize = 2 * CABINET.len();

    /// Снимков руководства уплаты (задача 163) — тоже одни: полный и 360.
    const PAYING_FILES: usize = 2 * PAYING.len();

    /// Снимков системы ՊԵԿ руководства расчётного документа (задача 162) —
    /// одни на все языки: полный и 360 (пока ни одного).
    const SETTLING_FILES: usize = 2 * SETTLING.len();

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Размер WebP — из заголовка любого из трёх видов, а не WebP — `None`:
    /// сборка пишет размер в разметку, и неверный сдвинул бы страницу.
    #[test]
    fn reads_the_size_of_any_webp() {
        // С потерями: кадр 640×480 после трёх байтов кадра и подписи.
        let mut lossy = b"RIFF\0\0\0\0WEBPVP8 \0\0\0\0\0\0\0\x9d\x01\x2a".to_vec();
        lossy.extend_from_slice(&640u16.to_le_bytes());
        lossy.extend_from_slice(&480u16.to_le_bytes());
        // Без потерь: 14 бит ширины и высоты минус один.
        let mut lossless = b"RIFF\0\0\0\0WEBPVP8L\0\0\0\0\x2f".to_vec();
        lossless.extend_from_slice(&(99u32 | (49 << 14)).to_le_bytes());
        type Size = Option<(u32, u32)>;
        let cases: [(&[u8], Size); 5] = [
            (&lossy, Some((640, 480))),
            (&lossless, Some((100, 50))),
            (&webp(720, 1560), Some((720, 1560))),
            (b"\x89PNG\r\n\x1a\n", None),
            (b"RIFF\0\0\0\0WEBP", None),
        ];
        let wrong: Vec<String> = cases
            .iter()
            .filter(|(bytes, want)| webp_size(bytes) != *want)
            .map(|(bytes, want)| {
                format!(
                    "{:?}: {:?}, а ждали {want:?}",
                    &bytes[..bytes.len().min(16)],
                    webp_size(bytes)
                )
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Раздел «Как это выглядит» (задача 119): ролик сам не играет и не
    /// качается, пока его не покажут, — у него кнопки, постер и размер;
    /// снимки — по мере прокрутки, с размером, описанием своего языка и
    /// снимком компьютера с 48rem; данные названы примером.
    #[test]
    fn the_look_section_shows_the_program_without_cost() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let section = &html[html.find("<section class=\"look\"").unwrap_or(0)..];
            let section = &section[..section.find("</section>").unwrap_or(0)];
            let video = section
                .find("<video")
                .map(|at| &section[at..at + section[at..].find('>').unwrap_or(0)])
                .unwrap_or("");
            for (what, ok) in [
                ("ролик без кнопок", video.contains(" controls ")),
                ("ролик качается сразу", video.contains("preload=\"none\"")),
                ("ролик играет сам", !video.contains("autoplay")),
                (
                    "ролик без звука и по кругу",
                    video.contains(" muted loop playsinline "),
                ),
                (
                    "у ролика нет размера",
                    video.contains("width=\"720\" height=\"1560\""),
                ),
                (
                    "постер качается сразу",
                    !video.contains(" poster=") && video.contains(" data-poster=\"/kvartik-site-"),
                ),
                (
                    "у ролика нет WebM и MP4",
                    section.contains("type=\"video/webm\"")
                        && section.contains("type=\"video/mp4\""),
                ),
                (
                    "снимков не четыре",
                    section.matches("loading=\"lazy\"").count() == SHOTS.len(),
                ),
                (
                    "снимок телефона без размера",
                    section
                        .matches("width=\"720\" height=\"1560\" alt=")
                        .count()
                        == SHOTS.len(),
                ),
                (
                    "снимок компьютера не с 48rem",
                    section.matches("media=\"(min-width: 48rem)\"").count() == SHOTS.len(),
                ),
                (
                    "не сказано, что данные — пример",
                    section.contains(&escape(t(lang, Key::LandingLookText))),
                ),
            ] {
                if !ok {
                    wrong.push(format!("{lang:?}: {what}"));
                }
            }
            for (_, caption, alt) in SHOTS {
                if !section.contains(&format!("alt=\"{}\"", escape(t(lang, alt))))
                    || !section.contains(&escape(t(lang, caption)))
                {
                    wrong.push(format!(
                        "{lang:?}: нет описания или подписи «{}»",
                        t(lang, caption)
                    ));
                }
            }
            // После карточек «Что умеет Kvartik»: выше Chrome качал бы снимки
            // вместе со страницей.
            if !(html.find("id=\"features\"") < html.find("class=\"look\"")) {
                wrong.push(format!(
                    "{lang:?}: раздел выше карточек «Что умеет Kvartik»"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    pub(super) fn sources(temp: &Temp) {
        temp.put("style/tokens.css", TOKENS_CSS);
        temp.put("style/fonts.css", FONTS_CSS);
        temp.put("site/landing.css", LANDING_CSS);
        temp.put("site/landing.js", LANDING_JS);
        temp.put("site/account.css", ACCOUNT_CSS);
        temp.put("site/account.js", ACCOUNT_JS);
        for (name, text) in LEGAL {
            temp.put(&format!("legal/{name}"), text);
        }
        for lang in Lang::ALL {
            let code = lang.code();
            temp.put_bytes(&format!("site/{MEDIA}/demo-{code}.webp"), &webp(720, 1560));
            temp.put_bytes(
                &format!("site/{MEDIA}/demo-{code}.webm"),
                format!("webm {code}").as_bytes(),
            );
            temp.put_bytes(
                &format!("site/{MEDIA}/demo-{code}.mp4"),
                format!("mp4 {code}").as_bytes(),
            );
            for (name, _, _) in SHOTS {
                temp.put_bytes(
                    &format!("site/{MEDIA}/{name}-{code}-360.webp"),
                    &webp(720, 1560),
                );
                temp.put_bytes(
                    &format!("site/{MEDIA}/{name}-{code}-1280.webp"),
                    &webp(1280, 800),
                );
            }
            temp.put_bytes(
                &format!("site/{MEDIA}/{REPORT_SHOT}-{code}-360.webp"),
                &webp(720, 1560),
            );
            temp.put_bytes(
                &format!("site/{MEDIA}/{SETTLE_SHOT}-{code}-360.webp"),
                &webp(720, 1560),
            );
        }
        for (name, _, _) in CABINET {
            temp.put_bytes(
                &format!("site/{MEDIA}/cabinet-{name}.webp"),
                &webp(800, 400),
            );
            temp.put_bytes(
                &format!("site/{MEDIA}/cabinet-{name}-360.webp"),
                &webp(360, 180),
            );
        }
        for (name, _, _, _) in PAYING {
            temp.put_bytes(&format!("site/{MEDIA}/pay-{name}.webp"), &webp(540, 600));
            temp.put_bytes(
                &format!("site/{MEDIA}/pay-{name}-360.webp"),
                &webp(360, 400),
            );
        }
        for (name, _, _, _) in SETTLING {
            temp.put_bytes(
                &format!("site/{MEDIA}/einvoice-{name}.webp"),
                &webp(800, 400),
            );
            temp.put_bytes(
                &format!("site/{MEDIA}/einvoice-{name}-360.webp"),
                &webp(360, 180),
            );
        }
        let real = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../app/site")
            .join(PAY);
        for name in MARKS {
            temp.put_bytes(
                &format!("site/{PAY}/{name}"),
                &fs::read(real.join(name)).expect("логотип читается"),
            );
        }
    }

    pub(super) fn build(temp: &Temp) -> Result<String, String> {
        let at = |name: &str| temp.0.join(name);
        write(
            &at("stage"),
            &at("site"),
            &at("style"),
            &at("legal"),
            "/app/",
            &CALC,
            &at("accounts"),
            &at("check"),
        )
    }

    /// Файлы папки со всеми вложенными — путями от неё, по порядку.
    pub(super) fn names(dir: &Path) -> Vec<String> {
        let mut out = Vec::new();
        let mut folders = vec![dir.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).expect("папка читается") {
                let path = entry.expect("запись папки").path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let name = path
                        .strip_prefix(dir)
                        .expect("внутри папки")
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(name);
                }
            }
        }
        out.sort();
        out
    }

    /// Рабочий день на ключ «Купить» обещает только при оплате переводом
    /// (с 0.0.311): картой ключ приходит сразу, и описание страницы и ответ
    /// «Когда продлевать?» стали бы неправдой в день, когда откроется оплата
    /// картой. Перевод назван в том же предложении, что и день.
    #[test]
    fn a_key_in_a_business_day_is_promised_for_the_transfer_only() {
        let mut wrong = Vec::new();
        for (lang, day, transfer) in [
            (Lang::Ru, "рабочего дня", "переводом"),
            (Lang::Am, "աշխատանքային օրվա", "փոխանցումով"),
            (Lang::En, "business day", "bank transfer"),
        ] {
            for (name, key) in [
                ("описание «Купить»", Key::BuyDescription),
                ("«Когда продлевать?»", Key::BuyFaqRenewWhen),
            ] {
                let text = t(lang, key).to_lowercase();
                let promise: Vec<&str> = text
                    .split(['.', '։'])
                    .filter(|sentence| sentence.contains(day))
                    .collect();
                if promise.len() != 1 || !promise[0].contains(transfer) {
                    wrong.push(format!("{lang:?}, {name}: {promise:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Лендинг ложится в корень сборки: три страницы, три «Купить», три
    /// страницы отзывов, шесть юридических, карта, `robots.txt` и по одному
    /// файлу оформления
    /// и скрипта, на которые страницы ссылаются. Та же сборка — те же имена
    /// и байты. Файл на месте файла лендинга — ошибка, а не молча затёртый
    /// файл.
    #[test]
    fn writes_the_site_and_refuses_to_overwrite() {
        let temp = Temp::new("write");
        sources(&temp);
        let stage = temp.0.join("stage");
        fs::create_dir_all(&stage).expect("папка сборки");
        build(&temp).expect("лендинг пишется");
        let written = names(&stage);
        let css: Vec<&String> = written
            .iter()
            .filter(|n| n.starts_with("kvartik-site-") && n.ends_with(".css"))
            .collect();
        let js: Vec<&String> = written
            .iter()
            .filter(|n| n.starts_with("kvartik-site-") && n.ends_with(".js"))
            .collect();
        assert_eq!((css.len(), js.len()), (1, 1), "{written:?}");
        let mut pages: Vec<String> = Lang::ALL
            .into_iter()
            .map(|lang| page_file(url(lang)))
            .collect();
        pages.extend(Lang::ALL.into_iter().map(|lang| page_file(buy_path(lang))));
        pages.extend(
            Lang::ALL
                .into_iter()
                .map(|lang| page_file(&order_path(lang))),
        );
        pages.extend(
            Lang::ALL
                .into_iter()
                .map(|lang| page_file(feedback_path(lang))),
        );
        pages.extend(
            Lang::ALL
                .into_iter()
                .map(|lang| page_file(accountants_path(lang))),
        );
        pages.extend(Lang::ALL.into_iter().map(|lang| page_file(tax_path(lang))));
        // Страница на неизвестный адрес у каждого языка (0.0.302).
        pages.extend(Lang::ALL.into_iter().map(missing_file));
        for guide in Guide::ALL {
            pages.extend(
                Lang::ALL
                    .into_iter()
                    .map(|lang| page_file(&guide_path(lang, guide))),
            );
        }
        for doc in Legal::ALL {
            pages.extend(Lang::ALL.into_iter().map(|lang| page_file(doc.path(lang))));
            for &day in doc.earlier() {
                pages.extend(
                    Lang::ALL
                        .into_iter()
                        .map(|lang| page_file(&doc.earlier_path(lang, day))),
                );
            }
        }
        let key = format!("{INDEXNOW_KEY}.txt");
        for name in
            pages
                .iter()
                .map(String::as_str)
                .chain(["robots.txt", "sitemap.xml", key.as_str()])
        {
            assert!(written.iter().any(|n| n == name), "нет {name}: {written:?}");
        }
        assert_eq!(
            written.len(),
            pages.len()
                + 5
                + MEDIA_PER_LANG * Lang::ALL.len()
                + CABINET_FILES
                + PAYING_FILES
                + SETTLING_FILES
                + MARKS.len(),
            "{written:?}"
        );
        assert_eq!(
            fs::read_to_string(stage.join(&key)).ok().as_deref(),
            Some(INDEXNOW_KEY),
            "файл ключа — сам ключ"
        );
        for page in &pages {
            let html = fs::read_to_string(stage.join(page)).expect("страница читается");
            assert!(
                html.contains(&format!("href=\"/{}\"", css[0]))
                    && html.contains(&format!("src=\"/{}\"", js[0]))
            );
        }

        let again = Temp::new("again");
        sources(&again);
        fs::create_dir_all(again.0.join("stage")).expect("папка сборки");
        build(&again).expect("лендинг пишется");
        let stage_again = again.0.join("stage");
        assert_eq!(names(&stage_again), written, "та же сборка — те же имена");
        for name in &written {
            assert_eq!(
                fs::read(stage.join(name)).ok(),
                fs::read(stage_again.join(name)).ok(),
                "{name}"
            );
        }

        let clash = Temp::new("clash");
        sources(&clash);
        clash.put("stage/ru/index.html", "root page");
        let error = build(&clash).expect_err("файл корня на месте страницы лендинга");
        assert!(error.contains("лёг бы на файл лендинга"), "{error}");
        let clash = Temp::new("clash-legal");
        sources(&clash);
        clash.put("stage/ru/terms/index.html", "root page");
        let error = build(&clash).expect_err("файл корня на месте юридического текста");
        assert!(error.contains("лёг бы на файл лендинга"), "{error}");
        let clash = Temp::new("clash-buy");
        sources(&clash);
        clash.put("stage/buy/index.html", "root page");
        let error = build(&clash).expect_err("файл корня на месте страницы «Купить»");
        assert!(error.contains("лёг бы на файл лендинга"), "{error}");
        let clash = Temp::new("clash-feedback");
        sources(&clash);
        clash.put("stage/en/feedback/index.html", "root page");
        let error = build(&clash).expect_err("файл корня на месте страницы отзывов");
        assert!(error.contains("лёг бы на файл лендинга"), "{error}");
    }

    /// Утверждённый текст, который не разобрался или разошёлся с переводом,
    /// останавливает сборку словами с именем файла, а не уходит на сайт.
    #[test]
    fn a_broken_legal_text_stops_the_build() {
        let broken = Temp::new("broken");
        sources(&broken);
        fs::create_dir_all(broken.0.join("stage")).expect("папка сборки");
        broken.put(
            "legal/terms.en.md",
            "# Terms\n\n**Edition.**\n\nText with *markup*.\n",
        );
        let error = build(&broken).expect_err("разметка, которой разбор не знает");
        assert!(error.contains("terms.en.md"), "{error}");

        let short = Temp::new("short");
        sources(&short);
        fs::create_dir_all(short.0.join("stage")).expect("папка сборки");
        short.put(
            "legal/privacy.hy.md",
            "# Գաղտնիություն\n\n**Խմբագրություն։**\n\nՏեքստ։\n",
        );
        let error = build(&short).expect_err("перевод без разделов");
        assert!(
            error.contains("privacy") && error.contains("разошлись"),
            "{error}"
        );

        let missing = Temp::new("missing");
        sources(&missing);
        fs::create_dir_all(missing.0.join("stage")).expect("папка сборки");
        fs::remove_file(missing.0.join("legal/privacy.ru.md")).expect("файл удаляется");
        let error = build(&missing).expect_err("нет перевода");
        assert!(error.contains("privacy.ru.md"), "{error}");

        // Прежняя редакция (задача 93) — тоже: без её файла адрес, который
        // обещают условия (п. 11), остался бы пустым.
        let earlier = Temp::new("earlier");
        sources(&earlier);
        fs::create_dir_all(earlier.0.join("stage")).expect("папка сборки");
        fs::remove_file(earlier.0.join("legal/terms.2026-11-09.hy.md")).expect("файл удаляется");
        let error = build(&earlier).expect_err("нет прежней редакции");
        assert!(error.contains("terms.2026-11-09.hy.md"), "{error}");
        assert!(
            names(&earlier.0.join("stage")).is_empty(),
            "в сайт что-то легло"
        );

        // Новая редакция условий со своими словами согласия, а страница
        // «Купить» просит прежние (задача 35): сборка останавливается,
        // и в сайт ничего не ложится.
        let edition = Temp::new("edition");
        sources(&edition);
        fs::create_dir_all(edition.0.join("stage")).expect("папка сборки");
        let (_, terms) = LEGAL
            .iter()
            .find(|(name, _)| *name == "terms.en.md")
            .expect("текст есть");
        assert!(
            terms.contains("December 24, 2026"),
            "в условиях — та редакция, что ждёт тест"
        );
        edition.put(
            "legal/terms.en.md",
            &terms.replace("December 24, 2026", "December 25, 2026"),
        );
        let error = build(&edition).expect_err("слов согласия нет в условиях");
        assert!(
            error.contains("terms.en.md") && error.contains("Key::BuyAccept"),
            "{error}"
        );
        assert!(
            names(&edition.0.join("stage")).is_empty(),
            "в сайт что-то легло"
        );
    }

    /// Вопросы лендинга по порядку (задача 134).
    const LANDING_QUESTIONS: [Key; 7] = [
        Key::LandingFaqWhere,
        Key::LandingFaqLost,
        Key::LandingFaqOffline,
        Key::LandingFaqTry,
        Key::LandingFaqKeyEnds,
        Key::LandingFaqRight,
        Key::LandingFaqAccountant,
    ];

    /// Видимые вопросы раздела «Вопросы» и ответы на них текстом, как их
    /// читает человек: без разметки, ссылки — словами, пробелы — по одному.
    fn visible_faq(section: &str) -> Vec<(String, String)> {
        // Блочный тег — граница слов, ссылка внутри абзаца — нет.
        let plain = |html: &str| {
            let mut text = String::new();
            let mut tag: Option<String> = None;
            for c in html.chars() {
                match (c, &mut tag) {
                    ('<', None) => tag = Some(String::new()),
                    ('>', Some(name)) => {
                        if !(name.starts_with("a ") || name == "/a") {
                            text.push(' ');
                        }
                        tag = None;
                    }
                    (c, Some(name)) => name.push(c),
                    (c, None) => text.push(c),
                }
            }
            let text = text
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&amp;", "&");
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        section
            .split("<details>")
            .skip(1)
            .filter_map(|item| {
                let (question, rest) = item.split_once("</summary>")?;
                let question = question.split_once("<summary>")?.1;
                let answer = rest.split_once("</details>")?.0;
                Some((plain(question), plain(answer)))
            })
            .collect()
    }

    /// «Вопросы» лендинга (задача 134): семь, каждый раскрывается без
    /// скрипта, под якорем `#faq` меню. Ответы — строки ядра, что уже есть,
    /// где они есть: карточки «Где ваши данные», слова первого экрана
    /// о ключе, списки «что даёт ключ», день сверки и оговорка подвала, — со
    /// ссылками на политику и страницу о налоге своего языка.
    #[test]
    fn the_landing_answers_the_questions_in_the_core_s_words() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let Some(faq) = piece(&html, "<section aria-labelledby=\"faq\">", "</section>") else {
                wrong.push(format!("{lang:?}: нет раздела вопросов"));
                continue;
            };
            let text = |key: Key| escape(t(lang, key));
            let questions: Vec<String> = visible_faq(faq)
                .into_iter()
                .map(|(question, _)| question)
                .collect();
            let expected: Vec<String> = LANDING_QUESTIONS
                .iter()
                .map(|&key| t(lang, key).to_owned())
                .collect();
            if questions != expected {
                wrong.push(format!("{lang:?}: вопросы {questions:?}"));
            }
            let mut need = vec![
                format!("<h2 id=\"faq\">{}</h2>", text(Key::BuyFaq)),
                format!("<p>{}</p>", text(Key::LandingDataDeviceText)),
                format!("<p>{}</p>", text(Key::LandingDataLeaves)),
                format!("<p>{}</p>", text(Key::LandingDataOrder)),
                format!(
                    "<a href=\"{}\">{}</a>",
                    Legal::Privacy.path(lang),
                    text(Key::LandingFaqPrivacyLink)
                ),
                format!("<p>{}</p>", escape(&backup_text(lang))),
                format!("<p>{}</p>", text(Key::LandingDataCloudText)),
                escape(&fill(
                    t(lang, Key::LandingFaqLostText),
                    &[t(lang, Key::WelcomeHaveBackup)],
                )),
                format!("<p>{}</p>", text(Key::LandingFaqOfflineText)),
                format!("<p>{}</p>", trial(lang)),
                format!("<p>{}</p>", text(Key::WelcomeWithoutKey)),
                format!("<p>{}</p>", text(Key::LandingFaqKeyEndsText)),
                text(Key::LicenseWithTerm),
                text(Key::LicenseAlways),
                escape(&fill(
                    t(lang, Key::LandingFaqRightText),
                    &[t(lang, Key::TaxTitle), t(lang, Key::TaxHow)],
                )),
                format!(
                    "<a href=\"{}\">{}</a>",
                    tax_path(lang),
                    text(Key::TaxPageLink)
                ),
                format!("<p>{}</p>", text(Key::LandingDisclaimer)),
                format!("<p>{}</p>", text(Key::LandingFaqAccountantText)),
            ];
            if let Some(day) = checked() {
                need.push(escape(&fill(
                    t(lang, Key::LandingRulesChecked),
                    &[&i18n::date(lang, day)],
                )));
            }
            for key in i18n::LICENSE_WITH_TERM
                .into_iter()
                .chain(i18n::LICENSE_ALWAYS)
            {
                need.push(format!("<li>{}</li>", text(key)));
            }
            for piece in need {
                if !faq.contains(&piece) {
                    wrong.push(format!("{lang:?}: в вопросах нет {piece}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Вопросы в описании для поисковиков (задача 134) — `FAQPage` рядом
    /// с программой и продавцом, и только видимые: те же вопросы по порядку
    /// и те же слова ответов, что на странице.
    #[test]
    fn the_faq_in_the_data_is_the_visible_faq() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let Some(faq) = piece(&html, "<section aria-labelledby=\"faq\">", "</section>") else {
                wrong.push(format!("{lang:?}: нет раздела вопросов"));
                continue;
            };
            let visible = visible_faq(faq);
            let data: serde_json::Value =
                serde_json::from_str(&json_ld(&html).expect("блок JSON-LD")).expect("JSON");
            let page = &data["@graph"][2];
            if page["@type"] != "FAQPage"
                || page["@id"] != format!("https://kvartik.com{}#faq", url(lang))
            {
                wrong.push(format!("{lang:?}: нет FAQPage — {page}"));
                continue;
            }
            let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
            let described: Vec<(String, String)> = page["mainEntity"]
                .as_array()
                .map(|all| {
                    all.iter()
                        .map(|item| {
                            (
                                words(item["name"].as_str().unwrap_or_default()),
                                words(item["acceptedAnswer"]["text"].as_str().unwrap_or_default()),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            if visible.len() != LANDING_QUESTIONS.len() || described != visible {
                wrong.push(format!(
                    "{lang:?}: в данных не то, что на странице:\n{described:#?}\n{visible:#?}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Все страницы для проверок меню: `every_page` и страницы заказа.
    fn every_page_with_orders() -> Vec<(String, String)> {
        let mut pages = every_page();
        pages.extend(
            Lang::ALL
                .into_iter()
                .map(|lang| (format!("{lang:?} {}", order_path(lang)), order_sample(lang))),
        );
        pages
    }

    /// Боковое меню сайта страницы `html` — без языков и «Открыть Kvartik»
    /// внизу: от `<nav class="menu"` до `<div class="menu-foot">`.
    pub(super) fn menu_tree(html: &str) -> Option<&str> {
        piece(
            html,
            "<nav class=\"menu\" id=\"menu\" popover",
            "<div class=\"menu-foot\">",
        )
    }

    /// Меню (задача 134; боковое — «Kvartik Night», задача 168, этап 4) — на
    /// каждой странице сайта: «Обзор» и разделы страницы своего языка по их
    /// якорям; «Открыть Kvartik» — внизу меню и в строке телефона, сразу
    /// в программу с языком страницы и с передачей введённого в калькулятор;
    /// ☰ строки телефона открывает панель меню, ✕ в ней закрывает. Каждый
    /// якорь на странице языка есть, и ровно один.
    #[test]
    fn the_menu_leads_to_the_sections_of_the_language_page() {
        let mut wrong = Vec::new();
        for (name, html) in every_page_with_orders() {
            let Some(lang) = Lang::ALL
                .into_iter()
                .find(|lang| html.contains(&format!("<html lang=\"{}\">", lang.code())))
            else {
                wrong.push(format!("{name}: язык страницы"));
                continue;
            };
            let Some(menu) = menu_tree(&html) else {
                wrong.push(format!("{name}: нет меню"));
                continue;
            };
            let home = url(lang);
            let mut links = vec![(home.to_owned(), t(lang, Key::SiteMenuOverview))];
            links.extend(
                MENU.iter()
                    .map(|&(id, key)| (format!("{home}#{id}"), t(lang, key))),
            );
            for (href, label) in links {
                let text = format!("><span class=\"label\">{}</span></a>", escape(label));
                if !menu.contains(&format!("<a href=\"{href}\"{text}"))
                    && !menu.contains(&format!("<a href=\"{href}\" aria-current=\"page\"{text}"))
                {
                    wrong.push(format!("{name}: в меню нет {href} «{label}»"));
                }
            }
            if !menu.contains("popovertarget=\"menu\" popovertargetaction=\"hide\"") {
                wrong.push(format!("{name}: в меню нет ✕"));
            }
            let open = format!(
                "<a class=\"button\" href=\"/app/?lang={}\" data-handoff><span class=\"label\">{}</span></a>",
                lang.code(),
                escape(t(lang, Key::LandingOpen))
            );
            let foot = piece(&html, "<div class=\"menu-foot\">", "    </nav>\n");
            if !foot.is_some_and(|foot| foot.contains(&open)) {
                wrong.push(format!("{name}: внизу меню нет «Открыть Kvartik»"));
            }
            let bar = piece(&html, "<header class=\"bar\">", "</header>");
            if !bar.is_some_and(|bar| {
                bar.contains(&open) && bar.contains("popovertarget=\"menu\" aria-label")
            }) {
                wrong.push(format!(
                    "{name}: в строке телефона нет ☰ или «Открыть Kvartik»"
                ));
            }
        }
        for lang in Lang::ALL {
            let html = sample(lang);
            for (id, _) in MENU {
                let count = html.matches(&format!(" id=\"{id}\"")).count();
                if count != 1 {
                    wrong.push(format!("{lang:?}: якорей #{id} — {count}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// В боковом меню каждой страницы — все адреса сайта своего языка (стр. 5
    /// дизайна, задача 168, этап 4): каждая страница, которую пишет сборка, —
    /// пунктом или страницей пункта с якорем, кроме прежних редакций (они —
    /// у действующей) и заказа (он — в «Купить»); каждый пункт ведёт на
    /// страницу, которая есть, и на якорь, который на ней есть, ровно один;
    /// подписка на календарь — на файл календаря своего языка. Раскрыта ровно
    /// одна группа — открытой страницы; её пункт — `aria-current`, если он
    /// есть, и только он. Путь над страницей начинается со ссылки на страницу
    /// языка.
    #[test]
    fn the_menu_holds_every_page_of_the_site() {
        let pages = every_page_with_orders();
        let by_path: std::collections::HashMap<&str, &str> = pages
            .iter()
            .filter_map(|(name, html)| Some((name.split_once(' ')?.1, html.as_str())))
            .collect();
        let mut wrong = Vec::new();
        for (name, html) in &pages {
            let Some((_, here)) = name.split_once(' ') else {
                continue;
            };
            let Some(lang) = Lang::ALL
                .into_iter()
                .find(|lang| html.contains(&format!("<html lang=\"{}\">", lang.code())))
            else {
                wrong.push(format!("{name}: язык страницы"));
                continue;
            };
            let Some(menu) = menu_tree(html) else {
                wrong.push(format!("{name}: нет меню"));
                continue;
            };
            let hrefs: Vec<&str> = menu
                .match_indices("<a href=\"")
                .filter_map(|(at, start)| {
                    let rest = &menu[at + start.len()..];
                    rest.find('"').map(|end| &rest[..end])
                })
                .collect();
            let mut reached = Vec::new();
            for href in &hrefs {
                if href.ends_with(".ics") {
                    if *href != format!("/{}", calendar::path(lang)) {
                        wrong.push(format!("{name}: календарь не своего языка — {href}"));
                    }
                    continue;
                }
                let (page, id) = href.split_once('#').unwrap_or((href, ""));
                reached.push(page);
                let Some(target) = by_path.get(page) else {
                    wrong.push(format!(
                        "{name}: пункт ведёт на страницу, которой нет, — {href}"
                    ));
                    continue;
                };
                if !target.contains(&format!("<html lang=\"{}\">", lang.code())) {
                    wrong.push(format!(
                        "{name}: пункт ведёт на страницу другого языка — {href}"
                    ));
                }
                if !id.is_empty() {
                    let count = target.matches(&format!(" id=\"{id}\"")).count();
                    if count != 1 {
                        wrong.push(format!("{name}: якорей #{id} на {page} — {count}"));
                    }
                }
            }
            for (path, page) in &by_path {
                let own = page.contains(&format!("<html lang=\"{}\">", lang.code()));
                let earlier = page.contains("<meta name=\"robots\" content=\"noindex\" />");
                if own && !earlier && !reached.contains(path) {
                    wrong.push(format!("{name}: в меню нет страницы {path}"));
                }
            }
            // У страницы на неизвестный адрес (0.0.302) своего места в меню
            // нет: ни одна группа не раскрыта.
            let open = if here.ends_with("/404.html") { 0 } else { 1 };
            if menu.matches("<details open>").count() != open {
                wrong.push(format!("{name}: раскрытых групп не {open}"));
            }
            let current: Vec<&str> = menu
                .match_indices(" aria-current=\"page\"")
                .filter_map(|(at, _)| {
                    let before = &menu[..at];
                    let start = before.rfind("<a href=\"")? + "<a href=\"".len();
                    before[start..].strip_suffix('"')
                })
                .collect();
            let expected: Vec<&str> = hrefs.iter().copied().filter(|href| *href == here).collect();
            if current != expected {
                wrong.push(format!(
                    "{name}: открытый пункт меню — {current:?}, а не {expected:?}"
                ));
            }
            let root = format!(
                "<nav class=\"crumbs\" aria-label=\"{}\"><ol><li><a href=\"{}\">kvartik.com</a></li>",
                escape(t(lang, Key::SiteCrumbs)),
                url(lang)
            );
            if !html.contains(&root) {
                wrong.push(format!("{name}: путь не начинается со страницы языка"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// «Кто делает Kvartik» (задача 134): после «Вопросов», перед подвалом,
    /// словами таблицы на своём языке и профилем автора по `https`, без
    /// реквизитов продавца — они в подвале, одной строкой.
    #[test]
    fn the_author_block_follows_the_questions() {
        assert!(
            AUTHOR.starts_with("https://www.linkedin.com/in/"),
            "{AUTHOR}"
        );
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let Some(block) = piece(
                &html,
                "<section class=\"card\" aria-labelledby=\"author\"",
                "</section>",
            ) else {
                wrong.push(format!("{lang:?}: нет блока"));
                continue;
            };
            let text = |key: Key| escape(t(lang, key));
            for piece in [
                format!("<h2 id=\"author\">{}</h2>", text(Key::LandingAuthorTitle)),
                format!("<p>{}</p>", text(Key::LandingAuthorText)),
                format!("<a href=\"{AUTHOR}\">{}</a>", text(Key::LandingAuthorLink)),
            ] {
                if !block.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            if block.contains(SELLER_TIN) {
                wrong.push(format!("{lang:?}: реквизиты продавца в блоке"));
            }
            let (Some(faq), Some(at), Some(end)) = (
                html.find("<h2 id=\"faq\">"),
                html.find("<h2 id=\"author\">"),
                html.find("</main>"),
            ) else {
                wrong.push(format!("{lang:?}: нет вопросов или конца main"));
                continue;
            };
            if !(faq < at && at < end) {
                wrong.push(format!("{lang:?}: блок не между вопросами и подвалом"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Кто подготовил страницу о налоге и руководства (задача 158): сразу
    /// под ответом каждой из двенадцати страниц — строка человека ссылкой на
    /// блок «Кто делает Kvartik» страницы своего языка (`#author`), и такой
    /// якорь там есть; `author` в JSON-LD страницы — то же имя, что в строке,
    /// и та же ссылка, без реквизитов. У остальных страниц сайта нет ни
    /// строки, ни `author`.
    #[test]
    fn the_tax_page_and_guides_name_who_prepared_them() {
        let mut wrong = Vec::new();
        // Слова человека (2026-12-07) — рукой, а не из таблицы строк.
        if t(Lang::Ru, Key::LandingAuthorByline) != "Подготовил Эрик Чолахян, автор Kvartik"
        {
            wrong.push("Ru: строка не та, что утвердил человек".to_owned());
        }
        let prepared = |lang: Lang| {
            let mut pages = vec![(tax_path(lang).to_owned(), tax_sample(lang))];
            for guide in Guide::ALL {
                pages.push((guide_path(lang, guide), guide_sample(lang, guide)));
            }
            pages
        };
        let mut with_byline = Vec::new();
        for lang in Lang::ALL {
            let link = format!("{}#author", url(lang));
            if !sample(lang).contains("<h2 id=\"author\">") {
                wrong.push(format!("{lang:?}: на странице языка нет якоря #author"));
            }
            let name = t(lang, Key::LandingAuthorName);
            let byline = t(lang, Key::LandingAuthorByline);
            if !byline.contains(name) {
                wrong.push(format!("{lang:?}: в строке нет имени {name}"));
            }
            let line = format!(
                "        <p class=\"note byline\"><a href=\"{link}\">{}</a></p>\n",
                escape(byline)
            );
            for (path, html) in prepared(lang) {
                with_byline.push(format!("{lang:?} {path}"));
                if html.matches("class=\"note byline\"").count() != 1 {
                    wrong.push(format!("{lang:?} {path}: строк автора не одна"));
                }
                let under_answer = piece(&html, "<p class=\"answer\">", "</p>\n")
                    .and_then(|answer| html.find(answer).map(|at| at + answer.len()))
                    .is_some_and(|after| html[after..].starts_with(&line));
                if !under_answer {
                    wrong.push(format!("{lang:?} {path}: нет {line:?} сразу под ответом"));
                }
                let data: serde_json::Value =
                    serde_json::from_str(&json_ld(&html).unwrap_or_default()).unwrap_or_default();
                let author = &data["@graph"][0]["author"];
                let want = serde_json::json!({
                    "@type": "Person",
                    "name": name,
                    "url": format!("https://kvartik.com{link}"),
                });
                if *author != want {
                    wrong.push(format!("{lang:?} {path}: author JSON-LD {author}"));
                }
            }
        }
        for (name, html) in every_page() {
            if with_byline.contains(&name) {
                continue;
            }
            if html.contains("byline") {
                wrong.push(format!("{name}: строка автора не на своей странице"));
            }
            let data: serde_json::Value =
                serde_json::from_str(&json_ld(&html).unwrap_or_default()).unwrap_or_default();
            let authored = data["@graph"]
                .as_array()
                .is_some_and(|nodes| nodes.iter().any(|node| node.get("author").is_some()));
            if authored {
                wrong.push(format!("{name}: author JSON-LD не на своей странице"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Оговорка о расчёте в подвале страницы для бухгалтеров — без совета
    /// сверить числа с бухгалтером: её читает сам бухгалтер (решение человека
    /// 2026-12-07). Слова до совета — те же, что у оговорки остальных
    /// страниц, а у них она прежняя, с советом.
    #[test]
    fn the_bookkeepers_page_does_not_send_them_to_a_bookkeeper() {
        // «С бухгалтером» на языке страницы — рукой, а не из таблицы строк.
        let bookkeeper = |lang: Lang| match lang {
            Lang::Am => "հաշվապահ",
            Lang::Ru => "бухгалтер",
            Lang::En => "accountant",
        };
        let disclaimer = |html: &str| {
            html.find("<footer>")
                .and_then(|at| piece(&html[at..], "<p>", "</p>"))
                .unwrap_or_default()
                .to_owned()
        };
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let own = disclaimer(&accountants_sample(lang));
            if own.contains(bookkeeper(lang)) {
                wrong.push(format!("{lang:?}: в оговорке «с бухгалтером» — {own}"));
            }
            if !own.contains("налоговая консультация")
                && !own.contains("հարկային խորհրդատվություն")
                && !own.contains("not tax advice")
            {
                wrong.push(format!(
                    "{lang:?}: в оговорке нет «не налоговая консультация» — {own}"
                ));
            }
            if own != format!("<p>{}</p>", escape(t(lang, Key::AccountantsDisclaimer))) {
                wrong.push(format!(
                    "{lang:?}: оговорка не AccountantsDisclaimer — {own}"
                ));
            }
            let words = t(lang, Key::AccountantsDisclaimer);
            let before_advice = words
                .char_indices()
                .last()
                .map_or(words, |(at, _)| &words[..at]);
            if !t(lang, Key::LandingDisclaimer).starts_with(before_advice) {
                wrong.push(format!(
                    "{lang:?}: слова до совета разошлись с LandingDisclaimer"
                ));
            }
        }
        for (name, html) in every_page() {
            let Some(lang) = Lang::ALL
                .into_iter()
                .find(|lang| html.contains(&format!("<html lang=\"{}\">", lang.code())))
            else {
                wrong.push(format!("{name}: язык страницы"));
                continue;
            };
            if name == format!("{lang:?} {}", accountants_path(lang)) {
                continue;
            }
            let general = disclaimer(&html);
            if general != format!("<p>{}</p>", escape(t(lang, Key::LandingDisclaimer)))
                || !general.contains(bookkeeper(lang))
            {
                wrong.push(format!("{name}: оговорка не прежняя — {general}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// «Где ваши данные» (задача 134): устройство, копия под паролем и папка
    /// облака по порядку, что уходит с устройства — только вопросы
    /// ИИ-помощнику, — и исходный код ссылкой на публичный репозиторий по
    /// `https`. Код открыт для чтения, а не для использования (`LICENSE`):
    /// «открытого кода» ни на одном языке.
    #[test]
    fn the_data_block_shows_the_way_and_the_source() {
        assert!(SOURCE.starts_with("https://github.com/"), "{SOURCE}");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let Some(data) = piece(
                &html,
                "<section class=\"data\" aria-labelledby=\"data\">",
                "</section>",
            ) else {
                wrong.push(format!("{lang:?}: нет блока"));
                continue;
            };
            let text = |key: Key| escape(t(lang, key));
            let steps: Vec<String> = [
                Key::LandingDataDevice,
                Key::LandingDataBackup,
                Key::LandingDataCloud,
            ]
            .iter()
            .map(|&key| format!("<li>\n            <h3>{}</h3>", text(key)))
            .collect();
            let at: Vec<Option<usize>> =
                steps.iter().map(|step| data.find(step.as_str())).collect();
            if at.iter().any(Option::is_none) || !at.windows(2).all(|pair| pair[0] < pair[1]) {
                wrong.push(format!("{lang:?}: шаги не по порядку — {at:?}"));
            }
            // Сроки копии — числами ядра: пароль раз в `CHECK_AFTER_DAYS`,
            // напоминание через `REMIND_AFTER_DAYS` — число, а за ним пробел
            // (неразрывный у слов дней) и слово.
            for days in [CHECK_AFTER_DAYS, REMIND_AFTER_DAYS] {
                if !data.contains(&format!("{days}\u{A0}")) && !data.contains(&format!("{days} ")) {
                    wrong.push(format!("{lang:?}: нет числа {days}"));
                }
            }
            for piece in [
                format!("<h2 id=\"data\">{}</h2>", text(Key::LandingDataTitle)),
                format!("<p>{}</p>", text(Key::LandingDataLeaves)),
                format!("<p>{}</p>", text(Key::LandingDataOrder)),
                format!(
                    "<a href=\"{SOURCE}\">{}</a>",
                    text(Key::LandingDataSourceLink)
                ),
            ] {
                if !data.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            let lower = data.to_lowercase();
            for open in ["open source", "открытый код", "открытым кодом", "բաց կոդ"]
            {
                if lower.contains(open) {
                    wrong.push(format!("{lang:?}: «{open}»"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Функция сайта (`crates/app/public/root/_worker.js`) — текстом: форма
    /// и страница заказа говорят с ней кодами и состояниями, и разойтись
    /// молча им нельзя. Концы строк — `\n`: копия git на Windows
    /// с `core.autocrlf` отдаёт файл с `\r\n`, и поиск `";\n"` ниже не нашёл
    /// бы конца списка (найдено 2026-12-05).
    pub(super) fn worker() -> String {
        fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/public/root/_worker.js"),
        )
        .expect("_worker.js читается")
        .replace("\r\n", "\n")
    }

    /// Строки в кавычках из куска текста: `["a", "b"]` — `a`, `b`.
    pub(super) fn quoted(text: &str) -> Vec<String> {
        text.split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect()
    }

    /// Форма заказа на «Купить» (задача 90, сессия 3): спрятана до ответа
    /// функции сайта, шлёт то, что та берёт, — ՀՎՀՀ, тариф, места от 10 до 100
    /// с суммами ядра, ключ продления и согласие словами условий, — а на
    /// каждый код ответа функции у неё есть слова. Код без своих слов ушёл
    /// бы в «другое», и покупатель с неверным ключом продления прочёл бы
    /// «попробуйте позже».
    #[test]
    fn the_order_form_sends_what_the_server_takes_and_names_every_refusal() {
        let whole = worker();
        // Коды заказов — до раздела учётной записи покупателя (задача 179):
        // её отказы называет страница учётной записи (`account.rs`), а не форма
        // «Купить».
        let worker = whole
            .split("// --- Учётная запись покупателя")
            .next()
            .unwrap_or_default();
        let codes: Vec<String> = worker
            .split("{ error: \"")
            .skip(1)
            .filter_map(|rest| rest.split_once('"').map(|(code, _)| code.to_owned()))
            .collect();
        assert!(
            codes.len() > 10,
            "коды ответов функции не нашлись: {codes:?}"
        );
        // Отказ разбора заказа — словом, которое он возвращает (`orderFrom`):
        // у ՀՎՀՀ ключа, ՀՎՀՀ чека, ключа продления и редакции — свои слова.
        let parsed: Vec<String> = worker
            .split_once("export function orderFrom(")
            .and_then(|(_, rest)| rest.split_once("\n}\n"))
            .map(|(body, _)| body)
            .unwrap_or_default()
            .split("return \"")
            .skip(1)
            .filter_map(|rest| rest.split_once('"').map(|(code, _)| code.to_owned()))
            .collect();
        for code in ["tin", "buyer_tin", "renew", "terms"] {
            assert!(
                parsed.iter().any(|one| one == code),
                "разбор заказа не отказывает «{code}»: {parsed:?}"
            );
        }
        let codes: Vec<String> = codes.into_iter().chain(parsed).collect();
        // Коды, которых форма не может вызвать или которые — «другое»: не
        // тот метод, не своя страница, тело больше предела или не JSON,
        // поля, которые форма ставит сама, база.
        let other = [
            "method",
            "cross-site",
            "too large",
            "json",
            "plan",
            "seats",
            "lang",
            "storage",
            "not found",
        ];
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = buy_sample(lang);
            let Some(start) = html.find("<form class=\"order\"") else {
                wrong.push(format!("{lang:?}: нет формы заказа"));
                continue;
            };
            let form = &html[start..start + html[start..].find("</form>").expect("конец формы")];
            if !form.contains(&format!(
                "hidden novalidate data-lang=\"{}\" data-terms=\"2026-12-01\"",
                lang.code()
            )) {
                wrong.push(format!(
                    "{lang:?}: форма не спрятана или без языка и редакции"
                ));
            }
            for name in [
                "<input name=\"tin\"",
                "<input type=\"checkbox\" name=\"business\"",
                "<label class=\"field\" data-buyer hidden>",
                "<input name=\"buyer_tin\"",
                "<input type=\"radio\" name=\"plan\" value=\"standard\" data-sum=\"",
                "<input type=\"radio\" name=\"plan\" value=\"pro\"",
                "<select name=\"seats\">",
                "<textarea name=\"renew\"",
                "<input type=\"checkbox\" name=\"accept\"",
            ] {
                if !form.contains(name) {
                    wrong.push(format!("{lang:?}: нет поля {name}"));
                }
            }
            if !form.contains(&format!("<span>{}</span>", escape(t(lang, Key::BuyAccept)))) {
                wrong.push(format!("{lang:?}: согласие — не словами условий"));
            }
            let options = form.matches("<option value=\"").count();
            if options != usize::from(MAX_SEATS - PRO_SEATS + 1) {
                wrong.push(format!("{lang:?}: мест на выбор {options}"));
            }
            // У «Стандарта» и у каждого числа мест — сумма ядра для «К оплате»
            // (задача 173): та же, что в словах выбора.
            let standard = format!(
                "value=\"standard\" data-sum=\"{}\" checked",
                escape(&i18n::money(lang, PRICE))
            );
            if !form.contains(&standard) {
                wrong.push(format!("{lang:?}: нет {standard}"));
            }
            for seats in [PRO_SEATS, 25, MAX_SEATS] {
                let sum = Money::new(per_ip().minor() * i64::from(seats), Currency::Amd);
                let option = format!(
                    "<option value=\"{seats}\" data-sum=\"{}\">{}</option>",
                    escape(&i18n::money(lang, sum)),
                    escape(&fill(
                        t(lang, Key::BuyFormSeatsOption),
                        &[&seats.to_string(), &i18n::money(lang, sum)]
                    ))
                );
                if !form.contains(&option) {
                    wrong.push(format!("{lang:?}: нет {option}"));
                }
            }
            let named: Vec<&str> = form
                .split("data-problem=\"")
                .skip(1)
                .filter_map(|rest| rest.split_once('"').map(|(codes, _)| codes))
                .flat_map(|codes| codes.split('|'))
                .collect();
            for code in &codes {
                if !named.contains(&code.as_str()) && !other.contains(&code.as_str()) {
                    wrong.push(format!(
                        "{lang:?}: у кода «{code}» функции нет слов на форме"
                    ));
                }
            }
            for code in ["accept", "other"] {
                if !named.contains(&code) {
                    wrong.push(format!("{lang:?}: нет слов «{code}»"));
                }
            }
            if !html.contains("<button class=\"button\" type=\"submit\" form=\"order\" disabled") {
                wrong.push(format!("{lang:?}: кнопка оплаты не выключена"));
            }
            if !html.contains(&format!(
                "<p class=\"hint\" id=\"pay-now\">{}</p>",
                escape(t(lang, Key::BuyCardNow))
            )) {
                wrong.push(format!("{lang:?}: нет слов для открытой оплаты"));
            }
            for template in ["<template id=\"mine\">", "<template id=\"mine-pro\">"] {
                if !html.contains(template) {
                    wrong.push(format!("{lang:?}: нет шаблона {template}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Подтверждение ՀՎՀՀ перед оплатой (задача 147): на каждом языке в форме
    /// заказа — спрятанный блок со словами таблицы строк, пустым местом для
    /// номера (его вставляет скрипт текстом), на кого чек — обеими строками,
    /// спрятанными, — и двумя кнопками, которые форму
    /// не отправляют сами (`type="button"`): отправка мимо подтверждения
    /// унесла бы опечатку в ключ. Слов в скрипте нет — и слов этого блока тоже.
    #[test]
    fn the_order_form_asks_to_confirm_the_tin() {
        let script = include_str!("../../app/site/landing.js");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = buy_sample(lang);
            let Some(start) = html.find("<form class=\"order\"") else {
                wrong.push(format!("{lang:?}: нет формы заказа"));
                continue;
            };
            let form = &html[start..start + html[start..].find("</form>").expect("конец формы")];
            let Some(at) = form.find("<div class=\"confirm\" data-confirm hidden>") else {
                wrong.push(format!("{lang:?}: нет спрятанного подтверждения"));
                continue;
            };
            // До своего `</div>` — по отступу: внутри блока есть вложенный.
            let block = &form[at..at
                + form[at..]
                    .find("\n            </div>")
                    .expect("конец блока")];
            if !block.contains("data-confirm-tin></p>") {
                wrong.push(format!("{lang:?}: место номера не пустое"));
            }
            if !block.contains(&receipt_for(lang, "", "                "))
                || !block.contains("order-confirm-hint order-confirm-receipt\"")
            {
                wrong.push(format!("{lang:?}: подтверждение не говорит, на кого чек"));
            }
            for key in [
                Key::BuyConfirmWhat,
                Key::BuyConfirmHint,
                Key::BuyConfirmYes,
                Key::BuyConfirmFix,
            ] {
                let words = escape(t(lang, key));
                if !block.contains(&words) {
                    wrong.push(format!("{lang:?}: нет слов {key:?}"));
                }
                if script.contains(t(lang, key)) {
                    wrong.push(format!("{lang:?}: слова {key:?} — в скрипте"));
                }
            }
            for button in [
                "<button class=\"button\" type=\"button\" data-confirm-yes",
                "<button class=\"button secondary\" type=\"button\" data-confirm-fix",
            ] {
                if !block.contains(button) {
                    wrong.push(format!("{lang:?}: нет кнопки {button}"));
                }
            }
            if block.matches("<button").count() != 2 {
                wrong.push(format!("{lang:?}: кнопок в подтверждении не две"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Похоже на опечатку в ՀՎՀՀ (решение человека 2026-12-25): под каждым из
    /// двух номеров подтверждения — своё предупреждение словами таблицы строк,
    /// спрятанное, пока скрипт не сверит последнюю цифру. Оба — внутри блоков,
    /// на которые ссылается `aria-describedby` кнопки с фокусом: сама ссылка на
    /// спрятанный абзац прочла бы его диктором и без опечатки. Сервер
    /// о предупреждении не знает: формулы в `_worker.js` нет.
    #[test]
    fn the_confirmation_warns_of_a_mistyped_tin_under_its_number() {
        let script = include_str!("../../app/site/landing.js");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = buy_sample(lang);
            let part = |id: &str| -> String {
                let at = html.find(&format!("id=\"{id}\"")).unwrap_or_default();
                let end = html[at..]
                    .find("\n              </div>")
                    .unwrap_or_default();
                html[at..at + end].to_owned()
            };
            for (id, number, typo, key) in [
                (
                    "order-confirm-key",
                    "data-confirm-tin",
                    "tin",
                    Key::BuyTypoTin,
                ),
                (
                    "order-confirm-receipt",
                    "data-receipt-tin",
                    "buyer_tin",
                    Key::BuyTypoBuyerTin,
                ),
            ] {
                let words = escape(t(lang, key));
                let line = format!("<p class=\"warning\" data-typo=\"{typo}\" hidden>{words}</p>");
                let block = part(id);
                match (block.find(number), block.find(&line)) {
                    (Some(number), Some(line)) if number < line => {}
                    _ => wrong.push(format!("{lang:?}: в «{id}» под номером нет {key:?}")),
                }
                if html.matches(&line).count() != 1 {
                    wrong.push(format!("{lang:?}: {key:?} на странице не один раз"));
                }
                if script.contains(t(lang, key)) {
                    wrong.push(format!("{lang:?}: слова {key:?} — в скрипте"));
                }
            }
            if !html.contains(
                "data-confirm-yes aria-describedby=\"order-confirm-what order-confirm-key order-confirm-hint order-confirm-receipt\"",
            ) {
                wrong.push(format!("{lang:?}: кнопка с фокусом не читает оба номера"));
            }
        }
        if worker().contains("mistyped") || worker().contains("typo") {
            wrong.push("сервер знает о предупреждении".to_owned());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Страница заказа после оплаты (задача 90, сессия 3): на каждом языке,
    /// по своему адресу, не для поиска, с блоком на каждое состояние заказа,
    /// которое отдаёт функция сайта (`STATES`), — скрипт (`STATES`
    /// в `site/landing.js`) ведёт каждое к блоку, который в разметке есть, —
    /// с ключом, «Скопировать», ссылками на чек и «чек ждёт налоговую», и как
    /// вернуться к ключу: адрес, «Купить» этого браузера и письмо продавцу.
    #[test]
    fn the_order_page_knows_every_state_of_the_server() {
        let worker = worker();
        let start = worker
            .find("\nconst STATES = [")
            .expect("STATES в _worker.js");
        let line = &worker[start..start + worker[start..].find(";\n").expect("конец STATES")];
        let mut states = quoted(line);
        for list in ["OPEN", "UNPAID"] {
            let at = worker
                .find(&format!("\nconst {list} = ["))
                .expect("список в _worker.js");
            let rest = &worker[at..];
            states.extend(quoted(&rest[..rest.find(";\n").expect("конец списка")]));
        }
        assert!(states.len() >= 10, "{states:?}");
        let script = include_str!("../../app/site/landing.js");
        let at = script
            .find("const STATES = {")
            .expect("STATES в landing.js");
        let map = &script[at..at + script[at..].find("};").expect("конец STATES")];
        let views_at = script.find("const VIEWS = [").expect("VIEWS в landing.js");
        let views = quoted(
            &script[views_at..views_at + script[views_at..].find("];").expect("конец VIEWS")],
        );
        let mut wrong = Vec::new();
        for state in &states {
            let Some(view) = map
                .split(&format!("{state}: \""))
                .nth(1)
                .and_then(|rest| rest.split('"').next())
            else {
                wrong.push(format!("состоянию {state} нет блока в landing.js"));
                continue;
            };
            if !views.iter().any(|one| one == view) {
                wrong.push(format!("блока {view} нет в VIEWS"));
            }
        }
        for lang in Lang::ALL {
            let html = order_sample(lang);
            let text = |key: Key| escape(t(lang, key));
            for view in views.iter().map(String::as_str).chain([
                "key-wait",
                "key",
                "receipt-wait",
                "receipt-stuck",
                "receipt",
            ]) {
                if !html.contains(&format!("data-show=\"{view}\"")) {
                    wrong.push(format!("{lang:?}: нет блока {view}"));
                }
            }
            for piece in [
                "<meta name=\"robots\" content=\"noindex\" />".to_owned(),
                format!("<h1>{}</h1>", text(Key::OrderTitle)),
                format!(
                    "<link rel=\"canonical\" href=\"{SITE}{}\" />",
                    order_path(lang)
                ),
                format!(
                    "<p data-show=\"receipt-wait\">{}</p>",
                    text(Key::OrderReceiptWait)
                ),
                format!(
                    "<p data-show=\"receipt-stuck\" hidden>{}</p>",
                    linked(
                        t(lang, Key::OrderReceiptStuck),
                        &format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>")
                    )
                ),
                format!("<span class=\"label\">{}</span>", text(Key::OrderReceipt)),
                format!(
                    "<span class=\"label\">{}</span>",
                    text(Key::OrderReceiptPdf)
                ),
                format!("<span class=\"label\">{}</span>", text(Key::LicenseCopy)),
                format!(
                    "<p class=\"note\" data-test hidden>{}</p>",
                    text(Key::OrderTestKey)
                ),
                "<template id=\"what\">".to_owned(),
                "<template id=\"what-pro\">".to_owned(),
                "<span data-tin></span>".to_owned(),
                "<span data-seats></span>".to_owned(),
                "rel=\"noopener noreferrer\"".to_owned(),
                format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>"),
                format!("<a href=\"{}\">{}</a>", buy_path(lang), text(Key::BuyLink)),
                format!("<li>{}</li>", text(Key::OrderKeepAddress)),
                receipt_for(lang, "", "          "),
            ] {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// На кого чек (задача 90, поле ՀՎՀՀ покупателя): на каждом языке — две
    /// строки словами таблицы, обе спрятаны, место номера одно и пустое, а
    /// скрипт знает те же две и слов в нём нет. В форме флажок и поле стоят
    /// под ՀՎՀՀ ключа, во втором шаге, с пустым полем и снятым флажком:
    /// включает его скрипт, когда у ключа есть ՀՎՀՀ.
    #[test]
    fn the_receipt_goes_to_the_tin_or_to_a_person() {
        let script = include_str!("../../app/site/landing.js");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let lines = receipt_for(lang, "", "");
            let (before, after) = t(lang, Key::OrderReceiptTin)
                .split_once("{}")
                .expect("место номера");
            let expected = format!(
                "<p data-receipt-for=\"tin\" hidden>{}<span data-receipt-tin></span>{}</p>\n<p data-receipt-for=\"person\" hidden>{}</p>\n",
                escape(before),
                escape(after),
                escape(t(lang, Key::OrderReceiptPerson))
            );
            if lines != expected {
                wrong.push(format!("{lang:?}: {lines}"));
            }
            let html = buy_sample(lang);
            let at = |what: &str| html.find(what).unwrap_or(usize::MAX);
            let (tin, business, buyer, renew) = (
                at("<input name=\"tin\""),
                at("name=\"business\" autocomplete=\"off\" /> <span>"),
                at("<label class=\"field\" data-buyer hidden>"),
                at("<textarea name=\"renew\""),
            );
            if !(tin < business && business < buyer && buyer < renew && renew < usize::MAX) {
                wrong.push(format!("{lang:?}: чек — не под ՀՎՀՀ ключа"));
            }
            for key in [
                Key::BuyFormBusiness,
                Key::BuyFormBuyerTin,
                Key::BuyFormBuyerTinHint,
                Key::BuyProblemBuyerTin,
            ] {
                if !html.contains(&escape(t(lang, key))) {
                    wrong.push(format!("{lang:?}: на «Купить» нет слов {key:?}"));
                }
            }
            for key in [Key::OrderReceiptPerson, Key::BuyFormBusiness] {
                if script.contains(t(lang, key)) {
                    wrong.push(format!("{lang:?}: слова {key:?} — в скрипте"));
                }
            }
        }
        for whom in ["\"person\"", "\"tin\"", "receiptFor(confirm, buyer)"] {
            if !script.contains(whom) {
                wrong.push(format!("скрипт не знает {whom}"));
            }
        }
        // ՀՎՀՀ подарочного ключа чеку не годится, как и ключу.
        assert_eq!(kvartik_core::license::NO_TIN, "0".repeat(8));
        if !script.contains("/^(?!0{8})\\d{8}$/") {
            wrong.push("скрипт берёт в чек восемь нулей".to_owned());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// День редакции условий для формы — из строки редакции русского текста.
    #[test]
    fn the_terms_edition_day_comes_from_the_russian_text() {
        let terms: Vec<(Lang, legal::Doc)> = Lang::ALL
            .into_iter()
            .map(|lang| {
                let name = legal::file_name(Legal::Terms, lang, None);
                let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../docs/legal")
                    .join(&name);
                let text = fs::read_to_string(&path).expect("условия читаются");
                (
                    lang,
                    legal::parse(&name, &text).expect("условия разбираются"),
                )
            })
            .collect();
        let day = edition_day(Legal::Terms, &terms).expect("день редакции");
        assert_eq!(day.len(), 10, "{day}");
        assert!(
            worker().contains(&format!("\nconst TERMS = \"{day}\";")),
            "TERMS функции — не {day}"
        );
        let broken = vec![(
            Lang::Ru,
            legal::Doc {
                title: String::new(),
                blocks: vec![legal::Block::Edition("Редакция без дня".to_owned())],
            },
        )];
        assert!(edition_day(Legal::Terms, &broken).is_err());
    }

    /// Раздел руководства подачи с якорем `id` — от его заголовка до
    /// следующего.
    fn filing_section(html: &str, id: &str) -> String {
        let start = format!("<h2 id=\"{id}\">");
        let Some(at) = html.find(&start) else {
            return String::new();
        };
        let rest = &html[at + start.len()..];
        let end = rest
            .find("<h2 id=")
            .or_else(|| rest.find("<p class=\"hint\">"))
            .unwrap_or(rest.len());
        rest[..end].to_owned()
    }

    /// Руководство подачи (задача 156): ответ сверху называет дни срока
    /// файла правил, номера строк полей — из записи формы, у каждого
    /// правила — акт ссылкой на arlis.am и день сверки (электронная подача
    /// и подпись, поля формы, срок уплаты, единый счёт), налог примера на
    /// снимке — ставка строки высоких технологий по правилам дня снимков,
    /// день снимков и что это не страница ՊԵԿ — на месте, минут подачи нет
    /// (их ещё не мерили), а шагов — семь и раздел для тех, у кого бухгалтер.
    #[test]
    fn the_filing_guide_takes_every_number_from_the_core() {
        let all = rules::armenia();
        let day = checked().expect("правила сверены");
        let found = filing(all, day).expect("правила формы и срока есть");
        let rate = rates_on(all, CABINET_DAY)
            .find(|rate| rate.kind == IncomeKind::HighTech)
            .expect("ставка высоких технологий на день снимков");
        assert_eq!(
            rate.rate.of(FILING_INCOME),
            FILING_TAX,
            "налог на снимках не по ставке правил"
        );
        assert_eq!(
            (
                found.high_tech,
                found.form.total.as_str(),
                found.form.turnover.as_str()
            ),
            ("19", "22", "27"),
            "номера строк формы сменились — снимки кабинета и подписи устарели"
        );
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::File);
            let days = turnover_days(lang, all, day).expect("дни срока");
            let money = |drams| i18n::money(lang, Money::new(drams, Currency::Amd));
            let checked_on = |date: Date| {
                escape(&fill(
                    t(lang, Key::TaxPageChecked),
                    &[&i18n::date(lang, date)],
                ))
            };
            let answer = piece(&html, "<p class=\"answer\">", "</p>").unwrap_or_default();
            if !answer.contains(&escape(&days)) {
                wrong.push(format!("{lang:?}: в ответе нет дней срока «{days}»"));
            }
            for (id, source, what) in [
                ("before", &filing_sources().efiling, "электронная подача"),
                ("fields", &found.form.source, "поля формы"),
                ("send", &filing_sources().efiling, "подпись и отправка"),
                ("pay", found.due, "срок уплаты"),
                ("pay", &filing_sources().account, "единый счёт"),
            ] {
                let section = filing_section(&html, id);
                if !section.contains(&source_links(source))
                    || !section.contains(&checked_on(source.checked))
                {
                    wrong.push(format!("{lang:?}: у раздела «{what}» нет источника"));
                }
            }
            // Совет платить днём — с часом ядра (решение человека 2026-12-11).
            if !filing_section(&html, "pay").contains(PAY_BEFORE) {
                wrong.push(format!("{lang:?}: в шаге уплаты нет часа ядра"));
            }
            let fields = filing_section(&html, "fields");
            for row in ["19", "22", "27"] {
                if !fields.contains(row) {
                    wrong.push(format!("{lang:?}: в полях нет строки {row}"));
                }
            }
            let income = escape(&fill(
                t(lang, Key::GuideFileShotIncome),
                &[
                    &money(FILING_INCOME),
                    &i18n::percent(lang, i64::from(rate.rate.hundredths())),
                    &money(FILING_TAX),
                ],
            ));
            let report = escape(&fill(
                t(lang, Key::GuideFileShotReport),
                &[&money(FILING_INCOME), &money(FILING_TAX)],
            ));
            for (want, what) in [
                (income, "подпись строки 19"),
                (report, "подпись экрана Kvartik"),
                (escape(t(lang, Key::GuideFileNotSrc)), "не страница ՊԵԿ"),
                (
                    escape(&fill(
                        t(lang, Key::GuideFileShotsDay),
                        &[&i18n::date(lang, CABINET_DAY)],
                    )),
                    "день снимков",
                ),
                (
                    escape(&fill(t(lang, Key::TaxPageLead), &[&i18n::date(lang, day)])),
                    "день сверки правил",
                ),
            ] {
                if !html.contains(&want) {
                    wrong.push(format!("{lang:?}: нет — {what}"));
                }
            }
            let steps = html.matches("<h2 id=").count();
            if steps != 8 || filing_section(&html, "accountant").is_empty() {
                wrong.push(format!(
                    "{lang:?}: разделов {steps}, а не семь шагов и бухгалтер"
                ));
            }
            let lower = html.to_lowercase();
            if ["минут", "minute", "րոպե"]
                .iter()
                .any(|word| lower.contains(word))
            {
                wrong.push(format!("{lang:?}: минуты подачи до замера"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Шаг 5 руководства подачи говорит о файле для формы 286 и о сверке
    /// (задача 157, решение человека 2026-12-17): кнопка — словами окна,
    /// начало имени файла и день сверки окна загрузки — из ядра, а после
    /// слов о файле — сверить числа и только потом «Գրանցել».
    #[test]
    fn the_filing_guide_offers_the_file_and_the_check() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::File);
            let fields = filing_section(&html, "fields");
            let button = escape(t(lang, Key::ReportFile));
            let check = escape(t(lang, Key::GuideFileXmlCheck));
            for (want, what) in [
                (button.clone(), "кнопка словами окна"),
                (escape(form286::FILE_PREFIX), "начало имени файла"),
                (
                    escape(&i18n::date(lang, form286::CHECKED)),
                    "день сверки окна загрузки",
                ),
                (check.clone(), "сверка до «Գրանցել»"),
            ] {
                if !fields.contains(&want) {
                    wrong.push(format!("{lang:?}: в шаге 5 нет — {what}"));
                }
            }
            if let (Some(file), Some(after)) = (fields.find(&button), fields.find(&check))
                && file > after
            {
                wrong.push(format!("{lang:?}: сверка стоит раньше слов о файле"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Раздел «Если расчёт подаёт бухгалтер» руководства подачи говорит, что
    /// бухгалтеру можно отправить и текст «Скопировать всё», и файл для
    /// формы 286 (решение человека 2026-12-20): обе кнопки — словами окна,
    /// на каждом языке. Провалы — списком в конце.
    #[test]
    fn the_filing_guide_sends_the_file_to_the_accountant() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::File);
            let accountant = filing_section(&html, "accountant");
            let line = escape(&fill(
                t(lang, Key::GuideFileAccountantFile),
                &[t(lang, Key::ReportCopyAll), t(lang, Key::ReportFile)],
            ));
            // Абзацем страницы, а не текстом где-то в разметке.
            for (want, what) in [
                (format!("<p>{line}</p>"), "строка о тексте и файле абзацем"),
                (
                    escape(t(lang, Key::ReportCopyAll)),
                    "«Скопировать всё» словами окна",
                ),
                (
                    escape(t(lang, Key::ReportFile)),
                    "кнопка файла словами окна",
                ),
            ] {
                if !accountant.contains(&want) {
                    wrong.push(format!("{lang:?}: в разделе бухгалтера нет — {what}"));
                }
            }
            if filing_section(&html, "fields").contains(&line) {
                wrong.push(format!("{lang:?}: строка бухгалтера — в шаге 5"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Снимки руководства подачи (задача 156): каждый снимок кабинета —
    /// с описанием и подписью своего языка, телефоном и полным файлом
    /// в `srcset`, размером, по мере прокрутки и ссылкой на полный файл;
    /// экран Kvartik — тоже, а армянские имена кнопок в подписях — как
    /// на экране, в кавычках языка страницы.
    #[test]
    fn the_filing_guide_shows_every_shot_captioned() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::File);
            for ((name, caption, alt), (full, phone)) in CABINET.iter().zip(&MEDIA_SAMPLE.cabinet) {
                let figure = html
                    .find(&format!("<a href=\"/{}\">", full.url))
                    .map(|at| &html[at..at + html[at..].find("</figure>").unwrap_or(0)])
                    .unwrap_or("");
                let words = if *caption == Key::GuideFileShotIncome {
                    // Подпись с числами — проверяет тест чисел.
                    String::new()
                } else {
                    escape(t(lang, *caption))
                };
                for (ok, what) in [
                    (!figure.is_empty(), "нет снимка со ссылкой на полный файл"),
                    (
                        figure.contains(&format!(
                            " srcset=\"/{} {}w, /{} {}w\"",
                            phone.url, phone.width, full.url, full.width
                        )),
                        "нет srcset телефона и полного",
                    ),
                    (
                        figure.contains(&format!(
                            "width=\"{}\" height=\"{}\"",
                            full.width, full.height
                        )),
                        "нет размера",
                    ),
                    (figure.contains("loading=\"lazy\""), "качается сразу"),
                    (
                        figure.contains(&format!("alt=\"{}\"", escape(t(lang, *alt)))),
                        "нет описания",
                    ),
                    (figure.contains(&words), "нет подписи"),
                ] {
                    if !ok {
                        wrong.push(format!("{lang:?} {name}: {what}"));
                    }
                }
            }
            if !html.contains(&format!(
                "<img src=\"/{}\" width=\"720\" height=\"1560\" alt=\"{}\" loading=\"lazy\"",
                MEDIA_SAMPLE.report.url,
                escape(t(lang, Key::GuideFileShotReportAlt))
            )) {
                wrong.push(format!("{lang:?}: нет снимка экрана Kvartik"));
            }
            // Кнопки кабинета — армянскими словами, как на экране: человек
            // ищет их там.
            for button in ["«Գրանցել»", "«Այո»", "«Նախալրացման տեղեկատվություն»"]
            {
                let button = match lang {
                    Lang::En => button.replace('«', "“").replace('»', "”"),
                    Lang::Ru | Lang::Am => button.to_owned(),
                };
                if !html.contains(&button) {
                    wrong.push(format!("{lang:?}: нет кнопки {button}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Файлы снимков в папке медиа сайта (задачи 119 и 156) — все, что
    /// называют страницы, и WebP: сборка без них не пройдёт, а здесь это
    /// видно без Trunk. Кабинет — не шире 800 точек (оригиналы 800, их не
    /// растягивают), у телефона — 360, и он не шире полного.
    #[test]
    fn the_media_folder_has_every_shot() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../app/site")
            .join(MEDIA);
        let (_, pages) = media(&dir).expect("медиа сайта читаются");
        let mut wrong = Vec::new();
        for (lang, page) in &pages {
            for ((name, _, _), (full, phone)) in CABINET.iter().zip(&page.cabinet) {
                if full.width > 800 || phone.width != 360 || phone.width > full.width {
                    wrong.push(format!(
                        "{lang:?} {name}: {}×{} и {}×{}",
                        full.width, full.height, phone.width, phone.height
                    ));
                }
            }
            for ((name, _, _, screen), (full, phone)) in PAYING.iter().zip(&page.paying) {
                let most = match screen {
                    Screen::Desktop => 800,
                    Screen::Phone => 540,
                };
                if full.width > most || phone.width != 360 || phone.width > full.width {
                    wrong.push(format!(
                        "{lang:?} pay-{name}: {}×{} и {}×{}",
                        full.width, full.height, phone.width, phone.height
                    ));
                }
            }
            if page.paying.len() != PAYING.len() {
                wrong.push(format!("{lang:?}: снимков уплаты {}", page.paying.len()));
            }
            if page.report.width != 720 || page.report.height != 1560 {
                wrong.push(format!(
                    "{lang:?}: экран Kvartik {}×{}, а не телефон 360 точек",
                    page.report.width, page.report.height
                ));
            }
            if page.settle.width != 720 || page.settle.height != 1560 {
                wrong.push(format!(
                    "{lang:?}: карточка акта {}×{}, а не телефон 360 точек",
                    page.settle.width, page.settle.height
                ));
            }
            for ((name, step, _, _), (full, phone)) in SETTLING.iter().zip(&page.settling) {
                if full.width > 800 || phone.width != 360 || phone.width > full.width {
                    wrong.push(format!(
                        "{lang:?} einvoice-{name} ({step}): {}×{} и {}×{}",
                        full.width, full.height, phone.width, phone.height
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство подачи открывают программа (экран «Числа для расчёта»
    /// и шаг «Подача расчёта» — по `release::filing_path`), карточка
    /// страницы о налоге на лендинге, сроки страницы о налоге и подвал
    /// каждой страницы — по адресу, где сборка его пишет.
    #[test]
    fn every_link_leads_to_the_filing_guide() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let path = guide_path(lang, Guide::File);
            if path != kvartik_core::release::filing_path(lang) {
                wrong.push(format!(
                    "{lang:?}: программа ведёт на {}, а страница — {path}",
                    kvartik_core::release::filing_path(lang)
                ));
            }
            if guide_name(lang, Guide::File, checked()).is_none() {
                wrong.push(format!("{lang:?}: страницы руководства нет"));
            }
            let link = format!("href=\"{path}\"");
            for (page, html) in [("лендинг", sample(lang)), ("о налоге", tax_sample(lang))]
            {
                if html.matches(&link).count() < 2 {
                    wrong.push(format!(
                        "{lang:?}: у страницы «{page}» нет кнопки и подвала"
                    ));
                }
            }
        }
        for (page, html) in every_page() {
            let lang = Lang::ALL
                .into_iter()
                .find(|lang| page.starts_with(&format!("{lang:?} ")))
                .expect("язык страницы");
            if !html.contains(&format!("href=\"{}\"", guide_path(lang, Guide::File))) {
                wrong.push(format!("{page}: в подвале нет руководства подачи"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство уплаты (задача 163): ответ сверху называет дни срока
    /// файла правил и единый счёт ядра; у шагов с правилом — акт ссылкой
    /// и день сверки: срок — запись `turnover_due`, ՀՎՀՀ — ст. 18, ч. 5–6
    /// с новостью ՊԵԿ, другие долги — ст. 325, день уплаты — ст. 18, ч. 4
    /// (главная статья, решение человека 2026-12-11); счёт — в каждом шаге,
    /// где его вписывают или сверяют, комиссия и час кабинета — из
    /// постоянных; что это не страница ՊԵԿ и день снимков — на месте, шагов
    /// семь, а у поля ՀՎՀՀ нет «обязательно» от нас (решение человека: только
    /// словами ՊԵԿ и закона).
    #[test]
    fn the_paying_guide_takes_every_number_from_the_core() {
        let all = rules::armenia();
        let day = checked().expect("правила сверены");
        let due = paying(all, day).expect("запись срока есть");
        let sources = paying_sources();
        assert_eq!(
            (
                sources.day.article.as_str(),
                sources.payer.article.as_str(),
                sources.debts.article.as_str()
            ),
            (
                "հոդված 18, մաս 4",
                "հոդված 18, մաս 5, կետեր 1, 2; մաս 6",
                "հոդված 325, մասեր 5, 6"
            ),
            "статьи страницы — решение человека 2026-12-11: сменились — сверить слова"
        );
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Pay);
            let days = turnover_days(lang, all, day).expect("дни срока");
            let checked_on = |date: Date| {
                escape(&fill(
                    t(lang, Key::TaxPageChecked),
                    &[&i18n::date(lang, date)],
                ))
            };
            let answer = piece(&html, "<p class=\"answer\">", "</p>").unwrap_or_default();
            if !answer.contains(&escape(&days)) || !answer.contains(UNIFIED_ACCOUNT) {
                wrong.push(format!("{lang:?}: в ответе нет дней срока или счёта"));
            }
            // Совет «хотя бы за рабочий день до срока и днём, до …» — с часом
            // ядра и в ответе, и в шаге «Когда» (решение человека 2026-12-11).
            if !answer.contains(PAY_BEFORE)
                || filing_section(&html, "when").matches(PAY_BEFORE).count() != 2
            {
                wrong.push(format!("{lang:?}: совет платить днём — без часа ядра"));
            }
            // Счёт в Fastbank человек вписывает сам: поле пустое, а «ставит
            // само» было ошибкой страницы (решение человека 2026-12-11).
            let bank = filing_section(&html, "bank").to_lowercase();
            if ["ставит сам", "fills in", "լրացնում է ինքը"]
                .iter()
                .any(|word| bank.contains(word))
            {
                wrong.push(format!("{lang:?}: счёт будто ставит приложение"));
            }
            for (id, source, what) in [
                ("amount", due, "срок уплаты"),
                ("account", &sources.payer, "поле ՀՎՀՀ"),
                ("account", &sources.debts, "другие долги"),
                ("when", &sources.day, "день уплаты"),
            ] {
                let section = filing_section(&html, id);
                if !section.contains(&source_links(source))
                    || !section.contains(&checked_on(source.checked))
                {
                    wrong.push(format!("{lang:?}: у раздела «{what}» нет источника"));
                }
            }
            if !filing_section(&html, "account")
                .contains("href=\"https://www.src.am/am/getNews/1154\"")
            {
                wrong.push(format!("{lang:?}: нет новости ՊԵԿ о поле ՀՎՀՀ"));
            }
            for id in ["account", "cabinet", "bank", "other"] {
                if !filing_section(&html, id).contains(UNIFIED_ACCOUNT) {
                    wrong.push(format!("{lang:?}: в разделе {id} нет счёта"));
                }
            }
            let cabinet = filing_section(&html, "cabinet");
            if !cabinet.contains(&escape(&i18n::percent(lang, PAY_CABINET_FEE)))
                || !cabinet.contains(PAY_BEFORE)
                || !filing_section(&html, "when").contains(PAY_BEFORE)
            {
                wrong.push(format!(
                    "{lang:?}: комиссия или час кабинета не из постоянных"
                ));
            }
            // Комиссия — сверху (решение человека 2026-12-11): налог снимка
            // и сумма к списанию — в шаге 4 и в подписи снимка поручения.
            let money = |drams: i64| escape(&i18n::money(lang, Money::new(drams, Currency::Amd)));
            let (tax, charge) = (money(PAY_FEE_SHOT), money(cabinet_charge(PAY_FEE_SHOT)));
            let notes = escape(&fill(
                t(lang, Key::GuidePayCabinetNotes),
                &[
                    &i18n::percent(lang, PAY_CABINET_FEE),
                    &i18n::money(lang, Money::new(PAY_FEE_SHOT, Currency::Amd)),
                    &i18n::money(
                        lang,
                        Money::new(cabinet_charge(PAY_FEE_SHOT), Currency::Amd),
                    ),
                    PAY_BEFORE,
                ],
            ));
            if !cabinet.contains(&notes)
                || cabinet.matches(tax.as_str()).count() < 2
                || cabinet.matches(charge.as_str()).count() < 2
            {
                wrong.push(format!(
                    "{lang:?}: в шаге 4 и под снимком нет налога {tax} и списания {charge}"
                ));
            }
            for (want, what) in [
                (escape(t(lang, Key::GuidePayNotSrc)), "не страница ՊԵԿ"),
                (
                    escape(&fill(
                        t(lang, Key::GuidePayShotsDay),
                        &[&i18n::date(lang, PAY_SHOTS_DAY)],
                    )),
                    "день снимков",
                ),
                (escape(t(lang, Key::GuidePayBankLater)), "квитанции ещё нет"),
            ] {
                if !html.contains(&want) {
                    wrong.push(format!("{lang:?}: нет — {what}"));
                }
            }
            let steps = html.matches("<h2 id=").count();
            if steps != 7 {
                wrong.push(format!("{lang:?}: разделов {steps}, а не семь шагов"));
            }
            let lower = html.to_lowercase();
            if ["обязательно", "must", "պարտադիր պետք"]
                .iter()
                .any(|word| lower.contains(word))
            {
                wrong.push(format!("{lang:?}: «обязательно» от себя"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Комиссия кабинета — сверху и до целого драма: суммы, которые форма
    /// поручения посчитала 2026-12-11 при вводе (проверил человек, без
    /// оплаты), — числа формы, а не этого кода.
    #[test]
    fn the_cabinet_fee_is_on_top() {
        let seen = [(10_000, 10_017), (12_345, 12_366), (150_000, 150_255)];
        let wrong: Vec<String> = seen
            .iter()
            .filter(|(tax, charge)| cabinet_charge(*tax) != *charge)
            .map(|(tax, charge)| {
                format!("{tax}: форма — {charge}, а код — {}", cabinet_charge(*tax))
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(
            PAY_FEE_SHOT, 10_000,
            "налог на снимке поручения сменился — снимок заново"
        );
    }

    /// Снимки руководства уплаты (задача 163): каждый — с описанием
    /// и подписью своего языка, телефоном и полным файлом в `srcset`,
    /// размером, по мере прокрутки и ссылкой на полный файл; кабинет — во
    /// всю ширину, приложение — колонкой телефона; армянские имена кнопок —
    /// как на экране, в кавычках языка страницы.
    #[test]
    fn the_paying_guide_shows_every_shot_captioned() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Pay);
            for ((name, caption, alt, screen), (full, phone)) in
                PAYING.iter().zip(&MEDIA_SAMPLE.paying)
            {
                let link = format!("<a href=\"/{}\">", full.url);
                let figure = html
                    .find(&link)
                    .map(|at| {
                        let open = html[..at].rfind("<figure").unwrap_or(at);
                        &html[open..at + html[at..].find("</figure>").unwrap_or(0)]
                    })
                    .unwrap_or("");
                let money = |drams: i64| i18n::money(lang, Money::new(drams, Currency::Amd));
                let words = escape(&match *caption {
                    Key::GuidePayShotOrder => fill(
                        t(lang, *caption),
                        &[&money(PAY_FEE_SHOT), &money(cabinet_charge(PAY_FEE_SHOT))],
                    ),
                    _ => fill(t(lang, *caption), &[UNIFIED_ACCOUNT]),
                });
                let class = match screen {
                    Screen::Desktop => "<figure class=\"cabinet\">",
                    Screen::Phone => "<figure class=\"app\">",
                };
                for (ok, what) in [
                    (!figure.is_empty(), "нет снимка со ссылкой на полный файл"),
                    (figure.starts_with(class), "не тот вид снимка"),
                    (
                        figure.contains(&format!(
                            " srcset=\"/{} {}w, /{} {}w\"",
                            phone.url, phone.width, full.url, full.width
                        )),
                        "нет srcset телефона и полного",
                    ),
                    (
                        figure.contains(&format!(
                            "width=\"{}\" height=\"{}\"",
                            full.width, full.height
                        )),
                        "нет размера",
                    ),
                    (figure.contains("loading=\"lazy\""), "качается сразу"),
                    (
                        figure.contains(&format!("alt=\"{}\"", escape(t(lang, *alt)))),
                        "нет описания",
                    ),
                    (figure.contains(&words), "нет подписи"),
                ] {
                    if !ok {
                        wrong.push(format!("{lang:?} {name}: {what}"));
                    }
                }
            }
            for button in [
                "«Ստեղծել Վճարման Կարգադրություն»",
                "«Վճարել»",
                "«Փոխանցում»",
                "«Բյուջե»",
                "«20 ՊԵԿ հարկեր և տուրքեր»",
                "«Վճարողի ՀՎՀՀ»",
                "«Փոխանցել»",
                "«Պետական վճարումներ»",
            ] {
                let button = match lang {
                    Lang::En => button.replace('«', "“").replace('»', "”"),
                    Lang::Ru | Lang::Am => button.to_owned(),
                };
                if !html.contains(&escape(&button)) {
                    wrong.push(format!("{lang:?}: нет кнопки {button}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство уплаты называет места в программе словами окна (задача
    /// 163): главный экран, экран и карточку налога, шаг и кнопку отметки —
    /// в кавычках языка. Подпись в окне сменилась — слова страницы тоже,
    /// иначе человек ищет кнопку, которой нет.
    #[test]
    fn the_paying_guide_names_the_window_in_its_words() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Pay);
            let quoted = |words: &str| match lang {
                Lang::En => format!("“{words}”"),
                Lang::Ru | Lang::Am => format!("«{words}»"),
            };
            let mut words = vec![
                quoted(&fill(t(lang, Key::TaxToPayBy), &["…"])),
                quoted(t(lang, Key::TaxStepsTitle)),
                quoted(t(lang, Key::TaxStepPaid)),
                quoted(t(lang, Key::TaxPaidMark)),
            ];
            words.push(match lang {
                Lang::En => format!("the {} screen", t(lang, Key::TaxTitle)),
                Lang::Ru | Lang::Am => quoted(t(lang, Key::TaxTitle)),
            });
            for want in words {
                if !html.contains(&escape(&want)) {
                    wrong.push(format!("{lang:?}: нет слов окна {want}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство уплаты открывают программа (шаг «Уплата налога» — по
    /// `release::paying_path`), шаг 7 руководства подачи и подвал каждой
    /// страницы — по адресу, где сборка его пишет.
    #[test]
    fn every_link_leads_to_the_paying_guide() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let path = guide_path(lang, Guide::Pay);
            if path != kvartik_core::release::paying_path(lang) {
                wrong.push(format!(
                    "{lang:?}: программа ведёт на {}, а страница — {path}",
                    kvartik_core::release::paying_path(lang)
                ));
            }
            if guide_name(lang, Guide::Pay, checked()).is_none() {
                wrong.push(format!("{lang:?}: страницы руководства нет"));
            }
            let link = format!(
                "<p><a href=\"{path}\">{}</a></p>",
                escape(t(lang, Key::GuidePayLink))
            );
            if !filing_section(&guide_sample(lang, Guide::File), "pay").contains(&link) {
                wrong.push(format!(
                    "{lang:?}: шаг 7 подачи не ведёт на руководство уплаты"
                ));
            }
        }
        for (page, html) in every_page() {
            let lang = Lang::ALL
                .into_iter()
                .find(|lang| page.starts_with(&format!("{lang:?} ")))
                .expect("язык страницы");
            if !html.contains(&format!("href=\"{}\"", guide_path(lang, Guide::Pay))) {
                wrong.push(format!("{page}: в подвале нет руководства уплаты"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство расчётного документа (задача 162): у каждого правила —
    /// акт ссылкой и день сверки — кто и какой документ (НК, ст. 56, 67),
    /// срок (запись `settlement_due`), чек ККМ (ст. 56, ч. 2), вход,
    /// загрузка и подпись (1257-Ն, прил. 1), отмена (ст. 56, ч. 10 и 1257-Ն,
    /// прил. 2 — две ссылки); ответ, «не ՊԵԿ и снимков системы пока нет»,
    /// начало имени файла из ядра, семь шагов и раздел бухгалтера; ни одного
    /// незаполненного шаблона.
    #[test]
    fn the_settling_guide_takes_every_rule_from_its_source() {
        assert_eq!(
            [
                SETTLE_WHO,
                SETTLE_RECEIPT,
                SETTLE_LOGIN,
                SETTLE_UPLOAD,
                SETTLE_ISSUE,
                SETTLE_CANCEL,
                SETTLE_CANCEL_ORDER,
            ],
            [
                "հոդված 56, մասեր 1, 3; հոդված 67, մաս 1, կետ 1; մաս 2",
                "հոդված 56, մաս 2",
                "հավելված 1, կետեր 6, 24",
                "հավելված 1, կետ 31",
                "հավելված 1, կետեր 6, 12, 29, 33",
                "հոդված 56, մաս 10",
                "հավելված 2, կետ 5",
            ],
            "статьи страницы сверены по тексту 2026-12-11: сменились — сверить слова"
        );
        let all = rules::armenia();
        let day = checked().expect("правила сверены");
        let due = settling(all, day).expect("запись срока есть");
        let sources = settling_sources();
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Settle);
            let checked_on = |date: Date| {
                escape(&fill(
                    t(lang, Key::TaxPageChecked),
                    &[&i18n::date(lang, date)],
                ))
            };
            for (id, source, what) in [
                ("who", &sources.who, "кто и какой документ"),
                ("who", due, "срок"),
                ("who", &sources.receipt, "чек ККМ"),
                ("login", &sources.login, "вход"),
                ("upload", &sources.upload, "загрузка"),
                ("issue", &sources.issue, "подпись"),
                ("mistake", &sources.cancel, "отмена"),
            ] {
                let section = filing_section(&html, id);
                if !section.contains(&source_links(source))
                    || !section.contains(&checked_on(source.checked))
                {
                    wrong.push(format!("{lang:?}: у раздела «{what}» нет источника"));
                }
            }
            let mistake = filing_section(&html, "mistake");
            if !mistake.contains(SETTLE_CODE_URL) || !mistake.contains(SETTLE_DECISION_URL) {
                wrong.push(format!("{lang:?}: у отмены нет одного из двух актов"));
            }
            for (want, what) in [
                (escape(t(lang, Key::GuideSettleAnswer)), "ответ"),
                (escape(t(lang, Key::GuideSettleNotSrc)), "не страница ՊԵԿ"),
                (escape(t(lang, Key::GuideSettleFileNone)), "файла нет"),
            ] {
                if !html.contains(&want) {
                    wrong.push(format!("{lang:?}: нет — {what}"));
                }
            }
            if !filing_section(&html, "file").contains(&escape(FILE_PREFIX)) {
                wrong.push(format!("{lang:?}: нет начала имени файла из ядра"));
            }
            let steps = html.matches("<h2 id=").count();
            if steps != 8 {
                wrong.push(format!(
                    "{lang:?}: разделов {steps}, а не семь шагов и бухгалтер"
                ));
            }
            if html.contains("{}") {
                wrong.push(format!("{lang:?}: незаполненный шаблон"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство расчётного документа называет места в программе словами
    /// окна (задача 162): блок карточки, кнопку файла, срок, поля и кнопки
    /// отметки, чек ККМ — в кавычках языка. Подпись в окне сменилась — слова
    /// страницы тоже, иначе человек ищет кнопку, которой нет.
    #[test]
    fn the_settling_guide_names_the_window_in_its_words() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Settle);
            let quoted = |words: &str| match lang {
                Lang::En => format!("“{words}”"),
                Lang::Ru | Lang::Am => format!("«{words}»"),
            };
            let words = [
                quoted(t(lang, Key::SettleTitle)),
                quoted(t(lang, Key::SettleFile)),
                quoted(&fill(t(lang, Key::SettleDueOn), &["…"])),
                quoted(t(lang, Key::SettleReceipt)),
                quoted(t(lang, Key::SettleNumber)),
                quoted(t(lang, Key::SettleDate)),
                quoted(t(lang, Key::SettleMark)),
                quoted(t(lang, Key::SignRemove)),
                quoted(t(lang, Key::DocAnnul)),
            ];
            for want in words {
                if !html.contains(&escape(&want)) {
                    wrong.push(format!("{lang:?}: нет слов окна {want}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Экран Kvartik руководства расчётного документа (задача 162) — под
    /// шагом «Файл в Kvartik»: снимок своего языка с размером, по мере
    /// прокрутки, с описанием и подписью; снимков системы ՊԵԿ — столько,
    /// сколько в [`SETTLING`], и каждый под своим шагом.
    #[test]
    fn the_settling_guide_shows_the_card_and_leaves_room_for_the_system() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = guide_sample(lang, Guide::Settle);
            let file = filing_section(&html, "file");
            let card = MEDIA_SAMPLE.settle.clone();
            for (ok, what) in [
                (
                    file.contains(&format!("<img src=\"/{}\"", card.url)),
                    "нет снимка",
                ),
                (
                    file.contains(&format!(
                        "width=\"{}\" height=\"{}\"",
                        card.width, card.height
                    )),
                    "нет размера",
                ),
                (file.contains("loading=\"lazy\""), "качается сразу"),
                (
                    file.contains(&format!(
                        "alt=\"{}\"",
                        escape(t(lang, Key::GuideSettleShotCardAlt))
                    )),
                    "нет описания",
                ),
                (
                    file.contains(&escape(t(lang, Key::GuideSettleShotCard))),
                    "нет подписи",
                ),
            ] {
                if !ok {
                    wrong.push(format!("{lang:?}: карточка — {what}"));
                }
            }
            for ((name, step, _, _), (full, _)) in SETTLING.iter().zip(&MEDIA_SAMPLE.settling) {
                if !filing_section(&html, step).contains(&full.url) {
                    wrong.push(format!("{lang:?}: снимок {name} не под шагом {step}"));
                }
            }
            if html.matches("<figure").count() != 1 + SETTLING.len() {
                wrong.push(format!("{lang:?}: снимков не столько, сколько задано"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководство расчётного документа открывают программа (блок
    /// расчётного документа в карточке — по `release::settling_path`)
    /// и подвал каждой страницы — по адресу, где сборка его пишет.
    #[test]
    fn every_link_leads_to_the_settling_guide() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let path = guide_path(lang, Guide::Settle);
            if path != kvartik_core::release::settling_path(lang) {
                wrong.push(format!(
                    "{lang:?}: программа ведёт на {}, а страница — {path}",
                    kvartik_core::release::settling_path(lang)
                ));
            }
            if guide_name(lang, Guide::Settle, checked()).is_none() {
                wrong.push(format!("{lang:?}: страницы руководства нет"));
            }
        }
        for (page, html) in every_page() {
            let lang = Lang::ALL
                .into_iter()
                .find(|lang| page.starts_with(&format!("{lang:?} ")))
                .expect("язык страницы");
            if !html.contains(&format!("href=\"{}\"", guide_path(lang, Guide::Settle))) {
                wrong.push(format!(
                    "{page}: в подвале нет руководства расчётного документа"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Первый экран (задача 173, стр. 6): метка «для кого» над заголовком,
    /// а под ним — слова без её повтора; «Открыть Kvartik» и письмо
    /// о пробном ключе; три обещания под кнопками. Первых документов
    /// и пробного ключа на первом экране нет — они в «Месяце бесплатно»
    /// рядом и под ценами.
    #[test]
    fn the_first_screen_has_its_mark_buttons_and_promises() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let Some(hero) = piece(&html, "<section class=\"hero\">", "</section>") else {
                wrong.push(format!("{lang:?}: нет первого экрана"));
                continue;
            };
            let lead = t(lang, Key::LandingLead);
            for need in [
                format!(
                    "<p class=\"kicker\">{}<span>{}</span></p>\n        <h1>",
                    glyph(ICON_PERCENT, ""),
                    escape(t(lang, Key::LandingKicker))
                ),
                format!("<p class=\"lead\">{}</p>", escape(lead)),
                format!(
                    "data-handoff><span class=\"label\">{}</span></a> <a class=\"button secondary\" href=\"{}\"><span class=\"label\">{}</span></a>",
                    escape(t(lang, Key::LandingOpen)),
                    escape(&trial_mail(lang)),
                    escape(t(lang, Key::LandingFreeWrite))
                ),
                format!("<span>{}</span>", escape(t(lang, Key::LandingPromiseLocal))),
                format!(
                    "<span>{}</span>",
                    escape(t(lang, Key::LandingPromiseNoSignUp))
                ),
                format!(
                    "<span>{}</span>",
                    escape(t(lang, Key::LandingPromiseOffline))
                ),
            ] {
                if !hero.contains(&need) {
                    wrong.push(format!("{lang:?}: на первом экране нет {need}"));
                }
            }
            // Метка заменила первую фразу слов под заголовком: повтора нет.
            let kicker = t(lang, Key::LandingKicker);
            let audience = kicker.split(" · ").next().unwrap_or(kicker);
            if lead.contains(audience) || !lead.starts_with("Kvartik") {
                wrong.push(format!(
                    "{lang:?}: слова под заголовком повторяют метку: {lead}"
                ));
            }
            if hero.contains("class=\"trial\"") {
                wrong.push(format!("{lang:?}: пробный ключ остался на первом экране"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// «Так выглядит квартал» (задача 173, стр. 6): числа — пример ядра, тот
    /// же, что у страницы о налоге (`TAX_EXAMPLE` в день сверки правил): IT
    /// 3 000 000 ֏ в квартал — налог 30 000 ֏ по 1 % (НК, ст. 258, ч. 1,
    /// строка 8), I квартал 2027 года и срок его расчёта 20 апреля (вторник) —
    /// числами, выписанными здесь рукой, а не взятыми из кода. Метка
    /// «пример», ссылка на снимки, а дней до срока, роста и просроченных нет.
    #[test]
    fn the_quarter_block_shows_the_core_example() {
        assert_eq!(
            rules::armenia().checked().map(|day| day.quarter()),
            Quarter::new(2027, 1),
            "день сверки ушёл из I квартала 2027 года: выпишите числа заново"
        );
        let mut wrong = Vec::new();
        for (lang, tax, rate, income, quarter, due) in [
            (
                Lang::Am,
                "30\u{a0}000\u{a0}֏",
                "1%",
                "3\u{a0}000\u{a0}000\u{a0}֏",
                "I եռամսյակի հարկ",
                "ապրիլի 20\u{2011}ը",
            ),
            (
                Lang::Ru,
                "30\u{a0}000\u{a0}֏",
                "1\u{a0}%",
                "3\u{a0}000\u{a0}000\u{a0}֏",
                "Налог I квартала",
                "20 апреля",
            ),
            (
                Lang::En,
                "AMD\u{a0}30,000",
                "1%",
                "AMD\u{a0}3,000,000",
                "Q1 tax",
                "April 20",
            ),
        ] {
            let html = sample(lang);
            let Some(block) = piece(&html, "<section class=\"quarter\"", "</section>") else {
                wrong.push(format!("{lang:?}: нет квартала примера"));
                continue;
            };
            for need in [
                format!(
                    "<h2 id=\"quarter\">{} <span class=\"tag\">{}</span></h2>",
                    escape(t(lang, Key::LandingQuarterTitle)),
                    escape(t(lang, Key::LandingQuarterExample))
                ),
                format!(
                    "<a href=\"#look\">{}",
                    escape(t(lang, Key::LandingLookTitle))
                ),
                format!("<span>{}</span>", escape(quarter)),
                format!("<span>{tax}</span> <span class=\"badge\">{rate}</span>"),
                format!("<span>{income}</span>"),
                format!("<span>{}</span>", escape(due)),
                format!(
                    "<p class=\"stat words\">{}</p>",
                    escape(t(lang, Key::LandingQuarterWaitingNote))
                ),
                escape(t(lang, turnover::kind_key(IncomeKind::HighTech))),
                escape(t(lang, Key::HomeAwaiting)),
                escape(t(lang, Key::LandingQuarterWaitingNote)),
                escape(t(lang, Key::LandingQuarterDueNote)),
            ] {
                if !block.contains(&need) {
                    wrong.push(format!("{lang:?}: в квартале примера нет {need}"));
                }
            }
            if block.matches("<li>").count() != 4 {
                wrong.push(format!("{lang:?}: карточек квартала не четыре"));
            }
            // Под «Месяцем бесплатно», до калькулятора.
            let at = |what: &str| html.find(what).unwrap_or(usize::MAX);
            if !(at("<div class=\"offers\">") < at("<section class=\"quarter\"")
                && at("<section class=\"quarter\"") < at("data-module="))
            {
                wrong.push(format!(
                    "{lang:?}: квартал примера не между «Месяцем бесплатно» и калькулятором"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// «Купить» (задача 173, стр. 8): срок ключа словами условий под
    /// заголовком, «Мои заказы» спрятаны, пока заказов нет и сайт их не
    /// принимает; форма — тремя шагами (тариф, ИНН, согласие) в этом
    /// порядке; «К оплате» спрятано с формой; оплата картой — без метки
    /// «скоро», перевод — с «работает», счётом и назначением из ядра;
    /// пустые заказы — словами, спрятанными со списком.
    #[test]
    fn the_buy_page_has_steps_and_ways_to_pay() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = buy_sample(lang);
            let text = |key: Key| escape(t(lang, key));
            for need in [
                format!("<p class=\"lead\">{}</p>", text(Key::BuyLead)),
                format!(
                    "<p class=\"actions\" data-orders-link hidden><a class=\"button secondary\" href=\"#orders\"><span class=\"label\">{}</span></a></p>",
                    text(Key::SiteMenuOrders)
                ),
                "<div class=\"box to-pay\" data-to-pay hidden>".to_owned(),
                format!("<p class=\"note\">{}</p>", text(Key::BuyToPay)),
                format!(
                    "<h3>{} <span class=\"tag ok\">{}</span></h3>",
                    text(Key::BuyTransferTitle),
                    text(Key::BuyTransferWorks)
                ),
                format!(
                    "<dt>{}</dt>\n                <dd>{ACCOUNT}</dd>",
                    text(Key::BuyAccount)
                ),
                format!(
                    "<dt>{}</dt>\n                <dd>{}</dd>",
                    text(Key::BuyPurpose),
                    text(Key::BuyPurposeValue)
                ),
                format!(
                    "<dt>{}</dt>\n                <dd>{}</dd>",
                    text(Key::BuyKey),
                    text(Key::BuyKeyByMail)
                ),
                format!("<p class=\"step-title\">{}</p>", text(Key::BuyFormConsent)),
                "<div class=\"mine\" id=\"orders\" hidden>".to_owned(),
                format!(
                    "<p class=\"empty\" data-empty>{}</p>",
                    text(Key::BuyMineEmpty)
                ),
            ] {
                if !html.contains(&need) {
                    wrong.push(format!("{lang:?}: на «Купить» нет {need}"));
                }
            }
            let at = |what: &str| html.find(what).unwrap_or(usize::MAX);
            if !(at("<ol class=\"form-steps\">") < at("name=\"plan\"")
                && at("name=\"plan\"") < at("name=\"tin\"")
                && at("name=\"tin\"") < at("name=\"accept\""))
            {
                wrong.push(format!("{lang:?}: шаги формы не «тариф, ИНН, согласие»"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Руководства (задача 173, стр. 9): у подачи, уплаты и расчётного
    /// документа — метка шагов (семь у каждого: разделы без «у кого
    /// бухгалтер», `features/site.md`), у подачи и уплаты ещё «со снимками»
    /// и «день съёмки — под каждым снимком», и день стоит под каждым снимком
    /// кабинета и банка; «Коротко» над ответом у всех пяти, «На этой
    /// странице» над оглавлением; «Дальше» — подача → уплата → расчётный
    /// документ, у последнего его нет.
    #[test]
    fn guides_show_steps_short_answers_and_the_next_one() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let steps = escape(&fill(t(lang, Key::GuideStepsMany), &["7"]));
            for (guide, shots, day, next) in [
                (
                    Guide::File,
                    CABINET.len(),
                    Some(CABINET_DAY),
                    Some(Guide::Pay),
                ),
                (
                    Guide::Pay,
                    PAYING.len(),
                    Some(PAY_SHOTS_DAY),
                    Some(Guide::Settle),
                ),
                (Guide::Settle, SETTLING.len(), None, None),
                (Guide::Deadlines, 0, None, None),
                (Guide::Health, 0, None, None),
            ] {
                let html = guide_sample(lang, guide);
                let with_steps = matches!(guide, Guide::File | Guide::Pay | Guide::Settle);
                let tags = format!("<p class=\"tags\"><span class=\"tag\">{steps}</span>");
                if html.contains(&tags) != with_steps {
                    wrong.push(format!("{lang:?} {guide:?}: метка семи шагов — не там"));
                }
                let shot_words = escape(t(lang, Key::GuideShotDay));
                if html.contains(&shot_words) != (shots > 0) {
                    wrong.push(format!("{lang:?} {guide:?}: «день съёмки» — не там"));
                }
                if let Some(day) = day {
                    let under = format!(
                        "<span class=\"day\">{}</span></figcaption>",
                        i18n::date(lang, day)
                    );
                    if html.matches(&under).count() != shots {
                        wrong.push(format!(
                            "{lang:?} {guide:?}: день съёмки не под каждым из {shots} снимков"
                        ));
                    }
                }
                if !html.contains(&format!("{}        <p class=\"answer\">", short_mark(lang))) {
                    wrong.push(format!("{lang:?} {guide:?}: нет «Коротко» над ответом"));
                }
                if html.contains("<nav class=\"contents\"")
                    && !html.contains(&format!(
                        "<nav class=\"contents\" aria-labelledby=\"on-page\">\n          <p class=\"on-page\" id=\"on-page\">{}</p>",
                        escape(t(lang, Key::GuideOnPage))
                    ))
                {
                    wrong.push(format!("{lang:?} {guide:?}: оглавление без «На этой странице»"));
                }
                let shown = piece(&html, "<aside class=\"next\"", "</aside>");
                match (next, shown) {
                    (Some(next), Some(card)) => {
                        let path = guide_path(lang, next);
                        if !card.contains(&format!("<a href=\"{path}\">"))
                            || !card.contains(&escape(t(lang, Key::GuideNext)))
                        {
                            wrong.push(format!("{lang:?} {guide:?}: «Дальше» ведёт не на {path}"));
                        }
                    }
                    (None, None) => {}
                    (want, _) => wrong.push(format!("{lang:?} {guide:?}: «Дальше» — {want:?}")),
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Стили сайта — без комментариев (задача 173): ни одного `/*` вне строк,
    /// а строки с `/*` и `*/` в кавычках и правила вокруг — как были.
    #[test]
    fn the_site_styles_go_without_comments() {
        let css = "/* шапка\n   в две строки */\n.a { content: \"/* не комментарий */\"; }\n\n/* ещё */\n.b::after { content: '*/'; color: var(--text); } /* хвост */\n";
        assert_eq!(
            uncommented(css),
            ".a { content: \"/* не комментарий */\"; }\n.b::after { content: '*/'; color: var(--text); } \n"
        );
        let site = stylesheet(TOKENS_CSS, FONTS_CSS, LANDING_CSS, "/app/")
            .expect("стили сайта собираются");
        assert!(!site.contains("/*"), "в стилях сайта остался комментарий");
        for rule in [
            ".hero {",
            ".kicker {",
            ".stats {",
            "@view-transition",
            ":focus-visible {",
        ] {
            assert!(site.contains(rule), "в стилях сайта нет {rule}");
        }
    }

    /// В новых словах сайта задачи 173 нет «бета», «тест», «скоро» и «позже»
    /// (слово человека 2026-12-16): сайт проверяет банк, а «скоро» у оплаты
    /// картой обещало бы то, чего нет. Строки — на всех трёх языках.
    #[test]
    fn the_new_site_words_promise_nothing_later() {
        const WORDS: [&str; 13] = [
            "бета",
            "тест",
            "скоро",
            "позже",
            "beta",
            "test",
            "soon",
            "later",
            "բետա",
            "թեստ",
            "շուտով",
            "ավելի ուշ",
            "հետագայում",
        ];
        let keys = [
            Key::LandingKicker,
            Key::LandingPromiseLocal,
            Key::LandingPromiseNoSignUp,
            Key::LandingPromiseOffline,
            Key::LandingFreeDay,
            Key::LandingFreeOnce,
            Key::LandingFreeNoCard,
            Key::LandingQuarterTitle,
            Key::LandingQuarterExample,
            Key::LandingQuarterTax,
            Key::LandingQuarterIncome,
            Key::LandingQuarterIncomeNote,
            Key::LandingQuarterWaitingNote,
            Key::LandingQuarterDue,
            Key::LandingQuarterDueNote,
            Key::CalcLumas,
            Key::CalcShow,
            Key::CalcMove,
            Key::CalcAbout,
            Key::LandingPriceLead,
            Key::PlanForIe,
            Key::PlanForAccountants,
            Key::PlanStandardAll,
            Key::PlanStandardDocs,
            Key::PlanStandardNumbers,
            Key::PlanProSummary,
            Key::PlanProBackup,
            Key::PlanProMonth,
            Key::PlanFreePrice,
            Key::PlanFreeHow,
            Key::PlanFreeDocs,
            Key::PlanFreeDay,
            Key::BuyLead,
            Key::BuyToPay,
            Key::BuyTransferTitle,
            Key::BuyTransferWorks,
            Key::BuyKey,
            Key::BuyKeyByMail,
            Key::BuyFormConsent,
            Key::BuyFormBusiness,
            Key::BuyFormBuyerTin,
            Key::BuyFormBuyerTinHint,
            Key::BuyProblemBuyerTin,
            Key::OrderReceiptTin,
            Key::OrderReceiptPerson,
            Key::OrderReceiptStuck,
            Key::BuyMineEmpty,
            Key::GuideStepsOne,
            Key::GuideStepsFew,
            Key::GuideStepsMany,
            Key::GuideWithShots,
            Key::GuideShotDay,
            Key::GuideShort,
            Key::GuideOnPage,
            Key::GuideNext,
            Key::LandingLead,
        ];
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            for key in keys {
                let words = t(lang, key).to_lowercase();
                for bad in WORDS {
                    if words.contains(bad) {
                        wrong.push(format!("{lang:?}: «{bad}» в «{words}»"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
