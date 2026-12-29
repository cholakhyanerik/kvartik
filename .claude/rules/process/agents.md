---
paths:
  - ".claude/agents/**"
  - ".claude/settings.json"
  - ".claude/hooks/**"
  - ".gitignore"
  - "crates/keygen/**"
  - ".claude/skills/finish-task/**"
  - ".agents/**"
trigger: model_decision
description: "Subagents, autonomy and what stays with the owner, several tasks at once, worktrees, hooks. Read before changing agents, hooks or settings, or splitting work between agents."
---

# Агенты, самостоятельность, несколько задач, hooks

> Details of rules 12 and 13. The Russian text is moved here word for word from the earlier CLAUDE.md: «этот файл» and
> «сюда» in it mean the rules as a whole. New text is written in English.

## Rule 13. Look and check in parallel, write one at a time

Work can be spread over several agents, and for looking things up that is several times faster. But a few resources
exist once, and there parallel work turns into a silent race with no build error.

**Where parallel agents win** (independent, read-only work):

- **Review of a finished change** through several lenses, with the agents of `.claude/agents/`: `reviewer-data`
  (rule 4: data and format), `reviewer-tax` (tax and money, rule K2), `reviewer-security` (rule 9), `reviewer-rust`
  (rules 3 and 19: speed and the language), `reviewer-ui` (rules 14 and 15: design, layout, three languages). Then all
  findings go to `refuter`, who is told to **refute** them and, when in doubt, to call a finding refuted: in Savio one
  of 13 findings survived that.
- **A tax rule** — `law-researcher`: the text of the law, the explanations of ՊԵԿ and practice by different agents,
  plus `refuter` told to find where the rule does not apply (an exception, the date it takes effect, a kind of
  activity). What follows from the law for the code is the owner's decision (rule 12).
- **Scouting before code**, when it is not known whether the thing can be done at all.
- **A sweep by a sign** — a search agent (`Explore` in Claude Code, `research` in Antigravity): every `f64` next to
  money, every `now()`, every write past `store`, every literal text in `ui/`, every `inner_html` and every outside
  address (rule 9).

**The model and the effort of every agent are those the owner chose for the session** (2026-10-16): `model: inherit`
and no `effort` field in `.claude/agents/`, `model: inherit` in `.agents/agents/`. A model of its own is dearer and not
the one the owner knows about. Built-in agents are called with the session's model too. The hooks of the main agent
apply to subagents as well.

**Where parallel work is not allowed, and why:**

- **`cargo` holds a lock on `target/`**: parallel `build`, `clippy` and `test` in one working copy only wait for each
  other.
- **`trunk serve` takes a port**, and a look at the window takes a browser and the foreground: there is one of each.
- **Files almost every task edits**: the string table `i18n/`, the rules file, format migrations, `tokens.css`. Two
  agents inside one such file make a conflict dearer than the gain.
- **Common files**: `version` in `Cargo.toml`, README.md, the rules, CHANGELOG.md, TASKS.md. Two writers give
  a conflict or a silently lost line.

Hence the order: **looking, searching and checking — in parallel; editing, running the checks and viewing — one after
another, by one executor.** The scale fits the task: a wide review is worth it for the tax calculation or the data
format, not for a typo in a label.

The weekly check of the laws is the skill `law-check`; it runs in one tool at a time, and what to do when Claude Code stops
for some days is written for the owner in `docs/gemini-backup.ru.md`.

A job that keeps coming back becomes a skill, a check that must not depend on memory becomes a hook or a test, a lens
that is asked for again becomes an agent — in `.claude/`, where both tools read it.

## Rule 12. Autonomy

**Every command a task needs is run without asking**: `cargo build`, `clippy`, `test`, `outdated`, `update`,
`upgrade`, `trunk build`, `trunk serve` for a look, a PDF, `git status`, `git diff`, reading and editing project files.
Permission for the **next step** of the same task is not asked either: rules 2, 4 and 7 already say what follows the
code. Something is unclear — take the most reasonable option, write down in short which one and why (in the epic, the
commit or the report), and go on: a question stops the work until it is answered, while a written decision is read in
the report and undone when the owner disagrees (the owner's decision, 2026-11-14).

What this does **not** cancel:

- **The report**: what is done, what broke, which decisions the agent took, what went to the board and into the rules,
  what to look at. A failed test is named plainly.
- **Decisions kept for the owner**: whether a line of the plan is closed (rule 7), the fate of an epic the owner ordered
  (rule 5), **the reading of tax law** and texts with legal weight (the disclaimer, licence terms, privacy policy),
  prices and tariffs, any new request to an outside address. They are proposed, not taken silently — and they do not
  stop the work: the agent does the rest, takes the option that does not make the decision, and puts the proposal with
  its reason into the report.
- **Actions outside the working copy**: hosting settings, the domain, licence keys — separate steps, asked for
  separately. The exception is the commit and `git push origin main` of a finished task (rule 8).
- **The private licence key is never touched by an agent**: not read, not created, not passed to a command. The owner
  issues keys with `kvartik-keygen` on their own machine. The hook `.claude/hooks/guard.mjs` holds this too: a call with a
  path `*.key`, `*.pem`, `keys/` or through the folder `kvartik-license` is not executed, and neither is
  `kvartik-keygen issue` without `--key` — it takes the key from that folder by itself, and a key it signs is a real
  licence.

The rule does not switch off consent dialogs and refusals of the tool the agent runs in: they are set elsewhere, and
a refusal is not worked around — what is not done goes into the report.

## Several tasks at once (rule 13)

1. **Scouting — for all tasks at once**, one read-only agent each. `cargo outdated` — once for the batch.
2. **Files decide what runs in parallel, not the meaning.** The core next to a screen almost always can; two edits of
   one screen, of the string table or of the rules file almost never. Two small tasks are cheaper one after another.
3. **Parallel editing — only in a copy of its own** (git worktree): its own branch, its own build folder
   (`--target-dir` in **every** cargo command, in the system's temporary folder, a short path — Windows stops at 260
   characters), its own `dist/` and `trunk serve` port. Cargo does not tell copies of one project apart by path, and in
   a common folder one copy silently gets the build of the other's code. A copy for breaking things and for checks,
   which builds only in turn with the project, does the opposite: a common folder and `touch` afterwards
   (`process/checks.md`, the owner's decision, 2026-11-25). The copy is taken from the current `HEAD`;
   `.claude/worktrees/` is in `.gitignore`, or `git add .` would add it as a nested repository. An agent in a copy
   edits code, writes tests, runs the checks and commits to its branch. It does **not** touch the common files
   (version, CHANGELOG.md, README.md, the rules, the board): the text for them goes into its report. It deploys and
   pushes nothing.
4. **Bringing together — one executor, one task at a time, in the order of the board**: `git merge --squash`,
   conflicts, checks, a look at what the task changed, version, changelog, board, a **local** commit. One task — one
   commit — one version. Then the copy, its branch and its build folder are removed.
5. **One push for the batch** (rule 8), and one wait for CI.

## Permissions and hooks

Permissions of Claude Code (build, tests, Trunk, local git, `gh run`, `git push origin main`, `node .claude/…`) are in
`.claude/settings.json`: exactly `git push origin main`, not `git push` in general — `--force` and other branches go
through the consent dialog. Settings of one machine are in `.claude/settings.local.json`, which is in `.gitignore`.
Antigravity takes its permissions from the owner's own settings, not from the project.

The hooks are the same scripts for both tools: Claude Code finds them through `.claude/settings.json`, Antigravity
through `.agents/hooks.json` (its input has `toolCall`, its shell is PowerShell 5.1; the word `agy` in the command
tells the script which answer to give).

| Script | When | What it does |
|---|---|---|
| `guard.mjs` | before a tool runs | refuses key paths and `kvartik-keygen issue` without `--key` (rules 9 and 12), text written through PowerShell 5.1 (rule 4), and new files in `.agents/rules` or `.agents/skills`, which the other agent would not see |
| `after-write.mjs` | after a file is written | turns CRLF into LF except for `-text` files; copies an edited CLAUDE.md, AGENTS.md or GEMINI.md to the other two (rule 17) |
| `session.mjs` | at the start of a session | says when the system's Rust is newer than the project's (rule 1) or the three rule files differ; gives Antigravity the shared memory |

- **A hook that crashed or hung is a refusal in Claude Code** (`onFailure: "block"`; checked live 2026-10-16, 2.1.296:
  a crashed script, a missing file and a timeout): a broken ban must not turn into a permission. **Antigravity does the
  opposite** — a failed hook lets the call through (its docs, 2026-12-26), so for it `guard.mjs` catches its own errors
  and answers with a refusal.
- **The live `guard.mjs` is replaced only as a whole file**: a draft in the task's temporary folder, `node --check` and
  a few calls, then one command that puts it in place and returns the old one when `test.mjs` fails. Edited halfway —
  a name changed, its use not yet — it locked every tool of the agent, and only the owner could return the file
  (2026-10-27, task 26).
- The price is 0.04–0.13 s per call, nearly all of it starting Node (measured 2026-10-16).
- `node .claude/hooks/test.mjs` checks both formats: every ban refuses what is banned and lets through what is
  allowed. After an update of either tool — this test and one live refusal.
