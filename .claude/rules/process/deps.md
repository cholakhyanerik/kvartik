---
paths:
  - "**/Cargo.toml"
  - "Cargo.lock"
  - "deny.toml"
  - ".cargo/config.toml"
  - "tools/deploy/package.json"
  - "tools/deploy/package-lock.json"
  - "tools/rust_std_notices.py"
  - ".claude/skills/update-deps/**"
trigger: model_decision
description: "Rust version, dependency updates, where crates break: Leptos, wasm-bindgen, js-sys, Trunk, wrangler. Read before changing Cargo.toml, Cargo.lock, deny.toml or tools/deploy/package.json."
---

# Зависимости и версия Rust

> Details of rules 1 and 2. The Russian text is moved here word for word from the earlier CLAUDE.md: «этот файл» and
> «сюда» in it mean the rules as a whole. New text is written in English.

## Rules 1 and 2. Перед написанием кода — проверить Rust и зависимости

**Версия Rust в проекте — та, что стоит в системе.** `rust-version`
в корневом `Cargo.toml` всегда равна major.minor установленного `rustc`
(на 2026-10-10 — 1.99). Патч-выпуск язык не меняет, и число из-за него не
трогают. Разошлись — проект догоняет Rust в той же задаче: поднять
`rust-version` и число в README, `cargo update` (резолвер edition 2024
подбирает зависимости под `rust-version`), уведомление стандартной
библиотеки в файле лицензий (`tools/rust_std_notices.py`: со старым сайт
не соберётся), проверки rule 4, и
**адаптировать код**, а не глушить предупреждения `allow`. Причина та же,
что в Arpa: проект проверяется тем компилятором, которым собирается.

Если обновления зависимостей есть — `cargo update`, `cargo upgrade`
и проверки rule 4 с `cargo deny check` (новые лицензии, дубли и записи
RustSec). Как и что сверять после обновления какого крейта, где на машине
лежат программы сборки и тестов, их версии и суммы — skill `update-deps`
(`.claude/skills/update-deps/SKILL.md`). **Дальше — обязательно:**

1. Посмотреть, **не сломалось ли что-то**: не только сборка — открыть
   приложение, пройти сценарии rule 4, выпустить PDF образца.
2. Сломалось — **адаптировать код под новую версию**, а не откатывать её.
   Откат допустим, только если новая версия несовместима принципиально,
   и тогда объяснить причину.
3. Проверять **по исходникам в реестре** (`~/.cargo/registry/src/*/`), а не
   по памяти: имена и типы меняются молча. Самые вероятные точки поломки
   (что сверять — в `update-deps`):
   - **Leptos** меняет API между минорными версиями (0.7 переписала всё),
     а примеры под 0.6 из интернета не годятся; фича — ровно `csr`.
   - **wasm-bindgen:** версия крейта в замке, программ `wasm-bindgen`
     и `wasm-bindgen-test-runner` на машине и в CI и пара
     `wasm-bindgen-test` совпадают — раннер соседней версии проходит молча.
   - **Разрез wasm на части** держится за внутренности wasm-bindgen и за
     `--emit-relocs` в `.cargo/config.toml`; `RUSTFLAGS` эту строку
     перебивает, и сайт не соберётся. Собранный, но не рисующий экраны
     разрез видит только `tools/browser/check.mjs`.
   - **Транзакция IndexedDB** держится на том, что `js-sys` будит задачу
     микрозадачей, а это не обещано: после обновления `js-sys` — зелёные
     браузерные тесты хранилища.
   - **Случайность на wasm32** — фича `js` у `uuid` через `kvartik-core/js`;
     источник `uuid` может сменить в минорном выпуске.
   - **ed25519-dalek** 3.x: примеры под 2.x не собираются.
   - **Trunk — 0.22, а не 0.21:** имена файлов с хэшем от выходных
     байтов держат SRI и кэш service worker; версия — в трёх местах.
   - **Хук Trunk `post_build` (`kvartik-sw`)** раскладывает сайт, собирает
     wasm и пишет `sw.js`: после обновления Trunk — сверить `dist/`.
   - **Trunk качает программы своим резолвером DNS**, а роутер машины
     автора ему отказывает; обход — в `update-deps`.
   - **wrangler** — по замку `tools/deploy`, самый ранний выпуск без
     известной уязвимости; под `CLAUDECODE=1` проект и вход в Cloudflare —
     в терминале человека.
4. Браузерные API — по MDN и caniuse с датой проверки, а не по памяти
   (rule K1).
5. Сообщить, что именно обновилось и что пришлось адаптировать.
