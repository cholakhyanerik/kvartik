---
paths:
  - "TASKS.md"
  - "docs/tasks/**"
  - ".claude/skills/finish-task/**"
  - ".claude/skills/start-task/**"
trigger: model_decision
description: "How the board TASKS.md is kept: card format, order, waiting, bugs, deleting done cards, notes in docs/tasks. Read before changing TASKS.md or docs/tasks."
---

# Доска задач

> Details of rules 5 and 6. The board is TASKS.md, in English; the long notes of a card are `docs/tasks/<id>.md`.

## The board

`TASKS.md` is kept like a Jira or Trello board, in English. It is opened to pick the next task, so it holds only
what is still to be done, in short cards, with nothing finished on it.

- **Columns:** *In progress* → *To do* (can start now, most important first) → *Waiting* (grouped by what it waits
  for: a person, an answer with its date, an event) → *Ideas*. A card that waits stands below every card that can
  start: at the top it would only hide the ones that can be done (the owner's decision, 2026-11-21).
- **A card** is `### KV-<id> · <title>`, then one line `type · priority · size · epic · waits for`, one line on why,
  and a checklist of acceptance points. Types: `feature` `ux` `chore` `test` `docs` `security` `ops` (a step outside
  the code) `bug` (see below). Priority `P1`–`P3`. Size `XS` ≤ 30 min, `S` ≤ half a day; anything bigger is cut into
  smaller cards before work starts.
- **The number is the name of the task**, not its place in the queue: comments, the changelog and letters refer to
  it. «задача 90» in older text is KV-90; its pieces are KV-90a, KV-90b… Numbers never change and gaps are not
  reused. A new task takes the next free number, written at the top of the board.
- **Long notes** (the history of decisions, letters, answers, traps) live in `docs/tasks/<id>-<name>.md`, and the
  card links there. Notes written before 2026-12-26 are in Russian and stay so; new notes are in English.
- **A tax fact in a card or a note** carries its source and date, as in the code (rule K2). Line numbers of code are
  given only for files that exist, and are corrected when they move.

## Every session

1. Read the board before starting; take the first card of *To do* or the one the owner named, and move it to
   *In progress*.
2. Done and checked — delete the card, and its notes file when no other card needs it. History is in `CHANGELOG.md`
   and git. Name the deletion in the report.
3. Look through *Waiting*: did an answer come, did a date pass, did this task finish what another one waited for?
   Move such cards up in the same edit.
4. New work found on the way — a new card, cut small. An improvement of what the task touches anyway is done in the
   task itself (rule 15).

What is worth a card is what outlives a week: no «should be tidied», no matters of taste, nothing that is cheaper to
do now.

## A bug is not a card (rule 6)

A defect found on the way is fixed in the same session, right after the current task, with its own test seen red,
version and changelog line: while the place is understood in full, the fix is cheapest, and on the board it would
wait for its turn. The one exception is a defect that cannot be fixed without the owner's decision (rule 12): it
goes to the board with the type `bug`, and the report names it.

## What belongs to the owner

Facts in any card are corrected freely: a moved line, a changed rate or date, a point of the code that is gone. The
meaning and the fate of a card the owner ordered — whether to do it, its priority and its why — are the owner's: when
the estimate no longer fits, say so in the report.

The board and letters go into their own commit («Board and letters: …», `[skip ci]`), never into the commit of a
version: a version commit is the release. It is pushed after the CI of the version is green — `[skip ci]` in the last
commit of a push skips the run for the whole push.
