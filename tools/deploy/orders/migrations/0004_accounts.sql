-- Учётная запись покупателя (задача 179, сессия 1 — 2026-12-21): вход
-- почтой и паролем на kvartik.com по п. 1(2) приложения 8 решения 1976-Ն
-- (вариант А, решение человека 2026-12-21). Учётная запись — только для
-- покупок на сайте: почта, хэш пароля, сессии и какие заказы её. Данных
-- программы здесь нет и не будет. IP и User-Agent не ложатся никуда (слой
-- «Сервер» CLAUDE.md).
--
-- Таблица заказов `orders` и её записи не меняются (слово человека
-- 2026-12-21): связь заказа с учётной записью — своей таблицей
-- `account_orders`. Внешние ключи D1 соблюдает в каждом запросе, как
-- `PRAGMA foreign_keys = on` (docs Cloudflare, D1, «Define foreign keys»,
-- 2026-12-21): удалённая учётная запись уносит свои сессии, токены, письма
-- и связи, а удалённый по сроку хранения заказ — свою связь. Функция сайта
-- удаляет их и сама, одной пачкой (`erase` в `_worker.js`): тесты в Node
-- держат внешние ключи так же, но на них одних удаление не стоит.
--
-- Моменты — миллисекунды UTC, как у заказов. Применённую миграцию не
-- правят: новое — следующим файлом.

CREATE TABLE accounts (
  -- 32 шестнадцатеричные цифры UUID v4.
  id TEXT PRIMARY KEY NOT NULL,
  -- Логин — почта: без пробелов по краям, в нижнем регистре и NFC, не
  -- длиннее 254 знаков. Одна учётная запись на почту.
  email TEXT NOT NULL UNIQUE,
  -- Хэш пароля и соль (16 случайных байт) — base64, параметры хэша —
  -- строкой `scrypt:N:r:p:длина`: поднимутся параметры — запись со старыми
  -- пересчитывается новыми при входе.
  hash TEXT NOT NULL,
  salt TEXT NOT NULL,
  params TEXT NOT NULL,
  -- Язык писем — страницы, где завели учётную запись: `hy`, `ru`, `en`.
  lang TEXT NOT NULL,
  -- Редакция политики конфиденциальности, с которой человек согласился,
  -- заводя учётную запись: `ГГГГ-ММ-ДД`.
  privacy TEXT NOT NULL,
  created INTEGER NOT NULL,
  -- Когда почта подтверждена ссылкой из письма; пусто — не подтверждена.
  confirmed INTEGER,
  -- Последний вход: без входа три года учётная запись удаляется, а за
  -- 30 дней до того — письмо (`warned`; вход его снимает). Письмо не ушло —
  -- момент попытки (`warn_tried`): следующая — после остальных.
  seen INTEGER,
  warned INTEGER,
  warn_tried INTEGER
) STRICT;

-- Сессии: в базе — только SHA-256 токена из cookie, не сам токен.
CREATE TABLE sessions (
  id TEXT PRIMARY KEY NOT NULL,
  account TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
  created INTEGER NOT NULL,
  until INTEGER NOT NULL
) STRICT;
CREATE INDEX sessions_account ON sessions (account);
CREATE INDEX sessions_until ON sessions (until);

-- Токены ссылок из писем — тоже SHA-256: `confirm` — подтверждение почты
-- (24 часа), `reset` — сброс пароля (1 час, один раз).
CREATE TABLE tokens (
  id TEXT PRIMARY KEY NOT NULL,
  kind TEXT NOT NULL,
  account TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
  created INTEGER NOT NULL,
  until INTEGER NOT NULL
) STRICT;
CREATE INDEX tokens_account ON tokens (account, kind);
CREATE INDEX tokens_until ON tokens (until);

-- Письма учётной записи за последние сутки — предел у каждого вида: не чаще
-- раза в минуту и не больше пяти в сутки (решение человека 2026-12-21).
CREATE TABLE letters (
  account TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  at INTEGER NOT NULL
) STRICT;
CREATE INDEX letters_account ON letters (account, kind, at);

-- Попытки входа, регистрации и сброса на весь сайт — предел за 10 минут,
-- считается до хэша пароля (`attempt` в `_worker.js`). Без почты и без IP.
CREATE TABLE attempts (
  kind TEXT NOT NULL,
  at INTEGER NOT NULL
) STRICT;
CREATE INDEX attempts_kind_at ON attempts (kind, at);

-- Неудачные входы подряд по почте — SHA-256 почты, а не она сама: счётчик
-- ведётся и для почты, учётной записи которой нет, иначе пауза выдала бы,
-- что такая есть. `until` — до какого момента вход закрыт (0 — открыт).
CREATE TABLE failures (
  who TEXT PRIMARY KEY NOT NULL,
  count INTEGER NOT NULL,
  last INTEGER NOT NULL,
  until INTEGER NOT NULL
) STRICT;

-- Заказы учётной записи: заказ, сделанный вошедшим покупателем, и заказ,
-- который он добавил по номеру. Заказ — не больше чем в одной учётной
-- записи.
CREATE TABLE account_orders (
  order_id TEXT PRIMARY KEY NOT NULL REFERENCES orders (id) ON DELETE CASCADE,
  account TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
  added INTEGER NOT NULL
) STRICT;
CREATE INDEX account_orders_account ON account_orders (account);
