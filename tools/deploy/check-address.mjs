// Строка «это адрес проверки: оплата не настоящая» на «Купить» и на странице
// заказа (решение человека 2026-12-24) — только у предпросмотров.
//
//   node tools/deploy/check-address.mjs lay <папка предпросмотра> <папка строк>
//   node tools/deploy/check-address.mjs none <папка сайта>
//
// Предпросмотр принимает заказы тестовым шлюзом, а адрес его открыт всем
// (он виден и в репозитории): настоящую карту там вписывать нельзя, и страница
// говорит это сама. На kvartik.com строки нет ни при каких условиях, и держат
// это три места, а не одно:
//
// - в собранном сайте её нет: сборка пишет её рядом, в `dist-check/`
//   (`crates/sw/src/landing/check_address.rs`; тест там же);
// - `lay` выкладка CI зовёт только для `dist-preview` — копии сайта
//   (`.github/workflows/ci.yml`; сверяет тест `crates/app/tests/check_address.rs`);
// - `none` зовёт `deploy.sh` перед выкладкой ветки `main`: папка хоть с одной
//   такой страницей сайтом всем не станет — ни из CI, ни из выкладки курсов по
//   расписанию, ни руками.
//
// После накладки учётной записи, а не до неё (`accounts.mjs`): та заменяет те же
// страницы целиком и строку бы унесла.
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

/// Примета строки в разметке — `MARK` сборки.
export const MARK = "data-check-address";
const FILE = "address.json";
/// Страницы со строкой: «Купить» и страница заказа на трёх языках. Списком
/// здесь, а не из файла строк: тот пишет сборка, где исполняется чужой код
/// зависимостей, а следом за `lay` идёт выкладка с токеном Cloudflare — путь
/// `../tools/deploy/deploy.sh` в подменённом файле дал бы ей чужую команду
/// (ревью безопасности 0.0.311; CLAUDE.md, Правило 13).
const PAGES = ["", "ru/", "en/"].flatMap((lang) => [`${lang}buy/index.html`, `${lang}buy/order/index.html`]);

/// HTML-страницы папки со вложенными — путями от неё через `/`.
function pages(dir, prefix = "") {
  return fs.readdirSync(path.join(dir, prefix), { withFileTypes: true }).flatMap((entry) => {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) return pages(dir, rel);
    return entry.name.endsWith(".html") ? [rel] : [];
  });
}

/// Страницы папки `site`, на которых строка есть.
export function marked(site) {
  return pages(site).filter((rel) => fs.readFileSync(path.join(site, rel), "utf8").includes(MARK));
}

/// Вставить строки `folder` в страницы `site`. Все места проверяются до первой
/// записи: половина страниц со строкой хуже остановленной выкладки.
export function lay(site, folder) {
  const already = marked(site);
  if (already.length > 0) throw new Error(`${site}: строка уже стоит — ${already.join(", ")}`);
  const notices = JSON.parse(fs.readFileSync(path.join(folder, FILE), "utf8"));
  if (!Array.isArray(notices) || notices.map(({ page }) => page).sort().join("\n") !== [...PAGES].sort().join("\n")) {
    throw new Error(`${folder}/${FILE}: страницы не те — ждали ${PAGES.join(", ")}`);
  }
  const ready = notices.map(({ page, after, html }) => {
    const file = path.join(site, page);
    const body = fs.readFileSync(file, "utf8");
    const parts = body.split(after);
    if (parts.length !== 2) throw new Error(`${page}: место строки не одно, а ${parts.length - 1} — строки не от этой сборки`);
    if (!html.includes(MARK)) throw new Error(`${page}: у строки нет приметы ${MARK}`);
    return [file, `${parts[0]}${after}${html}${parts[1]}`];
  });
  for (const [file, body] of ready) fs.writeFileSync(file, body);
  return ready.length;
}

/// Отказ, если строка есть хоть на одной странице `site`: так `deploy.sh`
/// проверяет папку, которая станет сайтом всем.
export function none(site) {
  const found = marked(site);
  if (found.length > 0) {
    throw new Error(`${site}: на страницах строка адреса проверки — ${found.join(", ")}. Сайтом всем такая папка стать не может`);
  }
  // Пустая папка прошла бы молча, а значит, проверка смотрела не туда.
  if (!fs.existsSync(path.join(site, "index.html"))) throw new Error(`${site}: нет index.html — это не папка сайта`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const [command, site, folder, ...rest] = process.argv.slice(2);
    if (command === "lay" && site && folder && rest.length === 0) {
      console.log(`Строка адреса проверки: страниц — ${lay(site, folder)}`);
    } else if (command === "none" && site && folder === undefined) {
      none(site);
      // Ответ ждёт `deploy.sh`: без этих слов сайтом всем папка не станет.
      console.log("строки адреса проверки нет");
    } else {
      throw new Error("использование: check-address.mjs lay <папка предпросмотра> <папка строк> | none <папка сайта>");
    }
  } catch (error) {
    console.error(`check-address.mjs: ${error.message}`);
    process.exit(1);
  }
}
