---
paths:
  - "TASKS.md"
  - "docs/tasks/**"
  - ".claude/skills/finish-task/**"
  - ".claude/skills/start-task/**"
trigger: model_decision
description: "How the board TASKS.md is kept: epics and their format, order, waiting, the calendar, bugs, deleting done epics, notes in docs/tasks. Read before changing TASKS.md or docs/tasks."
---

# Доска эпиков

> Details of rules 5 and 6. The board is TASKS.md, in English; the long notes of an epic are `docs/tasks/<id>.md`.

## The board

`TASKS.md` is kept like a Jira or Trello board of **epics**, in English (the owner's decision, 2026-12-29: before that it was
about 70 small cards, and a session closed a line of a list instead of a part of the project). It holds only what is still to be
done, with nothing finished on it. A project without the file gets one; a new project starts with the epics that lead to 1.0.

- **An epic is one large finished part of the project** — «release 0.0.311 with the policy», «open companies to people» — with
  everything that belongs to it. Its size: one session does it whole. Two parts that are finished apart are two epics; a thing
  that has no result of its own is a line of an epic, not an epic.
- **Columns:** *Calendar* (days that open an epic) → *In progress* (one epic) → *To do* (can start now, most important first) →
  *Waiting* (grouped by what it waits for: a person, an answer with its date, an event) → *Ideas*. An epic that waits stands below
  every one that can start: at the top it would only hide what can be done (the owner's decision, 2026-11-21).
- **The form of an epic:**
  - `### KV-<id> · <title>`, then one line `type · priority · who · plan line`. Types: `feature` `ux` `chore` `test` `docs`
    `security` `ops` (steps outside the code) `bug` (see below). Priority `P1`–`P3`. Who: `agent` or `owner`;
  - `**Goal.**` what will be true for people when it is done, and why;
  - `**Needs first**` what only somebody else or a day can bring: the owner's answer, account or signature, a letter, a date.
    Everything of the kind is gathered here **before** the session, so that the session does not stop halfway. Only an epic
    under *Waiting* has it;
  - `**To do**` the whole work as a checklist; `**Done when**` how anyone sees that it is finished; `**Only if it happens**` what
    is known and may never be needed.
- **The number is the name of the epic**, not its place in the queue: comments, the changelog and letters refer to it. «задача 90» in
  older text is KV-90, KV-90a — a piece of it. Numbers never change and gaps are not reused; one that moved into another epic is named
  in the head of the board. A new epic takes the next free number, written there too.
- **Long notes** (the history of decisions, letters, answers, traps) live in `docs/tasks/<id>-<name>.md`, and the epic links there.
  Notes written before 2026-12-26 are in Russian and stay so; new notes are in English.
- **A tax fact in an epic or a note** carries its source and date, as in the code (rule K2). Line numbers of code are given only
  for files that exist, and are corrected when they move.

The form is held by the test `the_board_is_in_order` (`crates/app/tests/claude_md.rs`): every epic has its goal, its work and its sign of
done, a number without a letter, *Needs first* exactly when it waits, and there are never more than 30.

## Every session

1. Read the board before starting; take **one** epic — the one the owner named, or the most important one that can be done whole now —
   and move it to *In progress*.
2. Do all of it, from start to end. What nobody could do in this session moves with its reason into the epic that waits for it.
3. Done and checked — delete the epic, and its notes file when no other epic needs it. History is in `CHANGELOG.md` and git. Name the
   deletion in the report.
4. Look through *Calendar* and *Waiting*: did an answer come, did a date pass, did this epic finish what another one waited for? Move
   such epics up in the same edit.
5. New work found on the way is a line in the epic it belongs to, or a new epic when it is a new large part. An improvement of what the
   epic touches anyway is done in it (rule 15).

What is worth a line is what outlives a week: no «should be tidied», no matters of taste, nothing that is cheaper to do now.

## A bug is not on the board (rule 6)

A defect found on the way is fixed in the same session, right after the current task, with its own test seen red,
version and changelog line: while the place is understood in full, the fix is cheapest, and on the board it would
wait for its turn. The one exception is a defect that cannot be fixed without the owner's decision (rule 12): it
goes to the board with the type `bug` or into *Needs first* of the epic it belongs to, and the report names it.

## What belongs to the owner

Facts in any epic are corrected freely: a moved line, a changed rate or date, a point of the code that is gone. The
meaning and the fate of an epic the owner ordered — whether to do it, its priority and its why — are the owner's: when
the estimate no longer fits, say so in the report.

The board and letters go into their own commit («Board and letters: …», `[skip ci]`), never into the commit of a
version: a version commit is the release. It is pushed after the CI of the version is green — `[skip ci]` in the last
commit of a push skips the run for the whole push.
