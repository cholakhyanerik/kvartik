#!/usr/bin/env bash
# Проверка выкладки (задача 15): отдаёт ли хостинг ровно эту сборку и так,
# как она задумана. Зовёт её CI сразу после выкладки (`.github/workflows/
# ci.yml`), а можно и руками — с адресом и собранной папкой:
#
#   tools/deploy/check.sh https://kvartik.com crates/app/dist
#
# Папка — та, что выложена: с живым сайтом сверяется артефакт `dist`
# прогона CI (`gh run download <прогон>`). Сборка на Windows байт в байт
# с ним не совпадает: в wasm записаны пути исходников (2026-10-15).
#
# Зачем: заголовки решает хостинг, а не сборка, и молча (CLAUDE.md,
# Правило 6). Без CSP «ничего не уходит с устройства» держится только на
# честности кода (Правило 13); `immutable` у файла без хэша в имени оставил
# бы людям старый файл; wasm без сжатия — первый заход за целью в 3 с
# (Правило 1). Ни сборка, ни тесты этого не видят — только запрос к живому
# сайту. Провалы копятся и выводятся все в конце (Правило 2).
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "использование: $0 <адрес сайта> <папка сборки>" >&2
  exit 2
fi
site="${1%/}"
dist="$2"
headers_file="$dist/_headers"
# Программа живёт в папке сайта, корень — лендингу (задача 65).
app=app
[ -f "$dist/$app/index.html" ] || { echo "в $dist нет $app/index.html" >&2; exit 2; }
[ -f "$headers_file" ] || { echo "в $dist нет _headers" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failures=()
fail() { failures+=("$1"); }

# Заголовок ответа без учёта регистра имени: последнее значение, без `\r`.
header() {
  grep -i "^$1:" "$2" | tail -n 1 | cut -d: -f2- | sed 's/^ *//' | tr -d '\r' || true
}

# Выкладка доходит до края сети не вся разом: на kvartik.com страница /app/
# была уже новой, а часть файлов, `/app` и `404.html` ещё отвечали
# прежней выкладкой — 404 и её телами; через пять минут всё было новым
# (2026-10-16). Поэтому ответ прежней выкладки повторяется, пока не выйдут
# три минуты от первой страницы этой сборки (`settle_until` ставится, когда
# она пришла), и провал — только устойчивый. `settling` ждёт три секунды
# и отвечает, есть ли ещё время.
settle_until=0
settling() {
  [ "$(date +%s)" -lt "$settle_until" ] || return 1
  sleep 3
}

# Ответ на GET: код, заголовки — в файл, тело — в файл. `Accept-Encoding`
# — как у браузера; тело не разжимается, чтобы видеть, сжал ли хостинг.
# Сразу после выкладки край Cloudflare бывает отвечает 5xx: у первой
# выкладки 16 файлов из 79 пришли с 522 («не дождался источника»), а через
# минуту все — с 200 и верными заголовками (2026-10-15). Поэтому 5xx
# и обрыв связи (000) повторяются до пяти раз, а 404 — пока выкладка
# доходит (выше): файл из сборки есть, и 404 на него — ответ прежней.
fetch() {
  local code attempt=1
  while :; do
    code="$(curl -sS -o "$work/body" -D "$work/head" -w '%{http_code}' \
      -H 'Accept-Encoding: br, gzip' "$site/$1" || true)"
    case "$code" in
      5?? | 000) [ "$attempt" -lt 5 ] || break; sleep 3 ;;
      404) settling || break ;;
      *) break ;;
    esac
    attempt=$((attempt + 1))
  done
  echo "$code"
}

# CSP — та строка, что в `_headers` у правила `/*`: проверяется, что
# хостинг отдаёт её целиком, а не своё.
csp="$(sed -n 's/^ *Content-Security-Policy: *//p' "$headers_file" | head -n 1 | tr -d '\r')"
[ -n "$csp" ] || { echo "в _headers нет Content-Security-Policy" >&2; exit 2; }

# Выкладка доходит до края сети не мгновенно: первый запрос ждёт страницу
# этой сборки до минуты. Страница — с `Accept` браузера: зона Cloudflare
# вписывает свой скрипт (счётчик Web Analytics) только в ответ на
# `text/html`, а на `*/*` curl'а отдаёт страницу нетронутой (проверено
# 2026-10-15 на kvartik.com).
page_hash="$(sha256sum "$dist/$app/index.html" | cut -d' ' -f1)"
for attempt in $(seq 1 12); do
  code="$(curl -sS --compressed -o "$work/page" -D "$work/page-head" -w '%{http_code}' \
    -H 'Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8' "$site/$app/" || true)"
  if [ "$code" = 200 ] && [ "$(sha256sum "$work/page" | cut -d' ' -f1)" = "$page_hash" ]; then
    break
  fi
  if [ "$attempt" = 12 ]; then
    echo "$site/$app/: $code, страница не этой сборки" >&2
    grep -o '<script[^>]*src="https\?://[^"]*"' "$work/page" | sed 's/^/  чужой скрипт: /' >&2 || true
    exit 1
  fi
  sleep 5
done
settle_until=$(($(date +%s) + 180))

# Страница — байт в байт та, что собрана: хостинг ничего в неё не вписал
# (счётчик Web Analytics, включённый в панели, вписал бы скрипт).
check_page() {
  local got
  got="$(header content-security-policy "$work/page-head")"
  [ "$got" = "$csp" ] || fail "/$app/: CSP «$got», а в _headers «$csp»"
  for expected in 'x-content-type-options: nosniff' 'referrer-policy: no-referrer' \
    'cross-origin-opener-policy: same-origin'; do
    got="$(header "${expected%%:*}" "$work/page-head")"
    [ "$got" = "${expected#*: }" ] || fail "/$app/: ${expected%%:*} «$got», а ждали «${expected#*: }»"
  done
  got="$(header cache-control "$work/page-head")"
  case "$got" in
    *immutable* | *max-age=[1-9]*) fail "/$app/: Cache-Control «$got» — страница без хэша в имени" ;;
  esac
}
check_page

# Корень и страницы языков — лендинг (задача 34, с 0.0.82), юридические
# тексты к каждой (задача 32, с 0.0.94), страница «Купить» (задача 35,
# с 0.0.96), страница «Отзывы и предложения» (задача 114, с 0.0.164),
# страница о налоге (задача 118, с 0.0.170; в списке — с 0.0.207), руководства
# сроков и медстраховки (задача 128, с 0.0.207)
# и прежние редакции текстов по своим адресам (задача 93,
# с 0.0.123; условия, п. 11) — какие собраны, а у условий одна есть
# точно: 200 и байт в байт та
# страница, что собрана, — с CSP и без долгого кэша. Зона вписывает свой
# скрипт в любой ответ `text/html` (выше), и на лендинге тоже. До 0.0.82
# корень вёл в программу переадресацией 302.
check_landing() {
  local path code got earlier
  earlier="$(cd "$dist" && find . \( -path './*terms/????-??-??/index.html' -o -path './*privacy/????-??-??/index.html' \) \
    | sed 's|^\./||; s|index\.html$||' | sort)"
  [ -n "$earlier" ] || fail "в сборке нет прежних редакций условий (terms/<день>/)"
  # shellcheck disable=SC2086 # адреса без пробелов: делить их по строкам и нужно
  for path in "" ru/ en/ buy/ ru/buy/ en/buy/ feedback/ ru/feedback/ en/feedback/ accountants/ ru/accountants/ en/accountants/ tax/ ru/tax/ en/tax/ deadlines/ ru/deadlines/ en/deadlines/ health-insurance/ ru/health-insurance/ en/health-insurance/ file-turnover/ ru/file-turnover/ en/file-turnover/ pay-turnover/ ru/pay-turnover/ en/pay-turnover/ settlement-document/ ru/settlement-document/ en/settlement-document/ terms/ ru/terms/ en/terms/ privacy/ ru/privacy/ en/privacy/ buy/order/ ru/buy/order/ en/buy/order/ $earlier; do
    while :; do
      code="$(curl -sS --compressed -o "$work/landing" -D "$work/landing-head" -w '%{http_code}' \
        -H 'Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8' "$site/$path" || true)"
      if [ "$code" = 200 ] && cmp -s "$work/landing" "$dist/${path}index.html"; then
        break
      fi
      settling || break
    done
    [ "$code" = 200 ] || fail "/$path: $code, а ждали 200"
    cmp -s "$work/landing" "$dist/${path}index.html" || fail "/$path: страница не этой сборки"
    got="$(header content-security-policy "$work/landing-head")"
    [ "$got" = "$csp" ] || fail "/$path: CSP «$got», а в _headers «$csp»"
    got="$(header cache-control "$work/landing-head")"
    case "$got" in
      *immutable* | *max-age=[1-9]*) fail "/$path: Cache-Control «$got» — страница без хэша в имени" ;;
    esac
  done
}
check_landing

# Адрес программы без косой черты — на неё же, 308: относительные ссылки
# страницы с `/app` ушли бы в корень. Строка запроса — с собой.
check_redirect() {
  local got location
  while :; do
    got="$(curl -sS -o /dev/null -D "$work/redirect-head" -w '%{http_code}' "$site/$app?q=1" || true)"
    location="$(header location "$work/redirect-head")"
    location="${location#"$site"}"
    [ "$got $location" != "308 /$app/?q=1" ] || break
    settling || { fail "/$app?q=1: «$got $location», а ждали 308 на /$app/?q=1"; break; }
  done
}
check_redirect

# Свой домен (задача 16). Его зона Cloudflare стоит перед Pages и меняет
# ответы, а зона `*.pages.dev` — не наша, и там этого не проверить.
# Отчёты о сбоях (`Nel`, `Report-To`) браузер слал бы на
# a.nel.cloudflare.com (CLAUDE.md, Правило 13), а второй CSP «только
# отчёт» (Client-side security, бывший Page Shield) — список скриптов
# страницы в Cloudflare; `Speculation-Rules` (Speed Brain) загружал бы
# страницы заранее. HSTS — сайт только по https. А http
# и `www` — переадресацией сюда же, с путём и строкой запроса: программа
# на втором адресе завела бы человеку данные второго происхождения.
host="${site#*://}"
host="${host%%/*}"
check_own_domain() {
  local got name from
  for name in nel report-to content-security-policy-report-only speculation-rules; do
    got="$(header "$name" "$work/page-head")"
    [ -z "$got" ] || fail "/: заголовок $name «$got» — зона его ставить не должна"
  done
  got="$(header strict-transport-security "$work/page-head")"
  [[ "$got" == *max-age=[1-9]* ]] || fail "/: Strict-Transport-Security «$got», а ждали max-age"
  for from in "http://$host" "https://www.$host"; do
    got="$(curl -sS -o /dev/null -w '%{http_code} %{redirect_url}' "$from/kvartik-path?q=1" || true)"
    [ "$got" = "301 https://$host/kvartik-path?q=1" ] \
      || fail "$from: «$got», а ждали 301 на https://$host/kvartik-path?q=1"
  done
}
case "$host" in
  *.pages.dev) ;;
  *) check_own_domain ;;
esac

# Неизвестный адрес — 404.html с кодом 404 и без кэша, а не страница
# программы с 200: иначе пропавший файл с хэшем лёг бы в кэш браузера
# страницей с `immutable` на год (`landing::missing_file`). Pages ищет
# 404.html вверх по папкам: в корне и в папке программы — армянская
# страница корня, а у русской и английской — своя (с 0.0.302).
check_missing() {
  local code got pair path page
  for pair in "kvartik-no-such-file-0000000000000000.js 404.html" \
    "$app/kvartik-no-such-file-0000000000000000.js 404.html" \
    "ru/kvartik-no-such-file-0000000000000000.js ru/404.html" \
    "en/kvartik-no-such-file-0000000000000000.js en/404.html"; do
    path="${pair% *}"
    page="${pair#* }"
    [ -f "$dist/$page" ] || fail "в сборке нет $page"
    while :; do
      code="$(curl -sS --compressed -o "$work/missing" -D "$work/missing-head" -w '%{http_code}' \
        "$site/$path" || true)"
      if [ "$code" = 404 ] && cmp -s "$work/missing" "$dist/$page"; then
        break
      fi
      settling || break
    done
    [ "$code" = 404 ] || fail "/$path: $code, а ждали 404"
    cmp -s "$work/missing" "$dist/$page" || fail "/$path: тело — не $page этой сборки"
    got="$(header cache-control "$work/missing-head")"
    [[ "$got" == *no-store* ]] || fail "/$path: Cache-Control «$got», а ждали no-store"
  done
}
check_missing

# Сервера пробного периода больше нет (задача 113): на `POST /api/trial`
# функция сайта отвечает 404 (с 0.0.233 её зовут адреса `/api/*`, задача 90;
# до того адрес отвергал сам хостинг — 404 или 405), а не днём пробного
# периода. Прежняя
# версия программы из кэша ещё спросит этот адрес: без ответа 2xx она считает
# срок по устройству, как без сети. Сразу после выкладки край сети минуты
# отдаёт прежнюю функцию (`.claude/rules/pitfalls/cloudflare.md`, «Хостинг отвечает
# успехом не тем»), а без её базы D1 (её удаляют после выкладки, задача 113) прежняя
# отвечает 503, — поэтому 2xx и 5xx повторяются до трёх минут, обрыв — до пяти раз, а
# провал — только устойчивый. ՀՎՀՀ вопроса — восемь нулей: такого у ИП нет
# (`license::NO_TIN`).
check_no_trial() {
  local code errors=1 until=$(($(date +%s) + 180))
  while :; do
    code="$(curl -sS -o "$work/trial" -w '%{http_code}' -X POST \
      --data-binary '{"tin":"00000000","consent":"2026-11-18"}' "$site/api/trial" || true)"
    case "$code" in
      2?? | 5??) [ "$(date +%s)" -lt "$until" ] || break; sleep 3 ;;
      000) [ "$errors" -lt 5 ] || break; errors=$((errors + 1)); sleep 3 ;;
      *) break ;;
    esac
  done
  case "$code" in
    404 | 405) ;;
    *) fail "/api/trial: $code «$(head -c 200 "$work/trial")», а ждали 404 или 405: сервера пробного периода нет" ;;
  esac
}
check_no_trial

# Заказы ключей (задача 90): функцию зовут и адреса `/api/*` (`_routes.json`),
# и неверный заказ она отвергает словом до базы и шлюза — так отвечает
# и выкладка без них (до запуска оплаты картой — каждая). Хостинг сам
# толкует `_routes.json` (`.claude/rules/pitfalls/cloudflare.md`), и это видно
# только здесь. Свежая функция доходит до края сети не сразу (выше): прочие
# ответы повторяются до трёх минут, обрыв — до пяти раз.
check_orders() {
  local code errors=1 until=$(($(date +%s) + 180))
  while :; do
    code="$(curl -sS -o "$work/order" -w '%{http_code}' -X POST -H 'Content-Type: application/json' \
      --data-binary '{}' "$site/api/order" || true)"
    case "$code" in
      400) break ;;
      000) [ "$errors" -lt 5 ] || break; errors=$((errors + 1)); sleep 3 ;;
      *) [ "$(date +%s)" -lt "$until" ] || break; sleep 3 ;;
    esac
  done
  if [ "$code" != 400 ] || [ "$(cat "$work/order" 2>/dev/null)" != '{"error":"tin"}' ]; then
    fail "/api/order: $code «$(head -c 200 "$work/order" 2>/dev/null)», а ждали 400 {\"error\":\"tin\"}: функция сайта не принимает заказы"
  fi
  # Принимает ли сайт заказы (сессия 3): `GET /api/order` — `open`. Пока
  # боевого шлюза в функции нет (`LIVE_GATEWAYS` пуст), kvartik.com заказов
  # не принимает: форма спрятана, кнопка выключена, а покупатель не попадёт
  # на тестовую страницу оплаты. Предпросмотр — как заведено у него. Ждёт,
  # как и вопрос выше: ответ POST с одного края сети не значит, что свежая
  # функция дошла до другого, — у предпросмотра 0.0.236 следующий вопрос
  # получил 404 страницей Pages (2026-12-03), а прежняя функция на
  # kvartik.com отвечает на GET 405.
  local open
  errors=1
  until=$(($(date +%s) + 180))
  while :; do
    code="$(curl -sS -o "$work/open" -w '%{http_code}' "$site/api/order" || true)"
    open="$(cat "$work/open" 2>/dev/null)"
    case "$open" in
      '{"open":true}' | '{"open":false}') break ;;
    esac
    case "$code" in
      000) [ "$errors" -lt 5 ] || break; errors=$((errors + 1)); sleep 3 ;;
      *) [ "$(date +%s)" -lt "$until" ] || break; sleep 3 ;;
    esac
  done
  case "$open" in
    '{"open":true}' | '{"open":false}') ;;
    *) fail "GET /api/order: $code «$(head -c 200 "$work/open" 2>/dev/null)», а ждали {\"open\":true|false}" ;;
  esac
  if [ "$site" = "https://kvartik.com" ] && grep -q '^const LIVE_GATEWAYS = \[\];' "$dist/_worker.js" \
    && [ "$open" != '{"open":false}' ]; then
    fail "GET /api/order на kvartik.com: «$open», а боевого шлюза нет — сайт не должен принимать заказы"
  fi
}
check_orders

# Учётная запись покупателя (задача 179): её адреса работают, только когда
# у выкладки есть секрет `ACCOUNTS` со значением `on` (`accountsOpen`
# в `_worker.js`). Выключена — `GET /api/account/me` отвечает, как адрес,
# которого нет: 404 `{"error":"not found"}`; включена — без cookie 401
# `{"error":"signed out"}`. Другого ответа быть не должно. Включает человек
# к запуску (`.claude/rules/features/deploy.md`), а страницы с нею кладёт
# выкладка по той же настройке (`tools/deploy/accounts.mjs`), — и одно без
# другого — провал: «Войти» вело бы в никуда, а адреса без страниц никто бы не
# заметил. Чего ждать, решает папка сборки: есть в ней страница учётной
# записи — адреса отвечают, нет — нет. Кроме адреса выкладки всем
# `<хэш>.kvartik.pages.dev` (`PRODUCTION=1` у шага CI): `on` открывает адреса
# только на своём домене, и там их нет, — а ответили, значит, у выкладки всем
# стоит `test`: с боевой базой и без правил зоны (ревью 0.0.303). Ждёт свежую
# функцию, как вопросы выше.
accounts=0
[ ! -f "$dist/account/index.html" ] || accounts=1
check_accounts() {
  local code body want errors=1 until=$(($(date +%s) + 180))
  local off='404 {"error":"not found"}' on='401 {"error":"signed out"}'
  want="$off"
  if [ "$accounts" = 1 ] && [ "${PRODUCTION:-}" != 1 ]; then want="$on"; fi
  while :; do
    code="$(curl -sS -o "$work/account" -w '%{http_code}' -H "Origin: $site" -H 'Sec-Fetch-Site: same-origin' \
      "$site/api/account/me" || true)"
    body="$(cat "$work/account" 2>/dev/null)"
    [ "$code $body" != "$want" ] || break
    case "$code" in
      000) [ "$errors" -lt 5 ] || break; errors=$((errors + 1)); sleep 3 ;;
      *) [ "$(date +%s)" -lt "$until" ] || break; sleep 3 ;;
    esac
  done
  if [ "$code $body" = "$want" ]; then
    case "$accounts ${PRODUCTION:-}" in
      "0 "*) echo "$site: учётная запись покупателя выключена" >&2 ;;
      "1 1") echo "$site: учётная запись покупателя включена, а на адресе выкладки закрыта — так и должно быть" >&2 ;;
      *) echo "$site: учётная запись покупателя включена" >&2 ;;
    esac
  elif [ "$accounts" = 1 ] && [ "${PRODUCTION:-}" = 1 ]; then
    fail "GET /api/account/me на адресе выкладки всем: $code «$(head -c 200 "$work/account" 2>/dev/null)», а ждали $off: у выкладки всем значение ACCOUNTS — ровно «on», а не «test» (.claude/rules/features/deploy.md)"
  elif [ "$accounts" = 1 ]; then
    fail "GET /api/account/me: $code «$(head -c 200 "$work/account" 2>/dev/null)», а ждали $on: страницы учётной записи на сайте есть. Значение ACCOUNTS — ровно «on» у выкладки всем и «test» у предпросмотров? (.claude/rules/features/deploy.md)"
  else
    fail "GET /api/account/me: $code «$(head -c 200 "$work/account" 2>/dev/null)», а ждали $off: страниц учётной записи на сайте нет. Настройку ACCOUNTS поставили посреди выкладки? Нужна новая выкладка CI (.claude/rules/features/deploy.md)"
  fi
}
check_accounts

# Страница учётной записи своего языка — вместе с «Войти» в меню: включена —
# 200 и байт в байт собранная, выключена — страница 404 своего языка, как
# у любого неизвестного адреса, и ни одной ссылки на неё с «Купить»
# (слово человека 2026-12-22: пока выключена, на сайте ничего нового).
check_account_pages() {
  local pair path missing code expected page
  for pair in "account/ 404.html" "ru/account/ ru/404.html" "en/account/ en/404.html"; do
    path="${pair% *}"
    missing="${pair#* }"
    if [ "$accounts" = 1 ]; then
      expected=200
      page="$dist/${path}index.html"
    else
      expected=404
      page="$dist/$missing"
    fi
    while :; do
      code="$(curl -sS --compressed -o "$work/account-page" -w '%{http_code}' \
        -H 'Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8' "$site/$path" || true)"
      if [ "$code" = "$expected" ] && cmp -s "$work/account-page" "$page"; then
        break
      fi
      settling || break
    done
    [ "$code" = "$expected" ] || fail "/$path: $code, а ждали $expected"
    cmp -s "$work/account-page" "$page" || fail "/$path: тело — не ${page#"$dist"/} этой сборки"
  done
  if [ "$accounts" = 0 ] && grep -rlE '"/(ru/|en/)?account/"' --include='*.html' "$dist" >&2; then
    fail "страницы сборки ссылаются на учётную запись, а её страницы нет"
  fi
}
check_account_pages

# Строка «это адрес проверки: оплата не настоящая» (решение человека
# 2026-12-24): у предпросмотра — на «Купить» и странице заказа трёх языков, у
# сайта всем — на своём домене и на адресе его выкладки (`PRODUCTION=1`) — ни
# на одной странице. Живые страницы — байт в байт из папки сборки (выше,
# `check_landing`), поэтому хватает самой папки. Кладёт строку выкладка
# (`tools/deploy/check-address.mjs`).
check_address() {
  local count want=6
  count="$( (grep -rl 'data-check-address' --include='*.html' "$dist" || true) | wc -l | tr -d ' ')"
  if [ "$site" = "https://kvartik.com" ] || [ "${PRODUCTION:-}" = 1 ]; then want=0; fi
  [ "$count" = "$want" ] || fail "строка адреса проверки — на страницах: $count, а ждали $want"
}
check_address

# Тип по расширению — как его ждут браузер и service worker.
expected_type() {
  case "$1" in
    *.wasm) echo application/wasm ;;
    *.js) echo text/javascript application/javascript ;;
    *.css) echo text/css ;;
    *.ttf) echo font/ttf ;;
    *.png) echo image/png ;;
    *.webmanifest) echo application/manifest+json ;;
    # Заметки «Что нового» (задача 67): тип ставит wrangler при выкладке по
    # таблице `mime` (по исходникам wrangler 4.149.0, 2026-10-18).
    *.json) echo application/json ;;
    *.txt) echo text/plain ;;
    # Общий календарь сроков (задача 22): тип iCalendar — RFC 5545, 8.1;
    # ставит его wrangler по той же таблице `mime`.
    *.ics) echo text/calendar ;;
    # Карта сайта лендинга (задача 34): тип XML — RFC 7303; какой из двух
    # ставит wrangler по таблице `mime`, сверяет первая выкладка.
    *.xml) echo application/xml text/xml ;;
    # Снимки и ролик лендинга (задача 119): типы — по таблице `mime`
    # wrangler, как у прочих; что их ставит хостинг, сверяет предпросмотр.
    *.webp) echo image/webp ;;
    *.webm) echo video/webm ;;
    *.mp4) echo video/mp4 ;;
    # Логотипы ArCa, Visa и Mastercard у оплаты картой на «Купить» (задача
    # 90): SVG — тип по таблице `mime` wrangler (предпросмотр 0.0.211,
    # 2026-11-26), PNG — тот же, что у значков.
    *.svg) echo image/svg+xml ;;
    # Значок корня сайта (задача 176): Pages ставит `.ico` тип
    # `image/vnd.microsoft.icon`, а `_headers` — `image/x-icon` (заказ
    # человека 2026-12-15; `wrangler pages dev` 4.149.0 заменяет, а не
    # склеивает).
    *.ico) echo image/x-icon ;;
    *) echo "?" ;;
  esac
}

# Каждый файл сборки — и корня, и программы. С хэшем в имени (Trunk и хук
# сборки пишут его шестнадцатью знаками перед расширением) — `immutable`;
# без хэша — без долгого кэша. Тексты и wasm — сжатыми, а wasm программы —
# байт в байт своей копией уровнем brotli 11 (задача 109): её отдаёт функция
# сайта, а сжатие хостинга — около уровня 4 и на 49 КБ больше у главного
# wasm. Сами копии `*.wasm.br` отдельно не перебираются: их тело и есть этот
# ответ. Страницы HTML — выше: на `/404.html` Pages отвечает переадресацией
# на `/404`. Скрытые файлы (`.trunk-lock` Trunk) в выкладку не идут: их не
# берёт артефакт CI.
checked=0
packed=0
while IFS= read -r path; do
  checked=$((checked + 1))
  code="$(fetch "$path" || true)"
  if [ "$code" != 200 ]; then
    fail "$path: $code"
    continue
  fi
  type="$(header content-type "$work/head")"
  type="${type%%;*}"
  ok=0
  for want in $(expected_type "$path"); do
    [ "$type" = "$want" ] && ok=1
  done
  [ "$ok" = 1 ] || fail "$path: Content-Type «$type», а ждали $(expected_type "$path")"
  cache="$(header cache-control "$work/head")"
  if [[ "$path" =~ -[0-9a-f]{16}(_bg)?\.(wasm|js|css|webp|webm|mp4|png|svg)$ ]]; then
    [[ "$cache" == *immutable* ]] || fail "$path: Cache-Control «$cache» — у файла с хэшем ждали immutable"
  else
    case "$cache" in
      *immutable* | *max-age=[1-9]*) fail "$path: Cache-Control «$cache» — файл без хэша в имени" ;;
    esac
  fi
  # `application/json` (заметки «Что нового») — в списке типов, которые
  # Cloudflare сжимает (docs Cloudflare, «Content compression», обновлено
  # 2026-04-17, сверено 2026-10-18); меньше 50 байт он не сжимает ничего.
  case "$path" in
    *.wasm | *.js | *.css | *.ttf | *.webmanifest | *.json)
      encoding="$(header content-encoding "$work/head")"
      [ -n "$encoding" ] || fail "$path: не сжат"
      ;;
  esac
  if [[ "$path" == "$app/"*.wasm ]] && [ -f "$dist/$path.br" ]; then
    packed=$((packed + 1))
    if [ "$(header content-encoding "$work/head")" != br ] || ! cmp -s "$work/body" "$dist/$path.br"; then
      fail "$path: не копия уровнем 11 — по проводу $(wc -c < "$work/body") Б, а копия — $(wc -c < "$dist/$path.br") Б"
    fi
  fi
  # Тело обоих `sw.js` — этой сборки: по `sw.js` программы браузер
  # узнаёт новую версию, а по `sw.js` корня — что прежний service worker
  # корня пора снять. Тело файла курсов ЦБ (задача 43) — этой выкладки: его
  # кладёт выкладка, а не сборка, и выкладка курсов по расписанию меняет
  # только его.
  if [ "${path##*/}" = sw.js ] || [ "$path" = app/rates.json ]; then
    while :; do
      if curl -sS --compressed -o "$work/sw" "$site/$path" && cmp -s "$work/sw" "$dist/$path"; then
        break
      fi
      settling || { fail "$path: не этой сборки или не скачан"; break; }
    done
  fi
done < <(cd "$dist" && find . -type f ! -name '_*' ! -name '.*' ! -name '*.html' ! -name '*.wasm.br' | sed 's|^\./||' | sort)

# Проверка, не проверившая ни одного файла, — тоже провал.
[ "$checked" -gt 0 ] || fail "$dist: ни одного файла сборки"
if [ ${#failures[@]} -gt 0 ]; then
  printf '%s\n' "Выкладка $site — провалов: ${#failures[@]}" "${failures[@]}" >&2
  exit 1
fi
echo "Выкладка $site: страница программы, переадресации, CSP, сервер пробного периода и $checked файлов, из них wasm копией уровнем 11 — $packed, — как задумано"
