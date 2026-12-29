//! Тесты профиля. Образец записи выписан человеком, а не записан кодом:
//! код, записавший себе эталон, проверял бы сам себя (Правило 2).

use super::*;
use crate::model::money::Currency;

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("в тесте — существующая дата")
}

fn line(text: &str) -> Line {
    Line::new(text).expect("в тесте — годный текст")
}

fn lines(text: &str) -> Lines {
    Lines::new(text).expect("в тесте — годный текст")
}

/// Профиль, в котором заполнено всё.
const SAMPLE: &str = concat!(
    r#"{"meta":{"id":"0f8c3a52-5b1e-4c7d-9a2b-6e4f1d3c2b1a","modified":1760000000000,"deleted":null},"#,
    r#""data":{"form":"ie","#,
    r#""name":{"hy":"ԱՁ Արամ Պետրոսյան","ru":"ИП Арам Петросян","en":"IE Aram Petrosyan"},"#,
    r#""tin":"07654321","registration":"271.1234567","#,
    r#""address":{"hy":"ք. Երևան, Աբովյան 1, բն. 5","ru":"г. Ереван, ул. Абовяна 1, кв. 5","#,
    r#""en":"Abovyan St 1, apt 5\nYerevan 0001, Armenia"},"#,
    r#""phone":"+374 91 123456","email":"aram@example.com","#,
    r#""accounts":[{"currency":"USD","number":"127027482877","bank":"Ameriabank CJSC","bank_latin":"","#,
    r#""swift":"ARMIAM22","correspondent":"Citibank N.A., New York\nSWIFT: CITIUS33"}],"#,
    r#""activities":["62.01.0","70.22.0"],"kinds":{"70.22.0":"other"},"regime":"turnover","#,
    r#""micro":[2027,2028],"micro_applied":{"2027":"2027-02-10"},"#,
    r#""turnover_after_micro":{"2027":"2027-09-08"},"turnover_after_related":{},"#,
    r#""director":{"name":{"hy":"","ru":"","en":""},"position":{"hy":"","ru":"","en":""}},"#,
    r#""related":null,"#,
    r#""person":{"birth_year":1970,"pension_joined":true,"pension_applied":"2019-03-14","#,
    r#""residency":"foreign_with_status","resident":false,"registered":"2022-05-12","#,
    r#""turnover_applied":"2022-05-30","#,
    r#""stops":[{"from":"2026-03-01","until":"2026-06-01"},{"from":"2026-09-15","until":null}]}"#,
    r#"}}"#
);

/// Пустой профиль — ничего не заполнено.
const EMPTY: &str = concat!(
    r#"{"meta":{"id":"0f8c3a52-5b1e-4c7d-9a2b-6e4f1d3c2b1a","modified":1760000000000,"deleted":null},"#,
    r#""data":{"form":"ie","name":{"hy":"","ru":"","en":""},"tin":null,"registration":"","#,
    r#""address":{"hy":"","ru":"","en":""},"phone":"","email":null,"accounts":[],"#,
    r#""activities":[],"kinds":{},"regime":null,"micro":[],"micro_applied":{},"#,
    r#""turnover_after_micro":{},"turnover_after_related":{},"#,
    r#""director":{"name":{"hy":"","ru":"","en":""},"position":{"hy":"","ru":"","en":""}},"#,
    r#""related":null,"#,
    r#""person":{"birth_year":null,"pension_joined":null,"pension_applied":null,"residency":null,"#,
    r#""resident":null,"registered":null,"turnover_applied":null,"stops":[]}}}"#
);

/// Профиль ՍՊԸ (задача 148): название без формы, директор-подписант, о самом
/// человеке — ничего, а день регистрации и заявления о налоге с оборота —
/// есть, и ответ «взаимосвязанных лиц нет» (этап 2). ՀՎՀՀ выдуманный, с нулём
/// впереди, как у организаций.
const LLC: &str = concat!(
    r#"{"meta":{"id":"3b9e6d14-7c2a-4f80-a5d1-8e0c4b2f6a97","modified":1765000000000,"deleted":null},"#,
    r#""data":{"form":"llc","#,
    r#""name":{"hy":"Օրինակ","ru":"Пример","en":"Example"},"#,
    r#""tin":"02345678","registration":"222.110.1234567","#,
    r#""address":{"hy":"ք. Երևան, Աբովյան 1","ru":"г. Ереван, ул. Абовяна 1","#,
    r#""en":"Abovyan St 1, Yerevan 0001, Armenia"},"#,
    r#""phone":"","email":null,"accounts":[],"#,
    r#""activities":["62.01.0"],"kinds":{},"regime":"turnover","#,
    r#""micro":[],"micro_applied":{},"turnover_after_micro":{},"turnover_after_related":{},"#,
    r#""director":{"name":{"hy":"Աննա Հակոբյան","ru":"Анна Акопян","en":"Anna Hakobyan"},"#,
    r#""position":{"hy":"Տնօրեն","ru":"Директор","en":"Director"}},"#,
    r#""related":"no","#,
    r#""person":{"birth_year":null,"pension_joined":null,"pension_applied":null,"residency":null,"#,
    r#""resident":null,"registered":"2026-12-01","turnover_applied":"2026-12-10","stops":[]}}}"#
);

/// Директор образца [`SAMPLE`] — пустой, как у каждого ԱՁ.
const NO_DIRECTOR: &str =
    r#""director":{"name":{"hy":"","ru":"","en":""},"position":{"hy":"","ru":"","en":""}},"#;

/// Образцы читаются в ожидаемые значения, а их запись — слово в слово
/// образцы. Поменялась запись — это новая версия формата (Правило 5),
/// а не правка образца.
#[test]
fn data_shape_is_pinned() {
    let profile: Profile = serde_json::from_str(SAMPLE).expect("образец читается");
    let data = profile.data();
    assert_eq!(data.name.get(Lang::Am).as_str(), "ԱՁ Արամ Պետրոսյան");
    assert_eq!(data.name.get(Lang::En).as_str(), "IE Aram Petrosyan");
    assert_eq!(data.tin.as_ref().map(Tin::as_str), Some("07654321"));
    assert_eq!(
        data.address.get(Lang::En).as_str(),
        "Abovyan St 1, apt 5\nYerevan 0001, Armenia"
    );
    assert_eq!(
        data.email.as_ref().map(Email::as_str),
        Some("aram@example.com")
    );
    assert_eq!(data.accounts.len(), 1);
    assert_eq!(data.accounts[0].currency(), Currency::Usd);
    let codes: Vec<String> = data.activities.iter().map(ToString::to_string).collect();
    assert_eq!(codes, ["62.01.0", "70.22.0"]);
    assert_eq!(
        data.kinds,
        BTreeMap::from([(data.activities[1], IncomeKind::Other)])
    );
    assert_eq!(data.regime, Some(Regime::Turnover));
    assert_eq!(data.micro, BTreeSet::from([2027, 2028]));
    assert!(!data.micro_in(2026) && data.micro_in(2027));
    assert_eq!(data.micro_applied_in(2027), Some(day(2027, 2, 10)));
    assert_eq!(data.micro_applied_in(2028), None);
    assert_eq!(data.turnover_after_micro_in(2027), Some(day(2027, 9, 8)));
    assert_eq!(data.person.birth_year, Some(1970));
    assert_eq!(data.person.pension_joined, Some(true));
    assert_eq!(data.person.pension_applied, Some(day(2019, 3, 14)));
    assert_eq!(data.person.residency, Some(Residency::ForeignWithStatus));
    assert_eq!(data.person.resident, Some(false));
    assert_eq!(data.person.registered, Some(day(2022, 5, 12)));
    assert_eq!(data.person.turnover_applied, Some(day(2022, 5, 30)));
    assert_eq!(
        data.person.stops,
        [
            Stop::new(day(2026, 3, 1), Some(day(2026, 6, 1))).expect("период годен"),
            Stop::new(day(2026, 9, 15), None).expect("период годен"),
        ]
    );
    assert_eq!(
        serde_json::to_string(&profile).ok().as_deref(),
        Some(SAMPLE)
    );

    let empty: Profile = serde_json::from_str(EMPTY).expect("пустой читается");
    assert_eq!(empty.data(), &ProfileData::default());
    assert_eq!(serde_json::to_string(&empty).ok().as_deref(), Some(EMPTY));
    assert_eq!(data.form, LegalForm::Ie, "ԱՁ");
    assert!(data.director.is_empty());
    assert_eq!(
        data.related, None,
        "у ԱՁ ответа о взаимосвязанных лицах нет"
    );
    assert!(data.pays_for_self());
}

/// Профиль ՍՊԸ читается в ожидаемые значения, его запись — слово в слово
/// образец, а имя с формой — словами программы на каждом языке (задача 148).
#[test]
fn an_llc_profile_is_pinned_and_named_with_its_form() {
    let profile: Profile = serde_json::from_str(LLC).expect("профиль ՍՊԸ читается");
    let data = profile.data();
    assert_eq!(data.form, LegalForm::Llc);
    assert_eq!(data.director.name.get(Lang::Ru).as_str(), "Анна Акопян");
    assert_eq!(data.director.position.get(Lang::Am).as_str(), "Տնօրեն");
    assert_eq!(data.director.position.get(Lang::En).as_str(), "Director");
    assert!(!data.director.is_empty());
    assert!(!data.person.is_personal());
    assert_eq!(data.related, Some(Related::No));
    assert!(
        !data.pays_for_self(),
        "у ՍՊԸ годовых платежей «за себя» нет"
    );
    assert_eq!(data.person.registered, Some(day(2026, 12, 1)));
    assert_eq!(data.person.turnover_applied, Some(day(2026, 12, 10)));
    assert_eq!(serde_json::to_string(&profile).ok().as_deref(), Some(LLC));
    // Выписано рукой, а не шаблоном ключа: тест, собирающий имя тем же
    // шаблоном, проверял бы сам себя.
    let names = [
        (Lang::Am, "«Օրինակ»\u{A0}ՍՊԸ"),
        (Lang::Ru, "ООО\u{A0}«Пример»"),
        (Lang::En, "“Example”\u{A0}LLC"),
    ];
    let mut wrong = Vec::new();
    for (lang, expected) in names {
        let got = data.full_name(lang);
        if got.as_str() != expected {
            wrong.push(format!("{lang:?}: «{}»", got.as_str()));
        }
        if data.full_names().get(lang) != &got {
            wrong.push(format!("{lang:?}: в full_names другое"));
        }
    }
    assert!(wrong.is_empty(), "имя ՍՊԸ: {wrong:#?}");
}

/// У ԱՁ имя — как его вписал человек, с «ԱՁ»: форма к нему не пишется.
#[test]
fn an_ie_name_is_as_typed() {
    let profile: Profile = serde_json::from_str(SAMPLE).expect("образец читается");
    let data = profile.data();
    for lang in Lang::ALL {
        assert_eq!(&data.full_name(lang), data.name.get(lang), "{lang:?}");
    }
    assert_eq!(data.full_names(), data.name);
}

/// Кавычки, вписанные вокруг названия ՍՊԸ, второй парой не встают; пустое
/// название — пустое имя, а не одна форма.
#[test]
fn llc_quotes_are_not_doubled_and_no_name_is_no_name() {
    let mut data = ProfileData {
        form: LegalForm::Llc,
        ..ProfileData::default()
    };
    data.name.hy = line("«Օրինակ»");
    data.name.ru = line("\"Пример\"");
    data.name.en = line("“ Example ”");
    let mut wrong = Vec::new();
    for (lang, expected) in [
        (Lang::Am, "«Օրինակ»\u{A0}ՍՊԸ"),
        (Lang::Ru, "ООО\u{A0}«Пример»"),
        (Lang::En, "“Example”\u{A0}LLC"),
    ] {
        let got = data.full_name(lang);
        if got.as_str() != expected {
            wrong.push(format!("{lang:?}: «{}»", got.as_str()));
        }
    }
    data.name.ru = line("«»");
    data.name.en = Line::default();
    for lang in [Lang::Ru, Lang::En] {
        let got = data.full_name(lang);
        if !got.is_empty() {
            wrong.push(format!("{lang:?} без названия: «{}»", got.as_str()));
        }
    }
    assert!(wrong.is_empty(), "кавычки и пустое название: {wrong:#?}");
}

/// Название ՍՊԸ в предел длиной с формой остаётся строкой имени, и форма
/// в нём есть: запас на слова формы каждого языка влезает. Длиннее предела —
/// порча при чтении и отказ команды.
#[test]
fn the_longest_llc_name_keeps_its_form() {
    let longest = "Ա".repeat(ProfileData::MAX_LLC_NAME_CHARS);
    let mut data = ProfileData {
        form: LegalForm::Llc,
        ..ProfileData::default()
    };
    data.name = Localized {
        hy: line(&longest),
        ru: line(&longest),
        en: line(&longest),
    };
    assert_eq!(data.check(), Ok(()));
    let mut wrong = Vec::new();
    for lang in Lang::ALL {
        let full = data.full_name(lang);
        if full.as_str() == longest || !full.as_str().contains(&longest) {
            wrong.push(format!("{lang:?}: без формы"));
        }
    }
    assert!(wrong.is_empty(), "длинное название: {wrong:?}");

    data.name.ru = line(&format!("{longest}Ա"));
    assert_eq!(
        Profile::save(None, data.clone(), at(1_000)),
        Err(ProfileError::LongName)
    );
    let mut long: serde_json::Value = serde_json::from_str(LLC).expect("образец читается");
    long["data"]["name"]["ru"] = serde_json::Value::String(data.name.ru.as_str().to_owned());
    assert!(
        serde_json::from_value::<Profile>(long).is_err(),
        "длинное название прочитано"
    );
    // А у ԱՁ предела сверх строки нет: формы к имени не пишут.
    data.form = LegalForm::Ie;
    assert_eq!(data.check(), Ok(()));
}

/// Профиль версии формата 29 — без формы и директора — читается ԱՁ без
/// директора, каким он и был, а записывается с ними (Правило 2, задача 148).
#[test]
fn profiles_without_form_still_read() {
    let old = SAMPLE
        .replacen(r#""form":"ie","#, "", 1)
        .replacen(NO_DIRECTOR, "", 1)
        .replacen(r#""related":null,"#, "", 1);
    assert!(
        !old.contains(r#""form""#)
            && !old.contains(r#""director""#)
            && !old.contains(r#""related""#),
        "{old}"
    );
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 29 читается");
    assert_eq!(profile.data().form, LegalForm::Ie);
    assert!(profile.data().director.is_empty());
    assert_eq!(
        serde_json::to_string(&profile).ok().as_deref(),
        Some(SAMPLE)
    );
}

/// Профиль ՍՊԸ версии формата 30 — без ответа о взаимосвязанных лицах —
/// читается без ответа, а не «нет»: «нет значения» — не ответ (Правило 6),
/// и записывается уже с полем (Правило 2; задача 148, этап 2).
#[test]
fn llc_profiles_without_an_answer_still_read() {
    let old = LLC.replacen(r#""related":"no","#, "", 1);
    assert!(!old.contains(r#""related""#), "{old}");
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 30 читается");
    assert_eq!(profile.data().form, LegalForm::Llc);
    assert_eq!(profile.data().related, None);
    assert_eq!(
        serde_json::to_string(&profile).ok().as_deref(),
        Some(
            LLC.replacen(r#""related":"no""#, r#""related":null"#, 1)
                .as_str()
        )
    );
    let related = LLC.replacen(
        r#""related":"no""#,
        r#""related":{"since":"2026-12-05"}"#,
        1,
    );
    let profile: Profile = serde_json::from_str(&related).expect("ответ «есть с дня» читается");
    assert_eq!(
        profile.data().related,
        Some(Related::Since(day(2026, 12, 5)))
    );
    assert_eq!(
        serde_json::to_string(&profile).ok().as_deref(),
        Some(related.as_str())
    );
}

/// Профили версий 31–35 — без дня заявления после связи — читаются без него
/// (KV-148, формат 36), а день пишется и читается у ՍՊԸ; у ԱՁ он — порча,
/// как и ответ о связи, а год — из календаря.
#[test]
fn profiles_without_the_day_after_a_link_still_read() {
    let day_of = |text: &str| {
        serde_json::from_str::<Profile>(text).map(|profile| {
            (
                profile.data().turnover_after_related.clone(),
                serde_json::to_string(&profile).expect("профиль пишется"),
            )
        })
    };
    let old = LLC.replacen(r#""turnover_after_related":{},"#, "", 1);
    assert_ne!(old, LLC);
    let (days, written) = day_of(&old).expect("профиль версии 35 читается");
    assert!(days.is_empty());
    assert_eq!(written, LLC, "пишется уже в новой форме");
    let marked = |text: &str, year: &str| {
        text.replacen(
            r#""turnover_after_related":{}"#,
            &format!(r#""turnover_after_related":{{"{year}":"2027-02-10"}}"#),
            1,
        )
    };
    let filled = marked(LLC, "2027");
    let (days, written) = day_of(&filled).expect("день читается");
    assert_eq!(days, BTreeMap::from([(2027, day(2027, 2, 10))]));
    assert_eq!(written, filled);
    assert!(day_of(&marked(SAMPLE, "2027")).is_err(), "день у ԱՁ");
    assert!(day_of(&marked(LLC, "0")).is_err(), "год вне календаря");
}

/// Данные чужой правовой формы — порча при чтении и отказ команды: у ՍՊԸ —
/// данные человека для годовых платежей ԱՁ, у ԱՁ — директор и ответ
/// о взаимосвязанных лицах; незнакомая форма — тоже порча, а не ԱՁ (задача
/// 148).
#[test]
fn data_of_the_other_form_is_corruption() {
    let director = r#""director":{"name":{"hy":"","ru":"Анна Акопян","en":""},"position":{"hy":"","ru":"","en":""}},"#;
    let cases = [
        LLC.replace(r#""birth_year":null"#, r#""birth_year":1980"#),
        LLC.replace(r#""pension_joined":null"#, r#""pension_joined":false"#),
        LLC.replace(
            r#""pension_applied":null"#,
            r#""pension_applied":"2020-01-10""#,
        ),
        LLC.replace(r#""residency":null"#, r#""residency":"citizen""#),
        LLC.replace(r#""resident":null"#, r#""resident":true"#),
        LLC.replace(r#""form":"llc""#, r#""form":"ie""#),
        LLC.replace(r#""form":"llc""#, r#""form":"cjsc""#),
        LLC.replace(r#""form":"llc""#, r#""form":"LLC""#),
        SAMPLE.replace(r#""form":"ie""#, r#""form":"llc""#),
        SAMPLE.replace(NO_DIRECTOR, director),
        LLC.replace(r#""position":{"#, r#""title":{"#),
        SAMPLE.replace(r#""related":null"#, r#""related":"no""#),
        SAMPLE.replace(r#""related":null"#, r#""related":{"since":"2026-12-05"}"#),
        LLC.replace(r#""related":"no""#, r#""related":true"#),
        LLC.replace(r#""related":"no""#, r#""related":"yes""#),
        LLC.replace(r#""related":"no""#, r#""related":{"since":"2026-13-01"}"#),
        LLC.replace(r#""related":"no""#, r#""related":{"since":null}"#),
        LLC.replace(r#""related":"no""#, r#""related":{"from":"2026-12-05"}"#),
    ];
    let mut wrong = Vec::new();
    for (index, text) in cases.iter().enumerate() {
        if text == LLC || text == SAMPLE {
            wrong.push(format!("случай {index} не изменил образец"));
        } else if serde_json::from_str::<Profile>(text).is_ok() {
            wrong.push(format!("случай {index} прочитан"));
        }
    }

    let llc: Profile = serde_json::from_str(LLC).expect("образец читается");
    let mut personal = llc.data().clone();
    personal.person.birth_year = Some(1980);
    let mut directed = ProfileData::default();
    directed.director.position.en = line("Director");
    let related = ProfileData {
        related: Some(Related::No),
        ..ProfileData::default()
    };
    for (name, data) in [
        ("ՍՊԸ с годом рождения", personal),
        ("ԱՁ с директором", directed),
        ("ԱՁ с ответом о взаимосвязанных лицах", related),
    ] {
        if Profile::save(Some(llc.clone()), data, at(1_000)) != Err(ProfileError::NotOfForm) {
            wrong.push(format!("команда приняла {name}"));
        }
    }
    assert!(wrong.is_empty(), "чужая форма: {wrong:#?}");
}

/// Сохранение формы профиля берёт из прежнего профиля то, чего форма не
/// правит, — дни заявлений года микропредпринимательства и правовую форму, —
/// а остальное — из формы, и директора с ответом о взаимосвязанных лицах
/// тоже (этап 5а): сохранённая форма профиля ՍՊԸ не делает его ԱՁ (задачи
/// 139 и 148).
#[test]
fn the_form_keeps_what_it_does_not_show() {
    let llc: Profile = serde_json::from_str(LLC).expect("образец читается");
    let mut existing = llc.data().clone();
    existing.micro = BTreeSet::from([2027]);
    existing.micro_applied = BTreeMap::from([(2027, day(2027, 2, 10))]);
    existing.turnover_after_micro = BTreeMap::from([(2027, day(2027, 9, 8))]);
    existing.turnover_after_related = BTreeMap::from([(2027, day(2027, 2, 10))]);
    existing.related = Some(Related::Since(day(2026, 12, 5)));
    // Так собирает данные форма окна ՍՊԸ: без дней, с формой нового профиля
    // (ԱՁ — форма прежнего её не меняет), директором и ответом из полей.
    let mut typed = ProfileData {
        phone: line("+374 10 123456"),
        micro: BTreeSet::from([2027]),
        director: existing.director.clone(),
        related: Some(Related::No),
        ..ProfileData::default()
    };
    typed.name.hy = line("Նոր անուն");
    typed.keep_unshown(&existing);
    assert_eq!(typed.form, LegalForm::Llc);
    assert_eq!(typed.director, existing.director);
    assert_eq!(
        typed.related,
        Some(Related::No),
        "ответ — из формы (этап 5а)"
    );
    assert_eq!(typed.micro_applied, existing.micro_applied);
    assert_eq!(typed.turnover_after_micro, existing.turnover_after_micro);
    assert_eq!(
        typed.turnover_after_related,
        existing.turnover_after_related
    );
    assert_eq!(typed.name.hy.as_str(), "Նոր անուն", "имя — из формы");
    assert_eq!(typed.phone.as_str(), "+374 10 123456", "телефон — из формы");
    assert!(typed.tin.is_none(), "ՀՎՀՀ — из формы, а форма его стёрла");
    let saved = Profile::save(Some(llc), typed, at(2_000))
        .expect("годно")
        .expect("правка записывается");
    assert_eq!(saved.data().form, LegalForm::Llc);
    assert_eq!(
        saved.data().full_name(Lang::Am).as_str(),
        "«Նոր անուն»\u{A0}ՍՊԸ"
    );
}

/// Профиль версии формата 20 — без лет микропредпринимательства — читается:
/// все его годы — налог с оборота, как было (Правило 2, задача 100).
#[test]
fn profiles_without_micro_years_still_read() {
    let old = SAMPLE
        .replacen(r#""micro":[2027,2028],"#, "", 1)
        .replacen(r#""micro_applied":{"2027":"2027-02-10"},"#, "", 1)
        .replacen(r#""turnover_after_micro":{"2027":"2027-09-08"},"#, "", 1);
    assert!(!old.contains("micro"), "{old}");
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 20 читается");
    assert!(profile.data().micro.is_empty());
}

/// Год микропредпринимательства вне календаря и лишние годы — порча:
/// форма их не пишет, и чтение их не пропускает (Правило 13).
#[test]
fn stray_or_too_many_micro_years_are_corruption() {
    let stray = SAMPLE.replacen(r#""micro":[2027,2028]"#, r#""micro":[0]"#, 1);
    assert!(
        serde_json::from_str::<Profile>(&stray).is_err(),
        "год 0 прочитан"
    );
    let mut data = ProfileData {
        micro: BTreeSet::from([0]),
        ..ProfileData::default()
    };
    assert_eq!(
        Profile::save(None, data.clone(), at(1_000)),
        Err(ProfileError::StrayYear)
    );
    data.micro = (2000..2000 + ProfileData::MAX_MICRO_YEARS as u16 + 1).collect();
    assert_eq!(
        Profile::save(None, data, at(1_000)),
        Err(ProfileError::TooMany)
    );
}

/// Профиль версии формата 28 — без дней подачи заявлений года
/// микропредпринимательства — читается с неотмеченными заявлениями (Правило 2,
/// задача 139).
#[test]
fn profiles_without_micro_application_days_still_read() {
    let old = SAMPLE
        .replacen(r#""micro_applied":{"2027":"2027-02-10"},"#, "", 1)
        .replacen(r#""turnover_after_micro":{"2027":"2027-09-08"},"#, "", 1);
    assert!(
        !old.contains("micro_applied") && !old.contains("turnover_after_micro"),
        "{old}"
    );
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 28 читается");
    assert!(profile.data().micro_applied.is_empty());
    assert!(profile.data().turnover_after_micro.is_empty());
    assert_eq!(profile.data().micro, BTreeSet::from([2027, 2028]));
}

/// День подачи у года без отметки микропредпринимательства — не порча:
/// снятую на одном устройстве отметку и день с другого складывает слияние
/// по полям. Расчёт его не читает. А год вне календаря и лишние дни — порча
/// (Правило 13).
#[test]
fn application_days_of_unmarked_years_are_kept_but_not_read() {
    let mut data = ProfileData {
        micro: BTreeSet::from([2027]),
        micro_applied: BTreeMap::from([(2026, day(2026, 2, 1)), (2027, day(2027, 2, 1))]),
        turnover_after_micro: BTreeMap::from([(2026, day(2026, 8, 1))]),
        ..ProfileData::default()
    };
    let saved = Profile::save(None, data.clone(), at(1_000))
        .expect("годно")
        .expect("новый профиль");
    assert_eq!(saved.data().micro_applied_in(2026), None);
    assert_eq!(saved.data().micro_applied_in(2027), Some(day(2027, 2, 1)));
    assert_eq!(saved.data().turnover_after_micro_in(2026), None);
    data.micro_applied = BTreeMap::from([(0, day(2026, 2, 1))]);
    assert_eq!(
        Profile::save(None, data.clone(), at(1_000)),
        Err(ProfileError::StrayYear)
    );
    data.micro_applied = BTreeMap::new();
    data.turnover_after_micro = (2000..2000 + ProfileData::MAX_MICRO_YEARS as u16 + 1)
        .map(|year| (year, day(2026, 2, 1)))
        .collect();
    assert_eq!(
        Profile::save(None, data, at(1_000)),
        Err(ProfileError::TooMany)
    );
    let stray = SAMPLE.replacen(
        r#""turnover_after_micro":{"2027":"2027-09-08"}"#,
        r#""turnover_after_micro":{"0":"2027-09-08"}"#,
        1,
    );
    assert!(
        serde_json::from_str::<Profile>(&stray).is_err(),
        "год 0 прочитан"
    );
}

/// Профиль версии формата 15 — без дня подачи заявления о налоге с оборота —
/// читается с неотмеченным заявлением (Правило 2).
#[test]
fn profiles_without_turnover_applied_still_read() {
    let old = SAMPLE.replacen(r#""turnover_applied":"2022-05-30","#, "", 1);
    assert!(!old.contains("turnover_applied"), "{old}");
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 15 читается");
    assert_eq!(profile.data().person.turnover_applied, None);
    assert_eq!(profile.data().person.registered, Some(day(2022, 5, 12)));
}

/// Профиль версии формата 7 — без строк налога у кодов — читается с пустым
/// выбором: строки решают правила (Правило 2).
#[test]
fn profiles_without_kinds_still_read() {
    let old = SAMPLE.replacen(r#""kinds":{"70.22.0":"other"},"#, "", 1);
    assert!(!old.contains("kinds"), "{old}");
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 7 читается");
    assert!(profile.data().kinds.is_empty());
}

/// Профиль версии формата 8 — без дня регистрации ИП — читается с днём «не
/// указан» (Правило 2): годовые платежи тогда считаются с января и окно
/// говорит это словами (`tax::annual`).
#[test]
fn profiles_without_registration_day_still_read() {
    let old = SAMPLE.replacen(r#""registered":"2022-05-12","#, "", 1);
    assert!(!old.contains("registered"), "{old}");
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 8 читается");
    assert_eq!(profile.data().person.registered, None);
}

/// Профиль версии формата 13 — без дня заявления о фонде и ответа
/// о резидентстве — читается с «не указано» (Правило 2): `None`, а не «нет»
/// (Правило 6).
#[test]
fn profiles_without_pension_day_and_residence_still_read() {
    let old = SAMPLE
        .replacen(r#""pension_applied":"2019-03-14","#, "", 1)
        .replacen(r#""resident":false,"#, "", 1);
    assert!(
        !old.contains("pension_applied") && !old.contains("resident"),
        "{old}"
    );
    let profile: Profile = serde_json::from_str(&old).expect("профиль версии 13 читается");
    assert_eq!(profile.data().person.pension_applied, None);
    assert_eq!(profile.data().person.resident, None);
}

/// Строка налога выбирается только коду из профиля: у кода, которого нет,
/// — порча, и команда её не сохранит.
#[test]
fn kinds_belong_to_listed_codes() {
    let stray = SAMPLE.replacen(
        r#""kinds":{"70.22.0":"other"}"#,
        r#""kinds":{"74.10.0":"other"}"#,
        1,
    );
    assert!(serde_json::from_str::<Profile>(&stray).is_err());
    let unknown = SAMPLE.replacen(r#""70.22.0":"other""#, r#""70.22.0":"luxury""#, 1);
    assert!(serde_json::from_str::<Profile>(&unknown).is_err());
    let mut data = ProfileData::default();
    data.kinds.insert(
        ActivityCode::parse("47.91.0").expect("код"),
        IncomeKind::Trade,
    );
    assert_eq!(
        Profile::save(None, data.clone(), at(1_000)),
        Err(ProfileError::StrayKind)
    );
    data.activities
        .push(ActivityCode::parse("47.91.0").expect("код"));
    assert!(Profile::save(None, data, at(1_000)).is_ok());
}

/// Испорченное не читается: незнакомое поле, запретное значение в любом
/// поле, список длиннее предела.
#[test]
fn data_rejects_what_the_types_forbid() {
    let accounts = format!(
        r#""accounts":[{}]"#,
        vec![
            r#"{"currency":"AMD","number":"1","bank":"","swift":null,"correspondent":""}"#;
            ProfileData::MAX_ACCOUNTS + 1
        ]
        .join(",")
    );
    let cases = [
        SAMPLE.replace(r#""regime""#, r#""vat":true,"regime""#),
        SAMPLE.replace(r#""tin":"07654321""#, r#""tin":"7654321""#),
        SAMPLE.replace(r#""tin":"07654321""#, r#""tin":7654321"#),
        SAMPLE.replace(r#""62.01.0""#, r#""J62.01.0""#),
        SAMPLE.replace(r#""62.01.0""#, r#""04.00.0""#),
        SAMPLE.replace(r#""until":"2026-06-01""#, r#""until":"2026-03-01""#),
        SAMPLE.replace("aram@example.com", "aram"),
        SAMPLE.replace("ИП Арам Петросян", "ИП\tАрам"),
        SAMPLE.replace(r#""turnover""#, r#""micro""#),
        SAMPLE.replace(r#""foreign_with_status""#, r#""resident""#),
        SAMPLE.replace(r#""birth_year":1970"#, r#""birth_year":"1970""#),
        SAMPLE.replace(r#""registered":"2022-05-12""#, r#""registered":"2022-02-30""#),
        SAMPLE.replace(r#""registered":"2022-05-12""#, r#""registered":"12.05.2022""#),
        SAMPLE.replace(r#""swift":"ARMIAM22""#, r#""swift":"armiam22""#),
        SAMPLE.replace(r#""accounts":[{"currency":"USD","number":"127027482877","bank":"Ameriabank CJSC","bank_latin":"","swift":"ARMIAM22","correspondent":"Citibank N.A., New York\nSWIFT: CITIUS33"}]"#, &accounts),
        SAMPLE.replace(r#""deleted":null},"data""#, r#""deleted":null},"extra":1,"data""#),
        SAMPLE.replace(r#""en":"IE Aram Petrosyan"},"#, r#""en":"IE Aram Petrosyan","fr":""},"#),
    ];
    let mut wrong = Vec::new();
    for (index, text) in cases.iter().enumerate() {
        if text == SAMPLE {
            wrong.push(format!("случай {index} не изменил образец"));
        } else if serde_json::from_str::<Profile>(text).is_ok() {
            wrong.push(format!("случай {index} прочитан"));
        }
    }
    assert!(wrong.is_empty(), "прочитано испорченное: {wrong:#?}");
}

/// Команда «сохранить»: новый профиль — новая запись; правка — тот же
/// идентификатор и новый момент; без изменений — записывать нечего.
#[test]
fn save_creates_edits_and_skips_no_op() {
    let mut data = ProfileData {
        regime: Some(Regime::Turnover),
        ..ProfileData::default()
    };
    let created = Profile::save(None, data.clone(), at(1_000))
        .expect("годно")
        .expect("новый профиль записывается");
    assert_eq!(created.meta().modified(), at(1_000));
    assert!(!created.meta().is_deleted());

    assert_eq!(
        Profile::save(Some(created.clone()), data.clone(), at(2_000)),
        Ok(None),
        "без изменений записывать нечего"
    );

    data.phone = line("+374 91 123456");
    let edited = Profile::save(Some(created.clone()), data.clone(), at(3_000))
        .expect("годно")
        .expect("правка записывается");
    assert_eq!(edited.id(), created.id());
    assert_eq!(edited.meta().modified(), at(3_000));
    assert_eq!(edited.data(), &data);

    data.accounts = vec![
        BankAccount::new(
            Currency::Amd,
            line("1"),
            Line::default(),
            None,
            Lines::default()
        )
        .expect("счёт годен");
        ProfileData::MAX_ACCOUNTS + 1
    ];
    assert_eq!(
        Profile::save(Some(edited), data, at(4_000)),
        Err(ProfileError::TooMany)
    );
}

/// Профиль окна — живой и изменённый последним.
#[test]
fn current_is_the_latest_alive() {
    let make = |modified: i64, deleted: Option<i64>| -> Profile {
        let deleted = deleted.map_or_else(|| "null".to_owned(), |d| d.to_string());
        serde_json::from_str(&EMPTY.replace(
            r#""modified":1760000000000,"deleted":null"#,
            &format!(r#""modified":{modified},"deleted":{deleted}"#),
        ))
        .expect("профиль пробы читается")
    };
    assert_eq!(Profile::current(Vec::new()), None);
    let older = make(1_000, None);
    let newer = make(2_000, None);
    let deleted = make(3_000, Some(3_000));
    let current = Profile::current(vec![older, deleted, newer.clone()]);
    assert_eq!(current, Some(newer));
    assert_eq!(Profile::current(vec![make(5, Some(5))]), None);
}

/// Адрес почты: что читается и что нет.
#[test]
fn email_is_checked_loosely() {
    let read = ["aram@example.com", " aram.p+inv@mail.example.am ", "a@b.co"];
    let rejected = [
        "",
        "aram",
        "@example.com",
        "aram@",
        "aram@example",
        "aram@.com",
        "aram@example.",
        "ar am@example.com",
        "aram@@example.com",
        "a@b@c.com",
    ];
    let mut wrong = Vec::new();
    for text in read {
        match Email::parse(text) {
            Ok(email) if email.as_str() == text.trim() => {}
            other => wrong.push(format!("«{text}»: {other:?}")),
        }
    }
    for text in rejected {
        if let Ok(email) = Email::parse(text) {
            wrong.push(format!("«{text}» принят как {email:?}"));
        }
    }
    assert!(wrong.is_empty(), "почта: {wrong:#?}");
}

/// День возобновления — позже дня остановки, или его нет.
#[test]
fn stop_resumes_after_it_starts() {
    assert!(Stop::new(day(2026, 3, 1), None).is_ok());
    assert!(Stop::new(day(2026, 3, 1), Some(day(2026, 3, 2))).is_ok());
    assert_eq!(
        Stop::new(day(2026, 3, 1), Some(day(2026, 3, 1))),
        Err(StopError::Backwards)
    );
    assert_eq!(
        Stop::new(day(2026, 3, 1), Some(day(2026, 2, 1))),
        Err(StopError::Backwards)
    );
}

/// Текст на языке — по коду языка, а не по месту в списке.
#[test]
fn localized_follows_the_language() {
    let name = Localized {
        hy: line("ԱՁ"),
        ru: line("ИП"),
        en: line("IE"),
    };
    let got: Vec<&str> = Lang::ALL
        .iter()
        .map(|lang| name.get(*lang).as_str())
        .collect();
    assert_eq!(got, ["ԱՁ", "ИП", "IE"]);
    let address = Localized {
        hy: Lines::default(),
        ru: Lines::default(),
        en: lines("Yerevan\nArmenia"),
    };
    assert_eq!(address.get(Lang::En).as_str(), "Yerevan\nArmenia");
}

/// Связь, которая кончилась (формат 32, задача 148, этап 5а), читается
/// и пишется теми же байтами; день конца не позже дня начала и незнакомое
/// поле в ней — порча, а команда отказывает.
#[test]
fn a_link_that_ended_is_read_and_checked() {
    let ended = LLC.replacen(
        r#""related":"no""#,
        r#""related":{"ended":{"since":"2026-03-01","until":"2026-09-01"}}"#,
        1,
    );
    let profile: Profile = serde_json::from_str(&ended).expect("конец связи читается");
    let link = Related::Ended(Link {
        since: day(2026, 3, 1),
        until: day(2026, 9, 1),
    });
    assert_eq!(profile.data().related, Some(link));
    assert_eq!(link.since(), Some(day(2026, 3, 1)));
    assert_eq!(link.until(), Some(day(2026, 9, 1)));
    assert_eq!(
        serde_json::to_string(&profile).ok().as_deref(),
        Some(ended.as_str())
    );
    let mut wrong = Vec::new();
    for (name, text) in [
        (
            "день конца раньше",
            r#""related":{"ended":{"since":"2026-03-01","until":"2026-02-01"}}"#,
        ),
        (
            "день конца — тот же",
            r#""related":{"ended":{"since":"2026-03-01","until":"2026-03-01"}}"#,
        ),
        (
            "незнакомое поле",
            r#""related":{"ended":{"since":"2026-03-01","until":"2026-09-01","why":"x"}}"#,
        ),
    ] {
        let broken = LLC.replacen(r#""related":"no""#, text, 1);
        if serde_json::from_str::<Profile>(&broken).is_ok() {
            wrong.push(format!("прочитано: {name}"));
        }
    }
    let mut backwards = profile.data().clone();
    backwards.related = Some(Related::Ended(Link {
        since: day(2026, 3, 1),
        until: day(2026, 3, 1),
    }));
    if Profile::save(None, backwards, at(1_000)) != Err(ProfileError::LinkBackwards) {
        wrong.push("команда приняла конец не позже начала".to_owned());
    }
    assert!(wrong.is_empty(), "конец связи: {wrong:#?}");
}

/// Форма, вписанная в название ՍՊԸ отдельным словом на любом языке и в любом
/// регистре, узнаётся, а слово, где форма — только часть, нет (задача 148,
/// этап 5а; «Риски» записи задачи).
#[test]
fn a_form_typed_into_the_name_is_found() {
    let mut wrong = Vec::new();
    for name in [
        "Օրինակ ՍՊԸ",
        "«Օրինակ» սպը",
        "ООО Пример",
        "ооо «Пример»",
        "Example LLC",
        "Example, llc",
    ] {
        if !names_its_form(name) {
            wrong.push(format!("не узнано: {name}"));
        }
    }
    for name in [
        "Օրինակ",
        "Пример",
        "Example",
        "Ooo Studio",
        "LLCoder",
        "ՍՊԸևԱՁ",
    ] {
        if names_its_form(name) {
            wrong.push(format!("узнано лишнее: {name}"));
        }
    }
    assert!(wrong.is_empty(), "форма в названии: {wrong:#?}");
}
