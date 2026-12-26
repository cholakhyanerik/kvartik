---
paths:
  - "CLAUDE.md"
  - "AGENTS.md"
  - "GEMINI.md"
  - ".claude/**"
  - ".agents/**"
trigger: model_decision
description: "Where the rules come from, the old rule numbers, how Claude Code and Antigravity load rules, skills, agents, hooks and memory. Read before changing CLAUDE.md, AGENTS.md, GEMINI.md, .claude/ or .agents/."
---

# Откуда эти правила и где что лежит

> Details of where these rules come from. The Russian text is moved here word for word from the earlier CLAUDE.md: «этот файл» and
> «сюда» in it mean the rules as a whole. New text is written in English.

## The common list of 19 rules (2026-12-26)

The owner keeps one numbered list of rules for all projects. On 2026-12-26 it replaced Kvartik's own numbering
(rules 1–15, taken over from Arpa and Savio), and `CLAUDE.md` was rewritten from Russian into English: rules 1–19 in the
owner's order, with the project's own rules after them as K1–K3. Everything the earlier file said in more words lies in
`.claude/rules/`, moved word for word.

**Old numbers.** «Правило N» in Russian — in comments of the code, in docs, in the changelog and in git — is always the
old numbering; «rule N» in English is the new one, so the two cannot be mixed up:

| Old «Правило» | Now |
|---|---|
| 1 fast app | rule 3 |
| 2 old functions keep working | rule 4 |
| 3 dependencies, Rust version | rules 1 and 2 |
| 4 only through `tokens.css` | rule 15 |
| 5 version and docs | rule 7 |
| 6 success may mean nothing happened; a tax rule needs a source | rules K1 and K2 |
| 7 the task registry; a defect is fixed at once | rules 5 and 6 |
| 8 agents, 12 several tasks | rule 13 |
| 9 autonomy | rule 12 (the private key — also rule 9) |
| 10 CHANGELOG | rule 7 |
| 11 commit and push; cleanup; CI minutes | rules 8, 10 and 11 |
| 13 security | rule 9 |
| 14 design and UX | rule 15 |
| 15 posts | rule K3 |

`FEATURE_TASKS.md`, the earlier registry, was taken apart the same day: what is still to be done — `TASKS.md`, the
long notes of the tasks — `docs/tasks/`, the checked facts about taxes and the market — `docs/research/`.

Decisions taken with the move, and why:

- **Three equal files, not an import.** `CLAUDE.md`, `AGENTS.md` and `GEMINI.md` hold the same text byte for byte:
  the owner asked for the full rules in each. A hook copies the edited one to the other two, and
  `crates/app/tests/claude_md.rs` fails when they differ.
- **Everything else exists once**, in `.claude/`, and Antigravity is pointed there: copies would drift apart.
- **The memory stays where Claude Code keeps it**, outside the repository: it holds the owner's private notes, and the
  repository is public.
- **The old Russian details are not translated**: they are full of quoted law and measured facts, and a translation in
  bulk would only add mistakes. New text is in English; an old passage is translated when it is reworked anyway.
- **Autonomy (rule 12) keeps the owner's reserved decisions** — law, legal texts, prices, outside addresses, the private
  key: the new list repeats the rule without them, but does not lift those decisions.

## Two agents, one set of files

| What | Lives in | Claude Code | Antigravity (Gemini) |
|---|---|---|---|
| rules | `CLAUDE.md` = `AGENTS.md` = `GEMINI.md` | reads `CLAUDE.md` | reads `AGENTS.md` and `GEMINI.md` |
| details | `.claude/rules/**` | by itself, when it opens a file under `paths:` | `.agents/rules.json`; sees the path and the `description` and reads the file itself |
| skills | `.claude/skills/<name>/SKILL.md` | by itself | `.agents/skills.json` |
| subagents | `.claude/agents/<name>.md` | by itself | `.agents/agents/<name>.md`: its own header and a pointer to the same text |
| hooks | `.claude/hooks/*.mjs` | `.claude/settings.json` | `.agents/hooks.json` |
| memory | `~/.claude/projects/c--dev-kvartik/memory/` | auto memory | `session.mjs` puts `MEMORY.md` into the session; new facts are written there |

Checked by the documentation and live on 2026-12-26: Claude Code 2.1.356, Antigravity CLI 1.6.4 (Windows, the VS Code
extension 1.14.0 runs the same program).

- **`trigger: glob` does nothing in Antigravity 1.6.4**, with no error: nine ways to write the mask were tried, in
  `.agents/rules/` and through `rules.json`; the rule did not come after reading a file, after editing it, on the next
  message or on a mention of the file. `trigger: model_decision` works: the agent sees the path and the description, and
  read the rule before it planned a change to a file the description named. So every file here has `model_decision`,
  and its description says which files it covers.
- **Antigravity looks one folder deep**: every folder of `.claude/rules/` has its own line in `.agents/rules.json`.
- **It reads both `AGENTS.md` and `GEMINI.md`**, so the rules stand in its context twice; `exclude` in `rules.json` does
  not hide the file in the root. Another reason to keep them short.
- **Limits.** Antigravity cuts a root file at 24,000 bytes and reads a file by 800 lines or 45 KiB at a time. Claude Code
  with a 200K context gives only the first 40,000 characters of a rules file and leaves the rest unread: until
  2026-12-26 four files here were longer. The test holds both limits.
- **Unknown header fields are skipped by both**: Claude Code reads only `paths`, Antigravity — `trigger` and
  `description`; one header serves both.
- **Hooks of Antigravity** start with `cmd` in the folder `.agents/`, get `toolCall` on stdin and refuse with
  `{"decision": "deny", "reason": …}` and exit code 0. In the desktop app they and the subagents stay off until the owner
  presses «Trust» for the folder; rules and skills work without it.
- **Antigravity keeps no memory of its own between conversations** (its docs, «Migrate from Jules» and `/learn`), so there
  is nothing to keep in step with. `/learn` offers to write into `.agents/rules` or `.agents/skills`: agree to the text,
  but put it into `.claude/` — the hook refuses the other place.

After an update of either tool: `node .claude/hooks/test.mjs`, one live refusal of the hook, and a look at what the tool
loaded (`/context all` and `/memory` in Claude Code; the «Customizations» list in Antigravity).

## Откуда правила (до 2026-12-26)

Kvartik (имя — решение человека 2026-10-15; в описании проекта было
рабочее «ԱՁ գրասենյակ») — веб-приложение
для индивидуальных предпринимателей Армении (ԱՁ, по-русски ИП) на налоге
с оборота: счета и акты на трёх языках, книга доходов и расходов в AMD, USD
и EUR, налог по кварталам, сроки и готовые числа для отчёта. Приложение
**local-first**: открывается в браузере, а данные живут на устройстве
пользователя. Сайт статический, а сервер у нас один и маленький — функция
сайта, которая отдаёт wasm программы сжатым плотнее, чем сжимает хостинг
(с 0.0.154, задача 109); данных программы на нём нет. С 0.0.233 она же
принимает заказы ключей (задача 90): в базе D1 — заказ с ՀՎՀՀ покупателя,
а оплату сервер узнаёт у шлюза банка сам и оплаченному выдаёт ключ,
подписанный ключом сервера (с 0.0.234), и чек через VCR (с 0.0.236); базы
заказов привязаны с 0.0.238, а до запуска оплаты картой секретов шлюза
и кассы и закрытого ключа сервера у сайта нет. Сервера пробного
периода на ИНН (0.0.152–0.0.161, задача 106) больше нет: пробуют программу
ключом продавца (с 0.0.162, задача 113). Пишется на
Rust: ядро — обычный крейт, окно — Leptos (CSR) в WebAssembly, сборка — Trunk.
Правила обязательны при любом изменении кода.

Описание продукта, рынка и плана для людей — два документа в Claude Docs:
исходный, ещё с настольным планом (2026-10-09,
https://claude.ai/artifact/TAY7Ce4oNz9Q7AQ2swnaBS), и текущий — веб,
сверка налогов и рынка 2026-10-10
(https://claude.ai/artifact/ADAVane5xh1QYiZk3ciA5R). Где документы и этот
репозиторий расходятся, прав репозиторий. Что дали описание и разбор
2026-10-10 — в `docs/research/`.

**Откуда эти правила и насколько им верить.** Первый CLAUDE.md начат по образцу
CLAUDE.md проекта Arpa (`C:\dev\arpa`), а тот — по образцу Savio
(`github.com/cholakhyanerik/savio`): автор один. Прежние номера правил были
общими у всех трёх; с 2026-12-26 — список выше.
Расходится предмет: вместо окна egui и звукового потока здесь браузер,
хранилище на устройстве пользователя и налоговый закон. Знание здесь пяти
видов, и путать их нельзя:

- **(опыт Arpa/Savio)** — проверено вживую там. В Kvartik это ещё не
  перепроверялось, и если здесь вышло иначе, править надо запись, а не
  подгонять код под старую запись.
- **(по исходникам, крейт и версия)** — прочитано в исходниках из реестра.
  После обновления крейта сверить заново (rule 2).
- **(по браузеру, источник и дата)** — поведение браузеров: спецификация,
  блог движка, баг-трекер. Движки меняют его без нас.
- **(по закону, акт и дата)** — налоговое правило: номер закона (ՀՕ-…-Ն),
  статья, ссылка на arlis.am или src.am и дата сверки. Правило без такой
  пометки — догадка, и в код оно не идёт (rule K1).
- **Без пометки** — общее знание, которое от версий и законов не зависит.

Проверенное вживую в самом Kvartik записывается с датой и версиями:
«проверено вживую (Safari, iPhone, приложение на экране „Домой“,
2026-10-20)». Без даты через полгода не понять, устарела запись или нет.
