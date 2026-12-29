//! Зарплата (задача 148, этап 5б): экран работников и зарплат месяца — у ԱՁ
//! и у ՍՊԸ — с удержаниями агента, сроком месячного расчёта и выгрузкой года
//! для бухгалтера.
//!
//! # Людям пока не видно
//!
//! Зарплату людям откроет KV-192: слова экрана утверждает человек (решение
//! 2026-12-08), а ответ ՊԵԿ о взносе медстраховки и пункт политики о данных
//! работника уже есть. До того экран открыт только браузерным тестам окна — [`PAYROLL_OPEN`] = `cfg!(test)`: в
//! сборке для людей нет ни строки на экране налога ([`PayrollEntry`]), ни
//! раздела в окне (`ui/mod.rs`), ни адреса `#/payroll` — он ведёт на главный
//! (`Screen::from_hash`), а код экрана ([`page`]) компилятор выбрасывает
//! (Правило 1). Держит это тест `crates/app/tests/llc_hidden.rs`. Сроки
//! месячного расчёта и его суммы — в общем списке сроков (`deadlines::between`),
//! но встают они, только когда в базе есть работники, а завести их людям
//! нечем.
//!
//! # Что считает и чего нет
//!
//! Считает ядро (`tax::payroll`): подоходный налог, соцплатёж, гербовый сбор
//! и с 0.0.312 взнос медстраховки (KV-148) — долю из зарплаты и долю за счёт
//! работодателя — по ответам о работнике (`Social`, `Insured`), а без ответа —
//! «не посчитан», не ноль (Правило 6): без взноса и «на руки», и итог — «без
//! взноса медстраховки», так и названы. Ответ о соцплатеже меняют с месяца
//! (`EmployeeData::answer_social`): прежние месяцы остаются как были. Отказа
//! работника от предела базы соцплатежа (ՀՕ-244-Ն, ст. 6, ч. 11) программа не
//! знает и говорит это (решение человека 2026-12-08, п. 4). Отпуска,
//! больничные, премии, совместительство и расчёт при увольнении — у бухгалтера.
//! Минимум зарплаты при неполном времени программа не проверяет, а у поля —
//! слова человека (решение 2026-12-08, п. 2).
//!
//! Под итогом месяца — «Числа для расчёта» (этап 5в, 0.0.265): месяц полями
//! месячного расчёта агента по приказу ՊԵԿ N 300-Ն, номера граф — запись
//! файла правил на месяц (`tax::payroll::Numbers`); вид и «скопировать» —
//! как у чисел квартала (`ui/report.rs`).
//!
//! Каждое действие — команда ядра (`Employee::create`, `edit`, `remove`,
//! `restore`, `Salary::set`, `remove`) и одна транзакция хранилища
//! (CLAUDE.md, «Данные меняются одним путём»).

use kvartik_core::format::export;
use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::date::Date;
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::payroll::{
    self as staff, Employee, EmployeeData, EmployeeError, Insured, Salary, SalaryData, SalaryError,
    Social, SocialChange,
};
use kvartik_core::model::record::{RecordId, Timestamp};
use kvartik_core::model::text::Line;
use kvartik_core::tax::deadlines;
use kvartik_core::tax::payroll::{self, Answers, Month, Numbers, Withholding};
use kvartik_core::tax::rules::Percent;
use leptos::ev::MouseEvent;
use leptos::html::A;
use leptos::prelude::*;

use super::backup::BackupChip;
use super::form::{FieldError, TextField};
use super::icon::{Icon, icon};
use super::ledger::tax_part;
use super::profile::Choice;
use super::report::{Copied, Status, copy};
use super::route::{Router, Screen};
use super::split::screen;
use super::storage::error_key;
use super::tax::{self, Part, drams, percent};
use super::tr;
use crate::platform::clock;
use crate::platform::file::Download;
use crate::store::{Store, StoreError, Writes};

/// Открыта ли зарплата: до KV-192 — только в браузерных тестах окна (шапка
/// модуля). В выпускной
/// сборке это `false`, и экрана нет вовсе.
pub(super) const PAYROLL_OPEN: bool = cfg!(test);

/// Месяц, когда часы без даты.
const FALLBACK_MONTH: (u16, u8) = (2026, 1);

/// Тип файла XLSX — как у выгрузки книги (`ui/ledger/export.rs`).
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// Экран зарплаты на языке окна: «назад» к налогу и заголовок — сразу,
/// остальное — частью wasm книги с первого показа (`split::screen`).
#[component]
pub fn PayrollScreen(ctx: tax::Ctx, router: Router) -> impl IntoView {
    let tax::Ctx { lang, backups, .. } = ctx;
    view! {
        <a class="back" href=Screen::Tax.href()>
            {icon(Icon::Back)}
            <span>{tr(lang, Key::TaxTitle)}</span>
        </a>
        <h1 tabindex="-1">{tr(lang, Key::PayrollTitle)}</h1>
        <BackupChip lang backups nudge=true />
        {screen(lang, router, Screen::Payroll, move || tax_part(ctx, Part::Payroll))}
    }
}

/// Строка «Зарплата» на экране налога — только когда зарплата открыта.
#[component]
pub fn PayrollEntry(ctx: tax::Ctx) -> impl IntoView {
    let lang = ctx.lang;
    PAYROLL_OPEN.then(|| {
        view! {
            <ul class="list payroll-entry">
                <li>
                    <a class="entry" href=Screen::Payroll.href()>
                        <span class="entry-main">
                            <span class="entry-title">{tr(lang, Key::PayrollTitle)}</span>
                            <span class="entry-meta"><span>{tr(lang, Key::PayrollEntryAbout)}</span></span>
                        </span>
                        {icon(Icon::Forward)}
                    </a>
                </li>
            </ul>
        }
    })
}

/// Содержимое экрана — зовёт часть книги (`tax::content`). Закрыта зарплата —
/// пусто, и компилятор выбрасывает код экрана из сборки (Правило 1).
pub(super) fn page(ctx: tax::Ctx) -> AnyView {
    if PAYROLL_OPEN {
        view! { <PayrollPage ctx /> }.into_any()
    } else {
        ().into_any()
    }
}

/// Месяц, который экран показывает первым: прошлый, пока срок его месячного
/// расчёта не прошёл, иначе этот.
fn first_month(today: Option<Date>) -> (u16, u8) {
    let Some(today) = today else {
        return FALLBACK_MONTH;
    };
    let now = (today.year(), today.month());
    let previous = step(now, false);
    match deadlines::payroll_month(previous.0, previous.1) {
        Some(deadline) if deadline.day >= today => previous,
        _ => now,
    }
}

/// Соседний месяц: следующий (`next`) или прошлый.
fn step((year, month): (u16, u8), next: bool) -> (u16, u8) {
    match (next, month) {
        (true, 12) => (year.saturating_add(1), 1),
        (true, _) => (year, month + 1),
        (false, 1) => (year.saturating_sub(1).max(Date::MIN_YEAR), 12),
        (false, _) => (year, month - 1),
    }
}

/// Что делает экран со списком работников.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Editing {
    New,
    Edit(RecordId),
}

/// Сообщение о сделанном — над списком работников.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Notice {
    Saved,
    /// Убран — с «Вернуть» рядом.
    Removed(RecordId),
    Restored,
}

/// Содержимое экрана: что это, месяц с зарплатами и сроком, работники,
/// выгрузка и чего программа не считает.
#[component]
fn PayrollPage(ctx: tax::Ctx) -> impl IntoView {
    let lang = ctx.lang;
    ctx.sources.watch(ctx.base);
    let month = RwSignal::new(first_month(ctx.today));
    let editing = RwSignal::new(None::<Editing>);
    let notice = RwSignal::new(None::<Notice>);
    let problem = RwSignal::new(None::<Key>);
    let failure = move || {
        ctx.sources
            .closings
            .with_payroll(|_, _, unreadable| unreadable)
            .is_none()
            .then(|| ctx.sources.failure())
            .flatten()
    };
    view! {
        <p>{tr(lang, Key::PayrollAbout)}</p>
        {move || failure().map(|error| view! { <p role="alert">{tr(lang, error_key(error))}</p> })}
        {move || {
            let unreadable = ctx.sources.closings.with_payroll(|_, _, unreadable| unreadable).unwrap_or(0);
            (unreadable > 0).then(|| view! {
                <p role="alert">{move || fill(t(lang.get(), Key::PayrollUnreadable), &[&i18n::integer(lang.get(), unreadable as i64)])}</p>
            })
        }}
        <MonthBar lang month />
        <MonthView ctx month problem />
        <section class="payroll-staff">
            <h2>{tr(lang, Key::PayrollEmployees)}</h2>
            <Staff ctx editing notice problem />
        </section>
        {move || problem.get().map(|key| view! { <p class="field-error" role="alert">{tr(lang, key)}</p> })}
        <Export ctx month />
        <p class="hint">{tr(lang, Key::PayrollNotCounted)}</p>
        <p class="hint">{tr(lang, Key::PayrollSocialCap)}</p>
        <p class="tax-check">{tr(lang, Key::TaxCheck)}</p>
    }
}

/// Месяц стрелками, как квартал на экране налога.
#[component]
fn MonthBar(lang: ReadSignal<Lang>, month: RwSignal<(u16, u8)>) -> impl IntoView {
    view! {
        <div class="quarter-bar">
            <button
                type="button"
                class="round"
                aria-label=move || t(lang.get(), Key::PayrollPrevMonth)
                on:click=move |_| month.update(|shown| *shown = step(*shown, false))
            >
                {icon(Icon::Back)}
            </button>
            <p class="quarter-name month-name" aria-live="polite">
                {move || {
                    let (year, number) = month.get();
                    i18n::month_heading(lang.get(), year, number, 0)
                }}
            </p>
            <button
                type="button"
                class="round"
                aria-label=move || t(lang.get(), Key::PayrollNextMonth)
                on:click=move |_| month.update(|shown| *shown = step(*shown, true))
            >
                {icon(Icon::Forward)}
            </button>
        </div>
    }
}

/// Работник в месяце: зарплата, если внесена, и удержания с неё.
#[derive(Clone, PartialEq, Debug)]
struct Shown {
    id: RecordId,
    hired: Date,
    name: String,
    social: Option<Social>,
    /// Нет ответа, с каких пор застрахован, а он нужен: иностранца без права
    /// проживания закон не страхует.
    uninsured: bool,
    gross: Option<i64>,
    withholding: Option<Withholding>,
    /// Работал, а зарплата не внесена: сколько взноса медстраховки платит
    /// работодатель, если её не было (`payroll::unpaid_premium`).
    unpaid: Option<i64>,
}

/// Месяц: срок месячного расчёта, работники месяца — кто работал хоть день
/// или у кого есть зарплата, — с полем зарплаты и удержаниями, и итог.
#[component]
fn MonthView(
    ctx: tax::Ctx,
    month: RwSignal<(u16, u8)>,
    problem: RwSignal<Option<Key>>,
) -> impl IntoView {
    let lang = ctx.lang;
    let closings = ctx.sources.closings;
    let shown = Memo::new(move |_| {
        let (year, number) = month.get();
        closings.with_payroll(|employees, salaries, _| {
            let mut rows: Vec<Shown> = employees
                .iter()
                .filter(|employee| !employee.is_deleted())
                .filter_map(|employee| {
                    let data = employee.data();
                    let gross = Salary::current(salaries, employee.id(), year, number)
                        .map(|salary| salary.data().gross);
                    let answers = Answers::on(data, year, number);
                    (data.employed_in(year, number) || gross.is_some()).then(|| Shown {
                        id: employee.id(),
                        hired: data.hired,
                        name: data.name.as_str().to_owned(),
                        social: answers.social,
                        uninsured: answers.uninsured(),
                        gross,
                        withholding: gross.map(|gross| Withholding::of(gross, data, year, number)),
                        unpaid: payroll::unpaid_premium(data, year, number)
                            .filter(|unpaid| gross.is_none() && *unpaid > 0),
                    })
                })
                .collect();
            // Как в списке работников: по дню приёма, потом по имени.
            rows.sort_by(|a, b| (a.hired, a.name.as_str()).cmp(&(b.hired, b.name.as_str())));
            let month = Month::of(employees, salaries, year, number);
            let name = |id: RecordId| {
                employees
                    .iter()
                    .find(|employee| employee.id() == id)
                    .map(|employee| employee.data().name.as_str().to_owned())
            };
            let missing: Vec<String> = month.missing.iter().filter_map(|id| name(*id)).collect();
            // Числа месячного расчёта полями формы (этап 5в) и имена его
            // строк раздела I по порядку.
            let form = Numbers::of(employees, salaries, year, number).map(|numbers| {
                let names: Vec<String> = numbers
                    .rows
                    .iter()
                    .map(|row| name(row.employee).unwrap_or_default())
                    .collect();
                (numbers, names)
            });
            (rows, month, missing, form)
        })
    });
    // Другой месяц — прежнее «скопировано» не о нём.
    let last = RwSignal::new(None::<Copied>);
    Effect::watch(move || month.get(), move |_, _, _| last.set(None), false);
    let deadline = Memo::new(move |_| {
        let (year, number) = month.get();
        deadlines::payroll_month(year, number)
    });
    view! {
        {move || deadline.get().map(|deadline| view! {
            <p class="payroll-due">
                {move || fill(t(lang.get(), Key::PayrollMonthDue), &[&i18n::date(lang.get(), deadline.day)])}
                {move || deadlines::moved(lang.get(), deadline.kind, deadline.by_law).map(|note| view! { " " {note} })}
            </p>
        })}
        {move || shown.get().map(|(rows, totals, missing, form)| {
            let (year, number) = month.get_untracked();
            let empty = rows.is_empty();
            view! {
                <ul class="list payroll-month">
                    {rows
                        .into_iter()
                        .map(|row| view! { <SalaryRow ctx row year number problem /> })
                        .collect_view()}
                </ul>
                {empty.then(|| view! { <p class="hint">{tr(lang, Key::PayrollNoneInMonth)}</p> })}
                {(!empty).then(|| view! { <Totals lang totals missing /> })}
                {(!empty).then(|| match form {
                    Some((numbers, names)) => view! { <FormNumbers lang numbers names last /> }.into_any(),
                    None => view! { <p class="hint">{tr(lang, Key::PayrollFormNone)}</p> }.into_any(),
                })}
            }
        })}
    }
}

/// Значение графы месячного расчёта на экране.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Drams(i64),
    /// Число — получателей дохода.
    Count(i64),
    /// Код раздела II — как в таблице приказа.
    Code(&'static str),
    Percent(Percent),
    /// Числа нет — словами.
    Words(Key),
}

impl Cell {
    /// Драмы, а «нет значения» — словами `missing`, не нулём (Правило 6).
    fn drams(value: Option<i64>, missing: Key) -> Self {
        value.map_or(Self::Words(missing), Self::Drams)
    }

    /// По правилам языка.
    fn shown(self, lang: Lang) -> String {
        match self {
            Self::Drams(sum) => drams(lang, sum),
            Self::Count(count) => i18n::integer(lang, count),
            Self::Code(code) => code.to_owned(),
            Self::Percent(rate) => percent(lang, rate),
            Self::Words(key) => t(lang, key).to_owned(),
        }
    }

    /// Как графу вписывают в форму: цифрами, без пробелов и знака драма,
    /// как у чисел квартала (`report::Value::plain`); `None` — копировать
    /// нечего: ставку выбирают, а слов не вписывают.
    fn plain(self) -> Option<String> {
        match self {
            Self::Drams(sum) | Self::Count(sum) => Some(sum.to_string()),
            Self::Code(code) => Some(code.to_owned()),
            Self::Percent(_) | Self::Words(_) => None,
        }
    }
}

/// Графа формы: номер, что в ней, значение и «скопировать» — у того, что
/// вписывает человек; у графы, которую система заполнит сама, вместо кнопки —
/// слова, что число здесь для сверки. Вид — как у полей чисел квартала
/// (`ui/report.rs`, Правило 14).
#[component]
fn FormField(
    lang: ReadSignal<Lang>,
    /// Номер графы, как в форме: `1.14.1`.
    number: String,
    label: Key,
    cell: Cell,
    /// Графу вписывает человек; иначе её система заполнит сама.
    typed: bool,
    /// Своё имя поля на экране — для «скопировано».
    spot: String,
    last: RwSignal<Option<Copied>>,
) -> impl IntoView {
    let status_spot = Some(spot.clone());
    let button = typed.then(|| cell.plain()).flatten().map(|text| {
        let number = number.clone();
        view! {
            <button
                type="button"
                class="round"
                aria-label=move || {
                    let lang = lang.get();
                    let field = fill(t(lang, Key::ReportHeading), &[&number, t(lang, label)]);
                    fill(t(lang, Key::ReportCopyField), &[&field])
                }
                on:click=move |_| copy(last, Some(spot.clone()), &text)
            >
                {icon(Icon::Copy)}
            </button>
        }
    });
    view! {
        <li class="report-field">
            <span class="report-no">{number}</span>
            <span class="report-what">{tr(lang, label)}</span>
            <span class="report-value">{move || cell.shown(lang.get())}</span>
            {button}
            {(!typed).then(|| view! { <p class="report-note">{tr(lang, Key::PayrollFormAuto)}</p> })}
            <Status lang last spot=status_spot />
        </li>
    }
}

/// Числа месячного расчёта полями формы ՊԵԿ (задача 148, этап 5в): раздел I —
/// работник за работником, раздел II — иностранцы без статуса проживания
/// одной строкой, раздел III — сводные данные. Номера граф — из записи файла
/// правил на месяц (`tax::payroll::Numbers`); чего программа не знает —
/// часов и свободных мест, — так и сказано.
#[component]
fn FormNumbers(
    lang: ReadSignal<Lang>,
    numbers: Numbers,
    /// Имена работников раздела I — по порядку `numbers.rows`.
    names: Vec<String>,
    last: RwSignal<Option<Copied>>,
) -> impl IntoView {
    let form = numbers.form;
    let columns = &form.employee;
    let income_tax = numbers.income_tax();
    let social = numbers.social();
    let stamp = numbers.stamp();
    let incomplete = income_tax.is_none() || social.is_none() || stamp.is_none();
    let health = numbers.health();
    // Графы взноса медстраховки — у редакций с декабря 2026 года; за месяцы,
    // взносы которых в расчёт не вносят (закон ՀՕ-459-Ն, ст. 46, ч. 14), — слова
    // вместо граф, которых в форме может не быть.
    let (shown, not_in_return) = columns
        .health
        .clone()
        .zip(form.summary.health.clone())
        .map_or((None, None), |columns| {
            if numbers.health_in_return {
                (Some(columns), None)
            } else {
                (None, Some(columns))
            }
        });
    let health_missing = shown.is_some() && !incomplete && health.is_none();
    let (health_column, health_total) = shown.unzip();
    let employees = numbers
        .rows
        .iter()
        .zip(names)
        .enumerate()
        .map(|(index, (row, name))| {
            // Своё имя графы на экране: строка и номер графы.
            let spot = |number: &str| format!("{index}-{number}");
            let field = |number: &String, label: Key, cell: Cell, typed: bool| {
                view! { <FormField lang number=number.clone() label cell typed spot=spot(number) last /> }
            };
            view! {
                <p class="entry-title">{name}</p>
                <ul class="report-fields">
                    {field(&columns.salary, Key::PayrollFormSalary, Cell::drams(row.salary, Key::PayrollFormNotEntered), true)}
                    {field(&columns.income_tax, Key::WithholdingIncomeTax, Cell::drams(row.income_tax, Key::AnnualUnknown), true)}
                    {field(&columns.social, Key::AnnualSocial, Cell::drams(row.social, Key::AnnualUnknown), false)}
                    {field(&columns.stamp, Key::AnnualStamp, Cell::drams(row.stamp, Key::AnnualUnknown), false)}
                    {health_column.as_ref().map(|number| field(number, Key::AnnualHealth, Cell::drams(row.health, Key::AnnualUnknown), false))}
                    {field(&columns.hours, Key::PayrollFormHours, Cell::Words(Key::PayrollFormYours), true)}
                </ul>
                {row.unanswered.then(|| view! { <p class="hint">{tr(lang, Key::PayrollFormUnanswered)}</p> })}
            }
        })
        .collect_view();
    let foreigners = numbers.foreigners.map(|row| {
        let other = &form.foreigners;
        let code = other.code.as_str();
        // Неполная строка — «не посчитан», без «скопировать» (ревью налога
        // этапа 5в): неполную сумму скопировали бы в форму как расчёт.
        let count = row.count.map_or(Cell::Words(Key::AnnualUnknown), |count| {
            Cell::Count(i64::try_from(count).unwrap_or(i64::MAX))
        });
        let rate = row.rate.map_or(Cell::Words(Key::AnnualUnknown), Cell::Percent);
        let partial = row.income.is_none();
        view! {
            <h3>{move || fill(t(lang.get(), Key::PayrollFormSection2), &[code])}</h3>
            <ul class="report-fields">
                <FormField lang number=other.column.clone() label=Key::PayrollFormCode cell=Cell::Code(code) typed=true spot=other.column.clone() last />
                <FormField lang number=other.income.clone() label=Key::PayrollFormIncome cell=Cell::drams(row.income, Key::AnnualUnknown) typed=true spot=other.income.clone() last />
                <FormField lang number=other.rate.clone() label=Key::PayrollFormRate cell=rate typed=true spot=other.rate.clone() last />
                <FormField lang number=other.count.clone() label=Key::PayrollFormCount cell=count typed=true spot=other.count.clone() last />
                <FormField lang number=other.tax.clone() label=Key::WithholdingIncomeTax cell=Cell::drams(row.tax, Key::AnnualUnknown) typed=true spot=other.tax.clone() last />
            </ul>
            {partial.then(|| view! { <p class="hint">{tr(lang, Key::PayrollFormForeignersIncomplete)}</p> })}
        }
    });
    let summary = &form.summary;
    let sum = |number: &String, label: Key, value: Option<i64>| {
        view! { <FormField lang number=number.clone() label cell=Cell::drams(value, Key::AnnualUnknown) typed=false spot=number.clone() last /> }
    };
    view! {
        <section class="report-section payroll-form">
            <h2>{tr(lang, Key::ReportTitle)}</h2>
            <p class="hint">{tr(lang, Key::PayrollFormAbout)}</p>
            <h3>{tr(lang, Key::PayrollFormSection1)}</h3>
            {employees}
            <ul class="report-fields">
                <FormField lang number=form.vacancies.clone() label=Key::PayrollFormVacancies cell=Cell::Words(Key::PayrollFormYours) typed=true spot=form.vacancies.clone() last />
            </ul>
            {foreigners}
            <h3>{tr(lang, Key::PayrollFormSection3)}</h3>
            <ul class="report-fields">
                {sum(&summary.income_tax, Key::PayrollFormIncomeTaxTotal, income_tax)}
                {sum(&summary.income_tax_due, Key::PayrollFormIncomeTaxDue, income_tax)}
                {sum(&summary.social, Key::PayrollFormSocialDue, social)}
                {sum(&summary.stamp, Key::PayrollFormStampDue, stamp)}
                {health_total.as_ref().map(|number| sum(number, Key::PayrollFormHealthDue, health))}
            </ul>
            {incomplete.then(|| view! { <p class="hint">{tr(lang, Key::PayrollFormIncomplete)}</p> })}
            {health_missing.then(|| view! { <p class="hint">{tr(lang, Key::PayrollFormHealthMissing)}</p> })}
            {not_in_return.map(|(column, total)| view! {
                <p class="hint">{move || fill(t(lang.get(), Key::PayrollFormHealthNotYet), &[&column, &total])}</p>
            })}
            <p class="hint">{move || fill(t(lang.get(), Key::PayrollFormNotCovered), &[&columns.income_tax])}</p>
        </section>
    }
}

/// Итог месяца: начислено всем, удержать, взносы медстраховки за счёт
/// работодателя и сколько перечислить всего, — а без ответа о медстраховке хоть
/// у одного — удержать без неё, так и названо; и у кого зарплата не внесена.
#[component]
fn Totals(lang: ReadSignal<Lang>, totals: Month, missing: Vec<String>) -> impl IntoView {
    let gross = totals.gross();
    let employer = totals.health().map(|health| health.employer);
    let sums = match (totals.withheld(), employer, totals.to_pay()) {
        (Some(withheld), Some(employer), Some(to_pay)) => {
            let mut sums = vec![(Key::PayrollWithheldFull, Some(withheld))];
            if employer > 0 {
                sums.push((Key::PremiumEmployer, Some(employer)));
            }
            sums.push((Key::PayrollToPay, Some(to_pay)));
            sums
        }
        _ => vec![(Key::PayrollWithheldAll, totals.withheld_without_health())],
    };
    let names = missing.join(", ");
    // Зарплаты нет ни у кого — итога нет: ноль выглядел бы расчётом, а взнос
    // медстраховки за месяц без зарплаты платит работодатель (Правило 6).
    let entered = !totals.lines.is_empty();
    view! {
        {entered.then(|| view! {
            <dl class="pairs payroll-totals">
                <Sum lang label=Key::PayrollGrossAll value=Some(gross) />
                {sums.into_iter().map(|(label, value)| view! { <Sum lang label value /> }).collect_view()}
            </dl>
        })}
        {(!missing.is_empty()).then(|| view! {
            <p role="status">{move || fill(t(lang.get(), Key::PayrollMissing), &[&names])}</p>
        })}
    }
}

/// Строка суммы: подпись и драмы, а «нет значения» — словами, а не нулём.
#[component]
fn Sum(lang: ReadSignal<Lang>, label: Key, value: Option<i64>) -> impl IntoView {
    view! {
        <div>
            <dt>{tr(lang, label)}</dt>
            <dd>{move || value.map_or_else(|| t(lang.get(), Key::AnnualUnknown).to_owned(), |sum| drams(lang.get(), sum))}</dd>
        </div>
    }
}

/// Сумма из поля зарплаты: драмы, больше нуля и не больше предела записи.
fn gross(lang: Lang, text: &str) -> Option<i64> {
    i18n::parse_money(lang, text, Currency::Amd)
        .ok()
        .map(Money::minor)
        .filter(|gross| (1..=SalaryData::MAX_GROSS).contains(gross))
}

/// Отказ команды зарплаты — словами.
const fn salary_key(error: SalaryError) -> Key {
    match error {
        SalaryError::NotPositive | SalaryError::Month => Key::SalaryInvalid,
        SalaryError::NotEmployed => Key::SalaryNotEmployed,
        SalaryError::Removed => Key::EmployeeGone,
    }
}

/// Строка работника в месяце: имя и как он платит соцплатёж, поле зарплаты
/// с «Сохранить» и, когда зарплата внесена, — удержания и «Убрать зарплату
/// месяца». Начатое поле держит новую версию (`Forms::hold_while`).
#[component]
fn SalaryRow(
    ctx: tax::Ctx,
    row: Shown,
    year: u16,
    number: u8,
    problem: RwSignal<Option<Key>>,
) -> impl IntoView {
    let lang = ctx.lang;
    let closings = ctx.sources.closings;
    let Shown {
        id,
        hired: _,
        name,
        social,
        uninsured,
        gross: saved,
        withholding,
        unpaid,
    } = row;
    let filled = saved
        .map(|gross| i18n::amount(lang.get_untracked(), Money::new(gross, Currency::Amd)))
        .unwrap_or_default();
    let text = RwSignal::new(filled.clone());
    let tried = RwSignal::new(false);
    ctx.forms
        .hold_while(move || text.with(|text| *text != filled));
    let busy = RwSignal::new(false);
    let save = move |_| {
        tried.set(true);
        let Some(sum) = text.with_untracked(|text| gross(lang.get_untracked(), text)) else {
            return;
        };
        let Some(store) = ctx.base.get() else {
            return;
        };
        busy.set(true);
        problem.set(None);
        leptos::task::spawn_local(async move {
            let result = set_salary(&store, id, year, number, sum).await;
            busy.try_set(false);
            match result {
                Ok(Ok(changed)) => closings.put_salaries(changed),
                Ok(Err(error)) => {
                    problem.try_set(Some(salary_key(error)));
                }
                Err(error) => {
                    problem.try_set(Some(error_key(error)));
                }
            }
        });
    };
    let remove = move |_| {
        let Some(store) = ctx.base.get() else {
            return;
        };
        problem.set(None);
        leptos::task::spawn_local(async move {
            match remove_salary(&store, id, year, number).await {
                Ok(changed) => closings.put_salaries(changed),
                Err(error) => {
                    problem.try_set(Some(error_key(error)));
                }
            }
        });
    };
    view! {
        <li class="payroll-row">
            <p class="entry-title">{name}</p>
            <p class="hint">{move || match social {
                Some(social) => t(lang.get(), payroll::social_key(social)),
                None => t(lang.get(), Key::SocialUnknown),
            }}</p>
            {uninsured.then(|| view! { <p class="hint">{tr(lang, Key::InsuredUnknown)}</p> })}
            <div class="payroll-field">
                <label>
                    {tr(lang, Key::SalaryGross)}
                    <input type="text" inputmode="decimal" bind:value=text />
                </label>
                <button type="button" class="secondary" disabled=move || busy.get() on:click=save>
                    <span class="label">{tr(lang, Key::ProfileSave)}</span>
                </button>
            </div>
            <p class="hint">{tr(lang, Key::SalaryGrossHint)}</p>
            <FieldError
                lang
                tried
                error=move || text.with(|text| gross(lang.get(), text).is_none().then_some(Key::SalaryInvalid))
            />
            {unpaid.map(|sum| view! {
                <p class="hint">{move || fill(t(lang.get(), Key::PayrollUnpaidPremium), &[&drams(lang.get(), sum)])}</p>
            })}
            {withholding.map(|withholding| view! {
                <Withholdings lang withholding uninsured />
                <button type="button" class="link" on:click=remove>{tr(lang, Key::SalaryRemove)}</button>
            })}
        </li>
    }
}

/// Удержания с зарплаты работника: что не посчитано — словами, а не нулём.
/// На руки — после всех, а без взноса медстраховки — так и названо; взнос не
/// посчитан, хоть ответ о ней есть, или лёг на работодателя целиком — почему.
#[component]
fn Withholdings(
    lang: ReadSignal<Lang>,
    withholding: Withholding,
    uninsured: bool,
) -> impl IntoView {
    let health = withholding.health;
    let employer = health
        .map(|health| health.employer)
        .filter(|employer| *employer > 0);
    let (net, take_home) = match withholding.net() {
        Some(net) => (Key::WithholdingNetAll, Some(net)),
        None => (Key::WithholdingNet, withholding.net_without_health()),
    };
    let why = match health {
        None if uninsured => None,
        None if withholding.withheld_without_health().is_none() => Some(Key::PremiumNeedsSocial),
        None => Some(Key::PremiumNotCounted),
        Some(health) => {
            (health.withheld == 0 && health.employer > 0).then_some(Key::PremiumNotEnough)
        }
    };
    view! {
        <dl class="pairs">
            <Sum lang label=Key::WithholdingIncomeTax value=withholding.income_tax />
            <Sum lang label=Key::AnnualSocial value=withholding.social />
            <Sum lang label=Key::AnnualStamp value=withholding.stamp />
            <Sum lang label=Key::WithholdingHealth value=health.map(|health| health.withheld) />
            <Sum lang label=net value=take_home />
            {employer.map(|employer| view! { <Sum lang label=Key::PremiumEmployer value=Some(employer) /> })}
        </dl>
        {why.map(|key| view! { <p class="hint">{tr(lang, key)}</p> })}
    }
}

/// Работники: список живых — нажатие открывает форму, — «Добавить
/// работника», убранные с «Вернуть» и сообщение о сделанном.
#[component]
fn Staff(
    ctx: tax::Ctx,
    editing: RwSignal<Option<Editing>>,
    notice: RwSignal<Option<Notice>>,
    problem: RwSignal<Option<Key>>,
) -> impl IntoView {
    let lang = ctx.lang;
    let closings = ctx.sources.closings;
    // `None` — ещё читаются или не прочитались: это не «работников нет».
    let listed = Memo::new(move |_| {
        closings.with_payroll(|employees, _, _| {
            let mut live: Vec<Employee> = employees
                .iter()
                .filter(|employee| !employee.is_deleted())
                .cloned()
                .collect();
            // По дню приёма, а в один день — по имени: порядок базы —
            // по случайному идентификатору.
            live.sort_by(|a, b| {
                (a.data().hired, a.data().name.as_str())
                    .cmp(&(b.data().hired, b.data().name.as_str()))
            });
            let removed: Vec<Employee> = employees
                .iter()
                .filter(|employee| employee.is_deleted())
                .cloned()
                .collect();
            (live, removed)
        })
    });
    let restore = move |id: RecordId| {
        let Some(store) = ctx.base.get() else {
            return;
        };
        problem.set(None);
        leptos::task::spawn_local(async move {
            match change(&store, id, Employee::restore).await {
                Ok(Some(employee)) => {
                    closings.put_employee(employee);
                    notice.try_set(Some(Notice::Restored));
                }
                Ok(None) => {}
                Err(error) => {
                    problem.try_set(Some(error_key(error)));
                }
            }
        });
    };
    view! {
        {move || notice.get().map(|shown| match shown {
            Notice::Saved => view! { <p role="status">{tr(lang, Key::EmployeeSaved)}</p> }.into_any(),
            Notice::Restored => view! { <p role="status">{tr(lang, Key::EmployeeRestored)}</p> }.into_any(),
            Notice::Removed(id) => view! {
                <p role="status">
                    {tr(lang, Key::EmployeeRemoved)} " "
                    <button type="button" class="link" on:click=move |_| restore(id)>{tr(lang, Key::ClientRestore)}</button>
                </p>
            }
            .into_any(),
        })}
        {move || match editing.get() {
            Some(Editing::New) => view! { <EmployeeForm ctx employee=None editing notice problem /> }.into_any(),
            Some(Editing::Edit(id)) => {
                let employee = listed.with(|listed| {
                    let (live, _) = listed.as_ref()?;
                    live.iter().find(|employee| employee.id() == id).cloned()
                });
                view! { <EmployeeForm ctx employee editing notice problem /> }.into_any()
            }
            None => {
                // Пока база открывается, списка нет, и «Добавить» — тоже: форма,
                // открытая раньше базы, на «Сохранить» молча не делала
                // ничего (CI Firefox, 2026-12-22). Не прочиталось —
                // почему, говорит экран сверху.
                let Some((live, removed)) = listed.get() else {
                    return ctx
                        .sources
                        .failure()
                        .is_none()
                        .then(|| view! { <p role="status" class="hint">{tr(lang, Key::PartLoading)}</p> })
                        .into_any();
                };
                let empty = live.is_empty();
                view! {
                    {empty.then(|| view! { <p class="hint">{tr(lang, Key::PayrollNone)}</p> })}
                    <ul class="list payroll-staff-list">
                        {live
                            .into_iter()
                            .map(|employee| {
                                let id = employee.id();
                                let data = employee.data().clone();
                                view! {
                                    <li>
                                        <button
                                            type="button"
                                            class="entry"
                                            on:click=move |_| {
                                                notice.set(None);
                                                editing.set(Some(Editing::Edit(id)));
                                            }
                                        >
                                            <span class="entry-main">
                                                <span class="entry-title">{data.name.as_str().to_owned()}</span>
                                                <span class="entry-meta">
                                                    <span>{move || employed(lang.get(), &data)}</span>
                                                </span>
                                            </span>
                                            {icon(Icon::Forward)}
                                        </button>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <button
                        type="button"
                        class="secondary"
                        on:click=move |_| {
                            notice.set(None);
                            editing.set(Some(Editing::New));
                        }
                    >
                        <span class="label">{tr(lang, Key::PayrollAdd)}</span>
                    </button>
                    {(!removed.is_empty()).then(|| view! {
                        <details class="payroll-removed">
                            <summary>{tr(lang, Key::EmployeesRemoved)}</summary>
                            <ul class="list">
                                {removed
                                    .into_iter()
                                    .map(|employee| {
                                        let id = employee.id();
                                        view! {
                                            <li class="setting">
                                                <span class="entry-title">{employee.data().name.as_str().to_owned()}</span>
                                                <button type="button" class="link" on:click=move |_| restore(id)>{tr(lang, Key::ClientRestore)}</button>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </details>
                    })}
                }
                .into_any()
            }
        }}
    }
}

/// Дни работы словами: «с …» или «с … по …».
fn employed(lang: Lang, data: &EmployeeData) -> String {
    let hired = i18n::date(lang, data.hired);
    match data.left {
        Some(left) => fill(
            t(lang, Key::EmployeeWorkedUntil),
            &[&hired, &i18n::date(lang, left)],
        ),
        None => fill(t(lang, Key::EmployeeWorksSince), &[&hired]),
    }
}

/// Отказ команды работника — словами.
const fn employee_key(error: EmployeeError) -> Key {
    match error {
        EmployeeError::NoName => Key::EmployeeNameMissing,
        EmployeeError::Backwards => Key::EmployeeBackwards,
        EmployeeError::SocialOrder => Key::EmployeeSocialOrder,
        EmployeeError::NotMonth => Key::EmployeeDayInvalid,
        EmployeeError::Removed => Key::EmployeeGone,
    }
}

/// Какой ответ о медстраховке выбран в форме (`Insured`; день первого взноса —
/// своим полем).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InsuredAnswer {
    Before,
    Since,
}

/// «Не знаю» — ответ, который снимает выбранное: радиокнопку иначе не снять.
#[component]
fn NoAnswer<T>(
    lang: ReadSignal<Lang>,
    name: &'static str,
    chosen: RwSignal<Option<T>>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    view! {
        <label class="choice">
            <input
                type="radio"
                name=name
                prop:checked=move || chosen.with(Option::is_none)
                on:change=move |_| chosen.set(None)
            />
            {tr(lang, Key::AnswerUnknown)}
        </label>
    }
}

/// Перемены ответа о соцплатеже — строками: каким он был сначала и с каких
/// месяцев поменялся, — и «Убрать последнюю перемену» (`undo`).
#[component]
fn SocialChanges(
    lang: ReadSignal<Lang>,
    first: Option<Social>,
    #[prop(into)] changes: Signal<Vec<SocialChange>>,
    undo: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let words = |lang: Lang, social: Option<Social>| match social {
        Some(social) => t(lang, payroll::social_key(social)),
        None => t(lang, Key::SocialUnknown),
    };
    move || {
        let changes = changes.get();
        (!changes.is_empty()).then(|| {
            view! {
                <p class="hint">{move || fill(t(lang.get(), Key::SocialFirst), &[words(lang.get(), first)])}</p>
                {changes
                    .into_iter()
                    .map(|SocialChange { from, social }| view! {
                        <p class="hint">{move || {
                            let lang = lang.get();
                            fill(t(lang, Key::SocialSince), &[&i18n::date(lang, from), words(lang, Some(social))])
                        }}</p>
                    })
                    .collect_view()}
                <button type="button" class="link" on:click=move |_| undo()>{tr(lang, Key::SocialUndo)}</button>
            }
        })
    }
}

/// Форма работника: имя, дни приёма и увольнения, как он платит соцплатёж
/// и с каких пор застрахован. У дня приёма — заявка о регистрации работника до
/// начала работы. Другой ответ о соцплатеже, чем записанный, спрашивает день,
/// с которого он другой: пусто — прежний был ошибкой. Первый взнос
/// медстраховки форма подсказывает по дню приёма (`payroll::first_premium`).
/// Новый — `employee` = `None`; у записанного — ещё «Убрать работника».
#[component]
fn EmployeeForm(
    ctx: tax::Ctx,
    employee: Option<Employee>,
    editing: RwSignal<Option<Editing>>,
    notice: RwSignal<Option<Notice>>,
    problem: RwSignal<Option<Key>>,
) -> impl IntoView {
    ctx.forms.hold();
    let lang = ctx.lang;
    let closings = ctx.sources.closings;
    let id = employee.as_ref().map(Employee::id);
    let data = employee.as_ref().map(|employee| employee.data().clone());
    let name = RwSignal::new(
        data.as_ref()
            .map(|data| data.name.as_str().to_owned())
            .unwrap_or_default(),
    );
    let hired = RwSignal::new(
        data.as_ref()
            .map(|data| data.hired.iso())
            .unwrap_or_default(),
    );
    let left = RwSignal::new(
        data.as_ref()
            .and_then(|data| data.left)
            .map(Date::iso)
            .unwrap_or_default(),
    );
    let first = data.as_ref().and_then(|data| data.social);
    let changes = RwSignal::new(
        data.as_ref()
            .map(|data| data.social_later.clone())
            .unwrap_or_default(),
    );
    // Ответ, который действует сейчас, — без ещё не записанной правки.
    let current =
        move || changes.with(|changes| changes.last().map_or(first, |change| Some(change.social)));
    let social = RwSignal::new(data.as_ref().and_then(EmployeeData::social_now));
    let social_from = RwSignal::new(String::new());
    let changed =
        move || current().is_some() && social.get().is_some() && social.get() != current();
    let undo =
        move || {
            changes.update(|changes| {
                changes.pop();
            });
            social.set(changes.with_untracked(|changes| {
                changes.last().map_or(first, |change| Some(change.social))
            }));
            social_from.set(String::new());
        };
    let saved = data.as_ref().and_then(|data| data.insured);
    let insured = RwSignal::new(saved.map(|insured| match insured {
        Insured::Before => InsuredAnswer::Before,
        Insured::Since(_) => InsuredAnswer::Since,
    }));
    let state_from = RwSignal::new(
        data.as_ref()
            .and_then(|data| data.state_pays_from)
            .map(Date::iso)
            .unwrap_or_default(),
    );
    let insured_since = RwSignal::new(match saved {
        Some(Insured::Since(day)) => day.iso(),
        Some(Insured::Before) | None => String::new(),
    });
    let since = move || insured.get() == Some(InsuredAnswer::Since);
    // Пустой день первого взноса — подсказкой по дню приёма.
    Effect::new(move |_| {
        if since()
            && insured_since.with_untracked(String::is_empty)
            && let Some(day) = hired
                .with(|text| Date::from_iso(text.trim()))
                .and_then(payroll::first_premium)
        {
            insured_since.set(day.iso());
        }
    });
    let tried = RwSignal::new(false);
    let busy = RwSignal::new(false);
    // Ответы о соцплатеже с новым — или почему его не принять.
    let answered = move |mut data: EmployeeData| -> Result<EmployeeData, Key> {
        // «Не знаю» — только без перемен: ответ снимается у всех месяцев.
        let Some(answer) = social.get() else {
            if data.social_later.is_empty() {
                data.social = None;
            }
            return Ok(data);
        };
        let from = social_from.with(|text| {
            let text = text.trim();
            if text.is_empty() || !changed() {
                Ok(None)
            } else {
                Date::from_iso(text)
                    .map(Some)
                    .ok_or(Key::EmployeeDayInvalid)
            }
        })?;
        data.answer_social(answer, from).map_err(employee_key)?;
        Ok(data)
    };
    let read = move || -> Option<EmployeeData> {
        let name = name.with(|text| Line::new(text.trim()).ok())?;
        let hired = hired.with(|text| Date::from_iso(text.trim()))?;
        let left = left.with(|text| {
            let text = text.trim();
            if text.is_empty() {
                Some(None)
            } else {
                Date::from_iso(text).map(Some)
            }
        })?;
        let insured = match insured.get() {
            None => None,
            Some(InsuredAnswer::Before) => Some(Insured::Before),
            Some(InsuredAnswer::Since) => {
                let day = insured_since.with(|text| Date::from_iso(text.trim()))?;
                Some(Insured::Since(staff::month_of(day)))
            }
        };
        let state_pays_from = state_from.with(|text| {
            let text = text.trim();
            if text.is_empty() {
                Some(None)
            } else {
                Date::from_iso(text).map(|day| Some(staff::month_of(day)))
            }
        })?;
        let data = EmployeeData {
            name,
            hired,
            left,
            social: first,
            social_later: changes.get(),
            insured,
            state_pays_from,
        };
        let data = answered(data).ok()?;
        data.check().ok().map(|()| data)
    };
    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        tried.set(true);
        let Some(data) = read() else {
            return;
        };
        let Some(store) = ctx.base.get() else {
            return;
        };
        busy.set(true);
        problem.set(None);
        leptos::task::spawn_local(async move {
            let result = save_employee(&store, id, data).await;
            busy.try_set(false);
            match result {
                Ok(Ok(saved)) => {
                    if let Some(saved) = saved {
                        closings.put_employee(saved);
                    }
                    notice.try_set(Some(Notice::Saved));
                    editing.try_set(None);
                }
                Ok(Err(error)) => {
                    problem.try_set(Some(employee_key(error)));
                }
                Err(error) => {
                    problem.try_set(Some(error_key(error)));
                }
            }
        });
    };
    let remove = move |_| {
        let (Some(id), Some(store)) = (id, ctx.base.get()) else {
            return;
        };
        problem.set(None);
        leptos::task::spawn_local(async move {
            match change(&store, id, Employee::remove).await {
                Ok(Some(employee)) => {
                    closings.put_employee(employee);
                    notice.try_set(Some(Notice::Removed(id)));
                    editing.try_set(None);
                }
                Ok(None) => {
                    editing.try_set(None);
                }
                Err(error) => {
                    problem.try_set(Some(error_key(error)));
                }
            }
        });
    };
    // День перемены ответа: не читается или не позже прежней. Прочие поля
    // здесь — любые годные: спрашивается только ответ.
    let social_problem = move || {
        let blank = EmployeeData {
            name: Line::default(),
            hired: Date::new(Date::MIN_YEAR, 1, 1)?,
            left: None,
            social: first,
            social_later: changes.get(),
            insured: None,
            state_pays_from: None,
        };
        answered(blank).err()
    };
    let left_problem = move || {
        let hired = hired.with(|text| Date::from_iso(text.trim()));
        left.with(|text| {
            let text = text.trim();
            if text.is_empty() {
                return None;
            }
            match (Date::from_iso(text), hired) {
                (None, _) => Some(Key::EmployeeDayInvalid),
                (Some(left), Some(hired)) if left < hired => Some(Key::EmployeeBackwards),
                (Some(_), _) => None,
            }
        })
    };
    view! {
        <form class="payroll-form" on:submit=save>
            <TextField lang label=Key::EmployeeName value=name tried autocomplete="off" check=name_problem />
            <label>
                {tr(lang, Key::EmployeeHired)}
                <input type="date" bind:value=hired />
            </label>
            <p class="hint">{tr(lang, Key::EmployeeHiredHint)}</p>
            <FieldError
                lang
                tried
                error=move || hired.with(|text| Date::from_iso(text.trim()).is_none().then_some(Key::EmployeeDayInvalid))
            />
            <label>
                {tr(lang, Key::EmployeeLeft)}
                <input type="date" bind:value=left />
            </label>
            <p class="hint">{tr(lang, Key::EmployeeLeftHint)}</p>
            <FieldError lang tried error=left_problem />
            <fieldset class="group">
                <legend>{tr(lang, Key::SocialLegend)}</legend>
                <Choice lang name="social" label=Key::SocialGraded value=Social::Graded chosen=social />
                <Choice lang name="social" label=Key::SocialFlat value=Social::Flat chosen=social />
                <Choice lang name="social" label=Key::SocialExempt value=Social::Exempt chosen=social />
                <Choice lang name="social" label=Key::SocialForeigner value=Social::Foreigner chosen=social />
                // С переменами ответа «не знаю» сняло бы и их: сначала
                // убирают перемену. Поэтому нет и слов, что его выбирают.
                <Show when=move || changes.with(Vec::is_empty)>
                    <NoAnswer lang name="social" chosen=social />
                </Show>
                <Show when=changed>
                    <label>
                        {tr(lang, Key::SocialFrom)}
                        <input type="date" bind:value=social_from />
                    </label>
                    <p class="hint">{tr(lang, Key::SocialFromHint)}</p>
                </Show>
                <FieldError lang tried error=social_problem />
                <SocialChanges lang first changes undo />
                <Show when=move || changes.with(Vec::is_empty)>
                    <p class="hint">{tr(lang, Key::SocialHint)}</p>
                </Show>
            </fieldset>
            <fieldset class="group">
                <legend>{tr(lang, Key::InsuredLegend)}</legend>
                <Choice lang name="insured" label=Key::InsuredBefore value=InsuredAnswer::Before chosen=insured />
                <Choice lang name="insured" label=Key::InsuredSince value=InsuredAnswer::Since chosen=insured />
                <NoAnswer lang name="insured" chosen=insured />
                <Show when=since>
                    <label>
                        {tr(lang, Key::InsuredSinceDay)}
                        <input type="date" bind:value=insured_since />
                    </label>
                    <p class="hint">{tr(lang, Key::InsuredSinceHint)}</p>
                </Show>
                <FieldError
                    lang
                    tried
                    error=move || (since() && insured_since.with(|text| Date::from_iso(text.trim()).is_none())).then_some(Key::EmployeeDayInvalid)
                />
                <p class="hint">{tr(lang, Key::InsuredHint)}</p>
                <label>
                    {tr(lang, Key::StatePaysFrom)}
                    <input type="date" bind:value=state_from />
                </label>
                <p class="hint">{tr(lang, Key::StatePaysFromHint)}</p>
                <FieldError
                    lang
                    tried
                    error=move || state_from.with(|text| !text.trim().is_empty() && Date::from_iso(text.trim()).is_none()).then_some(Key::EmployeeDayInvalid)
                />
            </fieldset>
            <div class="actions">
                <button type="submit" disabled=move || busy.get()>
                    <span class="label">{tr(lang, Key::ProfileSave)}</span>
                </button>
                <button type="button" class="secondary" on:click=move |_| editing.set(None)>
                    <span class="label">{tr(lang, Key::Cancel)}</span>
                </button>
            </div>
            {id.map(|_| view! {
                <button type="button" class="link" on:click=remove>{tr(lang, Key::EmployeeRemove)}</button>
            })}
        </form>
    }
}

/// Ошибка имени работника — словами: пустое или длиннее строки.
fn name_problem(text: &str) -> Option<Key> {
    if text.trim().is_empty() {
        Some(Key::EmployeeNameMissing)
    } else {
        super::form::line_problem(text)
    }
}

/// Выгрузка года показанного месяца для бухгалтера — XLSX листом зарплаты
/// (`format::export::payroll_sheet`), собранным в самом нажатии на ссылку,
/// как выгрузка книги и личный календарь (`ui/deadlines.rs`).
#[component]
fn Export(ctx: tax::Ctx, month: RwSignal<(u16, u8)>) -> impl IntoView {
    let lang = ctx.lang;
    let closings = ctx.sources.closings;
    let file = StoredValue::new_local(None::<Download>);
    let failed = RwSignal::new(false);
    let link = NodeRef::<A>::new();
    let name = move || export::file_name(&month.get().0.to_string(), Some("payroll"), "xlsx");
    let click = move |event: MouseEvent| {
        let lang = lang.get_untracked();
        let (year, _) = month.get_untracked();
        let made = closings
            .with_payroll(|employees, salaries, _| {
                export::xlsx(&[export::payroll_sheet(
                    lang, employees, salaries, year, ctx.today,
                )])
            })
            .and_then(|bytes| {
                let name = export::file_name(&year.to_string(), Some("payroll"), "xlsx");
                Download::bytes(&bytes, &name, XLSX)
            });
        match (made, link.get_untracked()) {
            (Some(download), Some(link)) if link.set_attribute("href", download.url()).is_ok() => {
                failed.set(false);
                file.set_value(Some(download));
            }
            _ => {
                event.prevent_default();
                failed.set(true);
            }
        }
    };
    view! {
        <section class="export">
            <h2>{tr(lang, Key::ExportTitle)}</h2>
            <p class="hint">{tr(lang, Key::PayrollExportAbout)}</p>
            <a class="button secondary" node_ref=link href=Screen::Payroll.href() download=name on:click=click>
                {icon(Icon::Download)}
                <span class="label">{move || fill(t(lang.get(), Key::PayrollExport), &[&month.get().0.to_string()])}</span>
            </a>
            {move || failed.get().then(|| view! { <p role="alert">{tr(lang, Key::ExportFailed)}</p> })}
        </section>
    }
}

/// Команда над записанным работником — убрать или вернуть.
type Command = fn(&Employee, Timestamp) -> Option<Employee>;

/// Записать работника: нового (`id` = `None`) или правку записанного —
/// прочитанного в той же транзакции. `Ok(Ok(None))` — писать нечего: те же
/// данные или работника нет.
async fn save_employee(
    store: &Store,
    id: Option<RecordId>,
    data: EmployeeData,
) -> Result<Result<Option<Employee>, EmployeeError>, StoreError> {
    let tx = store.write()?;
    let now = clock::now();
    let mut writes = Writes::default();
    let saved = match id {
        None => match Employee::create(data, now) {
            Ok(employee) => {
                writes.insert(&employee);
                employee
            }
            Err(error) => return Ok(Err(error)),
        },
        Some(id) => {
            let Some(before) = tx.get::<Employee>(id).await? else {
                return Ok(Ok(None));
            };
            match before.edit(data, now) {
                Ok(Some(after)) => {
                    writes.update(&before, &after);
                    after
                }
                Ok(None) => return Ok(Ok(None)),
                Err(error) => return Ok(Err(error)),
            }
        }
    };
    tx.commit(writes).await?;
    Ok(Ok(Some(saved)))
}

/// Убрать или вернуть работника — прочитанного в той же транзакции. `None` —
/// его уже убрали или вернули в другой вкладке.
async fn change(
    store: &Store,
    id: RecordId,
    command: Command,
) -> Result<Option<Employee>, StoreError> {
    let tx = store.write()?;
    let Some(before) = tx.get::<Employee>(id).await? else {
        return Ok(None);
    };
    let Some(after) = command(&before, clock::now()) else {
        return Ok(None);
    };
    let mut writes = Writes::default();
    writes.update(&before, &after);
    tx.commit(writes).await?;
    Ok(Some(after))
}

/// Записать зарплату работника `employee` за месяц — правкой живой записи
/// месяца или новой; работник и зарплаты — из той же транзакции. Отдаёт
/// записанное; пусто — та же сумма.
async fn set_salary(
    store: &Store,
    employee: RecordId,
    year: u16,
    month: u8,
    gross: i64,
) -> Result<Result<Vec<Salary>, SalaryError>, StoreError> {
    let tx = store.write()?;
    let Some(person) = tx.get::<Employee>(employee).await? else {
        return Ok(Err(SalaryError::Removed));
    };
    let all = tx.list::<Salary>().await?.records;
    let existing = Salary::current(&all, employee, year, month);
    let salary = match Salary::set(existing, &person, year, month, gross, clock::now()) {
        Ok(Some(salary)) => salary,
        Ok(None) => return Ok(Ok(Vec::new())),
        Err(error) => return Ok(Err(error)),
    };
    let mut writes = Writes::default();
    match all.iter().find(|known| known.id() == salary.id()) {
        Some(before) => writes.update(before, &salary),
        None => writes.insert(&salary),
    }
    tx.commit(writes).await?;
    Ok(Ok(vec![salary]))
}

/// Убрать зарплату месяца — меткой всех живых записей работника за месяц:
/// после слияния копий двух устройств их бывает две, и «убрать» иначе
/// пришлось бы нажимать дважды (ревью этапа 4 задачи 148, как «Вернуть»
/// у отметки уплаты). Отдаёт убранные.
async fn remove_salary(
    store: &Store,
    employee: RecordId,
    year: u16,
    month: u8,
) -> Result<Vec<Salary>, StoreError> {
    let tx = store.write()?;
    let all = tx.list::<Salary>().await?.records;
    let now = clock::now();
    let removed: Vec<(&Salary, Salary)> = all
        .iter()
        .filter(|salary| {
            let data = salary.data();
            data.employee == employee && data.year == year && data.month == month
        })
        .filter_map(|salary| salary.remove(now).map(|after| (salary, after)))
        .collect();
    if removed.is_empty() {
        return Ok(Vec::new());
    }
    let mut writes = Writes::default();
    for (before, after) in &removed {
        writes.update(*before, after);
    }
    tx.commit(writes).await?;
    Ok(removed.into_iter().map(|(_, after)| after).collect())
}
