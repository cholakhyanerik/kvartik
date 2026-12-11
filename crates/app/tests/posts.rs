//! Посты и письма `docs/channels/posts.md` (задачи 33 и 36) говорят то же,
//! что программа и сайт: человек публикует их как есть, и пост, обещающий
//! другое, — дефект, как и такая страница (шапка файла).
//!
//! Молча ломается здесь вот что. Посты беты просят слова согласия с условиями
//! лицензии — те же, что страница «Купить» (`Key::BuyAccept`), — а новая
//! редакция условий меняет в них день: участник, приславший слова прежней
//! редакции, согласился с ней, а не с той, по которой выдан ключ. И текст
//! запуска обещал «14 дней — бесплатно и без регистрации», хотя с 0.0.162
//! пробного периода без ключа нет (`license::LAST_TRIAL_START`), а пробуют
//! ключом продавца на `license::TRIAL_KEY_DAYS` дней (задача 113). Оба
//! расхождения прожили в файле неделю после редакции от 21.11.2026 (найдено
//! 2026-11-27). С 0.0.219 первые `license::FREE_DOCUMENTS` документа у каждого
//! ИП выпускаются и без ключа (задача 135) — та же строка лендинга.
//!
//! И с Правила 15 (решение человека 2026-11-29) под каждым постом —
//! заметка «Структура»: какая строка или кадр — зацепка, польза, проблема
//! и сведения. Без проверки заметку забыли бы под первым же новым постом,
//! и пост ушёл бы в сеть с первой строкой о нас, как раздел 9. Тест видит,
//! что заметка есть и полна; хороша ли зацепка — решает человек.
//!
//! А с 2026-12-11 (решение человека, тоже Правило 15) текст каждого поста
//! кончается строкой хэштегов: 3–6, по делу, отдельной строкой после
//! сведений, у поста на двух языках — одна общая с тегами обоих. Разделы 9
//! и 11 опубликованы без них и не правятся, черновики получают строку перед
//! публикацией (`UNTAGGED`). По делу ли теги и нет ли чужих брендов —
//! решает человек: набор он утвердил 2026-12-11 (`docs/channels/plan.ru.md`,
//! «Хэштеги», без `#релокантыАрмения`), и тег поста не из этого набора —
//! придуманный агентом или снятый человеком — тест не пропускает.
//!
//! Тест машинный: читает файл с диска. Под wasm32 его нет — там нечего
//! читать.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;

use kvartik_core::i18n::{Key, Lang, fill, plural, t};
use kvartik_core::license::{FREE_DOCUMENTS, TRIAL_DAYS, TRIAL_KEY_DAYS};
use kvartik_core::model::date::Date;
use kvartik_core::release::Legal;

/// Текст файла одной строкой: без знаков цитаты `>` в начале строк,
/// с переносами и неразрывными пробелами — обычными. Пост делит фразу по
/// строкам где угодно, а таблица строк ставит неразрывный пробел перед
/// тире и в «30 дней».
fn flat(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.trim_start().trim_start_matches('>'))
        .collect();
    lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Файл как есть, строками.
fn posts_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/channels/posts.md");
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn posts() -> String {
    flat(&posts_text())
}

/// Месяцы по-английски полностью, как их пишет `Key::BuyAccept`. Свои:
/// полные английские месяцы `i18n::locale` наружу не отдаёт, а код
/// программы ради теста не меняется.
const EN_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// День редакции так, как его пишут слова согласия: «15.11.2026»
/// по-русски и по-армянски, «November 15, 2026» по-английски — полностью,
/// с месяцем: одни число и год («20, 2026») нашлись бы и в любой другой
/// английской дате того же числа, «December 20, 2026», и тест краснел бы зря.
fn edition_day(lang: Lang, day: Date) -> String {
    match lang {
        Lang::Am | Lang::Ru => format!("{:02}.{:02}.{}", day.day(), day.month(), day.year()),
        Lang::En => format!(
            "{} {}, {}",
            EN_MONTHS[usize::from(day.month() - 1)],
            day.day(),
            day.year()
        ),
    }
}

/// Срок словами языка — «30 дней», «30 days», «30 օր», как пишут лендинг
/// и окно (`Key::DaysOne`…), но с обычным пробелом.
fn days(lang: Lang, n: i32) -> String {
    let n = u64::from(n.unsigned_abs());
    flat(&fill(
        plural(lang, n, Key::DaysOne, Key::DaysFew, Key::DaysMany),
        &[&n.to_string()],
    ))
}

/// Слова согласия — только действующей редакции: каждая фраза согласия
/// в постах — целиком `Key::BuyAccept` своего языка, и ни одного дня
/// прежних редакций (`Legal::earlier`). Новая редакция условий — новый
/// день в `release.rs` и новые слова в таблице строк, и тест краснеет,
/// пока посты не поправлены.
#[test]
fn posts_ask_for_the_current_terms_edition() {
    let posts = posts();
    let mut wrong = Vec::new();
    for lang in Lang::ALL {
        let accept = flat(t(lang, Key::BuyAccept));
        if !posts.contains(&accept) {
            wrong.push(format!("{lang:?}: нет слов согласия «{accept}»"));
        }
        // Начало фразы — до дня редакции: так находится и фраза с другим
        // днём, которого нет среди прежних (опечатка).
        let stem = accept
            .split(|c: char| c.is_ascii_digit())
            .next()
            .unwrap_or_default();
        for (at, _) in posts.match_indices(stem) {
            if !posts[at..].starts_with(&accept) {
                let tail: String = posts[at..].chars().take(accept.chars().count()).collect();
                wrong.push(format!(
                    "{lang:?}: слова согласия не действующей редакции: «{tail}»"
                ));
            }
        }
        for &day in Legal::Terms.earlier() {
            let old = edition_day(lang, day);
            if posts.contains(&old) {
                wrong.push(format!("{lang:?}: день прежней редакции условий «{old}»"));
            }
        }
    }
    assert!(wrong.is_empty(), "docs/channels/posts.md: {wrong:#?}");
}

/// Пробуют программу ключом продавца, а не днями без ключа: срока прежнего
/// пробного периода (`license::TRIAL_DAYS`) в постах нет ни на одном языке,
/// а текст запуска (раздел 2, только по-русски) говорит о пробном ключе
/// словами лендинга и страницы «Купить» (`Key::WelcomeTrial` с первыми
/// документами без ключа, `license::FREE_DOCUMENTS`, и сроком
/// `license::TRIAL_KEY_DAYS`; задача 135).
#[test]
fn posts_offer_the_trial_key_and_no_days_without_one() {
    let posts = posts();
    let mut wrong = Vec::new();
    for lang in Lang::ALL {
        let old = days(lang, TRIAL_DAYS);
        if posts.contains(&old) {
            wrong.push(format!(
                "{lang:?}: «{old}» — пробного периода без ключа нет с 0.0.162"
            ));
        }
    }
    let count = FREE_DOCUMENTS as u64;
    let documents = fill(
        plural(
            Lang::Ru,
            count,
            Key::DocumentsOne,
            Key::DocumentsFew,
            Key::DocumentsMany,
        ),
        &[&count.to_string()],
    );
    let trial = flat(&fill(
        t(Lang::Ru, Key::WelcomeTrial),
        &[&documents, &days(Lang::Ru, TRIAL_KEY_DAYS)],
    ));
    if !posts.contains(&trial) {
        wrong.push(format!("Ru: нет слов о пробном ключе «{trial}»"));
    }
    assert!(wrong.is_empty(), "docs/channels/posts.md: {wrong:#?}");
}

/// Части заметки «Структура» — ровно эти имена и в этом порядке: порядок
/// поста по Правилу 15.
const PARTS: [&str; 4] = ["Зацепка", "Польза", "Проблема", "Сведения"];

/// Почему раздел `posts.md` пока без заметки «Структура» (`EXEMPT`) или без
/// строки хэштегов (`UNTAGGED`).
#[derive(Clone, Copy)]
enum Exempt {
    /// Письмо или ответ людям, а не пост: у них свой порядок (Правило 15).
    NotAPost,
    /// Опубликован до правила и здесь не правится (шапка `posts.md`).
    Published,
    /// Черновик, написанный до правила: приводится к нему перед
    /// публикацией. Переписан — номер уходит из списка, и тест начинает
    /// проверять раздел.
    Draft,
}

/// Разделы без заметки — по номеру `## N.`, с причиной у каждого. Список
/// только сокращается: новый раздел с постом в него не попадает.
const EXEMPT: [(u32, Exempt, &str); 9] = [
    (1, Exempt::Draft, "бета по-русски — черновик до Правила 15"),
    (
        2,
        Exempt::Draft,
        "запуск по-русски — черновик до Правила 15",
    ),
    (
        3,
        Exempt::Draft,
        "пост по-английски — черновик до Правила 15",
    ),
    (
        4,
        Exempt::Draft,
        "пост по-армянски — черновик до Правила 15",
    ),
    (5, Exempt::NotAPost, "письмо бухгалтерам — не пост"),
    // Шестой — решение агента 2026-11-29: заготовки ответов на частые
    // вопросы — ответы людям, как раздел 7, а не пост.
    (
        6,
        Exempt::NotAPost,
        "заготовки ответов на частые вопросы — не пост",
    ),
    (7, Exempt::NotAPost, "ответ участнику беты — не пост"),
    (
        8,
        Exempt::Draft,
        "сообщение под постом Russian team — черновик до Правила 15",
    ),
    (
        9,
        Exempt::Published,
        "пост в LinkedIn — опубликован 2026-11-29, до Правила 15, и не правится",
    ),
];

/// Последний раздел `posts.md` на день Правила 15 (2026-11-29): номер
/// выше в исключения не попадает.
const LAST_BEFORE_RULE: u32 = 9;

/// Разделитель частей поста на двух языках — отдельная строка в блоке ```
/// с текстом поста (как в разделе 9).
const PART_BREAK: &str = "———";

/// Раздел `posts.md`: номер из заголовка `## N. …` и строки до следующего
/// заголовка `## `. Строк внутри блоков ``` в нём нет: в блоке — текст
/// поста, и «Структура:» или `##` в нём — не заметка и не заголовок.
struct Section<'a> {
    number: u32,
    lines: Vec<&'a str>,
    /// Частей поста на двух языках: по каждому блоку ``` с разделителями
    /// `PART_BREAK` — их число и ещё одна; 0 — разделителей нет.
    parts: usize,
}

fn sections(text: &str) -> Vec<Section<'_>> {
    let mut out: Vec<Section<'_>> = Vec::new();
    // Строки шапки файла и раздела без номера — ничьи.
    let mut current = false;
    let mut fence = false;
    // Разделителей в открытом блоке ```.
    let mut breaks = 0;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            if fence
                && breaks > 0
                && current
                && let Some(section) = out.last_mut()
            {
                section.parts += breaks + 1;
            }
            breaks = 0;
            fence = !fence;
            continue;
        }
        if fence {
            if line.trim() == PART_BREAK {
                breaks += 1;
            }
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            let number = heading.split_once(". ").and_then(|(n, _)| n.parse().ok());
            current = number.is_some();
            if let Some(number) = number {
                out.push(Section {
                    number,
                    lines: Vec::new(),
                    parts: 0,
                });
            }
        } else if current && let Some(section) = out.last_mut() {
            section.lines.push(line);
        }
    }
    out
}

/// Пункт списка заметки: имя части (жирное или нет) и есть ли у него текст
/// после « — ».
fn part(item: &str) -> (String, bool) {
    match item.split_once(" —") {
        Some((name, text)) => (
            name.trim().trim_matches('*').to_owned(),
            !text.trim().is_empty(),
        ),
        None => (item.trim().trim_matches('*').to_owned(), false),
    }
}

/// Что не так с заметками «Структура» раздела; пусто — всё на месте.
/// Заметка — строка `Структура:` (или `Структура, по-армянски:` у поста на
/// двух языках) и под ней список `- **Часть** — текст` из четырёх частей
/// `PARTS` по порядку; продолжение пункта — строкой с отступом. Каждая
/// заметка раздела полна, и хотя бы одна есть, а у поста на двух языках
/// (`parts` — частей по разделителям `PART_BREAK`, 0 — их нет) заметок
/// столько же, сколько частей.
fn structure_problems(lines: &[&str], parts: usize) -> Vec<String> {
    let mut problems = Vec::new();
    let mut notes = 0;
    let mut at = 0;
    while at < lines.len() {
        let head = lines[at].trim_end();
        at += 1;
        if !(head.starts_with("Структура") && head.ends_with(':')) {
            continue;
        }
        notes += 1;
        while at < lines.len() && lines[at].trim().is_empty() {
            at += 1;
        }
        let mut items: Vec<(String, bool)> = Vec::new();
        while at < lines.len() {
            let line = lines[at];
            if let Some(item) = line.strip_prefix("- ") {
                items.push(part(item));
            } else if line.starts_with("  ") && !line.trim().is_empty() {
                if let Some(last) = items.last_mut() {
                    last.1 = true;
                }
            } else {
                break;
            }
            at += 1;
        }
        let names: Vec<&str> = items.iter().map(|(name, _)| name.as_str()).collect();
        if names != PARTS {
            problems.push(format!(
                "«{head}»: части {names:?}, а нужны {PARTS:?} в этом порядке"
            ));
        }
        for (name, _) in items.iter().filter(|(_, text)| !text) {
            problems.push(format!("«{head}»: у части «{name}» нет текста"));
        }
    }
    if notes == 0 {
        problems.push(
            "нет заметки «Структура»: строка `Структура:` и под ней `- **Зацепка** — …`, \
             `- **Польза** — …`, `- **Проблема** — …`, `- **Сведения** — …` (Правило 15)"
                .to_owned(),
        );
    }
    if parts > 1 && notes != parts {
        problems.push(format!(
            "пост на двух языках: частей {parts} (строки «{PART_BREAK}» в тексте поста), а заметок «Структура…:» — \
             {notes}; у каждой части своя"
        ));
    }
    problems
}

/// Под каждым постом — заметка «Структура» с четырьмя частями (Правило 15,
/// `.claude/rules/process/posts.md`, «Как проверять»). Исключения — `EXEMPT`,
/// и черновик, уже переписанный по правилу, из него уходит.
#[test]
fn every_post_has_its_structure_note() {
    let text = posts_text();
    let sections = sections(&text);
    let mut wrong = Vec::new();
    for (number, why, what) in EXEMPT {
        if number > LAST_BEFORE_RULE {
            wrong.push(format!(
                "раздел {number} («{what}») в исключениях: разделы после {LAST_BEFORE_RULE}-го написаны после Правила 15 \
                 и проверяются всегда"
            ));
        }
        let Some(section) = sections.iter().find(|section| section.number == number) else {
            wrong.push(format!(
                "раздел {number} («{what}») в исключениях, а в файле его нет — номера сдвинулись?"
            ));
            continue;
        };
        if matches!(why, Exempt::Draft)
            && structure_problems(&section.lines, section.parts).is_empty()
        {
            wrong.push(format!("раздел {number} переписан по Правилу 15 — убрать его из `EXEMPT`, и тест начнёт его проверять"));
        }
    }
    for section in &sections {
        if EXEMPT.iter().any(|(number, ..)| *number == section.number) {
            continue;
        }
        for problem in structure_problems(&section.lines, section.parts) {
            wrong.push(format!("раздел {}: {problem}", section.number));
        }
    }
    assert!(wrong.is_empty(), "docs/channels/posts.md: {wrong:#?}");
}

/// Разбор заметки — на образцах: сломанный разбор пропустил бы любой пост.
#[test]
fn structure_note_is_read_strictly() {
    let good = [
        "Структура:",
        "",
        "- **Зацепка** — первая строка: срок 20 января",
        "- **Польза** — числа полями формы",
        "- **Проблема** — курс ЦБ и сроки,",
        "  страх ошибиться",
        "- **Сведения** — ссылка, почта, оговорка",
    ];
    let plain = [
        "Структура, по-армянски:",
        "- Зацепка — а",
        "- Польза — б",
        "- Проблема — в",
        "- Сведения — г",
    ];
    let continued = [
        "Структура:",
        "- **Зацепка** —",
        "  а",
        "- **Польза** — б",
        "- **Проблема** — в",
        "- **Сведения** — г",
    ];
    let mut wrong = Vec::new();
    for (what, lines) in [
        ("полная", &good[..]),
        ("без жирного", &plain[..]),
        ("текст строкой ниже", &continued[..]),
    ] {
        let problems = structure_problems(lines, 0);
        if !problems.is_empty() {
            wrong.push(format!("{what}: зря {problems:?}"));
        }
    }
    let second: Vec<&str> = good
        .iter()
        .copied()
        .chain(["Структура, по-русски:", "- **Зацепка** — а"])
        .collect();
    let bad: [(&str, &[&str]); 7] = [
        ("нет заметки", &["Текст поста без заметки"]),
        (
            "нет части",
            &[
                "Структура:",
                "- **Зацепка** — а",
                "- **Проблема** — в",
                "- **Сведения** — г",
            ],
        ),
        (
            "другое имя",
            &[
                "Структура:",
                "- **Зацепка** — а",
                "- **Польза** — б",
                "- **Боль** — в",
                "- **Сведения** — г",
            ],
        ),
        (
            "не тот порядок",
            &[
                "Структура:",
                "- **Польза** — б",
                "- **Зацепка** — а",
                "- **Проблема** — в",
                "- **Сведения** — г",
            ],
        ),
        (
            "пустая часть",
            &[
                "Структура:",
                "- **Зацепка** —",
                "- **Польза** — б",
                "- **Проблема** — в",
                "- **Сведения** — г",
            ],
        ),
        (
            "лишняя часть",
            &[
                "Структура:",
                "- **Зацепка** — а",
                "- **Польза** — б",
                "- **Проблема** — в",
                "- **Сведения** — г",
                "- **Цена** — д",
            ],
        ),
        ("вторая заметка неполная", &second[..]),
    ];
    for (what, lines) in bad {
        if structure_problems(lines, 0).is_empty() {
            wrong.push(format!("{what}: не замечено"));
        }
    }
    // Пост на двух языках: частей — разделителей в блоке ``` и ещё одна,
    // и у каждой части своя полная заметка.
    let note = "- **Зацепка** — а\n- **Польза** — б\n- **Проблема** — в\n- **Сведения** — г\n";
    let one = format!(
        "## 1. Пост\n\n```text\nПо-армянски\n{PART_BREAK}\nПо-русски\n```\n\nСтруктура, по-армянски:\n{note}"
    );
    let two = format!("{one}\nСтруктура, по-русски:\n{note}");
    for (what, text, ok) in [
        ("на двух языках, одна заметка", &one, false),
        ("на двух языках, две заметки", &two, true),
    ] {
        let found = sections(text);
        let Some(section) = found.first() else {
            wrong.push(format!("{what}: раздела не нашлось"));
            continue;
        };
        if section.parts != 2 {
            wrong.push(format!("{what}: частей {}, а нужно 2", section.parts));
        }
        let problems = structure_problems(&section.lines, section.parts);
        if problems.is_empty() != ok {
            wrong.push(format!(
                "{what}: {}",
                if ok {
                    format!("зря {problems:?}")
                } else {
                    "не замечено".to_owned()
                }
            ));
        }
    }
    // Заметка в блоке ``` — текст поста, а не заметка; `## ` без номера
    // раздела не начинает и не продолжает; разделитель вне блока — не
    // разделитель частей поста.
    let text = "# Шапка\n\nСтруктура:\n\n## 1. Пост\n\n```text\nСтруктура:\n- **Зацепка** — а\n- **Польза** — б\n\
                - **Проблема** — в\n- **Сведения** — г\n## 2. Не заголовок\n```\n\n## Без номера\n\nСтруктура:\n\n\
                ## 10. Новый\n\nСтрока\n———\n";
    let found = sections(text);
    let numbers: Vec<u32> = found.iter().map(|section| section.number).collect();
    if numbers != [1, 10] {
        wrong.push(format!("разделы {numbers:?}, а нужны [1, 10]"));
    }
    if found.iter().any(|section| section.parts != 0) {
        wrong
            .push("разделитель вне блока ``` или пост без разделителя засчитан частями".to_owned());
    }
    if found
        .first()
        .is_some_and(|section| structure_problems(&section.lines, section.parts).is_empty())
    {
        wrong.push("заметка в блоке ``` засчитана".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Сколько хэштегов у поста: от и до (решение человека 2026-12-11) —
/// только по делу, без набивки.
const TAGS: std::ops::RangeInclusive<usize> = 3..=6;

/// Разделы без строки хэштегов — по номеру `## N.`, с причиной у каждого.
/// Список только сокращается: черновик или опубликованный пост, получивший
/// строку, из него уходит (тест напомнит сам), а новый раздел с постом
/// в него не попадает.
const UNTAGGED: [(u32, Exempt, &str); 12] = [
    (
        1,
        Exempt::Draft,
        "бета по-русски — черновик до правила о хэштегах",
    ),
    (
        2,
        Exempt::Draft,
        "запуск по-русски — черновик до правила о хэштегах",
    ),
    (
        3,
        Exempt::Draft,
        "пост по-английски — черновик до правила о хэштегах",
    ),
    (
        4,
        Exempt::Draft,
        "пост по-армянски — черновик до правила о хэштегах",
    ),
    (5, Exempt::NotAPost, "письмо бухгалтерам — не пост"),
    (6, Exempt::NotAPost, "заготовки ответов — не пост"),
    (7, Exempt::NotAPost, "ответ участнику беты — не пост"),
    (
        8,
        Exempt::Draft,
        "сообщение под постом Russian team — не публикуется",
    ),
    (
        9,
        Exempt::Published,
        "пост в LinkedIn — опубликован 2026-11-29 без хэштегов и не правится",
    ),
    (
        10,
        Exempt::NotAPost,
        "опрос участникам беты — сообщение, не пост",
    ),
    (
        11,
        Exempt::Published,
        "пост в LinkedIn — опубликован 2026-12-11 без хэштегов и не правится",
    ),
    (
        12,
        Exempt::Draft,
        "пост в Telegram — черновик до правила о хэштегах",
    ),
];

/// Последний раздел `posts.md` на день правила о хэштегах (2026-12-11):
/// номер выше в исключения не попадает.
const LAST_BEFORE_TAGS: u32 = 12;

/// Тексты постов по разделам: номер из `## N. …` и строки каждого блока
/// ```` ```text ````. В таком блоке — текст поста, как его публикуют, а
/// другие блоки (не `text`) — не пост.
fn post_blocks(text: &str) -> Vec<(u32, Vec<Vec<&str>>)> {
    let mut out: Vec<(u32, Vec<Vec<&str>>)> = Vec::new();
    let mut current = false;
    // Открытый блок: `Some(true)` — текст поста, `Some(false)` — другой.
    let mut fence: Option<bool> = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(info) = trimmed.strip_prefix("```") {
            match fence {
                Some(_) => fence = None,
                None => {
                    let post = info.trim() == "text";
                    fence = Some(post);
                    if post
                        && current
                        && let Some((_, blocks)) = out.last_mut()
                    {
                        blocks.push(Vec::new());
                    }
                }
            }
            continue;
        }
        match fence {
            Some(true) => {
                if current
                    && let Some((_, blocks)) = out.last_mut()
                    && let Some(block) = blocks.last_mut()
                {
                    block.push(line);
                }
            }
            Some(false) => {}
            None => {
                if let Some(heading) = line.strip_prefix("## ") {
                    let number = heading.split_once(". ").and_then(|(n, _)| n.parse().ok());
                    current = number.is_some();
                    if let Some(number) = number {
                        out.push((number, Vec::new()));
                    }
                }
            }
        }
    }
    out
}

/// Письмо, которым написан текст: армянское, кириллица или латиница.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Script {
    Armenian,
    Cyrillic,
    Latin,
}

fn script(c: char) -> Option<Script> {
    match c {
        '\u{0531}'..='\u{0587}' => Some(Script::Armenian),
        '\u{0400}'..='\u{04FF}' => Some(Script::Cyrillic),
        'A'..='Z' | 'a'..='z' => Some(Script::Latin),
        _ => None,
    }
}

/// Письмо, которого в тексте больше всего: язык части поста.
fn main_script(lines: &[&str]) -> Option<Script> {
    let mut counts = [0usize; 3];
    for c in lines.iter().flat_map(|line| line.chars()) {
        if let Some(found) = script(c) {
            counts[found as usize] += 1;
        }
    }
    let (at, count) = counts.iter().enumerate().max_by_key(|(_, count)| **count)?;
    (*count > 0).then_some([Script::Armenian, Script::Cyrillic, Script::Latin][at])
}

/// Строка из одних хэштегов — слов, начатых `#`.
fn tag_line(line: &str) -> Option<Vec<&str>> {
    let tags: Vec<&str> = line.split_whitespace().collect();
    (!tags.is_empty() && tags.iter().all(|tag| tag.starts_with('#'))).then_some(tags)
}

/// Что не так со строкой хэштегов текста поста; пусто — всё на месте.
/// Строка — последняя непустая строка блока, отдельной строкой после
/// сведений; в ней `TAGS` хэштегов — `#` и буквы, цифры или `_`, — без
/// повторов; других строк из хэштегов в блоке нет: у поста на двух языках
/// строка одна, общая, в конце, и в ней есть тег на языке каждой части
/// (части — по `PART_BREAK`).
fn tag_problems(block: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(last) = block.iter().rposition(|line| !line.trim().is_empty()) else {
        return vec!["пустой текст поста".to_owned()];
    };
    let Some(tags) = tag_line(block[last]) else {
        return vec![
            "нет строки хэштегов в самом конце текста поста (Правило 15, решение человека 2026-12-11)"
                .to_owned(),
        ];
    };
    if !TAGS.contains(&tags.len()) {
        problems.push(format!(
            "хэштегов {}, а нужно от {} до {}",
            tags.len(),
            TAGS.start(),
            TAGS.end()
        ));
    }
    let mut seen = Vec::new();
    for tag in &tags {
        let word = &tag[1..];
        if word.is_empty() || !word.chars().all(|c| c.is_alphanumeric() || c == '_') {
            problems.push(format!(
                "«{tag}» — не хэштег: после # только буквы, цифры и _"
            ));
        }
        let lower = tag.to_lowercase();
        if seen.contains(&lower) {
            problems.push(format!("«{tag}» — дважды"));
        }
        seen.push(lower);
    }
    let body = &block[..last];
    if body.iter().any(|line| tag_line(line).is_some()) {
        problems.push(
            "строка хэштегов не только в конце: у поста на двух языках она одна, общая".to_owned(),
        );
    }
    for part in body.split(|line| line.trim() == PART_BREAK) {
        let Some(want) = main_script(part) else {
            continue;
        };
        if !tags
            .iter()
            .any(|tag| tag.chars().find_map(script) == Some(want))
        {
            problems.push(format!("нет хэштега на языке части поста ({want:?})"));
        }
    }
    problems
}

/// Каждый пост кончается строкой хэштегов (Правило 15, решение человека
/// 2026-12-11; `.claude/rules/process/posts.md`, «Как проверять»).
/// Исключения — `UNTAGGED`, и раздел, получивший строку, из него уходит.
#[test]
fn every_post_ends_with_hashtags() {
    let text = posts_text();
    let found = post_blocks(&text);
    let mut wrong = Vec::new();
    for (number, why, what) in UNTAGGED {
        if number > LAST_BEFORE_TAGS {
            wrong.push(format!(
                "раздел {number} («{what}») в исключениях: разделы после {LAST_BEFORE_TAGS}-го написаны после правила \
                 о хэштегах и проверяются всегда"
            ));
        }
        let Some((_, blocks)) = found.iter().find(|(n, _)| *n == number) else {
            wrong.push(format!(
                "раздел {number} («{what}») в исключениях, а в файле его нет — номера сдвинулись?"
            ));
            continue;
        };
        if !matches!(why, Exempt::NotAPost)
            && !blocks.is_empty()
            && blocks.iter().all(|block| tag_problems(block).is_empty())
        {
            wrong.push(format!(
                "у раздела {number} строка хэштегов есть — убрать его из `UNTAGGED`, и тест начнёт его проверять"
            ));
        }
    }
    for (number, blocks) in &found {
        if UNTAGGED.iter().any(|(n, ..)| n == number) {
            continue;
        }
        if blocks.is_empty() {
            wrong.push(format!(
                "раздел {number}: нет текста поста блоком ```text — проверять нечего"
            ));
        }
        for block in blocks {
            for problem in tag_problems(block) {
                wrong.push(format!("раздел {number}: {problem}"));
            }
        }
    }
    assert!(wrong.is_empty(), "docs/channels/posts.md: {wrong:#?}");
}

/// Разбор строки хэштегов — на образцах: сломанный разбор пропустил бы
/// любой пост.
#[test]
fn hashtag_line_is_read_strictly() {
    let good: [(&str, &[&str]); 3] = [
        (
            "по-русски",
            &["Текст поста по-русски.", "", "#Kvartik #ИП #налогсоборота"],
        ),
        (
            "на двух языках, одна строка",
            &[
                "Հայերեն տեքստ",
                PART_BREAK,
                "Русский текст",
                "",
                "#Kvartik #ԱՁ #շրջանառությանհարկ #ИП #налог_с_оборота #Армения",
            ],
        ),
        (
            "по-английски",
            &["English text", "#Kvartik #Armenia #TurnoverTax", ""],
        ),
    ];
    let bad: [(&str, &[&str]); 9] = [
        ("нет строки", &["Текст поста по-русски."]),
        (
            "теги внутри фразы",
            &["Текст поста по-русски, #Kvartik #ИП #налогсоборота"],
        ),
        ("мало", &["Текст поста.", "#Kvartik #ИП"]),
        (
            "много",
            &[
                "Текст поста.",
                "#Kvartik #ИП #налог #оборот #Армения #Ереван #бета",
            ],
        ),
        ("повтор", &["Текст поста.", "#Kvartik #ИП #ип"]),
        (
            "знак в теге",
            &["Текст поста.", "#Kvartik #ИП #налог-с-оборота"],
        ),
        ("пустой тег", &["Текст поста.", "#Kvartik #ИП # #налог"]),
        (
            "строка в середине",
            &[
                "Հայերեն տեքստ",
                "#Kvartik #ԱՁ #Հայաստան",
                PART_BREAK,
                "Русский текст",
                "#Kvartik #ИП #Армения",
            ],
        ),
        (
            "нет тега второго языка",
            &[
                "Հայերեն տեքստ",
                PART_BREAK,
                "Русский текст",
                "#Kvartik #ԱՁ #Հայաստան",
            ],
        ),
    ];
    let mut wrong = Vec::new();
    for (what, block) in good {
        let problems = tag_problems(block);
        if !problems.is_empty() {
            wrong.push(format!("{what}: зря {problems:?}"));
        }
    }
    for (what, block) in bad {
        if tag_problems(block).is_empty() {
            wrong.push(format!("{what}: не замечено"));
        }
    }
    // Блок не `text` — не пост, а `## ` в блоке — не заголовок.
    let text = "## 13. Пост\n\n```text\nТекст\n## 14. Не заголовок\n#Kvartik #ИП #Армения\n```\n\n\
                ```json\n{\"a\": 1}\n```\n";
    let found = post_blocks(text);
    let shape: Vec<(u32, usize)> = found
        .iter()
        .map(|(number, blocks)| (*number, blocks.len()))
        .collect();
    if shape != [(13, 1)] {
        wrong.push(format!("разделы и блоки {shape:?}, а нужно [(13, 1)]"));
    }
    if found
        .first()
        .and_then(|(_, blocks)| blocks.first())
        .is_none_or(|block| !tag_problems(block).is_empty())
    {
        wrong.push("строка хэштегов блока ```text не прочитана".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// План каналов, где лежит утверждённый набор хэштегов.
fn plan_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/channels/plan.ru.md");
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Утверждённые хэштеги: слова с `#` в `` `…` `` строк таблицы раздела
/// `## Хэштеги…` плана каналов. Теги вне таблицы — в словах «чего в наборах
/// нет» и в заметке «почему так» — не набор.
fn approved_tags(plan: &str) -> Vec<&str> {
    let mut inside = false;
    let mut tags = Vec::new();
    for line in plan.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            inside = heading.starts_with("Хэштеги");
            continue;
        }
        if !inside || !line.trim_start().starts_with('|') {
            continue;
        }
        for code in line.split('`').skip(1).step_by(2) {
            tags.extend(code.split_whitespace().filter(|word| word.starts_with('#')));
        }
    }
    tags
}

/// Теги постов — только из набора, который утвердил человек
/// (`docs/channels/plan.ru.md`, «Хэштеги»; решение человека 2026-12-11,
/// Правило 9: набор — слова, и новый тег — его решение). Без проверки
/// снятый им `#релокантыАрмения` или тег, придуманный агентом под новый
/// пост, ушли бы в сеть так же молча, как прежде слова прежней редакции.
#[test]
fn every_hashtag_is_from_the_approved_set() {
    let plan = plan_text();
    let approved = approved_tags(&plan);
    let mut wrong = Vec::new();
    if approved.is_empty() {
        wrong.push("в plan.ru.md нет таблицы раздела «Хэштеги» — нечем сверять".to_owned());
    }
    let text = posts_text();
    for (number, blocks) in post_blocks(&text) {
        for block in &blocks {
            let Some(last) = block.iter().rposition(|line| !line.trim().is_empty()) else {
                continue;
            };
            let Some(tags) = tag_line(block[last]) else {
                continue;
            };
            for tag in tags {
                if !approved.contains(&tag) {
                    wrong.push(format!(
                        "раздел {number}: «{tag}» — не из утверждённого набора (plan.ru.md, «Хэштеги»)"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "docs/channels/posts.md: {wrong:#?}");
}

/// Набор читается только из таблицы своего раздела — на образце: теги
/// в словах раздела, в строке таблицы вне `` `…` `` и в таблице другого
/// раздела — не набор.
#[test]
fn approved_tags_are_read_from_their_table() {
    let plan = "## Решения\n\n| Сеть | Строка |\n|---|---|\n| Где-то | `#чужой` |\n\n\
                ## Хэштеги — утверждённый набор\n\nНе ставим `#бизнес`.\n\n\
                | Сеть | Язык | Строка |\n|---|---|---|\n\
                | LinkedIn | русский, без #вне_строки | `#Kvartik #ИП` |\n| Telegram | армянский | `#ԱՁ` |\n\
                | Facebook | как LinkedIn | — |\n\n## Дальше\n\n| a | `#после` |\n";
    let tags = approved_tags(plan);
    assert_eq!(
        tags,
        ["#Kvartik", "#ИП", "#ԱՁ"],
        "набор из таблицы раздела «Хэштеги»"
    );
}
