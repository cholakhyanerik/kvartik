//! ՍՊԸ в окне (задача 148, этап 5а). Выбор формы у нового профиля открыт
//! только браузерным тестам (`legal_form::LLC_OPEN`), и здесь он и проверяется:
//! людям ՍՊԸ не видно до этапа 6 (тест `crates/app/tests/llc_hidden.rs`).

use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::date::Date;
use kvartik_core::model::profile::{LegalForm, Link, Profile, ProfileData, Related};
use kvartik_core::model::text::Line;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

use super::annual::choose;
use super::documents::{commit, forget_device};
use super::{button, field, mount_at, stored_profile, type_into, wait_for};
use crate::platform::{clock, set_hash};
use crate::store::Writes;
use crate::store::device::Device;

/// Текст страницы теста.
fn text(host: &HtmlElement) -> String {
    host.text_content().unwrap_or_default()
}

/// Вписать `value` в поле с подписью `label`; нет поля — в список бед.
fn fill_in(host: &HtmlElement, label: Key, value: &str, lang: Lang, wrong: &mut Vec<String>) {
    match field(host, t(lang, label), 0) {
        Some(input) => type_into(&input, value),
        None => wrong.push(format!("нет поля «{}»", t(lang, label))),
    }
}

/// Открыть форму нового профиля и выбрать в ней ՍՊԸ.
async fn new_llc_form(host: &HtmlElement, lang: Lang, wrong: &mut Vec<String>) {
    if !wait_for(host, t(lang, Key::ProfileFill)).await {
        wrong.push("нет «Заполнить профиль»".to_owned());
    }
    match button(host, &[t(lang, Key::ProfileFill)]) {
        Some(open) => open.click(),
        None => wrong.push("нет кнопки «Заполнить профиль»".to_owned()),
    }
    if !wait_for(host, t(lang, Key::LegalFormLegend)).await {
        wrong.push("у нового профиля нет выбора формы".to_owned());
    }
    if !choose(
        host,
        t(lang, Key::LegalFormLegend),
        t(lang, Key::LegalFormLlc),
    ) {
        wrong.push("ՍՊԸ не выбрать".to_owned());
    }
    if !wait_for(host, t(lang, Key::DirectorAbout)).await {
        wrong.push("у ՍՊԸ нет полей директора".to_owned());
    }
}

/// Название, директор и день госрегистрации ՍՊԸ — годные.
fn fill_llc(host: &HtmlElement, lang: Lang, wrong: &mut Vec<String>) {
    for (label, value) in [
        (Key::LlcNameHy, "Օրինակ"),
        (Key::LlcNameRu, "Пример"),
        (Key::LlcNameEn, "Example"),
        (Key::DirectorNameHy, "Աննա Հակոբյան"),
        (Key::DirectorNameRu, "Анна Акопян"),
        (Key::DirectorNameEn, "Anna Hakobyan"),
        (Key::RegisteredDayLlc, "2025-04-10"),
    ] {
        fill_in(host, label, value, lang, wrong);
    }
}

/// ՍՊԸ заводится через форму профиля: выбор формы — только у нового профиля;
/// года рождения, пенсии и проживания у него не спрашивают; название
/// с вписанной формой, директор без имени и связь, которая кончилась не
/// позже, чем появилась, не сохраняются и названы словами; сохранённое —
/// форма, название без формы, директор с должностью заранее, ответ о связи
/// с днями начала и конца, — а итог называет ՍՊԸ с формой, его директора
/// и говорит о бухучёте; экран сроков и годовых платежей — словами ՍՊԸ.
#[wasm_bindgen_test]
async fn an_llc_is_made_through_the_profile_form() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/profile");
    let mut wrong = Vec::new();
    new_llc_form(&host, lang, &mut wrong).await;
    if field(&host, t(lang, Key::BirthYear), 0).is_some() {
        wrong.push("у ՍՊԸ спрашивают год рождения".to_owned());
    }
    if text(&host).contains(t(lang, Key::RelatedShare)) {
        wrong.push("у ՍՊԸ слова ԱՁ о доле в фирме".to_owned());
    }
    // Ошибки: форма в названии, директора нет, конец связи раньше начала.
    fill_in(&host, Key::LlcNameRu, "ООО Пример", lang, &mut wrong);
    // Название длиннее предела ՍՊԸ: имя ԱՁ, вписанное до выбора формы, бывает
    // длиннее, чем пускает поле ՍՊԸ (ревью этапа 5а).
    fill_in(&host, Key::LlcNameEn, &"E".repeat(290), lang, &mut wrong);
    if !choose(
        &host,
        t(lang, Key::RelatedLegend),
        t(lang, Key::RelatedEnded),
    ) {
        wrong.push("нет ответа «связь кончилась»".to_owned());
    }
    if !wait_for(&host, t(lang, Key::RelatedUntil)).await {
        wrong.push("нет поля дня конца связи".to_owned());
    }
    fill_in(&host, Key::RelatedSince, "2026-03-01", lang, &mut wrong);
    fill_in(&host, Key::RelatedUntil, "2026-02-01", lang, &mut wrong);
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileFix)).await {
        wrong.push("неверная форма сохранилась без слов".to_owned());
    }
    for key in [
        Key::LlcNameWithForm,
        Key::TextTooLong,
        Key::DirectorMissing,
        Key::RelatedInvalid,
    ] {
        if !text(&host).contains(t(lang, key)) {
            wrong.push(format!("не сказано: {}", t(lang, key)));
        }
    }
    if !matches!(stored_profile().await, Ok(None)) {
        wrong.push("неверная форма записала профиль".to_owned());
    }

    // Исправленное — сохраняется.
    fill_llc(&host, lang, &mut wrong);
    fill_in(&host, Key::RelatedUntil, "2026-09-01", lang, &mut wrong);
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить» после правки".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSaved)).await {
        wrong.push("ՍՊԸ не сохранилось".to_owned());
    }
    let day = |year, month, day| Date::new(year, month, day).expect("в тесте — годный день");
    match stored_profile().await {
        Ok(Some(profile)) => {
            let data = profile.data();
            if data.form != LegalForm::Llc
                || data.name.ru.as_str() != "Пример"
                || data.director.name.ru.as_str() != "Анна Акопян"
                || data.director.position.ru.as_str() != t(Lang::Ru, Key::DirectorDefaultPosition)
                || data.director.position.hy.as_str() != t(Lang::Am, Key::DirectorDefaultPosition)
                || data.related
                    != Some(Related::Ended(Link {
                        since: day(2026, 3, 1),
                        until: day(2026, 9, 1),
                    }))
                || data.person.registered != Some(day(2025, 4, 10))
                || data.person.is_personal()
            {
                wrong.push(format!("в базе не то: {data:?}"));
            }
        }
        other => wrong.push(format!("профиля ՍՊԸ в базе нет: {other:?}")),
    }
    for (what, shown) in [
        ("имя с формой", "ООО\u{A0}«Пример»"),
        ("директор", "Анна Акопян"),
        ("о бухучёте", t(lang, Key::LlcAccounting)),
        ("строка организации", t(lang, Key::ProfileOrganization)),
    ] {
        if !wait_for(&host, shown).await {
            wrong.push(format!("в итоге нет: {what}"));
        }
    }
    // У сохранённого профиля формы не выбрать.
    match button(&host, &[t(lang, Key::ProfileEdit)]) {
        Some(open) => open.click(),
        None => wrong.push("нет «Изменить профиль»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::DirectorAbout)).await {
        wrong.push("открытая снова форма ՍՊԸ без директора".to_owned());
    }
    if text(&host).contains(t(lang, Key::LegalFormLegend)) {
        wrong.push("у сохранённого профиля можно сменить форму".to_owned());
    }
    // Связь снова после конца (решение человека 2026-12-09, п. 3): «да» не
    // запрещён, а у вопроса — слова, что ответ откроет прошлые закрытые годы,
    // с днями прежней связи.
    let again = |lang: Lang| {
        kvartik_core::i18n::fill(
            t(lang, Key::RelatedAgainHint),
            &[
                &kvartik_core::i18n::date(lang, day(2026, 3, 1)),
                &kvartik_core::i18n::date(lang, day(2026, 9, 1)),
            ],
        )
    };
    if text(&host).contains(&again(lang)) {
        wrong.push("слова о новой связи — до выбора «да»".to_owned());
    }
    if !choose(&host, t(lang, Key::RelatedLegend), t(lang, Key::Yes)) {
        wrong.push("нет ответа «да» о связи".to_owned());
    }
    if !wait_for(&host, &again(lang)).await {
        wrong.push("«да» после связи, которая кончилась, — без слов о прошлых годах".to_owned());
    }
    drop(mounted);
    host.remove();

    // Слова ՍՊԸ на экранах сроков и годовых платежей.
    let (host, mounted) = mount_at("#/deadlines");
    if !wait_for(&host, t(lang, Key::DeadlinesAboutLlc)).await {
        wrong.push("экран сроков — словами ԱՁ".to_owned());
    }
    drop(mounted);
    host.remove();
    let (host, mounted) = mount_at("#/annual");
    let rules = t(lang, Key::AnnualRulesVersionLlc)
        .split("{}")
        .next()
        .unwrap_or_default();
    if !wait_for(&host, rules).await {
        wrong.push("строка правил годовых платежей — словами ԱՁ".to_owned());
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "ՍՊԸ через форму: {wrong:#?}");
}

/// Пока форма нового профиля открыта и в ней выбрано ՍՊԸ, другая вкладка
/// сохранила профиль ԱՁ: сохранение не смешивает форму одного с данными
/// другого, а говорит словами, что делать (`ProfileError::NotOfForm`).
#[wasm_bindgen_test]
async fn a_form_chosen_while_another_tab_saved_says_so() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/profile");
    let mut wrong = Vec::new();
    new_llc_form(&host, lang, &mut wrong).await;
    fill_llc(&host, lang, &mut wrong);
    // «Другая вкладка» — профиль ԱՁ прямо в базе.
    let mut other = ProfileData::default();
    other.name.ru = Line::new("ИП Арам Петросян").expect("в тесте — годное имя");
    let saved = Profile::save(None, other, clock::now())
        .expect("годный профиль")
        .expect("новый профиль");
    let mut writes = Writes::default();
    writes.insert(&saved);
    commit(writes).await;
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileNotOfForm)).await {
        wrong.push("о профиле другой формы не сказано".to_owned());
    }
    match stored_profile().await {
        Ok(Some(profile))
            if profile.data().form == LegalForm::Ie && profile.data().director.is_empty() => {}
        other => wrong.push(format!("профиль другой вкладки испорчен: {other:?}")),
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "профиль другой формы: {wrong:#?}");
}

/// Обратная сторона (ревью этапа 5а): форма нового профиля открыта с ԱՁ,
/// а другая вкладка тем временем сохранила ՍՊԸ с директором и ответом
/// о связи. Сохранение не делает ՍՊԸ «ИП …» без директора и ответа, а говорит
/// словами, и профиль другой вкладки остаётся как был.
#[wasm_bindgen_test]
async fn an_ie_form_does_not_overwrite_an_llc_saved_in_another_tab() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/profile");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::ProfileFill)).await {
        wrong.push("нет «Заполнить профиль»".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileFill)]) {
        Some(open) => open.click(),
        None => wrong.push("нет кнопки «Заполнить профиль»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileSave)).await {
        wrong.push("форма нового профиля не открылась".to_owned());
    }
    fill_in(
        &host,
        Key::ProfileNameRu,
        "ИП Арам Петросян",
        lang,
        &mut wrong,
    );
    // «Другая вкладка» — профиль ՍՊԸ прямо в базе.
    let line = |text: &str| Line::new(text).expect("в тесте — годный текст");
    let mut llc = ProfileData {
        form: LegalForm::Llc,
        related: Some(Related::No),
        ..ProfileData::default()
    };
    llc.name.ru = line("Пример");
    llc.director.name.hy = line("Աննա Հակոբյան");
    llc.director.name.ru = line("Анна Акопян");
    llc.director.name.en = line("Anna Hakobyan");
    let saved = Profile::save(None, llc.clone(), clock::now())
        .expect("годный профиль")
        .expect("новый профиль");
    let mut writes = Writes::default();
    writes.insert(&saved);
    commit(writes).await;
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::ProfileNotOfForm)).await {
        wrong.push("о профиле другой формы не сказано".to_owned());
    }
    match stored_profile().await {
        Ok(Some(profile)) if profile.data() == &llc => {}
        other => wrong.push(format!("ՍՊԸ другой вкладки испорчено: {other:?}")),
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "форма ԱՁ поверх ՍՊԸ: {wrong:#?}");
}

/// Связь ՍՊԸ, которая кончилась (ревью налога этапа 5а): квартал года, на
/// 1 января которого она была, экран налога закрывает словами о связи
/// с днями начала и конца, а не «есть … пока связь есть».
#[wasm_bindgen_test]
async fn an_ended_link_is_named_on_the_tax_screen() {
    use kvartik_core::model::activity::ActivityCode;
    use kvartik_core::model::profile::{Person, Regime};
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let day = |year, month, day| Date::new(year, month, day).expect("в тесте — годный день");
    let line = |text: &str| Line::new(text).expect("в тесте — годный текст");
    let mut llc = ProfileData {
        form: LegalForm::Llc,
        regime: Some(Regime::Turnover),
        activities: vec![ActivityCode::parse("62.01.0").expect("годный код")],
        related: Some(Related::Ended(Link {
            since: day(2025, 5, 1),
            until: day(2026, 6, 1),
        })),
        person: Person {
            registered: Some(day(2024, 1, 10)),
            ..Person::default()
        },
        ..ProfileData::default()
    };
    llc.name.ru = line("Пример");
    llc.director.name.hy = line("Աննա Հակոբյան");
    llc.director.name.ru = line("Анна Акопян");
    llc.director.name.en = line("Anna Hakobyan");
    let saved = Profile::save(None, llc, clock::now())
        .expect("годный профиль")
        .expect("новый профиль");
    let mut writes = Writes::default();
    writes.insert(&saved);
    commit(writes).await;
    let (host, mounted) = mount_at("#/tax");
    let mut wrong = Vec::new();
    // Самый длинный кусок шаблона между подстановками — слова без дней.
    let ended = t(lang, Key::TaxLeftRelatedEnded)
        .split("{}")
        .max_by_key(|piece| piece.len())
        .unwrap_or_default();
    if !wait_for(&host, ended).await {
        wrong.push(format!(
            "нет слов о связи, которая кончилась: {}",
            text(&host)
        ));
    }
    let still = t(lang, Key::TaxLeftRelated)
        .split("{}")
        .max_by_key(|piece| piece.len())
        .unwrap_or_default();
    if text(&host).contains(still) {
        wrong.push("экран говорит, что связь есть".to_owned());
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "связь, которая кончилась: {wrong:#?}");
}

/// Заявление о налоге с оборота на первый год без связи (KV-148): связь ՍՊԸ
/// кончилась 1 сентября 2026 года, и 1 февраля 2027 года у заявления на этот
/// год — поле дня и «Подано» на экране сроков, а экран налога просит отметить
/// день. Отмеченное — днём в профиле, и 1 марта, когда срок прошёл, строка
/// ещё есть — день можно поправить, — а экран налога говорит, что заявление
/// подано в срок. «Вернуть» снимает отметку.
#[wasm_bindgen_test]
async fn the_application_after_a_link_is_marked_filed() {
    use kvartik_core::model::activity::ActivityCode;
    use kvartik_core::model::profile::{Person, Regime};
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    Device::new().set_ui_lang(lang);
    let day = |year, month, day| Date::new(year, month, day).expect("в тесте — годный день");
    let line = |text: &str| Line::new(text).expect("в тесте — годный текст");
    let until = day(2026, 9, 1);
    let mut llc = ProfileData {
        form: LegalForm::Llc,
        regime: Some(Regime::Turnover),
        activities: vec![ActivityCode::parse("62.01.0").expect("годный код")],
        related: Some(Related::Ended(Link {
            since: day(2026, 3, 1),
            until,
        })),
        person: Person {
            registered: Some(day(2024, 1, 10)),
            ..Person::default()
        },
        ..ProfileData::default()
    };
    llc.name.ru = line("Пример");
    llc.director.name.ru = line("Анна Акопян");
    let saved = Profile::save(None, llc, clock::now())
        .expect("годный профиль")
        .expect("новый профиль");
    let mut writes = Writes::default();
    writes.insert(&saved);
    commit(writes).await;
    let filed = || async {
        stored_profile()
            .await
            .ok()
            .flatten()
            .and_then(|profile| profile.data().turnover_after_related_in(2027))
    };
    let mut wrong = Vec::new();
    let february = day(2027, 2, 1);
    clock::pretend_today(Some(february));
    let (host, mounted) = mount_at("#/deadlines");
    let what = fill(t(lang, Key::DeadlineApplication), &["2027"]);
    let listed = super::documents::wait_until(|| {
        super::section_text(&host, "deadlines").contains(&what)
            && button(&host, &[t(lang, Key::ApplyMark)]).is_some()
    })
    .await;
    if !listed {
        wrong.push(format!("нет «{what}» с кнопкой «Подано»"));
    }
    // Экран налога открывается на квартале к уплате — IV квартале 2026 года;
    // следующий — уже первый год без связи.
    let next_quarter = |host: &HtmlElement| {
        let label = t(lang, Key::LedgerNextQuarter);
        host.query_selector(&format!("#tax button[aria-label=\"{label}\"]"))
            .ok()
            .flatten()
            .map(wasm_bindgen::JsCast::unchecked_into::<HtmlElement>)
    };
    set_hash("#/tax");
    if super::documents::wait_until(|| next_quarter(&host).is_some()).await
        && let Some(next) = next_quarter(&host)
    {
        next.click();
    }
    let ended = i18n::date(lang, until);
    if !wait_for(&host, &fill(t(lang, Key::TaxAfterRelated), &[&ended])).await {
        wrong.push("экран налога не просит отметить день заявления".to_owned());
    }
    set_hash("#/deadlines");
    match button(&host, &[t(lang, Key::ApplyMark)]) {
        Some(mark) => mark.click(),
        None => wrong.push("нет кнопки «Подано»".to_owned()),
    }
    let marked = fill(
        t(lang, Key::DeadlineAppliedOn),
        &[&i18n::date(lang, february)],
    );
    if !wait_for(&host, &marked).await || filed().await != Some(february) {
        wrong.push(format!("день не записан: {:?}", filed().await));
    }
    drop(mounted);
    host.remove();

    // Срок, 22 февраля, прошёл.
    clock::pretend_today(Some(day(2027, 3, 1)));
    let (host, mounted) = mount_at("#/deadlines");
    if !wait_for(&host, &marked).await {
        wrong.push("после срока отмеченного заявления в списке нет".to_owned());
    }
    set_hash("#/tax");
    if super::documents::wait_until(|| next_quarter(&host).is_some()).await
        && !text(&host).contains(
            t(lang, Key::TaxAfterRelatedFiled)
                .split("{}")
                .next()
                .unwrap_or_default(),
        )
        && let Some(next) = next_quarter(&host)
    {
        next.click();
    }
    let on_time = fill(
        t(lang, Key::TaxAfterRelatedFiled),
        &[&ended, &i18n::date(lang, february)],
    );
    if !wait_for(&host, &on_time).await {
        wrong.push(format!("экран налога не сказал «{on_time}»"));
    }
    set_hash("#/deadlines");
    match button(&host, &[t(lang, Key::DocUnannul)]) {
        Some(undo) => undo.click(),
        None => wrong.push("нет «Вернуть» у отметки".to_owned()),
    }
    let mut removed = false;
    for _ in 0..100 {
        if filed().await.is_none() {
            removed = true;
            break;
        }
        super::sleep(50).await;
    }
    if !removed {
        wrong.push("«Вернуть» не сняло отметку".to_owned());
    }
    clock::pretend_today(None);
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "заявление после связи: {wrong:#?}");
}
