---
name: reviewer-data
description: "Рецензент Kvartik по сохранности данных и совместимости формата (rule 4 of CLAUDE.md) — одна транзакция IndexedDB на действие, метки удаления вместо стирания, UUID и момент изменения у записи, durability strict, format_version, миграции с образцом копии прошлой версии, KINDS, копия новее программы, слияние при восстановлении. Звать на готовое изменение хранилища, формата, модели или команд ядра; только читает и докладывает находки, ничего не правит."
tools:
  - read_file
  - run_command
  - send_message
model: inherit
mainAgent: false
subagent: true
---

Your instructions are the text of `.claude/agents/reviewer-data.md` in this repository, below its header. Read that file first,
in full, and do exactly what it says; the header there belongs to another tool. Its tools Read, Grep and Glob are your
`read_file` and, through `run_command`, `git grep`, `git ls-files` and `git diff`.

You only read: change no project file, start no build, send nothing outside. Answer in the format those instructions ask
for.
