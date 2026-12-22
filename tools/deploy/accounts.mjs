// Учётная запись покупателя на сайте — есть она или нет (задача 179,
// сессия 2). Включает её одна настройка Cloudflare — секрет `ACCOUNTS`
// (`crates/app/public/root/_worker.js`, `accountsOpen`;
// `.claude/rules/features/deploy.md`). Адреса функции читают его сами, а
// страницы — готовый HTML: «Войти» в меню, блоки «Купить» и заказа
// и `/account/` кладёт на сайт выкладка отсюда, накладкой `dist-accounts/`,
// которую сборка пишет рядом с сайтом (`crates/sw/src/landing/account.rs`).
//
//   node tools/deploy/accounts.mjs lay <production|preview> <папка сайта> <папка накладки>
//   node tools/deploy/accounts.mjs same <production|preview> <папка сайта>
//
// `lay` — выкладка CI: спрашивает у Cloudflare, есть ли у окружения проекта
// Pages настройка `ACCOUNTS`, и, если есть, кладёт накладку на папку сайта;
// нет — папка остаётся байт в байт той, что собрана: на сайте ничего нового,
// а `/account/` отвечает страницей 404. `same` — выкладка курсов по расписанию
// (`rates.yml`): она выкладывает сайт прошлой выкладки, и настройка, которую
// поставили или сняли после неё, начала бы действовать только у функции —
// адреса без страниц или страницы без адресов. Тогда — отказ со словами, что
// сначала нужна выкладка CI.
//
// Почему так, а не иначе: второй настройки нет; функцию сайта на каждую
// страницу звать не нужно (`_routes.json` не меняется); а токен Cloudflare
// остаётся у задания выкладки — заданию сборки, где исполняется чужой код
// зависимостей, он не достаётся (CLAUDE.md, Правило 13).
//
// Значение секрета Cloudflare не показывает никому, поэтому `on` это или нет,
// отсюда не видно: верно ли оно, говорит проверка выкладки
// (`tools/deploy/check.sh`) — адреса учётной записи отвечают тогда и только
// тогда, когда на сайте есть её страница. Не ответил Cloudflare или ответил не
// так — выкладка останавливается: угадывать, включена ли она, нельзя.
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const API = "https://api.cloudflare.com/client/v4";
const NAME = "ACCOUNTS";
/// Значения, с которыми функция открывает адреса (`ACCOUNTS_ON`,
/// `ACCOUNTS_TEST` в `_worker.js`), — у открытой переменной их видно.
const OPEN = ["on", "test"];
/// Страница, по которой видно, что накладка на сайте.
const PAGE = "account/index.html";

/// Есть ли настройка `ACCOUNTS` у окружения `environment` в ответе Cloudflare
/// о проекте Pages (`deployment_configs.<окружение>.env_vars`; по исходникам
/// wrangler 4.149.0, `pages secret list`). Секрет — `secret_text` без
/// значения; открытая переменная — `plain_text` со значением. Ответ другого
/// вида — ошибка, а не «выключена».
export function opened(answer, environment) {
  const config = answer?.success === true ? answer.result?.deployment_configs?.[environment] : undefined;
  if (typeof config !== "object" || config === null) {
    throw new Error(`в ответе Cloudflare нет настроек окружения ${environment}: ${JSON.stringify(answer?.errors ?? null)}`);
  }
  const own = config.env_vars?.[NAME] ?? null;
  if (own === null) return false;
  if (own.type === "secret_text") return true;
  if (own.type === "plain_text") return OPEN.includes(own.value);
  throw new Error(`настройка ${NAME} окружения ${environment} — неизвестного вида «${own.type}»`);
}

/// Файлы папки со вложенными — путями от неё через `/`.
function files(dir, prefix = "") {
  return fs.readdirSync(path.join(dir, prefix), { withFileTypes: true }).flatMap((entry) => {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    return entry.isDirectory() ? files(dir, rel) : [rel];
  });
}

/// Есть ли учётная запись на сайте в папке `site`.
export function laid(site) {
  return fs.existsSync(path.join(site, PAGE));
}

/// Положить накладку `overlay` на сайт `site`: страницы сайта заменяются
/// своими же с учётной записью, новые — страница учётной записи и её стили
/// и скрипт. Накладка — от той же сборки: каждая её страница, кроме новых, на
/// сайте есть. Возвращает, сколько файлов легло.
export function lay(site, overlay) {
  if (laid(site)) throw new Error(`${site}: накладка уже лежит`);
  const all = files(overlay);
  if (!all.includes(PAGE)) throw new Error(`${overlay}: нет ${PAGE} — это не накладка учётной записи`);
  const fresh = (rel) => /^([a-z]{2}\/)?account\/index\.html$/.test(rel) || /^kvartik-site-[0-9a-f]{16}\.(css|js)$/.test(rel);
  // Ничего, кроме страниц и своих стилей и скрипта: функцию сайта
  // и заголовки накладка не трогает.
  const strange = all.filter((rel) => fresh(rel) === fs.existsSync(path.join(site, rel)) || !(fresh(rel) || rel.endsWith(".html")));
  if (strange.length > 0) throw new Error(`накладка не от этой сборки: ${strange.slice(0, 5).join(", ")}`);
  for (const rel of all) {
    const target = path.join(site, rel);
    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.copyFileSync(path.join(overlay, rel), target);
  }
  return all.length;
}

/// Ответ Cloudflare о проекте Pages. Сеть и 5xx — до трёх попыток.
async function project() {
  const { CLOUDFLARE_API_TOKEN: token, CLOUDFLARE_ACCOUNT_ID: account, PAGES_PROJECT: name } = process.env;
  if (!token || !account || !name) throw new Error("нет CLOUDFLARE_API_TOKEN, CLOUDFLARE_ACCOUNT_ID или PAGES_PROJECT");
  for (let left = 2; ; left -= 1) {
    let failure;
    try {
      const response = await fetch(`${API}/accounts/${account}/pages/projects/${name}`, {
        headers: { Authorization: `Bearer ${token}` }, signal: AbortSignal.timeout(30_000),
      });
      if (response.status < 500) return await response.json();
      failure = `код ${response.status}`;
    } catch (error) {
      failure = error.name;
    }
    if (left === 0) throw new Error(`Cloudflare не ответил о проекте Pages: ${failure}`);
    await new Promise((resolve) => setTimeout(resolve, 5000));
  }
}

async function main([command, environment, site, overlay]) {
  if (!["production", "preview"].includes(environment) || !site
    || (command === "lay") !== (overlay !== undefined) || !["lay", "same"].includes(command)) {
    throw new Error("использование: accounts.mjs lay <production|preview> <папка сайта> <папка накладки> | same <production|preview> <папка сайта>");
  }
  const on = opened(await project(), environment);
  const where = environment === "production" ? "у выкладки всем" : "у предпросмотров";
  if (command === "same") {
    if (on !== laid(site)) {
      throw new Error(`настройку ${NAME} ${where} ${on ? "поставили" : "сняли"} после прошлой выкладки CI, а страницы сайта — прежние: `
        + "сначала выкладка CI (Re-run all jobs последнего прогона CI в main или новый push)");
    }
    return `Учётная запись покупателя ${where} — ${on ? "включена" : "выключена"}, страницы сайта — те же`;
  }
  if (!on) {
    if (laid(site)) throw new Error(`${site}: страница учётной записи есть, а настройки ${NAME} ${where} нет`);
    return `Учётная запись покупателя ${where} выключена (настройки ${NAME} нет): страницы — как собраны`;
  }
  return `Учётная запись покупателя ${where} включена: накладка — ${lay(site, overlay)} файлов`;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const said = await main(process.argv.slice(2));
    console.log(said);
    if (process.env.GITHUB_STEP_SUMMARY) fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${said}\n`);
  } catch (error) {
    console.error(`accounts.mjs: ${error.message}`);
    process.exit(1);
  }
}
