-- Предел частоты и чеки (задача 90, этап 2, сессия 3 — 2026-12-03). Новый
-- заказ функция сайта пишет, только если за последние минуты их было меньше
-- предела — всего и на тот же ՀՎՀՀ (`INSERT` в
-- `crates/app/public/root/_worker.js`): подсчёт — по моменту заказа. Чеки
-- оплаченных заказов сверка по расписанию ищет по состоянию чека
-- (`RECEIPTS_DUE`). И момент первой отправки чека текущим ключом повтора
-- (`receipt_first`): повтор тем же ключом сдвигает `receipt_sent`, а окно
-- того же ключа и сверка списка продаж VCR считаются от первой отправки —
-- иначе продажа, сохранённая при невидимом 500, выпала бы из сверки (ревью
-- сессии 3). Применённую миграцию не правят: новое — следующим файлом.
ALTER TABLE orders ADD COLUMN receipt_first INTEGER;
CREATE INDEX orders_created ON orders (created);
CREATE INDEX orders_tin_created ON orders (tin, created);
CREATE INDEX orders_receipts ON orders (state, receipt);
