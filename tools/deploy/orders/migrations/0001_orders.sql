-- Заказы ключей Kvartik (задача 90, этап 2, сессия 1 — 2026-12-03): база D1
-- `kvartik-orders`, привязка `ORDERS` у функции сайта
-- (`crates/app/public/root/_worker.js`) и у Worker сверки по расписанию
-- (`tools/deploy/orders/wrangler.toml`). Применяет `wrangler d1 migrations
-- apply kvartik-orders` из `tools/deploy/orders`; применённые D1 помнит
-- в таблице `d1_migrations` (docs Cloudflare, D1, «Migrations», 2026-12-03).
-- Применённую миграцию не правят: новое — следующим файлом.
--
-- Моменты — миллисекунды UTC (`Date.now()`), суммы — лумы, сотые драма, как
-- `amount` шлюза. STRICT — тип каждого столбца проверяет SQLite: строка
-- в столбце суммы — ошибка записи, а не молчаливое «24000» текстом.
CREATE TABLE orders (
  -- Номер заказа: 32 шестнадцатеричные цифры UUID v4. Он же `orderNumber`
  -- у шлюза (до 32 знаков, у магазина неповторимый) и часть адресов
  -- `/api/order/<номер>`: угадать его нельзя.
  id TEXT PRIMARY KEY NOT NULL,
  created INTEGER NOT NULL,
  -- Последняя смена состояния оплаты или чека.
  changed INTEGER NOT NULL,
  -- О покупателе — только ՀՎՀՀ: ключ выдаётся на него (условия, п. 4.1).
  tin TEXT NOT NULL,
  -- `standard` или `pro`; мест — только у «Pro», от 10 до 100.
  plan TEXT NOT NULL,
  seats INTEGER,
  amount INTEGER NOT NULL,
  -- Язык страницы оплаты шлюза: `hy`, `ru`, `en`.
  lang TEXT NOT NULL,
  -- Редакция условий лицензии, с которой покупатель согласился: `ГГГГ-ММ-ДД`.
  terms TEXT NOT NULL,
  -- Шлюз, у которого заведён заказ, — адрес без пути (`testepg.arca.am`):
  -- оплата на тестовом не должна стать неотличимой от настоящей.
  gateway TEXT NOT NULL,
  -- Оплата: `new`, `registered`, `paid`, `declined`, `expired`, `cancelled`,
  -- `refunded`, `failed`, `mismatch`, `stale` (шапка `_worker.js`, `OPEN`).
  state TEXT NOT NULL,
  -- Ответы шлюза: его `orderId`, последний `orderStatus` и `actionCode`,
  -- `errorCode` отказа завести заказ.
  bank_id TEXT UNIQUE,
  bank_status INTEGER,
  action_code INTEGER,
  bank_error INTEGER,
  -- Когда шлюз спрашивали последний раз и когда сервер увидел оплату.
  checked INTEGER,
  paid INTEGER,
  -- Чек VCR (сессия 3): `none`, `sending`, `resubmit`, `tax_wait`, `unclear`,
  -- `issued`, `stuck`; ключ повтора `Idempotency-Key` текущей отправки —
  -- записан до вызова, — сколько было отправок и момент последней; номер
  -- продажи VCR, публичная ссылка на чек и причина «stuck» словами VCR.
  receipt TEXT NOT NULL DEFAULT 'none',
  receipt_key TEXT,
  receipt_tries INTEGER NOT NULL DEFAULT 0,
  receipt_sent INTEGER,
  sale_id TEXT,
  receipt_url TEXT,
  receipt_error TEXT,
  receipt_checked INTEGER
) STRICT;

-- Сверка по расписанию: открытые заказы, давно не спрошенные — первыми.
CREATE INDEX orders_state ON orders (state, checked);
