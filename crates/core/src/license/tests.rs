use ed25519_dalek::{Signer, SigningKey, VerifyingKey};

use super::*;
use crate::format::{decode, encode};

/// Закрытый ключ проб. Не авторский: им подписаны только ключи тестов.
const SEED: [u8; 32] = [7; 32];

fn signer() -> SigningKey {
    SigningKey::from_bytes(&SEED)
}

fn public() -> [u8; PUBLIC_KEY_BYTES] {
    signer().verifying_key().to_bytes()
}

/// Ключи, которым верят тесты: одна пара проб — как у программы ключ автора.
fn signers() -> [[u8; PUBLIC_KEY_BYTES]; 1] {
    [public()]
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn tin(text: &str) -> Tin {
    Tin::parse(text).expect("в тесте — годный ՀՎՀՀ")
}

/// Ключ, подписанный парой проб, — так его подписал бы `kvartik-keygen`.
fn key(on: &str, plan: Plan, issued: Date, until: Date) -> Key {
    let tin = tin(on);
    let signature = signer()
        .sign(&Key::message(&tin, plan, issued, until, None))
        .to_bytes();
    Key::signed(tin, plan, issued, until, None, signature).expect("срок не раньше выпуска")
}

/// Ключ «Pro» версии 2 на `seats` мест, подписанный парой проб.
fn pro(on: &str, issued: Date, until: Date, seats: u8) -> Key {
    let tin = tin(on);
    let signature = signer()
        .sign(&Key::message(&tin, Plan::Pro, issued, until, Some(seats)))
        .to_bytes();
    Key::signed(tin, Plan::Pro, issued, until, Some(seats), signature).expect("годный ключ Pro")
}

fn standard() -> Key {
    key(
        "00054321",
        Plan::Standard,
        day(2026, 10, 27),
        day(2027, 10, 31),
    )
}

/// Открытый ключ автора — точка кривой, и не слабая: ключ из нулей или
/// чужие байты не проверили бы ни одной подписи, и окно отказало бы
/// каждому купленному ключу. И не ключ пары проб: её закрытый ключ лежит
/// в репозитории, и подписать ключ смог бы любой.
///
/// То же у каждого из ключей, которым верит программа (задача 90): ключ
/// сервера — тоже не пара проб, ею сервер подписывает заказы тестового шлюза,
/// и не ключ автора — иначе он не отдельный. Первым — ключ автора: им
/// подписано почти всё, и поддельный ключ стоит лишнюю проверку, а настоящий —
/// нет.
#[test]
fn the_trusted_keys_are_real_points() {
    let mut failures = Vec::new();
    for (at, key) in TRUSTED.iter().enumerate() {
        if !VerifyingKey::from_bytes(key).is_ok_and(|public| !public.is_weak()) {
            failures.push(format!("{at}: не открытый ключ Ed25519"));
        }
        if *key == self::public() {
            failures.push(format!("{at}: ключ пары проб"));
        }
        if TRUSTED[..at].contains(key) {
            failures.push(format!("{at}: повтор"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(TRUSTED.first(), Some(&PUBLIC_KEY), "первым — ключ автора");
    assert_eq!(TRUSTED.len(), 1 + usize::from(SERVER_KEY.is_some()));
    if let Some(server) = SERVER_KEY {
        assert!(
            TRUSTED.contains(&server),
            "ключа сервера нет среди доверенных"
        );
    }
}

/// Ключ, подписанный парой сервера, читается и открывает срок так же, как
/// ключ автора (задача 90): формат один, пометки, кто подписал, нет. Не тем
/// ключом — подделка: доверенных ровно столько, сколько названо.
#[test]
fn a_key_of_any_trusted_signer_opens_the_term() {
    let server = SigningKey::from_bytes(&[8; 32]);
    let both = [public(), server.verifying_key().to_bytes()];
    let on = tin("00054321");
    let (issued, until) = (day(2026, 12, 3), day(2027, 12, 2));
    let signed = |by: &SigningKey, seats: Option<u8>, plan: Plan| {
        let signature = by
            .sign(&Key::message(&on, plan, issued, until, seats))
            .to_bytes();
        Key::signed(on.clone(), plan, issued, until, seats, signature).expect("годный ключ")
    };
    let by_server = signed(&server, None, Plan::Standard);
    let text = by_server.text();
    assert_eq!(Key::read(&text, &both), Ok(by_server.clone()));
    assert_eq!(Key::read(&text, &signers()), Err(KeyError::Forged));
    let stranger = signed(&SigningKey::from_bytes(&[9; 32]), None, Plan::Standard);
    assert_eq!(Key::read(&stranger.text(), &both), Err(KeyError::Forged));
    // Автора список тоже принимает — порядок не важен.
    assert!(standard().signed_by(&both) && standard().signed_by(&[both[1], both[0]]));

    let today = day(2026, 12, 10);
    let access = Access::new(&both, [&by_server], Some(&on), None);
    assert_eq!(
        access.term(),
        Some(Term::Key {
            plan: Plan::Standard,
            last: until
        })
    );
    assert!(access.runs(today));
    assert!(!Access::new(&signers(), [&by_server], Some(&on), None).runs(today));

    let pro_by_server = signed(&server, Some(25), Plan::Pro);
    assert_eq!(pro_seats(&both, [&pro_by_server]), vec![(25, until)]);
    assert!(pro_seats(&signers(), [&pro_by_server]).is_empty());
}

/// Срок года — днями, выписанными человеком (условия, п. 4.1): продление —
/// последний день плюс год, конец месяца — концом месяца; ключ без
/// действующего — день перед годовщиной выдачи (задача 90). Те же пары лежат
/// в `tools/deploy/orders/keys.json` — по ним считает и сервер сайта.
#[test]
fn a_year_is_counted_in_days_written_by_hand() {
    let iso = |text: &str| Date::from_iso(text).expect("в тесте — существующая дата");
    let mut failures = Vec::new();
    for (last, after) in [
        ("2027-11-08", "2028-11-08"),
        ("2027-02-28", "2028-02-29"),
        ("2028-02-29", "2029-02-28"),
        ("2027-02-27", "2028-02-27"),
        ("2026-12-31", "2027-12-31"),
        ("2027-04-30", "2028-04-30"),
    ] {
        if renewal_last(iso(last)) != Some(iso(after)) {
            failures.push(format!("продление {last}: {:?}", renewal_last(iso(last))));
        }
    }
    for (issued, until) in [
        ("2026-12-03", "2027-12-02"),
        ("2027-01-01", "2027-12-31"),
        ("2027-03-01", "2028-02-29"),
        ("2028-03-01", "2029-02-28"),
        ("2028-02-29", "2029-02-28"),
        ("2027-05-01", "2028-04-30"),
    ] {
        if term_last(iso(issued)) != Some(iso(until)) {
            failures.push(format!("выдача {issued}: {:?}", term_last(iso(issued))));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(renewal_last(iso("9999-06-30")), None);
}

/// Поля лежат так, как написано в шапке модуля: таблица выписана
/// человеком, а не посчитана кодом. ՀՎՀՀ 00054321 — 54 321, 0xD431;
/// 2026 — 0x07EA, 2027 — 0x07EB.
#[test]
fn fields_follow_the_table() {
    let message = Key::message(
        &tin("00054321"),
        Plan::Standard,
        day(2026, 10, 27),
        day(2027, 10, 31),
        None,
    );
    let (domain, fields) = message.split_at(DOMAIN.len());
    assert_eq!(domain, b"Kvartik license key\n");
    assert_eq!(
        fields,
        [
            1, 0x00, 0x00, 0xD4, 0x31, 1, 0x07, 0xEA, 10, 27, 0x07, 0xEB, 10, 31
        ]
    );
    let pro = Key::message(
        &tin("99999999"),
        Plan::Pro,
        day(2026, 1, 1),
        day(2026, 1, 1),
        None,
    );
    assert_eq!(
        pro[DOMAIN.len()..],
        [
            1, 0x05, 0xF5, 0xE0, 0xFF, 2, 0x07, 0xEA, 1, 1, 0x07, 0xEA, 1, 1
        ]
    );
    // Версия 2 — те же поля и байт числа мест в конце: 30 — 0x1E.
    let seats = Key::message(
        &tin("00054321"),
        Plan::Pro,
        day(2026, 10, 27),
        day(2027, 10, 31),
        Some(30),
    );
    assert_eq!(
        seats[DOMAIN.len()..],
        [
            2, 0x00, 0x00, 0xD4, 0x31, 2, 0x07, 0xEA, 10, 27, 0x07, 0xEB, 10, 31, 0x1E
        ]
    );
}

/// base32 — по образцам RFC 4648 (раздел 10), без `=`.
#[test]
fn base32_follows_rfc_4648() {
    let mut wrong = Vec::new();
    for (plain, coded) in [
        ("", ""),
        ("f", "MY"),
        ("fo", "MZXQ"),
        ("foo", "MZXW6"),
        ("foob", "MZXW6YQ"),
        ("fooba", "MZXW6YTB"),
        ("foobar", "MZXW6YTBOI"),
    ] {
        if base32(plain.as_bytes()) != coded {
            wrong.push(format!(
                "«{plain}» записан как {}",
                base32(plain.as_bytes())
            ));
        }
        if unbase32(coded).as_deref() != Some(plain.as_bytes()) {
            wrong.push(format!("{coded} прочитан как {:?}", unbase32(coded)));
        }
    }
    assert!(wrong.is_empty(), "base32: {wrong:#?}");
}

/// Ключ записывается группами по пять знаков base32 через дефис и читается
/// обратно тем же ключом, с верной подписью.
#[test]
fn a_key_round_trips_through_its_text() {
    let key = standard();
    let text = key.text();
    assert_eq!(text.len(), 149, "{text}");
    let groups: Vec<&str> = text.split('-').collect();
    assert_eq!(groups.len(), 25);
    assert!(
        groups
            .iter()
            .all(|group| group.len() == 5 && group.bytes().all(|b| ALPHABET.contains(&b)))
    );
    assert_eq!(Key::read(&text, &signers()), Ok(key.clone()));
    assert_eq!(key.tin().as_str(), "00054321");
    assert_eq!(key.plan(), Plan::Standard);
    assert_eq!(key.issued(), day(2026, 10, 27));
    assert_eq!(key.until(), day(2027, 10, 31));
    assert_eq!(key.seats(), None);
}

/// Ключ «Pro» версии 2 — на байт длиннее: 79 байт — 127 знаков base32, 26
/// групп, последняя из двух знаков, — и читается обратно с числом мест.
/// У «Pro» версии 1 числа мест в байтах нет, и мест у него `V1_PRO_SEATS`.
#[test]
fn a_pro_key_carries_its_seats() {
    let key = pro("00054321", day(2026, 10, 27), day(2027, 10, 31), 12);
    let text = key.text();
    assert_eq!(text.len(), 152, "{text}");
    let groups: Vec<&str> = text.split('-').collect();
    assert_eq!(
        (groups.len(), groups.last().map(|group| group.len())),
        (26, Some(2))
    );
    assert_eq!(Key::read(&text, &signers()), Ok(key.clone()));
    assert_eq!((key.plan(), key.seats()), (Plan::Pro, Some(12)));
    let old = self::key("00054321", Plan::Pro, day(2026, 10, 27), day(2027, 10, 31));
    assert_eq!((old.text().len(), old.seats()), (149, Some(V1_PRO_SEATS)));
    assert_eq!(Key::read(&old.text(), &signers()), Ok(old));
    // Тот же ключ на другое число мест — другие байты, и подпись не сходится.
    let mut more = key.clone();
    more.seats = Some(99);
    assert_eq!(Key::read(&more.text(), &signers()), Err(KeyError::Forged));
}

/// Ключ из мессенджера или письма: строчными, без дефисов, с пробелами,
/// переносами строк и типографскими тире — тот же ключ.
#[test]
fn a_pasted_key_is_read_however_it_came() {
    let key = standard();
    let text = key.text();
    let plain = text.replace('-', "");
    let mut wrong = Vec::new();
    for pasted in [
        text.to_lowercase(),
        plain.clone(),
        format!("  {}\n{}  ", &plain[..60], &plain[60..]),
        text.replace('-', " "),
        text.replace('-', "–"),
        text.replace('-', "\u{2011}"),
        format!("{}\r\n", text),
    ] {
        if Key::read(&pasted, &signers()).as_ref() != Ok(&key) {
            wrong.push(pasted);
        }
    }
    assert!(wrong.is_empty(), "не прочитан: {wrong:#?}");
}

/// Опечатка в любом знаке — не ключ: замена знака соседним знаком base32
/// на каждом месте даёт отказ, а не ключ с другими полями. Соседний, а не
/// каждый: проверка подписи в отладочной сборке — миллисекунды, и 31 замена
/// на 125 местах шла бы десятки секунд.
#[test]
fn a_typo_anywhere_is_refused() {
    let plain = standard().text().replace('-', "");
    let mut accepted = Vec::new();
    for (at, letter) in plain.bytes().enumerate() {
        let index = ALPHABET
            .iter()
            .position(|&known| known == letter)
            .expect("знак base32");
        let typo = char::from(ALPHABET[(index + 1) % ALPHABET.len()]);
        let text = format!("{}{typo}{}", &plain[..at], &plain[at + 1..]);
        if let Ok(key) = Key::read(&text, &signers()) {
            accepted.push(format!("{at}: {typo} → {key:?}"));
        }
    }
    assert!(accepted.is_empty(), "опечатка принята: {accepted:#?}");
}

/// Ключ, подписанный не той парой, и ключ, проверенный не тем открытым
/// ключом, — подделка; ключ из нулей не проверяет ничего.
#[test]
fn a_foreign_signature_is_forged() {
    let text = standard().text();
    let other = SigningKey::from_bytes(&[9; 32]).verifying_key().to_bytes();
    assert_eq!(Key::read(&text, &[other]), Err(KeyError::Forged));
    assert_eq!(
        Key::read(&text, &[[0; PUBLIC_KEY_BYTES]]),
        Err(KeyError::Forged)
    );
    let mut forged = standard();
    forged.until = day(2099, 12, 31);
    assert!(!forged.verify(&public()), "продлённый руками ключ прошёл");
    assert_eq!(Key::read(&forged.text(), &signers()), Err(KeyError::Forged));
}

/// Байты, которых автор не пишет, — не ключ; ключ новой версии — «новее»,
/// а не «испорчен».
#[test]
fn malformed_keys_are_refused() {
    let good = {
        let key = standard();
        let mut bytes = fields(&key.tin, key.plan, key.issued, key.until, None);
        bytes.extend_from_slice(&key.signature);
        bytes
    };
    let good_pro = {
        let key = pro("00054321", day(2026, 10, 27), day(2027, 10, 31), 30);
        let mut bytes = fields(&key.tin, key.plan, key.issued, key.until, key.seats);
        bytes.extend_from_slice(&key.signature);
        bytes
    };
    let pro_with = |at: usize, value: u8| {
        let mut bytes = good_pro.clone();
        bytes[at] = value;
        base32(&bytes)
    };
    let bytes_v1 = FIELDS_V1 + SIGNATURE;
    let with = |at: usize, value: u8| {
        let mut bytes = good.clone();
        bytes[at] = value;
        base32(&bytes)
    };
    let mut cases = vec![
        (String::new(), KeyError::Malformed),
        ("не ключ".to_owned(), KeyError::Malformed),
        (base32(&good[..bytes_v1 - 1]), KeyError::Malformed),
        (
            base32(&[good.as_slice(), &[0]].concat()),
            KeyError::Malformed,
        ),
        (with(0, 0), KeyError::Malformed),
        // Версия 2 длиной версии 1: байта мест нет.
        (with(0, 2), KeyError::Malformed),
        (with(0, 3), KeyError::Newer),
        (with(0, 255), KeyError::Newer),
        (base32(&[3]), KeyError::Newer),
        (base32(&[2]), KeyError::Malformed),
        // Версия 2: «Стандарт» с местами, ноль мест, без байта и с лишним.
        (pro_with(5, 1), KeyError::Malformed),
        (pro_with(14, 0), KeyError::Malformed),
        (base32(&good_pro[..good_pro.len() - 1]), KeyError::Malformed),
        (
            base32(&[good_pro.as_slice(), &[0]].concat()),
            KeyError::Malformed,
        ),
        // ՀՎՀՀ больше восьми цифр: 0x05F5E100 — сто миллионов.
        (
            base32(&[&good[..1], &[0x05, 0xF5, 0xE1, 0x00], &good[5..]].concat()),
            KeyError::Malformed,
        ),
        (with(5, 0), KeyError::Malformed),
        (with(5, 3), KeyError::Malformed),
        // 31 февраля, тринадцатый месяц, нулевой день.
        (with(12, 2), KeyError::Malformed),
        (with(12, 13), KeyError::Malformed),
        (with(13, 0), KeyError::Malformed),
        // Выпуск в 2028 году, позже конца срока.
        (with(7, 0xEC), KeyError::Malformed),
        ("1".repeat(125), KeyError::Malformed),
        (format!("{}0", &base32(&good)[..124]), KeyError::Malformed),
        ("A".repeat(MAX_INPUT + 1), KeyError::Malformed),
    ];
    // Лишние биты в хвосте: 78 байт — 624 бита, а 125 знаков — 625.
    let tail = base32(&good);
    let last = ALPHABET
        .iter()
        .position(|&b| tail.ends_with(char::from(b)))
        .expect("знак base32");
    cases.push((
        format!("{}{}", &tail[..124], char::from(ALPHABET[last | 1])),
        KeyError::Malformed,
    ));
    let mut wrong = Vec::new();
    for (text, error) in &cases {
        let got = Key::parse(text);
        if got.as_ref().err() != Some(error) {
            wrong.push(format!("{text:.40}: {got:?}, а не {error:?}"));
        }
    }
    assert!(wrong.is_empty(), "ключи: {wrong:#?}");
    let mut accepted = Vec::new();
    for (plan, issued, seats) in [
        (Plan::Standard, day(2027, 1, 1), None),
        (Plan::Standard, day(2026, 1, 1), Some(5)),
        (Plan::Pro, day(2026, 1, 1), Some(0)),
    ] {
        if Key::signed(
            tin("00054321"),
            plan,
            issued,
            day(2026, 12, 31),
            seats,
            [0; SIGNATURE],
        )
        .is_ok()
        {
            accepted.push(format!("{plan:?}, {issued:?}, {seats:?}"));
        }
    }
    assert!(
        accepted.is_empty(),
        "приняты ключи, которых автор не пишет: {accepted:?}"
    );
    // Годный «Pro» той же проверкой принят: отказы выше — не всему подряд.
    let fine = Key::signed(
        tin("00054321"),
        Plan::Pro,
        day(2026, 1, 1),
        day(2026, 12, 31),
        Some(1),
        [0; SIGNATURE],
    );
    assert!(fine.is_ok(), "{fine:?}");
}

/// Пробный период — 14 дней, считая первый: начатый 27 октября кончается
/// 9 ноября включительно.
#[test]
fn the_trial_lasts_fourteen_days() {
    let start = day(2026, 10, 27);
    assert_eq!(trial_last(start), Some(day(2026, 11, 9)));
    let access = Access::new(&signers(), [], None, Some(start));
    assert_eq!(
        access.term(),
        Some(Term::Trial {
            last: day(2026, 11, 9)
        })
    );
    assert_eq!(access.days_left(start), Some(14));
    assert_eq!(access.days_left(day(2026, 11, 9)), Some(1));
    assert_eq!(access.days_left(day(2026, 11, 10)), None);
    assert!(access.runs(day(2026, 11, 9)));
    assert!(!access.runs(day(2026, 11, 10)));
    // Часы, переведённые назад, — срок идёт: принято как есть.
    assert!(access.runs(day(2026, 10, 1)));
    let nothing = Access::new(&signers(), [], None, None);
    assert_eq!(nothing.term(), None);
    assert!(!nothing.runs(start));
    assert!(!nothing.report(Quarter::new(2026, 3).expect("квартал"), start));
}

/// Момент `hour:minute` дня по UTC.
fn utc(on: Date, hour: i64, minute: i64) -> Timestamp {
    let days = i64::from(on.days_since(day(1970, 1, 1)));
    Timestamp::from_unix_millis(((days * 24 + hour) * 60 + minute) * 60_000)
}

/// День данных — самый ранний из моментов записей; моментов нет — нет и дня
/// (задача 99).
#[test]
fn the_data_day_is_the_earliest_moment() {
    let today = day(2026, 11, 15);
    let moments = [
        utc(day(2026, 11, 5), 10, 0),
        utc(day(2026, 11, 3), 5, 0),
        utc(day(2026, 11, 10), 23, 0),
    ];
    assert_eq!(data_since(moments, today), Some(day(2026, 11, 3)));
    assert_eq!(data_since([], today), None);
}

/// День момента — не раньше местного ни в одном поясе Земли, от UTC−12 до
/// UTC+14: день данных никогда не отнимет у человека дней. Сутки — по
/// четверти часа, пояса — по часу; провалы — списком в конце.
#[test]
fn the_data_day_is_never_before_the_local_one() {
    let today = day(2026, 11, 30);
    let mut failures = Vec::new();
    for quarter in 0..96 {
        let at = utc(day(2026, 11, 3), 0, quarter * 15);
        let Some(data) = data_since([at], today) else {
            failures.push(format!("{} мс: дня нет", at.unix_millis()));
            continue;
        };
        for zone in -12..=14_i64 {
            let shifted = at.unix_millis() + zone * 3_600_000;
            let local = day(1970, 1, 1)
                .add_days(i32::try_from(shifted.div_euclid(86_400_000)).expect("сутки"))
                .expect("день");
            if data < local {
                failures.push(format!(
                    "{} мс, UTC{zone:+}: день данных {}, местный {}",
                    at.unix_millis(),
                    data.iso(),
                    local.iso()
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    // Край суток в Ереване (UTC+4): 20:30 UTC 3 ноября — уже 4 ноября там,
    // и день данных тот же; 09:59 UTC — 3 ноября везде до UTC+14.
    assert_eq!(
        data_since([utc(day(2026, 11, 3), 20, 30)], today),
        Some(day(2026, 11, 4))
    );
    assert_eq!(
        data_since([utc(day(2026, 11, 3), 9, 59)], today),
        Some(day(2026, 11, 3))
    );
    assert_eq!(
        data_since([utc(day(2026, 11, 3), 10, 0)], today),
        Some(day(2026, 11, 4))
    );
}

/// Момент раньше первой версии программы или позже сегодняшнего дня —
/// ошибка часов, а не данные: не в счёт. День первой версии — в счёт.
#[test]
fn clock_errors_are_not_data() {
    let today = day(2026, 11, 15);
    let before = utc(day(2026, 10, 1), 12, 0);
    let later = utc(day(2026, 11, 20), 12, 0);
    // 08:00 UTC — ещё 8 ноября и в UTC+14 (22:00).
    let real = utc(day(2026, 11, 8), 8, 0);
    assert_eq!(
        data_since([before, later, real], today),
        Some(day(2026, 11, 8))
    );
    assert_eq!(data_since([before, later], today), None);
    assert_eq!(data_since([utc(FIRST_DAY, 0, 0)], today), Some(FIRST_DAY));
    assert_eq!(
        data_since([Timestamp::from_unix_millis(i64::MIN)], today),
        None
    );
}

/// Удалённая запись — тоже данные: её моменты в счёт.
#[test]
fn deleted_records_count() {
    let mut meta = RecordMeta::new(utc(day(2026, 11, 2), 8, 0));
    meta.delete(utc(day(2026, 11, 4), 8, 0));
    let deleted: Vec<Timestamp> = moments(&meta).collect();
    assert_eq!(
        deleted,
        [utc(day(2026, 11, 4), 8, 0), utc(day(2026, 11, 4), 8, 0)]
    );
    assert_eq!(
        data_since(deleted, day(2026, 11, 15)),
        Some(day(2026, 11, 4))
    );
    let alive = RecordMeta::new(utc(day(2026, 11, 2), 8, 0));
    assert_eq!(
        moments(&alive).collect::<Vec<_>>(),
        [utc(day(2026, 11, 2), 8, 0)]
    );
}

/// Пробный период — с первого запуска на устройстве или с первого дня данных,
/// если он раньше (условия, п. 3, редакция от 15.11.2026): копия с данными
/// с 20 октября, восстановленная в браузере, открытом 14 ноября, приносит
/// и прошедшие дни, и 15 ноября срок уже кончился.
#[test]
fn the_trial_starts_with_the_earlier_day() {
    let device = day(2026, 11, 14);
    let data = day(2026, 10, 20);
    assert_eq!(trial_start(Some(device), Some(data)), Some(data));
    assert_eq!(trial_start(Some(data), Some(device)), Some(data));
    assert_eq!(trial_start(Some(device), None), Some(device));
    assert_eq!(trial_start(None, Some(data)), Some(data));
    assert_eq!(trial_start(None, None), None);
    let today = day(2026, 11, 15);
    assert!(Access::new(&signers(), [], None, Some(device)).runs(today));
    assert!(!Access::new(&signers(), [], None, trial_start(Some(device), Some(data))).runs(today));
}

/// Пробный период без ключа (задача 113) — только начатый не позже дня
/// редакции условий от 21.11.2026: начатый в тот день идёт 14 дней, на день
/// позже — срока нет вовсе, и ни выпуск, ни числа он не открывает. Дни до
/// того — первый запуск, данные, ответ сервера — считаются как прежде:
/// копия старых данных в новом браузере приносит и прошедшие дни, а свежие
/// данные нового человека срока не дают. Случаи — с обеих сторон края, и
/// провалы — списком.
#[test]
fn no_trial_starts_after_the_edition() {
    let mut wrong = Vec::new();
    let edge = LAST_TRIAL_START;
    for (start, last) in [
        (day(2026, 11, 8), Some(day(2026, 11, 21))),
        (edge, edge.add_days(13)),
        (edge.add_days(1).expect("дата"), None),
        (day(2027, 3, 1), None),
    ] {
        if trial_last(start) != last {
            wrong.push(format!(
                "начат {start:?}: последний день {:?}, а ждали {last:?}",
                trial_last(start)
            ));
        }
        let access = Access::new(&signers(), [], None, Some(start));
        let open = access.runs(start);
        if open != last.is_some() {
            wrong.push(format!("начат {start:?}: выпуск в первый день — {open}"));
        }
    }
    // Новый человек после редакции: устройство дня не помнит, данные — свежие.
    let later = edge.add_days(5).expect("дата");
    let fresh = Access::new(&signers(), [], None, trial_start(None, Some(later)));
    if fresh.term().is_some()
        || fresh.runs(later)
        || fresh.report(Quarter::new(2026, 3).expect("квартал"), later)
    {
        wrong.push(format!("свежие данные дали срок: {:?}", fresh.term()));
    }
    // Копия данных с 10 ноября в браузере, открытом после редакции, — тот же
    // период, и 30 ноября он уже кончился.
    let restored = Access::new(
        &signers(),
        [],
        None,
        trial_start(Some(later), Some(day(2026, 11, 10))),
    );
    if restored.term()
        != Some(Term::Trial {
            last: day(2026, 11, 23),
        })
        || restored.runs(day(2026, 11, 30))
    {
        wrong.push(format!("копия старых данных: {:?}", restored.term()));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(
        TRIAL_KEY_DAYS, 30,
        "пробный ключ — «до месяца» условий, п. 3"
    );
}

/// День с сервера по ՀՎՀՀ (задача 106), запомненный устройством до 0.0.162, —
/// третьим днём тем же вызовом: браузер, открытый 14 ноября без данных, а на
/// этом ՀՎՀՀ пробный период начали ещё 20 октября в другом, — и 15 ноября срок
/// уже кончился. Поздний день сервера срок не продлевает.
#[test]
fn the_server_day_of_the_tin_counts_too() {
    let device = day(2026, 11, 14);
    let server = day(2026, 10, 20);
    let start = trial_start(trial_start(Some(device), None), Some(server));
    assert_eq!(start, Some(server));
    assert!(!Access::new(&signers(), [], None, start).runs(day(2026, 11, 15)));
    let later = trial_start(
        trial_start(Some(device), Some(day(2026, 11, 1))),
        Some(day(2026, 11, 16)),
    );
    assert_eq!(later, Some(day(2026, 11, 1)));
}

/// После срока числа для расчёта открыты за кварталы, кончившиеся в срок, —
/// и у пробного периода, и у ключа; пока срок идёт — за любой.
#[test]
fn quarters_ended_within_the_term_stay_open() {
    let quarter = |year, number| Quarter::new(year, number).expect("квартал");
    let trial = Access::new(&signers(), [], None, Some(day(2026, 10, 27)));
    let after = day(2026, 12, 1);
    assert!(trial.report(quarter(2026, 3), after));
    assert!(!trial.report(quarter(2026, 4), after));
    assert!(trial.report(quarter(2026, 4), day(2026, 11, 9)));
    assert!(!trial.runs(after));

    let key = standard();
    let licensed = Access::new(
        &signers(),
        [&key],
        Some(&tin("00054321")),
        Some(day(2026, 10, 27)),
    );
    assert_eq!(
        licensed.term(),
        Some(Term::Key {
            plan: Plan::Standard,
            last: day(2027, 10, 31)
        })
    );
    let expired = day(2027, 11, 1);
    assert!(licensed.runs(day(2027, 10, 31)));
    assert!(!licensed.runs(expired));
    assert!(licensed.report(quarter(2027, 3), expired));
    assert!(licensed.report(quarter(2025, 1), expired));
    assert!(!licensed.report(quarter(2027, 4), expired));
    assert!(licensed.report(quarter(2027, 4), day(2027, 10, 31)));
}

/// Открывает только ключ на ՀՎՀՀ профиля с верной подписью: ключ на другой
/// ՀՎՀՀ, ключ без ՀՎՀՀ в профиле и поддельный не открывают ничего.
#[test]
fn only_a_signed_key_for_the_profile_tin_counts() {
    let key = standard();
    let today = day(2027, 1, 15);
    let mut wrong = Vec::new();
    for (case, tin) in [("другой ՀՎՀՀ", Some(tin("07654321"))), ("ՀՎՀՀ нет", None)]
    {
        let access = Access::new(&signers(), [&key], tin.as_ref(), None);
        if access.runs(today) {
            wrong.push(case);
        }
    }
    let other = SigningKey::from_bytes(&[9; 32]).verifying_key().to_bytes();
    if Access::new(&[other], [&key], Some(&tin("00054321")), None).runs(today) {
        wrong.push("чужая подпись");
    }
    assert!(wrong.is_empty(), "открыли: {wrong:?}");
}

/// Из нескольких сроков — самый долгий; при равном — ключ.
#[test]
fn the_longest_term_wins() {
    let on = tin("00054321");
    let old = key(
        "00054321",
        Plan::Standard,
        day(2025, 10, 1),
        day(2026, 9, 30),
    );
    let pro = key("00054321", Plan::Pro, day(2026, 10, 1), day(2026, 11, 9));
    let access = Access::new(&signers(), [&old], Some(&on), Some(day(2026, 10, 27)));
    assert_eq!(
        access.term(),
        Some(Term::Trial {
            last: day(2026, 11, 9)
        })
    );
    let access = Access::new(&signers(), [&old, &pro], Some(&on), Some(day(2026, 10, 27)));
    assert_eq!(
        access.term(),
        Some(Term::Key {
            plan: Plan::Pro,
            last: day(2026, 11, 9)
        })
    );
    let access = Access::new(&signers(), [&pro, &standard(), &old], Some(&on), None);
    assert_eq!(access.term().map(Term::last), Some(day(2027, 10, 31)));
}

/// Срок, собранный из уже проверенного ключа (`Access::known`), — тот же, что
/// с проверкой подписи: главный wasm окна показывает его без Ed25519, и метка
/// не должна разойтись с тем, что запирает выпуск. Самый долгий ключ
/// помнится и кончившимся: он короче пробного периода, но запись о нём —
/// правда.
#[test]
fn a_known_term_matches_the_checked_one() {
    let on = tin("00054321");
    let old = key(
        "00054321",
        Plan::Standard,
        day(2025, 10, 1),
        day(2026, 9, 30),
    );
    let year = standard();
    let start = day(2026, 10, 27);
    let mut wrong = Vec::new();
    for (case, keys) in [
        ("без ключа", vec![]),
        ("кончившийся", vec![&old]),
        ("годовой", vec![&old, &year]),
    ] {
        let checked = Access::new(&signers(), keys, Some(&on), Some(start));
        let known = Access::known(trial_last(start), checked.key());
        for today in [
            start,
            day(2026, 11, 9),
            day(2026, 11, 10),
            day(2027, 10, 31),
            day(2027, 11, 1),
        ] {
            if (known.term(), known.days_left(today), known.runs(today))
                != (
                    checked.term(),
                    checked.days_left(today),
                    checked.runs(today),
                )
            {
                wrong.push(format!("{case}, {today:?}: {known:?} против {checked:?}"));
            }
        }
    }
    let expired = Access::new(&signers(), [&old], Some(&on), Some(start));
    assert_eq!(expired.key(), Some((Plan::Standard, day(2026, 9, 30))));
    assert_eq!(
        expired.term(),
        Some(Term::Trial {
            last: day(2026, 11, 9)
        })
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Громче — в последние семь дней, считая последний, после конца срока
/// и без срока; окно поверх программы — только о ключе, пока он идёт.
#[test]
fn the_last_week_is_said_louder() {
    let last = day(2027, 10, 31);
    let licensed = Access::known(None, Some((Plan::Standard, last)));
    let mut wrong = Vec::new();
    for (today, soon, ending) in [
        (day(2027, 10, 24), false, false),
        (day(2027, 10, 25), true, true),
        (last, true, true),
        (day(2027, 11, 1), true, false),
    ] {
        if licensed.soon(today) != soon {
            wrong.push(format!(
                "ключ, {today:?}: громче — {}",
                licensed.soon(today)
            ));
        }
        let told = licensed.ending_key(today);
        if told.is_some() != ending || told.is_some_and(|key| key != (Plan::Standard, last)) {
            wrong.push(format!("ключ, {today:?}: окно — {told:?}"));
        }
    }
    let trial = Access::known(trial_last(day(2026, 10, 27)), None);
    if !trial.soon(day(2026, 11, 3)) || trial.soon(day(2026, 11, 2)) {
        wrong.push("пробный период: громче не с 3 ноября".to_owned());
    }
    if trial.ending_key(day(2026, 11, 9)).is_some() {
        wrong.push("окно о конце — у пробного периода".to_owned());
    }
    if !Access::default().soon(day(2026, 11, 3)) {
        wrong.push("без срока — тихо".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Запись устройства о ключе читается обратно — и «ключа нет» тоже, — а чужая
/// или испорченная не читается: срок тогда скажет часть окна, проверив
/// подписи. Сами записи выписаны руками: их читает и прежняя версия.
#[test]
fn the_remembered_key_round_trips() {
    let mut wrong = Vec::new();
    for (key, text) in [
        (
            Some((Plan::Standard, day(2027, 11, 10))),
            "standard:2027-11-10",
        ),
        (Some((Plan::Pro, day(2026, 1, 1))), "pro:2026-01-01"),
        (None, "none"),
    ] {
        if remember(key) != text {
            wrong.push(format!("{key:?} записан как {}", remember(key)));
        }
        if remembered(text) != Some(key) {
            wrong.push(format!("{text} прочитан как {:?}", remembered(text)));
        }
    }
    for spoiled in [
        "",
        "None",
        "standard",
        "standard:",
        "basic:2027-11-10",
        "standard:2027-02-30",
        "standard:2027-11-10:1",
        ":2027-11-10",
    ] {
        if remembered(spoiled).is_some() {
            wrong.push(format!(
                "«{spoiled}» прочитан как {:?}",
                remembered(spoiled)
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Запись ключа читается обратно, а ключ в ней — только своей записью:
/// строчными, без дефисов или испорченный — порча.
#[test]
fn a_license_record_round_trips() {
    let license = License::enter(
        standard(),
        &[],
        Timestamp::from_unix_millis(1_790_000_000_000),
    )
    .expect("новый ключ");
    let text = encode(&license);
    assert!(
        text.contains(&format!(r#""key":"{}""#, standard().text())),
        "{text}"
    );
    assert_eq!(decode::<License>(&text), Ok(license.clone()));
    let mut wrong = Vec::new();
    for spoiled in [
        text.replace(&standard().text(), &standard().text().to_lowercase()),
        text.replace(&standard().text(), &standard().text().replace('-', "")),
        text.replace(&standard().text(), "AAAAA"),
        text.replace(r#""key""#, r#""wings":1,"key""#),
    ] {
        if decode::<License>(&spoiled).is_ok() {
            wrong.push(spoiled);
        }
    }
    assert!(wrong.is_empty(), "прочитано: {wrong:#?}");
}

/// Тот же ключ второй раз не вводится, пока жива его запись; другой —
/// вводится.
#[test]
fn a_key_is_entered_once() {
    let now = Timestamp::from_unix_millis(1_790_000_000_000);
    let first = License::enter(standard(), &[], now).expect("новый ключ");
    assert_eq!(
        License::enter(standard(), std::slice::from_ref(&first), now),
        None
    );
    let next = key(
        "00054321",
        Plan::Standard,
        day(2027, 10, 20),
        day(2028, 10, 31),
    );
    let second =
        License::enter(next.clone(), std::slice::from_ref(&first), now).expect("другой ключ");
    let entered = [first, second];
    let keys: Vec<&Key> = License::keys(&entered).collect();
    assert_eq!(keys, [&standard(), &next]);
}

/// Ключ «Pro» конторы открывает первых N живых ИП — места с нуля, — а N-е
/// место и дальше нет; ИП, которого нет в списке, — тоже нет. ՀՎՀՀ ключа не
/// сверяется: ключ на ՀՎՀՀ бухгалтера открывает ИП с любым. «Стандарт»
/// и ключ с чужой подписью мест не дают, а «Pro» версии 1 даёт 30.
#[test]
fn a_pro_key_opens_its_first_places() {
    let (issued, last) = (day(2026, 11, 1), day(2027, 10, 31));
    let two = pro("07654321", issued, last, 2);
    let seats = pro_seats(&signers(), [&two]);
    let mut wrong = Vec::new();
    for (place, expected) in [
        (Some(0), Some((Plan::Pro, last))),
        (Some(1), Some((Plan::Pro, last))),
        (Some(2), None),
        (None, None),
    ] {
        let got = seat(&seats, place);
        if got != expected {
            wrong.push(format!("место {place:?}: {got:?}"));
        }
    }
    let other = SigningKey::from_bytes(&[9; 32]).verifying_key().to_bytes();
    if !pro_seats(&[other], [&two]).is_empty() {
        wrong.push("чужая подпись дала места".to_owned());
    }
    if !pro_seats(&signers(), [&standard()]).is_empty() {
        wrong.push("«Стандарт» дал места".to_owned());
    }
    let old = key("07654321", Plan::Pro, issued, day(2027, 1, 31));
    let old_seats = pro_seats(&signers(), [&old]);
    if seat(&old_seats, Some(29)) != Some((Plan::Pro, day(2027, 1, 31)))
        || seat(&old_seats, Some(30)).is_some()
    {
        wrong.push("«Pro» версии 1 — не 30 мест".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Из ключей «Pro» с местом для ИП — самый долгий, и кончившийся тоже: его
/// помнит устройство, как и ключ на ՀՎՀՀ. Ключ короче, но на больше мест,
/// открывает дальние места до своего дня.
#[test]
fn the_longest_pro_key_with_a_place_counts() {
    let issued = day(2026, 11, 1);
    let wide = pro("07654321", issued, day(2027, 3, 31), 50);
    let long = pro("07654321", issued, day(2027, 10, 31), 30);
    let ended = pro("07654321", day(2025, 11, 1), day(2026, 10, 31), 30);
    let all = pro_seats(&signers(), [&wide, &long, &ended]);
    assert_eq!(seat(&all, Some(0)), Some((Plan::Pro, day(2027, 10, 31))));
    assert_eq!(seat(&all, Some(40)), Some((Plan::Pro, day(2027, 3, 31))));
    assert_eq!(
        seat(&pro_seats(&signers(), [&ended]), Some(0)),
        Some((Plan::Pro, day(2026, 10, 31)))
    );
}

/// Один и тот же ключ в нескольких записях — одно место в списке, а не
/// столько, сколько записей: подпись его проверяется один раз (ревью задачи
/// 38, чужой файл копии с тысячей одинаковых записей).
#[test]
fn the_same_pro_key_counts_once() {
    let one = pro("07654321", day(2026, 11, 1), day(2027, 10, 31), 30);
    let other = pro("07654321", day(2026, 11, 1), day(2027, 6, 30), 30);
    let copies = [
        one.clone(),
        one.clone(),
        one.clone(),
        other.clone(),
        one.clone(),
    ];
    assert_eq!(
        pro_seats(&signers(), copies.iter()),
        [(30, day(2027, 10, 31)), (30, day(2027, 6, 30))]
    );
}

/// Место в ключе «Pro» и свой ключ на ՀՎՀՀ профиля — срок у самого долгого,
/// при равном последнем дне — свой; без места доступ тот же, что был.
#[test]
fn a_seat_joins_the_own_key() {
    let on = tin("00054321");
    let start = day(2026, 10, 27);
    let own = Access::new(&signers(), [&standard()], Some(&on), Some(start));
    let mut wrong = Vec::new();
    for (seat, expected) in [
        (None, Some((Plan::Standard, day(2027, 10, 31)))),
        (
            Some((Plan::Pro, day(2028, 1, 31))),
            Some((Plan::Pro, day(2028, 1, 31))),
        ),
        (
            Some((Plan::Pro, day(2027, 10, 31))),
            Some((Plan::Standard, day(2027, 10, 31))),
        ),
        (
            Some((Plan::Pro, day(2027, 1, 31))),
            Some((Plan::Standard, day(2027, 10, 31))),
        ),
    ] {
        if own.with_seat(seat).key() != expected {
            wrong.push(format!("{seat:?}: {:?}", own.with_seat(seat).key()));
        }
    }
    let trial = Access::new(&signers(), [], None, Some(start));
    let seated = trial.with_seat(Some((Plan::Pro, day(2027, 10, 31))));
    if seated.term()
        != Some(Term::Key {
            plan: Plan::Pro,
            last: day(2027, 10, 31),
        })
    {
        wrong.push(format!("пробный период и место: {:?}", seated.term()));
    }
    if trial.with_seat(None) != trial {
        wrong.push("без места доступ сменился".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Ключ «Pro» конторы — запись своего вида: читается обратно, тот же ключ
/// второй раз не вводится, а «Стандарт» в контору не ложится.
#[test]
fn an_office_license_takes_only_pro_once() {
    let now = Timestamp::from_unix_millis(1_790_000_000_000);
    let new = pro("07654321", day(2026, 11, 1), day(2027, 10, 31), 30);
    let first = OfficeLicense::enter(new.clone(), &[], now).expect("новый ключ Pro");
    let text = encode(&first);
    assert!(
        text.contains(&format!(r#""key":"{}""#, new.text())),
        "{text}"
    );
    assert_eq!(decode::<OfficeLicense>(&text), Ok(first.clone()));
    assert_eq!(
        OfficeLicense::enter(new.clone(), std::slice::from_ref(&first), now),
        None
    );
    assert_eq!(OfficeLicense::enter(standard(), &[], now), None);
    let old = key("07654321", Plan::Pro, day(2026, 11, 1), day(2027, 1, 31));
    let second = OfficeLicense::enter(old.clone(), std::slice::from_ref(&first), now)
        .expect("другой ключ Pro");
    let entered = [first, second];
    let keys: Vec<&Key> = OfficeLicense::keys(&entered).collect();
    assert_eq!(keys, [&new, &old]);
    assert_eq!(OfficeLicense::KIND, "office_license");
}

/// Первые документы без ключа (задача 135): без срока выпуск открыт, пока
/// в базе выпущено меньше трёх, — и у кончившегося ключа, и после пробного
/// периода, начатого до `LAST_TRIAL_START`; со сроком — всегда. Числа для
/// расчёта они не открывают. Провалы — списком.
#[test]
fn the_first_documents_need_no_key() {
    let on = tin("00054321");
    let today = day(2027, 1, 15);
    let ended = key(
        "00054321",
        Plan::Standard,
        day(2025, 10, 1),
        day(2026, 9, 30),
    );
    let year = standard();
    let none = Access::new(&signers(), [], Some(&on), None);
    let expired = Access::new(&signers(), [&ended], Some(&on), None);
    let trial_over = Access::new(&signers(), [], Some(&on), Some(day(2026, 11, 8)));
    let trial_runs = Access::new(&signers(), [], Some(&on), Some(LAST_TRIAL_START));
    let keyed = Access::new(&signers(), [&year], Some(&on), None);
    let mut wrong = Vec::new();
    for (case, access, when, running) in [
        ("без ключа", none, today, false),
        ("ключ кончился", expired, today, false),
        ("пробный период кончился", trial_over, today, false),
        ("пробный период идёт", trial_runs, LAST_TRIAL_START, true),
        ("ключ идёт", keyed, today, true),
    ] {
        for (issued, open) in [(0, true), (2, true), (3, running), (4, running)] {
            if access.issue(when, issued) != open {
                wrong.push(format!("{case}, выпущено {issued}: выпуск {}", !open));
            }
        }
        if !running && access.report(Quarter::new(2026, 4).expect("квартал"), when) {
            wrong.push(format!(
                "{case}: первые документы открыли числа для расчёта"
            ));
        }
    }
    let left: Vec<usize> = (0..=4).map(free_left).collect();
    if left != [3, 2, 1, 0, 0] {
        wrong.push(format!("осталось без ключа: {left:?}"));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(FREE_DOCUMENTS, 3, "три документа — условия, п. 3 и 4.4");
}

/// Выпущенные считаются по данным базы (задача 135): с номером —
/// и аннулированные, — а черновики, и удалённые тоже, — нет.
#[test]
fn issued_documents_are_counted_by_their_numbers() {
    use crate::i18n::Lang;
    use crate::model::client::{Client, ClientData};
    use crate::model::country::Country;
    use crate::model::document::{DocKind, DocumentData, Item};
    use crate::model::money::Currency;
    use crate::model::profile::ProfileData;
    use crate::model::text::{Line, Lines};

    let at = Timestamp::from_unix_millis;
    let line = |text: &str| Line::new(text).expect("годный текст");
    let client = Client::create(
        ClientData {
            name: line("Acme GmbH"),
            country: Some(Country::ARMENIA),
            address: Lines::default(),
            tin: None,
            tax_id: Line::default(),
            currency: Some(Currency::Usd),
            lang: Some(Lang::En),
            payment_days: None,
        },
        at(500),
    )
    .expect("годный клиент");
    let mut profile = ProfileData::default();
    profile.name.en = line("IE Aram Petrosyan");
    let draft = || {
        Document::create(
            DocumentData {
                kind: DocKind::Invoice,
                client: client.id(),
                lang: Lang::En,
                currency: Currency::Usd,
                date: day(2026, 11, 2),
                service_date: day(2026, 11, 2),
                due: None,
                items: vec![Item {
                    text: line("Consulting"),
                    quantity_e3: 1_000,
                    price: 100_000,
                }],
                basis: None,
                recurring: None,
                rate: None,
                activity: None,
                income_kind: None,
                basis_issue: None,
            },
            at(1_000),
        )
        .expect("черновик")
    };
    let first = draft()
        .issue(&[], 0, Some(&profile), Some(None), &client, at(2_000))
        .expect("выпущен");
    let second = draft()
        .issue(
            std::slice::from_ref(&first),
            0,
            Some(&profile),
            Some(None),
            &client,
            at(3_000),
        )
        .expect("выпущен");
    let annulled = second
        .annul(day(2026, 11, 3), at(4_000))
        .expect("аннулирован")
        .expect("был действующим");
    let deleted = draft()
        .delete(at(5_000))
        .expect("удалён")
        .expect("был черновиком");
    assert_eq!(issued(&[]), 0);
    assert_eq!(issued(&[draft(), deleted.clone()]), 0);
    assert_eq!(issued(&[first.clone(), draft()]), 1);
    assert_eq!(issued(&[first, annulled, draft(), deleted]), 2);
}
