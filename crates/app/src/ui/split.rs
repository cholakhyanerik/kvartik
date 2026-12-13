//! Части окна в отдельных файлах wasm (задача 58).
//!
//! Главный wasm несёт то, что нужно рабочему экрану, а экраны, карточка
//! документа и действия, которые нужны только по нажатию, лежат отдельными
//! частями: первый заход
//! скачивает и компилирует меньше (Правило 1; замер — CLAUDE.md, 0.0.18).
//! Режет wasm хук сборки (`crates/sw`), а здесь — точки разреза: функции,
//! объявленные [`split!`]. Её вызов — `async`: при первом вызове окно
//! загружает часть, потом она уже в памяти.
//!
//! Без сети части приходят из кэша service worker: он кладёт туда весь сайт
//! (Правило 2). Заранее, пока человек смотрит на экран, окно загружает их
//! в память ([`preload`]), — но только из этого кэша: на первом заходе
//! service worker и так скачивает их в фоне, и второе скачивание делило бы
//! узкий канал со шрифтами. До того часть грузится по нажатию, и окно
//! говорит «Загрузка…» ([`part`]).
//!
//! Так же — содержимое спрятанных экранов ([`screen`], задача 61): первому
//! заходу нужен только главный экран, и счета, книга, клиенты, профиль
//! и копия (задача 91) рисуются с первого показа. Форма экрана — в его же части, а не в своей:
//! программа разреза кладёт общий код частей в кусок на каждый свой набор
//! частей, которым он нужен, и экраны со своими формами — двенадцать частей —
//! дали 112 кусков вместо 44. Пока service worker ставил лишние файлы по
//! шести соединениям, вкладка книги, нажатая на первом заходе, ждала 7,0 с
//! вместо 3,4 (замер задачи 61; CLAUDE.md, Правило 6). Без экрана форму не
//! открыть, и своя часть ей ничего не даёт.
//!
//! Вид из части встаёт только со стилями частей (задача 171,
//! `platform::styles`): в `<head>` — только правила главного экрана, а полный
//! `base.css` окно включает вместе с первой частью, которую показывает
//! ([`part`], [`dressed`]), — без него экран части был бы голым. Стили легли
//! раньше — вид встаёт сразу; не легли — как часть, которая не загрузилась.
//!
//! Не загрузилась (нет сети, а кэша ещё нет) — функция возвращает `Err`,
//! и окно говорит это словами, а следующее нажатие пробует снова. `#[lazy]`
//! из Leptos так не умеет: он паникует (`expect` в `wasm_split_helpers`
//! 0.2.3), и человек увидел бы плашку сбоя.
//!
//! Тестовый wasm никто не режет (`wasm-bindgen-test-runner` ничего не знает
//! о частях), а неразрезанный не запускается вовсе (CLAUDE.md, Правило 6).
//! Поэтому в тестах функция из [`split!`] — обычная `async fn` того же
//! вида: окно в тестах то же, только без частей.

use std::future::Future;
use std::pin::Pin;

use kvartik_core::i18n::{Key, Lang};
use leptos::prelude::*;
use leptos::wasm_split::SplitLoaderError;

use super::route::{Router, Screen};
use super::tr;
use crate::platform::styles;

/// Работа из части, которую ждут после загрузки (сборка копии,
/// восстановление): через границу части `async fn` не передаётся, а будущее
/// в коробке — да.
pub type Task<T> = Pin<Box<dyn Future<Output = T>>>;

/// Что отдаёт часть, у которой и виды, и работа (задача 161): вид — окну,
/// работу — тому, кто её ждёт (чтение клиентов и документов в части книги,
/// заметки «Что нового» в части новой версии). Точка разреза у части одна, и у неё
/// один тип ответа.
pub enum Done {
    View(AnyView),
    Work(Task<()>),
}

impl Done {
    /// Вид; у работы его нет.
    pub fn view(self) -> AnyView {
        match self {
            Self::View(view) => view,
            Self::Work(_) => ().into_any(),
        }
    }
}

/// Функция в своей части wasm. Возвращает `Result` с
/// [`SplitLoaderError`]: часть может не загрузиться. Аргументы и результат
/// идут через границу части как `extern "C"`, поэтому функция не `async`
/// и без обобщений; работу после загрузки она отдаёт [`Task`].
///
/// `preload` — имя функции, которая только загружает часть (её зовёт
/// [`preload`]).
///
/// Имя функции — имя части: хук сборки называет файл `split_<имя>.wasm`.
/// Поэтому имя у каждой части своё на всё окно: две функции с одним
/// именем в разных модулях программа разреза молча кладёт в одну часть
/// (проверено 2026-10-13: три `form` легли в одну часть на 214 КБ).
macro_rules! split {
    (
        $(#[$meta:meta])*
        $vis:vis fn $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty, preload $preload:ident
        $body:block
    ) => {
        $(#[$meta])*
        #[cfg(not(test))]
        #[::leptos::wasm_split::wasm_split(
            $name,
            wasm_split_path = ::leptos::wasm_split,
            preload($preload),
            fallible
        )]
        $vis fn $name($($arg: $ty),*)
            -> ::core::result::Result<$ret, ::leptos::wasm_split::SplitLoaderError>
        {
            ::core::result::Result::Ok($body)
        }

        // Видимость нужна функции загрузки — её зовёт [`preload`], — а самой
        // функции хватит её модуля: в ней типы этого модуля. Вне тестов
        // `wasm_split` даёт обеим одну видимость.
        $(#[$meta])*
        #[cfg(test)]
        async fn $name($($arg: $ty),*)
            -> ::core::result::Result<$ret, ::leptos::wasm_split::SplitLoaderError>
        {
            ::core::result::Result::Ok($body)
        }

        #[cfg(test)]
        $vis async fn $preload()
            -> ::core::result::Result<(), ::leptos::wasm_split::SplitLoaderError>
        {
            ::core::result::Result::Ok(())
        }
    };
}
pub(super) use split;

/// Вид из части, который ждут: будущее — в коробке, и код ожидания части
/// и её стилей ([`part`], [`dressed`]) — один на все части, а не своя копия
/// у каждой. Своя копия у каждого экрана части стоила главному wasm 2,6 КБ
/// после brotli (задача 171, первая сборка).
pub type Coming = Pin<Box<dyn Future<Output = Result<AnyView, SplitLoaderError>> + Send>>;

/// Вид из части: пока она и стили частей грузятся — «Загрузка…», не
/// загрузилась часть или стили — слова и «Отмена» (`back` — куда
/// вернуться). Загруженная часть рисуется сразу, в том же кадре.
pub fn part(
    lang: ReadSignal<Lang>,
    content: impl Future<Output = Result<AnyView, SplitLoaderError>> + Send + 'static,
    back: impl Fn() + Copy + Send + Sync + 'static,
) -> AnyView {
    waited(lang, Box::pin(content), Callback::new(move |()| back()))
}

/// [`part`] без обобщений.
fn waited(lang: ReadSignal<Lang>, content: Coming, back: Callback<()>) -> AnyView {
    let loading = RwSignal::new(true);
    view! {
        {move || loading.get().then(|| view! {
            <p role="status">{tr(lang, Key::PartLoading)}</p>
        })}
        {Suspend::new(async move {
            // Стили — вместе с частью, а не после неё.
            let styled = styles::ready();
            // Ошибка части — не `Send`, а `Suspend` ждёт будущее `Send`.
            let loaded = content.await.ok();
            let styled = styled.await;
            loading.set(false);
            match loaded {
                Some(content) if styled => content,
                _ => failed(lang, back),
            }
        })}
    }
    .into_any()
}

/// Слова о части, которая не загрузилась, и «Отмена». Кнопка — одна и без
/// ряда `.actions`: ряд снимает у кнопки отступ сверху, а держать его здесь
/// нечему — слова стоят вне формы, и «Отмена» легла бы вплотную к ним
/// (0.0.18–0.0.38).
fn failed(lang: ReadSignal<Lang>, back: Callback<()>) -> AnyView {
    view! {
        <p role="alert">{tr(lang, Key::PartFailed)}</p>
        <button type="button" class="secondary" on:click=move |_| back.run(())>
            <span class="label">{tr(lang, Key::Cancel)}</span>
        </button>
    }
    .into_any()
}

/// Вид из части вне экрана — карточка на главном, строка над экраном,
/// окно, — со стилями частей (задача 171): `None` — часть или стили не
/// загрузились. Стили грузятся вместе с частью, а не после неё.
pub async fn dressed(content: Coming) -> Option<AnyView> {
    let styled = styles::ready();
    let done = content.await.ok();
    if styled.await { done } else { None }
}

/// Содержимое экрана `page` — частью wasm с первого показа (задача 61):
/// первому заходу нужен только главный экран, а каждый экран в главном
/// wasm — около 45 КБ после brotli и четверть секунды рабочего экрана на
/// телефоне (CLAUDE.md, Правило 1). Заголовок экрана — вне части: на него
/// встаёт фокус после перехода (`route::shown`), а окно, открытое сразу на
/// этом экране, рисует часть уже в первом кадре — словами «Загрузка…», а не
/// пустотой. Показанный однажды экран больше не снимается (CLAUDE.md,
/// Правило 2): начатое в форме не пропадает при переходе. Часть не
/// загрузилась — «Отмена» ведёт на главный экран, и следующий показ
/// пробует снова.
pub fn screen<F>(
    lang: ReadSignal<Lang>,
    router: Router,
    page: Screen,
    content: impl Fn() -> F + Copy + Send + Sync + 'static,
) -> impl IntoView
where
    F: Future<Output = Result<AnyView, SplitLoaderError>> + Send + 'static,
{
    let shown = RwSignal::new(untrack(|| router.shows(page)));
    Effect::new(move |_| {
        if router.shows(page) && !shown.get_untracked() {
            shown.set(true);
        }
    });
    let back = move || {
        shown.set(false);
        router.go(Screen::Home);
    };
    move || shown.get().then(|| part(lang, content(), back))
}

/// Все части — в память. Зовёт окно, когда рабочий экран готов и страницей
/// правит service worker: части приходят из его кэша, без сети. Не
/// загрузилась — не беда: загрузится по нажатию. Экраны — первыми: вкладку
/// нажимают раньше, чем открывают форму. Сразу за частью книги — курсы ЦБ
/// с сайта (задача 43): у всех, при открытии; без service worker их
/// запускает окно само, без частей (задача 170, `ui/mod.rs`). Последним —
/// свои цвета заново по выбору (задача 88): у новой версии могли смениться
/// цвета программы, а часть настроек уже в памяти, — и копия для первого
/// кадра вслед за ними
/// (задача 89). Самой первой — маленькая часть новой версии и установки
/// (задача 161): весть о версии, включённой в другой вкладке, приходит, когда
/// кэша этой сборки уже нет, и часть должна быть в памяти до неё. Рядом с ней
/// — стили частей (задача 171): по той же причине — её окно без них не встанет.
pub async fn preload() {
    let styled = styles::ready();
    super::pwa::preload().await;
    let _ = styled.await;
    let _ = super::documents::preload_screen().await;
    let _ = super::ledger::preload_book().await;
    super::ledger::start_rates().await;
    let _ = super::clients::preload_screen().await;
    let _ = super::profile::preload_screen().await;
    let _ = super::backup::preload_screen().await;
    let _ = super::documents::preload_opened().await;
    let _ = super::paper::preload_paper().await;
    let _ = super::backup::preload_make().await;
    let _ = super::backup::preload_open().await;
    let _ = super::backup::preload_restore().await;
    let _ = super::sync::preload_sync().await;
    let _ = super::sync::preload_scanner().await;
    let _ = super::office::preload_office().await;
    let _ = super::settings::preload_settings().await;
    super::settings::refresh().await;
}

#[cfg(all(test, target_arch = "wasm32"))]
mod browser {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::wasm_bindgen_test;
    use web_sys::HtmlElement;

    use super::*;

    /// Слова о несгруженной части и «Отмена» — со стилями сайта: между ними
    /// воздух, а не кнопка вплотную к словам (дефект 0.0.18–0.0.38). Часть
    /// в тестах не грузится, поэтому вид сбоя рисуется сам по себе.
    #[wasm_bindgen_test]
    fn failed_part_keeps_cancel_apart_from_the_words() {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .expect("есть документ");
        let body = document.body().expect("есть <body>");
        let style = document.create_element("style").expect("создаётся");
        style.set_text_content(Some(concat!(
            include_str!("../../style/tokens.css"),
            include_str!("../../style/base.css"),
        )));
        body.append_child(&style).expect("вставляется");
        let host: HtmlElement = document
            .create_element("div")
            .expect("создаётся")
            .unchecked_into();
        body.append_child(&host).expect("вставляется");
        let (lang, _) = signal(Lang::Ru);
        let mounted =
            leptos::mount::mount_to(host.clone(), move || failed(lang, Callback::new(|()| {})));
        let element = |selector: &str| -> HtmlElement {
            host.query_selector(selector)
                .ok()
                .flatten()
                .expect("нарисовано")
                .unchecked_into()
        };
        let (words, cancel) = (element("p[role=alert]"), element("button"));
        let gap = cancel.offset_top() - (words.offset_top() + words.offset_height());
        drop(mounted);
        host.remove();
        style.remove();
        assert!(gap >= 8, "«Отмена» в {gap} точках от слов");
    }
}
