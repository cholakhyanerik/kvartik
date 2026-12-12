//! Документ на бумаге (задача 12): страницы картинкой и файл PDF.
//!
//! У выпущенного документа — по кнопке «PDF» в карточке (дизайн «Kvartik
//! Design», экран 05): страницы, «Отправить PDF» (задача 13) и «Скачать
//! PDF». У черновика — на шаге проверки, «Как будет выглядеть»: те же
//! страницы без номера и без файла (решение человека 2026-10-14).
//! Страницы раскладывает ядро (`doc`), и картинка здесь рисует ровно их,
//! поэтому в превью то же, что в PDF (Правило 2).
//!
//! Сборка — своей частью wasm ([`paper_task`]): ядро документов, шрифты
//! и сжатие нужны только по нажатию (Правило 1). Шрифты — файлы окна,
//! из кэша service worker (`platform::site`).

use std::sync::Arc;

use kvartik_core::doc::file_name;
use kvartik_core::doc::fonts::Face;
use kvartik_core::doc::image::Picture as LogoPicture;
use kvartik_core::doc::page::{Fonts, Ink, Mark, PAGE_HEIGHT, PAGE_WIDTH, Page};
use kvartik_core::doc::pdf::{self, Info};
use kvartik_core::doc::sheet::{Sheet, Source};
use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::client::ClientData;
use kvartik_core::model::document::{DocKind, Document, DocumentData, Issued, Number, Seller};
use kvartik_core::model::logo::{Image, IssuedLogo, Logo};
use kvartik_core::model::profile::{Profile, ProfileData};
use kvartik_core::model::record::RecordId;
use leptos::prelude::*;

use super::icon::{Icon, icon};
use super::split::{Task, split};
use super::{Base, tr};
use crate::platform::file::{Download, Picture};
use crate::platform::share::{self, ShareError};
use crate::platform::site;
use crate::store::device::Device;
use crate::store::{Store, StoreError};

/// Какой документ показать.
#[derive(Clone, PartialEq, Debug)]
pub enum Request {
    /// Выпущенный — страницы и PDF. `basis` — номер счёта-основания акта.
    /// Документ — в коробке: он во много раз больше черновика.
    Issued {
        document: Box<Document>,
        basis: Option<Number>,
    },
    /// Черновик на шаге проверки — только страницы: номера у него ещё нет.
    /// Реквизиты — нынешние: профиль и запись клиента. Данные — в коробке,
    /// как и у выпущенного: с курсом (задача 14) они переросли соседа.
    Draft {
        data: Box<DocumentData>,
        client: ClientData,
        basis: Option<Number>,
    },
}

/// Собранный документ.
pub struct Paper {
    /// Язык документа: на нём текст страниц.
    lang: Lang,
    pages: Vec<Page>,
    /// Файл PDF с именем — у выпущенного документа.
    pdf: Option<Download>,
    /// Логотип для картинки страницы — тот же файл, что в PDF.
    logo: Option<Arc<Picture>>,
    /// Знаки, которых нет в шрифтах документа.
    missing: Vec<char>,
    /// Логотип есть, но в документ не попал: картинку не прочитать. Слова
    /// — какой: нынешний профиля или дня выпуска (задача 63).
    logo_skipped: Option<Key>,
}

/// Почему документ не собран.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaperProblem {
    /// Документ или профиль не прочитались из базы.
    Read,
    /// Шрифты не пришли или не читаются.
    Fonts,
    /// Часть wasm не загрузилась.
    Part,
}

impl PaperProblem {
    const fn key(self) -> Key {
        match self {
            Self::Read => Key::PdfReadFailed,
            Self::Fonts => Key::PdfFontsFailed,
            Self::Part => Key::PartFailed,
        }
    }
}

impl From<StoreError> for PaperProblem {
    fn from(_: StoreError) -> Self {
        Self::Read
    }
}

split! {
    /// Сборка документа — своей частью wasm (`ui/split.rs`): ядро документов,
    /// шрифты и сжатие нужны только по «PDF» и «Как будет выглядеть».
    pub(super) fn paper_task(base: Base, request: Request) -> Task<Result<Paper, PaperProblem>>,
        preload preload_paper
    {
        Box::pin(async move { make(base, request).await })
    }
}

/// Профиль, с которым работает окно, и картинка логотипа документа — одним
/// чтением. `at_issue` — логотип выпуска (`Issued::logo`, задача 63):
/// выпущенному с ним — картинка дня выпуска (`IssuedLogo`), без него —
/// никакой, а черновику и документу, выпущенному до задачи 63, — нынешний
/// логотип профиля. Нечитаемый логотип — не повод не собрать документ: он
/// соберётся без него, и окно скажет об этом (`true` в ответе).
///
/// Профиль целиком нужен только черновику (`draft`): его реквизиты ИП —
/// нынешние, а у выпущенного — в нём самом. Выпущенному профиль нужен разве
/// что ради нынешнего логотипа, и нечитаемая запись профиля ему — «логотип
/// не попал», а не «документ не прочитался»: PDF выпущенных документов
/// работает всегда (CLAUDE.md, Правило 2; найдено ревью задачи 63).
async fn profile(
    store: &Store,
    draft: bool,
    at_issue: Option<Option<RecordId>>,
) -> Result<(Option<ProfileData>, Option<Image>, bool), StoreError> {
    let tx = store.read()?;
    match at_issue {
        Some(Some(id)) => {
            return match tx.get::<IssuedLogo>(id).await {
                Ok(Some(kept)) => Ok((None, Some(kept.image().clone()), false)),
                // Пропала запись картинки — тоже «не прочиталась»: документ
                // ссылается на неё, а нынешний логотип подставлять нельзя.
                Ok(None) | Err(StoreError::Damaged) => Ok((None, None, true)),
                Err(error) => Err(error),
            };
        }
        Some(None) => return Ok((None, None, false)),
        None => {}
    }
    let profile = match tx.all::<Profile>().await {
        Ok(profiles) => Profile::current(profiles),
        Err(StoreError::Damaged) if !draft => return Ok((None, None, true)),
        Err(error) => return Err(error),
    };
    let (image, damaged) = match &profile {
        None => (None, false),
        Some(profile) => match tx.get::<Logo>(profile.id()).await {
            Ok(logo) => (
                logo.filter(|logo| !logo.is_removed())
                    .map(|logo| logo.image().clone()),
                false,
            ),
            Err(StoreError::Damaged) => (None, true),
            Err(error) => return Err(error),
        },
    };
    Ok((
        profile.map(|profile| profile.data().clone()),
        image,
        damaged,
    ))
}

/// Документ: строки, шрифты у сайта, страницы и, у выпущенного, файл.
async fn make(base: Base, request: Request) -> Result<Paper, PaperProblem> {
    let store = base.get().ok_or(PaperProblem::Read)?;
    let at_issue = match &request {
        Request::Issued { document, .. } => document.issued().and_then(Issued::logo),
        Request::Draft { .. } => None,
    };
    // Не прочиталась картинка дня выпуска — «сохраните заново» не поможет:
    // у документа свои слова.
    let fault = match at_issue {
        Some(Some(_)) => Key::PdfIssuedLogoSkipped,
        _ => Key::PdfLogoSkipped,
    };
    let draft = matches!(request, Request::Draft { .. });
    let (profile, image, damaged) = profile(&store, draft, at_issue).await?;
    // Реквизиты ИП черновика — нынешние; у выпущенного — в нём самом.
    let seller = Seller::from_profile(&profile.unwrap_or_default());
    let source = match &request {
        Request::Issued { document, basis } => {
            Source::issued(document, *basis).ok_or(PaperProblem::Read)?
        }
        Request::Draft {
            data,
            client,
            basis,
        } => Source::draft(data, &seller, client, *basis),
    };
    let sheet = Sheet::new(&source);
    let names: Vec<&'static str> = sheet.needed_files().iter().map(|file| file.name).collect();
    let files = site::fonts(&names).await.map_err(|_| PaperProblem::Fonts)?;
    let fonts = Fonts::new(files.iter().map(|(name, bytes)| (*name, bytes.as_slice())))
        .map_err(|_| PaperProblem::Fonts)?;

    let image = image.as_ref();
    let picture = image.map(LogoPicture::new);
    let logo_skipped = (damaged || matches!(picture, Some(Err(_)))).then_some(fault);
    let picture = picture.and_then(Result::ok);
    let pages = sheet.pages(&fonts, picture.as_ref().map(LogoPicture::size));
    let missing = fonts.missing(&pages).into_iter().collect();

    let pdf = match &request {
        Request::Issued { document, .. } => {
            let data = document.data();
            let number = document.number().ok_or(PaperProblem::Read)?;
            let lang = data.lang;
            let title = fill(
                t(lang, Key::DocNumbered),
                &[t(lang, kind_key(data.kind)), &number.to_string()],
            );
            let bytes = pdf::write(
                &pages,
                &fonts,
                picture.as_ref(),
                &Info {
                    title: &title,
                    lang,
                },
            )
            .map_err(|_| PaperProblem::Fonts)?;
            let name = file_name(data.kind, number);
            Some(Download::bytes(&bytes, &name, "application/pdf").ok_or(PaperProblem::Read)?)
        }
        Request::Draft { .. } => None,
    };
    let shown = picture
        .and(image)
        .and_then(|image| Picture::new(image.bytes(), image.format().mime()))
        .map(Arc::new);
    Ok(Paper {
        lang: sheet.lang(),
        pages,
        pdf,
        logo: shown,
        missing,
        logo_skipped,
    })
}

const fn kind_key(kind: DocKind) -> Key {
    match kind {
        DocKind::Invoice => Key::KindInvoice,
        DocKind::Act => Key::KindAct,
    }
}

/// Где сборка.
enum State {
    Making,
    Ready(Paper),
    Failed(PaperProblem),
}

/// Документ на бумаге: пока собирается — «Собираем документ…», потом
/// страницы, предупреждения и «Скачать PDF», и «Скрыть».
#[component]
pub fn PaperPanel(
    lang: ReadSignal<Lang>,
    base: Base,
    request: Request,
    close: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let state = RwSignal::new_local(State::Making);
    let draft = matches!(request, Request::Draft { .. });
    // Под каким именем устройство помнит, что PDF собран (задача 135): шаг
    // «PDF счёта» первых шагов пройден. Имя — до `await`: базу могут сменить.
    let made_in = (!draft)
        .then(|| base.get().map(|store| store.name().to_owned()))
        .flatten();
    leptos::task::spawn_local(async move {
        let outcome = match paper_task(base, request).await {
            Ok(task) => task.await,
            Err(_) => Err(PaperProblem::Part),
        };
        if outcome.is_ok()
            && let Some(name) = &made_in
        {
            Device::new().set_pdf_made(name);
        }
        state.set(match outcome {
            Ok(paper) => State::Ready(paper),
            Err(problem) => State::Failed(problem),
        });
    });
    view! {
        <section class="paper">
            {move || state.with(|state| match state {
                State::Making => view! { <p role="status">{tr(lang, Key::PdfMaking)}</p> }.into_any(),
                State::Failed(problem) => view! { <p role="alert">{tr(lang, problem.key())}</p> }.into_any(),
                State::Ready(paper) => ready(lang, paper, draft).into_any(),
            })}
            <div class="actions">
                <button type="button" class="secondary" on:click=move |_| close()>
                    <span class="label">{tr(lang, Key::PdfHide)}</span>
                </button>
            </div>
        </section>
    }
}

/// Собранный документ: предупреждения, «Скачать PDF» и страницы.
fn ready(lang: ReadSignal<Lang>, paper: &Paper, draft: bool) -> impl IntoView {
    let missing: String = paper
        .missing
        .iter()
        .map(|c| format!("«{c}»"))
        .collect::<Vec<_>>()
        .join(", ");
    let logo = paper.logo.as_ref().map(|picture| picture.url().to_owned());
    view! {
        {draft.then(|| view! { <p class="hint">{tr(lang, Key::PdfDraftNote)}</p> })}
        {(!missing.is_empty()).then(|| view! {
            <p role="alert">{move || fill(t(lang.get(), Key::PdfMissingChars), &[&missing])}</p>
        })}
        {paper.logo_skipped.map(|key| view! { <p role="alert">{tr(lang, key)}</p> })}
        {paper.pdf.as_ref().map(|download| sending(lang, download))}
        {paper
            .pages
            .iter()
            .enumerate()
            .map(|(i, page)| sheet_page(lang, paper.lang, page, i + 1, logo.clone()))
            .collect_view()}
    }
}

/// Файл PDF: «Отправить PDF» — где браузер отдаёт файл системному меню
/// «Поделиться» (задача 13), — и «Скачать PDF» всегда.
///
/// Байты готовы ещё до кнопки — их собрала «PDF», — и нажатие тратится
/// только на само меню: браузер открывает его лишь от свежего нажатия
/// (Правило 6). Кнопка не выключается, пока меню открыто: ответа от него
/// можно и не дождаться — Android, бывает, его не присылает (по исходникам
/// Chromium, `navigator_share.cc`, 2026-10-15), — а второе нажатие при
/// открытом меню браузер отклонит сам ([`ShareError::Busy`]).
fn sending(lang: ReadSignal<Lang>, download: &Download) -> impl IntoView {
    let file = download.file().clone();
    let shares = share::can_share(&file);
    let failed = RwSignal::new(false);
    let send = move |_| {
        failed.set(false);
        let sent = share::share(&file);
        leptos::task::spawn_local(async move {
            failed.set(sent.await == Err(ShareError::Failed));
        });
    };
    view! {
        <div class="actions">
            {shares.then(|| view! {
                <button type="button" on:click=send>
                    {icon(Icon::Share)}
                    <span class="label">{tr(lang, Key::PdfShare)}</span>
                </button>
            })}
            <a
                class=if shares { "button secondary" } else { "button" }
                href=download.url().to_owned()
                download=download.name()
            >
                {icon(Icon::Download)}
                <span>{tr(lang, Key::PdfDownload)}</span>
            </a>
        </div>
        {move || failed.get().then(|| view! { <p role="alert">{tr(lang, Key::ShareFailed)}</p> })}
    }
}

/// Класс текста страницы: начертание и цвет — переменными `tokens.css`
/// (Правило 4).
const fn text_class(face: Face, ink: Ink) -> &'static str {
    match (face, ink) {
        (Face::Regular, Ink::Text | Ink::Rule) => "paper-text",
        (Face::Regular, Ink::Muted) => "paper-text muted",
        (Face::Regular, Ink::Accent) => "paper-text accent",
        (Face::Strong, Ink::Text | Ink::Rule) => "paper-text strong",
        (Face::Strong, Ink::Muted) => "paper-text strong muted",
        (Face::Strong, Ink::Accent) => "paper-text strong accent",
    }
}

/// Класс линии страницы: цвет — переменной `tokens.css`, как у PDF ролью
/// (`doc::page::Rule::ink`).
const fn rule_class(ink: Ink) -> &'static str {
    match ink {
        Ink::Accent => "paper-rule accent",
        Ink::Text | Ink::Muted | Ink::Rule => "paper-rule",
    }
}

/// Страница — картинкой SVG в сотых долях пункта, как её разложило ядро.
/// Текст — на языке документа (`lang` у картинки), а не окна.
fn sheet_page(
    lang: ReadSignal<Lang>,
    doc_lang: Lang,
    page: &Page,
    number: usize,
    logo: Option<String>,
) -> impl IntoView {
    let marks = page
        .marks
        .iter()
        .map(|mark| match mark {
            Mark::Text(text) => view! {
                <text
                    x=text.x
                    y=text.baseline
                    font-size=text.size
                    class=text_class(text.face, text.ink)
                >
                    {text.text.clone()}
                </text>
            }
            .into_any(),
            Mark::Rule(rule) => view! {
                <line
                    class=rule_class(rule.ink)
                    x1=rule.x1
                    y1=rule.y1
                    x2=rule.x2
                    y2=rule.y2
                    stroke-width=rule.width
                />
            }
            .into_any(),
            Mark::Logo(frame) => match &logo {
                Some(url) => view! {
                    <image
                        href=url.clone()
                        x=frame.x
                        y=frame.y
                        width=frame.width
                        height=frame.height
                        preserveAspectRatio="none"
                    />
                }
                .into_any(),
                None => ().into_any(),
            },
        })
        .collect_view();
    view! {
        <svg
            class="paper-page"
            viewBox=format!("0 0 {PAGE_WIDTH} {PAGE_HEIGHT}")
            lang=doc_lang.code()
            role="img"
            aria-label=move || {
                let lang = lang.get();
                fill(t(lang, Key::PdfPageLabel), &[&i18n::integer(lang, number as i64)])
            }
        >
            <rect class="paper-sheet" width=PAGE_WIDTH height=PAGE_HEIGHT />
            {marks}
        </svg>
    }
}
