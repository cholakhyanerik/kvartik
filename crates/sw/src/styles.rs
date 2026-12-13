//! Стили первого кадра программы (задача 171): в `<head>` — только те
//! правила `base.css`, что могут сработать на элементах главного wasm,
//! а полный `base.css` — ссылкой, которую браузер не грузит, пока окно не
//! покажет первый вид из части wasm.
//!
//! Зачем: стиль в `<head>` держит первую отрисовку и делит узкий канал
//! первого захода с главным wasm, а больше половины `base.css` — экраны
//! частей (книга, налог, счета, контора, копия, настройки), которым на
//! первом заходе показываться нечего. Подмножество — 27 КБ из 63, после
//! сжатия 6 из 12; первый текст на телефонном профиле — на 0,1 с раньше
//! (docs/measurements.md, 0.0.281).
//!
//! Какое правило может сработать у главного wasm, решают строки его секции
//! данных. Классы окно пишет литералами (`class="…"`, `class:…`), а строку,
//! которую зовёт только код частей, программа разреза кладёт в часть, а не
//! в главный модуль (`wasm.rs`, `strings_in_parts`). Поэтому селектор
//! с классом, которого в главном модуле нет, найдёт элемент, только когда
//! в странице есть вид из части. Правило с хоть одним селектором списка,
//! все классы которого в главном есть, — в подмножестве; правило без
//! классов (`button`, `:root`, `@keyframes`, `::view-transition-…`) — тоже.
//! Поиск — подстрокой, без границ слов: строки в секции данных лежат
//! вплотную, и `row` найдётся и в `arrow`. Лишнее совпадение оставляет
//! правило в подмножестве — это безопасно, лишний килобайт, а не голый
//! экран. Пути к исходникам `.rs` из строк паники вырезаются: у машины
//! автора и у CI они разные (`C:\Users\…` и `/home/runner/…`), и подмножество
//! зависело бы от машины. Класс из числа на конце (`tone-{n}` у кружка
//! с инициалами, `ui/avatar.rs`) ищется ещё и без числа: такого литерала
//! в коде нет.
//!
//! Вид тот же, что с одним `base.css`, — и до загрузки полного файла, и
//! после. До: элементы главного wasm находят только правила подмножества,
//! а оно — те же правила в том же порядке. После: полный файл лежит сразу
//! за подмножеством, и у каждого правила подмножества его копия в полном
//! файле — позже, с той же специфичностью: побеждает то же, что побеждало
//! в одном `base.css`. Перенести правила частей отдельным файлом после
//! основы было бы короче, но сменило бы каскад: правило части, стоявшее
//! раньше правила основы той же специфичности, стало бы позже и сильнее
//! (прототип задачи 171: 322 правила из 398 пришлось бы оставить).
//!
//! Полный файл — тот, что собрал Trunk, под его именем: с хэшем от его
//! байтов, как и было. Подмножество — новым файлом `base-first-<хэш>.css`
//! с хэшем от своих байтов: долгий кэш `/app/*.css` (`_headers`) иначе
//! отдал бы прежнее подмножество под тем же именем. Оба — в списке
//! `sw.js`: его пишет сборка по всем файлам папки программы. Ссылку на
//! полный файл окно включает само (`crates/app/src/platform/styles.rs`):
//! её метка — [`LATER_STYLES`] вместо `stylesheet`.

use std::fs;
use std::ops::Range;
use std::path::Path;

use kvartik_core::release::LATER_STYLES;
use wasmparser::{Parser, Payload};

use super::digest;
use super::wasm::sri;

/// Начало имени файла `base.css` у Trunk: `base-<хэш>.css`.
const BASE: &str = "base-";
/// Начало имени подмножества первого кадра.
const FIRST: &str = "base-first-";

/// Что легло в папку программы.
pub struct Written {
    /// Байты подмножества первого кадра.
    pub first: usize,
    /// Байты полного `base.css`.
    pub full: usize,
}

/// Подмножество `base.css` для первого кадра и ссылки на оба файла
/// в `index.html` папки программы `app_dir`; `wasm` — главный модуль окна.
pub fn write(app_dir: &Path, public_url: &str, wasm: &[u8]) -> Result<Written, String> {
    let page_path = app_dir.join("index.html");
    let page = text(&page_path)?;
    let link = base_link(&page, public_url)?;
    let full_path = app_dir.join(&link.file);
    let css = text(&full_path)?;
    let mut seen = data(wasm)?;
    blank_paths(&mut seen);
    seen.extend_from_slice(page.as_bytes());
    let first = first_frame(&css, &seen)?;
    let name = format!(
        "{FIRST}{}.css",
        digest([("base-first.css", first.as_bytes())])
    );
    let first_path = app_dir.join(&name);
    fs::write(&first_path, &first).map_err(|error| format!("{}: {error}", first_path.display()))?;
    let links = format!(
        "<link rel=stylesheet href=\"{public_url}{name}\" integrity=\"{}\">\
         <link rel={LATER_STYLES} href=\"{public_url}{}\" integrity=\"{}\">",
        sri(first.as_bytes()),
        link.file,
        sri(css.as_bytes()),
    );
    let mut page = page;
    page.replace_range(link.tag, &links);
    fs::write(&page_path, page).map_err(|error| format!("{}: {error}", page_path.display()))?;
    Ok(Written {
        first: first.len(),
        full: css.len(),
    })
}

/// Ссылка Trunk на `base.css` в странице: где тег и имя файла.
#[derive(Debug, PartialEq)]
struct BaseLink {
    tag: Range<usize>,
    file: String,
}

/// Ровно одна ссылка `rel=stylesheet` на `<public_url>base-<хэш>.css`.
/// Trunk пишет её `<link rel="stylesheet" href="…" integrity="…"/>`,
/// а в выпускной сборке разметку сжимает — без кавычек и в другом порядке
/// (по исходникам trunk 0.22.2, `pipelines/css.rs`; minify-html).
fn base_link(page: &str, public_url: &str) -> Result<BaseLink, String> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = page[from..].find("<link") {
        let start = from + at;
        let end = start
            + page[start..]
                .find('>')
                .ok_or("в странице программы оборван тег <link")?
            + 1;
        from = end;
        let attrs = attributes(&page[start + "<link".len()..end - 1]);
        let value = |name: &str| {
            attrs
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        };
        let file = value("href").and_then(|href| href.strip_prefix(public_url));
        if let Some(file) = file
            && value("rel") == Some("stylesheet")
            && file.starts_with(BASE)
            && !file.starts_with(FIRST)
            && file.ends_with(".css")
            && !file.contains('/')
        {
            found.push(BaseLink {
                tag: start..end,
                file: file.to_owned(),
            });
        }
    }
    match <[BaseLink; 1]>::try_from(found) {
        Ok([link]) => Ok(link),
        Err(found) => Err(format!(
            "в странице программы {} ссылок на {public_url}{BASE}<хэш>.css, нужна одна: \
             сменился вывод Trunk или crates/app/index.html (задача 171)",
            found.len()
        )),
    }
}

/// Атрибуты тега: `имя=значение`, `имя="значение"`, `имя='значение'`
/// и `имя` без значения.
fn attributes(tag: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = tag.trim_start();
    while !rest.is_empty() {
        let name_end = rest
            .find(|c: char| c.is_whitespace() || c == '=' || c == '/')
            .unwrap_or(rest.len());
        let name = &rest[..name_end];
        rest = rest[name_end..].trim_start();
        let mut value = String::new();
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            let (text, tail) = match after.chars().next() {
                Some(quote @ ('"' | '\'')) => {
                    let body = &after[1..];
                    let close = body.find(quote).unwrap_or(body.len());
                    (&body[..close], body.get(close + 1..).unwrap_or(""))
                }
                _ => {
                    let close = after.find(char::is_whitespace).unwrap_or(after.len());
                    let text = &after[..close];
                    // `/>` в конце тега без кавычек — не часть значения.
                    let text = if close == after.len() {
                        text.strip_suffix('/').unwrap_or(text)
                    } else {
                        text
                    };
                    (text, &after[close..])
                }
            };
            value = text.to_owned();
            rest = tail;
        }
        if !name.is_empty() {
            out.push((name.to_owned(), value));
        }
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
    }
    out
}

/// Байты секции данных модуля wasm.
fn data(wasm: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for payload in Parser::new(0).parse_all(wasm) {
        if let Payload::DataSection(section) =
            payload.map_err(|error| format!("главный wasm не читается: {error}"))?
        {
            for segment in section {
                let segment = segment
                    .map_err(|error| format!("данные главного wasm не читаются: {error}"))?;
                out.extend_from_slice(segment.data);
                // Граница сегментов — не середина класса.
                out.push(0);
            }
        }
    }
    Ok(out)
}

/// Начала путей к исходникам в строках паники: свои крейты — от папки
/// проекта, чужие и стандартная библиотека — от корня диска или домашней
/// папки (на Windows и в CI).
const PATHS: [&[u8]; 7] = [
    b"crates/",
    b"crates\\",
    b"/rustc/",
    b"/home/",
    b"/Users/",
    b"/opt/",
    b"/root/",
];

/// Пути к исходникам `.rs` — нулями: от начала пути до первого `.rs` без
/// непечатных знаков между ними.
fn blank_paths(bytes: &mut [u8]) {
    let mut at = 0;
    while at < bytes.len() {
        let rest = &bytes[at..];
        let drive = rest.len() > 3
            && rest[0].is_ascii_alphabetic()
            && rest[1] == b':'
            && matches!(rest[2], b'\\' | b'/');
        if drive || PATHS.iter().any(|path| rest.starts_with(path)) {
            let run = rest
                .iter()
                .position(|byte| !(0x20..0x7f).contains(byte))
                .unwrap_or(rest.len());
            if let Some(end) = rest[..run].windows(3).position(|window| window == b".rs") {
                bytes[at..at + end + 3].fill(0);
                at += end + 3;
                continue;
            }
        }
        at += 1;
    }
}

/// Правило CSS: где оно в тексте и что в нём.
#[derive(Debug, PartialEq)]
enum Node {
    /// Правило стиля: селектор и всё правило до `}` включительно.
    Style {
        selector: Range<usize>,
        whole: Range<usize>,
    },
    /// `@media`, `@supports`, `@container`, `@layer` с блоком: заголовок
    /// до `{` и правила внутри.
    Group {
        prelude: Range<usize>,
        children: Vec<Node>,
    },
    /// Остальное — `@keyframes`, `@font-face`, `@property`,
    /// `@view-transition`, `@import`… — целиком.
    Other { whole: Range<usize> },
}

/// Правила текста `css` от `start` до `end`.
fn parse(css: &str, start: usize, end: usize) -> Result<Vec<Node>, String> {
    let bytes = css.as_bytes();
    let mut nodes = Vec::new();
    let mut at = skip_blank(bytes, start, end)?;
    while at < end {
        if bytes[at] == b'}' {
            return Err(format!("CSS: лишняя «}}» в байте {at}"));
        }
        let head_end = scan(bytes, at, end, false)?;
        let head = css[at..head_end].trim();
        if head_end == end {
            return Err(format!("CSS: правило без блока в байте {at}: «{head}»"));
        }
        if bytes[head_end] == b';' {
            if !head.starts_with('@') {
                return Err(format!("CSS: «;» после селектора в байте {at}: «{head}»"));
            }
            nodes.push(Node::Other {
                whole: at..head_end + 1,
            });
            at = skip_blank(bytes, head_end + 1, end)?;
            continue;
        }
        let close = scan(bytes, head_end + 1, end, true)?;
        if close == end {
            return Err(format!("CSS: блок без «}}» с байта {head_end}"));
        }
        let name = head.strip_prefix('@').map(|rule| {
            rule.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .next()
        });
        nodes.push(match name {
            Some(Some("media" | "supports" | "container" | "layer")) => Node::Group {
                prelude: at..head_end,
                children: parse(css, head_end + 1, close)?,
            },
            Some(_) => Node::Other {
                whole: at..close + 1,
            },
            None => Node::Style {
                selector: at..head_end,
                whole: at..close + 1,
            },
        });
        at = skip_blank(bytes, close + 1, end)?;
    }
    Ok(nodes)
}

/// Пробелы и комментарии.
fn skip_blank(bytes: &[u8], mut at: usize, end: usize) -> Result<usize, String> {
    loop {
        while at < end && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if bytes[at..end].starts_with(b"/*") {
            at = comment_end(bytes, at, end)?;
        } else {
            return Ok(at);
        }
    }
}

/// Конец комментария, начатого в `at`.
fn comment_end(bytes: &[u8], at: usize, end: usize) -> Result<usize, String> {
    bytes[at + 2..end]
        .windows(2)
        .position(|window| window == b"*/")
        .map(|close| at + 2 + close + 2)
        .ok_or_else(|| format!("CSS: комментарий без конца с байта {at}"))
}

/// До `{` или `;` вне скобок, строк и комментариев (`block` — до `}`,
/// закрывающей блок, начатый перед `at`). Не нашлось — `end`.
fn scan(bytes: &[u8], mut at: usize, end: usize, block: bool) -> Result<usize, String> {
    let mut depth = 0usize;
    while at < end {
        match bytes[at] {
            b'\\' => at += 1,
            quote @ (b'"' | b'\'') => {
                at += 1;
                while at < end && bytes[at] != quote {
                    if bytes[at] == b'\\' {
                        at += 1;
                    }
                    at += 1;
                }
                if at >= end {
                    return Err("CSS: строка без конца".to_owned());
                }
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = comment_end(bytes, at, end)?;
                continue;
            }
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth = depth.saturating_sub(1),
            b'{' if block => depth += 1,
            b'}' if block => {
                if depth == 0 {
                    return Ok(at);
                }
                depth -= 1;
            }
            b'{' | b';' if !block && depth == 0 => return Ok(at),
            _ => {}
        }
        at += 1;
    }
    Ok(end)
}

/// Подмножество первого кадра: правила, которые могут сработать на
/// элементах главного wasm (шапка модуля), в том же порядке.
fn first_frame(css: &str, seen: &[u8]) -> Result<String, String> {
    fn emit(css: &str, nodes: &[Node], seen: &[u8], out: &mut String) {
        for node in nodes {
            match node {
                Node::Style { selector, whole } => {
                    if can_match(&css[selector.clone()], seen) {
                        out.push_str(&css[whole.clone()]);
                    }
                }
                Node::Group { prelude, children } => {
                    let mut inner = String::new();
                    emit(css, children, seen, &mut inner);
                    if !inner.is_empty() {
                        out.push_str(css[prelude.clone()].trim());
                        out.push('{');
                        out.push_str(&inner);
                        out.push('}');
                    }
                }
                Node::Other { whole } => out.push_str(&css[whole.clone()]),
            }
        }
    }
    let nodes = parse(css, 0, css.len())?;
    let mut out = String::with_capacity(css.len() / 2);
    emit(css, &nodes, seen, &mut out);
    Ok(out)
}

/// Может ли список селекторов найти элемент главного wasm: хоть у одного
/// селектора каждый класс есть в его строках.
fn can_match(selectors: &str, seen: &[u8]) -> bool {
    split_list(selectors)
        .iter()
        .any(|selector| classes(selector).iter().all(|class| present(class, seen)))
}

/// Селекторы списка: по запятым вне скобок и строк.
fn split_list(selectors: &str) -> Vec<&str> {
    let bytes = selectors.as_bytes();
    let (mut out, mut depth, mut start, mut at) = (Vec::new(), 0usize, 0, 0);
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 1,
            quote @ (b'"' | b'\'') => {
                at += 1;
                while at < bytes.len() && bytes[at] != quote {
                    at += 1;
                }
            }
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                out.push(selectors[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
        at += 1;
    }
    out.push(selectors[start..].trim());
    out
}

/// Классы, без которых селектор не найдёт элемента: вне скобок — классы
/// в `:not(…)`, `:is(…)`, `:has(…)` и в значениях атрибутов не обязательны.
/// Класс с `\` — неизвестный: он не делает правило правилом частей.
fn classes(selector: &str) -> Vec<&str> {
    let bytes = selector.as_bytes();
    let (mut out, mut depth, mut at) = (Vec::new(), 0usize, 0);
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 1,
            quote @ (b'"' | b'\'') => {
                at += 1;
                while at < bytes.len() && bytes[at] != quote {
                    at += 1;
                }
            }
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth = depth.saturating_sub(1),
            b'.' if depth == 0 => {
                let start = at + 1;
                let mut end = start;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric()
                        || matches!(bytes[end], b'-' | b'_')
                        || bytes[end] >= 0x80)
                {
                    end += 1;
                }
                if end > start && bytes.get(end) != Some(&b'\\') {
                    out.push(&selector[start..end]);
                }
                at = end;
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    out
}

/// Есть ли класс в строках главного wasm — целиком или без числа на конце.
fn present(class: &str, seen: &[u8]) -> bool {
    let holds = |needle: &[u8]| {
        !needle.is_empty() && seen.windows(needle.len()).any(|window| window == needle)
    };
    let stem = class.trim_end_matches(|c: char| c.is_ascii_digit());
    holds(class.as_bytes()) || (stem.len() < class.len() && holds(stem.as_bytes()))
}

fn text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(css: &str, seen: &str) -> String {
        first_frame(css, seen.as_bytes()).expect("CSS разбирается")
    }

    #[test]
    fn keeps_rules_whose_classes_the_main_module_draws() {
        let css = ".nav{a:1}.ledger{b:2}.nav .ledger{c:3}.nav,.ledger{d:4}button{e:5}";
        assert_eq!(
            first(css, "nav button"),
            ".nav{a:1}.nav,.ledger{d:4}button{e:5}"
        );
    }

    #[test]
    fn groups_keep_only_what_is_inside_them() {
        let css = "@media (min-width:64rem){.nav{a:1}.ledger{b:2}}\
                   @supports (x:y){.ledger{c:3}}@keyframes in{0%{opacity:0}}";
        assert_eq!(
            first(css, "nav"),
            "@media (min-width:64rem){.nav{a:1}}@keyframes in{0%{opacity:0}}"
        );
    }

    #[test]
    fn classes_in_brackets_and_functions_are_not_required() {
        let css = ".nav:not(.ledger){a:1}.nav:has(.ledger){b:2}[data-x=\".ledger\"] .nav{c:3}\
                   :is(.ledger,.nav) span{d:4}";
        assert_eq!(first(css, "nav"), css);
    }

    #[test]
    fn a_number_at_the_end_is_written_by_the_code() {
        assert_eq!(first(".tone-3{a:1}.ledger-2{b:2}", "tone-"), ".tone-3{a:1}");
    }

    #[test]
    fn comments_strings_and_blocks_do_not_confuse_the_reader() {
        let css = "/* .nav{ */ .ledger::before{content:\"}{;\"}\n\
                   .nav /* } */ {a:url(\"x;y\")}\n@import url(x.css);";
        assert_eq!(
            first(css, "nav"),
            ".nav /* } */ {a:url(\"x;y\")}@import url(x.css);"
        );
    }

    #[test]
    fn broken_css_is_an_error_not_a_silent_cut() {
        for css in [
            ".nav{a:1",
            ".nav{a:1}}",
            "/* .nav",
            ".nav{content:\"}",
            ".nav;",
        ] {
            assert!(first_frame(css, b"nav").is_err(), "{css}");
        }
    }

    #[test]
    fn escaped_classes_stay_in_the_first_frame() {
        assert_eq!(first(".w-1\\/2{a:1}", ""), ".w-1\\/2{a:1}");
    }

    #[test]
    fn source_paths_are_not_class_names() {
        let mut bytes = b"navcrates\\app\\src\\ui\\onboarding.rs\0C:\\Users\\x\\.cargo\\registry\\leptos\\src\\lib.rs/rustc/abc/library/core/src/cell/lazy.rsrow".to_vec();
        blank_paths(&mut bytes);
        let text = String::from_utf8_lossy(&bytes).replace('\0', "");
        assert_eq!(text, "navrow");
    }

    #[test]
    fn finds_the_base_link_of_both_builds() {
        for page in [
            "<head><link rel=\"stylesheet\" href=\"/app/tokens-1.css\" integrity=\"sha384-a\"/>\
             <link rel=\"stylesheet\" href=\"/app/base-2.css\" integrity=\"sha384-b\"/></head>",
            "<head><link href=/app/tokens-1.css integrity=sha384-a rel=stylesheet>\
             <link href=/app/base-2.css integrity=sha384-b rel=stylesheet></head>",
        ] {
            let link = base_link(page, "/app/").expect("ссылка есть");
            assert_eq!(link.file, "base-2.css");
            assert!(
                page[link.tag.clone()].starts_with("<link") && page[link.tag].contains("base-2")
            );
        }
        assert!(base_link("<link href=/app/tokens-1.css rel=stylesheet>", "/app/").is_err());
        // Страница, уже прошедшая сборку: ссылки `stylesheet` на полный файл
        // в ней нет — ни подмножество, ни ссылка с меткой ею не считаются.
        let done = format!(
            "<link rel=stylesheet href=\"/app/{FIRST}1.css\"><link rel={LATER_STYLES} href=\"/app/base-2.css\">"
        );
        assert!(base_link(&done, "/app/").is_err());
    }

    #[test]
    fn writes_both_files_and_links() {
        let dir = std::env::temp_dir().join(format!("kvartik-styles-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("папка");
        let css = ".nav{a:1}.ledger{b:2}";
        fs::write(dir.join("base-2.css"), css).expect("css");
        fs::write(
            dir.join("index.html"),
            "<head><link href=/app/base-2.css integrity=sha384-b rel=stylesheet><script></script></head>",
        )
        .expect("страница");
        // Модуль wasm с одним сегментом данных «nav».
        let wasm = wasm_encoder_module(b"nav");
        let written = write(&dir, "/app/", &wasm).expect("пишется");
        assert_eq!((written.first, written.full), (9, css.len()));
        let page = fs::read_to_string(dir.join("index.html")).expect("страница");
        let first = fs::read_dir(&dir)
            .expect("папка")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .find(|name| name.starts_with(FIRST))
            .expect("подмножество легло");
        assert_eq!(
            fs::read_to_string(dir.join(&first)).expect("css"),
            ".nav{a:1}"
        );
        assert_eq!(
            page,
            format!(
                "<head><link rel=stylesheet href=\"/app/{first}\" integrity=\"{}\">\
                 <link rel={LATER_STYLES} href=\"/app/base-2.css\" integrity=\"{}\">\
                 <script></script></head>",
                sri(b".nav{a:1}"),
                sri(css.as_bytes())
            )
        );
        let _ = fs::remove_dir_all(&dir);
    }

    fn wasm_encoder_module(bytes: &[u8]) -> Vec<u8> {
        let mut module = wasm_encoder::Module::new();
        let mut memory = wasm_encoder::MemorySection::new();
        memory.memory(wasm_encoder::MemoryType {
            minimum: 1,
            maximum: None,
            memory64: false,
            shared: false,
            page_size_log2: None,
        });
        module.section(&memory);
        let mut data = wasm_encoder::DataSection::new();
        data.active(
            0,
            &wasm_encoder::ConstExpr::i32_const(0),
            bytes.iter().copied(),
        );
        module.section(&data);
        module.finish()
    }
}
