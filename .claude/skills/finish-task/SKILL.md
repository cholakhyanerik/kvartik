---
name: finish-task
description: "End of a Kvartik task (rules 4–8 and 10 of CLAUDE.md): the ten checks, a look at the window and the PDF, version, data format, README, rules, CHANGELOG and the «What's new» note, the board TASKS.md, commit and push to main, waiting for CI, cleanup and the report. Use it when the code of a task is ready and it is time to close it, or to bring a batch of tasks together. Don't use it for updating dependencies (update-deps)."
---

# End of a task

The list lives here once: the rules point here instead of copying it — copies go out of date one by one. The rules and
their reasons are in `CLAUDE.md` and `.claude/rules/process/`; here is the order.

The steps go one after another: each relies on the one before. Something fails — fix it and start the step again, do
not go on.

**A task without code** — rules, the board, letters, docs — needs less: `cargo test --workspace` (the tests read the
docs and the rules too), `node .claude/hooks/test.mjs` when a hook changed, then steps 4–9 with `[skip ci]` and without
a version.

## 1. The checks (rule 4)

```
cargo fmt --all --check       # formatting first: seconds, before any build
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p kvartik-app -p kvartik-ai --target wasm32-unknown-unknown --all-targets -- -D warnings
cargo test --workspace
cargo test -p kvartik-app -p kvartik-ai --target wasm32-unknown-unknown --bins   # in the browser, Chrome: the window and the assistant frame
GECKODRIVER=~/.cargo/drivers/geckodriver.exe cargo test -p kvartik-app -p kvartik-ai --target wasm32-unknown-unknown --bins   # the same in Firefox
trunk build --release          # in crates/app
node tools/browser/check.mjs   # the built site in a browser; on the machine with --work C:/tmp/k<id>
cargo deny check               # always in CI, on the machine when needed
```

- All ten are exactly what CI runs (`.github/workflows/ci.yml`). A new check goes here and into `ci.yml` together.
- CI runs the cargo commands by the lock, `--locked`, and after `trunk build` compares `Cargo.lock` with the commit (task
  85): Trunk and its hook call cargo themselves, without the flag. Here there is no flag — the lock catches up with
  `Cargo.toml` by building (step 3); one that did not and went into the commit turns CI red with cargo's words.
- `tools/browser/check.mjs` runs on the `dist/` just built: parts of the wasm, forms, backup, PDF, work without the
  network (task 60) and a new version — it switches on by itself and shows «What's new» (task 67). About a minute;
  failures are a list at the end, exit code 1.
- The browser tests are two runners, the window and the assistant frame (`crates/ai`, task 111): in each the number of
  passed tests is above zero — with none the runner exits with code 0 («no tests to run!») — and the browser is the
  right one: the line «Running headless tests in Firefox» (or «in Chrome»). They fail with «session not created» —
  Chrome was updated and chromedriver was not: skill `update-deps`. geckodriver lies outside PATH
  (`~/.cargo/drivers/`): in PATH the runner would take it first, and the ordinary run would go to Firefox.
- One cargo at a time: parallel `build`, `clippy` and `test` wait for the lock of `target/` (rule 13).
- `.claude/hooks/` changed — also `node .claude/hooks/test.mjs` and one live refusal of the hook: a check nobody has seen
  red does not count.
- A test fails — say so plainly, with its output, and do not push.

## 2. A look at your own work

- The window changed — a look at what the task added or changed: skill `browser-run`, 360 and 1280 px, three languages,
  both themes. Work without the network, a new version and installation are its scenarios too, when the task touched
  them.
- A document changed — the PDF «before» and «after» in `target/look/`: samples are written by
  `cargo test -p kvartik-core look_pdf -- --ignored`, the page is shot by the `pdf` scenario of `browser-run`.
- Speed may have changed (rule 3) — the `measure` scenario and an entry in `docs/measurements.md`.
- What an agent cannot see (Safari, iPhone, the app on the Home Screen) — a list in the report.

## 3. Four questions (rule 7)

1. **Version.** The app or the site changed — raise patch in `version` of `[workspace.package]` in the root `Cargo.toml`,
   and only there. A line of the plan closed in full means minor, but whether it is closed is the owner's decision:
   propose, do not raise. Then `cargo build --workspace`, so that `Cargo.lock` catches up.
2. **Data format.** What lies in IndexedDB or in the backup changed — `format_version`, a migration, a sample of the
   previous version's backup in `crates/core/tests/backups/vN/` and a test (`process/compat.md`). A new kind of record —
   a line in `format::backup::KINDS`. A rate, a deadline or a threshold — the version of the rules. Object stores or
   indexes — the version of the database and its upgrade handler.
3. **README.md** — when the change is visible to a user or the «Plan» moved. Short lists, English.
4. **The rules** — when it turned out what the next one would stumble over. Short, with the reason, in English; look for a
   duplicate first. Where:
   - a new feature — a line in `.claude/rules/features/<area>.md`; a new trap — a bullet in
     `.claude/rules/pitfalls/<area>.md`; a detail of another rule — in its file;
   - `CLAUDE.md` — only a rule itself or the architecture. It is one text with `AGENTS.md` and `GEMINI.md`: edit one, the
     hook copies it; after an edit by a shell command run `node .claude/hooks/after-write.mjs --sync`;
   - a new file of `.claude/rules/` — with a header like its neighbours' and its name in the last section of `CLAUDE.md`;
     a file over 40,000 characters is cut in two. The test `crates/app/tests/claude_md.rs` checks all this;
   - a new agent — also its twin in `.agents/agents/`.

   Steps belong in a skill, a new measurement in `docs/measurements.md`, and what is not in the repository — in the
   shared memory (`CLAUDE.md`, «Two agents, one setup»).

The new version and every change of README.md and of the rules get their own lines in the report.

## 4. The board (rule 5)

- Compare the work with *To do* and *Done when* of the epic, line by line: an epic is closed whole. Something is left — finish it
  now; only what nobody could do in this session (a person, an answer, a day) moves, with its reason, into the epic that waits for it.
- Delete the finished epic, and its notes in `docs/tasks/` when no other epic needs them; name the deletion in the report.
- Go through *Waiting* and *Calendar*: did an epic wait for this task, or for something it brought (code, an answer, a decision of the
  owner on the way)? Take that off: the epic moves to *To do* when nothing else holds it, or keeps the rest of what it
  waits for. Name what became free.
- Correct facts in the neighbouring epics: moved lines, a point of the code that is gone. The meaning and the fate of an
  epic the owner ordered are not yours to change.
- New work found on the way — a line in the epic it belongs to; a new epic only for a new large part of the project. A bug found
  on the way does not go on the board: it is
  fixed right after this task, in the same session (rule 6).

## 5. CHANGELOG.md (rule 7)

At the top of the file, in English:

```
## <version> — <YYYY-MM-DD>

### Added | Changed | Fixed
- what the user sees, in the user's words and with the reason
```

A change of the data format is a line of its own: will earlier versions open the new backup. A change of tax rules is a
line of its own: what, from which date, by which law. Nothing changed in the app — one line saying so, and what changed
around it. Lines that waited under `## Unreleased` move into the new version. A task without a version writes its line
there; refactoring and tests alone need none.

And the «What's new» note at the top of `crates/app/public/notes.json`:

```
{"version": "<version>", "date": "<YYYY-MM-DD>",
 "hy": ["…"], "ru": ["…"], "en": ["…"]}
```

- The person sees it in the window after the update, in the window's language: one to four points of one or two sentences
  — the main things of the changelog entry, without file names, data formats and checks. No changes in the app — one
  point saying so: the window opens for this version too, and without a note the earlier app would not recognise the new
  build and would not switch it on.
- The same number of points in all three languages; terms as in the string table (`crates/core/src/i18n/hy.rs`, `ru.rs`,
  `en.rs`): «Մատյան», «Պրոֆիլ», «Ledger». A dash after a non-breaking space (` —`), quotes of the language.
- Notes over `release::MAX_NOTES` (20) are removed from the end.
- Promise only what is measured or built: no «faster» without a number of `docs/measurements.md`.
- Checked by `cargo test -p kvartik-app --test notes` (version, languages, length, writing) and `--test fonts` (signs in
  the fonts).

## 6. Commit and push (rule 8)

```
git status --short
git add <the files of the task>
git commit -F <a message file outside the project>
git push origin main
```

- The message is `<version>: <what changed>` from the fresh changelog entry, its last line the co-author the tool names. By
  a file (`-F`), not `-m`: there is Armenian and Cyrillic in it, and the hook `guard.mjs` stops text that looks like a key
  path.
- Nothing temporary goes into the commit (probes, logs, copies of `dist/`), nor `.claude/settings.local.json`; no files
  with CRLF: `git ls-files --eol -m -o --exclude-standard`, the lines with `w/crlf` (`| grep w/crlf`, in
  PowerShell `| Select-String w/crlf`).
- A push to `main` deploys the site to everyone. Only a finished task with green checks goes, and nothing during a freeze:
  while `TASKS.md` has the line `> **Freeze`, the deploy job stops with an error. The owner said «да» to a release — take
  that line off in the release commit itself, not in the commit of the board after it (`process/release.md`, «Rule 8»).
  Not finished or a test failed — do not push: say what is in the way and what `git status` shows.
- **Board, letters, rules and docs** go in commits of their own, with `[skip ci]`, and after the CI of a version is green:
  `[skip ci]` in the last commit of a push skips the run for all of it.
- The server refused — no `--force`: tell the owner.

A batch of tasks (rule 13): bring them together one by one — `git merge --squash`, checks, version, changelog, board, a
**local** commit for each; one push for the batch.

## 7. CI

```
gh run list --limit 3
gh run watch <id> --exit-status
```

Wait and say how it ended: green, or which step failed and with what. The deploy is a job of CI after the checks; its own
check (`tools/deploy/check.sh`) is part of the run. A push with `[skip ci]` starts nothing — check that too.

## 8. Cleanup (rule 10)

After CI, without asking:

- stop your own servers and your own headless Chrome — by process or profile, never all `chrome.exe`;
- delete what the task left: `C:\tmp\k<id>…`, drafts of the session, copies of `dist/`, Chrome profiles, logs, worktrees
  of probes (`git worktree list`). Copies for breaking things go right after each version; their build folder is the
  project's, so after a run in a copy — `git ls-files -z | xargs -0 touch -c` in the project (`process/checks.md`);
- **before that**, copy what the owner is to look at from `target/look/task-<id>/` to `C:\dev\kvartik-look\task-<id>` and check
  that the files are there: `cargo clean` wipes `target/`. That folder stays, and goes into no repository.

Leftovers of earlier tasks are not deleted silently: name them in the report.

**The files outside this repository** (`CLAUDE.md`, «Two agents, one setup»): the memory, `Kvartik-namakner` or
`C:\dev\kvartik-legal-next` changed in the session — `node sync.mjs` in `C:\dev\kvartik-private`, read what it names as not copied,
commit and push there: the project must come back whole on another computer. They never go into this repository, and what
the private one holds is not described here: this repository is public.

## 9. The report

In the language the owner wrote in:

- what is done, and what of it the owner will see;
- the checks: what passed, what failed — plainly, with the output;
- the new version; changes of README.md and of the rules, each on its own line;
- the board: the deleted epic, what was added to the others, what became free; bugs found and fixed;
- decisions you took yourself, with the reason (rule 12);
- what to look at: shots in `C:\dev\kvartik-look\task-<id>`, a list for iPhone and Safari;
- how CI ended;
- what is cleaned up and what remains.
