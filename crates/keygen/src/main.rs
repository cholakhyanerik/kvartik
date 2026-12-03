//! Выпуск ключей лицензии на машине автора.
//!
//! Закрытый ключ — вне репозитория и вне сборки, всегда («Общее»
//! в CLAUDE.md): утёкший ключ — бесплатные лицензии навсегда, а отозвать
//! его без сервера нельзя. Агент его не создаёт, не читает и не передаёт
//! в команды (Правило 9): программу запускает человек в своём терминале.
//!
//! Пару ключей человек создаёт один раз (задача 25): открытый встроен в ядро
//! (`kvartik_core::license::PUBLIC_KEY`), закрытый — 64 шестнадцатеричных
//! знака семени Ed25519 в файле вне рабочей копии. С 2026-10-27 он лежит
//! файлом [`SECRET`] в папке [`FOLDER`] домашнего каталога: там его
//! и ищет `issue`, если путь не назван. Ключ на ՀՎՀՀ (задача 26) — запись
//! ядра (`license::Key`), подписанная этим ключом, а каждый выпущенный
//! ложится строкой в журнал [`JOURNAL`] рядом с закрытым ключом.
//!
//! Продление заранее (условия, п. 4.1, редакция от 13.11.2026; задача 97) —
//! [`RENEW`] вместо `--until`: последний день нового ключа программа берёт из
//! того же журнала сама ([`renewal`]). Глазами по журналу ошибка на день —
//! подарок покупателю или его потерянный день. Ключи, которые выдал сервер
//! сайта при оплате картой (задача 90, сессия 2), в журнал не попадают — они
//! в его базе заказов, — поэтому ключ покупателя можно назвать флагом
//! [`AFTER`]: его подпись — автора или сервера, ՀՎՀՀ и тариф — заказа, и
//! продление считается от самого долгого из него и журнала.
//!
//! Ключ «Pro» (задача 38) — версии 2, с числом мест: столько ИП конторы он
//! открывает. Число ставит автор флагом `--seats`, а без флага — у продления
//! столько, сколько у продлённого ключа «Pro», иначе столько, сколько у тарифа
//! на странице «Купить», — `release::PRO_SEATS`, 10 (решения человека
//! 2026-11-05 и 2026-11-17). «Стандарт» мест не знает и выпускается версией 1,
//! как раньше.
//!
//! «Pro» можно выдать без ИНН — подарком бухгалтеру на пробу, когда его ИНН
//! неизвестен (решение человека 2026-11-18): без `--tin` у `pro` в ключе
//! стоит [`license::NO_TIN`], восемь нулей, и окно пишет «без ИНН». Места он
//! даёт так же: ключ «Pro» с ИНН профиля не сверяется. Назвать нули флагом
//! нельзя, и продлить такой ключ `--renew` — тоже: ключи без ИНН в журнале
//! друг от друга не отличить. Проданный ключ — на ИНН покупателя (условия,
//! п. 4.1).
//!
//! Пробный ключ (задача 113; условия, п. 3, редакция от 21.11.2026) — [`TRIAL`]:
//! обычный ключ тарифа на [`license::TRIAL_KEY_DAYS`] дней, считая день
//! выдачи, а `--until` с ним — не дальше этого. Пометка «пробный» — только
//! в журнале ([`line_of`]): в самом ключе она была бы новой версией ключа,
//! которую прежние программы не прочли бы. Второй пробный ключ на тот же
//! ՀՎՀՀ — отказ, пока не назван [`AGAIN`] (предложение агента 2026-11-20:
//! иначе пробный продлевался бы без конца); у «Pro» без ИНН такого счёта нет —
//! такие ключи в журнале друг от друга не отличить. Ключ, оплаченный до конца
//! пробного, продлевает его `--renew`, как любой ключ того же тарифа (п. 3).
//!
//! ```text
//! kvartik-keygen pair <путь закрытого ключа>
//! kvartik-keygen issue --tin 00054321 --plan standard --until 2027-10-10 [--key <путь закрытого ключа>]
//! kvartik-keygen issue --tin 00054321 --plan standard --renew [--key <путь закрытого ключа>]
//! kvartik-keygen issue --tin 00054321 --plan standard --renew --after <ключ покупателя> [--key <путь закрытого ключа>]
//! kvartik-keygen issue --tin 00054321 --plan pro --seats 10 --until 2027-10-10 [--key <путь закрытого ключа>]
//! kvartik-keygen issue --plan pro --seats 100 --until 2027-11-18 [--key <путь закрытого ключа>]
//! kvartik-keygen issue --tin 00054321 --plan standard --trial [--key <путь закрытого ключа>]
//! ```

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signer, SigningKey};
use kvartik_core::license::{self, Key, KeyError, MAX_SEATS, PUBLIC_KEY_BYTES, Plan};
use kvartik_core::model::date::Date;
use kvartik_core::model::tin::Tin;
use kvartik_core::release::PRO_SEATS;

/// Папка закрытого ключа и журнала в домашнем каталоге автора. Любой путь
/// через неё hook агента не пропускает (`SECRET_DIRS` в
/// `.claude/hooks/guard.mjs`): переименовать — и там.
const FOLDER: &str = "kvartik-license";

/// Файл закрытого ключа в [`FOLDER`] — его создал `pair` 2026-10-27.
const SECRET: &str = "license.key";

/// Журнал выданных ключей — рядом с закрытым ключом: вне репозитория, как
/// и он. Это список ключей, выданных вручную; ключи сервера сайта (задача 90)
/// — в базе его заказов, и продление от них — флагом [`AFTER`]. Поля — через
/// табуляцию: в них её не бывает. Читать его текстовым редактором: Excel
/// срезал бы нули в начале ՀՎՀՀ.
const JOURNAL: &str = "issued.tsv";

/// Первая строка журнала.
const HEADER: &str = "выпущен\tՀՎՀՀ\tтариф\tпоследний день\tключ\n";

/// Флаги `issue` со значением — в этом порядке их раскладывает
/// [`Order::parse`].
const FLAGS: [&str; 6] = ["--tin", "--plan", "--until", "--key", "--seats", AFTER];

/// Флаг `issue` со значением, только с [`RENEW`]: действующий ключ покупателя,
/// который продлевают, — когда его нет в журнале (ключ сервера сайта).
const AFTER: &str = "--after";

/// Флаг `issue` без значения — продление по журналу вместо `--until`.
const RENEW: &str = "--renew";

/// Флаг `issue` без значения — пробный ключ (шапка модуля): последний день —
/// [`license::TRIAL_KEY_DAYS`]-й, считая день выдачи, а `--until` — не дальше.
const TRIAL: &str = "--trial";

/// Флаг `issue` без значения — второй пробный ключ на тот же ՀՎՀՀ: без него
/// это отказ.
const AGAIN: &str = "--again";

/// Пометка пробного ключа в столбце тарифа журнала ([`line_of`]).
const TRIAL_MARK: &str = "пробный";

/// Ереван — UTC+4 (шапка `model/date.rs` ядра), в секундах.
const YEREVAN: u64 = 4 * 3600;

/// Нулевой день времени Unix.
const EPOCH: Date = Date::new(1970, 1, 1).expect("1 января 1970 года в календаре есть");

const USAGE: &str = "использование:
  kvartik-keygen pair <путь закрытого ключа вне репозитория>
  kvartik-keygen issue --tin <ՀՎՀՀ> --plan standard|pro [--seats <N>] --until <ГГГГ-ММ-ДД> [--key <путь закрытого ключа>]
  kvartik-keygen issue --tin <ՀՎՀՀ> --plan standard|pro [--seats <N>] --renew [--after <ключ покупателя>] [--key <путь закрытого ключа>]
  kvartik-keygen issue --plan pro [--seats <N>] --until <ГГГГ-ММ-ДД> [--key <путь закрытого ключа>]
  kvartik-keygen issue [--tin <ՀՎՀՀ>] --plan standard|pro [--seats <N>] --trial [--until <ГГГГ-ММ-ДД>] [--again] [--key <путь закрытого ключа>]
--tin — у pro можно не называть: ключ без ИНН, подарком на пробу; продать — только на ИНН покупателя, продлить --renew — только ключ с ИНН
--renew — продление заранее (условия, п. 4.1): последний день — год после последнего дня самого долгого ключа того же тарифа на этот ՀՎՀՀ в журнале, пока тот ещё идёт
--after — с --renew: действующий ключ покупателя, которого нет в журнале (выдан сервером сайта при оплате картой), — подпись автора или сервера, тот же ՀՎՀՀ и тариф
--seats — только у pro: сколько ИП конторы открывает ключ, от 1 до 100; без него — сколько у продлённого ключа pro, иначе 10, как у тарифа на странице «Купить»
--trial — пробный ключ (условия, п. 3): до 30 дней, считая день выдачи, --until — не дальше; в журнале — с пометкой «пробный»; второй пробный на тот же ՀՎՀՀ — только с --again
закрытый ключ issue по умолчанию — license.key в папке kvartik-license домашнего каталога";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((command, [path])) if command == "pair" => pair(Path::new(path)),
        Some((command, flags)) if command == "issue" => issue_command(flags),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// Новая пара: закрытый ключ — файлом по `path`, открытый — на экран.
///
/// Файл не перезаписывается никогда: прежний закрытый ключ, затёртый
/// новым, — это все выданные ключи, которые больше нечем продлить. И не
/// ложится в рабочую копию: `.gitignore` закрывает только шаблоны `*.key`,
/// `*.pem`, `keys/` и `kvartik-license/`, а файл с другим именем `git add .`
/// унёс бы в историю (Правило 11).
fn pair(path: &Path) -> Result<(), String> {
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let folder = fs::canonicalize(folder)
        .map_err(|error| format!("папка {}: {error} (создайте её сами)", folder.display()))?;
    if inside(&folder, &workspace()?) {
        return Err(format!(
            "{} — внутри рабочей копии: закрытый ключ хранится вне репозитория",
            path.display()
        ));
    }

    let mut seed = [0_u8; ed25519_dalek::SECRET_KEY_LENGTH];
    getrandom::fill(&mut seed).map_err(|error| format!("случайность системы: {error}"))?;
    let key = SigningKey::from_bytes(&seed);
    let text = format!("{}\n", hex(&seed));
    seed.fill(0);

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| {
            format!(
                "{}: {error} (существующий ключ не перезаписывается)",
                path.display()
            )
        })?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("{}: {error}", path.display()))?;

    println!("Закрытый ключ записан: {}", path.display());
    println!("Сохраните его копию вне этой машины: без него ключей не продлить.");
    println!("Открытый ключ — для сборки:");
    println!("{}", hex(key.verifying_key().as_bytes()));
    Ok(())
}

/// Заказ ключа — флаги `issue`.
#[derive(Debug, PartialEq, Eq)]
struct Order {
    tin: Tin,
    plan: Plan,
    until: Until,
    /// Число мест ключа «Pro», названное флагом `--seats`; `None` — не
    /// названо ([`seats`]).
    seats: Option<u8>,
    /// Пробный ли ключ ([`TRIAL`]) и разрешён ли второй пробный на этот
    /// ՀՎՀՀ ([`AGAIN`]).
    trial: Trial,
    /// Закрытый ключ; `None` — [`SECRET`] в [`FOLDER`] домашнего каталога.
    key: Option<PathBuf>,
    /// Запись ключа покупателя, названного [`AFTER`]: подпись проверяет
    /// [`issue`] ([`named_key`]).
    after: Option<String>,
}

/// Пробный ли ключ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trial {
    /// Обычный — купленный или подарок.
    No,
    /// Пробный ([`TRIAL`]): первый на этот ՀՎՀՀ.
    First,
    /// Пробный, и пусть на этот ՀՎՀՀ уже выдавали пробный ([`AGAIN`]).
    Again,
}

/// Последний день срока, включительно.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Until {
    /// Назван флагом `--until`.
    Day(Date),
    /// [`RENEW`]: у продления самого долгого ключа на этот ՀՎՀՀ из журнала
    /// ([`renewal`]).
    Renew,
    /// У пробного ключа без `--until`: [`license::TRIAL_KEY_DAYS`]-й день,
    /// считая день выдачи.
    Trial,
}

impl Order {
    /// Флаги [`FLAGS`] в любом порядке, каждый со значением и не больше
    /// раза, [`RENEW`] без значения вместо `--until`, а [`TRIAL`] и [`AGAIN`] —
    /// тоже без значения; `--key` можно не называть. Ошибка — словами, с тем,
    /// что ввели.
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut values: [Option<&str>; FLAGS.len()] = [None; FLAGS.len()];
        let (mut renew, mut trial, mut again) = (false, false, false);
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            let switch = match flag.as_str() {
                RENEW => Some(&mut renew),
                TRIAL => Some(&mut trial),
                AGAIN => Some(&mut again),
                _ => None,
            };
            if let Some(switch) = switch {
                if std::mem::replace(switch, true) {
                    return Err(format!("{flag} — дважды"));
                }
                continue;
            }
            let Some(at) = FLAGS.iter().position(|known| known == flag) else {
                return Err(format!("{flag} — нет такого флага\n{USAGE}"));
            };
            let Some(value) = args.next() else {
                return Err(format!("{flag} — без значения\n{USAGE}"));
            };
            if values[at].replace(value).is_some() {
                return Err(format!("{flag} — дважды"));
            }
        }
        let missing = || format!("нужны --tin, --plan и --until, {RENEW} или {TRIAL}\n{USAGE}");
        let [tin, Some(plan), until, key, seats, after] = values else {
            return Err(missing());
        };
        let plan = match plan {
            "standard" => Plan::Standard,
            "pro" => Plan::Pro,
            _ => return Err(format!("--plan {plan}: тариф — standard или pro")),
        };
        // Без ИНН — только «Pro» и только новый ключ (шапка модуля).
        let tin = match (tin, plan) {
            (Some(license::NO_TIN), _) => {
                return Err(format!(
                    "--tin {}: это пометка ключа без ИНН — не называйте --tin у pro вовсе",
                    license::NO_TIN
                ));
            }
            (Some(tin), _) => {
                Tin::parse(tin).map_err(|_| format!("--tin {tin}: ՀՎՀՀ — восемь цифр"))?
            }
            (None, Plan::Standard) => {
                return Err(
                    "--tin: у standard ИНН обязателен — ключ открывает ИП своего ՀՎՀՀ".to_owned(),
                );
            }
            (None, Plan::Pro) if renew => {
                return Err(format!(
                    "{RENEW} без --tin: ключи без ИНН в журнале не отличить, назовите ИНН"
                ));
            }
            (None, Plan::Pro) if again => {
                return Err(format!(
                    "{AGAIN} без --tin: пробные ключи без ИНН не считаются, флаг не нужен"
                ));
            }
            (None, Plan::Pro) => Tin::parse(license::NO_TIN)
                .map_err(|_| "ИНН без номера не разобрался".to_owned())?,
        };
        let seats = match (seats, plan) {
            (None, _) => None,
            (Some(seats), Plan::Standard) => {
                return Err(format!("--seats {seats}: места — только у pro, «Стандарт» открывает ИП своего ՀՎՀՀ"));
            }
            (Some(text), Plan::Pro) => Some(
                text.parse::<u8>()
                    .ok()
                    .filter(|&seats| seats > 0 && seats <= MAX_SEATS)
                    .ok_or_else(|| format!("--seats {text}: мест — от 1 до {MAX_SEATS}, столько бывает у ключа «Pro»"))?,
            ),
        };
        let trial = match (trial, again) {
            (false, false) => Trial::No,
            (true, false) => Trial::First,
            (true, true) => Trial::Again,
            (false, true) => {
                return Err(format!(
                    "{AGAIN} — только с {TRIAL}: это второй пробный ключ"
                ));
            }
        };
        if after.is_some() && !renew {
            return Err(format!(
                "{AFTER} — только с {RENEW}: это ключ, который продлевают"
            ));
        }
        let until = match (until, renew, trial) {
            (_, true, Trial::First | Trial::Again) => {
                return Err(format!(
                    "{RENEW} и {TRIAL} — что-то одно: пробный ключ не продлевается, а выдаётся"
                ));
            }
            (Some(until), false, _) => Until::Day(Date::from_iso(until).ok_or_else(|| {
                format!("--until {until}: последний день срока — ГГГГ-ММ-ДД, например 2027-10-10")
            })?),
            (None, true, Trial::No) => Until::Renew,
            (Some(_), true, Trial::No) => {
                return Err(format!(
                    "--until и {RENEW} — что-то одно: продление считает последний день само"
                ));
            }
            (None, false, Trial::First | Trial::Again) => Until::Trial,
            (None, false, Trial::No) => return Err(missing()),
        };
        Ok(Self {
            tin,
            plan,
            until,
            seats,
            trial,
            key: key.map(PathBuf::from),
            after: after.map(str::to_owned),
        })
    }
}

/// Число мест ключа по заказу `order`: у «Стандарта» — нет; у «Pro» —
/// названное `--seats`, а нет — сколько у продлённого им ключа «Pro»
/// `renewed`: забытый флаг иначе отнял бы у покупателя места; иначе —
/// [`PRO_SEATS`], сколько у тарифа на странице «Купить».
fn seats(order: &Order, renewed: Option<&Key>) -> Option<u8> {
    match order.plan {
        Plan::Standard => None,
        Plan::Pro => order
            .seats
            .or_else(|| renewed.and_then(Key::seats))
            .or(Some(PRO_SEATS)),
    }
}

/// `issue`: ключ — на экран, когда он уже в журнале.
fn issue_command(flags: &[String]) -> Result<(), String> {
    let order = Order::parse(flags)?;
    let secret = match &order.key {
        Some(path) => path.clone(),
        None => std::env::home_dir()
            .map(|home| home.join(FOLDER).join(SECRET))
            .filter(|path| path.exists())
            .ok_or("закрытого ключа нет в папке kvartik-license домашнего каталога: назовите его флагом --key")?,
    };
    let Issued { key, renewed } = issue(
        &order,
        &secret,
        &license::PUBLIC_KEY,
        today(SystemTime::now())?,
    )?;
    if let Some(renewed) = renewed {
        // Дни самого продления, а не ключа от дня выдачи: ниже ключ считается
        // со дня выпуска, и при продлении заранее их больше года.
        println!(
            "Продлён ключ на ՀՎՀՀ {}, тариф {}, выпущенный {}, с последним днём {}: новый считается со дня после него, по {} — {} дн. (условия, п. 4.1).",
            renewed.tin().as_str(),
            plan_column(&renewed),
            renewed.issued().iso(),
            renewed.until().iso(),
            key.until().iso(),
            key.until().days_since(renewed.until()),
        );
        // Ключи сервера сайта журнал не видит (задача 90): если покупатель
        // платил картой, его идущий ключ мог быть дольше найденного.
        if order.after.is_none() {
            println!(
                "Ключи, выданные сервером сайта при оплате картой, журнал не видит: если у покупателя такой есть                  и он кончается позже {}, выпустите заново с {AFTER} <его ключ>.",
                renewed.until().iso()
            );
        }
        println!();
    }
    let holder = if key.without_tin() {
        "без ИНН".to_owned()
    } else {
        format!("на ՀՎՀՀ {}", key.tin().as_str())
    };
    let kind = if order.trial == Trial::No {
        "Ключ"
    } else {
        "Пробный ключ"
    };
    println!(
        "{kind} {holder}, тариф {}, выпущен {}, последний день — {} ({} дн.):",
        plan_column(&key),
        key.issued().iso(),
        key.until().iso(),
        key.until().days_since(key.issued()) + 1,
    );
    if let Some(seats) = key.seats() {
        println!("Мест: {seats} — столько ИП конторы по дню добавления открывает ключ.");
    }
    println!();
    println!("{}", key.text());
    println!();
    println!(
        "Записан в журнал {}.",
        secret.with_file_name(JOURNAL).display()
    );
    Ok(())
}

/// Выпущенный ключ и, у продления, тот, который он продлил.
#[derive(Debug)]
struct Issued {
    key: Key,
    renewed: Option<Key>,
}

/// Ключ по заказу `order` с днём выпуска `today`, подписанный закрытым
/// ключом из файла `secret` и проверенный открытым `public`, — уже строкой
/// в журнале рядом с `secret`. Ключ, которого нет в журнале, к человеку не
/// уходит: журнал — единственный список выданного. У продления последний
/// день — по тому же журналу ([`renewal`]).
fn issue(
    order: &Order,
    secret: &Path,
    public: &[u8; PUBLIC_KEY_BYTES],
    today: Date,
) -> Result<Issued, String> {
    let signing = signing_key(secret)?;
    let journal = secret.with_file_name(JOURNAL);
    let (until, renewed) = match order.until {
        Until::Day(until) => (until, None),
        Until::Renew => {
            let after = order
                .after
                .as_deref()
                .map(|text| named_key(text, &order.tin, order.plan, public))
                .transpose()?;
            let (renewed, until) = renewal(
                &journal,
                &order.tin,
                order.plan,
                public,
                today,
                after.as_ref(),
            )?;
            (until, Some(renewed))
        }
        Until::Trial => (trial_last(today)?, None),
    };
    let trial = order.trial != Trial::No;
    if trial {
        let last = trial_last(today)?;
        if until > last {
            return Err(format!(
                "--until {}: пробный ключ — не дальше {} ({} дн., считая день выдачи; условия, п. 3)",
                until.iso(),
                last.iso(),
                license::TRIAL_KEY_DAYS
            ));
        }
        if order.trial == Trial::First && order.tin.as_str() != license::NO_TIN {
            given_trial(&journal, &order.tin, public)?;
        }
    }
    let seats = seats(order, renewed.as_ref());
    let key = sign(
        &signing, public, &order.tin, order.plan, today, until, seats,
    )?;
    record(&journal, &key, trial)?;
    Ok(Issued { key, renewed })
}

/// Последний день пробного ключа, выданного `today`: [`license::TRIAL_KEY_DAYS`]-й,
/// считая день выдачи.
fn trial_last(today: Date) -> Result<Date, String> {
    today
        .add_days(license::TRIAL_KEY_DAYS - 1)
        .ok_or_else(|| format!("{} — у края календаря", today.iso()))
}

/// Второй пробный ключ на `tin` — отказ, пока не назван [`AGAIN`]: в журнале
/// `path` пробный на этот ՀՎՀՀ уже есть. Журнала нет — пробных и не
/// выдавали; строка, которой выпуск не писал, — отказ с её номером, как
/// у продления: пропущенной могла быть строка того пробного.
fn given_trial(path: &Path, tin: &Tin, public: &[u8; PUBLIC_KEY_BYTES]) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("журнал {}: {error}", path.display())),
    };
    let rows = rows(&text, public)
        .map_err(|problem| format!("журнал {}: {problem} — поправьте её", path.display()))?;
    match rows.iter().find(|row| row.trial && row.key.tin() == tin) {
        Some(row) => Err(format!(
            "пробный ключ на ՀՎՀՀ {} уже выдан {}, по {}: второй — только с {AGAIN}",
            tin.as_str(),
            row.key.issued().iso(),
            row.key.until().iso()
        )),
        None => Ok(()),
    }
}

/// Закрытый ключ из файла `path` — такого, какой пишет `pair`. Файл внутри
/// рабочей копии не читается: ключ там — уже беда (`git add .` унёс бы его
/// в историю), и программа говорит это, а не работает с ним молча.
fn signing_key(path: &Path) -> Result<SigningKey, String> {
    let file = fs::canonicalize(path)
        .map_err(|error| format!("закрытый ключ {}: {error}", path.display()))?;
    if inside(&file, &workspace()?) {
        return Err(format!(
            "{} — внутри рабочей копии: перенесите закрытый ключ вне репозитория",
            path.display()
        ));
    }
    let mut text =
        fs::read(&file).map_err(|error| format!("закрытый ключ {}: {error}", path.display()))?;
    let seed = seed(&text);
    text.fill(0);
    let mut seed = seed.ok_or_else(|| {
        format!(
            "{}: не закрытый ключ — в файле ждали 64 шестнадцатеричных знака, как пишет pair",
            path.display()
        )
    })?;
    let key = SigningKey::from_bytes(&seed);
    seed.fill(0);
    Ok(key)
}

/// Семя из текста файла: 64 шестнадцатеричных знака, пробелы и переводы
/// строки по краям не важны. `None` — не так.
fn seed(text: &[u8]) -> Option<[u8; ed25519_dalek::SECRET_KEY_LENGTH]> {
    let text = text.trim_ascii();
    let mut seed = [0_u8; ed25519_dalek::SECRET_KEY_LENGTH];
    if text.len() != seed.len() * 2 {
        return None;
    }
    let digit = |letter: u8| char::from(letter).to_digit(16);
    for (byte, &[high, low]) in seed.iter_mut().zip(text.as_chunks::<2>().0) {
        *byte = u8::try_from(digit(high)? << 4 | digit(low)?).ok()?;
    }
    Some(seed)
}

/// Ключ на `tin` с тарифом `plan`, днём выпуска `issued`, последним днём
/// `until` и числом мест `seats` (у «Pro» — версия 2), подписанный `signing`.
///
/// Закрытый ключ не от пары `public` — отказ: подписанный им ключ окно
/// назвало бы подделкой. Подписанный проверяется так же, как его проверит
/// окно (`Key::read` открытым ключом сборки), и годится, только если
/// прочитался тем же ключом.
fn sign(
    signing: &SigningKey,
    public: &[u8; PUBLIC_KEY_BYTES],
    tin: &Tin,
    plan: Plan,
    issued: Date,
    until: Date,
    seats: Option<u8>,
) -> Result<Key, String> {
    let own = signing.verifying_key().to_bytes();
    if own != *public {
        return Err(format!(
            "закрытый ключ не от этой сборки: его открытый — {}, а в программе — {}",
            hex(&own),
            hex(public)
        ));
    }
    let message = Key::message(tin, plan, issued, until, seats);
    let signature = signing.sign(&message).to_bytes();
    let key = Key::signed(tin.clone(), plan, issued, until, seats, signature).map_err(|_| {
        if issued > until {
            format!(
                "последний день срока {} раньше дня выпуска {}",
                until.iso(),
                issued.iso()
            )
        } else {
            format!(
                "мест {seats:?} у тарифа {}: так ключ не пишется",
                plan_word(plan)
            )
        }
    })?;
    match Key::read(&key.text(), &[*public]) {
        Ok(read) if read == key => Ok(key),
        _ => Err("выпущенный ключ не прошёл проверку окна — не отправляйте его".to_owned()),
    }
}

/// Продление (`--renew`; условия, п. 4.1): самый долгий ключ тарифа `plan`
/// на `tin` в журнале `path` и последний день ключа, который его продлевает, —
/// [`year_after`] его последнего дня. Продлевается только идущий ключ: срок
/// ключа, оплаченного после конца действующего, — со дня выдачи, и его
/// называет `--until`. Поэтому кончившийся раньше `today` ключ — отказ,
/// как и ՀՎՀՀ без ключей, и журнал при отказе не меняется.
///
/// Тариф — тот же, что у заказа (задача 38): «Pro» конторы и «Стандарт» ИП
/// открывают разное, и у бухгалтера с ключом «Стандарт» своего ИП и ключом
/// «Pro» на тот же ՀՎՀՀ продление одного не должно считаться от другого.
/// О продлении «Pro» условия молчат: их пункт 4.1 написан для «Стандарта».
///
/// Журнала нет — отказ своими словами, а не «ключей нет»: рядом с копией
/// закрытого ключа, которую `pair` велит хранить вне машины, журнала
/// и не бывает, а «со дня выдачи» отняло бы у покупателя остаток
/// действующего ключа (ревью задачи 97).
///
/// Ключ покупателя `after` ([`AFTER`], [`named_key`]) — ещё один кандидат
/// рядом с журналом: ключи сервера сайта в журнал не попадают (задача 90),
/// и без него ручное продление после покупки картой перекрыло бы идущий ключ
/// сервера (ревью сессии 2). С ним и журнала может не быть.
fn renewal(
    path: &Path,
    tin: &Tin,
    plan: Plan,
    public: &[u8; PUBLIC_KEY_BYTES],
    today: Date,
    after: Option<&Key>,
) -> Result<(Key, Date), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound && after.is_some() => None,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err(format!(
                "журнала {} нет — тот ли закрытый ключ назван? --renew считает по журналу рядом с ключом, \
                 которым выпускали ключи; если их ещё не выпускали, новый — со дня выдачи: назовите --until",
                path.display()
            ));
        }
        Err(error) => return Err(format!("журнал {}: {error}", path.display())),
    };
    let keys = match text {
        Some(text) => journal(&text, public).map_err(|problem| {
            format!(
                "журнал {}: {problem} — поправьте её или назовите --until",
                path.display()
            )
        })?,
        None => Vec::new(),
    };
    let on_tin: Vec<Key> = keys
        .into_iter()
        .filter(|key| key.tin() == tin)
        .chain(after.cloned())
        .collect();
    if on_tin.is_empty() {
        return Err(format!(
            "в журнале {} ключей на ՀՎՀՀ {} нет: срок нового ключа — со дня выдачи, назовите --until; \
             ключ, выданный сервером сайта при оплате картой, журнал не видит — назовите его {AFTER}",
            path.display(),
            tin.as_str()
        ));
    }
    let Some(last) = on_tin
        .into_iter()
        .filter(|key| key.plan() == plan)
        .max_by_key(Key::until)
    else {
        return Err(format!(
            "в журнале {} на ՀՎՀՀ {} нет ключей тарифа {}: продлевается ключ того же тарифа, а новый — со дня выдачи, назовите --until",
            path.display(),
            tin.as_str(),
            plan_word(plan)
        ));
    };
    let until = year_after(last.until())
        .ok_or_else(|| format!("последний день {} — у края календаря", last.until().iso()))?;
    if last.until() < today {
        return Err(format!(
            "ключ на ՀՎՀՀ {} кончился {}: продлевается только идущий. Если новый оплачен до конца того дня, \
             срок — со дня после него: --until {} (условия, п. 4.1), иначе — со дня выдачи: назовите --until; \
             если у покупателя идёт ключ, выданный сервером сайта, — назовите его {AFTER}",
            tin.as_str(),
            last.until().iso(),
            until.iso()
        ));
    }
    Ok((last, until))
}

/// Ключ покупателя `text`, названный [`AFTER`], — тот, который продлевают:
/// подпись автора (`public`) или сервера сайта (`license::SERVER_KEY`), тот же
/// ՀՎՀՀ `tin` и тариф `plan`, что у заказа. Ключ пары проб тестового шлюза
/// сюда не пройдёт: её открытого ключа в программе нет.
fn named_key(
    text: &str,
    tin: &Tin,
    plan: Plan,
    public: &[u8; PUBLIC_KEY_BYTES],
) -> Result<Key, String> {
    let mut signers = vec![*public];
    signers.extend(license::SERVER_KEY);
    let key = Key::read(text, &signers).map_err(|error| {
        let why = match error {
            KeyError::Malformed => "не ключ — скопируйте ключ целиком",
            KeyError::Newer => "ключ для программы новее этой",
            KeyError::Forged => "подпись не автора и не сервера сайта — или опечатка",
        };
        format!("{AFTER}: {why}")
    })?;
    if key.tin() != tin || key.plan() != plan {
        return Err(format!(
            "{AFTER}: ключ на ՀՎՀՀ {} тарифа {}, а продлевают ключ на {} тарифа {}",
            key.tin().as_str(),
            plan_word(key.plan()),
            tin.as_str(),
            plan_word(plan)
        ));
    }
    Ok(key)
}

/// Ключи журнала `text` ([`rows`]) — пробные тоже: ключ, оплаченный до конца
/// пробного, продлевает его, как любой ключ того же тарифа (условия, п. 3).
fn journal(text: &str, public: &[u8; PUBLIC_KEY_BYTES]) -> Result<Vec<Key>, String> {
    Ok(rows(text, public)?.into_iter().map(|row| row.key).collect())
}

/// Строка журнала: ключ и пробный ли он ([`line_of`]).
#[derive(Debug, PartialEq, Eq)]
struct Row {
    key: Key,
    trial: bool,
}

/// Строки журнала `text` — те, что пишет [`record`], — с ключами, подписанными
/// парой `public`. Строка не такая, какой её пишет выпуск, — правленная
/// рукой, пересохранённая Excel без нулей ՀՎՀՀ, ключ другой пары, — отказ
/// с её номером, а не пропуск: пропущенной могла быть строка самого долгого
/// ключа, и продление вышло бы короче оплаченного. Пустые строки и пробелы
/// в конце строк ключа не спрячут, а BOM и переводы строки Windows оставил
/// бы Блокнот, — их журнал прощает.
fn rows(text: &str, public: &[u8; PUBLIC_KEY_BYTES]) -> Result<Vec<Row>, String> {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut rows = text.lines().enumerate();
    if let Some((_, first)) = rows.next()
        && first.trim_end() != HEADER.trim_end()
    {
        return Err("первая строка — не заголовки журнала".to_owned());
    }
    let mut found = Vec::new();
    for (at, row) in rows {
        let row = row.trim_end();
        if row.is_empty() {
            continue;
        }
        let read = row
            .rsplit('\t')
            .next()
            .and_then(|text| Key::read(text, &[*public]).ok())
            .and_then(|key| {
                let trial = [false, true]
                    .into_iter()
                    .find(|&trial| line_of(&key, trial).trim_end() == row)?;
                Some(Row { key, trial })
            })
            .ok_or_else(|| format!("строка {} — не та, что пишет выпуск", at + 1))?;
        found.push(read);
    }
    Ok(found)
}

/// Последний день ключа, продлевающего ключ с последним днём `last`, —
/// счётом ядра (`license::renewal_last`, условия, п. 4.1): тем же, что у
/// сервера сайта (задача 90), — иначе ключи сервера и ручные продлевались бы
/// по-разному. Почему «последний день плюс год», а не «год со дня после
/// и минус день», — там же. `None` — за краем календаря.
const fn year_after(last: Date) -> Option<Date> {
    license::renewal_last(last)
}

/// Строка ключа `key`, пробного ли (`trial`), — в конец журнала `path`;
/// журнал, которого ещё нет, начинается заголовками. Успех — только когда
/// строка легла на диск.
fn record(path: &Path, key: &Key, trial: bool) -> Result<(), String> {
    let failed =
        |error: std::io::Error| format!("журнал {}: {error} — ключ не выпущен", path.display());
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(failed)?;
    let mut text = String::new();
    if file.metadata().map_err(failed)?.len() == 0 {
        text.push_str(HEADER);
    }
    text.push_str(&line_of(key, trial));
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(failed)
}

/// Строка журнала обычного ключа ([`line_of`]).
#[cfg(test)]
fn line(key: &Key) -> String {
    line_of(key, false)
}

/// Строка журнала: день выпуска, ՀՎՀՀ, тариф, последний день и ключ, а у
/// пробного (`trial`) — в столбце тарифа ещё и [`TRIAL_MARK`] через пробел:
/// `standard пробный`. Нового столбца нет по той же причине, что у мест
/// ([`plan_column`]): журнал с ним не прочёл бы строк, выпущенных раньше.
fn line_of(key: &Key, trial: bool) -> String {
    let plan = if trial {
        format!("{} {TRIAL_MARK}", plan_column(key))
    } else {
        plan_column(key)
    };
    format!(
        "{}\t{}\t{plan}\t{}\t{}\n",
        key.issued().iso(),
        key.tin().as_str(),
        key.until().iso(),
        key.text()
    )
}

/// Тариф в журнале: словом флага `--plan`, а у «Pro» версии 2 — и с числом
/// мест: `pro:30`. Столбца для мест нет: журнал с новым столбцом не прочли бы
/// строки, выпущенные раньше, — первая строка журнала у них прежняя. У «Pro»
/// версии 1 мест в ключе нет, и строка у него та же, что раньше.
fn plan_column(key: &Key) -> String {
    match (key.plan(), key.version(), key.seats()) {
        (Plan::Pro, 2, Some(seats)) => format!("{}:{seats}", plan_word(Plan::Pro)),
        (plan, ..) => plan_word(plan).to_owned(),
    }
}

/// Тариф — словом флага `--plan`.
const fn plan_word(plan: Plan) -> &'static str {
    match plan {
        Plan::Standard => "standard",
        Plan::Pro => "pro",
    }
}

/// День выпуска — сегодня в Ереване: по UTC ключ, выпущенный до четырёх
/// утра, был бы вчерашним (шапка `model/date.rs` ядра).
fn today(now: SystemTime) -> Result<Date, String> {
    let wrong = || "часы машины: день выпуска не узнать".to_owned();
    let seconds = now
        .duration_since(UNIX_EPOCH)
        .map_err(|_| wrong())?
        .as_secs();
    let days = i32::try_from((seconds + YEREVAN) / 86_400).map_err(|_| wrong())?;
    EPOCH.add_days(days).ok_or_else(wrong)
}

/// Корень рабочей копии — на два уровня выше этого крейта.
fn workspace() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    fs::canonicalize(&root).map_err(|error| format!("рабочая копия {}: {error}", root.display()))
}

/// Лежит ли `path` внутри `root`. Без учёта регистра: на Windows
/// `C:\Dev` и `c:\dev` — одна папка.
fn inside(path: &Path, root: &Path) -> bool {
    let lower = |path: &Path| path.to_string_lossy().to_lowercase();
    let (path, root) = (lower(path), lower(root));
    path == root
        || path
            .strip_prefix(&root)
            .is_some_and(|rest| rest.starts_with(['\\', '/']))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Закрытый ключ проб — тот же, что у тестов ядра (`license/tests.rs`).
    /// Не авторский: им подписаны только ключи тестов.
    const SEED: [u8; 32] = [7; 32];

    fn signer() -> SigningKey {
        SigningKey::from_bytes(&SEED)
    }

    fn public() -> [u8; PUBLIC_KEY_BYTES] {
        signer().verifying_key().to_bytes()
    }

    fn day(text: &str) -> Date {
        Date::from_iso(text).expect("в тесте — существующая дата")
    }

    fn tin(text: &str) -> Tin {
        Tin::parse(text).expect("в тесте — годный ՀՎՀՀ")
    }

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    fn order(until: &str) -> Order {
        Order::parse(&args(&format!(
            "--tin 00054321 --plan standard --until {until}"
        )))
        .expect("годный заказ")
    }

    /// Продление ключа на `tin` — флагом, как его закажет человек.
    fn renew(tin: &str) -> Order {
        Order::parse(&args(&format!("--tin {tin} --plan standard --renew"))).expect("годный заказ")
    }

    /// Своя временная папка теста `name` — тесты идут потоками одного
    /// процесса — и в ней файл ключа проб, такой, какой пишет `pair`.
    fn folder(name: &str) -> (PathBuf, PathBuf) {
        let folder =
            std::env::temp_dir().join(format!("kvartik-keygen-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("временная папка");
        let secret = folder.join("seed.txt");
        fs::write(&secret, format!("{}\n", hex(&SEED))).expect("файл ключа проб");
        (folder, secret)
    }

    /// Папка рабочей копии и вложенные в неё — внутри, соседняя с похожим
    /// именем — нет.
    #[test]
    fn inside_knows_the_working_copy() {
        let root = Path::new(r"C:\dev\kvartik");
        assert!(inside(Path::new(r"C:\dev\kvartik"), root));
        assert!(inside(Path::new(r"c:\DEV\kvartik\crates"), root));
        assert!(!inside(Path::new(r"C:\dev\kvartik-keys"), root));
        assert!(!inside(Path::new(r"C:\Users\author\kvartik"), root));
    }

    /// Флаги — в любом порядке, `--key` можно не называть, а `--renew` —
    /// без значения и вместо `--until`; неизвестный, повторённый, без
    /// значения, без нужного, оба срока сразу и негодное значение — отказ.
    #[test]
    fn order_reads_flags() {
        let full = Order::parse(&args(
            "--until 2027-10-10 --key D:/flash/seed.txt --plan pro --seats 12 --tin 00054321",
        ));
        assert_eq!(
            full,
            Ok(Order {
                tin: tin("00054321"),
                plan: Plan::Pro,
                until: Until::Day(day("2027-10-10")),
                seats: Some(12),
                trial: Trial::No,
                key: Some(PathBuf::from("D:/flash/seed.txt")),
                after: None,
            })
        );
        assert_eq!(
            Order::parse(&args("--tin 00054321 --plan standard --until 2027-10-10")),
            Ok(Order {
                tin: tin("00054321"),
                plan: Plan::Standard,
                until: Until::Day(day("2027-10-10")),
                seats: None,
                trial: Trial::No,
                key: None,
                after: None,
            })
        );
        assert_eq!(
            Order::parse(&args(
                "--tin 00054321 --renew --key D:/flash/seed.txt --plan standard"
            )),
            Ok(Order {
                tin: tin("00054321"),
                plan: Plan::Standard,
                until: Until::Renew,
                seats: None,
                trial: Trial::No,
                key: Some(PathBuf::from("D:/flash/seed.txt")),
                after: None,
            })
        );
        assert_eq!(
            Order::parse(&args(&format!(
                "--tin 00054321 --plan pro --seats {MAX_SEATS} --renew"
            )))
            .map(|order| order.seats),
            Ok(Some(100))
        );
        // «Pro» без ИНН — подарок на пробу: в ключе восемь нулей (решение
        // человека 2026-11-18).
        assert_eq!(
            Order::parse(&args("--plan pro --seats 100 --until 2027-11-18")),
            Ok(Order {
                tin: tin(license::NO_TIN),
                plan: Plan::Pro,
                until: Until::Day(day("2027-11-18")),
                seats: Some(100),
                trial: Trial::No,
                key: None,
                after: None,
            })
        );
        assert!(
            USAGE.contains(&format!("от 1 до {MAX_SEATS}")),
            "в подсказке — не тот предел мест"
        );
        assert!(
            USAGE.contains(&format!("иначе {PRO_SEATS},")),
            "в подсказке — не то число мест по умолчанию"
        );
        let mut accepted = Vec::new();
        for line in [
            "--tin 00054321 --plan standard",
            "--tin 00054321 --plan standard --until 2027-10-10 --tin 00054321",
            "--tin 00054321 --plan standard --until 2027-10-10 --days 365",
            "--tin 00054321 --plan standard --until",
            "--tin 0005432 --plan standard --until 2027-10-10",
            "--tin 00054321 --plan gold --until 2027-10-10",
            "--tin 00054321 --plan standard --until 2027-02-30",
            "--tin 00054321 --plan standard --until 10.10.2027",
            "--tin 00054321 --plan standard --until 2027-10-10 --renew",
            "--renew --tin 00054321 --plan standard --renew",
            "--tin 00054321 --plan standard --renew 2027-10-10",
            "--tin 00054321 --renew",
            "--tin 00054321 --plan standard --seats 5 --until 2027-10-10",
            "--tin 00054321 --plan pro --seats 0 --until 2027-10-10",
            "--tin 00054321 --plan pro --seats 101 --until 2027-10-10",
            "--tin 00054321 --plan pro --seats 300 --until 2027-10-10",
            "--tin 00054321 --plan pro --seats тридцать --until 2027-10-10",
            "--tin 00054321 --plan pro --seats 30 --seats 30 --until 2027-10-10",
            "--tin 00054321 --plan pro --until 2027-10-10 --seats",
            // Без ИНН — только новый ключ «Pro», и нули флагом не называют.
            "--plan standard --until 2027-10-10",
            "--plan pro --renew",
            "--tin 00000000 --plan pro --until 2027-10-10",
            "--tin 00000000 --plan standard --until 2027-10-10",
        ] {
            if Order::parse(&args(line)).is_ok() {
                accepted.push(line);
            }
        }
        assert!(accepted.is_empty(), "приняты негодные флаги: {accepted:#?}");
    }

    /// Ключ, подписанный своей парой, окно читает тем же открытым ключом,
    /// с теми же полями; закрытый ключ другой пары — отказ: такой ключ окно
    /// назвало бы подделкой. Ключ проб — не пара сборки (тест ядра
    /// `the_author_key_is_a_real_point`).
    #[test]
    fn signs_only_with_the_pair_of_the_build() {
        let (owner, issued, until) = (tin("00054321"), day("2026-10-27"), day("2027-10-10"));
        let key = sign(
            &signer(),
            &public(),
            &owner,
            Plan::Standard,
            issued,
            until,
            None,
        )
        .expect("своя пара");
        assert_eq!(Key::read(&key.text(), &[public()]), Ok(key.clone()));
        assert_eq!(
            (
                key.tin().as_str(),
                key.plan(),
                key.issued(),
                key.until(),
                key.version()
            ),
            ("00054321", Plan::Standard, issued, until, 1)
        );
        let pro = sign(
            &signer(),
            &public(),
            &owner,
            Plan::Pro,
            issued,
            until,
            Some(12),
        )
        .expect("своя пара");
        assert_eq!(Key::read(&pro.text(), &[public()]), Ok(pro.clone()));
        assert_eq!(
            (pro.plan(), pro.seats(), pro.version()),
            (Plan::Pro, Some(12), 2)
        );
        let other = sign(
            &signer(),
            &license::PUBLIC_KEY,
            &owner,
            Plan::Standard,
            issued,
            until,
            None,
        );
        assert!(
            other
                .as_ref()
                .is_err_and(|error| error.contains("не от этой сборки")),
            "чужая пара: {other:?}"
        );
    }

    /// Срок — с дня выпуска: ключ на один день есть, а кончившийся раньше
    /// выпуска — нет.
    #[test]
    fn until_is_not_before_issue() {
        let (owner, issued) = (tin("00054321"), day("2026-10-27"));
        assert!(
            sign(
                &signer(),
                &public(),
                &owner,
                Plan::Standard,
                issued,
                issued,
                None
            )
            .is_ok()
        );
        let late = sign(
            &signer(),
            &public(),
            &owner,
            Plan::Standard,
            issued,
            day("2026-10-26"),
            None,
        );
        assert!(
            late.as_ref()
                .is_err_and(|error| error.contains("раньше дня выпуска")),
            "{late:?}"
        );
        let seated = sign(
            &signer(),
            &public(),
            &owner,
            Plan::Standard,
            issued,
            issued,
            Some(5),
        );
        assert!(
            seated
                .as_ref()
                .is_err_and(|error| error.contains("так ключ не пишется")),
            "{seated:?}"
        );
    }

    /// Семя читается так, как его пишет `pair`: 64 знака и перевод строки —
    /// и с переводом строки Windows и большими буквами; не та длина и чужой
    /// знак — не ключ.
    #[test]
    fn seed_reads_what_pair_writes() {
        let text = format!("{}\n", hex(&SEED));
        assert_eq!(seed(text.as_bytes()), Some(SEED));
        assert_eq!(
            seed(format!("{}\r\n", hex(&SEED).to_uppercase()).as_bytes()),
            Some(SEED)
        );
        let mut accepted = Vec::new();
        for bad in [
            text[..62].to_owned(),
            format!("{}0\n", hex(&SEED)),
            text.replace('7', "g"),
            String::new(),
        ] {
            if seed(bad.as_bytes()).is_some() {
                accepted.push(bad);
            }
        }
        assert!(accepted.is_empty(), "приняты не ключи: {accepted:?}");
    }

    /// День выпуска — по Еревану, UTC+4: полночь 27 октября 2026 года
    /// в Ереване — 20:00 26-го по UTC, 1 793 044 800 с от 1970 года (число
    /// посчитано вне программы).
    #[test]
    fn today_is_the_day_in_yerevan() {
        let at = |seconds: u64| today(UNIX_EPOCH + Duration::from_secs(seconds));
        assert_eq!(at(1_793_044_800), Ok(day("2026-10-27")));
        assert_eq!(at(1_793_044_799), Ok(day("2026-10-26")));
        assert_eq!(at(0), Ok(day("1970-01-01")));
    }

    /// Закрытый ключ внутри рабочей копии не читается — и отказ раньше
    /// разбора файла: `Cargo.toml` — не ключ, но слова — о месте.
    #[test]
    fn no_secret_inside_the_working_copy() {
        let inner = workspace().expect("рабочая копия").join("Cargo.toml");
        let refused = signing_key(&inner).map(|_| ());
        assert!(
            refused
                .as_ref()
                .is_err_and(|error| error.contains("внутри рабочей копии")),
            "{refused:?}"
        );
    }

    /// Выпуск — по файлу, который пишет `pair`: журнал рядом с ним
    /// начинается заголовками, каждый ключ — строкой в конец, а ключ чужой
    /// пары в журнал не ложится. «Pro» без `--seats` — на `PRO_SEATS` мест,
    /// версией 2, и в журнале — с числом мест.
    #[test]
    fn issue_keeps_the_journal_next_to_the_secret() {
        let (folder, secret) = folder("journal");
        let (standard, issued) = (order("2027-10-10"), day("2026-10-27"));
        let pro = Order {
            plan: Plan::Pro,
            ..order("2027-12-31")
        };
        let first = issue(&standard, &secret, &public(), issued);
        let second = issue(&pro, &secret, &public(), issued);
        let other = issue(&standard, &secret, &license::PUBLIC_KEY, issued);
        let journal = fs::read_to_string(folder.join(JOURNAL));
        // Убрать до проверок: упавшая проверка оставила бы папку.
        let _ = fs::remove_dir_all(&folder);

        let (first, second) = (
            first.expect("своя пара").key,
            second.expect("своя пара").key,
        );
        assert!(other.is_err(), "ключ чужой пары: {other:?}");
        assert_eq!((second.version(), second.seats()), (2, Some(PRO_SEATS)));
        assert_eq!(
            journal.expect("журнал"),
            format!(
                "выпущен\tՀՎՀՀ\tтариф\tпоследний день\tключ\n\
                 2026-10-27\t00054321\tstandard\t2027-10-10\t{}\n\
                 2026-10-27\t00054321\tpro:{PRO_SEATS}\t2027-12-31\t{}\n",
                first.text(),
                second.text()
            )
        );
    }

    /// Пробный ключ (задача 113): без `--until` — по 30-й день, считая день
    /// выдачи, а `--until` с ним — не дальше; в журнале — с пометкой, и второй
    /// пробный на тот же ՀՎՀՀ — отказ, пока не назван `--again`, а журнал при
    /// отказе не тронут. Обычный ключ и пробный на другой ՀՎՀՀ первому пробному
    /// не мешают, а «Pro» без ИНН пробным выдаётся сколько угодно раз. Ключ,
    /// оплаченный до конца пробного, продлевает его (условия, п. 3).
    #[test]
    fn a_trial_key_is_short_marked_and_given_once() {
        let (folder, secret) = folder("trial");
        let issued = day("2026-11-21");
        let trial = |line: &str| Order::parse(&args(line)).expect("годный заказ");
        let paid = issue(&order("2027-11-20"), &secret, &public(), day("2026-11-01"));
        let first = issue(
            &trial("--tin 07654321 --plan standard --trial"),
            &secret,
            &public(),
            issued,
        );
        let long = issue(
            &trial("--tin 00012345 --plan standard --trial --until 2026-12-21"),
            &secret,
            &public(),
            issued,
        );
        let short = issue(
            &trial("--tin 00012345 --plan standard --trial --until 2026-11-30"),
            &secret,
            &public(),
            issued,
        );
        let second = issue(
            &trial("--tin 07654321 --plan standard --trial"),
            &secret,
            &public(),
            day("2026-12-25"),
        );
        let refused = fs::read_to_string(folder.join(JOURNAL)).unwrap_or_default();
        let again = issue(
            &trial("--tin 07654321 --plan standard --trial --again"),
            &secret,
            &public(),
            day("2026-12-25"),
        );
        let gift = issue(&trial("--plan pro --trial"), &secret, &public(), issued);
        let gift_again = issue(&trial("--plan pro --trial"), &secret, &public(), issued);
        let bought = issue(&renew("00012345"), &secret, &public(), day("2026-11-25"));
        let journal = fs::read_to_string(folder.join(JOURNAL)).unwrap_or_default();
        let _ = fs::remove_dir_all(&folder);

        let mut wrong = Vec::new();
        if paid.is_err() {
            wrong.push(format!("обычный ключ: {paid:?}"));
        }
        match &first {
            Ok(Issued { key, renewed: None })
                if key.until() == day("2026-12-20") && key.plan() == Plan::Standard =>
            {
                let row = format!(
                    "2026-11-21\t07654321\tstandard пробный\t2026-12-20\t{}\n",
                    key.text()
                );
                if !journal.contains(&row) {
                    wrong.push(format!("в журнале нет строки «{row}»"));
                }
            }
            other => wrong.push(format!("пробный по умолчанию: {other:?}")),
        }
        if long.is_ok() {
            wrong.push(format!("пробный на 31 день: {long:?}"));
        }
        if !short
            .as_ref()
            .is_ok_and(|issued| issued.key.until() == day("2026-11-30"))
        {
            wrong.push(format!("пробный короче: {short:?}"));
        }
        match &second {
            Err(problem) if problem.contains("--again") => {}
            other => wrong.push(format!("второй пробный: {other:?}")),
        }
        if refused.lines().count() != 4 {
            wrong.push(format!("отказ тронул журнал:\n{refused}"));
        }
        if !again
            .as_ref()
            .is_ok_and(|issued| issued.key.until() == day("2027-01-23"))
        {
            wrong.push(format!("второй пробный с --again: {again:?}"));
        }
        if gift.is_err()
            || gift_again.is_err()
            || !journal.contains("\t00000000\tpro:10 пробный\t2026-12-20\t")
        {
            wrong.push(format!("«Pro» без ИНН пробным: {gift:?} {gift_again:?}"));
        }
        match &bought {
            Ok(Issued {
                key,
                renewed: Some(old),
            }) if old.until() == day("2026-11-30") && key.until() == day("2027-11-30") => {}
            other => wrong.push(format!("купленный в пробный период: {other:?}")),
        }
        let rows =
            rows(&journal, &public()).map(|rows| rows.iter().filter(|row| row.trial).count());
        if rows != Ok(5) {
            wrong.push(format!("пробных строк в журнале: {rows:?}"));
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// `--trial` — без значения, `--again` — только с ним, а продление
    /// и пробный — что-то одно.
    #[test]
    fn trial_flags_are_read() {
        let parsed = Order::parse(&args("--trial --plan standard --tin 00054321"));
        assert_eq!(
            parsed.map(|order| (order.until, order.trial)),
            Ok((Until::Trial, Trial::First))
        );
        let again = Order::parse(&args(
            "--tin 00054321 --plan standard --trial --again --until 2026-12-01",
        ));
        assert_eq!(
            again.map(|order| (order.until, order.trial)),
            Ok((Until::Day(day("2026-12-01")), Trial::Again))
        );
        let mut accepted = Vec::new();
        for line in [
            "--tin 00054321 --plan standard --again --until 2026-12-01",
            "--tin 00054321 --plan standard --trial --renew",
            "--tin 00054321 --plan standard --trial --trial",
            "--tin 00054321 --plan standard --trial --again --again",
            "--plan standard --trial",
            "--plan pro --trial --again",
            "--tin 00054321 --plan standard --trial 2026-12-01",
        ] {
            if Order::parse(&args(line)).is_ok() {
                accepted.push(line);
            }
        }
        assert!(accepted.is_empty(), "приняты негодные флаги: {accepted:#?}");
        assert!(
            USAGE.contains(&format!("до {} дней", license::TRIAL_KEY_DAYS)),
            "в подсказке — не тот срок пробного"
        );
    }

    /// Продлевается ключ того же тарифа: «Pro» — от самого долгого «Pro» на
    /// этот ՀՎՀՀ, а не от «Стандарта», который дольше, и с его числом мест,
    /// пока `--seats` не назовёт другого. «Стандарт» без своих ключей не
    /// продлевается от «Pro» — отказ, а журнал не тронут.
    #[test]
    fn renew_keeps_the_plan_and_its_seats() {
        let (folder, secret) = folder("plan");
        let pro = |until: &str, seats: Option<u8>| Order {
            plan: Plan::Pro,
            seats,
            ..order(until)
        };
        let standard = issue(&order("2028-06-30"), &secret, &public(), day("2026-11-01"));
        let wide = issue(
            &pro("2027-06-30", Some(50)),
            &secret,
            &public(),
            day("2026-11-01"),
        );
        let renewed = issue(
            &Order {
                plan: Plan::Pro,
                ..renew("00054321")
            },
            &secret,
            &public(),
            day("2027-06-01"),
        );
        let named = issue(
            &Order {
                plan: Plan::Pro,
                seats: Some(40),
                ..renew("00054321")
            },
            &secret,
            &public(),
            day("2027-06-02"),
        );
        let other = issue(&renew("07654321"), &secret, &public(), day("2027-06-02"));
        let journal = fs::read_to_string(folder.join(JOURNAL)).unwrap_or_default();
        let _ = fs::remove_dir_all(&folder);

        assert!(standard.is_ok() && wide.is_ok(), "{standard:?} {wide:?}");
        let mut wrong = Vec::new();
        match &renewed {
            Ok(Issued {
                key,
                renewed: Some(old),
            }) if old.seats() == Some(50)
                && key.seats() == Some(50)
                && key.until() == day("2028-06-30") => {}
            got => wrong.push(format!("продление «Pro»: {got:?}")),
        }
        match &named {
            // Самый долгий «Pro» — уже продлённый, до 2028-06-30.
            Ok(Issued {
                key,
                renewed: Some(old),
            }) if old.until() == day("2028-06-30")
                && key.seats() == Some(40)
                && key.until() == day("2029-06-30") => {}
            got => wrong.push(format!("продление «Pro» с --seats: {got:?}")),
        }
        match &other {
            Err(error) if error.contains("ключей на ՀՎՀՀ 07654321 нет") => {}
            got => wrong.push(format!("другой ՀՎՀՀ: {got:?}")),
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(journal.lines().count(), 5, "{journal}");

        // Только «Pro» на ՀՎՀՀ — «Стандарт» от него не продлевается.
        let (folder, secret) = self::folder("plan-refuse");
        let first = issue(
            &pro("2027-06-30", None),
            &secret,
            &public(),
            day("2026-11-01"),
        );
        let before = fs::read_to_string(folder.join(JOURNAL)).unwrap_or_default();
        let refused = issue(&renew("00054321"), &secret, &public(), day("2027-06-01"));
        let after = fs::read_to_string(folder.join(JOURNAL)).unwrap_or_default();
        let _ = fs::remove_dir_all(&folder);
        assert!(first.is_ok(), "{first:?}");
        assert!(
            refused
                .as_ref()
                .is_err_and(|error| error.contains("нет ключей тарифа standard")),
            "{refused:?}"
        );
        assert_eq!(after, before, "журнал тронут отказом");
    }

    /// Продление — последний день плюс год: в году продления 365 дней, а 366
    /// — ровно когда в нём есть 29 февраля, и ключ, кончившийся позже, не
    /// продлевается раньше. Счёт «год со дня после и минус день» здесь
    /// краснеет: продление ключа до 2028-02-28 кончилось бы 2029-02-27 — 365
    /// дней вместе с 29 февраля (выбор задачи 97).
    #[test]
    fn renewal_is_a_year_after_the_last_day() {
        let mut wrong = Vec::new();
        for (last, expected) in [
            ("2027-11-08", "2028-11-08"),
            ("2027-02-28", "2028-02-29"),
            ("2028-02-27", "2029-02-27"),
            ("2028-02-28", "2029-02-28"),
            ("2028-02-29", "2029-02-28"),
        ] {
            let got = year_after(day(last));
            if got != Some(day(expected)) {
                wrong.push(format!("{last}: {got:?}"));
            }
        }
        let (mut last, mut before) = (day("2026-01-01"), None);
        while last <= day("2033-12-31") {
            let start = last.add_days(1).expect("в календаре");
            let end = year_after(last).expect("в календаре");
            let leap = [start.year(), end.year()]
                .into_iter()
                .filter_map(|year| Date::new(year, 2, 29))
                .any(|february| start <= february && february <= end);
            let length = end.days_since(start) + 1;
            if length != if leap { 366 } else { 365 } || before.is_some_and(|before| end < before) {
                wrong.push(format!("{}: {} — {length} дн.", last.iso(), end.iso()));
            }
            before = Some(end);
            last = start;
        }
        assert!(wrong.is_empty(), "продление: {wrong:#?}");
        assert_eq!(year_after(day("9999-06-30")), None);
    }

    /// Продлевается самый долгий ключ на этот ՀՎՀՀ, где бы в журнале он ни
    /// стоял — ключи короче него есть и до, и после, — а ключ другого ՀՎՀՀ,
    /// даже более долгий, не в счёт. Продление заранее считается от
    /// последнего дня ключа, а не от дня выпуска, а последний день — ещё его
    /// срок: в этот день продление есть. Новый ключ — строкой в тот же журнал.
    #[test]
    fn renew_extends_the_longest_key_on_the_tin() {
        let (folder, secret) = folder("renew");
        let other = |until: &str| Order {
            tin: tin("07654321"),
            ..order(until)
        };
        let issued: Vec<_> = [
            (order("2027-06-30"), "2026-07-01"),
            (order("2027-11-08"), "2026-11-09"),
            (order("2027-09-30"), "2026-11-10"),
            (other("2028-01-31"), "2026-11-10"),
        ]
        .into_iter()
        .map(|(order, on)| issue(&order, &secret, &public(), day(on)))
        .collect();
        let early = issue(&renew("00054321"), &secret, &public(), day("2027-10-09"));
        let last_day = issue(&renew("07654321"), &secret, &public(), day("2028-01-31"));
        let journal = fs::read_to_string(folder.join(JOURNAL));
        let _ = fs::remove_dir_all(&folder);

        let issued: Vec<Key> = issued
            .into_iter()
            .map(|issued| issued.expect("своя пара").key)
            .collect();
        let (mut wrong, mut rows) = (Vec::new(), Vec::new());
        for (what, result, longest, until) in [
            ("заранее", early, &issued[1], "2028-11-08"),
            ("в последний день", last_day, &issued[3], "2029-01-31"),
        ] {
            match result {
                Ok(Issued {
                    key,
                    renewed: Some(old),
                }) if old == *longest
                    && key.tin() == longest.tin()
                    && key.until() == day(until) =>
                {
                    rows.push(line(&key));
                }
                other => wrong.push(format!("{what}: {other:?}")),
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        let journal = journal.expect("журнал");
        let last: Vec<String> = journal
            .lines()
            .skip(5)
            .map(|row| format!("{row}\n"))
            .collect();
        assert_eq!((journal.lines().count(), last), (7, rows), "{journal}");
    }

    /// Ключ сервера сайта (задача 90) в журнал не попадает, и продлевают его,
    /// назвав ключ покупателя `--after`: продление — от самого долгого из него
    /// и журнала, а журнала может не быть вовсе. Ключ другого ՀՎՀՀ или тарифа,
    /// с подписью не автора и не сервера и `--after` без `--renew` — отказ,
    /// и журнал не тронут (ревью сессии 2).
    #[test]
    fn renew_takes_the_buyer_key_the_journal_does_not_have() {
        let (folder, secret) = folder("after");
        let path = folder.join(JOURNAL);
        let signed = |seed: [u8; 32], on: &str, plan: Plan, until: &str| {
            let tin = tin(on);
            let seats = (plan == Plan::Pro).then_some(10);
            let message = Key::message(&tin, plan, day("2026-12-03"), day(until), seats);
            let signature = SigningKey::from_bytes(&seed).sign(&message).to_bytes();
            Key::signed(tin, plan, day("2026-12-03"), day(until), seats, signature)
                .expect("годный ключ")
                .text()
        };
        let after = |text: &str| {
            Order::parse(&args(&format!(
                "--tin 00054321 --plan standard --renew --after {text}"
            )))
        };
        let server = signed(SEED, "00054321", Plan::Standard, "2028-03-01");
        let without_journal = issue(
            &after(&server).expect("заказ"),
            &secret,
            &public(),
            day("2027-12-01"),
        );
        let created = path.exists();
        let _ = fs::remove_file(&path);
        let shorter = issue(&order("2027-06-30"), &secret, &public(), day("2026-07-01"));
        let longer = issue(
            &after(&server).expect("заказ"),
            &secret,
            &public(),
            day("2027-06-01"),
        );
        let before = fs::read_to_string(&path).unwrap_or_default();
        let refused: Vec<Result<Issued, String>> = [
            signed(SEED, "07654321", Plan::Standard, "2028-03-01"),
            signed(SEED, "00054321", Plan::Pro, "2028-03-01"),
            signed([9; 32], "00054321", Plan::Standard, "2028-03-01"),
            "не-ключ".to_owned(),
        ]
        .iter()
        .map(|text| {
            issue(
                &after(text).expect("заказ"),
                &secret,
                &public(),
                day("2027-06-01"),
            )
        })
        .collect();
        let left = fs::read_to_string(&path).unwrap_or_default();
        let _ = fs::remove_dir_all(&folder);

        let mut wrong = Vec::new();
        for (what, result) in [
            ("без журнала", without_journal),
            ("длиннее журнала", longer),
        ] {
            match result {
                Ok(Issued {
                    key,
                    renewed: Some(old),
                }) if old.text() == server && key.until() == day("2029-03-01") => {}
                other => wrong.push(format!("{what}: {other:?}")),
            }
        }
        if !created || shorter.is_err() {
            wrong.push(format!("журнал не завёлся: {created} {shorter:?}"));
        }
        for result in refused {
            if !result.as_ref().is_err_and(|why| why.starts_with(AFTER)) {
                wrong.push(format!("принят чужой ключ: {result:?}"));
            }
        }
        if left != before {
            wrong.push("отказ тронул журнал".to_owned());
        }
        if Order::parse(&args(&format!(
            "--tin 00054321 --plan standard --until 2028-01-01 --after {server}"
        )))
        .is_ok()
        {
            wrong.push("--after без --renew принят".to_owned());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Продлевать нечего — отказ словами, и журнал не тронут: ключей на этот
    /// ՀՎՀՀ нет — «назовите --until»; ключ кончился — со днём, который дало
    /// бы продление, оплаченное в срок; строка журнала не та, что пишет
    /// выпуск, — с её номером. Журнала нет или он не читается — свои слова,
    /// а не «ключей нет»: скорее назван не тот закрытый ключ, и срок «со дня
    /// выдачи» отнял бы у покупателя остаток действующего (ревью задачи 97).
    #[test]
    fn renew_refuses_without_a_running_key() {
        let (folder, secret) = folder("refuse");
        let path = folder.join(JOURNAL);
        let missing = issue(&renew("00054321"), &secret, &public(), day("2026-11-09"));
        let created = path.exists();
        let first = issue(&order("2027-11-08"), &secret, &public(), day("2026-11-09"));
        let before = fs::read_to_string(&path).unwrap_or_default();
        let foreign = issue(&renew("07654321"), &secret, &public(), day("2026-11-10"));
        let ended = issue(&renew("00054321"), &secret, &public(), day("2027-11-09"));
        let after = fs::read_to_string(&path).unwrap_or_default();
        // Строка ключа ещё раз — с ՀՎՀՀ без нулей, как её оставил бы Excel.
        let excel =
            before
                .lines()
                .nth(1)
                .unwrap_or_default()
                .replacen("\t00054321\t", "\t54321\t", 1);
        let broken = format!("{before}{excel}\n");
        let written = fs::write(&path, &broken);
        let edited = issue(&renew("00054321"), &secret, &public(), day("2026-11-10"));
        let left = fs::read_to_string(&path).unwrap_or_default();
        // Журнал, пересохранённый в UTF-16, — уже не текст UTF-8.
        let utf16: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(before.encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        let written16 = fs::write(&path, &utf16);
        let unreadable = issue(&renew("00054321"), &secret, &public(), day("2026-11-10"));
        let left16 = fs::read(&path).unwrap_or_default();
        let _ = fs::remove_dir_all(&folder);

        assert!(
            first.is_ok() && written.is_ok() && written16.is_ok(),
            "{first:?} {written:?} {written16:?}"
        );
        assert!(!created, "журнал появился от отказа");
        assert_eq!(
            (after, left, left16),
            (before, broken, utf16),
            "журнал тронут отказом"
        );
        let mut wrong = Vec::new();
        for (what, result, words, not) in [
            (
                "без журнала",
                &missing,
                &["тот ли закрытый ключ назван", "назовите --until"][..],
                "ключей на",
            ),
            (
                "другой ՀՎՀՀ",
                &foreign,
                &["ключей на ՀՎՀՀ 07654321 нет", "назовите --until"][..],
                "тот ли",
            ),
            (
                "кончился",
                &ended,
                &[
                    "кончился 2027-11-08",
                    "--until 2028-11-08",
                    "назовите --until",
                ][..],
                "ключей на",
            ),
            (
                "строка журнала",
                &edited,
                &["строка 3", "назовите --until"][..],
                "ключей на",
            ),
            (
                "журнал не UTF-8",
                &unreadable,
                &["журнал "][..],
                "ключей на",
            ),
        ] {
            match result {
                Err(error)
                    if words.iter().all(|word| error.contains(word)) && !error.contains(not) => {}
                other => wrong.push(format!("{what}: {other:?}")),
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Журнал читается, только каким его пишет выпуск: строку, правленную
    /// рукой, — ՀՎՀՀ без нулей (Excel), другой последний день или тариф, —
    /// ключ другой пары и чужую первую строку он не пропускает, а называет
    /// номером; пустую строку, пробелы в конце строк, BOM и переводы строки
    /// Windows — прощает.
    #[test]
    fn journal_reads_only_what_issue_writes() {
        let owner = tin("00054321");
        let key = sign(
            &signer(),
            &public(),
            &owner,
            Plan::Standard,
            day("2026-11-09"),
            day("2027-11-08"),
            None,
        )
        .expect("своя пара");
        let stranger = SigningKey::from_bytes(&[9; 32]);
        let foreign = sign(
            &stranger,
            &stranger.verifying_key().to_bytes(),
            &owner,
            Plan::Standard,
            day("2026-11-09"),
            day("2028-11-08"),
            None,
        )
        .expect("пара другого");
        let row = line(&key);
        assert_eq!(
            journal(&format!("{HEADER}{row}"), &public()),
            Ok(vec![key.clone()])
        );
        // «Pro» версии 2 — с числом мест в столбце тарифа, версии 1 — без.
        let pro = sign(
            &signer(),
            &public(),
            &owner,
            Plan::Pro,
            day("2026-11-09"),
            day("2027-11-08"),
            Some(30),
        )
        .expect("своя пара");
        let pro_row = line(&pro);
        assert!(pro_row.contains("\tpro:30\t"), "{pro_row}");
        assert_eq!(
            journal(&format!("{HEADER}{row}{pro_row}"), &public()),
            Ok(vec![key.clone(), pro.clone()])
        );
        if journal(
            &format!(
                "{HEADER}{}",
                pro_row.replacen("\tpro:30\t", "\tpro:31\t", 1)
            ),
            &public(),
        )
        .is_ok()
        {
            panic!("принята строка «Pro» с другим числом мест");
        }
        let notepad = format!("\u{FEFF}{HEADER}\n{row}").replace('\n', "\r\n");
        assert_eq!(journal(&notepad, &public()), Ok(vec![key.clone()]));
        let spaces = format!("{HEADER}\n{row}").replace('\n', " \n");
        assert_eq!(journal(&spaces, &public()), Ok(vec![key.clone()]));
        assert_eq!(journal("", &public()), Ok(Vec::new()));
        let mut accepted = Vec::new();
        for bad in [
            format!("{HEADER}{}", row.replacen("\t00054321\t", "\t54321\t", 1)),
            format!(
                "{HEADER}{}",
                row.replacen("\t2027-11-08\t", "\t2028-11-08\t", 1)
            ),
            format!("{HEADER}{}", row.replacen("\tstandard\t", "\tpro\t", 1)),
            format!("{HEADER}{}", row.replacen('\t', " ", 1)),
            format!("{HEADER}{row}{}", line(&foreign)),
            format!("ключ\n{row}"),
        ] {
            if journal(&bad, &public()).is_ok() {
                accepted.push(bad);
            }
        }
        assert!(
            accepted.is_empty(),
            "приняты строки, которых выпуск не писал: {accepted:#?}"
        );
        let numbered = journal(&format!("{HEADER}{row}\n{}", line(&foreign)), &public());
        assert!(
            numbered
                .as_ref()
                .is_err_and(|error| error.contains("строка 4")),
            "{numbered:?}"
        );
    }
}
