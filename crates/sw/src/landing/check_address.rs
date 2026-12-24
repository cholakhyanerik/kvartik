//! Строка «это адрес проверки: оплата не настоящая» (решение человека
//! 2026-12-24) — на «Купить» и на странице заказа предпросмотра.
//!
//! Предпросмотр — та же сборка на своём адресе, но заказы там принимает
//! тестовый шлюз, а адрес открыт всем: и специалисту банка, и тому, кто нашёл
//! его в репозитории. Без строки он вписал бы настоящую карту. На kvartik.com
//! этой строки быть не может ни при каких условиях: там оплата настоящая,
//! и строка отговорила бы покупателя.
//!
//! Поэтому в собранный сайт она не попадает ни одним байтом — ни страницей, ни
//! скриптом, который решал бы по адресу, показать ли её. Сборка пишет её рядом,
//! в свою папку (`dist-check/`), — файлом [`FILE`]: страница, место на ней
//! и готовая разметка из таблицы строк. Вставляет её выкладка CI, и только
//! в папку предпросмотра (`tools/deploy/check-address.mjs`), а папку с нею
//! ветке `main` — сайту всем — не отдаёт `tools/deploy/deploy.sh`.

use super::*;

/// Файл строк в папке `--check-address`.
pub(super) const FILE: &str = "address.json";

/// Примета строки в разметке: по ней `check-address.mjs` узнаёт страницу со
/// строкой (там она — `MARK`; сверяет тест `crates/app/tests/check_address.rs`).
pub(super) const MARK: &str = "data-check-address";

/// Место строки — первой в статье страницы: её видно раньше формы и кнопки,
/// а сама форма и порядок оплаты прежние.
const BUY_PLACE: &str = "      <article class=\"legal buy\">\n";
const ORDER_PLACE: &str = "      <article class=\"legal buy ordered\" data-order>\n";

/// Строка на языке `lang` — плашкой подтверждения `.confirm` и цветом ошибки
/// `.error`, жирным: своих стилей у неё нет, иначе они лежали бы и на
/// kvartik.com. Не рамкой `.box`: у той нет отступа снаружи, и заголовок
/// страницы прилипал к ней.
fn notice(lang: Lang) -> String {
    format!(
        "        <p class=\"confirm error\" role=\"note\" {MARK}><strong>{}</strong></p>\n",
        escape(t(lang, Key::CheckAddressNotice))
    )
}

/// Строки всех страниц — текстом [`FILE`]. Место на каждой странице сайта
/// `site` и накладки учётной записи `overlay` — ровно одно: она заменяет те же
/// страницы, и строка ложится и на неё. Нет места или их два — ошибка сборки,
/// а не предпросмотр без строки.
pub(super) fn file(
    site: &[(String, String)],
    overlay: &[(String, String)],
) -> Result<String, String> {
    let mut pages = Vec::new();
    for lang in Lang::ALL {
        for (page, place) in [
            (page_file(buy_path(lang)), BUY_PLACE),
            (page_file(&order_path(lang)), ORDER_PLACE),
        ] {
            for (whose, files) in [("сайта", site), ("накладки", overlay)] {
                let count = files
                    .iter()
                    .find(|(name, _)| *name == page)
                    .map_or(0, |(_, html)| html.matches(place).count());
                if count != 1 {
                    return Err(format!(
                        "{page} ({whose}): место «{}» для строки адреса проверки не одно, а \
                         {count} — изменилась разметка страницы? \
                         (crates/sw/src/landing/check_address.rs)",
                        place.trim()
                    ));
                }
            }
            pages.push(serde_json::json!({
                "page": page,
                "after": place,
                "html": notice(lang),
            }));
        }
    }
    Ok(serde_json::Value::Array(pages).to_string())
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Temp, build, names, sources};
    use super::*;

    /// Строка — на шести страницах, на языке каждой, и только в своей папке:
    /// ни в одном файле сайта и накладки учётной записи нет ни её приметы, ни
    /// её слов. На kvartik.com уходит ровно эта сборка (решение человека
    /// 2026-12-24: «на kvartik.com её нет ни при каких условиях»).
    #[test]
    fn the_notice_is_beside_the_site_and_never_in_it() {
        let temp = Temp::new("check-address");
        sources(&temp);
        fs::create_dir_all(temp.0.join("stage")).expect("папка сборки");
        build(&temp).expect("сайт собирается");
        let mut wrong = Vec::new();

        let text = fs::read_to_string(temp.0.join("check").join(FILE)).expect("строки читаются");
        let pages: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON");
        let mut want: Vec<String> = Lang::ALL
            .into_iter()
            .flat_map(|lang| [page_file(buy_path(lang)), page_file(&order_path(lang))])
            .collect();
        let mut got: Vec<String> = Vec::new();
        for one in &pages {
            let field = |name: &str| one[name].as_str().unwrap_or_default().to_owned();
            let (page, after, html) = (field("page"), field("after"), field("html"));
            let lang = Lang::ALL
                .into_iter()
                .find(|lang| {
                    page == page_file(buy_path(*lang)) || page == page_file(&order_path(*lang))
                })
                .unwrap_or_else(|| panic!("чужая страница {page}"));
            if !html.contains(MARK) || !html.contains(&escape(t(lang, Key::CheckAddressNotice))) {
                wrong.push(format!("{page}: строка не та — {html}"));
            }
            for folder in ["stage", "accounts"] {
                let body = fs::read_to_string(temp.0.join(folder).join(&page)).expect("страница");
                if body.matches(&after).count() != 1 {
                    wrong.push(format!("{folder}/{page}: место не одно"));
                }
            }
            got.push(page);
        }
        want.sort();
        got.sort();
        if got != want {
            wrong.push(format!("страницы строки: {got:?}, а ждали {want:?}"));
        }

        let mut looked = 0;
        for folder in ["stage", "accounts"] {
            let dir = temp.0.join(folder);
            for name in names(&dir) {
                let bytes = fs::read(dir.join(&name)).expect("файл читается");
                let body = String::from_utf8_lossy(&bytes);
                looked += 1;
                let mut marks = vec![MARK.to_owned()];
                for lang in Lang::ALL {
                    marks.push(t(lang, Key::CheckAddressNotice).to_owned());
                    marks.push(escape(t(lang, Key::CheckAddressNotice)));
                }
                for mark in marks {
                    if body.contains(&mark) {
                        wrong.push(format!("{folder}/{name}: «{mark}»"));
                    }
                }
            }
        }
        assert!(looked > 80, "файлов мало: {looked} — проверка не видит");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
