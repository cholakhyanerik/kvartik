//! Сервер заказов ключей (задача 90): числа функции сайта
//! (`public/root/_worker.js`) — числа ядра. Цену заказа считает сервер,
//! а не страница: второго расчёта цены нет, но JavaScript ядра не видит,
//! и копия цены, мест, ИНН подарочного ключа и языков в нём разошлась бы
//! с ядром молча — покупатель заплатил бы не ту сумму, что на «Купить».
//! Редакция условий, с которой соглашается покупатель, — та, что на сайте
//! (строка редакции `docs/legal/terms.*.md`). И адреса функции: её зовут
//! только wasm программы и заказы (`_routes.json`). И ключ лицензии (сессия
//! 2): открытые ключи, подписанные байты и срок тарифа — ядра, а образцы, по
//! которым сервер сверяет свою запись ключа, — ключи ядра.
//!
//! Поведение сервера — состояния оплаты, сверку, модель чека — проверяет
//! Node (`tools/deploy/orders/test.mjs`, шаг проверки собранного сайта).
//!
//! Тест машинный: читает файлы с диска. Под wasm32 его нет — там нечего
//! читать.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::PathBuf;

use kvartik_core::ai::frame::SITE;
use kvartik_core::i18n::{self, Lang};
use kvartik_core::license::{
    DOMAIN, Key, MAX_SEATS, NO_TIN, PUBLIC_KEY, PUBLIC_KEY_BYTES, Plan, SERVER_KEY, TERM_MONTHS,
    TRUSTED, renewal_last, term_last,
};
use kvartik_core::model::date::Date;
use kvartik_core::model::money::Currency;
use kvartik_core::release::{EMAIL, PRICE, PRO_PRICE, PRO_SEATS, buy_path};

/// Файл корня сайта — текстом с концами строк `\n`: git на Windows с
/// `core.autocrlf` (по умолчанию у Git for Windows) вынимает его с `\r\n`,
/// и `constant` не нашёл бы конца постоянной — пять тестов краснели бы на
/// чистой копии без причины в коде (найдено 2026-12-05 во временной копии).
fn root(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("public/root")
        .join(file);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} не читается: {error}", path.display()))
        .replace("\r\n", "\n")
}

/// Значение постоянной `const NAME = …;` из `_worker.js` — текстом.
fn constant<'a>(worker: &'a str, name: &str) -> &'a str {
    let start = format!("\nconst {name} = ");
    let at = worker
        .find(&start)
        .unwrap_or_else(|| panic!("в _worker.js нет постоянной {name}"));
    let rest = &worker[at + start.len()..];
    let end = rest
        .find(";\n")
        .unwrap_or_else(|| panic!("постоянная {name} без «;»"));
    &rest[..end]
}

/// Число постоянной: `2_400_000` — 2 400 000.
fn number(worker: &str, name: &str) -> i64 {
    constant(worker, name)
        .replace('_', "")
        .parse()
        .unwrap_or_else(|error| panic!("{name} — не число: {error}"))
}

/// Строка постоянной без кавычек.
fn text<'a>(worker: &'a str, name: &str) -> &'a str {
    constant(worker, name)
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or_else(|| panic!("{name} — не строка в двойных кавычках"))
}

/// Лумы — сотые драма; цены ядра — в драмах, младшей единице AMD.
fn lumas(drams: i64) -> i64 {
    assert_eq!(
        Currency::Amd.minor_digits(),
        0,
        "младшая единица AMD — драм"
    );
    drams * 100
}

#[test]
fn the_server_prices_are_the_core_prices() {
    let worker = root("_worker.js");
    assert_eq!(PRICE.currency(), Currency::Amd);
    assert_eq!(PRO_PRICE.currency(), Currency::Amd);
    let mut failures = Vec::new();
    let mut expect = |name: &str, want: i64| {
        let got = number(&worker, name);
        if got != want {
            failures.push(format!("{name} = {got}, а в ядре — {want}"));
        }
    };
    expect("PRICE", lumas(PRICE.minor()));
    expect(
        "PRO_SEAT_PRICE",
        lumas(PRO_PRICE.minor() / i64::from(PRO_SEATS)),
    );
    expect("PRO_SEATS", i64::from(PRO_SEATS));
    expect("MAX_SEATS", i64::from(MAX_SEATS));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_server_refuses_the_gift_tin_and_knows_the_window_languages() {
    let worker = root("_worker.js");
    assert_eq!(text(&worker, "NO_TIN"), NO_TIN);
    // Тот же ՀՎՀՀ не годится и чеку, а «частное лицо» в базе — словом, которое
    // ՀՎՀՀ быть не может: пусто там значит «не спрашивали» (миграция 0005).
    let individual = text(&worker, "INDIVIDUAL");
    assert!(!individual.is_empty() && !individual.contains(|c: char| c.is_ascii_digit()));
    let migration = root("../../../../tools/deploy/orders/migrations/0005_buyer_tin.sql");
    assert!(migration.contains(&format!("`{individual}`")));
    assert!(migration.ends_with("ALTER TABLE orders ADD COLUMN buyer_tin TEXT;\n"));
    let codes: Vec<String> = Lang::ALL
        .iter()
        .map(|lang| format!("\"{}\"", lang.code()))
        .collect();
    assert_eq!(
        constant(&worker, "LANGS"),
        format!("[{}]", codes.join(", "))
    );
}

/// Строки редакции утверждённых текстов `docs/legal/<name>.<язык>.md`, не
/// сходящиеся с днём `edition` (`ГГГГ-ММ-ДД`) постоянной `_worker.js`. Строка
/// редакции на странице сайта — первый абзац жирным (её разбирает программа
/// сборки, `crates/sw/src/legal.rs`), у каждого языка — своей записью дня.
fn edition_failures(name: &str, edition: &str) -> Vec<String> {
    let (year, rest) = edition.split_once('-').expect("редакция — ГГГГ-ММ-ДД");
    let (month, day) = rest.split_once('-').expect("редакция — ГГГГ-ММ-ДД");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let month_name = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ][month.parse::<usize>().expect("месяц — число") - 1];
    let mut failures = Vec::new();
    let lines = [
        ("hy", format!("**Խմբագրություն՝ {day}.{month}.{year}")),
        ("ru", format!("**Редакция от {day}.{month}.{year}")),
        (
            "en",
            format!(
                "**Edition of {month_name} {}, {year}",
                day.trim_start_matches('0')
            ),
        ),
    ];
    for (code, want) in lines {
        let path = repo.join(format!("docs/legal/{name}.{code}.md"));
        let page = fs::read_to_string(&path).expect("текст читается");
        let found = page.lines().find(|line| line.starts_with("**"));
        if !found.is_some_and(|line| line.starts_with(&want)) {
            failures.push(format!(
                "{name}.{code}.md: строка редакции {found:?}, а ждали «{want}…»"
            ));
        }
    }
    failures
}

#[test]
fn the_server_takes_the_terms_edition_of_the_site() {
    let worker = root("_worker.js");
    let failures = edition_failures("terms", text(&worker, "TERMS"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Учётная запись покупателя (задача 179): регистрация записывает редакцию
/// политики конфиденциальности, с которой человек согласился, — ту, что на
/// сайте. Разойдись она — в базе лежало бы согласие с текстом, которого
/// человек не видел, а страница с прежней получила бы 409 без причины.
#[test]
fn the_server_takes_the_privacy_edition_of_the_site() {
    let worker = root("_worker.js");
    let failures = edition_failures("privacy", text(&worker, "PRIVACY"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// И соглашается человек с той же редакцией: её день — в словах флажка
/// (`Key::AccountConsent`), на каждом языке. Разойдись он с политикой — в базе
/// стоял бы один день, а согласие называло бы другой.
#[test]
fn the_account_consent_names_the_privacy_edition() {
    let worker = root("_worker.js");
    let edition = text(&worker, "PRIVACY");
    let [year, month, day] = edition.split('-').collect::<Vec<_>>()[..] else {
        panic!("редакция — ГГГГ-ММ-ДД, а не {edition}");
    };
    let short = format!("{day}.{month}.{year}");
    let long = format!(" {}, {year}", day.trim_start_matches('0'));
    let wrong: Vec<String> = [(Lang::Am, &short), (Lang::Ru, &short), (Lang::En, &long)]
        .into_iter()
        .filter(|(lang, want)| !i18n::t(*lang, i18n::Key::AccountConsent).contains(want.as_str()))
        .map(|(lang, want)| {
            format!("{lang:?}: в словах согласия нет дня редакции политики «{want}»")
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// С возврата покупателя функция ведёт на страницу заказа его языка
/// (сессия 3) — ту, что пишет сборка: «Купить» своего языка и `order/`
/// (`landing::order_path`). Разойдись адрес — покупатель после оплаты попал
/// бы на 404, а ключ остался бы на сервере.
#[test]
fn the_server_leads_back_to_the_order_page_of_the_buyer_language() {
    let worker = root("_worker.js");
    let pages: Vec<String> = Lang::ALL
        .iter()
        .map(|lang| format!("{}: \"{}order/\"", lang.code(), buy_path(*lang)))
        .collect();
    assert_eq!(
        constant(&worker, "ORDER_PAGES"),
        format!("{{ {} }}", pages.join(", "))
    );
}

#[test]
fn the_function_serves_only_the_wasm_and_the_orders() {
    assert_eq!(
        root("_routes.json").trim(),
        r#"{"version":1,"include":["/app/*.wasm","/api/*"],"exclude":[]}"#
    );
}

/// Письма продавцу о заказах, которым нужен человек (задача 180), — на почту
/// продавца, что стоит в подвале сайта.
#[test]
fn the_seller_is_told_at_the_address_of_the_site() {
    let worker = root("_worker.js");
    assert_eq!(text(&worker, "SELLER_EMAIL"), EMAIL);
}

/// Настоящих писем (задача 179, сессия 3) не шлёт ни одна проверка: секретов
/// сервиса писем нет ни у заданий CI, ни в файлах настроек выкладки — их
/// кладёт человек у Cloudflare, — а проверки сервер писем подменяют
/// (`tools/deploy/orders/test.mjs`, `letters`). Функция без любого из двух
/// не шлёт ничего.
#[test]
fn no_check_can_send_a_real_letter() {
    let worker = root("_worker.js");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files: Vec<PathBuf> = fs::read_dir(repo.join(".github/workflows"))
        .expect("задания CI")
        .map(|entry| entry.expect("файл").path())
        .collect();
    assert!(files.len() > 2, "{files:?}");
    files.push(repo.join("tools/deploy/wrangler.toml"));
    files.push(repo.join("tools/deploy/orders/wrangler.toml"));
    for name in ["EMAIL_TOKEN", "EMAIL_ACCOUNT"] {
        assert!(
            worker.contains(&format!("env.{name}")),
            "функция не знает секрета {name}: проверка ничего не видит"
        );
        for file in &files {
            let text = fs::read_to_string(file).expect("файл читается");
            // Слова о секрете в комментарии — не секрет.
            let given = text
                .lines()
                .any(|line| !line.trim_start().starts_with('#') && line.contains(name));
            assert!(!given, "{}: {name}", file.display());
        }
    }
}

/// Пары «раздел, ключ» → значение из файла настроек wrangler
/// `tools/deploy/<file>`: `[раздел]` и `[[раздел]]` — заголовки, значение —
/// строкой без кавычек, как записано. Хватает файлов выкладки: в них только
/// плоские разделы и строки, числа и `true`/`false`.
fn wrangler(file: &str) -> Vec<(String, String, String)> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/deploy")
        .join(file);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} не читается: {error}", path.display()));
    let mut section = String::new();
    let mut pairs = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[') {
            section = header.trim_matches(['[', ']']).to_owned();
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .unwrap_or_else(|| panic!("{file}: строка «{line}» — не «ключ = значение»"));
        pairs.push((
            section.clone(),
            key.trim().to_owned(),
            value.trim().trim_matches('"').to_owned(),
        ));
    }
    pairs
}

/// Значение ключа `key` раздела `section` — ровно одно.
fn setting<'a>(pairs: &'a [(String, String, String)], section: &str, key: &str) -> &'a str {
    let found: Vec<&str> = pairs
        .iter()
        .filter(|(s, k, _)| s == section && k == key)
        .map(|(_, _, value)| value.as_str())
        .collect();
    match found.as_slice() {
        [one] => one,
        _ => panic!("«{key}» в разделе «{section}»: {found:?}, а ждали одно значение"),
    }
}

/// База заказов у выкладки всем сайта — та же, что у Worker'а сверки
/// `kvartik-orders` (задача 90, 0.0.238): разойдись номер, сверка искала бы
/// зависшие заказы не в той базе, оплатившему без возврата на сайт ключ так
/// и не выдался бы, а сроки хранения не исполнялись. Шлюз — тот же: заказы
/// другого шлюза сверка сочла бы чужими (`stale`). У предпросмотров — своя
/// база: тестовая оплата не ложится в базу сайта. Привязка — `ORDERS`, её
/// читает функция; миграции — одна папка; дата рантайма — одна: код один.
#[test]
fn the_site_and_the_reconciler_share_one_orders_base() {
    let site = wrangler("wrangler.toml");
    let reconciler = wrangler("orders/wrangler.toml");
    let deploy = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/deploy");
    let mut failures = Vec::new();
    let mut same = |what: &str, left: &str, right: &str| {
        if left != right {
            failures.push(format!("{what}: «{left}» и «{right}»"));
        }
    };
    let production = "env.production.d1_databases";
    for key in ["binding", "database_name", "database_id"] {
        same(
            &format!("{key} выкладки всем и Worker'а"),
            setting(&site, production, key),
            setting(&reconciler, "d1_databases", key),
        );
    }
    same(
        "EPG_URL выкладки всем и Worker'а",
        setting(&site, "env.production.vars", "EPG_URL"),
        setting(&reconciler, "vars", "EPG_URL"),
    );
    same(
        "дата рантайма сайта и Worker'а",
        setting(&site, "", "compatibility_date"),
        setting(&reconciler, "", "compatibility_date"),
    );
    same(
        "Worker'у — без адресов (workers_dev)",
        setting(&reconciler, "", "workers_dev"),
        "false",
    );
    same(
        "Worker'у — без адресов (preview_urls)",
        setting(&reconciler, "", "preview_urls"),
        "false",
    );
    let folder = |path: PathBuf| {
        path.canonicalize().map_or_else(
            |error| format!("нет папки {}: {error}", path.display()),
            |path| path.display().to_string(),
        )
    };
    let migrations = folder(deploy.join("orders").join(setting(
        &reconciler,
        "d1_databases",
        "migrations_dir",
    )));
    for env in ["preview", "production"] {
        let base = format!("env.{env}.d1_databases");
        same(
            &format!("привязка {env}"),
            setting(&site, &base, "binding"),
            "ORDERS",
        );
        same(
            &format!("миграции {env} и Worker'а"),
            &folder(deploy.join(setting(&site, &base, "migrations_dir"))),
            &migrations,
        );
    }
    let preview = setting(&site, "env.preview.d1_databases", "database_id");
    if preview == setting(&site, production, "database_id") {
        failures.push(format!(
            "у предпросмотров та же база, что у сайта: {preview}"
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Открытый ключ записью `_worker.js`: 64 шестнадцатеричных знака.
fn hex(key: &[u8; PUBLIC_KEY_BYTES]) -> String {
    key.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Открытый ключ из записи: 64 шестнадцатеричных знака.
fn key_bytes(text: &str) -> [u8; PUBLIC_KEY_BYTES] {
    assert_eq!(text.len(), 2 * PUBLIC_KEY_BYTES, "{text} — не 64 знака");
    let mut bytes = [0; PUBLIC_KEY_BYTES];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * at..2 * at + 2], 16)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
    bytes
}

/// Образцы ключей и дней `tools/deploy/orders/keys.json`.
fn samples() -> serde_json::Value {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/deploy/orders/keys.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} не читается: {error}", path.display()));
    serde_json::from_str(&text).expect("keys.json — JSON")
}

/// Ключ сервера (задача 90, сессия 2): функция сайта подписывает и проверяет
/// ключами, которым верит программа, — ключ автора и ключ сервера в ней те же,
/// что в ядре (`license::PUBLIC_KEY`, `SERVER_KEY`), — а пара проб, которой
/// она подписывает заказы тестового шлюза, программе не доверена. Боевой шлюз —
/// не тестовый, сайт настоящих ключей — домен программы, а подписанные байты
/// и срок тарифа — ядра. Копии в JavaScript иначе разошлись бы молча: ключ
/// сервера, которого программа не знает, — оплаченный ключ «испорчен».
#[test]
fn the_server_signs_with_the_keys_the_window_trusts() {
    let worker = root("_worker.js");
    let mut failures = Vec::new();
    if text(&worker, "AUTHOR_PUBLIC") != hex(&PUBLIC_KEY) {
        failures.push("AUTHOR_PUBLIC — не license::PUBLIC_KEY".to_owned());
    }
    let server = constant(&worker, "SERVER_PUBLIC");
    match SERVER_KEY {
        None if server == "null" => {}
        Some(key) if server == format!("\"{}\"", hex(&key)) => {}
        _ => failures.push(format!(
            "SERVER_PUBLIC = {server}, а license::SERVER_KEY = {SERVER_KEY:?}"
        )),
    }
    let test = key_bytes(text(&worker, "TEST_PUBLIC"));
    if TRUSTED.contains(&test) {
        failures
            .push("пара проб тестового шлюза — среди ключей, которым верит программа".to_owned());
    }
    if samples()["public"].as_str() != Some(text(&worker, "TEST_PUBLIC")) {
        failures.push("TEST_PUBLIC — не ключ пары проб образцов keys.json".to_owned());
    }
    if text(&worker, "TEST_SEED") != "07".repeat(PUBLIC_KEY_BYTES) {
        failures.push("TEST_SEED — не семя пары проб тестов ядра".to_owned());
    }
    let domain = text(&worker, "DOMAIN").replace("\\n", "\n");
    if domain.as_bytes() != DOMAIN {
        failures.push(format!(
            "DOMAIN = {domain:?}, а в ядре — {:?}",
            String::from_utf8_lossy(DOMAIN)
        ));
    }
    if number(&worker, "TERM_MONTHS") != i64::from(TERM_MONTHS) {
        failures.push("TERM_MONTHS — не license::TERM_MONTHS".to_owned());
    }
    if text(&worker, "SITE") != SITE {
        failures.push(format!(
            "SITE = {}, а домен программы — {SITE}",
            text(&worker, "SITE")
        ));
    }
    // Настоящий ключ — только по оплате настоящими деньгами: тестового шлюза
    // (`testepg.arca.am`, письмо банка 2026-11-30) среди боевых не бывает.
    let live = constant(&worker, "LIVE_GATEWAYS");
    if live.to_lowercase().contains("test") {
        failures.push(format!(
            "LIVE_GATEWAYS = {live}: тестовый шлюз среди боевых"
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Образцы, по которым сервер сайта сверяет свою запись ключа и счёт срока
/// (`tools/deploy/orders/test.mjs`), — ключи ядра: подпись пары проб сходится,
/// а поля — те, что названы рядом; дни продления и года со дня выдачи — дни
/// ядра (`license::renewal_last`, `term_last`).
#[test]
fn the_server_samples_are_core_keys_and_days() {
    let samples = samples();
    let public = key_bytes(samples["public"].as_str().expect("public — строка"));
    let mut failures = Vec::new();
    let keys = samples["keys"].as_array().expect("keys — список");
    assert!(keys.len() >= 4, "образцов ключей мало: {}", keys.len());
    let mut versions = (false, false);
    for sample in keys {
        let field = |name: &str| sample[name].as_str().unwrap_or_default();
        let read = Key::read(field("text"), &[public]);
        let Ok(key) = read else {
            failures.push(format!("{}: {read:?}", field("text")));
            continue;
        };
        let plan = match key.plan() {
            Plan::Standard => "standard",
            Plan::Pro => "pro",
        };
        let seats = key.seats().filter(|_| key.version() == 2).map(u64::from);
        versions = (
            versions.0 || key.version() == 1,
            versions.1 || key.version() == 2,
        );
        if key.tin().as_str() != field("tin")
            || plan != field("plan")
            || key.issued().iso() != field("issued")
            || key.until().iso() != field("until")
            || seats != sample["seats"].as_u64()
        {
            failures.push(format!("{}: поля ключа не те, что названы", field("text")));
        }
    }
    if versions != (true, true) {
        failures.push("нужны образцы обеих версий ключа".to_owned());
    }
    let day = |text: &serde_json::Value| Date::from_iso(text.as_str().unwrap_or_default());
    for (name, count) in [
        ("renewal", renewal_last as fn(Date) -> Option<Date>),
        ("first", term_last),
    ] {
        for pair in samples[name].as_array().expect("список пар") {
            let (from, to) = (day(&pair[0]), day(&pair[1]));
            if from.and_then(count) != to || to.is_none() {
                failures.push(format!(
                    "{name}: {pair} — у ядра {:?}",
                    from.and_then(count)
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
