---
name: update-deps
description: "Обновление зависимостей и программ сборки Kvartik (rule 2 of CLAUDE.md) — cargo update и cargo upgrade, новый Rust, что сверять после обновления Leptos, wasm-bindgen, wasm_split_cli_support, js-sys, uuid, Trunk, binaryen, cargo-deny, wrangler; где на машине лежат wasm-bindgen, wasm-opt, wasm-bindgen-test-runner и chromedriver и как их брать. Брать, когда cargo outdated показал обновления, rustc новее rust-version, Chrome обновился и браузерные тесты пишут «session not created», или Trunk не может скачать программу."
---

# Обновление зависимостей

Правило и его причины — CLAUDE.md, rules 1 and 2, и `.claude/rules/process/deps.md`: обновлять, а не откатывать;
сломалось — адаптировать код; сверять по исходникам в реестре
(`~/.cargo/registry/src/*/`), а не по памяти. Здесь — как.

## Порядок

```
cargo update            # в рамках semver, из Cargo.lock
cargo upgrade           # поднять сами требования версий в Cargo.toml
```

Потом — десять проверок rule 4 (skill `finish-task`, шаг 1; `cargo deny
check` здесь обязателен: новые лицензии, дубли и записи RustSec, а после
wasm-bindgen и программы разреза — и `tools/browser/check.mjs`), потом —
открыть приложение и пройти сценарии rule 4 (skill `browser-run`),
выпустить PDF образца. В отчёт — что обновилось и что пришлось адаптировать.
Сменилась версия программы или появилась новая — в той же сессии поправить README.md («Clean computer») и README
`kvartik-private` (CLAUDE.md, «A clean computer»).

**Новый Rust.** `rust-version` в корневом `Cargo.toml` — major.minor
установленного `rustc`; патч числа не меняет. Разошлись — поднять
`rust-version` и число в README, `cargo update` (резолвер edition 2024
подбирает зависимости под `rust-version`), проверки, адаптировать код, а не
глушить `allow`. И уведомление стандартной библиотеки в файле лицензий сайта:
`py -3 -I -X utf8 tools/rust_std_notices.py` пишет
`crates/sw/licenses/rust-std.txt` из установленного Rust (компоненты
`rust-src` и `rust-docs`: состав std для wasm32 и её
`COPYRIGHT-library.html`), а программа сборки сверяет его первую строку
с `rust-version` и со старым сайт не соберёт. Разницу файла — посмотреть
глазами: новый крейт стандартной библиотеки — новое уведомление. Скрипт
останавливается на незнакомой лицензии в «In-tree files» — так и задумано:
у Rust 1.100.0 там появилась запись без пути с «Apache-2.0 WITH LLVM-exception
AND (Apache-2.0 OR MIT)», и её разобрали по `REUSE.toml` тега Rust
(2026-11-13, шапка скрипта), а потом дописали скрипт.

**Новый крейт в wasm без файла лицензии в пакете** (после `cargo update`
или новой зависимости окна) останавливает сборку сайта словами, что делать:
текст из корня репозитория крейта на коммите из его `.cargo_vcs_info.json` —
в `crates/sw/licenses/`, строка — в `NO_FILES`
(`crates/sw/src/licenses.rs`), с днём сверки. Сменилась лицензия в
`Cargo.toml` такого крейта или файл появился в пакете — сборка скажет и это.
Сверено 2026-11-04: у 23 крейтов дерева (Leptos, gloo, rstml и др.) файла
в пакете нет.

**Что `cargo outdated` показывает, а поднимать не надо** (2026-10-16, снова
2026-11-03, 2026-12-01 и 2026-12-04): у `kvartik-sw` — `wasmparser` и `wasm-encoder` 0.264,
`base64` 0.23. Их версия — та, что уже в дереве через `wasm_split_cli_support`
и Leptos (комментарии в `crates/sw/Cargo.toml`): своя новее дала бы второй
экземпляр крейта в сборке. Поднимаются вместе с тем, кто их тянет. `sha2`
у `kvartik-sw` — 0.11, как у ядра (с 0.0.220): с `ed25519-dalek` 3 прежний
0.10 стал вторым экземпляром сам; фичи — те же, что у ядра, иначе в дерево
войдёт `const-oid`.

## Что сверять после обновления какого крейта

- **Leptos** меняет API между минорными версиями: 0.7 переписала
  реактивность и разметку целиком. На 2026-11-01 последняя стабильная —
  0.8.23 (crates.io), и рядом уже 0.9.0-beta2. Примеры из
  интернета под 0.6 выглядят иначе, и копировать их нельзя. Фич по
  умолчанию у `leptos` нет: нужна ровно `csr`.
- **wasm-bindgen:** версия крейта в `Cargo.lock` и версия программы
  `wasm-bindgen`, которой обрабатывается wasm, должны совпадать. Wasm окна
  с 0.0.18 обрабатывает хук сборки (`crates/sw/src/wasm.rs`) программой
  `wasm-bindgen` из PATH и сам сверяет её `--version` с замком. Wasm,
  который собирал бы Trunk (воркер; с 0.0.25 PDF обходится без него), — его
  программой: Trunk подбирает её из `[tools] wasm_bindgen` в `Trunk.toml`,
  иначе из `Cargo.lock` рядом с манифестом крейта, иначе из `cargo metadata`
  (по исходникам, trunk 0.22.0-rc.2, `src/pipelines/rust/wasm_bindgen.rs`);
  закреплять её в `Trunk.toml` не надо: число разойдётся с замком при первом
  `cargo update`. С той же версией поднимаются `wasm-bindgen-test` (в его
  Cargo.toml — точные `=`, пара 0.3.80 ↔ 0.2.130) и программы `wasm-bindgen`
  и `wasm-bindgen-test-runner` — на машине (ниже) и в CI
  (`WASM_BINDGEN_VERSION` и сумма в `ci.yml`; шаг сверяет её с замком).
  Раннер соседней версии может пройти молча: сверяется только номер схемы
  (по исходникам wasm-bindgen-cli-support 0.2.129).
- **Разрез wasm на части держится за внутренности wasm-bindgen**
  (`wasm_split_cli_support` 0.2.5; на wasm-bindgen 0.2.128 он уже ломался —
  leptos#4870). После обновления wasm-bindgen, Leptos или этого крейта —
  `trunk build --release` и формы в браузере: хук сверяет части с главным
  модулем и упадёт, если они не сходятся, но то, что часть делает после
  загрузки, видно только в окне. С 0.2.5 программа разреза ещё и сливает
  мелкие общие куски — и в главный wasm, когда по её модели так дешевле
  (CLAUDE.md, rule K1), — поэтому после её обновления — размер главного
  wasm и `measure --sw` skill `browser-run` (0.2.4 → 0.2.5, 2026-11-06:
  файлов wasm 84 → 22, главный +238 Б, установка service worker 5,43 →
  4,18 с). Разрезу нужны связи компоновщика —
  `-Clink-args=--emit-relocs` в `.cargo/config.toml`; переменная окружения
  `RUSTFLAGS` перебивает эту строку целиком, и сайт с ней не соберётся. Клей
  wasm-bindgen хук дописывает запуском после строки
  `export { initSync, __wbg_init as default };` (0.2.130): сменит
  wasm-bindgen последнюю строку — хук скажет это и остановит сборку.
- **На продолжении после `await` держится транзакция IndexedDB.** Хранилище
  окна ждёт свои запросы внутри транзакции и ставит следующий после
  `await`: это работает, только пока `js-sys` будит задачу Rust микрозадачей
  (`queueMicrotask`, `src/futures/queue.rs` в js-sys 0.3.107; с 0.4.79
  `wasm-bindgen-futures` — лишь оболочка над ним). Документацией
  wasm-bindgen это не обещано; сменится — сломаются браузерные тесты
  хранилища, и их зелёный прогон после обновления `js-sys` и обязателен.
- **Случайность на wasm32 берёт `uuid`, а не getrandom.** `uuid` 1.29 на
  `wasm32-unknown-unknown` getrandom не зовёт: `v4` берёт случайные байты из
  WebCrypto по своей фиче `js`, а без неё (или `rng-getrandom`, `rng-rand`)
  не собирается — `compile_error!` в `src/rng.rs` (по исходникам uuid
  1.28.0, 2026-10-10; в 1.29.0 файл тот же, 2026-10-23; в 1.29.2 — только
  условие `target_family = "wasm"` вместо `target_arch = "wasm32"`,
  2026-11-09; в 1.29.3 файл тот же, 2026-11-30). Ядро передаёт её своей фичей `js`, по умолчанию
  выключенной: библиотека браузерный источник сама не выбирает (README
  getrandom 0.4.3). Включает `kvartik-core/js` каждый, кто собирает ядро под
  wasm32: окно, калькулятор лендинга, браузерный тест ядра — без неё сборка
  падает. У самого getrandom способ менялся между 0.2, 0.3 и 0.4; в 0.4 на
  wasm32 хватает фичи `wasm_js`, флага `--cfg getrandom_backend` больше не
  нужно (по исходникам 0.4.3). После обновления `uuid` сверить заново:
  источник случайности он может сменить в минорном выпуске (так пишет его
  документация 1.29.0).
- **ed25519-dalek:** 3.0.0 вышла 2026-07-06 (crates.io); примеры под 2.x
  могут не собраться. Его `curve25519-dalek` — не старше 5.1.0 (с 0.0.218):
  в 5.0.0 и раньше бэкенд AVX-512 ошибался (RUSTSEC-2026-0620,
  2026-11-30), и `cargo deny` в CI не пускал выкладку. Сборка Kvartik этот
  бэкенд не включает: на wasm32 его нет, а на машине нужны флаги
  `curve25519_dalek_backend` или `target_feature=+avx512ifma,+avx512vl`
  (шапка зависимости в `crates/core/Cargo.toml`).
- **Trunk — 0.22.2 в CI** (с 0.0.218) **и 0.22.3 на машине** (с 2026-12-29; сайт ею собран и проверен целиком 2027-01-01; CI догоняет в KV-182),
  а не 0.21.14 (2025-05-08); выбор 0.22
  по исходникам 0.21 и rc.2, 2026-10-10. В `src/` rc.3 от rc.2 отличается
  только флагом `-C` и подпротоколами WebSocket у прокси `trunk serve`
  (2026-10-16), 0.22.0 от rc.3 — только ключами TLS у `trunk serve`
  и патч-версиями зависимостей (2026-10-20), а 0.22.1 от 0.22.0 — только
  замком зависимостей, среди них tokio 1.54.1 без RUSTSEC-2026-0384 (по
  сравнению выпусков на GitHub, 2026-10-27): записи «по исходникам rc.2»
  здесь и в коде верны и для неё. 0.22.2 от 0.22.1 (по исходникам из
  реестра, 2026-11-30): сжатие wasm, кэш wasm-bindgen и замок папки
  `target/` — только у wasm, который Trunk собирает сам, после проверки
  `data-trunk-skip`, а у нас он не собирает ни одного; очистка `dist/`
  переписана с настройкой `preserve` (у нас её нет — чистит, как прежде,
  всё, кроме `.stage` и `.trunk-lock`); `html.rs` и `hooks.rs` те же.
  На машине 0.22.2 стоял с 2026-11-19, а CI собирал 0.22.1 до 0.0.218:
  разошлись после `cargo install` без `--version`.
  Формат `Trunk.toml`
  у них один, а в 0.22 имена файлов с хэшем считаются от выходных байтов
  и не расходятся с SRI (trunk-rs/trunk#1028) — на этом держится кэш service
  worker; wasm-opt по умолчанию version_131 вместо version_123. Хук сборки
  берёт свою версию — `WASM_OPT_VERSION` в `crates/sw/src/wasm.rs`
  и `BINARYEN_VERSION` в `ci.yml`: с 0.0.18 это была та же 131, с 0.0.81 —
  version_133 (решение человека 2026-11-05). Wasm окна Trunk не собирает:
  `data-trunk-skip` в `index.html`, а без него он нашёл бы `Cargo.toml`
  рядом со страницей и собрал бы свой, неразрезанный (по исходникам
  0.22.0-rc.2, `src/pipelines/html.rs`). Версия записана в трёх местах:
  `trunk-version` в `crates/app/Trunk.toml`, `TRUNK_VERSION` и сумма архива
  в `.github/workflows/ci.yml`. Ставится
  `cargo install trunk --locked --version 0.22.3` (README.md): без `--version` cargo
  взял бы последнюю, какой здесь ещё не собирали.
- **Раскладку сайта, wasm окна и `sw.js` делает хук Trunk `post_build`**
  (`cargo run -p kvartik-sw -- --root public/root --wasm kvartik-app
  public/sw.js`): он идёт из папки `Trunk.toml`, когда `index.html` уже
  дописан, а папка сборки — в `TRUNK_STAGING_DIR`, профиль —
  в `TRUNK_PROFILE`, `public_url` — в `TRUNK_PUBLIC_URL` (по исходникам
  trunk 0.22.0-rc.2, `src/hooks.rs`, `src/pipelines/html.rs`). Trunk кладёт
  всё в корень папки сборки, а `public_url` меняет только адреса в странице;
  программу в `app/` перекладывает хук (с 0.0.34). Поэтому `trunk serve`
  отдаёт сайт от корня (`serve_base = "/"`): по умолчанию он отдавал бы
  папку сборки с адреса `public_url` (`src/serve/mod.rs`). Упал хук — упала
  сборка. После обновления Trunk сверить порядок этапов и посмотреть
  `dist/`: в `app/index.html` — `<script type=module
  src=/app/…kvartik-app-…js>` и ни одного встроенного скрипта, а строка
  `const BUILD = "dev"` в `app/sw.js` — обновления выключены у всех.
- **wrangler выкладки** (задачи 15 и 50) — 4.149.0 из npm,
  в `tools/deploy/package.json` с замком: `npm ci --ignore-scripts` в CI
  ставит всё его дерево по суммам замка, без скриптов установки, а в сайт он
  не попадает. Это самый ранний выпуск без известной уязвимости
  (`npm audit`: `sharp` в 4.146–4.148, 2026-10-15). Новая версия —
  `npm view wrangler version`; поднимать —
  `npm install --package-lock-only --ignore-scripts wrangler@<версия>`
  в `tools/deploy`, `npm audit` и выкладка предпросмотром (pull request): тип
  каждого файла ставит при загрузке wrangler (пакет `mime`), и проверка
  выкладки увидит, если он сменился. Под Claude Code (`CLAUDECODE=1`)
  wrangler считает себя в руках ИИ-агента и `pages project create`
  выкладывает текущую папку в Workers вместо создания проекта (по исходникам
  4.146.0, `detect-agent.ts`): проект и вход в Cloudflare — в терминале
  человека. Тот же wrangler из `tools/deploy/node_modules` — сервер
  глазного прогона (skill `browser-run`).
- **Браузерные API** — по MDN и caniuse с датой проверки, а не по памяти
  (rule K1).

## Программы на машине

Инструменты: `cargo-outdated`, `cargo-edit` (даёт `cargo upgrade`), цель
`wasm32-unknown-unknown`, Trunk 0.22.3 и cargo-deny
0.20.2 (тот же выпуск, что в `ci.yml`) на машине есть: cargo-outdated 0.20.0, cargo-edit 0.13.14 (поставлено заново 2027-01-01, сверено
2027-01-02; весь список программ с версиями — README.md, «Clean computer»).
Версия и сумма архива cargo-deny записаны в двух заданиях CI — `ci.yml`
и `advisories.yml` (проверка по расписанию, с 0.0.79): меняются вместе. Базу RustSec
cargo-deny с этой машины скачивает: беды Trunk с DNS у него нет (проверено
2026-10-10, 0.20.2).

Для сборки сайта в `~/.cargo/bin` (он в PATH) лежат `wasm-bindgen` 0.2.130
(с 2026-11-01) — из того же архива, что раннер ниже, — и `wasm-opt` binaryen
version_133 (с 2026-10-23; сборка берёт его с 0.0.81); оба — те же и 2027-01-02. Суммы sha256 архивов
сверены с файлами выпуска и с полем `digest` в API GitHub. У `wasm-opt.exe`
сумма `4217d75f…a8f4ba` совпадает с файлом из
`binaryen-version_133-x86_64-windows.tar.gz` (сверено 2026-11-05). Без них
`trunk build` останавливается и говорит, какой программы не хватает.
Прежней version_131 на машине с 2027-01-01 нет (лежала в кэше Trunk, ею собирали
сравнительную сборку для замера): понадобится — взять из её выпуска.

Для браузерных тестов в `~/.cargo/bin` лежат (2026-11-01):
`wasm-bindgen-test-runner` 0.2.130 — из архива выпуска wasm-bindgen
`wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz` (github.com/
wasm-bindgen/wasm-bindgen), сумма sha256 сверена с файлом выпуска;
и chromedriver 159.0.8154.113 (2027-01-02, та же сборка, что у Chrome; до того — 157.0.8103.39 и 155.0.8059.40) — из
Chrome for Testing (`storage.googleapis.com/chrome-for-testing-public/
<версия>/win64/chromedriver-win64.zip`; сумм CfT не публикует, md5 сверен по
заголовку `x-goog-hash`). Драйвер годится только к Chrome той же сборки
(major.minor.build): с Chrome 155.0.8059.80 и .85 драйвер .40 работал,
а Chrome 157.0.8103.39 (2026-11-04) от него отказался. Сменится сборка —
тесты упадут с «session not created», и драйвер берётся заново той же
версии, что Chrome. Версия Chrome — имя папки рядом с `chrome.exe`:
`chrome.exe --version` на Windows открывает окно вместо ответа. Раннер ищет
драйвер в PATH и первым берёт geckodriver: появится он — переменная
`CHROMEDRIVER` выберет Chrome явно (так в CI).

Для тех же тестов в Firefox (задача 54) — geckodriver 0.37.1 в
`~/.cargo/drivers/` (2026-10-16), **вне PATH**: в PATH раннер взял бы его
первым, и обычный прогон ушёл бы в Firefox; выбирает его переменная
`GECKODRIVER`. Архив `geckodriver-v0.37.1-win64.zip` (github.com/mozilla/
geckodriver), сумма sha256 сверена с полем `digest` в API GitHub;
`geckodriver.exe` — `e95b4eac…020d`. Firefox — 162.0.2 на машине (2027-01-02; версия —
`Version` в `application.ini` рядом с `firefox.exe`), 157.0 в образах CI
24.04 и 26.04 (`$GECKOWEBDRIVER`, runner-images, 2026-10-16). Драйвер
к сборке Firefox не привязан, как chromedriver к Chrome: geckodriver
поддерживает диапазон версий — его список в выпуске на GitHub. Настройки
профиля Firefox для тестов — `crates/app/webdriver.json` (CLAUDE.md,
rule 4).

Шрифты пересобирает `tools/fonts.py` — Python 3 и fontTools 4.60.1 в своём
окружении `.venv-fonts/` (как — в шапке скрипта); сборке и CI они не нужны:
готовые файлы лежат в репозитории. Так же таблицу стран
(`crates/core/src/model/country/names.rs`) пишет `tools/countries.py` из
CLDR — ему хватает стандартной библиотеки Python.

Hooks и скрипты skills — Node без зависимостей (на машине 26.15.1, 2027-01-02; CI берёт
Node из образа раннера).

## Trunk не может скачать программу

Trunk сам скачивает wasm-bindgen и wasm-opt своим резолвером DNS (hickory),
а роутер на машине автора отвечает ему `Form Error`, хотя curl и nslookup
работают (проверено 2026-10-10, trunk 0.22.0-rc.2). С 0.0.18 Trunk wasm не
собирает и их не качает, а PDF (0.0.25) обошёлся без воркера; вернётся это
с первым wasm, который соберёт Trunk. Обход: скачать архивы с тех же
адресов curl'ом и положить программы в кэш Trunk —
`%LOCALAPPDATA%\trunkrs\trunk\cache\wasm-bindgen-<версия>\wasm-bindgen.exe`
и `…\cache\wasm-opt-version_<N>\bin\wasm-opt.exe` — или в PATH: той же
версии Trunk берёт оттуда. В CI это не нужно.

## Скачанное

Архив программы — в свою пустую папку `C:\tmp\k<номер>\…`, сумма sha256 —
сверить с файлом выпуска до запуска; в CI — закрепить суммой, как Trunk
и cargo-deny в `ci.yml` (rule 9). Убрать после задачи (rule 10).
