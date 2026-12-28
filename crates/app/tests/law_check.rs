//! Список актов еженедельной сверки законов (skill `law-check`, 2026-12-28)
//! против файла правил: сверка смотрит новые редакции только тех актов, что
//! в списке, и забытый акт молчит — ни ошибки, ни строки отчёта (rule K1).
//! Так 2026-12-28 нашли, что в задании routine не было прежней редакции
//! приказа N 300-Ն (arlis 223829), а у трёх актов стоял прежний день сверки.
//!
//! Акт списка, которого нет в файле правил, — не ошибка: на нём стоят другие
//! задачи (расчётные документы, ՀԴՄ, документы нерезидента).
//!
//! Тест машинный: читает файлы с диска. Под wasm32 его нет — там нечего
//! читать.
#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

const ARLIS: &str = "https://www.arlis.am/hy/acts/";

fn text(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .replace("\r\n", "\n")
}

/// Акты arlis файла правил и самый поздний день сверки каждого. У второго акта
/// записи (`also`) своего дня нет — он сверен в день записи.
fn acts_of_the_rules(value: &Value, day: &str, acts: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(fields) => {
            let day = fields.get("checked").and_then(Value::as_str).unwrap_or(day);
            if let Some(url) = fields.get("url").and_then(Value::as_str)
                && url.starts_with(ARLIS)
            {
                let known = acts.entry(url.to_owned()).or_default();
                // Дни записаны ГГГГ-ММ-ДД: порядок строк — порядок дней.
                if known.as_str() < day {
                    day.clone_into(known);
                }
            }
            for field in fields.values() {
                acts_of_the_rules(field, day, acts);
            }
        }
        Value::Array(items) => {
            for item in items {
                acts_of_the_rules(item, day, acts);
            }
        }
        _ => {}
    }
}

/// Строки списка skill — `- <адрес> | <ГГГГ-ММ-ДД> | <закон>`: адрес и день.
fn acts_of_the_skill(skill: &str) -> Vec<(String, String)> {
    skill
        .lines()
        .filter_map(|line| {
            let mut parts = line.strip_prefix("- ")?.splitn(3, " | ");
            let (url, day, law) = (parts.next()?, parts.next()?, parts.next()?);
            (url.starts_with(ARLIS) && !law.trim().is_empty())
                .then(|| (url.to_owned(), day.to_owned()))
        })
        .collect()
}

/// Чего не хватает списку: акта, свежего дня или единственной строки.
fn problems(rules: &BTreeMap<String, String>, skill: &[(String, String)]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (url, checked) in rules {
        match skill
            .iter()
            .filter(|(listed, _)| listed == url)
            .collect::<Vec<_>>()[..]
        {
            [] => wrong.push(format!("{url}: на нём стоит am.json, а в списке его нет")),
            [(_, day)] if day.as_str() < checked.as_str() => wrong.push(format!(
                "{url}: в списке сверен {day}, а в am.json — {checked}"
            )),
            [_] => {}
            _ => wrong.push(format!("{url}: в списке не один раз")),
        }
    }
    wrong
}

#[test]
fn the_law_check_lists_every_act_of_the_rules() {
    let rules: Value =
        serde_json::from_str(&text("crates/core/rules/am.json")).expect("файл правил — JSON");
    let mut acts = BTreeMap::new();
    acts_of_the_rules(&rules, "", &mut acts);
    assert!(acts.len() > 20, "актов в am.json нашлось {}", acts.len());
    let skill = acts_of_the_skill(&text(".claude/skills/law-check/SKILL.md"));
    let wrong = problems(&acts, &skill);
    assert!(wrong.is_empty(), "{wrong:#?}");

    // И сам тест краснеет: без любого из актов списка и со старым днём.
    for gone in acts.keys() {
        let fewer: Vec<_> = skill
            .iter()
            .filter(|(url, _)| url != gone)
            .cloned()
            .collect();
        assert_eq!(problems(&acts, &fewer).len(), 1, "{gone}: пропажу не видно");
    }
    let old: Vec<_> = skill
        .iter()
        .map(|(url, _)| (url.clone(), "2026-01-01".to_owned()))
        .collect();
    assert_eq!(problems(&acts, &old).len(), acts.len());
}
