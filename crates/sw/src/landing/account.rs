//! Учётная запись покупателя на сайте (задача 179, сессия 2): страница
//! `/account/` и то, что появляется с ней на остальных страницах, — «Учётная
//! запись» в меню, «Войти» на «Купить», блок «Добавить к учётной записи» у заказа.
//!
//! Включает учётную запись одна настройка Cloudflare — `ACCOUNTS`
//! (`_worker.js`, `accountsOpen`), и пока её нет, сайт обязан выглядеть как
//! без неё: ни ссылок, ни страницы (слово человека 2026-12-22). Готовый HTML
//! настройки не видит, а спрашивать функцию на каждой странице сайта нельзя,
//! поэтому страницы с учётной записью — **накладкой**: сборка пишет сайт как
//! прежде, а рядом, в свою папку (`dist-accounts/`), — только те файлы,
//! которые с учётной записью другие или новые. Кладёт накладку на сайт
//! выкладка CI, когда у окружения выкладки есть настройка `ACCOUNTS`
//! (`tools/deploy/accounts.mjs`); нет её — на сайт не попадает ни один байт
//! отсюда, и `/account/` отвечает страницей 404, как любой неизвестный адрес.
//!
//! Страницы накладки — те же страницы сайта со вставками ([`overlay`]):
//! каждая встаёт у места, которое на странице ровно одно, иначе сборка
//! останавливается. Поэтому код страниц (`landing.rs`) об учётной записи не
//! знает, и выключенный сайт от неё не меняется.

use super::*;

/// Источники накладки в папке `--site`.
const STYLE: &str = "account.css";
const SCRIPT: &str = "account.js";

/// Числа учётной записи — те, что держит функция сайта (`_worker.js`:
/// `MIN_PASSWORD`, `CONFIRM_MS`, `UNCONFIRMED_MS`, `LETTERS_PER_DAY`,
/// `MAX_PAUSE_MS`, `ATTEMPT_WINDOW_MS`, `KEEP_UNPAID_MS`); что они одни,
/// сверяет тест `the_account_page_names_the_numbers_of_the_server`.
const MIN_PASSWORD: u32 = 10;
/// Функция берёт пароль до 256 байт — это 128 армянских или русских букв:
/// столько знаков и обещает страница.
const MAX_PASSWORD: u32 = 128;
const CONFIRM_HOURS: u32 = 24;
const UNCONFIRMED_DAYS: u32 = 7;
const LETTERS_PER_DAY: u32 = 5;
const PAUSE_MINUTES: u32 = 15;
const BUSY_MINUTES: u32 = 10;
const UNPAID_DAYS: u32 = 30;

/// Адрес страницы учётной записи — рядом со страницей языка: `/account/`,
/// `/ru/account/`, `/en/account/`. Навсегда: на него ведут ссылки писем
/// (`ACCOUNT_PAGES` в `_worker.js`; сверяет тест `crates/app/tests/server.rs`).
pub(super) fn path(lang: Lang) -> String {
    format!("{}account/", url(lang))
}

/// Стили и скрипт накладки под именами с хэшем.
struct Own {
    css: String,
    js: String,
}

/// Файлы накладки: страницы сайта `files` (имя файла и HTML) с учётной
/// записью и файлы её самой. Не страницы — карта сайта, `robots.txt` — те же,
/// и в накладку не идут: страница учётной записи — `noindex`. `css` и `js` —
/// файлы сайта, `privacy_day` — день действующей редакции политики
/// (`ГГГГ-ММ-ДД`): его шлёт регистрация.
#[allow(clippy::too_many_arguments)]
pub(super) fn overlay(
    files: &[(String, String)],
    site: &Path,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
    privacy_day: &str,
) -> Result<Vec<(String, String)>, String> {
    let read = |name: &str| {
        let path = site.join(name);
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let (style, script) = (uncommented(&read(STYLE)?), read(SCRIPT)?);
    let own = Own {
        css: format!("kvartik-site-{}.css", digest([(STYLE, style.as_bytes())])),
        js: format!("kvartik-site-{}.js", digest([(SCRIPT, script.as_bytes())])),
    };
    let mut out = Vec::new();
    for (name, html) in files.iter().filter(|(name, _)| name.ends_with(".html")) {
        let lang = lang_of(name);
        let mut html = in_menu(name, html, lang)?;
        if *name == page_file(buy_path(lang)) {
            html = on_buy(name, &with_own(name, &html, css, js, &own)?, lang)?;
        } else if *name == page_file(&order_path(lang)) {
            html = on_order(name, &with_own(name, &html, css, js, &own)?, lang)?;
        }
        out.push((name.clone(), html));
    }
    for lang in Lang::ALL {
        let name = page_file(&path(lang));
        let html = page(lang, css, js, app, checked, marks, privacy_day)?;
        out.push((name.clone(), with_own(&name, &html, css, js, &own)?));
    }
    out.push((own.css, style));
    out.push((own.js, script));
    Ok(out)
}

/// Язык страницы — по её папке: `ru/…`, `en/…`, остальное — армянский корень.
fn lang_of(name: &str) -> Lang {
    Lang::ALL
        .into_iter()
        .find(|lang| {
            let folder = url(*lang).trim_start_matches('/');
            !folder.is_empty() && name.starts_with(folder)
        })
        .unwrap_or(Lang::Am)
}

/// Вставить `piece` в страницу `name` сразу после `mark` (`after`) или перед
/// ним. Место на странице — ровно одно: нет его или их два — ошибка сборки,
/// а не страница без ссылки или с двумя.
fn insert(name: &str, html: &str, mark: &str, piece: &str, after: bool) -> Result<String, String> {
    let count = html.matches(mark).count();
    let Some((before, rest)) = html.split_once(mark).filter(|_| count == 1) else {
        return Err(format!(
            "{name}: место «{}» для учётной записи не одно, а {count} — изменилась разметка \
             страницы? (crates/sw/src/landing/account.rs)",
            mark.trim()
        ));
    };
    Ok(if after {
        format!("{before}{mark}{piece}{rest}")
    } else {
        format!("{before}{piece}{mark}{rest}")
    })
}

/// Пункт меню сайта так, как его пишет `top_with`.
fn item(href: &str, key: Key, lang: Lang) -> String {
    format!(
        "              <li><a href=\"{href}\"><span class=\"label\">{}</span></a></li>\n",
        escape(t(lang, key))
    )
}

/// «Учётная запись» в меню — в группе «Купить», за «Мои заказы». Не «Войти»:
/// пункт видит и вошедший, а спрашивать функцию, кто он, на каждой странице
/// сайта нельзя (слово человека 2026-12-22).
fn in_menu(name: &str, html: &str, lang: Lang) -> Result<String, String> {
    let orders = item(
        &format!("{}#orders", buy_path(lang)),
        Key::SiteMenuOrders,
        lang,
    );
    let own = item(&path(lang), Key::AccountMenu, lang);
    insert(name, html, &orders, &own, true)
}

/// Меню сайта с «Учётной записью» — для самой страницы учётной записи: её пункт
/// открыт, и группа «Купить» раскрыта (`top_with`).
fn menu(lang: Lang, checked: Option<Date>) -> Vec<MenuGroup> {
    let mut groups = site_menu(lang, checked);
    let orders = format!("{}#orders", buy_path(lang));
    for group in &mut groups {
        if let Some(at) = group.items.iter().position(|item| item.href == orders) {
            let own = MenuItem::new(t(lang, Key::AccountMenu), path(lang));
            group.items.insert(at + 1, own);
        }
    }
    groups
}

/// Стили и скрипт накладки — сразу за файлами сайта: стили позже в каскаде,
/// а скрипт (`defer`, по порядку) берёт имена у скрипта сайта.
fn with_own(name: &str, html: &str, css: &str, js: &str, own: &Own) -> Result<String, String> {
    let style = |file: &str| format!("    <link rel=\"stylesheet\" href=\"/{file}\" />\n");
    let script = |file: &str| format!("    <script src=\"/{file}\" defer></script>\n");
    let html = insert(name, html, &style(css), &style(&own.css), true)?;
    insert(name, &html, &script(js), &script(&own.js), true)
}

/// «Купить»: рядом с «Мои заказы» — «Войти», а у вошедшего — «Мои покупки»,
/// и слова у формы, что заказ ляжет туда. Кто вошёл, решает скрипт.
fn on_buy(name: &str, html: &str, lang: Lang) -> Result<String, String> {
    let link = path(lang);
    let head = format!(
        "          <p class=\"actions\" data-account-buy><a class=\"button secondary\" href=\"{link}\" data-out><span class=\"label\">{}</span></a><a class=\"button secondary\" href=\"{link}\" data-in hidden><span class=\"label\">{}</span></a></p>\n",
        escape(t(lang, Key::AccountSignIn)),
        escape(t(lang, Key::AccountPurchases)),
    );
    let lead = format!(
        "          <p class=\"lead\">{}</p>\n",
        escape(t(lang, Key::BuyLead))
    );
    let html = insert(name, html, &lead, &head, false)?;
    let note = format!(
        "            <p class=\"hint\" data-account-note hidden>{}</p>\n",
        escape(&fill(
            t(lang, Key::AccountBuySigned),
            &[t(lang, Key::AccountPurchases)]
        ))
    );
    insert(
        name,
        &html,
        "            <div class=\"problems\" role=\"status\">\n",
        &note,
        false,
    )
}

/// Страница заказа: перед «Как вернуться к ключу» — учётная запись. У
/// невошедшего — «Войти», у вошедшего — «Добавить к учётной записи» или, если
/// заказ уже там, ссылка на «Мои покупки». А в «Как вернуться к ключу» —
/// вторая строка вместо «„Купить“ в этом браузере помнит»: заказ учётной
/// записи уходит из браузера вместе с выходом (`data-keep-account`; какая из
/// двух верна и верна ли хоть одна, решает скрипт).
fn on_order(name: &str, html: &str, lang: Lang) -> Result<String, String> {
    let text = |key: Key| escape(t(lang, key));
    let purchases = t(lang, Key::AccountPurchases);
    let own = format!("<a href=\"{}\">{}</a>", path(lang), escape(purchases));
    let problems: String = [
        ("taken", text(Key::AccountTaken)),
        ("not found", gone(lang)),
        ("other", text(Key::AccountOther)),
    ]
    .iter()
    .map(|(codes, words)| {
        format!("              <p class=\"error\" data-problem=\"{codes}\" hidden>{words}</p>\n")
    })
    .collect();
    let block = format!(
        r#"        <section data-account-order aria-labelledby="order-account" hidden>
          <h2 id="order-account">{title}</h2>
          <div data-say="out" hidden>
            <p>{out}</p>
            <p class="actions"><a class="button secondary" href="{link}"><span class="label">{sign_in}</span></a></p>
          </div>
          <div data-say="add" hidden>
            <p class="actions"><button class="button secondary" type="button" data-attach><span class="label">{add}</span></button></p>
            <div class="problems" role="status">
{problems}            </div>
          </div>
          <p data-say="in" hidden>{inside}</p>
        </section>
"#,
        title = text(Key::AccountTitle),
        out = escape(&fill(t(lang, Key::AccountOrderOut), &[purchases])),
        link = path(lang),
        sign_in = text(Key::AccountSignIn),
        add = text(Key::AccountOrderAdd),
        inside = linked(t(lang, Key::AccountOrderIn), &own),
    );
    let html = insert(
        name,
        html,
        "        <section class=\"keep\" aria-labelledby=\"keep\">\n",
        &block,
        false,
    )?;
    let buy = format!("<a href=\"{}\">{}</a>", buy_path(lang), text(Key::BuyLink));
    let browser = format!(
        "            <li>{}</li>\n",
        linked(t(lang, Key::OrderKeepBrowser), &buy)
    );
    let kept = format!(
        "            <li data-keep-account hidden>{}</li>\n",
        linked(t(lang, Key::AccountOrderKeep), &own)
    );
    insert(name, &html, &browser, &kept, true)
}

/// «Заказа на сайте больше нет» — с тем, сколько хранится неоплаченный.
fn gone(lang: Lang) -> String {
    escape(&fill(
        t(lang, Key::AccountGone),
        &[&UNPAID_DAYS.to_string()],
    ))
}

/// Поле почты формы. `autocomplete="email"` — менеджер паролей держит вход
/// под ней (запись 179).
fn email_field(lang: Lang) -> String {
    format!(
        "              <label class=\"field\"><span>{}</span>\n                <input name=\"email\" type=\"email\" autocomplete=\"email\" inputmode=\"email\" spellcheck=\"false\" /></label>\n",
        escape(t(lang, Key::AccountEmail))
    )
}

/// Поле пароля `name` с подписью `label`: прежнего (`current-password`) или
/// нового — с «от скольких знаков» под ним (`hint` — id подсказки).
fn password_field(lang: Lang, name: &str, label: Key, hint: Option<&str>) -> String {
    let label = escape(t(lang, label));
    match hint {
        None => format!(
            "              <label class=\"field\"><span>{label}</span>\n                <input name=\"{name}\" type=\"password\" autocomplete=\"current-password\" data-password /></label>\n"
        ),
        Some(id) => format!(
            "              <label class=\"field\"><span>{label}</span>\n                <input name=\"{name}\" type=\"password\" autocomplete=\"new-password\" aria-describedby=\"{id}\" data-password />\n                <span class=\"hint\" id=\"{id}\">{}</span></label>\n",
            escape(&fill(
                t(lang, Key::AccountPasswordHint),
                &[&MIN_PASSWORD.to_string(), &MAX_PASSWORD.to_string()]
            ))
        ),
    }
}

/// «Показать пароль» — флажком у форм с новым паролем.
fn reveal(lang: Lang) -> String {
    format!(
        "              <label class=\"choice\"><input type=\"checkbox\" data-reveal /> <span>{}</span></label>\n",
        escape(t(lang, Key::AccountShowPassword))
    )
}

/// Отказы формы словами: коды ответов функции сайта (`data-problem`) и свои
/// проверки страницы (`accept`). Общие для всех форм — пауза, предел сайта
/// и «другое» — дописываются сами.
fn problems(lang: Lang, own: &[(&str, String)]) -> String {
    let common = [
        (
            "wait",
            escape(&fill(
                t(lang, Key::AccountWait),
                &[&PAUSE_MINUTES.to_string()],
            )),
        ),
        (
            "busy",
            escape(&fill(
                t(lang, Key::AccountBusy),
                &[&BUSY_MINUTES.to_string()],
            )),
        ),
        ("other", escape(t(lang, Key::AccountOther))),
    ];
    let mut out = String::from("              <div class=\"problems\" role=\"status\">\n");
    for (codes, words) in own.iter().chain(&common) {
        out.push_str(&if words.starts_with('<') {
            format!("                <div class=\"refused\" data-problem=\"{codes}\" hidden>{words}</div>\n")
        } else {
            format!("                <p class=\"error\" data-problem=\"{codes}\" hidden>{words}</p>\n")
        });
    }
    out.push_str("              </div>\n");
    out
}

/// Кнопка на другой вид страницы (`data-view`) — не ссылка: адрес тот же.
fn to(lang: Lang, view: &str, key: Key) -> String {
    format!(
        "<button class=\"button secondary\" type=\"button\" data-to=\"{view}\"><span class=\"label\">{}</span></button>",
        escape(t(lang, key))
    )
}

/// Форма `name` с полями `fields`: отказы — под ними, потом кнопка `send`
/// и рядом с ней `beside`.
fn form(lang: Lang, name: &str, fields: &str, problems: &str, send: Key, beside: &str) -> String {
    let beside = if beside.is_empty() {
        String::new()
    } else {
        format!(" {beside}")
    };
    format!(
        "            <form class=\"order\" data-form=\"{name}\" novalidate>\n{fields}{problems}              <p class=\"actions\"><button class=\"button\" type=\"submit\"><span class=\"label\">{}</span></button>{beside}</p>\n            </form>\n",
        escape(t(lang, send))
    )
}

/// Коробка с заголовком `title` — первым в ней: на него встаёт фокус, когда
/// вид сменился (`tabindex="-1"`).
fn boxed(title: &str, inside: &str) -> String {
    format!(
        "          <div class=\"box\">\n            <h2 tabindex=\"-1\">{title}</h2>\n{inside}          </div>\n"
    )
}

/// Вид страницы `name` — один из `data-view`; виден тот, который выбрал
/// скрипт.
fn view(name: &str, inside: &str) -> String {
    format!("        <div data-view=\"{name}\" hidden>\n{inside}        </div>\n")
}

/// Сообщение после действия (`data-said`) — читается диктором само
/// (`role="status"` у `said_box`).
fn said(name: &str, words: &str) -> String {
    format!("            <p class=\"said\" data-said=\"{name}\" hidden>{words}</p>\n")
}

fn said_box(items: &[String]) -> String {
    format!(
        "          <div role=\"status\">\n{}          </div>\n",
        items.concat()
    )
}

/// Сумма заказа: место для числа драмов в записи ядра — знак валюты на своём
/// месте, — и разделитель разрядов языка для скрипта. Образец — из пяти
/// цифр: четыре армянская запись не делит (CLDR), а дешевле ключа за
/// `PRICE` заказов нет.
fn amount(lang: Lang) -> Result<(String, String), String> {
    let sample = i18n::money(lang, Money::new(10_000, Currency::Amd));
    let parts = sample.split_once("10").and_then(|(before, rest)| {
        let (group, after) = rest.split_once("000")?;
        Some((
            format!("{}<span data-sum></span>{}", escape(before), escape(after)),
            group.to_owned(),
        ))
    });
    parts.ok_or_else(|| format!("сумма «{sample}»: не нашлось места для числа"))
}

/// Карточка заказа «Моих покупок» — шаблоном: что за ключ, состояние
/// плашкой, начало номера с днём и суммой, а у оплаченного — ключ
/// с «Скопировать», на кого чек ՀԴՄ, и ссылки на него. Номера целиком нет: он — доступ
/// к ключу, а снимок экрана отправляют и продавцу, и бухгалтеру.
fn purchase(lang: Lang, sum: &str) -> String {
    let text = |key: Key| escape(t(lang, key));
    let states: String = [
        ("paid", "tag ok", Key::AccountStatePaid),
        ("waiting", "tag", Key::AccountStateWaiting),
        ("failed", "tag", Key::AccountStateFailed),
        ("refunded", "tag", Key::AccountStateRefunded),
        ("check", "tag", Key::AccountStateCheck),
    ]
    .iter()
    .map(|(state, class, key)| {
        format!(
            " <span class=\"{class}\" data-state=\"{state}\" hidden>{}</span>",
            text(*key)
        )
    })
    .collect();
    let line = slotted(
        t(lang, Key::AccountOrder),
        &["<span data-number></span>", "<span data-day></span>"],
    );
    format!(
        r#"{what}          <template id="purchase-card">
            <li class="box purchase">
              <p class="purchase-head"><a href="{order}" data-open></a>{states}</p>
              <p class="hint">{line} · {sum}</p>
              <p data-key-there hidden>{key_there}</p>
              <div data-has-key hidden>
                <p class="key"><span class="copy" data-key></span></p>
                <p class="note" data-test hidden>{test}</p>
                <p class="actions"><button class="button" type="button" data-copy><span class="label">{copy}</span></button></p>
                <p class="hint" data-copied hidden>{copied}</p>
                <p class="error" data-copy-failed hidden>{copy_failed}</p>
              </div>
{receipt_whom}              <p class="hint" data-receipt-wait hidden>{receipt_wait}</p>
              <p class="hint" data-receipt-stuck hidden>{receipt_stuck}</p>
              <p class="actions" data-receipts hidden><a class="button secondary" data-receipt target="_blank" rel="noopener noreferrer"><span class="label">{receipt}</span></a> <a class="button secondary" data-pdf target="_blank" rel="noopener noreferrer"><span class="label">{pdf}</span></a></p>
            </li>
          </template>
"#,
        what = what_templates(lang, "purchase", ("", "")),
        order = order_path(lang),
        key_there = text(Key::AccountKeyThere),
        test = text(Key::OrderTestKey),
        copy = text(Key::LicenseCopy),
        copied = text(Key::ReportCopied),
        copy_failed = text(Key::AccountCopyFailed),
        receipt_whom = receipt_for(lang, " class=\"hint\"", "              "),
        receipt_wait = text(Key::OrderReceiptWait),
        receipt_stuck = linked(
            t(lang, Key::OrderReceiptStuck),
            &format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>"),
        ),
        receipt = text(Key::OrderReceipt),
        pdf = text(Key::OrderReceiptPdf),
    )
}

/// Страница учётной записи на языке `lang` — рядом со страницей языка, с её
/// меню, оформлением и подвалом. Всё, что она может сказать, — в разметке
/// видами `data-view`, а какой открыт, решает скрипт (`site/account.js`) по
/// ответам функции сайта: у невошедшего — вход и новая учётная запись рядом,
/// «Забыли пароль?», «отправить письмо снова»; по ссылкам писем —
/// подтверждение почты и новый пароль; у вошедшего — «Мои покупки», «Добавить
/// заказы этого браузера», смена пароля, выход и удаление. Поисковики её не
/// показывают (`noindex`), и в карте сайта её нет.
///
/// Отказ входа — один на все причины, и подсказка о подтверждении почты
/// в нём всегда: функция не отличает неподтверждённую учётную запись от
/// неверного пароля ничем (решение человека 2026-12-22), и страница не
/// отличает тоже.
fn page(
    lang: Lang,
    css: &str,
    js: &str,
    app: &str,
    checked: Option<Date>,
    marks: &[Picture],
    privacy_day: &str,
) -> Result<String, String> {
    let text = |key: Key| escape(t(lang, key));
    let one = |key: Key, value: u32| escape(&fill(t(lang, key), &[&value.to_string()]));
    let mail = "<strong data-mail></strong>";
    let (sum, group) = amount(lang)?;
    let short = (
        "password",
        escape(&fill(
            t(lang, Key::AccountPasswordShort),
            &[&MIN_PASSWORD.to_string(), &MAX_PASSWORD.to_string()],
        )),
    );
    let leaked = ("leaked", text(Key::AccountPasswordLeaked));
    let email = ("email", text(Key::EmailInvalid));
    let wrong = ("wrong", text(Key::AccountPasswordWrong));
    let stale = ("stale", text(Key::AccountStale));
    let refused = |words: Key, buttons: &str| {
        format!(
            "<p class=\"error\">{}</p><p class=\"actions\">{buttons}</p>",
            text(words)
        )
    };
    let again = to(lang, "again", Key::AccountLetterAgain);
    let back = to(lang, "out", Key::AccountToSignIn);
    let forgot = to(lang, "forgot", Key::AccountForgot);
    let hidden_user = "              <input type=\"text\" name=\"user\" autocomplete=\"username\" data-user hidden />\n";

    // Невошедший: вход и новая учётная запись.
    let login = boxed(
        &text(Key::AccountSignIn),
        &form(
            lang,
            "login",
            &format!(
                "{}{}",
                email_field(lang),
                password_field(lang, "password", Key::AccountPassword, None)
            ),
            &problems(
                lang,
                &[email.clone(), ("wrong", refused(Key::AccountWrong, &again))],
            ),
            Key::AccountSignIn,
            &forgot,
        ),
    );
    let consent = format!(
        "              <p class=\"field\"><label class=\"choice\"><input type=\"checkbox\" name=\"accept\" /> <span>{}</span></label> <a href=\"{}\">{}</a></p>\n",
        text(Key::AccountConsent),
        Legal::Privacy.path(lang),
        text(Key::LegalPrivacy)
    );
    let register = boxed(
        &text(Key::AccountNewTitle),
        &form(
            lang,
            "register",
            &format!(
                "{}{}{}{consent}",
                email_field(lang),
                password_field(
                    lang,
                    "password",
                    Key::AccountPassword,
                    Some("register-hint")
                ),
                reveal(lang)
            ),
            &problems(
                lang,
                &[
                    email.clone(),
                    short.clone(),
                    leaked.clone(),
                    ("accept", text(Key::AccountConsentMissing)),
                    ("privacy", text(Key::AccountPrivacyNew)),
                    ("full", text(Key::AccountFull)),
                ],
            ),
            Key::AccountCreate,
            "",
        ),
    );
    let out = view(
        "out",
        &format!(
            "{}          <div class=\"ways\">\n{login}{register}          </div>\n",
            said_box(&[
                said("ended", &text(Key::AccountEnded)),
                said("confirmed", &text(Key::AccountConfirmed)),
                said("reset", &text(Key::AccountResetDone)),
            ])
        ),
    );

    // Письма: после регистрации, «отправить снова», «Забыли пароль?».
    let sent = view(
        "sent",
        &boxed(
            &text(Key::AccountConfirmTitle),
            &format!(
                "            <p>{}</p>\n            <p class=\"hint\">{}</p>\n            <p class=\"actions\">{again} {back}</p>\n",
                slotted(
                    t(lang, Key::AccountSent),
                    &[
                        mail,
                        &CONFIRM_HOURS.to_string(),
                        &UNCONFIRMED_DAYS.to_string()
                    ]
                ),
                text(Key::AccountSpam)
            ),
        ),
    );
    let letter = |name: &str, title: Key, about: String, done: Key, send: Key, own: &[_]| {
        view(
            name,
            &boxed(
                &text(title),
                &format!(
                    "            <p>{about}</p>\n            <div role=\"status\">\n{}            </div>\n{}",
                    said(
                        name,
                        &format!(
                            "{} {}",
                            slotted(t(lang, done), &[mail]),
                            text(Key::AccountSpam)
                        )
                    ),
                    form(
                        lang,
                        name,
                        &email_field(lang),
                        &problems(lang, own),
                        send,
                        &back
                    )
                ),
            ),
        )
    };
    let letter_again = letter(
        "again",
        Key::AccountLetterAgain,
        one(Key::AccountAgainAbout, LETTERS_PER_DAY),
        Key::AccountAgainSent,
        Key::AccountLetterAgain,
        &[email.clone(), ("full", text(Key::AccountAgainFull))],
    );
    let letter_forgot = letter(
        "forgot",
        Key::AccountForgot,
        text(Key::AccountForgotAbout),
        Key::AccountForgotSent,
        Key::AccountForgotSend,
        std::slice::from_ref(&email),
    );

    // По ссылкам писем: подтвердить почту и задать новый пароль.
    let confirm = view(
        "confirm",
        &boxed(
            &text(Key::AccountConfirmTitle),
            &format!(
                "            <p>{}</p>\n{}",
                one(Key::AccountConfirmAbout, UNCONFIRMED_DAYS),
                form(
                    lang,
                    "confirm",
                    "",
                    &problems(
                        lang,
                        &[(
                            "token",
                            format!(
                                "<p class=\"error\">{}</p><p class=\"actions\">{again} {back}</p>",
                                one(Key::AccountConfirmDead, CONFIRM_HOURS)
                            )
                        )]
                    ),
                    Key::AccountConfirm,
                    ""
                )
            ),
        ),
    );
    let reset = view(
        "reset",
        &boxed(
            &text(Key::AccountNewPassword),
            &form(
                lang,
                "reset",
                &format!(
                    "{}{}",
                    password_field(
                        lang,
                        "password",
                        Key::AccountNewPassword,
                        Some("reset-hint")
                    ),
                    reveal(lang)
                ),
                &problems(
                    lang,
                    &[
                        short.clone(),
                        leaked.clone(),
                        ("token", refused(Key::AccountResetDead, &forgot)),
                    ],
                ),
                Key::AccountSavePassword,
                "",
            ),
        ),
    );

    // Вошедший.
    let who = format!(
        "          <div class=\"who\">\n            <p>{}</p>\n{}          </div>\n",
        slotted(
            t(lang, Key::AccountSignedAs),
            &["<strong data-user></strong>"]
        ),
        form(
            lang,
            "logout",
            "",
            &problems(lang, &[]),
            Key::AccountSignOut,
            ""
        )
        .replace("class=\"button\"", "class=\"button secondary\"")
    );
    let browser = format!(
        "          <form class=\"order\" data-form=\"browser\" novalidate hidden>\n            <p>{}</p>\n            <p class=\"actions\"><button class=\"button secondary\" type=\"submit\"><span class=\"label\">{}</span></button></p>\n          </form>\n",
        slotted(
            t(lang, Key::AccountBrowserOrders),
            &["<strong data-count></strong>"]
        ),
        text(Key::AccountAddBrowser)
    );
    let change = boxed(
        &text(Key::AccountChange),
        &format!(
            "            <p>{}</p>\n            <div role=\"status\">\n{}            </div>\n{}",
            text(Key::AccountChangeAbout),
            said("changed", &text(Key::AccountChanged)),
            form(
                lang,
                "change",
                &format!(
                    "{hidden_user}{}{}{}",
                    password_field(lang, "current", Key::AccountCurrent, None),
                    password_field(
                        lang,
                        "password",
                        Key::AccountNewPassword,
                        Some("change-hint")
                    ),
                    reveal(lang)
                ),
                &problems(lang, &[wrong.clone(), short, leaked, stale.clone()]),
                Key::AccountChange,
                ""
            )
        ),
    );
    let delete = boxed(
        &text(Key::AccountDelete),
        &format!(
            "            <p>{}</p>\n{}",
            text(Key::AccountDeleteAbout),
            form(
                lang,
                "delete",
                &password_field(lang, "password", Key::AccountPassword, None),
                &problems(lang, &[wrong, stale]),
                Key::AccountDelete,
                ""
            )
            .replace("class=\"button\"", "class=\"button secondary\"")
        ),
    );
    let signed = view(
        "in",
        &format!(
            r#"{who}{leaked_now}          <h2 tabindex="-1">{purchases}</h2>
          <p class="hint" data-empty hidden>{empty}</p>
          <ul class="purchases" data-purchases></ul>
{browser}{browser_said}{card}{change}{delete}"#,
            leaked_now = said_box(&[said("leaked", &text(Key::AccountLeaked))]),
            purchases = text(Key::AccountPurchases),
            empty = text(Key::AccountEmpty),
            browser_said = said_box(&[
                said("added", &text(Key::AccountAdded)),
                said("taken", &text(Key::AccountTaken)),
                said("gone", &gone(lang)),
                said("other", &text(Key::AccountOther)),
            ]),
            card = purchase(lang, &sum),
        ),
    );
    let deleted = view(
        "deleted",
        &boxed(
            &text(Key::AccountTitle),
            &format!(
                "            <p>{}</p>\n            <p class=\"actions\"><a class=\"button\" href=\"{}\"><span class=\"label\">{}</span></a></p>\n",
                text(Key::AccountDeleted),
                url(lang),
                text(Key::NotFoundHome)
            ),
        ),
    );
    Ok(format!(
        r#"{head}  <body>
{top}    <main id="main">
      <article class="legal buy ordered account" data-account data-lang="{code}" data-min="{MIN_PASSWORD}" data-privacy="{privacy_day}" data-group="{group}">
        <h1>{title}</h1>
        <p>{about}</p>
        <p class="hint" data-view="loading">{loading}</p>
        <p class="error" data-view="error" hidden>{error}</p>
{out}{sent}{letter_again}{letter_forgot}{confirm}{reset}{signed}{deleted}        <p class="hint">{local}</p>
      </article>
    </main>
{footer}  </body>
</html>
"#,
        head = head(
            lang,
            &text(Key::AccountTitle),
            path,
            "    <meta name=\"robots\" content=\"noindex\" />\n",
            css,
            js
        ),
        top = top_with(lang, app, menu(lang, checked), &path(lang), path),
        footer = footer(lang, app, checked, marks),
        code = lang.code(),
        title = text(Key::AccountTitle),
        about = text(Key::AccountAbout),
        loading = text(Key::AccountLoading),
        error = text(Key::OrderError),
        local = text(Key::AccountLocal),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use std::sync::LazyLock;

    use super::super::tests::{Temp, build, menu_tree, names, quoted, sources, worker};
    use super::*;

    const LANDING_JS: &str = include_str!("../../../app/site/landing.js");
    const ACCOUNT_JS: &str = include_str!("../../../app/site/account.js");

    /// Файлы папки сборки: имя и текст.
    type Texts = Vec<(String, String)>;

    /// Сайт и накладка — одной сборкой на все тесты: файлы страниц одного
    /// и другой.
    fn built() -> &'static (Texts, Texts) {
        static BUILT: LazyLock<(Texts, Texts)> = LazyLock::new(|| {
            let temp = Temp::new("account");
            sources(&temp);
            fs::create_dir_all(temp.0.join("stage")).expect("папка сборки");
            build(&temp).expect("сайт собирается");
            let read = |folder: &str| -> Texts {
                let dir = temp.0.join(folder);
                names(&dir)
                    .into_iter()
                    .filter(|name| {
                        [".html", ".css", ".js", ".txt", ".xml"]
                            .iter()
                            .any(|end| name.ends_with(end))
                    })
                    .map(|name| {
                        let text = fs::read_to_string(dir.join(&name)).expect("файл читается");
                        (name, text)
                    })
                    .collect()
            };
            (read("stage"), read("accounts"))
        });
        &BUILT
    }

    /// Страница накладки по имени файла.
    fn laid(name: &str) -> &'static str {
        built()
            .1
            .iter()
            .find(|(own, _)| own == name)
            .map(|(_, html)| html.as_str())
            .unwrap_or_else(|| panic!("в накладке нет {name}"))
    }

    /// Страница учётной записи языка `lang`.
    fn sample(lang: Lang) -> &'static str {
        laid(&page_file(&path(lang)))
    }

    /// Пока учётная запись выключена, сайт о ней молчит (слово человека
    /// 2026-12-22): ни в одном файле самого сайта нет ни её адреса, ни её пункта
    /// меню, ни «Войти», ни блоков «Купить» и заказа, ни её скрипта и стилей — всё это только
    /// в накладке, а её на сайт кладёт выкладка (`tools/deploy/accounts.mjs`).
    #[test]
    fn the_site_without_the_overlay_does_not_mention_the_account() {
        let (site, _) = built();
        let mut wrong = Vec::new();
        for (name, text) in site {
            let mut marks = vec![
                "/account/".to_owned(),
                "data-account".to_owned(),
                "api/account".to_owned(),
                "kvartik.signed".to_owned(),
                "purchase-card".to_owned(),
            ];
            for lang in Lang::ALL {
                marks.push(format!(">{}<", escape(t(lang, Key::AccountSignIn))));
                marks.push(format!(">{}<", escape(t(lang, Key::AccountMenu))));
                marks.push(escape(t(lang, Key::AccountTitle)));
            }
            for mark in marks {
                if text.contains(&mark) {
                    wrong.push(format!("{name}: «{mark}»"));
                }
            }
        }
        assert!(
            site.len() > 40,
            "страниц сайта мало: {} — проверка ничего не видит",
            site.len()
        );
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Накладка — те же страницы сайта: каждая HTML-страница, а вынь из неё
    /// вставки — выйдет страница сайта байт в байт. Кроме них — три страницы
    /// учётной записи и её стили и скрипт; карты сайта и `robots.txt` в ней
    /// нет: страница учётной записи — не для поиска.
    #[test]
    fn the_overlay_is_the_same_pages_with_the_account_in_place() {
        let (site, overlay) = built();
        let mut wrong = Vec::new();
        let own: Vec<String> = Lang::ALL
            .into_iter()
            .map(|lang| page_file(&path(lang)))
            .collect();
        for (name, html) in site.iter().filter(|(name, _)| name.ends_with(".html")) {
            let Some((_, with)) = overlay.iter().find(|(other, _)| other == name) else {
                wrong.push(format!("{name}: в накладке нет"));
                continue;
            };
            let lang = lang_of(name);
            if !html.contains(&format!("<html lang=\"{}\">", lang.code())) {
                wrong.push(format!("{name}: язык папки — не язык страницы"));
            }
            // Строки накладки, которых на странице сайта нет, — только вставки:
            // убрать их — и страницы равны.
            let mut rest = html.lines();
            let mut expected = rest.next();
            let mut added = Vec::new();
            for line in with.lines() {
                if Some(line) == expected {
                    expected = rest.next();
                } else {
                    added.push(line);
                }
            }
            if expected.is_some() || !html.ends_with('\n') || !with.ends_with('\n') {
                wrong.push(format!("{name}: страница сайта в накладке изменена"));
            }
            let menu = item(&path(lang), Key::AccountMenu, lang);
            if added.first().map(|line| format!("{line}\n")) != Some(menu.clone())
                && !added.iter().any(|line| format!("{line}\n") == menu)
            {
                wrong.push(format!("{name}: в меню нет «Учётной записи»"));
            }
            let rich = *name == page_file(buy_path(lang)) || *name == page_file(&order_path(lang));
            if !rich && added.len() != 1 {
                wrong.push(format!("{name}: лишнее — {added:#?}"));
            }
            if rich && added.len() < 5 {
                wrong.push(format!("{name}: вставок мало — {added:#?}"));
            }
        }
        for (name, _) in overlay {
            let known = site
                .iter()
                .any(|(other, _)| other == name && name.ends_with(".html"));
            let extra = own.contains(name)
                || (name.starts_with("kvartik-site-")
                    && (name.ends_with(".css") || name.ends_with(".js")));
            if known == extra {
                wrong.push(format!("{name}: неизвестный файл накладки"));
            }
        }
        for name in &own {
            if !overlay.iter().any(|(other, _)| other == name) {
                wrong.push(format!("нет {name}"));
            }
        }
        let files = overlay
            .iter()
            .filter(|(name, _)| name.starts_with("kvartik-site-"))
            .count();
        assert_eq!(files, 2, "у накладки свои стили и свой скрипт");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Вставка в меню — то же меню, что сборка написала бы с этим пунктом:
    /// страница заказа накладки и `top_with` с меню учётной записи равны. А у
    /// самой страницы — раскрыта группа «Купить», открыт её пункт, и путь —
    /// «Купить › Учётная запись». «Войти» в меню нет ни на одной странице: его
    /// видит и вошедший (слово человека 2026-12-22), — а на «Купить» и самой
    /// странице кнопка «Войти» есть.
    #[test]
    fn sign_in_stands_in_the_buy_group() {
        let checked = rules::armenia().checked();
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let order = laid(&page_file(&order_path(lang)));
            let expected = top_with(
                lang,
                "/app/",
                menu(lang, checked),
                &order_path(lang),
                order_path,
            );
            if !order.contains(&expected) {
                wrong.push(format!("{lang:?}: меню со вставкой — не меню сборки"));
            }
            let own = sample(lang);
            let label = escape(t(lang, Key::AccountMenu));
            let current = format!(
                "<li><a href=\"{}\" aria-current=\"page\"><span class=\"label\">{label}</span></a></li>",
                path(lang)
            );
            let tree = menu_tree(own).unwrap_or_default();
            if !tree.contains(&current) || tree.matches("<details open>").count() != 1 {
                wrong.push(format!("{lang:?}: пункт страницы не открыт"));
            }
            let crumbs = format!(
                "<li><a href=\"{}\">{}</a></li><li>{label}</li>",
                buy_path(lang),
                escape(t(lang, Key::BuyLink))
            );
            if !own.contains(&crumbs) {
                wrong.push(format!("{lang:?}: нет пути {crumbs}"));
            }
            let sign_in = escape(t(lang, Key::AccountSignIn));
            for name in [
                page_file(&path(lang)),
                page_file(buy_path(lang)),
                page_file(url(lang)),
            ] {
                let html = laid(&name);
                let tree = menu_tree(html).unwrap_or_default();
                if tree.is_empty() || tree.contains(&format!(">{sign_in}<")) {
                    wrong.push(format!("{name}: меню пустое или с «Войти»"));
                }
            }
            for (name, button) in [
                (
                    page_file(&path(lang)),
                    format!("type=\"submit\"><span class=\"label\">{sign_in}</span></button>"),
                ),
                (
                    page_file(buy_path(lang)),
                    format!("data-out><span class=\"label\">{sign_in}</span></a>"),
                ),
            ] {
                if !laid(&name).contains(&button) {
                    wrong.push(format!("{name}: нет кнопки «Войти»"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// «Как вернуться к ключу» у заказа учётной записи (слово человека
    /// 2026-12-22): сразу за строкой «„Купить“ в этом браузере помнит» стоит
    /// вторая, спрятанная, со ссылкой на «Мои покупки», — после выхода первая
    /// неверна, и скрипт меняет её на соседнюю. Без накладки строка одна.
    #[test]
    fn an_order_of_the_account_is_kept_by_the_account() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let name = page_file(&order_path(lang));
            let buy = format!(
                "<a href=\"{}\">{}</a>",
                buy_path(lang),
                escape(t(lang, Key::BuyLink))
            );
            let own = format!(
                "<a href=\"{}\">{}</a>",
                path(lang),
                escape(t(lang, Key::AccountPurchases))
            );
            let browser = format!("<li>{}</li>", linked(t(lang, Key::OrderKeepBrowser), &buy));
            let pair = format!(
                "{browser}\n            <li data-keep-account hidden>{}</li>\n",
                linked(t(lang, Key::AccountOrderKeep), &own)
            );
            if !laid(&name).contains(&pair) {
                wrong.push(format!("{name}: нет пары {pair}"));
            }
            let site = built().0.iter().find(|(other, _)| *other == name);
            if !site.is_some_and(|(_, html)| {
                html.contains(&browser) && !html.contains("data-keep-account")
            }) {
                wrong.push(format!("{name}: без накладки — не одна строка"));
            }
        }
        for name in [
            "\"[data-keep-account]\"",
            "keeps.previousElementSibling.hidden = where !== \"browser\"",
        ] {
            if !ACCOUNT_JS.contains(name) {
                wrong.push(format!("скрипт не меняет строку: нет {name}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Место вставки пропало или раздвоилось — сборка останавливается, а не
    /// пишет страницу без ссылки или с двумя.
    #[test]
    fn a_page_without_its_place_stops_the_build() {
        assert_eq!(
            insert("x.html", "abc", "b", "+", true).as_deref(),
            Ok("ab+c")
        );
        assert_eq!(
            insert("x.html", "abc", "b", "+", false).as_deref(),
            Ok("a+bc")
        );
        for html in ["ac", "abcb"] {
            let error = insert("x.html", html, "b", "+", true).expect_err("место не одно");
            assert!(error.contains("x.html"), "{error}");
        }
    }

    /// Страница учётной записи на каждом языке: своего адреса, не для поиска,
    /// с полями, которые понимает менеджер паролей, согласием со ссылкой на
    /// политику и днём её редакции, без встроенных стилей и скриптов (CSP)
    /// и с подвалом продавца.
    #[test]
    fn the_account_page_has_what_the_server_asks() {
        let day = {
            let worker = worker();
            let at = worker.split_once("const PRIVACY = \"").expect("PRIVACY").1;
            at[..10].to_owned()
        };
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let text = |key: Key| escape(t(lang, key));
            for piece in [
                "<meta name=\"robots\" content=\"noindex\" />".to_owned(),
                format!("<link rel=\"canonical\" href=\"{SITE}{}\" />", path(lang)),
                format!(
                    "data-account data-lang=\"{}\" data-min=\"10\" data-privacy=\"{day}\"",
                    lang.code()
                ),
                format!("<h1>{}</h1>", text(Key::AccountTitle)),
                text(Key::AccountAbout),
                text(Key::AccountLocal),
                format!("<a href=\"{}\">", Legal::Privacy.path(lang)),
                "<input type=\"checkbox\" name=\"accept\" />".to_owned(),
                format!("<a class=\"phone\" href=\"{PHONE_LINK}\">{PHONE}</a>"),
                "<template id=\"purchase\">".to_owned(),
                "<template id=\"purchase-pro\">".to_owned(),
                // На кого чек — теми же строками, что на странице заказа.
                receipt_for(lang, " class=\"hint\"", "              "),
                format!("<a href=\"{}\" data-open></a>", order_path(lang)),
            ] {
                if !html.contains(&piece) {
                    wrong.push(format!("{lang:?}: нет {piece}"));
                }
            }
            // Почта — у входа, регистрации, «снова» и «забыли»; прежний пароль
            // — у входа, смены и удаления, новый — у регистрации, сброса
            // и смены.
            for (attribute, count) in [
                ("autocomplete=\"email\"", 4),
                ("autocomplete=\"current-password\"", 3),
                ("autocomplete=\"new-password\"", 3),
                ("data-reveal", 3),
            ] {
                let found = html.matches(attribute).count();
                if found != count {
                    wrong.push(format!("{lang:?}: {attribute} — {found}, а не {count}"));
                }
            }
            for bad in ["style=\"", "<style", "onclick", "<script>", " action=\""] {
                if html.contains(bad) {
                    wrong.push(format!("{lang:?}: {bad}"));
                }
            }
            // Один `id` — один раз: подсказки полей называются по нему.
            for piece in html.split(" id=\"").skip(1) {
                let id = piece.split('"').next().unwrap_or_default();
                if html.matches(&format!(" id=\"{id}\"")).count() != 1 {
                    wrong.push(format!("{lang:?}: id «{id}» не один"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Код раздела учётной записи функции сайта.
    fn server() -> String {
        worker()
            .split_once("// --- Учётная запись покупателя")
            .expect("раздел учётной записи в _worker.js")
            .1
            .to_owned()
    }

    /// Кусок страницы — форма `name`.
    fn form_of<'a>(html: &'a str, name: &str) -> &'a str {
        html.split_once(&format!("data-form=\"{name}\""))
            .and_then(|(_, rest)| rest.split_once("</form>"))
            .map(|(form, _)| form)
            .unwrap_or_default()
    }

    /// Коды отказов кусками `data-problem` формы.
    fn named(form: &str) -> Vec<String> {
        form.split("data-problem=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .flat_map(|codes| codes.split('|').map(str::to_owned))
            .collect()
    }

    /// Каждый отказ функции сайта назван словами у той формы, что его
    /// получит: код без своих слов ушёл бы в «не получилось», и человек
    /// с истёкшей ссылкой пробовал бы её снова. Чего форма вызвать не может
    /// или что говорит страница целиком — в списке с причиной.
    #[test]
    fn every_refusal_of_the_account_has_its_words() {
        let server = server();
        let codes_of = |name: &str| -> Vec<String> {
            let start = server
                .find(&format!("\nasync function {name}("))
                .unwrap_or_else(|| panic!("нет функции {name}"));
            let body = &server[start..];
            let body = &body[..body.find("\n}\n").expect("конец функции")];
            let mut codes: Vec<String> = body
                .split("{ error: \"")
                .skip(1)
                .filter_map(|rest| rest.split('"').next().map(str::to_owned))
                .collect();
            if body.contains("busy()") {
                codes.push("busy".to_owned());
            }
            if body.contains("paused(") {
                codes.push("wait".to_owned());
            }
            if body.contains("full(") {
                codes.push("full".to_owned());
            }
            codes
        };
        // Форма → функции, чьи отказы она получает.
        let forms = [
            ("login", vec!["login"]),
            ("register", vec!["register"]),
            ("again", vec!["confirmAgain"]),
            ("forgot", vec!["reset"]),
            ("confirm", vec!["confirm"]),
            ("reset", vec!["resetConfirm"]),
            ("change", vec!["changePassword", "reauthorized"]),
            ("delete", vec!["remove", "reauthorized"]),
            ("logout", vec!["logout"]),
        ];
        // Язык ставит сама страница; «signed out» — не слова формы, а вид
        // входа с «Вход закончился» (`inside` в скрипте).
        let other = ["lang", "signed out"];
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            for (name, functions) in &forms {
                let named = named(form_of(html, name));
                for code in functions.iter().flat_map(|name| codes_of(name)) {
                    if !other.contains(&code.as_str()) && !named.contains(&code) {
                        wrong.push(format!("{lang:?}: у формы {name} нет слов для «{code}»"));
                    }
                }
                if !named.iter().any(|code| code == "other") {
                    wrong.push(format!("{lang:?}: у формы {name} нет слов «other»"));
                }
            }
        }
        // «Добавить» — на странице заказа и у «Моих покупок»: свои слова.
        let attach = codes_of("attach");
        for code in ["taken", "not found"] {
            if !attach.iter().any(|one| one == code) {
                wrong.push(format!("attach не отвечает «{code}»"));
            }
        }
        for lang in Lang::ALL {
            let html = laid(&page_file(&order_path(lang)));
            let block = html
                .split_once("data-account-order")
                .and_then(|(_, rest)| rest.split_once("</section>"))
                .map(|(block, _)| block)
                .unwrap_or_default();
            for code in ["taken", "not found", "other"] {
                if !named(block).iter().any(|one| one == code) {
                    wrong.push(format!("{lang:?}: у заказа нет слов «{code}»"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Отказ входа — один, с подсказкой подтвердить почту и кнопкой «отправить
    /// письмо снова» — всегда: по странице не видно, что учётная запись есть и
    /// не подтверждена (решение человека 2026-12-22). А ответы на регистрацию,
    /// «снова» и «забыли» — одни и те же слова для любой почты.
    #[test]
    fn the_page_does_not_tell_whether_the_email_is_known() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let html = sample(lang);
            let login = form_of(html, "login");
            if named(login) != ["email", "wrong", "wait", "busy", "other"] {
                wrong.push(format!("{lang:?}: отказы входа — {:?}", named(login)));
            }
            let refused = login
                .split_once("data-problem=\"wrong\"")
                .and_then(|(_, rest)| rest.split_once("</div>"))
                .map(|(refused, _)| refused)
                .unwrap_or_default();
            if !refused.contains(&escape(t(lang, Key::AccountWrong)))
                || !refused.contains("data-to=\"again\"")
            {
                wrong.push(format!("{lang:?}: в отказе нет подсказки или «снова»"));
            }
        }
        for code in ["unconfirmed", "exists", "unknown"] {
            if ACCOUNT_JS.contains(code) || server().contains(&format!("error: \"{code}\"")) {
                wrong.push(format!("код «{code}» выдаёт почту"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Писем «подтвердите почту» за сутки больше нет (решение человека
    /// 2026-12-23): и регистрация, и «отправить снова» говорят это своими
    /// словами — сегодня не получится, приходите завтра, а купить ключ можно
    /// и без учётной записи, — а не «через десять минут». У остальных форм таких
    /// слов нет: предел — только на эти письма.
    #[test]
    fn the_page_says_that_the_letters_of_the_day_are_over() {
        let mut wrong = Vec::new();
        for (lang, today, tomorrow, without) in [
            (Lang::Am, "Այսօր", "վաղը", "առանց օգտահաշվի"),
            (Lang::Ru, "Сегодня", "завтра", "без учётной записи"),
            (Lang::En, "today", "tomorrow", "without an account"),
        ] {
            let html = sample(lang);
            for (name, key) in [
                ("register", Some(Key::AccountFull)),
                ("again", Some(Key::AccountAgainFull)),
                ("login", None),
                ("forgot", None),
                ("change", None),
                ("delete", None),
            ] {
                let form = form_of(html, name);
                let said = form
                    .split_once("data-problem=\"full\" hidden>")
                    .and_then(|(_, rest)| rest.split_once("</p>"))
                    .map(|(words, _)| words);
                if said != key.map(|key| escape(t(lang, key))).as_deref() {
                    wrong.push(format!("{lang:?}: у формы {name} — {said:?}"));
                }
                for word in [today, tomorrow, without] {
                    if said.is_some_and(|said| !said.contains(word)) {
                        wrong.push(format!("{lang:?}: у формы {name} нет «{word}»"));
                    }
                }
            }
        }
        // Обе просьбы — из одного предела, и отказ у него один.
        let server = server();
        let gate = "if (!(await signup(env, now))) return (await today(env, \"register\", now)) >= CONFIRMS_PER_DAY ? full(env, ctx, now) : busy();";
        if server.matches(gate).count() != 2 {
            wrong.push("регистрация и «снова» спрашивают предел не одинаково".to_owned());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Числа в словах — те, что держит функция сайта: сколько знаков в пароле,
    /// сколько живут ссылки и неподтверждённая учётная запись, сколько писем
    /// в сутки, пауза, окно предела и сколько хранится неоплаченный заказ.
    #[test]
    fn the_account_page_names_the_numbers_of_the_server() {
        let worker = worker();
        fn value(worker: &str, name: &str) -> u64 {
            let line = worker
                .split_once(&format!("\nconst {name} = "))
                .unwrap_or_else(|| panic!("нет {name}"))
                .1;
            line.split(';')
                .next()
                .unwrap_or_default()
                .split(" * ")
                .map(|part| {
                    part.replace('_', "")
                        .parse()
                        .unwrap_or_else(|_| value(worker, part))
                })
                .product()
        }
        let minute = 60_000;
        let hour = 60 * minute;
        let day = 24 * hour;
        for (name, expected) in [
            ("MIN_PASSWORD", u64::from(MIN_PASSWORD)),
            ("MAX_PASSWORD_BYTES", 2 * u64::from(MAX_PASSWORD)),
            ("CONFIRM_MS", u64::from(CONFIRM_HOURS) * hour),
            // «Час» и «раз в минуту» — словами в самих строках.
            ("RESET_MS", hour),
            ("LETTER_EVERY_MS", minute),
            ("LETTERS_PER_DAY", u64::from(LETTERS_PER_DAY)),
            ("UNCONFIRMED_MS", u64::from(UNCONFIRMED_DAYS) * day),
            ("MAX_PAUSE_MS", u64::from(PAUSE_MINUTES) * minute),
            ("ATTEMPT_WINDOW_MS", u64::from(BUSY_MINUTES) * minute),
            ("KEEP_UNPAID_MS", u64::from(UNPAID_DAYS) * day),
            ("WARN_MS", u64::from(WARN_DAYS) * day),
            // «Три года» — словами в самих письмах, с високосным днём.
            ("KEEP_ACCOUNT_MS", (3 * 365 + 1) * day),
        ] {
            assert_eq!(value(&worker, name), expected, "{name}");
        }
        let html = sample(Lang::Ru);
        for words in [
            "От 10 до 128 знаков",
            "в течение 24 часов",
            "удалится через 7 дней",
            "и 5 раз в сутки",
            "до 15 минут",
            "через 10 минут",
            "хранится 30 дней",
        ] {
            assert!(html.contains(words), "на странице нет «{words}»");
        }
    }

    /// Ссылки писем ведут на страницы, которые пишет сборка: адреса
    /// `ACCOUNT_PAGES` функции сайта — навсегда.
    #[test]
    fn letters_lead_to_the_built_pages() {
        let worker = worker();
        for lang in Lang::ALL {
            let pair = format!("{}: \"{}\"", lang.code(), path(lang));
            let line = worker
                .split_once("const ACCOUNT_PAGES = {")
                .expect("ACCOUNT_PAGES")
                .1;
            assert!(
                line.split('}').next().unwrap_or_default().contains(&pair),
                "нет {pair}"
            );
        }
    }

    /// За сколько дней до удаления без входа приходит письмо (`WARN_MS`
    /// функции сайта).
    const WARN_DAYS: u32 = 30;

    /// Письма говорят словами таблицы строк: `LETTER_WORDS` функции сайта —
    /// JSON из ключей `Key::Letter…` с кнопками и числами самой страницы. Язык
    /// письма — все три, видов — столько, сколько у функции (`LETTERS`).
    #[test]
    fn the_letters_say_the_words_of_the_table() {
        let words = |lang: Lang| {
            let w = |key: Key| t(lang, key).to_owned();
            let with = |key: Key, value: &str| fill(t(lang, key), &[value]);
            let days = WARN_DAYS.to_string();
            let forgot = t(lang, Key::AccountForgot);
            json!({
                "hello": w(Key::LetterHello),
                "auto": w(Key::LetterAuto),
                "confirm": {
                    "subject": w(Key::LetterConfirmSubject),
                    "before": [with(Key::LetterConfirmText, t(lang, Key::AccountConfirm))],
                    "link": w(Key::AccountConfirm),
                    "after": [
                        with(Key::LetterConfirmLife, &CONFIRM_HOURS.to_string()),
                        with(Key::LetterConfirmPassword, forgot),
                        with(Key::LetterConfirmNotYou, &UNCONFIRMED_DAYS.to_string()),
                    ],
                },
                "already": {
                    "subject": w(Key::LetterAlreadySubject),
                    "before": [w(Key::LetterAlreadyText), with(Key::LetterAlreadyYou, forgot)],
                    "link": w(Key::AccountSignIn),
                    "after": [w(Key::LetterAlreadyNotYou)],
                },
                "reset": {
                    "subject": w(Key::LetterResetSubject),
                    "before": [w(Key::LetterResetText)],
                    "link": w(Key::LetterResetLink),
                    "after": [w(Key::LetterResetLife), w(Key::LetterResetNotYou)],
                },
                "deleted": {
                    "subject": w(Key::LetterDeletedSubject),
                    "before": [
                        w(Key::LetterDeletedText),
                        w(Key::LetterKeysWork),
                        w(Key::LetterDeletedNotYou),
                    ],
                },
                "warn": {
                    "subject": with(Key::LetterWarnSubject, &days),
                    "before": [
                        with(Key::LetterWarnText, &days),
                        with(Key::LetterWarnKeep, forgot),
                    ],
                    "link": w(Key::AccountSignIn),
                    "after": [w(Key::LetterWarnLet)],
                },
                "removed": {
                    "subject": w(Key::LetterDeletedSubject),
                    "before": [
                        w(Key::LetterRemovedText),
                        w(Key::LetterKeysWork),
                        w(Key::LetterRemovedNew),
                    ],
                },
            })
        };
        let expected: Value = Lang::ALL
            .into_iter()
            .map(|lang| (lang.code().to_owned(), words(lang)))
            .collect::<serde_json::Map<_, _>>()
            .into();
        let worker = worker();
        let (_, rest) = worker
            .split_once("\nconst LETTER_WORDS = ")
            .expect("LETTER_WORDS");
        let (written, _) = rest.split_once("\n};\n").expect("конец LETTER_WORDS");
        let written: Value =
            serde_json::from_str(&format!("{written}\n}}")).expect("LETTER_WORDS — JSON");
        assert_eq!(
            written, expected,
            "слова писем разошлись с таблицей строк; верная постоянная LETTER_WORDS:\n{expected:#}"
        );
        assert!(
            !expected.to_string().contains("{}"),
            "в письме осталась подстановка"
        );
        for lang in Lang::ALL {
            let kinds = expected[lang.code()].as_object().expect("виды").len() - 2;
            let known = worker
                .split_once("export const LETTERS = [")
                .and_then(|(_, rest)| rest.split_once(']'))
                .map(|(list, _)| list.split(", ").count());
            assert_eq!(Some(kinds), known, "{lang:?}: видов писем");
        }
    }

    /// Скрипт и разметка говорят одними именами: каждый вид, сообщение, форма
    /// и поле карточки, которые зовёт скрипт, на странице есть — на каждом
    /// языке. Лишних видов и сообщений на странице тоже нет.
    #[test]
    fn the_script_and_the_page_speak_the_same_names() {
        let mut wrong = Vec::new();
        let calls = |start: &str| -> Vec<String> {
            ACCOUNT_JS
                .split(start)
                .skip(1)
                .filter_map(|rest| rest.split('"').next().map(str::to_owned))
                .collect()
        };
        let mut views = calls("view(\"");
        // Эти виды скрипт зовёт именем из списка или из ссылки письма.
        views.extend(["again", "forgot", "confirm", "reset"].map(str::to_owned));
        let mut said = vec![
            "ended", "leaked", "changed", "added", "taken", "gone", "other",
        ];
        said.extend(["confirmed", "reset", "again", "forgot"]);
        let mut forms = calls("submits(\"");
        forms.extend(["again", "forgot"].map(str::to_owned));
        let mut slots = calls("at(\"");
        // `DateTimeFormat("en-US"` кончается так же, как `at("`.
        slots.retain(|slot| !slot.starts_with("en-"));
        assert!(views.len() > 8 && forms.len() > 8 && slots.len() > 12);
        for lang in Lang::ALL {
            let html = sample(lang);
            let values = |name: &str| -> Vec<String> {
                html.split(&format!("{name}=\""))
                    .skip(1)
                    .filter_map(|rest| rest.split('"').next().map(str::to_owned))
                    .collect()
            };
            let mut same = |what: &str, script: Vec<String>, page: Vec<String>| {
                for name in &script {
                    if !page.contains(name) {
                        wrong.push(format!("{lang:?}: {what} «{name}» нет на странице"));
                    }
                }
                for name in &page {
                    if !script.contains(name) {
                        wrong.push(format!("{lang:?}: {what} «{name}» скрипт не знает"));
                    }
                }
            };
            same("вида", views.clone(), values("data-view"));
            same("формы", forms.clone(), values("data-form"));
            same(
                "сообщения",
                said.iter().map(|name| (*name).to_owned()).collect(),
                values("data-said"),
            );
            for to in values("data-to") {
                if !values("data-view").contains(&to) {
                    wrong.push(format!("{lang:?}: кнопка ведёт на вид «{to}», а его нет"));
                }
            }
            let card = html
                .split_once("<template id=\"purchase-card\">")
                .and_then(|(_, rest)| rest.split_once("</template>"))
                .map(|(card, _)| card)
                .unwrap_or_default();
            for slot in &slots {
                if !card.contains(&format!("data-{slot}")) {
                    wrong.push(format!("{lang:?}: в карточке заказа нет data-{slot}"));
                }
            }
        }
        for name in &said {
            if !ACCOUNT_JS.contains(&format!("\"{name}\"")) {
                wrong.push(format!("сообщения «{name}» скрипт не зовёт"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Состояние заказа — плашкой на каждое состояние функции сайта, и те же
    /// состояния страница заказа ведёт к тем же блокам (`landing.js`): список
    /// и страница не скажут об одном заказе разного.
    #[test]
    fn a_purchase_shows_every_state_of_the_order() {
        let states = |script: &str| -> Vec<(String, String)> {
            let map = script.split_once("const STATES = {").expect("STATES").1;
            map.split('}')
                .next()
                .unwrap_or_default()
                .split(',')
                .filter_map(|pair| {
                    let (state, view) = pair.split_once(':')?;
                    Some((
                        state.trim().to_owned(),
                        view.trim().trim_matches('"').to_owned(),
                    ))
                })
                .collect()
        };
        let (own, page) = (states(ACCOUNT_JS), states(LANDING_JS));
        assert!(own.len() >= 10, "{own:?}");
        assert_eq!(own, page, "список и страница заказа — о разном");
        let worker = worker();
        let list = worker.split_once("\nconst STATES = [").expect("STATES").1;
        for state in quoted(&list[..list.find("];").expect("конец STATES")]) {
            assert!(own.iter().any(|(one, _)| *one == state), "нет {state}");
        }
        for lang in Lang::ALL {
            let html = sample(lang);
            for (state, tag) in &own {
                assert!(
                    html.contains(&format!("data-state=\"{tag}\" hidden>")),
                    "{lang:?}: нет плашки {tag} для {state}"
                );
            }
            // Чек, который сам не выпишется, — теми же словами, что на
            // странице заказа, и с почтой продавца.
            let stuck = format!(
                "<p class=\"hint\" data-receipt-stuck hidden>{}</p>",
                linked(
                    t(lang, Key::OrderReceiptStuck),
                    &format!("<a href=\"mailto:{EMAIL}\">{EMAIL}</a>")
                )
            );
            assert!(html.contains(&stuck), "{lang:?}: нет {stuck}");
        }
    }

    /// Сумма заказа встаёт на место числа ядра: знак валюты и разделитель
    /// разрядов — языка страницы.
    #[test]
    fn the_sum_keeps_the_place_of_the_currency() {
        let sum = |lang| amount(lang).expect("место числа");
        let slot = "<span data-sum></span>";
        assert_eq!(
            sum(Lang::Ru),
            (format!("{slot}\u{a0}֏"), "\u{a0}".to_owned())
        );
        assert_eq!(
            sum(Lang::Am),
            (format!("{slot}\u{a0}֏"), "\u{a0}".to_owned())
        );
        assert_eq!(sum(Lang::En), (format!("AMD\u{a0}{slot}"), ",".to_owned()));
    }

    /// В скрипте нет слов: всё, что видит человек, — в разметке на его языке.
    /// Имена скрипта сайта, которыми он пользуется, там есть, а своих на
    /// верхнем уровне у него нет — одноимённое остановило бы весь файл.
    #[test]
    fn the_account_script_has_no_words_and_no_names_of_its_own() {
        let code: Vec<&str> = ACCOUNT_JS
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect();
        let words: Vec<&&str> = code
            .iter()
            .filter(|line| {
                line.chars().any(|c| {
                    ('\u{400}'..='\u{4ff}').contains(&c) || ('\u{530}'..='\u{58f}').contains(&c)
                })
            })
            .collect();
        assert!(words.is_empty(), "{words:#?}");
        for name in [
            "remembered",
            "described",
            "receiptFor",
            "ORDER_ID",
            "ORDERS_KEY",
            "KEPT_ORDERS",
        ] {
            assert!(
                LANDING_JS.contains(&format!("\nconst {name} = ")),
                "в landing.js нет {name}"
            );
            assert!(ACCOUNT_JS.contains(name), "{name} скрипту не нужно");
        }
        let outside: Vec<&&str> = code
            .iter()
            .filter(|line| !line.is_empty() && !line.starts_with(' ') && !["{", "}"].contains(line))
            .collect();
        assert!(outside.is_empty(), "вне блока: {outside:#?}");
        assert_eq!(code.first().copied(), Some("{"));
    }

    /// В новых словах нет «бета», «тест», «скоро» и «позже» (слово человека
    /// 2026-12-22): сайт проверяет банк. Слова — с самой страницы, поэтому
    /// новое слово проверяется само; не новые — строка тестового ключа
    /// страницы заказа и «обновите чуть позже» сбоя связи — вынуты.
    #[test]
    fn the_account_words_promise_nothing_later() {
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
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            for name in [
                page_file(&path(lang)),
                page_file(&order_path(lang)),
                page_file(buy_path(lang)),
            ] {
                let html = laid(&name);
                let main = html
                    .split_once("<main id=\"main\">")
                    .and_then(|(_, rest)| rest.split_once("</main>"))
                    .map(|(main, _)| main)
                    .unwrap_or_default();
                // У «Купить» и заказа — только новое: блоки учётной записи.
                let new = if name == page_file(&path(lang)) {
                    main.to_owned()
                } else {
                    main.lines()
                        .skip_while(|line| !line.contains("data-account-"))
                        .take_while(|line| !line.contains("</section>") && !line.contains("lead"))
                        .chain(
                            main.lines()
                                .filter(|line| line.contains("data-keep-account")),
                        )
                        .collect()
                };
                assert!(!new.is_empty(), "{name}: нового нет");
                let new = new
                    .replace(&escape(t(lang, Key::OrderTestKey)), "")
                    .replace(&escape(t(lang, Key::OrderError)), "");
                // Без тегов: в них `data-test`.
                let mut text = String::new();
                let mut tag = false;
                for c in new.chars() {
                    match c {
                        '<' => tag = true,
                        '>' => tag = false,
                        c if !tag => text.push(c),
                        _ => {}
                    }
                }
                let text = text.to_lowercase();
                for bad in WORDS {
                    if text.contains(bad) {
                        wrong.push(format!("{name}: «{bad}»"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
