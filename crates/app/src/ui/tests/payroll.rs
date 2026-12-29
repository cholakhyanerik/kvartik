//! Зарплата в окне (задача 148, этап 5б). Экран открыт только браузерным
//! тестам (`payroll::PAYROLL_OPEN`), и здесь он и проверяется: людям зарплату
//! откроет KV-192 (тест `crates/app/tests/llc_hidden.rs`).

use kvartik_core::i18n::{self, Key, Lang, t};
use kvartik_core::model::date::Date;
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::payroll::{Employee, EmployeeData, Insured, Salary, Social};
use kvartik_core::model::text::Line;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

use super::annual::choose;
use super::documents::forget_device;
use super::{button, field, mount_at, sleep, type_into, wait_for};
use crate::platform::{clock, set_hash};
use crate::store::{Store, StoreError, Writes};

/// Текст страницы теста.
fn text(host: &HtmlElement) -> String {
    host.text_content().unwrap_or_default()
}

/// Подождать, пока текст уйдёт из окна; `false` — не дождались за пять секунд.
async fn wait_gone(host: &HtmlElement, gone: &str) -> bool {
    for _ in 0..100 {
        if !text(host).contains(gone) {
            return true;
        }
        sleep(50).await;
    }
    false
}

/// Графы чисел месячного расчёта на экране зарплаты: номер и весь текст
/// строки графы.
fn form_fields(host: &HtmlElement) -> Vec<(String, String)> {
    let Ok(items) = host.query_selector_all("#payroll .payroll-form .report-field") else {
        return Vec::new();
    };
    (0..items.length())
        .filter_map(|at| items.item(at))
        .filter_map(|item| item.dyn_into::<HtmlElement>().ok())
        .map(|item| {
            let number = item
                .query_selector(".report-no")
                .ok()
                .flatten()
                .and_then(|node| node.text_content())
                .unwrap_or_default();
            (number, item.text_content().unwrap_or_default())
        })
        .collect()
}

/// Работники и зарплаты из базы программы.
async fn stored() -> Result<(Vec<Employee>, Vec<Salary>), StoreError> {
    let store = Store::open(|_| {}).await?;
    let tx = store.read()?;
    Ok((tx.all::<Employee>().await?, tx.all::<Salary>().await?))
}

/// Сумма в драмах, как её пишет окно.
fn drams(lang: Lang, value: i64) -> String {
    i18n::money(lang, Money::new(value, Currency::Amd))
}

/// Первое число прошлого месяца — работник, принятый в этот день, работает
/// и в месяце, который экран показывает первым (прошлый или этот).
fn first_of_last_month() -> Date {
    let today = clock::today().expect("часы теста с датой");
    let (year, month) = match today.month() {
        1 => (today.year() - 1, 12),
        month => (today.year(), month - 1),
    };
    Date::new(year, month, 1).expect("первое число месяца")
}

/// Пока база не открылась, экран говорит «Загрузка…», а не «работников нет»,
/// и «Добавить работника» не даёт: форма, открытая раньше базы, на
/// «Сохранить» молча не делала ничего — так тест ниже упал в CI Firefox
/// (0.0.303), где база открывается дольше.
#[wasm_bindgen_test]
async fn the_payroll_screen_waits_for_the_base() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    crate::store::device::Device::new().set_ui_lang(lang);
    // Удаление ждёт упрямого соединения, а открытие базы окном — удаления.
    let stubborn = crate::store::stubborn(crate::store::DB_NAME).await;
    js_sys::futures::spawn_local(crate::store::delete_database(crate::store::DB_NAME));
    let (host, mounted) = mount_at("#/payroll");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::PayrollEmployees)).await {
        wrong.push("экран зарплаты не нарисован".to_owned());
    }
    let staff = || {
        host.query_selector("#payroll .payroll-staff")
            .ok()
            .flatten()
            .and_then(|section| section.text_content())
            .unwrap_or_default()
    };
    for _ in 0..3 {
        if !staff().contains(t(lang, Key::PartLoading)) {
            wrong.push(format!("база закрыта, а список говорит «{}»", staff()));
        }
        if button(&host, &[t(lang, Key::PayrollAdd)]).is_some() {
            wrong.push("база закрыта, а «Добавить работника» есть".to_owned());
        }
        sleep(100).await;
    }
    stubborn.close();
    if !wait_for(&host, t(lang, Key::PayrollNone)).await {
        wrong.push("база открылась, а «работников нет» не сказано".to_owned());
    }
    if button(&host, &[t(lang, Key::PayrollAdd)]).is_none()
        || staff().contains(t(lang, Key::PartLoading))
    {
        wrong.push(format!("база открылась, а список — «{}»", staff()));
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "зарплата до базы: {wrong:#?}");
}

/// Работник и зарплата — через экран зарплаты: без имени и дня приёма форма
/// не сохраняет и говорит словами; у дня приёма — слова о заявке
/// о регистрации; сохранённый работник с ответом о соцплатеже — в базе;
/// зарплата месяца 300 000 ֏ (со ступенью) — удержания, посчитанные руками:
/// подоходный налог 60 000, соцплатёж 15 000, гербовый сбор 1 000, взнос
/// медстраховки — «не посчитан», на руки без него 224 000, итог — 76 000;
/// срок месячного расчёта на экране сроков называет удержанное; выгрузка
/// года собирается файлом; зарплату месяца убирают меткой; работника убирают
/// и возвращают.
#[wasm_bindgen_test]
async fn employees_and_salaries_through_the_payroll_screen() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    crate::store::device::Device::new().set_ui_lang(lang);
    let (host, mounted) = mount_at("#/payroll");
    let mut wrong = Vec::new();
    if !wait_for(&host, t(lang, Key::PayrollNone)).await {
        wrong.push("пустой экран зарплаты не сказал, что работников нет".to_owned());
    }
    for key in [Key::PayrollNotCounted, Key::PayrollSocialCap] {
        if !text(&host).contains(t(lang, key)) {
            wrong.push(format!("не сказано: {}", t(lang, key)));
        }
    }
    match button(&host, &[t(lang, Key::PayrollAdd)]) {
        Some(add) => add.click(),
        None => wrong.push("нет «Добавить работника»".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::EmployeeHiredHint)).await {
        wrong.push("у дня приёма нет слов о заявке о регистрации".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить» у формы работника".to_owned()),
    }
    for key in [Key::EmployeeNameMissing, Key::EmployeeDayInvalid] {
        if !wait_for(&host, t(lang, key)).await {
            wrong.push(format!("пустая форма не сказала: {}", t(lang, key)));
        }
    }
    match field(&host, t(lang, Key::EmployeeName), 0) {
        Some(input) => type_into(&input, "Արամ Պետրոսյան"),
        None => wrong.push("нет поля имени".to_owned()),
    }
    let hired = first_of_last_month();
    // Месяц, который экран показывает первым, — как `payroll::first_month`, —
    // и кончился ли он.
    let today = clock::today().expect("часы теста с датой");
    let last = (hired.year(), hired.month());
    let ended = kvartik_core::tax::deadlines::payroll_month(last.0, last.1)
        .is_some_and(|deadline| deadline.day >= today);
    let first_month = if ended {
        last
    } else {
        (today.year(), today.month())
    };
    match field(&host, t(lang, Key::EmployeeHired), 0) {
        Some(input) => type_into(&input, &hired.iso()),
        None => wrong.push("нет поля дня приёма".to_owned()),
    }
    if !choose(
        &host,
        t(lang, Key::SocialLegend),
        t(lang, Key::SocialGraded),
    ) {
        wrong.push("ответа о соцплатеже не выбрать".to_owned());
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить» после правки".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::EmployeeSaved)).await {
        wrong.push("работник не сохранился".to_owned());
    }
    match stored().await {
        Ok((employees, _))
            if employees.len() == 1
                && employees[0].data().hired == hired
                && employees[0].data().social == Some(Social::Graded)
                && employees[0].data().name.as_str() == "Արամ Պետրոսյան" => {}
        other => wrong.push(format!("в базе не тот работник: {other:?}")),
    }

    // Зарплата месяца — и удержания с неё.
    match field(&host, t(lang, Key::SalaryGross), 0) {
        Some(input) => type_into(&input, "300000"),
        None => wrong.push("нет поля зарплаты месяца".to_owned()),
    }
    match button(&host, &[t(lang, Key::ProfileSave)]) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить» у зарплаты".to_owned()),
    }
    if !wait_for(&host, &drams(lang, 224_000)).await {
        wrong.push("на руки без медстраховки — не 224 000".to_owned());
    }
    let shown = text(&host);
    for (what, value) in [
        ("подоходный налог", drams(lang, 60_000)),
        ("соцплатёж", drams(lang, 15_000)),
        ("гербовый сбор", drams(lang, 1_000)),
        ("удержать всего", drams(lang, 76_000)),
        ("медстраховка", t(lang, Key::AnnualUnknown).to_owned()),
    ] {
        if !shown.contains(&value) {
            wrong.push(format!("{what}: нет «{value}»"));
        }
    }
    match stored().await {
        Ok((_, salaries))
            if salaries.len() == 1
                && !salaries[0].is_deleted()
                && salaries[0].data().gross == 300_000 => {}
        other => wrong.push(format!("в базе не та зарплата: {other:?}")),
    }

    // Числа месячного расчёта полями формы (этап 5в): графы раздела I
    // с номерами, часы и свободные места — «впишите сами», соцплатёж и сбор —
    // «система заполнит сама», сводные данные посчитаны; графа медстраховки —
    // только у редакции месяца с ней (приказ N 727-Ն — с декабря 2026 года).
    if !wait_for(&host, t(lang, Key::PayrollFormSection3)).await {
        wrong.push("нет чисел месячного расчёта".to_owned());
    }
    let numbers = stored().await.ok().and_then(|(employees, salaries)| {
        kvartik_core::tax::payroll::Numbers::of(&employees, &salaries, first_month.0, first_month.1)
    });
    match numbers {
        Some(numbers) => {
            let form = numbers.form;
            let fields = form_fields(&host);
            let has = |number: &str, value: &str| {
                fields
                    .iter()
                    .any(|(own, text)| own == number && text.contains(value))
            };
            let yours = t(lang, Key::PayrollFormYours);
            let auto = t(lang, Key::PayrollFormAuto);
            for (number, value) in [
                (&form.employee.salary, drams(lang, 300_000)),
                (&form.employee.income_tax, drams(lang, 60_000)),
                (&form.employee.social, drams(lang, 15_000)),
                (&form.employee.social, auto.to_owned()),
                (&form.employee.stamp, drams(lang, 1_000)),
                (&form.employee.hours, yours.to_owned()),
                (&form.vacancies, yours.to_owned()),
                (&form.summary.income_tax, drams(lang, 60_000)),
                (&form.summary.income_tax_due, drams(lang, 60_000)),
                (&form.summary.social, drams(lang, 15_000)),
                (&form.summary.stamp, drams(lang, 1_000)),
            ] {
                if !has(number, &value) {
                    wrong.push(format!("у графы {number} нет «{value}»: {fields:?}"));
                }
            }
            let health = fields
                .iter()
                .any(|(own, _)| own == "1.14.2" || own == "3.7");
            // За месяцы, взносы которых в расчёт не вносят (закон ՀՕ-459-Ն,
            // ст. 46, ч. 14), вместо граф — слова.
            if health != (form.employee.health.is_some() && numbers.health_in_return) {
                wrong.push(format!(
                    "графа медстраховки на экране — {health}, а в форме месяца — {:?}, в расчёт вносят — {}",
                    form.employee.health, numbers.health_in_return
                ));
            }
            if text(&host).contains(t(lang, Key::PayrollFormIncomplete)) {
                wrong.push("полные числа названы неполными".to_owned());
            }
            // «Скопировать» у зарплаты — цифрами, как её вписывают в форму.
            let copy = i18n::fill(
                t(lang, Key::ReportCopyField),
                &[&i18n::fill(
                    t(lang, Key::ReportHeading),
                    &[&form.employee.salary, t(lang, Key::PayrollFormSalary)],
                )],
            );
            super::report::stub_clipboard(false);
            let button = host
                .query_selector(&format!("#payroll button[aria-label=\"{copy}\"]"))
                .ok()
                .flatten()
                .map(JsCast::unchecked_into::<HtmlElement>);
            match button {
                Some(button) => button.click(),
                None => wrong.push(format!("нет кнопки «{copy}»")),
            }
            if !wait_for(&host, t(lang, Key::ReportCopied)).await {
                wrong.push("у зарплаты не сказано «скопировано»".to_owned());
            }
            if super::report::copied().as_deref() != Some("300000") {
                wrong.push(format!(
                    "в буфере не 300000 цифрами, а {:?}",
                    super::report::copied()
                ));
            }
            super::report::unstub_clipboard();
        }
        None => wrong.push(format!("нет записи формы на месяц {first_month:?}")),
    }

    // Выгрузка года — файлом в самом нажатии.
    let link = host
        .query_selector("#payroll a[download]")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into::<HtmlElement>);
    match link {
        Some(link) => {
            // Скачивание в тесте не нужно: адрес файла ссылка получает ещё
            // в обработчике, а переход снимаем.
            let listener = wasm_bindgen::closure::Closure::<dyn Fn(web_sys::Event)>::new(
                |event: web_sys::Event| event.prevent_default(),
            );
            let _ =
                link.add_event_listener_with_callback("click", listener.as_ref().unchecked_ref());
            link.click();
            let href = link.get_attribute("href").unwrap_or_default();
            if !href.starts_with("blob:") {
                wrong.push(format!("выгрузка не собралась: {href}"));
            }
            if text(&host).contains(t(lang, Key::ExportFailed)) {
                wrong.push("выгрузка сказала, что не собралась".to_owned());
            }
            let _ = link
                .remove_event_listener_with_callback("click", listener.as_ref().unchecked_ref());
        }
        None => wrong.push("нет ссылки выгрузки".to_owned()),
    }
    drop(mounted);
    host.remove();

    // Срок месячного расчёта — на экране сроков; удержанное у него — когда
    // месяц кончился (экран зарплаты показывает первым прошлый месяц, пока
    // срок его расчёта не прошёл, а с того дня — нынешний, ещё идущий).
    let (host, mounted) = mount_at("#/deadlines");
    let payroll = kvartik_core::tax::deadlines::what(
        lang,
        kvartik_core::tax::deadlines::Kind::Payroll {
            year: first_month.0,
            month: first_month.1,
        },
    );
    let withheld = t(lang, Key::DeadlinePayrollWithheld)
        .split("{}")
        .next()
        .unwrap_or_default();
    if !wait_for(&host, &payroll).await {
        wrong.push(format!("на экране сроков нет «{payroll}»"));
    }
    let named = text(&host).contains(withheld) && text(&host).contains(&drams(lang, 76_000));
    if named != ended {
        wrong.push(format!(
            "удержанное у срока: есть — {named}, а месяц кончился — {ended}"
        ));
    }
    drop(mounted);
    host.remove();

    // Зарплату месяца убирают — меткой.
    let (host, mounted) = mount_at("#/payroll");
    if !wait_for(&host, t(lang, Key::SalaryRemove)).await {
        wrong.push("нет «Убрать зарплату месяца»".to_owned());
    }
    match button(&host, &[t(lang, Key::SalaryRemove)]) {
        Some(remove) => remove.click(),
        None => wrong.push("кнопки «Убрать зарплату месяца» не нажать".to_owned()),
    }
    if !wait_gone(&host, &drams(lang, 224_000)).await {
        wrong.push("убранная зарплата осталась на экране".to_owned());
    }
    if !wait_for(&host, "Արամ Պետրոսյան").await
        || !text(&host).contains(
            t(lang, Key::PayrollMissing)
                .split("{}")
                .next()
                .unwrap_or_default(),
        )
    {
        wrong.push("без зарплаты месяц не говорит, у кого она не внесена".to_owned());
    }
    match stored().await {
        Ok((_, salaries)) if salaries.len() == 1 && salaries[0].is_deleted() => {}
        other => wrong.push(format!("зарплата не убрана меткой: {other:?}")),
    }

    // Работника убирают и возвращают.
    let entry = host
        .query_selector(".payroll-staff-list button.entry")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into::<HtmlElement>);
    match entry {
        Some(entry) => entry.click(),
        None => wrong.push("работника в списке не открыть".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::EmployeeRemove)).await {
        wrong.push("у записанного работника нет «Убрать работника»".to_owned());
    }
    match button(&host, &[t(lang, Key::EmployeeRemove)]) {
        Some(remove) => remove.click(),
        None => wrong.push("кнопки «Убрать работника» не нажать".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::EmployeeRemoved)).await {
        wrong.push("о убранном работнике не сказано".to_owned());
    }
    match stored().await {
        Ok((employees, _)) if employees.len() == 1 && employees[0].is_deleted() => {}
        other => wrong.push(format!("работник не убран меткой: {other:?}")),
    }
    match button(&host, &[t(lang, Key::ClientRestore)]) {
        Some(restore) => restore.click(),
        None => wrong.push("нет «Восстановить» у убранного работника".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::EmployeeRestored)).await {
        wrong.push("работник не вернулся".to_owned());
    }
    match stored().await {
        Ok((employees, _)) if employees.len() == 1 && !employees[0].is_deleted() => {}
        other => wrong.push(format!("в базе работник не возвращён: {other:?}")),
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "зарплата в окне: {wrong:#?}");
}

/// Открыть форму работника `name` из списка; `false` — не открылась.
async fn open_employee(host: &HtmlElement, name: &str) -> bool {
    let lang = Lang::Ru;
    let entry = super::documents::row_with(host, ".payroll-staff-list", name)
        .and_then(|row| row.query_selector("button").ok().flatten())
        .map(JsCast::unchecked_into::<HtmlElement>);
    match entry {
        Some(entry) => entry.click(),
        None => return false,
    }
    wait_for(host, t(lang, Key::EmployeeRemove)).await
}

/// «Сохранить» формы работника: у строк зарплаты над ней — такая же кнопка.
fn form_save(host: &HtmlElement) -> Option<HtmlElement> {
    host.query_selector(".payroll-staff form button[type=submit]")
        .ok()
        .flatten()
        .map(JsCast::unchecked_into)
}

/// Взнос медстраховки и перемена ответа — через форму работника (KV-148).
/// Арам, 600 000 ֏ со ступенью: подоходный 120 000, соцплатёж 35 000, сбор
/// 1 000; ответили «застрахован раньше» — взнос 10 800 (и за декабрь 2026
/// года, и с 2027), на руки 433 200. Ани, 100 000 ֏, впервые с этого месяца:
/// 20 000, 5 000, 1 000, из зарплаты 2 000 и 4 400 за счёт работодателя, на
/// руки 72 000. Итог: удержать 194 800, за счёт работодателя 4 400,
/// перечислить 199 200; графа 3.7 — 17 200. День первого взноса форма
/// подсказывает по дню приёма. Другой ответ о соцплатеже спрашивает день, и
/// с ним прежний месяц не меняется, а «Убрать последнюю перемену» возвращает
/// прежний ответ.
#[wasm_bindgen_test]
async fn the_premium_and_a_changed_answer_through_the_form() {
    crate::store::delete_database(crate::store::DB_NAME).await;
    let lang = Lang::Ru;
    crate::store::device::Device::new().set_ui_lang(lang);
    let today = clock::today().expect("часы теста с датой");
    let hired = first_of_last_month();
    // Месяц, который экран показывает первым, — как `payroll::first_month`.
    let shown = match kvartik_core::tax::deadlines::payroll_month(hired.year(), hired.month()) {
        Some(deadline) if deadline.day >= today => hired,
        _ => Date::new(today.year(), today.month(), 1).expect("первое число месяца"),
    };
    let next = shown.last_of_month().add_days(1).expect("следующий месяц");
    let worker = |name: &str, insured: Option<Insured>| {
        Employee::create(
            EmployeeData {
                name: Line::new(name).expect("имя"),
                hired,
                left: None,
                social: Some(Social::Graded),
                social_later: Vec::new(),
                insured,
                state_pays_from: None,
            },
            clock::now(),
        )
        .expect("работник")
    };
    let aram = worker("Արամ", None);
    let ani = worker("Անի", Some(Insured::Since(shown)));
    let mut writes = Writes::default();
    for (employee, gross) in [(&aram, 600_000), (&ani, 100_000)] {
        writes.insert(employee);
        let salary = Salary::set(
            None,
            employee,
            shown.year(),
            shown.month(),
            gross,
            clock::now(),
        )
        .expect("зарплата")
        .expect("новая");
        writes.insert(&salary);
    }
    super::documents::commit(writes).await;
    let (host, mounted) = mount_at("#/payroll");
    let mut wrong = Vec::new();
    // Ответа у Арама нет: взнос не посчитан, итог — без него, и так назван.
    for words in [
        t(lang, Key::InsuredUnknown),
        t(lang, Key::PayrollWithheldAll),
        t(lang, Key::WithholdingNet),
    ] {
        if !wait_for(&host, words).await {
            wrong.push(format!("без ответа о медстраховке нет «{words}»"));
        }
    }
    if !open_employee(&host, "Արամ").await {
        wrong.push("форма Арама не открылась".to_owned());
    }
    let legend = t(lang, Key::InsuredLegend);
    if !choose(&host, legend, t(lang, Key::InsuredSince)) {
        wrong.push("ответа «впервые» не выбрать".to_owned());
    }
    let hint = kvartik_core::tax::payroll::first_premium(hired).map(Date::iso);
    let mut filled = None;
    for _ in 0..40 {
        filled = field(&host, t(lang, Key::InsuredSinceDay), 0).map(|input| input.value());
        if filled == hint {
            break;
        }
        sleep(50).await;
    }
    if filled != hint {
        wrong.push(format!("день первого взноса {filled:?}, а не {hint:?}"));
    }
    if !text(&host).contains(t(lang, Key::InsuredSinceHint)) {
        wrong.push("у дня первого взноса нет слов, как его узнать".to_owned());
    }
    // «Не знаю» снимает ответ, и поля дня нет.
    if !choose(&host, legend, t(lang, Key::AnswerUnknown))
        || !wait_gone(&host, t(lang, Key::InsuredSinceHint)).await
    {
        wrong.push("«Не знаю» не сняло ответа".to_owned());
    }
    if !choose(&host, legend, t(lang, Key::InsuredBefore)) {
        wrong.push("ответа «раньше» не выбрать".to_owned());
    }
    // Другой ответ о соцплатеже — и поле дня.
    if field(&host, t(lang, Key::SocialFrom), 0).is_some() {
        wrong.push("день перемены спрошен до перемены".to_owned());
    }
    if !choose(&host, t(lang, Key::SocialLegend), t(lang, Key::SocialFlat)) {
        wrong.push("другого ответа о соцплатеже не выбрать".to_owned());
    }
    if !wait_for(&host, t(lang, Key::SocialFromHint)).await {
        wrong.push("у перемены ответа нет слов о дне".to_owned());
    }
    match field(&host, t(lang, Key::SocialFrom), 0) {
        Some(input) => type_into(&input, &next.iso()),
        None => wrong.push("нет поля дня перемены".to_owned()),
    }
    match form_save(&host) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить» у формы".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::EmployeeSaved)).await {
        wrong.push(format!("ответы не сохранились: {}", text(&host)));
    }
    let aram_data = |employees: &[Employee]| {
        employees
            .iter()
            .find(|employee| employee.id() == aram.id())
            .map(|employee| employee.data().clone())
    };
    match stored().await.map(|(employees, _)| aram_data(&employees)) {
        Ok(Some(data))
            if data.insured == Some(Insured::Before)
                && data.social_in(shown.year(), shown.month()) == Some(Social::Graded)
                && data.social_in(next.year(), next.month()) == Some(Social::Flat) => {}
        other => wrong.push(format!("в базе не те ответы: {other:?}")),
    }
    for (what, value) in [
        ("на руки Арама", 433_200),
        ("на руки Ани", 72_000),
        ("удержать из зарплат", 194_800),
        ("за счёт работодателя", 4_400),
        ("перечислить всего", 199_200),
    ] {
        if !wait_for(&host, &drams(lang, value)).await {
            wrong.push(format!("{what}: нет {value}"));
        }
    }
    // Графы взносов — с месяца, за который их вносят в расчёт; за декабрь
    // 2026 года — слова, что графы может не быть, а перечислить взнос нужно
    // (закон ՀՕ-459-Ն, ст. 46, ч. 14).
    let numbers = stored().await.ok().and_then(|(employees, salaries)| {
        kvartik_core::tax::payroll::Numbers::of(&employees, &salaries, shown.year(), shown.month())
    });
    match numbers.map(|numbers| {
        let form = &numbers.form;
        (
            numbers.health_in_return,
            form.employee
                .health
                .clone()
                .zip(form.summary.health.clone()),
        )
    }) {
        Some((in_return, Some((column, total)))) => {
            let not_yet = i18n::fill(t(lang, Key::PayrollFormHealthNotYet), &[&column, &total]);
            let fields = form_fields(&host);
            let filled = fields
                .iter()
                .any(|(own, text)| *own == total && text.contains(&drams(lang, 17_200)));
            if filled != in_return || text(&host).contains(&not_yet) == in_return {
                wrong.push(format!(
                    "взносы в расчёт вносят — {in_return}, а графа {total} с суммой — {filled}: {fields:?}"
                ));
            }
        }
        other => wrong.push(format!("у формы месяца нет граф взноса: {other:?}")),
    }
    for key in [
        Key::WithholdingNetAll,
        Key::PayrollToPay,
        Key::PremiumEmployer,
    ] {
        if !text(&host).contains(t(lang, key)) {
            wrong.push(format!("нет подписи «{}»", t(lang, key)));
        }
    }
    // Перемена видна в форме, и её убирают.
    if !open_employee(&host, "Արամ").await {
        wrong.push("форма Арама не открылась снова".to_owned());
    }
    let since = i18n::fill(
        t(lang, Key::SocialSince),
        &[&i18n::date(lang, next), t(lang, Key::SocialFlat)],
    );
    if !wait_for(&host, &since).await {
        wrong.push(format!("в форме нет «{since}»"));
    }
    match button(&host, &[t(lang, Key::SocialUndo)]) {
        Some(undo) => undo.click(),
        None => wrong.push("нет «Убрать последнюю перемену»".to_owned()),
    }
    if !wait_gone(&host, &since).await {
        wrong.push("убранная перемена осталась в форме".to_owned());
    }
    match form_save(&host) {
        Some(save) => save.click(),
        None => wrong.push("нет «Сохранить» после отмены".to_owned()),
    }
    if !wait_for(&host, t(lang, Key::EmployeeSaved)).await {
        wrong.push("отмена перемены не сохранилась".to_owned());
    }
    match stored().await.map(|(employees, _)| aram_data(&employees)) {
        Ok(Some(data))
            if data.social_later.is_empty() && data.social_now() == Some(Social::Graded) => {}
        other => wrong.push(format!("перемена не убрана: {other:?}")),
    }
    drop(mounted);
    host.remove();
    set_hash("");
    forget_device();
    crate::store::delete_database(crate::store::DB_NAME).await;
    assert!(wrong.is_empty(), "медстраховка в окне: {wrong:#?}");
}
