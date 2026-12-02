//! О программе (задача 31): версия программы и формат данных, срок
//! лицензии, правила налога с актами, на которых они стоят, оговорка
//! о расчёте, как написать продавцу — и страница сайта «Отзывы и
//! предложения» (задача 114), — где условия лицензии и политика
//! конфиденциальности (задача 32), и тексты лицензий чужого кода и шрифтов
//! (задача 51).
//!
//! Отзывы, условия и политика — ссылками на страницы сайта
//! (`release::feedback_path`, `release::Legal`), в новой вкладке, а не
//! текстом в окне: условия и политику пишет сборка из утверждённых файлов,
//! и копия в wasm разошлась бы с ними, а слова страницы отзывов окну не
//! нужны — только её адрес. Без сети страницы сайта не открываются — они вне
//! папки программы, и service worker их не хранит.
//!
//! Экран — внутри профиля, а его содержимое — в части книги, как у экрана
//! лицензии (`ui/license.rs`): правила разбирает и подпись ключа проверяет
//! она, а своя часть у экрана завела бы новые общие куски (CLAUDE.md,
//! Правило 6). Разбор правил в главном wasm стоил рабочему экрану 0,27 с
//! (замер задачи 19). Версию программы строка профиля показывает и без
//! части: о проблеме сообщают по версии (Правило 5), а часть, которая не
//! загрузилась, — тоже проблема.

use kvartik_core::format::FORMAT_VERSION;
use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::release::{
    EMAIL, LICENSES, Legal, PHONE, PHONE_LINK, SELLER_TIN, TELEGRAM, feedback_path,
};
use kvartik_core::tax::rules;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::platform::site;

use super::backup::BackupChip;
use super::icon::{Icon, icon};
use super::ledger::tax_part;
use super::license::term_words;
use super::route::{Router, Screen};
use super::split::screen;
use super::tax::{self, Part};
use super::tr;

/// Версия программы — из `Cargo.toml` (Правило 5): одна запись на всех
/// языках.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Строка «О программе» в группе «Программа» на экране профиля — ссылка на
/// экран и версия программы.
#[component]
pub fn AboutEntry(lang: ReadSignal<Lang>) -> impl IntoView {
    view! {
        <a class="entry" href=Screen::About.href()>
            <span class="entry-main">
                <span class="entry-title">{tr(lang, Key::AboutTitle)}</span>
                <span class="entry-meta">{move || fill(t(lang.get(), Key::AboutVersionShort), &[VERSION])}</span>
            </span>
            {icon(Icon::Forward)}
        </a>
    }
}

/// Экран «О программе» на языке окна: «назад» к профилю и заголовок —
/// сразу, остальное — частью книги с первого показа (`split::screen`).
#[component]
pub fn AboutScreen(ctx: tax::Ctx, router: Router) -> impl IntoView {
    let lang = ctx.lang;
    view! {
        <a class="back" href=Screen::Profile.href()>
            {icon(Icon::Back)}
            <span>{tr(lang, Key::NavProfile)}</span>
        </a>
        <h1 tabindex="-1">{tr(lang, Key::AboutTitle)}</h1>
        <BackupChip lang backups=ctx.backups nudge=true />
        {screen(lang, router, Screen::About, move || tax_part(ctx, Part::About))}
    }
}

/// Строка списка: что и его значение.
#[component]
fn Fact(lang: ReadSignal<Lang>, title: Key, value: String) -> impl IntoView {
    view! {
        <li class="entry">
            <span class="entry-main">
                <span class="entry-title">{tr(lang, title)}</span>
                <span class="entry-meta">{value}</span>
            </span>
        </li>
    }
}

/// Содержимое экрана — из части книги: версии, срок лицензии, правила
/// с актами и оговорка.
#[component]
pub(super) fn AboutPage(ctx: tax::Ctx) -> impl IntoView {
    let tax::Ctx {
        lang,
        sources,
        base,
        licenses,
        today,
        ..
    } = ctx;
    licenses.watch(base, sources.profiles);
    let access = Memo::new(move |_| licenses.access(sources.profiles));
    // Срок — словами экрана лицензии. Пока ключи читаются, его нет: у
    // купившего ключ мелькнуло бы «пробный период кончился»; без даты на
    // часах срок не сравнить.
    let term = move || {
        let today = today?;
        licenses
            .ready()
            .then(|| term_words(lang.get(), access.get(), today))
    };
    let all = rules::armenia();
    let version = all.version().to_string();
    let checked = all.checked();
    let acts = all
        .acts()
        .into_iter()
        .map(|act| {
            let (name, day) = (act.name, act.checked);
            view! {
                <li class="entry">
                    <span class="entry-main">
                        <span class="entry-title" lang="hy">{name}</span>
                        <span class="entry-meta">{move || {
                            let lang = lang.get();
                            fill(t(lang, Key::AboutActChecked), &[&i18n::date(lang, day)])
                        }}</span>
                    </span>
                </li>
            }
        })
        .collect_view();
    // Письма ՊԵԿ на запросы автора программы (задача 138) — под актами:
    // номер, как в письме, по-армянски, а под ним — день и кто подписал.
    let letters = all.letters();
    let any_letter = !letters.is_empty();
    let letters = letters
        .into_iter()
        .map(|letter| {
            let (number, day, signed) =
                (letter.number.as_str(), letter.date, letter.signed.as_str());
            view! {
                <li class="entry">
                    <span class="entry-main">
                        <span class="entry-title" lang="hy">{number}</span>
                        <span class="entry-meta">{move || {
                            let lang = lang.get();
                            fill(t(lang, Key::AboutLetter), &[&i18n::date(lang, day), signed])
                        }}</span>
                    </span>
                </li>
            }
        })
        .collect_view();

    view! {
        <ul class="list">
            <Fact lang title=Key::AboutVersion value=VERSION.to_owned() />
            <Fact lang title=Key::AboutFormat value=FORMAT_VERSION.to_string() />
            <li>
                <a class="entry" href=Screen::License.href()>
                    <span class="entry-main">
                        <span class="entry-title">{tr(lang, Key::LicenseTitle)}</span>
                        {move || term().map(|words| view! { <span class="entry-meta">{words}</span> })}
                    </span>
                    {icon(Icon::Forward)}
                </a>
            </li>
            <SiteEntry lang path=feedback_path title=Key::FeedbackTitle />
        </ul>
        <p class="hint">{tr(lang, Key::AboutReport)}</p>
        <p class="hint contacts">
            <span>{tr(lang, Key::Contact)}</span>
            <a class="phone" href=PHONE_LINK>{PHONE}</a>
            <a href=format!("mailto:{EMAIL}")>{EMAIL}</a>
            <a href=TELEGRAM target="_blank" rel="noopener">{tr(lang, Key::ContactTelegram)}</a>
        </p>
        <p class="hint">{move || {
            let lang = lang.get();
            fill(t(lang, Key::Seller), &[SELLER_TIN, t(lang, Key::SellerAddress)])
        }}</p>
        <h2>{tr(lang, Key::AboutRules)}</h2>
        <p>{move || {
            let lang = lang.get();
            let mut words = fill(t(lang, Key::AboutRulesVersion), &[&version]);
            if let Some(day) = checked {
                words.push(' ');
                words.push_str(&fill(t(lang, Key::AboutRulesChecked), &[&i18n::date(lang, day)]));
            }
            words
        }}</p>
        <ul class="list">{acts}</ul>
        <p class="hint">{tr(lang, Key::AboutActsHint)}</p>
        {any_letter.then(|| view! {
            <ul class="list">{letters}</ul>
            <p class="hint">{tr(lang, Key::AboutLettersHint)}</p>
        })}
        <h2>{tr(lang, Key::AboutCalculation)}</h2>
        <p>{tr(lang, Key::AboutDisclaimer)}</p>
        <h2>{tr(lang, Key::AboutLegal)}</h2>
        <ul class="list">
            <SiteEntry lang path=|lang| Legal::Terms.path(lang) title=Key::LegalTerms />
            <SiteEntry lang path=|lang| Legal::Privacy.path(lang) title=Key::LegalPrivacy />
        </ul>
        <h2>{tr(lang, Key::AboutLicenses)}</h2>
        <p>{tr(lang, Key::AboutLicensesText)}</p>
        <Licenses lang />
    }
}

/// Строка страницы сайта — юридического текста или «Отзывов и предложений»
/// (задача 114): ссылка на неё на языке окна (`path`) — в новой вкладке,
/// и программа остаётся на своём экране.
#[component]
fn SiteEntry(lang: ReadSignal<Lang>, path: fn(Lang) -> &'static str, title: Key) -> impl IntoView {
    view! {
        <li>
            <a class="entry" href=move || path(lang.get()) target="_blank" rel="noopener">
                <span class="entry-main">
                    <span class="entry-title">{tr(lang, title)}</span>
                </span>
                {icon(Icon::Forward)}
            </a>
        </li>
    }
}

/// Что показывает раскрытый блок текстов лицензий.
#[derive(Clone, PartialEq)]
enum Shown {
    Nothing,
    Loading,
    Text(String),
    Unreachable,
}

/// Тексты лицензий (задача 51) — файлом `release::LICENSES` из папки
/// программы, который пишет сборка (`crates/sw/src/licenses.rs`): по
/// первому раскрытию, и без сети — из кэша service worker. Не открылся —
/// слова, и следующее раскрытие пробует снова.
///
/// В окне, а не ссылкой на файл: у текстового файла нет `viewport`, и
/// телефон показывает его уменьшенным до 980 точек — без увеличения не
/// прочесть (глазной прогон задачи 51, Chrome 157), а программа с экрана
/// «Домой» на iPhone, ушедшая на файл в своём окне, не показала бы кнопки
/// «назад». Файл в 120 КБ в главный wasm не идёт: Правило 1.
#[component]
fn Licenses(lang: ReadSignal<Lang>) -> impl IntoView {
    let shown = RwSignal::new(Shown::Nothing);
    let open = move |_| {
        if !shown.with_untracked(|shown| matches!(shown, Shown::Nothing | Shown::Unreachable)) {
            return;
        }
        shown.set(Shown::Loading);
        spawn_local(async move {
            shown.set(match site::text(LICENSES).await {
                Ok(text) => Shown::Text(text),
                Err(_) => Shown::Unreachable,
            });
        });
    };
    view! {
        <details class="licenses" on:toggle=open>
            <summary>{tr(lang, Key::AboutLicensesOpen)}</summary>
            {move || shown.with(|shown| match shown {
                Shown::Nothing => ().into_any(),
                Shown::Loading => view! { <p class="hint">{tr(lang, Key::PartLoading)}</p> }.into_any(),
                Shown::Text(text) => view! { <pre class="licenses-text">{text.clone()}</pre> }.into_any(),
                Shown::Unreachable => {
                    view! { <p class="hint" role="alert">{tr(lang, Key::AboutLicensesFailed)}</p> }.into_any()
                }
            })}
        </details>
    }
}
