---
name: start-task
description: "Start of a Kvartik task (rules 1, 2, 5 and 8 of CLAUDE.md): the freeze note, the state of the repository, the system's Rust against the project's, outdated dependencies, choosing and cutting the card in TASKS.md, reading the rules of the files it touches. Use it at the beginning of a session, when the owner names a task or says to go on. Don't use it for closing a task (finish-task) or for the update itself (update-deps)."
---

# Start of a task

The order matters: a freeze or somebody else's unfinished work changes what may be done at all.

## 1. Where things stand

```
git status --short --branch
git fetch origin
git log --oneline -5 origin/main
```

- **The freeze note** is at the top of `TASKS.md`. While it stands, nothing that deploys goes to `main` (rule 8); a task
  that changes the app or the site is written in a branch, or waits.
- **Changes in the working copy that are not yours** belong to another session or to the other agent. Look at them
  (`git diff`), do not mix them into your commit and do not throw them away; say so in the report.
- `origin/main` is ahead — `git merge --ff-only origin/main`. It cannot be fast-forwarded — stop and look why.

## 2. Rust and dependencies (rules 1 and 2)

```
rustc --version                 # major.minor must equal rust-version in Cargo.toml
cargo outdated --workspace      # about half a minute, needs the network
trunk --version
```

- Something is behind — skill `update-deps`: update, adapt the code, run the checks. An update of its own is a version
  of its own.
- **During a freeze**, or when the task changes no code, the update is not done now: it is a line of the first epic after
  the freeze, with the versions seen today.

## 3. The epic (rule 5)

- The owner named one — that one. Otherwise look at *Calendar* and *Waiting* first: a date may have passed or an answer come
  (letters of ՊԵԿ and the bank — the owner's mail, `.claude/rules/common.md`), and an epic whose *Needs first* is empty moves up. Then
  the most important epic for `agent` that can be done whole now.
- **One epic a session, from start to end.** Read all of it before the first edit: its *Done when* is what the session is measured
  by. It cannot be finished whole — something it needs is missing, or it is two parts of the project — then first put that into
  *Needs first* or cut it into two epics, each finished on its own, and take one that can be finished.
- Move it to *In progress*, and correct what is out of date in it: moved lines, passed dates.
- Read its notes in `docs/tasks/`, when the epic links there: decisions of the owner are in them, and they are not made
  a second time.

## 4. The rules of what it touches (rule 17)

List the files the task will change and read the files of `.claude/rules/` that cover them. Claude Code loads them by
itself when it opens a file; Antigravity shows only the descriptions — open them yourself. For a feature, its promises
are in `features/`; the traps of the place are in `pitfalls/`.

A wide or unclear task: look around in parallel with read-only agents (rule 13), then write one thing at a time.
