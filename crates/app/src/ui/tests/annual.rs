//! Браузерные тесты годовых платежей (задача 20): всё окно в настоящем DOM
//! и настоящей IndexedDB. Профиль и доход кладутся в базу командами ядра —
//! их формы проверяют свои тесты; суммы посчитаны вручную.

use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::date::Date;
use kvartik_core::model::ledger::{Flow, Operation, OperationData};
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::profile::{Person, Profile, Residency};
use kvartik_core::model::text::Line;
use kvartik_core::tax::{annual, paid};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{Element, HtmlElement};

use super::documents::{commit, forget_device, profile};
use super::{button, field, mount_at, sleep, stored_profile, type_into, wait_for};
use crate::platform::{clock, set_hash};
use crate::store::Writes;
use crate::store::device::Device;

/// Адрес экрана годовых платежей — договор с закладками
/// (`.claude/rules/features/ui.md`, «Разделы — экранами»).
const ANNUAL: &str = "#/annual";

fn drams(lang: Lang, drams: i64) -> String {
    i18n::money(lang, Money::new(drams, Currency::Amd))
}

/// Текст первого элемента `selector`; `None` — его нет.
fn text_of(host: &HtmlElement, selector: &str) -> Option<String> {
    host.query_selector(selector)
        .ok()
        .flatten()
        .and_then(|element| element.text_content())
}

/// Адрес ссылки `selector`; `None` — её нет.
fn href_of(host: &HtmlElement, selector: &str) -> Option<String> {
    host.query_selector(selector)
        .ok()
        .flatten()
        .and_then(|element| element.get_attribute("href"))
}

/// Пары «подпись — значение» карточки платежа с заголовком `title`;
/// `None` — такой карточки нет. Сумма ищется в своей карточке и в своей
/// строке: число шкалы в заметке или сумма соседнего платежа её не
/// подменят.
fn pairs(host: &HtmlElement, title: &str) -> Option<Vec<(String, String)>> {
    let cards = host.query_selector_all("#annual .annual-line").ok()?;
    let card = (0..cards.length())
        .filter_map(|at| cards.item(at))
        .map(JsCast::unchecked_into::<Element>)
        .find(|card| text_of(card.unchecked_ref(), "h3").as_deref() == Some(title))?;
    let rows = card.query_selector_all("dl.pairs > div").ok()?;
    Some(
        (0..rows.length())
            .filter_map(|at| rows.item(at))
            .map(JsCast::unchecked_into::<HtmlElement>)
            .map(|row| {
                (
                    text_of(&row, "dt").unwrap_or_default(),
                    text_of(&row, "dd").unwrap_or_default(),
                )
            })
            .collect(),
    )
}

/// Пустая база с профилем этого человека и доходом 1 000 000 ֏ в январе
/// года ближайшего срока; возвращает этот год.
async fn seed(person: Person) -> u16 {
    seed_with(person, false).await
}

/// Как [`seed`], а `micro` — этот год отмечен в профиле
/// микропредпринимательством (задача 100).
async fn seed_with(person: Person, micro: bool) -> u16 {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let now = clock::now();
    let year = annual::due_year(today, Some(&person));
    let mut data = profile();
    data.person = person;
    if micro {
        data.micro.insert(year);
    }
    let saved = Profile::save(None, data, now)
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&earned(Date::new(year, 1, 15), 1_000_000));
    commit(writes).await;
    year
}

/// Доход `drams` в день `date`.
fn earned(date: Option<Date>, drams: i64) -> Operation {
    Operation::create(
        OperationData {
            flow: Flow::Income,
            date: date.expect("день есть"),
            paid: None,
            amount: Money::new(drams, Currency::Amd),
            rate: None,
            text: Line::new("Разработка").expect("текст"),
            client: None,
            supplier: Line::default(),
            proof: None,
            nature: None,
            cost: None,
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        clock::now(),
    )
    .expect("годная запись")
}

/// Тексты всех элементов `selector`.
fn texts(host: &HtmlElement, selector: &str) -> Vec<String> {
    host.query_selector_all(selector)
        .map(|found| {
            (0..found.length())
                .filter_map(|at| found.item(at))
                .filter_map(|node| node.text_content())
                .collect()
        })
        .unwrap_or_default()
}

/// Открыть экран налога и дождаться строки к годовым платежам: «Сверьте
/// расчёт с бухгалтером» есть и на экране годовых платежей, и ждать надо
/// саму строку.
async fn tax_entry(host: &HtmlElement) -> Option<String> {
    set_hash("#/tax");
    for _ in 0..100 {
        if let Some(entry) = text_of(host, "#tax .annual-entry") {
            return Some(entry);
        }
        sleep(50).await;
    }
    None
}

/// Гражданин 1990 года, ИП с 2022 года, с доходом 1 000 000 ֏ в году
/// ближайшего срока. Годовые платежи за этот год — вручную: налог на
/// прибыль 12 × 5 000 = 60 000, соцплатёж — столько же, гербовый сбор
/// 12 000 (оборот до 12 000 000), к 20 апреля следующего года — 132 000.
/// Главный экран показывает это карточкой со сроком, экран годовых
/// платежей — итогом и карточками платежей, стрелка листает год, а экран
/// налога ведёт к годовым платежам строкой; посчитано всё.
#[wasm_bindgen_test]
async fn annual_payments_are_shown_on_home_and_their_screen() {
    let year = seed(Person {
        birth_year: Some(1990),
        pension_joined: None,
        pension_applied: None,
        residency: Some(Residency::Citizen),
        resident: None,
        registered: Date::new(2022, 5, 12),
        turnover_applied: None,
        stops: Vec::new(),
    })
    .await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    let title = fill(t(lang, Key::AnnualFor), &[&year.to_string()]);
    let total = drams(lang, 132_000);
    let due = Date::new(year + 1, 4, 20).expect("день есть");
    let due_text = fill(t(lang, Key::AnnualDue), &[&i18n::date(lang, due)]);
    if !wait_for(&host, &title).await {
        wrong.push("на главном нет карточки годовых платежей".to_owned());
    }
    match text_of(&host, "#home .annual-card") {
        Some(card)
            if card.contains(&total)
                && card.contains(&due_text)
                && !card.contains(t(lang, Key::AnnualPartialCard)) => {}
        other => wrong.push(format!("карточка на главном: {other:?}")),
    }
    if href_of(&host, "#home .annual-card").as_deref() != Some(ANNUAL) {
        wrong.push(format!(
            "карточка ведёт не туда: {:?}",
            href_of(&host, "#home .annual-card")
        ));
    }

    set_hash(ANNUAL);
    if !wait_for(&host, t(lang, Key::AnnualSumOf)).await {
        wrong.push("экран годовых платежей не открылся".to_owned());
    }
    match text_of(&host, "#annual .hero-card") {
        Some(hero) if hero.contains(&total) && !hero.contains(t(lang, Key::AnnualPartial)) => {}
        other => wrong.push(format!("итог на экране: {other:?}")),
    }
    let months = fill(
        t(lang, Key::AnnualTimes),
        &[
            &fill(t(lang, Key::MonthsMany), &["12"]),
            &drams(lang, 5_000),
        ],
    );
    let deadline = (
        t(lang, Key::AnnualDueLabel).to_owned(),
        i18n::date(lang, due),
    );
    let turnover = fill(t(lang, Key::AnnualStampTurnover), &[&year.to_string()]);
    for (title, expected) in [
        (
            Key::AnnualProfit,
            vec![(months.clone(), drams(lang, 60_000)), deadline.clone()],
        ),
        (
            Key::AnnualSocial,
            vec![(months.clone(), drams(lang, 60_000)), deadline.clone()],
        ),
        (
            Key::AnnualStamp,
            vec![
                (turnover, drams(lang, 1_000_000)),
                (t(lang, Key::AnnualStampSum).to_owned(), drams(lang, 12_000)),
                deadline.clone(),
            ],
        ),
    ] {
        let got = pairs(&host, t(lang, title));
        if got.as_ref() != Some(&expected) {
            wrong.push(format!(
                "карточка «{}»: {got:?}, а не {expected:?}",
                t(lang, title)
            ));
        }
    }
    if pairs(&host, t(lang, Key::AnnualHealth)).is_none_or(|pairs| pairs.is_empty()) {
        wrong.push("нет карточки медстраховки".to_owned());
    }
    let back: Option<HtmlElement> = host
        .query_selector(&format!(
            "#annual button[aria-label=\"{}\"]",
            t(lang, Key::AnnualPrevYear)
        ))
        .ok()
        .flatten()
        .map(JsCast::unchecked_into);
    match back {
        Some(back) => back.click(),
        None => wrong.push("нет стрелки прошлого года".to_owned()),
    }
    sleep(100).await;
    let previous = fill(t(lang, Key::AnnualYear), &[&(year - 1).to_string()]);
    if !text_of(&host, "#annual .quarter-name").is_some_and(|name| name.contains(&previous)) {
        wrong.push(format!("стрелка не перелистнула на «{previous}»"));
    }

    match tax_entry(&host).await {
        Some(entry)
            if entry.contains(&title)
                && entry.contains(&total)
                && !entry.contains(t(lang, Key::AnnualPartialShort)) => {}
        other => wrong.push(format!("строка на экране налога: {other:?}")),
    }
    if href_of(&host, "#tax .annual-entry a.entry").as_deref() != Some(ANNUAL) {
        wrong.push(format!(
            "строка ведёт не туда: {:?}",
            href_of(&host, "#tax .annual-entry a.entry")
        ));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "годовые платежи: {wrong:#?}");
}

/// Срок помесячного взноса медстраховки — с 2027 года (ՀՕ-459-Ն, ст. 45,
/// ч. 1, п. 6; по прочтению программы — до 20-го числа следующего месяца,
/// ст. 14, ч. 4) — на экране годовых платежей словами языка, по-английски
/// порядковым числом: «by the 20th of the next month», а не «by day 20»
/// (правка человека 2026-11-26). Год с помесячным взносом — стрелкой вперёд
/// от года ближайшего срока, а ждёт тест строку срока, а не время.
#[wasm_bindgen_test]
async fn the_monthly_premium_is_due_by_the_20th() {
    let year = seed(Person {
        birth_year: Some(1990),
        pension_joined: None,
        pension_applied: None,
        residency: Some(Residency::Citizen),
        resident: None,
        registered: Date::new(2022, 5, 12),
        turnover_applied: None,
        stops: Vec::new(),
    })
    .await;
    let lang = Lang::En;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at(ANNUAL);
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::AnnualSumOf)).await {
        wrong.push("экран годовых платежей не открылся".to_owned());
    }
    let monthly = year.max(2027);
    for _ in year..monthly {
        let next: Option<HtmlElement> = host
            .query_selector(&format!(
                "#annual button[aria-label=\"{}\"]",
                t(lang, Key::AnnualNextYear)
            ))
            .ok()
            .flatten()
            .map(JsCast::unchecked_into);
        match next {
            Some(next) => next.click(),
            None => wrong.push("нет стрелки следующего года".to_owned()),
        }
    }
    let due = (
        t(lang, Key::AnnualDueLabel).to_owned(),
        "by the 20th of the next month".to_owned(),
    );
    let title = fill(t(lang, Key::AnnualYear), &[&monthly.to_string()]);
    let mut got = None;
    for _ in 0..100 {
        got = pairs(&host, t(lang, Key::AnnualHealth));
        let turned =
            text_of(&host, "#annual .quarter-name").is_some_and(|name| name.contains(&title));
        if turned && got.as_ref().is_some_and(|pairs| pairs.contains(&due)) {
            break;
        }
        sleep(50).await;
    }
    if !got.as_ref().is_some_and(|pairs| pairs.contains(&due)) {
        wrong.push(format!(
            "срок медстраховки {monthly} года: {got:?}, а не {due:?}"
        ));
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "медстраховка помесячно: {wrong:#?}");
}

/// Помесячный взнос медстраховки 2027 года посчитан и тому, кого закон прямо
/// не называет, — ИП без дохода за 2026 год и вставшему на учёт позже
/// (ՀՕ-459-Ն, ст. 45, ч. 1, п. 6), — и экран годовых платежей говорит это на
/// трёх языках, слова — рукой (решение человека 2026-12-28, задача 185). Год —
/// из записи правил: за 2026-й, хоть экран и о 2027-м.
#[wasm_bindgen_test]
async fn the_monthly_premium_names_whom_the_law_is_silent_about() {
    let year = seed(Person {
        birth_year: Some(1990),
        pension_joined: None,
        pension_applied: None,
        residency: Some(Residency::Citizen),
        resident: None,
        registered: Date::new(2022, 5, 12),
        turnover_applied: None,
        stops: Vec::new(),
    })
    .await;
    let monthly = year.max(2027);
    let mut wrong = Vec::new();
    for (lang, want) in [
        (
            Lang::Ru,
            "Если дохода за 2026 год вы не декларировали или встали на учёт позже, платите ли вы, закон прямо не говорит",
        ),
        (
            Lang::En,
            "If you declared no income for 2026 or registered later, the law doesn't say directly whether you pay",
        ),
        (
            Lang::Am,
            "Եթե 2026 թվականի համար եկամուտ չեք հայտարարագրել կամ հաշվառվել եք ավելի ուշ, օրենքն ուղղակիորեն չի \
             ասում՝ արդյոք պետք է վճարեք",
        ),
    ] {
        Device::new().set_ui_lang(lang);
        let (host, mounted) = mount_at(ANNUAL);
        if !wait_for(&host, t(lang, Key::AnnualSumOf)).await {
            wrong.push(format!("{lang:?}: экран годовых платежей не открылся"));
        }
        for _ in year..monthly {
            let next: Option<HtmlElement> = host
                .query_selector(&format!(
                    "#annual button[aria-label=\"{}\"]",
                    t(lang, Key::AnnualNextYear)
                ))
                .ok()
                .flatten()
                .map(JsCast::unchecked_into);
            match next {
                Some(next) => next.click(),
                None => wrong.push(format!("{lang:?}: нет стрелки следующего года")),
            }
        }
        if !wait_for(&host, want).await {
            wrong.push(format!("{lang:?}: на экране {monthly} года нет «{want}»"));
        }
        drop(mounted);
        host.remove();
        set_hash("");
    }
    forget_device();
    assert!(wrong.is_empty(), "кого закон не называет: {wrong:#?}");
}

/// ИП 1990 года рождения, вставший на учёт в 2022-м, с этим гражданством.
fn ie_of(residency: Residency) -> Person {
    Person {
        birth_year: Some(1990),
        pension_joined: None,
        pension_applied: None,
        residency: Some(residency),
        resident: None,
        registered: Date::new(2022, 5, 12),
        turnover_applied: None,
        stops: Vec::new(),
    }
}

/// Строка о других группах, за которые платит государство (KV-191, решение
/// человека 2026-12-29), — на экране годовых платежей у помесячного взноса и
/// только у гражданина: группы ՀՕ-459-Ն, ст. 11, ч. 2, п. 3 и 8 — граждане-
/// резиденты. У иностранца со статусом взнос тот же, а строки нет. Сумма у
/// обоих прежняя — 10 800 ֏ в месяц. Конец строки — «пока статус не записан,
/// платите в срок» (KV-195). Слова — рукой, на трёх языках.
#[wasm_bindgen_test]
async fn only_a_citizen_is_told_of_the_other_groups() {
    let mut wrong = Vec::new();
    for residency in [Residency::Citizen, Residency::ForeignWithStatus] {
        let year = seed(ie_of(residency)).await;
        let monthly = year.max(2027);
        for (lang, want) in [
            (
                Lang::Ru,
                "Если вы резидент и у вас инвалидность или вы один из родителей ребёнка с инвалидностью, по закону взнос за вас платит \
                 государство (ст.\u{a0}11, ч.\u{a0}2, п.\u{a0}3 и\u{a0}8; ч.\u{a0}3), а сумма здесь этого не учитывает: \
                 уточните в Фонде всеобщего медицинского страхования, а пока статус не записан, платите в срок.",
            ),
            (
                Lang::En,
                "If you are a resident and have a disability or are one parent of a child with a disability, by law the state pays the \
                 premium for you (Art.\u{a0}11(2)(3) and\u{a0}(8); 11(3)), and the amount here doesn't take that into \
                 account: check with the Universal Health Insurance Fund, and until the status is on record, pay on time.",
            ),
            (
                Lang::Am,
                "Եթե ռեզիդենտ եք և ունեք հաշմանդամություն կամ հաշմանդամություն ունեցող երեխայի ծնողներից մեկն եք, օրենքով ձեր \
                 փոխարեն ապահովագրավճարը վճարում է պետությունը (հոդված\u{a0}11, մաս\u{a0}2, կետեր\u{a0}3 և\u{a0}8, \
                 մաս\u{a0}3), իսկ այստեղ նշված գումարը դա հաշվի չի առնում. ճշտեք Առողջության համընդհանուր ապահովագրության \
                 հիմնադրամում, իսկ քանի դեռ կարգավիճակը գրանցված չէ, վճարեք ժամկետում։",
            ),
        ] {
            Device::new().set_ui_lang(lang);
            let (host, mounted) = mount_at(ANNUAL);
            if !wait_for(&host, t(lang, Key::AnnualSumOf)).await {
                wrong.push(format!(
                    "{residency:?} {lang:?}: экран годовых платежей не открылся"
                ));
            }
            for _ in year..monthly {
                let next: Option<HtmlElement> = host
                    .query_selector(&format!(
                        "#annual button[aria-label=\"{}\"]",
                        t(lang, Key::AnnualNextYear)
                    ))
                    .ok()
                    .flatten()
                    .map(JsCast::unchecked_into);
                match next {
                    Some(next) => next.click(),
                    None => wrong.push(format!("{lang:?}: нет стрелки следующего года")),
                }
            }
            // Год с помесячным взносом — по словам о нём: они у обоих.
            let law = fill(t(lang, Key::AnnualHealthMonthLaw), &["2026", "2026"]);
            if !wait_for(&host, &law).await {
                wrong.push(format!(
                    "{residency:?} {lang:?}: на экране {monthly} года нет помесячного взноса"
                ));
            }
            let times = text_of(&host, "#annual").map_or(0, |text| text.matches(want).count());
            if times != usize::from(residency == Residency::Citizen) {
                wrong.push(format!(
                    "{residency:?} {lang:?}: слов о других группах {times}"
                ));
            }
            let sum = drams(lang, 10_800);
            if !pairs(&host, t(lang, Key::AnnualHealth))
                .is_some_and(|pairs| pairs.iter().any(|(label, _)| label.contains(&sum)))
            {
                wrong.push(format!("{residency:?} {lang:?}: взнос не по {sum} в месяц"));
            }
            drop(mounted);
            host.remove();
            set_hash("");
        }
    }
    forget_device();
    assert!(wrong.is_empty(), "другие группы: {wrong:#?}");
}

/// Под годовой ставкой 2026 года, 129 600 ֏ одной суммой, гражданин видит, что за
/// резидента с инвалидностью и за одного из родителей ребёнка с инвалидностью
/// платит государство и где спросить о возврате (ՀՕ-459-Ն, ст. 46, ч. 16; решение
/// человека 2026-12-29, KV-195). «Платите в срок» здесь нет: срок, 20.07.2026,
/// прошёл. У иностранца со статусом сумма та же, а строки нет; нет её и у
/// гражданина, который за 2026 год не платит: оборот за 2025 год не больше
/// порога, учёт с 2026 года. Слова — рукой, на трёх языках.
#[wasm_bindgen_test]
async fn the_yearly_premium_tells_only_a_citizen_who_pays_of_the_refund() {
    let mut wrong = Vec::new();
    clock::pretend_today(Date::new(2026, 12, 30));
    let words = [
        (
            Lang::Ru,
            "Если вы резидент и у вас инвалидность или вы один из родителей ребёнка с инвалидностью, по закону взнос за вас платит \
             государство (ст.\u{a0}11, ч.\u{a0}2, п.\u{a0}3 и\u{a0}8; ч.\u{a0}3), а сумма здесь этого не учитывает. Если вы уже заплатили, спросите о \
             возврате в Фонде всеобщего медицинского страхования (ст.\u{a0}46, ч.\u{a0}16).",
        ),
        (
            Lang::En,
            "If you are a resident and have a disability or are one parent of a child with a disability, by law the state pays the \
             premium for you (Art.\u{a0}11(2)(3) and\u{a0}(8); 11(3)), and the amount here doesn't take that into account. If you've \
             already paid, ask the Universal Health Insurance Fund about a refund (Art.\u{a0}46(16)).",
        ),
        (
            Lang::Am,
            "Եթե ռեզիդենտ եք և ունեք հաշմանդամություն կամ հաշմանդամություն ունեցող երեխայի ծնողներից մեկն եք, օրենքով ձեր \
             փոխարեն ապահովագրավճարը վճարում է պետությունը (հոդված\u{a0}11, մաս\u{a0}2, կետեր\u{a0}3 և\u{a0}8, մաս\u{a0}3), իսկ այստեղ նշված գումարը \
             դա հաշվի չի առնում։ Եթե արդեն վճարել եք, վերադարձի մասին հարցրեք Առողջության համընդհանուր ապահովագրության \
             հիմնադրամում (հոդված\u{a0}46, մաս\u{a0}16)։",
        ),
    ];
    let new_ie = Person {
        registered: Date::new(2026, 3, 2),
        ..ie_of(Residency::Citizen)
    };
    // Кто, доход за 2025 год и что под взносом: годовая ставка — со строкой
    // или без неё — или почему взноса нет.
    let cases = [
        (
            "гражданин",
            ie_of(Residency::Citizen),
            3_000_000,
            Key::AnnualHealthYearWhy,
            true,
        ),
        (
            "иностранец",
            ie_of(Residency::ForeignWithStatus),
            3_000_000,
            Key::AnnualHealthYearWhy,
            false,
        ),
        (
            "ниже порога",
            ie_of(Residency::Citizen),
            1_000_000,
            Key::AnnualHealthBelow,
            false,
        ),
        ("новый ИП", new_ie, 0, Key::AnnualHealthNewIe, false),
    ];
    for (who, person, before, reason, told) in cases {
        let year = seed(person).await;
        if year != 2026 {
            wrong.push(format!("{who}: год экрана — {year}"));
        }
        if before > 0 {
            let mut writes = Writes::default();
            writes.insert(&earned(Date::new(2025, 6, 10), before));
            commit(writes).await;
        }
        for (lang, want) in words {
            Device::new().set_ui_lang(lang);
            let (host, mounted) = mount_at(ANNUAL);
            // Слова причины — до первой подстановки или после неё: год у них
            // первым словом.
            let because = t(lang, reason)
                .split("{}")
                .max_by_key(|piece| piece.len())
                .unwrap_or_default();
            if !wait_for(&host, because).await {
                wrong.push(format!("{who} {lang:?}: нет «{because}»"));
            }
            let all = text_of(&host, "#annual").unwrap_or_default();
            if all.matches(want).count() != usize::from(told) {
                wrong.push(format!("{who} {lang:?}: строки о возврате: {all}"));
            }
            // Слов помесячного взноса — «платите в срок» — у годовой ставки нет.
            if all.contains(t(lang, Key::AnnualHealthOtherGroups)) {
                wrong.push(format!("{who} {lang:?}: слова помесячного взноса"));
            }
            let sum = drams(lang, 129_600);
            let paid = pairs(&host, t(lang, Key::AnnualHealth))
                .is_some_and(|pairs| pairs.iter().any(|(_, value)| value.contains(&sum)));
            if paid != (reason == Key::AnnualHealthYearWhy) {
                wrong.push(format!("{who} {lang:?}: сумма {sum}: {paid}"));
            }
            drop(mounted);
            host.remove();
            set_hash("");
        }
    }
    clock::pretend_today(None);
    forget_device();
    assert!(wrong.is_empty(), "годовая ставка и возврат: {wrong:#?}");
}

/// В сам день срока напоминание на главном говорит «заплатите сегодня», а не
/// «за рабочий день до срока»: 20.01.2027 — у первого взноса, 19.09.2027,
/// воскресенье, — у взноса со сроком 20.09.2027; накануне рабочим днём,
/// 19.01.2027, — прежние слова (решение человека 2026-12-29, KV-195). Экран
/// сроков в тот же день не меняется: под списком — прежняя строка.
#[wasm_bindgen_test]
async fn on_the_last_day_the_window_says_pay_today() {
    let mut wrong = Vec::new();
    for (today, late) in [
        (Date::new(2027, 1, 19), false),
        (Date::new(2027, 1, 20), true),
        (Date::new(2027, 9, 19), true),
    ] {
        clock::pretend_today(today);
        seed(ie_of(Residency::Citizen)).await;
        for lang in Lang::ALL {
            let early = t(lang, Key::DeadlinesPayPremiumEarly);
            let now = t(lang, Key::DeadlinesPayPremiumToday);
            let premium = t(lang, Key::DeadlineHealthMonth)
                .split("{}")
                .next()
                .unwrap_or_default();
            Device::new().set_ui_lang(lang);
            let (host, mounted) = mount_at("#/");
            let mut rows = Vec::new();
            for _ in 0..100 {
                rows = texts(&host, "#home .deadline-reminder li");
                if rows.iter().any(|row| row.contains(premium)) {
                    break;
                }
                sleep(50).await;
            }
            let (want, other) = if late { (now, early) } else { (early, now) };
            let said = rows.iter().filter(|row| row.contains(want)).count();
            if said != 1
                || rows.iter().any(|row| row.contains(other))
                || rows
                    .iter()
                    .any(|row| row.contains(want) && !row.contains(premium))
            {
                wrong.push(format!("{today:?} {lang:?}: напоминание: {rows:#?}"));
            }
            drop(mounted);
            host.remove();

            let (host, mounted) = mount_at("#/deadlines");
            let mut hints = Vec::new();
            for _ in 0..100 {
                hints = texts(&host, "#deadlines p.hint");
                if hints.iter().any(|hint| hint == early) {
                    break;
                }
                sleep(50).await;
            }
            let all = text_of(&host, "#deadlines").unwrap_or_default();
            if hints.iter().filter(|hint| *hint == early).count() != 1 || all.contains(now) {
                wrong.push(format!("{today:?} {lang:?}: экран сроков: {hints:#?}"));
            }
            drop(mounted);
            host.remove();
            set_hash("");
        }
    }
    clock::pretend_today(None);
    forget_device();
    assert!(wrong.is_empty(), "последний день взноса: {wrong:#?}");
}

/// Когда взнос медстраховки считается уплаченным (ՀՕ-459-Ն, ст. 15, ч. 7;
/// решение человека 2026-12-29), окно говорит 15.01.2027, за пять дней до
/// 20.01.2027: в напоминании на главном — в строке взноса, один раз и ни в
/// какой другой; на экране сроков — один раз под списком, сразу за словами
/// о налоге, а не под каждым сроком. У иностранца без статуса взноса нет — нет
/// и этих слов, а слова о налоге остались.
#[wasm_bindgen_test]
async fn a_premium_says_in_the_window_when_it_counts_as_paid() {
    let mut wrong = Vec::new();
    clock::pretend_today(Date::new(2027, 1, 15));
    for (residency, langs) in [
        (Residency::Citizen, &Lang::ALL[..]),
        (Residency::ForeignWithoutStatus, &[Lang::Ru][..]),
    ] {
        seed(ie_of(residency)).await;
        let insured = residency == Residency::Citizen;
        for &lang in langs {
            let words = match lang {
                Lang::Ru => {
                    "Взнос медстраховки считается уплаченным в день, когда деньги поступили в бюджет (закон ՀՕ-459-Ն, ст.\u{a0}15, ч.\u{a0}7): платите хотя бы за рабочий день до срока."
                }
                Lang::En => {
                    "The health insurance premium counts as paid on the day the money reaches the budget (Law ՀՕ-459-Ն, \
                     Art.\u{a0}15(7)): pay at least one working day before the deadline."
                }
                Lang::Am => {
                    "Առողջության ապահովագրավճարը վճարված է համարվում այն օրը, երբ գումարը մուտքագրվել է բյուջե (ՀՕ-459-Ն օրենք, հոդված\u{a0}15, մաս\u{a0}7). վճարեք ժամկետից առնվազն մեկ աշխատանքային օր առաջ։"
                }
            };
            let premium = t(lang, Key::DeadlineHealthMonth)
                .split("{}")
                .next()
                .unwrap_or_default();
            Device::new().set_ui_lang(lang);
            let (host, mounted) = mount_at("#/deadlines");
            let mut listed = Vec::new();
            for _ in 0..100 {
                listed = texts(&host, "#deadlines ul.deadlines > li");
                if !listed.is_empty() {
                    break;
                }
                sleep(50).await;
            }
            if listed.iter().any(|row| row.contains(premium)) != insured {
                wrong.push(format!(
                    "{residency:?} {lang:?}: взнос в списке: {listed:#?}"
                ));
            }
            if listed.iter().any(|row| row.contains(words)) {
                wrong.push(format!("{lang:?}: слова — под сроком: {listed:#?}"));
            }
            let hints = texts(&host, "#deadlines p.hint");
            let at = |wanted: &str| hints.iter().position(|hint| hint == wanted);
            let tax = at(&paid::pay_early(lang));
            let under = hints.iter().filter(|hint| hint.contains(words)).count();
            if tax.is_none()
                || under != usize::from(insured)
                || insured && at(words) != tax.map(|tax| tax + 1)
            {
                wrong.push(format!("{residency:?} {lang:?}: под списком: {hints:#?}"));
            }
            drop(mounted);
            host.remove();

            let (host, mounted) = mount_at("#/");
            let mut rows = Vec::new();
            for _ in 0..100 {
                rows = texts(&host, "#home .deadline-reminder li");
                // Без взноса напоминать 15 января не о чем: срок квартала — на
                // карточке налога, — и ждать нечего, кроме неё.
                if !rows.is_empty() || !insured && !texts(&host, "#home .hero-card").is_empty() {
                    break;
                }
                sleep(50).await;
            }
            let said: Vec<&String> = rows.iter().filter(|row| row.contains(words)).collect();
            if said.len() != usize::from(insured)
                || said
                    .iter()
                    .any(|row| !row.contains(premium) || row.matches(words).count() != 1)
            {
                wrong.push(format!("{residency:?} {lang:?}: напоминание: {rows:#?}"));
            }
            drop(mounted);
            host.remove();
            set_hash("");
        }
    }
    clock::pretend_today(None);
    forget_device();
    assert!(wrong.is_empty(), "день уплаты взноса в окне: {wrong:#?}");
}

/// Нажать ответ `answer` в группе полей с заголовком `legend`; `false` —
/// такой группы или ответа нет.
pub(super) fn choose(host: &HtmlElement, legend: &str, answer: &str) -> bool {
    let Ok(groups) = host.query_selector_all("fieldset.group") else {
        return false;
    };
    let group = (0..groups.length())
        .filter_map(|at| groups.item(at))
        .map(JsCast::unchecked_into::<HtmlElement>)
        .find(|group| text_of(group, "legend").as_deref() == Some(legend));
    let choice = group.and_then(|group| {
        let choices = group.query_selector_all("label.choice").ok()?;
        (0..choices.length())
            .filter_map(|at| choices.item(at))
            .map(JsCast::unchecked_into::<Element>)
            .find(|choice| choice.text_content().as_deref() == Some(answer))
            .and_then(|choice| choice.query_selector("input").ok().flatten())
    });
    match choice {
        Some(input) => {
            input.unchecked_into::<HtmlElement>().click();
            true
        }
        None => false,
    }
}

/// Гражданин 1950 года рождения, ИП с 2022 года: вопросы профиля решают то,
/// что без них было словами. Форма спрашивает день заявления о фонде, только
/// когда вступил сам, а резидентство — только у гражданина; ответы ложатся
/// в базу, а экран платежей называет день заявления и говорит, что взнос
/// платит государство.
#[wasm_bindgen_test]
async fn profile_answers_settle_annual_payments() {
    let year = seed(Person {
        birth_year: Some(1950),
        pension_joined: None,
        pension_applied: None,
        residency: Some(Residency::Citizen),
        resident: None,
        registered: Date::new(2022, 5, 12),
        turnover_applied: None,
        stops: Vec::new(),
    })
    .await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at(ANNUAL);
    let mut wrong = Vec::new();
    if !wait_for(&host, &fill(t(lang, Key::AnnualHealthElderly), &["65"])).await {
        wrong.push("нет просьбы ответить о резидентстве".to_owned());
    }

    set_hash("#/profile");
    if !wait_for(&host, t(lang, Key::ProfilePerson)).await {
        wrong.push("экран профиля не открылся".to_owned());
    }
    let rows = host
        .query_selector_all("#profile button.entry")
        .expect("селектор годен");
    let row = (0..rows.length())
        .filter_map(|at| rows.item(at))
        .map(JsCast::unchecked_into::<HtmlElement>)
        .find(|row| {
            row.text_content()
                .is_some_and(|text| text.contains(t(lang, Key::ProfilePerson)))
        });
    match row {
        Some(row) => row.click(),
        None => wrong.push("в итоге профиля нет строки «О вас»".to_owned()),
    }
    sleep(100).await;

    let (joined, day_label) = (t(lang, Key::PensionJoined), t(lang, Key::PensionApplied));
    let (question, yes, no) = (
        t(lang, Key::ResidentQuestion),
        t(lang, Key::Yes),
        t(lang, Key::No),
    );
    let text = || host.text_content().unwrap_or_default();
    if text().contains(day_label) {
        wrong.push("день заявления спрашивают до ответа о вступлении".to_owned());
    }
    if !choose(&host, joined, yes) {
        wrong.push("нет вопроса о вступлении в накопительную пенсию".to_owned());
    }
    sleep(50).await;
    if !text().contains(day_label) {
        wrong.push("вступившего сам не спрашивают о дне заявления".to_owned());
    }
    if !choose(&host, joined, no) {
        wrong.push("нет ответа «нет» о вступлении".to_owned());
    }
    sleep(50).await;
    if text().contains(day_label) {
        wrong.push("о дне заявления спрашивают того, кто не вступал".to_owned());
    }
    choose(&host, joined, yes);
    sleep(50).await;
    let applied = Date::new(year - 1, 3, 10).expect("день есть");
    match field(&host, day_label, 0) {
        Some(input) => type_into(&input, &applied.iso()),
        None => wrong.push("нет поля дня заявления".to_owned()),
    }
    // Вопрос о резидентстве — только гражданину.
    if !choose(
        &host,
        t(lang, Key::ProfileResidency),
        t(lang, Key::ResidencyForeignWithStatus),
    ) {
        wrong.push("нет выбора гражданства".to_owned());
    }
    sleep(50).await;
    if text().contains(question) {
        wrong.push("о резидентстве спрашивают иностранца".to_owned());
    }
    choose(
        &host,
        t(lang, Key::ProfileResidency),
        t(lang, Key::ResidencyCitizen),
    );
    sleep(50).await;
    if !choose(&host, question, yes) {
        wrong.push("гражданина 1950 года не спрашивают о резидентстве".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("в форме нет «Сохранить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSaved)).await {
        wrong.push("сохранение не подтвердилось".to_owned());
    }
    match stored_profile().await {
        Ok(Some(saved)) => {
            let person = &saved.data().person;
            if person.pension_joined != Some(true)
                || person.pension_applied != Some(applied)
                || person.resident != Some(true)
            {
                wrong.push(format!("в базе не то: {person:?}"));
            }
        }
        other => wrong.push(format!("в базе профиля нет: {other:?}")),
    }

    set_hash(ANNUAL);
    let joined_note = fill(
        t(lang, Key::AnnualSocialJoined),
        &[&i18n::date(lang, applied)],
    );
    if !wait_for(&host, &joined_note).await {
        wrong.push("экран платежей не называет день заявления".to_owned());
    }
    if !text().contains(&fill(t(lang, Key::AnnualHealthStatePays), &["65"])) {
        wrong.push("экран платежей не говорит, что взнос платит государство".to_owned());
    }
    let months = fill(
        t(lang, Key::AnnualTimes),
        &[
            &fill(t(lang, Key::MonthsMany), &["12"]),
            &drams(lang, 5_000),
        ],
    );
    let social = pairs(&host, t(lang, Key::AnnualSocial)).unwrap_or_default();
    if social.first() != Some(&(months, drams(lang, 60_000))) {
        wrong.push(format!("соцплатёж: {social:?}"));
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "ответы профиля: {wrong:#?}");
}

/// Без даты регистрации и года рождения: месяцы — с января, соцплатёж не
/// известен. Итог — то, что известно: налог на прибыль 60 000 и гербовый
/// сбор 12 000, 72 000 ֏ (вручную), — и каждое место говорит, что посчитано
/// не всё, а экран просит заполнить профиль (Правило 6).
#[wasm_bindgen_test]
async fn annual_payments_say_what_is_missing() {
    let year = seed(Person {
        birth_year: None,
        pension_joined: None,
        pension_applied: None,
        residency: Some(Residency::Citizen),
        resident: None,
        registered: None,
        turnover_applied: None,
        stops: Vec::new(),
    })
    .await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    let title = fill(t(lang, Key::AnnualFor), &[&year.to_string()]);
    let known = drams(lang, 72_000);
    if !wait_for(&host, &title).await {
        wrong.push("на главном нет карточки годовых платежей".to_owned());
    }
    match text_of(&host, "#home .annual-card") {
        Some(card) if card.contains(&known) && card.contains(t(lang, Key::AnnualPartialCard)) => {}
        other => wrong.push(format!("карточка на главном: {other:?}")),
    }

    set_hash(ANNUAL);
    if !wait_for(&host, t(lang, Key::AnnualSumOf)).await {
        wrong.push("экран годовых платежей не открылся".to_owned());
    }
    // «Отложите … — к сроку наберётся то, что посчитано», а в месяц срока —
    // «нужна вся сумма»: сколько в месяц, зависит от сегодняшнего дня.
    let partial_saving = t(lang, Key::AnnualSavePartial)
        .rsplit("{}")
        .next()
        .unwrap_or_default();
    match text_of(&host, "#annual .hero-card") {
        Some(hero)
            if hero.contains(&known)
                && hero.contains(t(lang, Key::AnnualPartial))
                && (hero.contains(partial_saving)
                    || hero.contains(t(lang, Key::AnnualSaveLast))) => {}
        other => wrong.push(format!("итог на экране: {other:?}")),
    }
    let notice = text_of(&host, "#annual .notice").unwrap_or_default();
    for key in [Key::AnnualAskRegistered, Key::AnnualAskBirthYear] {
        if !notice.contains(t(lang, key)) {
            wrong.push(format!("экран не просит: «{}»", t(lang, key)));
        }
    }
    let screen = text_of(&host, "#annual").unwrap_or_default();
    let from_january = fill(
        t(lang, Key::AnnualRegistrationUnknown),
        &[&year.to_string()],
    );
    if !screen.contains(&from_january) {
        wrong.push("налог на прибыль не говорит, что месяцы — с января".to_owned());
    }
    let unknown = (t(lang, Key::AnnualUnknown).to_owned(), String::new());
    if pairs(&host, t(lang, Key::AnnualSocial)).as_deref() != Some(&[unknown][..]) {
        wrong.push(format!(
            "соцплатёж: {:?}",
            pairs(&host, t(lang, Key::AnnualSocial))
        ));
    }

    match tax_entry(&host).await {
        Some(entry)
            if entry.contains(&known) && entry.contains(t(lang, Key::AnnualPartialShort)) => {}
        other => wrong.push(format!("строка на экране налога: {other:?}")),
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "неполные годовые платежи: {wrong:#?}");
}

/// Год микропредпринимательства (задача 101): соцплатёж самозанятого не
/// обязателен — ответ ՊԵԿ ԿՊ//3-3/16168-2026, — и карточка говорит «Не
/// обязателен» словами, а не «Не посчитан», с объяснением под ним; итог к
/// сроку — один гербовый сбор, 12 000 ֏ (оборот 1 000 000 ֏ — нижняя ступень),
/// и он полный, без «посчитано не всё».
#[wasm_bindgen_test]
async fn a_micro_year_shows_the_social_payment_as_not_mandatory() {
    let year = seed_with(
        Person {
            birth_year: Some(1990),
            pension_joined: None,
            pension_applied: None,
            residency: Some(Residency::Citizen),
            resident: None,
            registered: Date::new(2022, 5, 12),
            turnover_applied: None,
            stops: Vec::new(),
        },
        true,
    )
    .await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    set_hash(ANNUAL);
    // У года микропредпринимательства итог — свой заголовок: налога на
    // прибыль нет, а соцплатёж — ниже.
    if !wait_for(&host, t(lang, Key::AnnualSumOfMicro)).await {
        wrong.push("экран годовых платежей не открылся".to_owned());
    }
    let optional = (t(lang, Key::AnnualOptional).to_owned(), String::new());
    if pairs(&host, t(lang, Key::AnnualSocial)).as_deref() != Some(&[optional][..]) {
        wrong.push(format!(
            "соцплатёж {year}: {:?}",
            pairs(&host, t(lang, Key::AnnualSocial))
        ));
    }
    if !text_of(&host, "#annual")
        .unwrap_or_default()
        .contains(t(lang, Key::AnnualSocialSelfEmployed))
    {
        wrong.push("под соцплатежом нет слов о добровольном платеже".to_owned());
    }
    match text_of(&host, "#annual .hero-card") {
        Some(hero)
            if hero.contains(&drams(lang, 12_000))
                && !hero.contains(t(lang, Key::AnnualPartial)) => {}
        other => wrong.push(format!("итог на экране: {other:?}")),
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "год микропредпринимательства: {wrong:#?}");
}

/// Заявление нового ИП о налоге с оборота (полный прогон 2026-11-10, п. 7):
/// учтённый сегодня видит на главном экране карточку с последним днём — с дня
/// учёта, а не за неделю. «Подано» с сегодняшним днём пишет день в профиль,
/// карточка уходит, а слова о сделанном остаются с «Вернуть», которое снимает
/// отметку и возвращает карточку. Пока открыта форма профиля, карточки нет,
/// а в форме есть поле этого дня.
#[wasm_bindgen_test]
async fn a_new_ie_is_reminded_of_the_turnover_application() {
    let today = clock::today().expect("часы с датой");
    seed(Person {
        birth_year: Some(1990),
        pension_joined: None,
        pension_applied: None,
        residency: Some(Residency::Citizen),
        resident: None,
        registered: Some(today),
        turnover_applied: None,
        stops: Vec::new(),
    })
    .await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    let due = kvartik_core::tax::deadlines::new_ie_due(today).expect("правило заявления есть");
    let card = fill(t(lang, Key::ApplyDue), &[&i18n::date(lang, due)]);
    if !wait_for(&host, &card).await {
        wrong.push(format!("на главном нет карточки «{card}»"));
    }
    match button(&host, &[t(lang, Key::ApplyMark)]) {
        Some(mark) => mark.click(),
        None => wrong.push("нет кнопки «Подано»".to_owned()),
    }
    let marked = fill(t(lang, Key::ApplyMarked), &[&i18n::date(lang, today)]);
    if !wait_for(&host, &marked).await {
        wrong.push(format!("нет слов «{marked}»"));
    }
    match stored_profile().await {
        Ok(Some(profile)) if profile.data().person.turnover_applied == Some(today) => {}
        other => wrong.push(format!("день подачи не записан: {other:?}")),
    }
    if host.text_content().is_some_and(|text| text.contains(&card)) {
        wrong.push("отмеченная карточка осталась".to_owned());
    }
    match button(&host, &[t(lang, Key::DocUnannul)]) {
        Some(undo) => undo.click(),
        None => wrong.push("нет «Вернуть» у отметки".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ApplyUnmarked)).await || !wait_for(&host, &card).await {
        wrong.push("«Вернуть» не сняло отметку или не вернуло карточку".to_owned());
    }
    match stored_profile().await {
        Ok(Some(profile)) if profile.data().person.turnover_applied.is_none() => {}
        other => wrong.push(format!("отметка не снята: {other:?}")),
    }

    set_hash("#/profile");
    if !wait_for(&host, t(lang, Key::ProfileEdit)).await {
        wrong.push("экран профиля не открылся".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileEdit)]) {
        Some(open) => open.click(),
        None => wrong.push("нет «Изменить профиль»".to_owned()),
    }
    sleep(100).await;
    if field(&host, t(lang, Key::TurnoverApplied), 0).is_none() {
        wrong.push("в форме нет поля дня подачи".to_owned());
    }
    set_hash("#/");
    sleep(300).await;
    if host.text_content().is_some_and(|text| text.contains(&card)) {
        wrong.push("карточка видна при открытой форме профиля".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(wrong.is_empty(), "заявление нового ИП: {wrong:#?}");
}

/// День подачи заявления о микропредпринимательстве на год `year` в базе;
/// `Err` — профиль не прочитался.
async fn micro_applied(year: u16) -> Result<Option<Date>, String> {
    match stored_profile().await {
        Ok(Some(profile)) => Ok(profile.data().micro_applied_in(year)),
        other => Err(format!("{other:?}")),
    }
}

/// «Подано» у заявления о микропредпринимательстве (задача 139): на экране
/// сроков у заявления на отмеченный год — поле дня и «Подано», которое пишет
/// день в профиль; отмеченное — словами с днём и «Вернуть», которое его
/// снимает. Форма профиля, открытая до отметки и сохранённая с правкой после
/// неё, дня не стирает: дни она берёт из профиля транзакции записи.
#[wasm_bindgen_test]
async fn a_micro_application_is_marked_filed_on_the_deadlines_screen() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    // Год, чей срок заявления (20 февраля с переносом) ещё впереди: он — на
    // экране сроков, который смотрит на год вперёд.
    let year = if today < Date::new(today.year(), 2, 20).expect("день есть") {
        today.year()
    } else {
        today.year() + 1
    };
    let mut data = profile();
    data.person.residency = Some(Residency::Citizen);
    data.person.birth_year = Some(1990);
    data.micro.insert(year);
    let saved = Profile::save(None, data, clock::now())
        .expect("годный профиль")
        .expect("новый");
    let mut writes = Writes::default();
    writes.insert(&saved);
    commit(writes).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/profile");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::ProfileEdit)).await {
        wrong.push("экран профиля не открылся".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileEdit)]) {
        Some(open) => open.click(),
        None => wrong.push("нет «Изменить профиль»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSave)).await {
        wrong.push("форма профиля не открылась".to_owned());
    }

    set_hash("#/deadlines");
    let what = fill(t(lang, Key::DeadlineMicroApplication), &[&year.to_string()]);
    // На самом экране сроков: те же слова есть и в «Ближайших сроках» главного
    // (задача 168), и ожидание по всему окну кончалось раньше экрана.
    let mut listed = false;
    for _ in 0..100 {
        if super::section_text(&host, "deadlines").contains(&what) {
            listed = true;
            break;
        }
        sleep(50).await;
    }
    if !listed {
        wrong.push(format!("на экране сроков нет «{what}»"));
    }
    match button(&host, &[t(lang, Key::ApplyMark)]) {
        Some(mark) => mark.click(),
        None => wrong.push("нет кнопки «Подано»".to_owned()),
    }
    let marked = fill(t(lang, Key::DeadlineAppliedOn), &[&i18n::date(lang, today)]);
    if !wait_for(&host, &marked).await {
        wrong.push(format!("нет слов «{marked}»"));
    }
    match micro_applied(year).await {
        Ok(Some(day)) if day == today => {}
        other => wrong.push(format!("день подачи не записан: {other:?}")),
    }

    // Форма, открытая до отметки, сохраняет правку телефона — день остаётся.
    set_hash("#/profile");
    match field(&host, t(lang, Key::ProfilePhone), 0) {
        Some(input) => type_into(&input, "+374 10 000000"),
        None => wrong.push("в форме нет поля телефона".to_owned()),
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("в форме нет «Сохранить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSaved)).await {
        wrong.push("сохранение не подтвердилось".to_owned());
    }
    match stored_profile().await {
        Ok(Some(profile))
            if profile.data().phone.as_str() == "+374 10 000000"
                && profile.data().micro_applied_in(year) == Some(today) => {}
        other => wrong.push(format!("форма стёрла день подачи: {other:?}")),
    }

    set_hash("#/deadlines");
    if !wait_for(&host, &marked).await {
        wrong.push(format!("после формы нет «{marked}»"));
    }
    match button(&host, &[t(lang, Key::DocUnannul)]) {
        Some(undo) => undo.click(),
        None => wrong.push("нет «Вернуть» у отметки".to_owned()),
    }
    let mut removed = false;
    for _ in 0..100 {
        if micro_applied(year).await == Ok(None)
            && button(&host, &[t(lang, Key::ApplyMark)]).is_some()
        {
            removed = true;
            break;
        }
        sleep(50).await;
    }
    if !removed {
        wrong.push("«Вернуть» не сняло отметку".to_owned());
    }

    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    assert!(
        wrong.is_empty(),
        "«Подано» у заявления о микропредпринимательстве: {wrong:#?}"
    );
}

/// ՍՊԸ (задача 148, этап 2): его профиль кладёт копия или код другого
/// устройства, а не окно. Годовых платежей «за себя» у него нет: на главном
/// их карточки нет, строка экрана налога говорит «у ООО их нет», а экран
/// годовых платежей — почему, и что о годовом расчёте налога на прибыль
/// закон прямо не говорит, без карточек платежей; срок этого расчёта — на
/// экране сроков со словами, почему он там (этап 3). О взаимосвязанных лицах
/// он не ответил — экран налога называет это пропуском, а слов ԱՁ о доле
/// в фирме у него нет.
#[wasm_bindgen_test]
async fn an_llc_has_no_annual_payments_and_is_asked_about_related_parties() {
    use kvartik_core::model::activity::ActivityCode;
    use kvartik_core::model::profile::{LegalForm, ProfileData, Regime};
    crate::store::delete_database(crate::store::DB_NAME).await;
    let today = clock::today().expect("часы с датой");
    let now = clock::now();
    let line = |text: &str| Line::new(text).expect("в тесте — годный текст");
    let mut data = ProfileData {
        form: LegalForm::Llc,
        activities: vec![ActivityCode::parse("62.01.0").expect("годный код")],
        regime: Some(Regime::Turnover),
        person: Person {
            registered: Date::new(2022, 5, 12),
            ..Person::default()
        },
        ..ProfileData::default()
    };
    data.name.ru = line("Пример");
    data.director.name.ru = line("Анна Акопян");
    let saved = Profile::save(None, data, now)
        .expect("годный профиль")
        .expect("новый");
    let income = Operation::create(
        OperationData {
            flow: Flow::Income,
            date: today.quarter().first_day(),
            paid: None,
            amount: Money::new(1_000_000, Currency::Amd),
            rate: None,
            text: Line::new("Разработка").expect("текст"),
            client: None,
            supplier: Line::default(),
            proof: None,
            nature: None,
            cost: None,
            activity: None,
            income_kind: None,
            attachments: Vec::new(),
        },
        now,
    )
    .expect("годная запись");
    let mut writes = Writes::default();
    writes.insert(&saved);
    writes.insert(&income);
    commit(writes).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/");
    let mut wrong = Vec::new();
    let mut home = false;
    for _ in 0..100 {
        if text_of(&host, "#home .hero-card").is_some() {
            home = true;
            break;
        }
        sleep(50).await;
    }
    if !home {
        wrong.push("на главном нет карточки налога".to_owned());
    }
    if let Some(card) = text_of(&host, "#home .annual-card") {
        wrong.push(format!("на главном карточка годовых у ՍՊԸ: {card}"));
    }

    match tax_entry(&host).await {
        Some(entry) if entry.contains(t(lang, Key::AnnualOrganizationShort)) => {}
        other => wrong.push(format!("строка годовых на экране налога: {other:?}")),
    }
    if !wait_for(&host, t(lang, Key::TaxRelatedUnknown)).await {
        wrong.push("экран налога не назвал ответ о взаимосвязанных лицах".to_owned());
    }
    if text_of(&host, "#tax").is_some_and(|tax| tax.contains(t(lang, Key::RelatedShare))) {
        wrong.push("у ՍՊԸ слова ԱՁ о доле в фирме".to_owned());
    }

    set_hash(ANNUAL);
    if !wait_for(&host, t(lang, Key::AnnualOrganization)).await {
        wrong.push("экран годовых не сказал, что у ՍՊԸ их нет".to_owned());
    }
    // Год на налоге с оборота — и срок расчёта на экране сроков стоит: слова
    // о нём есть (этап 3).
    match text_of(&host, "#annual") {
        Some(screen)
            if screen.contains(t(lang, Key::AnnualProfitReturn))
                && screen.contains(t(lang, Key::AnnualProfitReturnDeadline)) => {}
        other => wrong.push(format!("о годовом расчёте налога на прибыль: {other:?}")),
    }
    if host
        .query_selector("#annual .annual-line")
        .ok()
        .flatten()
        .is_some()
    {
        wrong.push("у ՍՊԸ карточки платежей".to_owned());
    }

    // Годовой расчёт налога на прибыль — на экране сроков, на всякий случай,
    // и строка под ним говорит почему (задача 148, этап 3; решение человека
    // 2026-12-08). Какой год в окне сроков — зависит от сегодня: до 20 апреля
    // — прошлый, потом — этот.
    set_hash("#/deadlines");
    if !wait_for(&host, t(lang, Key::DeadlineProfitReturnWhy)).await {
        wrong.push("на экране сроков нет строки о годовом расчёте ՍՊԸ".to_owned());
    }
    let named = |screen: &str| {
        [today.year() - 1, today.year()].iter().any(|year| {
            screen.contains(&fill(
                t(lang, Key::DeadlineProfitReturn),
                &[&year.to_string()],
            ))
        })
    };
    match text_of(&host, "#deadlines") {
        Some(screen) if named(&screen) => {}
        other => wrong.push(format!("срок годового расчёта ՍՊԸ: {other:?}")),
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "ՍՊԸ на экранах налога: {wrong:#?}");
}
