//! Свои цвета на странице (задача 88): палитра человека — переменными на
//! `<html>` — и тема окна, тёмная или светлая (задача 168). Что за палитра,
//! решает ядро (`kvartik_core::theme`), а здесь — только поставить её
//! и снять.
//!
//! Переменные — через CSSOM (`style.setProperty`): атрибут `style`
//! в разметке CSP сайта не пускает, а CSSOM — пускает (CLAUDE.md,
//! Правило 6). Свойство на самом `<html>` сильнее обеих тем `tokens.css`,
//! и тема окна палитру человека не перебивает — так и задумано (решение
//! человека 2026-11-09). С ней — `color-scheme`: полосы прокрутки и поля дат
//! браузер рисует в тон выбранной палитре, а не теме окна.
//!
//! Первый кадр, до wasm, палитру берёт у service worker (задача 89): окно
//! кладёт копию палитры стилем (`kvartik_core::theme::Sheet`) в кэш
//! [`COPY_CACHE`], а service worker вписывает в страницу программы ссылку на
//! неё с её отметкой (`crates/app/public/sw.js`). Своего скрипта в странице
//! нет — встроенный CSP не пускает (Правило 13), — а стиль приходит из кэша,
//! без круга сети (Правило 1). Окно, встав, ставит ту же палитру на `<html>`
//! само ([`put`]) — она сильнее любого стиля, — а ссылку снимает часть
//! настроек после запуска ([`take_copy`]). Копия — не в базе устройства
//! `kvartik-device`, а в Cache Storage: его service worker и так читает на
//! каждом переходе, а соединение с базой из service worker мешало бы её новой
//! версии (`.claude/rules/pitfalls/indexeddb.md`, «Старая вкладка молча держит
//! базу»). Первый заход и браузер без service worker — без ссылки: страница в
//! цветах программы, как до 0.0.156. Светлая тема без своих цветов — тоже
//! копией: её палитрой (`ui/settings.rs`, `first_frame`), иначе первый кадр
//! у выбравшего её был бы тёмным.

use js_sys::{Object, Reflect};
use kvartik_core::theme::{Paint, Scheme, Sheet};
use wasm_bindgen::JsCast;
use web_sys::{Cache, CssStyleDeclaration, HtmlElement, Response, ResponseInit};

/// Кэш копии палитры. Не сборки: имя не начинается с `kvartik-`, и новая
/// версия программы, встав, его не удаляет (`activate` в `sw.js`), — иначе
/// первый кадр после каждого обновления был бы в цветах программы. Те же
/// имена — в `sw.js`, и разойтись им не даёт тест ниже.
pub const COPY_CACHE: &str = "kvartik.look";
/// Адрес копии — в папке программы, от адреса страницы, как его видит
/// service worker от своего.
const COPY_FILE: &str = "look.css";
/// Тема и отметка копии — заголовками её ответа: service worker ставит тему
/// мета-тегу `color-scheme`, а отметку — ссылке (`data-look`).
const COPY_SCHEME: &str = "Kvartik-Scheme";
const COPY_MARK: &str = "Kvartik-Mark";

/// Тема окна (задача 168) — меткой `data-theme="light"` на `<html>`: у
/// светлой темы она есть, у тёмной — основной — её нет. Какие цвета у
/// каждой, решает `tokens.css` (`:root` и `:root[data-theme="light"]`),
/// а не этот код; тема по настройке системы не действует (решение человека
/// 2026-12-12). Как кружок у курсора — атрибутом, а не разметкой окна.
pub fn set_theme(scheme: Scheme) {
    let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
    else {
        return;
    };
    let _ = match scheme {
        Scheme::Light => root.set_attribute("data-theme", Scheme::Light.code()),
        Scheme::Dark => root.remove_attribute("data-theme"),
    };
    tint_bar();
}

/// Полоса окна — мета-тег `theme-color` (задача 168, по слову человека
/// 2026-12-12): цвет фона страницы, `--surface` темы окна или своих цветов,
/// а не всегда ночной. Им Chrome на Android красит полосу адреса и окно
/// установленной программы (у неё мета-тег сильнее `theme_color` манифеста,
/// а тот — ночной, основная тема): у светлой темы полоса иначе была бы
/// тёмной над светлым окном. Цвет — у самой страницы (`getComputedStyle`),
/// а не литералом в коде (Правило 4); мета-тега нет — окно его ставит.
/// Первый кадр у выбравшего светлую тему или свои цвета ставит service
/// worker из копии палитры (`sw.js`, `dressed`).
fn tint_bar() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(root) = document.document_element() else {
        return;
    };
    let Some(color) = window
        .get_computed_style(&root)
        .ok()
        .flatten()
        .and_then(|style| style.get_property_value("--surface").ok())
    else {
        return;
    };
    let color = color.trim();
    if color.is_empty() {
        return;
    }
    let meta = match document
        .query_selector("meta[name=theme-color]")
        .ok()
        .flatten()
    {
        Some(meta) => meta,
        None => {
            let Some(head) = document.query_selector("head").ok().flatten() else {
                return;
            };
            let Ok(meta) = document.create_element("meta") else {
                return;
            };
            let _ = meta.set_attribute("name", "theme-color");
            let _ = head.append_child(&meta);
            meta
        }
    };
    let _ = meta.set_attribute("content", color);
}

/// Поставить палитру из записи устройства при открытии
/// (`kvartik_core::theme::painted`): пары «переменная — цвет» как есть, до
/// первой отрисовки.
pub fn put(scheme: Scheme, colors: &[(&str, &str)]) {
    let Some(style) = root_style() else {
        return;
    };
    for &(name, color) in colors {
        let _ = style.set_property(name, color);
    }
    let _ = style.set_property("color-scheme", scheme.code());
    tint_bar();
}

/// Кружок у курсора — атрибутом `data-cursor` на `<html>`: рисовать ли его,
/// решают стили (`style/base.css`), а не разметка, и выключенный не
/// рисуется вовсе.
pub fn show_cursor(on: bool) {
    let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
    else {
        return;
    };
    let _ = if on {
        root.set_attribute("data-cursor", "")
    } else {
        root.remove_attribute("data-cursor")
    };
}

/// Поставить палитру на страницу — или, `None`, снять её: окно снова в цветах
/// программы и в своей теме. Переменные новой палитры ставятся поверх
/// прежних, без снятия: между ними окно не мигает цветами программы.
pub fn paint(palette: Option<&Paint>) {
    let Some(style) = root_style() else {
        return;
    };
    match palette {
        Some(palette) => {
            for (name, color) in palette.colors.iter() {
                let _ = style.set_property(name, &color.hex());
            }
            let _ = style.set_property("color-scheme", palette.scheme.code());
        }
        None => {
            // Снимаются все переменные `<html>`: других, кроме палитры, окно
            // ему не ставит (точку мыши `ui/motion.rs` пишет на кнопках
            // и карточках). С конца: снятое сдвигает номера следующих.
            for at in (0..style.length()).rev() {
                let name = style.item(at);
                if name.starts_with("--") {
                    let _ = style.remove_property(&name);
                }
            }
            let _ = style.remove_property("color-scheme");
            // И копия первого кадра, если часть ещё не сняла её ссылку:
            // иначе палитра осталась бы на странице стилем.
            let _ = take_copy();
        }
    }
    tint_bar();
}

/// Стиль самого `<html>`; `None` — документа нет.
fn root_style() -> Option<CssStyleDeclaration> {
    let root = web_sys::window()?.document()?.document_element()?;
    Some(root.unchecked_into::<HtmlElement>().style())
}

/// Ссылка на копию палитры, которую вписал service worker: снять её и
/// сказать её отметку; `None` — ссылки нет. Зовёт часть настроек после
/// запуска и [`paint`] без палитры: дальше палитру держит окно, и «Вернуть
/// цвета программы» не осталось бы под стилем копии. Копия без записи
/// устройства (убрать её не удалось) видна до загрузки части — секунду-другую
/// на открытии — и потом снимается вместе с самой копией. Пустая отметка —
/// ссылка не та, и копию часть настроек перепишет.
pub fn take_copy() -> Option<String> {
    let link = web_sys::window()?
        .document()?
        .query_selector("link[data-look]")
        .ok()
        .flatten()?;
    let mark = link.get_attribute("data-look").unwrap_or_default();
    link.remove();
    Some(mark)
}

/// Положить копию палитры в кэш [`COPY_CACHE`] — её отдаст service worker
/// при следующем открытии. Не вышло — не беда: открытие начнётся в цветах
/// программы, а при следующем запуске часть настроек увидит, что отметка у
/// страницы не та, и запишет снова. Кэша нет без HTTPS (`[SecureContext]`):
/// тогда нет и service worker.
pub async fn keep_copy(sheet: &Sheet) {
    let Some(caches) = web_sys::window().and_then(|window| window.caches().ok()) else {
        return;
    };
    let headers = Object::new();
    for (name, value) in [
        ("Content-Type", "text/css; charset=utf-8"),
        (COPY_SCHEME, sheet.scheme.code()),
        (COPY_MARK, sheet.mark.as_str()),
    ] {
        let _ = Reflect::set(&headers, &name.into(), &value.into());
    }
    // Заголовки — через `Reflect`, а не сеттером `ResponseInit`: каждый
    // импорт JS держит главный wasm, даже когда его зовёт только часть
    // (замер задачи 89), а `Reflect::set` в нём уже есть.
    let init = ResponseInit::new();
    let _ = Reflect::set(&init, &"headers".into(), &headers);
    let Ok(response) = Response::new_with_opt_str_and_init(Some(&sheet.css), &init) else {
        return;
    };
    let Ok(cache) = caches.open(COPY_CACHE).await else {
        return;
    };
    let _ = cache
        .unchecked_into::<Cache>()
        .put_with_str(COPY_FILE, &response)
        .await;
}

/// Убрать копию палитры: своих цветов больше нет, и первый кадр — в цветах
/// программы.
pub async fn drop_copy() {
    if let Some(caches) = web_sys::window().and_then(|window| window.caches().ok()) {
        let _ = caches.delete(COPY_CACHE).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Имена копии палитры у окна и у service worker — одни: разойдись они,
    /// service worker не нашёл бы копию, и ошибки не было бы нигде.
    #[test]
    fn the_service_worker_knows_the_copy() {
        let sw = include_str!("../../public/sw.js");
        for needed in [
            format!(r#"const LOOK = "{COPY_CACHE}";"#),
            format!(r#"const SHEET = "{COPY_FILE}";"#),
            format!(r#"get("{COPY_SCHEME}")"#),
            format!(r#"get("{COPY_MARK}")"#),
            "data-look=".to_owned(),
            // Полоса окна первого кадра — `--surface` копии (задача 168).
            "--surface:".to_owned(),
            r#"name="theme-color""#.to_owned(),
        ] {
            assert!(sw.contains(&needed), "в sw.js нет {needed}");
        }
        assert!(
            !COPY_CACHE.starts_with("kvartik-"),
            "кэш копии удалила бы новая версия"
        );
    }
}
