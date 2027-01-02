# Kvartik: rules for coding agents

`CLAUDE.md` (Claude Code), `AGENTS.md` and `GEMINI.md` (Gemini in Antigravity) are **one text**, byte for byte: edit any
of them, and a hook copies it to the other two. It loads into every session, so it holds only the owner's rules, the
architecture and pointers (rule 17). Details are in `.claude/rules/`: **before changing files, read the rule files that
cover them** (the last section).

## The project

**Kvartik** is a web app for sole proprietors in Armenia (ԱՁ, ИП) on turnover tax or micro-entrepreneurship: invoices and
acts as PDF, an income and expense ledger, the tax of a quarter, deadlines, numbers and a file for the tax return.
Site: <https://kvartik.com>, app: <https://kvartik.com/app/>.

- **Local-first:** a person's data live only on their device (IndexedDB) and in a backup file under their password.
- **Server:** one Cloudflare Pages function. It serves the wasm and takes key orders; it never sees the app's data.
- **Stack:** Rust 2024 → WebAssembly, Leptos 0.8 (CSR), Trunk 0.22; Node scripts for hooks, deploy and browser checks.
- **The repository is public, and a push to `main` deploys the site to every user** (rules 8 and 9).
- **Status:** 0.0.x on the way to 1.0. The plan is in [README.md](README.md), the work in [TASKS.md](TASKS.md).

## Architecture

```
crates/core/    kvartik-core: everything that can be checked without a browser
  model/ tax/ doc/ format/    papers and money · tax and deadlines (rates in rules/am.json) · PDF · backup, merging, export
  i18n/ license.rs ai.rs release.rs theme.rs    strings hy/ru/en · keys · AI providers · version notes · own colours
crates/app/     kvartik-app: the window (Leptos): store/ IndexedDB · platform/ browser APIs · ui/ screens
  style/tokens.css    the only place for colours, spacing, fonts and motion
  public/root/        root of the site: _worker.js (the server function), _headers (CSP), sw.js · site/ landing scripts
crates/ai/      kvartik-ai: the AI assistant, a frame on its own origin ai.kvartik.com
crates/calc/    kvartik-calc: the landing calculator, a small wasm over the same tax code
crates/sw/      kvartik-sw: the build step: lays out the site, writes the landing, splits the wasm, writes sw.js
crates/keygen/  kvartik-keygen: issues licence keys on the owner's machine; never part of the site
tools/          deploy/ (wrangler, orders, rates) · browser/ (checks of the built site, shots, reels) · fonts, icons
docs/           tasks/ research/ letters/ legal/ design/ channels/ measurements.md
```

What must not be broken (each layer in full: `layers-*.md`):

- **The core knows no browser, storage, window or clock.** Today and `Lang` come as parameters; the language of the window
  and of a document differ. `tax` keeps no rate or deadline in code and takes the rules of the date the sum belongs to.
- **`store` and `platform` hold no business rules. `ui`** counts no tax or money itself, writes only through `store` and has
  no literal text. The landing takes every number and word from the core.
- **One action is one core command and one IndexedDB transaction.** Records are never erased but marked deleted; each has
  a UUID and the moment of its change: merging devices and backups relies on them.
- **Money is `i64` in minor units, a rate is an integer of fixed precision, `f64` is forbidden.** Dates are calendar days
  without a time zone. Income belongs to the quarter of the service date, not of the payment.
- **Origins are forever** (`kvartik.com`, `/app/`, `ai.kvartik.com`): the data are tied to them.
- **The app talks only to its own site.** A new outside address is the owner's decision.

## Commands

```
cargo fmt --all --check                     # first: takes seconds
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                      # core, site, docs and these rules; no browser needed
trunk serve                                 # in crates/app → http://127.0.0.1:8080/app/
trunk build --release                       # in crates/app → dist/, then: node tools/browser/check.mjs
node .claude/hooks/test.mjs                 # the hooks, in the formats of both agents
node .claude/hooks/after-write.mjs --sync   # make the three rule files equal to the newest one
```

All ten checks in order: skill `finish-task`. Never edit sources with text commands of PowerShell 5.1 (`Set-Content`,
`>`): they break Armenian and Cyrillic, and the hook refuses them.

## The owner's rules

1. **Rust in the project = Rust in the system.** `rust-version` in the root `Cargo.toml` is the major.minor of the
   installed `rustc`. They differ — raise it and adapt the code; do not silence warnings with `allow`.
   *Why:* the project is checked by the compiler that builds it. → `process/deps.md`, skill `update-deps`
2. **Dependencies first.** Work starts with `cargo outdated --workspace` and `trunk --version` (skill `start-task`); there are
   updates — update and adapt the code, do not roll back. During a release freeze the update goes into the first epic after it.
   *Why:* small updates are cheap; late ones break things and leave holes open.
3. **Optimised code, always**: no needless work, bytes or waiting. Goals of a release build on a mid-range phone: first visit
   3 s, repeat visit 1 s, response in the same frame, PDF 1 s, idle — zero work. Anything new in the main wasm comes with
   a measurement. Speed never outweighs rules 4 and 9 or the correctness of tax.
   *Why:* every user downloads the wasm and pays for it in seconds. → `speed.md`, `docs/measurements.md`
4. **New code never breaks what works.** Released features are promises (`features/`). Data: `format_version`, new fields
   with `#[serde(default)]`, renaming only by a migration with a sample of the old backup; a backup newer than the app is
   refused; `match` on domain enums without `_`. A fix comes with a test that was seen red. All ten checks are green.
   *Why:* the data exist only on the person's device, and nobody can restore a lost record. → `process/compat.md`, `process/checks.md`
5. **[TASKS.md](TASKS.md) is the board of epics**, like Jira or Trello; there is none — create it. One epic is one large finished part
   of the project with everything that belongs to it: the goal, what to do, what counts as done. It is not many small cards, and it
   fits one session. **A session takes one epic and does it whole**, from start to end, never half. A new project starts with the epics
   that lead to 1.0. Every session: update and improve the epics, delete what is done. Long notes: `docs/tasks/`. In the other rules «task»
   means an epic. *Why:* any session, of either agent, starts from a clear goal and leaves a finished part behind. → `process/registry.md`
6. **A bug found is fixed in the same session**, never filed on the board; new ideas and improvements go to the board. Only a bug
   that cannot be fixed without the owner's decision is written there, as `bug`.
   *Why:* the fix is cheapest while the code is in hand; filed bugs reach people.
7. **After every task: CHANGELOG.md, version, README.md, and these rules or the matching file of `.claude/rules/` — always in
   English.** A change of the app or the site raises the patch version and gets a note in `notes.json` in three languages;
   docs and tooling go under `## Unreleased`, since a version is a deploy with a «What's new» window for everyone.
   *Why:* code, version and docs drift apart silently. → `process/release.md`
8. **Commit and push after every task, without asking** (git and the `gh` CLI), never with `--force`. A push to `main` is
   a release: only finished work with green checks, then wait for CI. Docs, rules, board and letters go in their own commits
   with `[skip ci]`. A freeze is written at the top of TASKS.md: until it is lifted, nothing that deploys is pushed.
   *Why:* work that stays on one machine gets lost. → skill `finish-task`
9. **Security is a top priority**, equal to rule 4.
   - «Nothing leaves the device» is held by the CSP, not by good will. No telemetry.
   - Foreign input (backup, CSV, XLSX, codes, letters) is untrusted: size before reading, no panics, only text into the DOM.
   - No secret, real tax number (ՀՎՀՀ) or other people's data in the repository, its history, logs or requests outside.
   - **An agent never reads, creates or uses the private licence key**; the hook refuses it.
   - Deploys only from CI, actions pinned by SHA, a dependency only with a reason.
   *Why:* one leak or one replaced file reaches every user at once. → `security.md`, `security-server.md`
10. **Clean up after the push**: temporary files, `C:\tmp\k<id>`, worktrees, own servers and browsers. Shots for the
    owner are first copied from `target/look/` to `C:\dev\kvartik-look\task-<id>`, next to the repository, and stay there; somebody else's
    leftovers are named in the report, not deleted. *Why:* they grow by gigabytes, and `cargo clean` wipes `target`.
11. **Save GitHub Actions minutes**: the owner runs Actions in many repositories. Check on the machine first, one push per
    task, `[skip ci]` where nothing deploys, `timeout-minutes` on every job, one OS. This public repository has free runners;
    private ones share 2,000 minutes a month. *Why:* when they run out, deploys stop. → `process/release.md`
12. **Autonomy.** Always rely on yourself. Do not ask anyone and do not wait for an answer. Do not hand tasks to the user (do
    not ask them to do something by hand): do everything that needs doing yourself. If something is unclear, choose the most
    reasonable option, write down briefly what you decided and why, and go on.
    *Why:* a question stops the work until it is answered; a written decision is read in the report and undone if it was wrong.
    *Kept for the owner* — propose, record, go on with the rest: reading tax law, legal texts, prices, new outside addresses,
    closing a line of the plan, actions outside the working copy except commit and push. → `process/agents.md`
13. **Use the project's subagents, skills and hooks, and add new ones when a job repeats.** Subagents run on the model and
    effort of the session: `model: inherit`, no `effort`. Look and check in parallel, write one at a time.
    *Why:* they carry the project's checklists, and `target/`, the port and common files exist once. → `process/agents.md`
14. **Three languages by default: Armenian, Russian, English** (`hy`, `ru`, `en`). Everything a person sees is a `Key::…` of the
    core's string table, in all three in the same task. Terms are those of the Tax Code and ՊԵԿ, not invented.
    Comments in the code are in Russian. *Why:* a wrong term in an invoice is a question from the bank or the tax office. → `common.md`
15. **Always follow the project's design** — «Kvartik Night», `tokens.css`, ready components — and make UI and UX better where the
    task touches them. Look at the result at 360 and 1280 px, in three languages and both themes (skill `browser-run`).
    *Why:* a style of its own on one screen looks like a mistake. → `design.md`, `docs/design/`
16. **Web means Cloudflare**: the owner buys servers and domains there. Kvartik uses Pages with a function, D1, Email Sending,
    DNS and the Registrar for kvartik.com; a new server part goes there too. *Why:* one place for hosting, data and domains.
    → `features/hosting.md`, `features/orders.md`, `pitfalls/cloudflare.md`
17. **This file stays short: about 200 lines, 400 at most, and under 24,000 bytes** (Antigravity cuts off the rest).
    - Here: only these rules with the same numbers, the architecture and pointers. No `@import`: it loads at once and saves nothing.
    - Details, new features and traps: `.claude/rules/*.md`, up to 40,000 characters, with a header both agents read — `paths:` for
      Claude Code, `trigger: model_decision` and a `description` naming the files for Antigravity. History: CHANGELOG.md and git.
    - README.md is short lists too. The test `crates/app/tests/claude_md.rs` checks all of this.
    *Why:* a long file eats the context, and its rules are followed worse. → `about.md`
18. **Microsoft Store:** the owner has an account there with a published app. Kvartik would go as a package of the same web app,
    on the same origin and data; whether to do it is the owner's decision (KV-183). *Why:* one more place to be found, at no new code.
19. **Best practices of the language, always**: idiomatic Rust 2024, types that make a wrong state impossible, `Result` instead of
    a panic, no `unwrap` on foreign input, borrowing instead of copying, `rustfmt`, clippy without warnings, a comment that says
    why, no dependency where the standard library is enough. *Why:* code that follows the language is read and checked by anyone.

## Kvartik's own rules

- **K1. Success may mean nothing happened.** A library, a browser or a service returns `Ok` and does nothing: no error at build
  time, in tests or in the `Result` — data vanish, a date moves, the tax is wrong. Check the effect. «No value» is a state of its
  own, not zero. A new trap goes to `pitfalls/` with its source and date.
- **K2. A tax rule is data with a source**: `crates/core/rules/am.json` — law ՀՕ-…-Ն, article, link to arlis.am or src.am, day of
  checking, dates in force. A review, a blog or an AI answer is a hint where to look, not a source.
- **K3. Posts about Kvartik** go in one order: why to watch, the use, the problem, the facts we must give, hashtags. → `process/posts.md`

«Правило N» in Russian in older comments and docs is the earlier numbering: 1→3, 2→4, 3→1 and 2, 4→15, 5→7, 6→K1 and K2, 7→5 and
6, 8→13, 9→12, 10→7, 11→8, 10 and 11, 12→13, 13→9, 14→15, 15→K3. New references are written `rule N`.

## Two agents, one setup

The owner switches between Claude Code and Gemini, and work must go on from the same place. Everything exists once, in `.claude/`;
`.agents/` only points there. What one agent improves, the other one gets.

- **Skills** `.claude/skills/`: `start-task`, `finish-task`, `browser-run`, `update-deps`, `law-check`.
- **Subagents** `.claude/agents/`: `reviewer-data`, `reviewer-tax`, `reviewer-security`, `reviewer-rust`, `reviewer-ui`, `refuter`,
  `law-researcher`. A new one also gets a short twin in `.agents/agents/`.
- **Hooks** `.claude/hooks/`: `guard.mjs`, `after-write.mjs`, `session.mjs`; switched on in `.claude/settings.json` and `.agents/hooks.json`.
- **Never put rules or skills into `.agents/`**: the other agent would not see them (the hook refuses).
- **Memory is one for both**: `~/.claude/projects/c--dev-kvartik/memory/`, outside the repository because it is private. Start with its
  index `MEMORY.md` — open it when it is not in your context yet — and the notes that fit the task. Learned something that outlives the
  session and is not in the repository — a note there: one fact per file, header `name`, `description`, `metadata: type` (user, feedback,
  project, reference), and a line in `MEMORY.md`. Update a note instead of adding a second one; never copy notes into the repository.
  Control codes of requests and contacts of people (names, phones, mail, Telegram) never go into a note: their place is the owner's
  folder `Kvartik-namakner`, and the note names the file there.
- **What lies outside this repository** — the memory, `Kvartik-namakner`, `C:\dev\kvartik-legal-next` — is never copied into it: it is
  public. Their copy is the private repository `kvartik-private` (`C:\dev\kvartik-private`). Something of them changed in the session —
  at its end `node sync.mjs` there, commit and push. What is in it is written there and never here.
- **A clean computer** (a rule of all the owner's projects): the project comes up by its instructions alone, with nothing to guess — README.md,
  «Clean computer», and the README of `kvartik-private`. A new program, version or step: both are corrected in the same session, and when
  commands change, the owner's list `POSLE-FORMATIROVANIYA.txt` too. The copy of Kvartik is GitHub only, `kvartik` and `kvartik-private`;
  OneDrive is not a copy. Data of other people (names, phones) are never kept in the project folder.

## Where the details are: `.claude/rules/`

- `about.md` where the rules come from, how both agents load them · `architecture.md`, `layers-core.md`, `layers-app.md`, `layers-site.md`
- `common.md` texts, terms, dependencies, letters · `design.md` · `speed.md` · `security.md`, `security-server.md`
- `process/`: `agents.md`, `checks.md`, `compat.md`, `deps.md`, `posts.md`, `registry.md`, `release.md`
- `features/`, what is released — the app: `documents.md`, `ledger.md`, `license.md`, `pwa.md`, `ui.md`, `ai.md`; data: `storage.md`,
  `devices.md`, `devices-flow.md`; tax: `tax.md`, `tax-micro.md`, `tax-deadlines.md`, `llc-payroll.md`; the site: `site.md`, `site-buy.md`,
  `site-guides.md`, `site-search.md`; the server: `hosting.md`, `orders.md`, `deploy.md` (what the seller does by hand)
- `pitfalls/`: `browser-api.md`, `cloudflare.md`, `core.md`, `css.md`, `indexeddb.md`, `pwa.md`, `wasm.md`
