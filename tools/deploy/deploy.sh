#!/usr/bin/env bash
# Выкладка собранного сайта на Cloudflare Pages одной веткой (задачи 15
# и 50). Печатает адрес этой выкладки — по нему её проверяет check.sh.
# Зовёт её CI (`.github/workflows/ci.yml`), а в окружении ждёт
# CLOUDFLARE_API_TOKEN, CLOUDFLARE_ACCOUNT_ID и PAGES_PROJECT (и PAGES_PLAIN=1
# у проекта без настроек — рамки ИИ-помощника `kvartik-ai`, задача 111):
#
#   tools/deploy/deploy.sh <ветка> <папка сборки> <коммит>
#
# Ветка `main` — сайт всем, любая другая — предпросмотр на своём адресе.
# wrangler — из замка рядом (`npm ci --ignore-scripts` в этой папке).
# Без вопросов: stdin в CI не терминал (по исходникам wrangler
# 4.146–4.149). Ветку и коммит — явно: в pull request git стоит на
# сливающем коммите без ветки. Адрес wrangler пишет в файл (ND-JSON,
# запись `pages-deploy-detailed`), а свой вывод — в stderr: в stdout
# остаётся только адрес. Отчёты wrangler о себе выключены.
set -euo pipefail

if [ $# -ne 3 ]; then
  echo "использование: $0 <ветка> <папка сборки> <коммит>" >&2
  exit 2
fi
branch="$1"
dist="$(cd "$2" && pwd)"
commit="$3"
here="$(cd "$(dirname "$0")" && pwd)"
# Ветка `main` — сайт всем, и строки «это адрес проверки: оплата не настоящая»
# в нём не может быть ни при каких условиях (решение человека 2026-12-24):
# папка с нею сюда не проходит, откуда бы ни пришла — из CI, из выкладки курсов
# по расписанию или руками (шапка `check-address.mjs`). До wrangler: после него
# сайт уже у людей. Ждём слов, а не кода 0: проверка, которая не запустилась,
# тоже вышла бы с кодом 0.
if [ "$branch" = main ]; then
  said="$(node "$here/check-address.mjs" none "$dist" || true)"
  [ "$said" = "строки адреса проверки нет" ] || { echo "сайт всем не выложен: строка адреса проверки" >&2; exit 1; }
fi
out="$(mktemp)"
run=""
trap 'rm -f "$out"; [ -z "$run" ] || rm -rf "$run"' EXIT

# Настройки проекта — дата рантайма функции сайта (задача 106) — из файла рядом,
# `wrangler.toml`. `pages deploy` берёт его только из папки запуска и выше
# по дереву, а `--config` не принимает вовсе («Pages does not support custom
# paths», по исходникам wrangler 4.149.0; выкладка 0.0.152 в CI, 2026-11-18).
# Не нашёл файла — шлёт выкладку без привязок, и молча (Правило 6). Поэтому
# wrangler идёт из этой папки, а папка сборки — полным путём. У рамки
# ИИ-помощника (`PAGES_PLAIN=1`) ни функции, ни баз нет, и настройки сайта
# программы ей чужие: её wrangler идёт из пустой папки вне рабочей копии —
# там и выше по дереву `wrangler.toml` нет.
wrangler="$here/node_modules/.bin/wrangler"
if [ "${PAGES_PLAIN:-}" = 1 ]; then
  run="$(mktemp -d)"
  cd "$run"
else
  cd "$here"
fi
WRANGLER_OUTPUT_FILE_PATH="$out" WRANGLER_SEND_METRICS=false WRANGLER_SEND_ERROR_REPORTS=false \
  "$wrangler" pages deploy "$dist" \
  --project-name="$PAGES_PROJECT" --branch="$branch" \
  --commit-hash="$commit" --commit-dirty=true >&2
url="$(jq -r 'select(.type == "pages-deploy-detailed") | .url' "$out")"
if [ -z "$url" ] || [ "$url" = null ]; then
  echo "wrangler не назвал адрес выкладки" >&2
  exit 1
fi
echo "$url"
