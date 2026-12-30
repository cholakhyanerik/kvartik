---
paths:
  - "Cargo.toml"
  - "CHANGELOG.md"
  - "README.md"
  - "crates/app/public/notes.json"
  - "crates/app/tests/notes.rs"
  - ".github/workflows/**"
  - ".gitignore"
  - ".claude/skills/finish-task/**"
trigger: model_decision
description: "Version and format numbers, README, CHANGELOG, notes.json, commit and push, CI, cleanup, the public repository. Read before raising a version, writing the changelog, pushing or cleaning up."
---

# Версия, CHANGELOG, «Что нового», коммит, CI, уборка

> Details of rules 7, 8, 10 and 11. The Russian text is moved here word for word from the earlier CLAUDE.md: «этот файл» and
> «сюда» in it mean the rules as a whole. New text is written in English.

## Rule 7. Version and docs move together with the code

Code, version and docs drift apart silently: nothing fails to build, and it is noticed months later. So a task ends
with four questions.

**1. Is the version raised?** Every task that changes the program or the site raises it: a person reports a problem
and names the version from «About», and when three different builds share one number there is nothing to reproduce.
Only `version` in `[workspace.package]` of the root `Cargo.toml` is edited — the single source of truth: the window
reads it through `env!("CARGO_PKG_VERSION")` and writes it into every backup.

The number follows the «Plan» in [README.md](../../../README.md): **patch** — every task; **minor** — a line of the
plan is closed in full (0.1.0 is the build in which everything of line 0.1 works); **major** — line 1.0, the launch.
Whether a line is closed is the owner's decision. A release is the tag `v<version>`; for the site it is also a deploy
(rule 8).

Work that changes neither the program nor the site — rules, the board, letters, tooling — does **not** raise the
version: a version is a deploy and a «What's new» window in front of every user. Such work gets a line under
`## Unreleased` in the changelog, and the next version takes those lines into its entry.

**2. Did a format change?** Four numbers that must not be mixed up, each with its own reason to grow:

| Number | Where | When it grows |
|---|---|---|
| program version | `Cargo.toml` | every task that changes the program or the site |
| `format_version` | the data and the backup file | what lies in IndexedDB or in the backup changed; with it — a migration, a sample of the previous version's backup and a test (rule 4) |
| rules version | `version` in the rules file (`2026.1`, `2026.2`…) | any rate, deadline, threshold or record changed, but not a re-check of a source; every record also has its own dates in force; a forgotten raise is caught by the test of the values' fingerprint (`tax::rules`) |
| IndexedDB version | `store` | object stores or indexes changed; with it — the upgrade handler and a test |

**3. Is `README.md` out of date?** Update it when the change is visible to a user: a feature appeared, went or
changed, requirements changed, or the «Plan» moved. Refactoring does not touch README: it describes the product, not
the code. Short lists, English.

**4. Is it time for a new rule?** Yes, when the next one would stumble over it: silent behaviour of a library or a
browser, a change of the law, a decision that the code does not explain and that is easy to «fix» back, a new layer
(then also its row in `layers-*.md`). Not when the code already shows it, not details of one task, not what is already
written (look for a duplicate first). Short and **with the reason**: a rule without its why looks arbitrary in half a
year. Where it goes: rule 17.

Name the new version and every change of README.md and of the rules in the report, each on its own line. The last word
is the owner's: whether a special case becomes a rule, and whether a line of the plan is closed.

## CHANGELOG.md

A version number alone tells nothing, and git history does not answer quickly what changed in a build. So together
with the version, at the top of the file:

- **Heading** `## <version> — <YYYY-MM-DD>`, exactly the version of `Cargo.toml`; sections `Added`, `Changed`,
  `Fixed`, only the ones needed. **In English** since 2026-12-26; older entries stay as they were written.
- **What the user sees, in the user's words.** No names of functions or files. The reason is worth more than a list:
  «an invoice issued after midnight no longer slips into the previous quarter» says more than «dates moved to the
  calendar type».
- **A change of the data format — a line of its own**: will earlier versions open a backup made by the new one.
- **A change of tax rules — a line of its own**: what, from which date, by which law («Turnover tax rates from
  1 January 2027 — law ՀՕ-…-Ն»).
- **A version with no change in the program still gets an entry**, one line: nobody finds a missing version later.
- The fresh entry is also the text of the commit.

**With the entry — the «What's new» note**: the version at the top of `crates/app/public/notes.json`, in three
languages, one or two sentences per point about what the person will see. The window shows it after the update, in its
own language; a version without changes says so there too. The language rules are those of the window's strings
(`i18n::flaw`); notes over `release::MAX_NOTES` are removed from the end. How — skill `finish-task`.

## Rule 8. Commit and push after every task, without asking

Work that stays only in the working copy is easily lost, so a finished task is committed and pushed at once (the
owner's decision, 2026-10-10):

```
git add <the files of the task>
git commit -F <a message file outside the project>     # <version>: <what changed, from the fresh CHANGELOG entry>
git push origin main
```

**Without asking means the checks answer for it.** A push goes into the common history and cannot be taken back
quietly, and **for the site a push to `main` is a deploy to every user** (CI deploys after the checks, rule 9). So only
a finished task goes to `main`, with all ten checks green and its own look at the window and the PDF. A failed test,
a task done in part, or one that needs the owner's decision is not pushed: the report says what is in the way and what
`git status` shows. Something doubtful goes to a branch with a preview. The server refused (others' commits in `main`)
— never `--force`: tell the owner.

- **Docs, rules, the board and letters** go in commits of their own with `[skip ci]` in the message: they deploy
  nothing. Not in one push with a version: `[skip ci]` in the last commit skips the run for the whole push.
- **A freeze** (the bank is reviewing the site, a release waits for the owner's «да») is written at the top of
  `TASKS.md`, in a line that starts with `> **Freeze`; until it is lifted only `[skip ci]` commits go to `main`.
  **CI holds it too** (the owner's decision, 2026-12-26: there are two agents, both push without asking, and one forgotten
  `[skip ci]` would deploy the site in the middle of the bank's review). The deploy job reads `TASKS.md` of the pushed
  commit before the first step with the Cloudflare token (`tools/deploy/freeze.mjs`) and stops while the line is there, or
  when the board cannot be read. Previews of pull requests and the daily rates go on as usual. The test
  `crates/app/tests/freeze.rs` runs the lock and checks its place.
- **The release commit itself takes the freeze line off** — only on the owner's «да», in the same push as the version: with
  the line still there the job stops, and a `[skip ci]` commit after it would deploy nothing. The rest of the board waits
  for a green CI. The release is put off after all — the line goes back at once, with `[skip ci]`. What the lock does not
  stop: «Re-run» of an earlier run — it takes the board, and the workflow, of its own commit.
  A version pushed by mistake does not reach the site, but must not stay in `main` either: the deploy of the rates takes
  `tools/deploy` and the site function from there. Undo it with a reverting commit, `[skip ci]`.
- **After the push — wait for CI and say how it ended** (`gh run watch`). A red run does not remind of itself, and
  silence looks like success (Savio: a test did not compile on macOS for a month and a half).

## Rule 10. Clean up after the push

Probes and measurements (crates, their build folders, downloaded sources and archives), copies of `dist/`, temporary
Chrome profiles, logs, drafts of the session, worktrees — deleted; the servers and browsers of the run — stopped, only
your own (the owner's decision, 2026-10-14). They pile up otherwise: 1.4 GB after task 58, 4.5 GB after task 12.

- Everything temporary of a task lives in one place with its number — `C:\tmp\k<id>…` or the session's scratch folder
  — and helpers are told the same.
- Copies for breaking things go right after each version, not at the end of a batch (2026-11-25): the own build folder
  of such a copy grew to 23 GB and filled the disk; now they share the build folder of the project
  (`process/checks.md`).
- What stays is what the owner looks at, and it lies outside `target/` (the owner's decision, 2026-12-29): scenarios and
  tests write into `target/look/` as before, and at the end of the session the shots are copied to
  `C:\dev\kvartik-look\task-<id>` — next to the repository, not in it — and it is checked that they are there. `cargo clean`
  removes the whole `target/`, and the shots of KV-185 went with it twenty seconds after the session. The folder goes into no
  repository: shots are made anew when they are needed.
- Leftovers of earlier tasks are not deleted silently: name them in the report, delete on the owner's word.
- The report says what is removed and what remains.

## Rule 11. GitHub Actions minutes

The owner runs Actions in many repositories. A free account has 2,000 minutes a month for all its private
repositories together, and without a payment method jobs simply stop: that is why this repository went public on
2026-11-21. A public one uses the standard runners for free and counts no minutes; the larger runners are paid even
here (docs.github.com, «GitHub Actions billing», 2026-11-21). Still:

- run the checks on the machine first, and push a finished task, not fixes one by one;
- `[skip ci]` for everything that deploys nothing;
- every job has `timeout-minutes`: GitHub waits six hours for a hung one, and the site check once stood for 22 minutes
  (2026-11-15; since 0.0.133 a DevTools command in `tools/browser/cdp.mjs` has its own limit, 120 s);
- one operating system: the wasm is the same everywhere, and a matrix would only be needed by a desktop version, which
  is not planned (the owner's decision, 2026-11-17);
- scheduled jobs stay small: the rates deploy (`rates.yml`) is about two minutes on a working day and half a minute on
  a day off — same rates, nothing deployed.

## The public repository (rule 9)

**Репозиторий публичный — с 2026-11-21** (решение человека): у приватного
кончились минуты CI (2 000 в месяц у GitHub Free на все приватные
репозитории аккаунта, а без способа оплаты задания не запускаются вовсе),
и выкладка встала. У публичного обычные раннеры GitHub бесплатны и минут
не считают, а большие — платные (docs.github.com, «GitHub Actions billing»,
2026-11-21). Поэтому всё, что ложится в репозиторий, видно всем, вместе
с историей: ни ключа, ни токена, ни чужих персональных данных в нём быть
не должно (rule 9), ни контрольного кода запроса в ведомство: по номеру
и коду запрос на e-request.am открывает любой. И ни настоящего ՀՎՀՀ: у ИП
это номер человека, поэтому в тестах ИНН и номер регистрации — выдуманные
(с 0.0.178), а прежний настоящий остался только в зашифрованных образцах
копий: они не пересобираются (rule 4), и это принятое исключение (решение
человека 2026-11-23). Новый образец — с выдуманным ՀՎՀՀ (с 0.0.182, задача
121, решение человека 2026-11-23): поверх прежнего он нёс бы настоящий номер
в каждый следующий, поэтому образец 0.0.182 правлен из DevTools, и вся
цепочка дальше чиста. Ключи лицензий в образцах — только подписью пары проб
тестов, никогда ключом автора: тот в публичном образце был бы рабочим ключом
для любого, кто восстановит образец паролем из `samples.rs`. Коды и имена сотрудников, принявших заявления, агент
держит в своих записях вне репозитория (с 0.0.176). Из истории их, адрес
сотрудника банка и настоящие ИНН убрала перезапись 2026-11-23 (решение
человека; `git filter-repo --sensitive-data-removal --replace-text`), и хэши
коммитов с 0.0.12 новые: клон, сделанный раньше, не отправлять никогда — он
вернул бы удалённое. Старые коммиты держали закрытые PR № 1 и 2 (не влитые
ветки задач 102 и 111), а их GitHub переписать не даёт: по запросу человека
(тикет 5044431) GitHub Support удалил оба PR, собрал мусор и очистил кэш,
и старые коммиты по хэшу не отдаются нигде — ни страницей, ни `.patch`,
ни API (проверено 2026-11-28). Данные, уже бывшие на виду, считать
раскрытыми (слова Support): чистка убрала их с GitHub, но не у того, кто
успел их взять. **В публичный репозиторий не класть ничего, что нельзя
сменить**: такая чистка — разовое исключение Support, помогают они убрать
только то, что нельзя обезвредить сменой ключей, а в следующий раз спросят,
что за данные. Попало всё же — сначала сменить всё, что можно сменить
(ключ, токен, пароль), и только потом просить Support, описав, что за данные
и почему их не сменить. Хэшей старых коммитов в репозитории нет и не будет:
хэш ведёт к данным в любой копии, где они остались (форк, чужой клон), —
в тексте «старая вершина `main` (0.0.178)», а хэши — только в записях
агента вне репозитория. Вся история
проверена 2026-11-23 (задача 119): токенов, паролей и закрытых ключей в ней
нет. Задания по расписанию
(`rates.yml`, `advisories.yml`) GitHub в публичном репозитории выключает
сам, молча, после 60 дней без активности (docs.github.com, «Disabling and
enabling a workflow», 2026-11-23): курсы ЦБ на сайте перестали бы новеть.
Поэтому задание `keepalive` в `rates.yml` каждый день включает оба, а с 50-го
дня без коммита в `main` краснеет: что включение снова отсчитывает 60 дней,
говорят только сторонние проекты, а не GitHub (rule K1). Открыт код для чтения, а не для использования: все
права — у автора, и это говорит `LICENSE` на трёх языках (решение человека
2026-11-22); новая лицензия на код — тоже его решение (rule 12). Прогоны из форков секретов не получают, а
выкладывают только push в `main` и PR из самого репозитория (`ci.yml`,
задача выкладки).
