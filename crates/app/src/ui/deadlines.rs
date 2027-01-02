//! Сроки (задача 21): экран внутри раздела налога, напоминание на главном
//! экране и строка на экране налога.
//!
//! Считает ядро (`kvartik_core::tax::deadlines`) — по книге, профилю,
//! закрытым кварталам и файлу правил; здесь — показ. Своих данных нет:
//! сроки — производное правил и книги.
//!
//! Экран, напоминание и строка — из части книги, как налог квартала
//! (`ui/tax.rs`): сроки читают книгу и файл правил, а их место — там
//! (CLAUDE.md, Правило 1). В главном wasm — только оболочка экрана.
//!
//! Уведомлений с закрытой программой нет: у неё нет сервера, и в фоне она
//! ничего не делает (Правило 1, «Покой»; Архитектура). Напоминание —
//! карточкой при открытии, и экран говорит это словами. Напомнить
//! с закрытой программой может календарь телефона и почты — сроки ему
//! отдаёт экран сроков файлом и подпиской (задача 22, [`Calendar`]).

use kvartik_core::i18n::{self, Key, Lang, fill, plural, t};
use kvartik_core::model::date::{Date, Quarter};
use kvartik_core::model::money::{Currency, Money};
use kvartik_core::model::profile::ProfileData;
use kvartik_core::tax::calendar;
use kvartik_core::tax::deadlines::{
    self, AHEAD_DAYS, Applying, Deadline, Kind, Reminder, When, what,
};
use kvartik_core::tax::paid::{self, Payment};
use kvartik_core::tax::payroll::{self, Due};
use kvartik_core::tax::turnover::Books;
use leptos::ev::MouseEvent;
use leptos::html::A;
use leptos::prelude::*;

use crate::platform::{self, file::Download};
use crate::store::StoreError;

use super::backup::BackupChip;
use super::form::FieldError;
use super::icon::{Icon, icon};
use super::ledger::tax_part;
use super::payroll::PAYROLL_OPEN;
use super::profile::Filing;
use super::route::{Router, Screen};
use super::split::screen;
use super::storage::error_key;
use super::tax::{self, Part};
use super::tr;

/// Экран сроков на языке окна: «назад» к налогу и заголовок — сразу,
/// остальное — частью wasm с первого показа (`split::screen`).
#[component]
pub fn DeadlinesScreen(ctx: tax::Ctx, router: Router) -> impl IntoView {
    let tax::Ctx { lang, backups, .. } = ctx;
    view! {
        <a class="back" href=Screen::Tax.href()>
            {icon(Icon::Back)}
            <span>{tr(lang, Key::TaxTitle)}</span>
        </a>
        <h1 tabindex="-1">{tr(lang, Key::DeadlinesTitle)}</h1>
        <BackupChip lang backups nudge=true />
        {screen(lang, router, Screen::Deadlines, move || tax_part(ctx, Part::Deadlines))}
    }
}

/// Насколько близок срок — словами. У квартала, закрытого до отметок уплаты,
/// после срока — не «срок прошёл», а «отметьте день уплаты» (`When::Unmarked`,
/// решение человека 2026-12-04).
pub(super) fn when(lang: Lang, when: When, day: Date) -> String {
    match when {
        When::Overdue => fill(t(lang, Key::RemindOverdue), &[&i18n::date(lang, day)]),
        When::Unmarked => t(lang, Key::RemindUnmarked).to_owned(),
        When::Today => t(lang, Key::RemindToday).to_owned(),
        When::Tomorrow => t(lang, Key::RemindTomorrow).to_owned(),
        When::In(days) => {
            let n = u64::from(days.unsigned_abs());
            let count = fill(
                plural(lang, n, Key::DaysOne, Key::DaysFew, Key::DaysMany),
                &[&i18n::integer(lang, i64::from(days))],
            );
            fill(t(lang, Key::RemindIn), &[&count, &i18n::date(lang, day)])
        }
    }
}

/// Где дело срока в программе: квартал — экран налога, годовые платежи
/// и медстраховка — их экран, месячный расчёт агента — экран зарплаты
/// (задача 148, этап 5б), заявление, отчёт, годовой расчёт и декларация —
/// экран сроков: их подают в системе ՊԵԿ, а не здесь.
pub(super) const fn place(kind: Kind) -> Screen {
    match kind {
        Kind::Turnover(_) => Screen::Tax,
        Kind::Annual(_) | Kind::MicroAnnual(_) | Kind::HealthYear(_) | Kind::HealthMonth { .. } => {
            Screen::Annual
        }
        Kind::Payroll { .. } => Screen::Payroll,
        Kind::Application(_)
        | Kind::MicroApplication(_)
        | Kind::MicroReport(_)
        | Kind::ProfitReturn { .. }
        | Kind::Declaration(_) => Screen::Deadlines,
    }
}

/// Срок на экране сроков: сам срок, насколько он близок и к какому дню
/// и сколько перечислить за месяц у месячного расчёта (`payroll::Due`,
/// задача 148, этап 5б): со взносами медстраховки, когда они посчитаны у всех.
type Ahead = (Deadline, Option<(When, Date)>, Option<Due>);

/// Удержанное за месяц срока `kind`, если это месячный расчёт агента за
/// месяц, кончившийся до `today`: зарплату вносят после конца месяца, и у ещё
/// идущего «посчитано не всё» было бы шумом (глазной прогон 0.0.264).
fn withheld(books: Books<'_>, kind: Kind, today: Date) -> Option<Due> {
    let Kind::Payroll { year, month } = kind else {
        return None;
    };
    if Date::new(year, month, 1).is_none_or(|first| first.last_of_month() >= today) {
        return None;
    }
    let due = payroll::Month::of(books.employees, books.salaries, year, month).due();
    Some(Due {
        // Нечитаемые записи работников — сумма неполна (ревью налога 0.0.264).
        complete: due.complete && books.payroll_unreadable == 0,
        ..due
    })
}

/// Заявление года микропредпринимательства, которое человек отмечает
/// «Подано» на экране сроков (задача 139): о микропредпринимательстве на год
/// и о налоге с оборота после ухода с него — `Application` года, отмеченного
/// микропредпринимательством: другого заявления о налоге с оборота у такого
/// года не бывает (`deadlines::between`), — и заявление первого года без связи
/// у ՍՊԸ (KV-148). Заявление нового ИП отмечает своя карточка на главном,
/// а заявления следующих лет не отмечаются вовсе.
fn filing(data: Option<&ProfileData>, kind: Kind) -> Option<Filing> {
    match kind {
        Kind::MicroApplication(year) => Some(Filing::Micro(year)),
        Kind::Application(year) if data.is_some_and(|data| data.micro_in(year)) => {
            Some(Filing::AfterMicro(year))
        }
        Kind::Application(year) if data.is_some_and(|data| data.freed_in(year)) => {
            Some(Filing::AfterRelated(year))
        }
        Kind::Application(_)
        | Kind::Turnover(_)
        | Kind::MicroReport(_)
        | Kind::ProfitReturn { .. }
        | Kind::Annual(_)
        | Kind::MicroAnnual(_)
        | Kind::HealthYear(_)
        | Kind::HealthMonth { .. }
        | Kind::Payroll { .. }
        | Kind::Declaration(_) => None,
    }
}

/// Напоминания на главном экране (задача 21): незакрытый квартал, срок
/// которого прошёл, и сроки ближайших дней — словами, когда и что. Нет
/// таких — карточки нет. Каждая строка ведёт туда, где дело делается. Срока
/// квартала, который к уплате на карточке налога под ней, здесь нет: о нём
/// говорит она (`tax::Home`, задача 141). Закрытый квартал без отметки
/// уплаты — тоже здесь, со словами «отметьте уплату» (задача 140), а
/// закрытый до отметок уплаты, после срока, — спокойно: «отметьте день
/// уплаты» и почему его нет, без «срок прошёл» и без слов о переносе — день
/// давно прошёл (`When::Unmarked`, решение человека 2026-12-04). Заявление
/// года микропредпринимательства — со словами, что поданное отмечают на экране
/// сроков ([`filing`], задача 139). У взноса медстраховки — ещё и что платить
/// надо хотя бы за рабочий день до срока, а когда его уже не осталось, —
/// «заплатите сегодня» (`deadlines::premium_remind`, решения человека
/// 2026-12-29).
#[component]
pub fn DeadlineReminder(ctx: tax::Ctx, home: tax::Home) -> impl IntoView {
    let lang = ctx.lang;
    let profiles = ctx.sources.profiles;
    let found = Memo::new(move |_| home.reminders().filter(|reminders| !reminders.is_empty()));
    move || {
        found.get().map(|reminders| {
            let rows = reminders
                .into_iter()
                .map(|Reminder { deadline, when: soon, day }| {
                    let overdue = soon == When::Overdue;
                    let calm = soon == When::Unmarked;
                    let by_law = deadline.by_law;
                    // Квартал: закрыт без отметки уплаты — отметить её
                    // (задача 140), а закрытый до отметок — сказать, почему её
                    // нет; не закрыт, а срок прошёл, — закрыть.
                    let todo = match deadline.kind {
                        Kind::Turnover(_) if calm => Some(Key::TaxPayReminderEarlier),
                        Kind::Turnover(_) if deadline.done && !deadline.paid => Some(Key::TaxPayReminder),
                        Kind::Turnover(_) if overdue && !deadline.done => Some(Key::TaxCloseReminder),
                        kind if profiles.with(|data| filing(data, kind)).is_some() => {
                            Some(Key::DeadlineMarkFiled)
                        }
                        _ => None,
                    };
                    view! {
                        <li>
                            <a href=place(deadline.kind).href()>
                                <span class="reminder">{move || when(lang.get(), soon, day)}</span>
                                <span>{move || what(lang.get(), deadline.kind)}</span>
                                {move || {
                                    (!calm).then(|| {
                                        deadlines::notes(lang.get(), deadline.kind, by_law, ctx.today)
                                            .into_iter()
                                            .map(|note| view! { <span class="reminder-note">{note}</span> })
                                            .collect_view()
                                    })
                                }}
                                {move || {
                                    ctx.today
                                        .and_then(|today| deadlines::premium_remind(lang.get(), deadline.kind, day, today))
                                        .map(|note| view! { <span class="reminder-note">{note}</span> })
                                }}
                                {todo.map(|key| view! { <span>{tr(lang, key)}</span> })}
                            </a>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <div class="notice due deadline-reminder" role="status">
                    {icon(Icon::Calendar)}
                    <ul>{rows}</ul>
                    <a class="button" href=Screen::Deadlines.href()><span class="label">{tr(lang, Key::DeadlinesAll)}</span></a>
                </div>
            }
        })
    }
}

/// Заявление нового ИП о налоге с оборота (`deadlines::applying`, полный
/// прогон 2026-11-10, п. 7) — своей карточкой на главном экране, с дня
/// регистрации до конца года срока: до срока — до какого дня и где подать,
/// после — чем грозит пропуск и совет идти к бухгалтеру. «Подано» с днём
/// подачи — день в профиле (`Person::turnover_applied`): карточка уходит,
/// а слова о сделанном остаются с «Вернуть». Пока открыта форма профиля,
/// карточки нет: форма сохранила бы поверх отметки свой прежний день.
#[component]
pub fn ApplicationCard(ctx: tax::Ctx) -> impl IntoView {
    let lang = ctx.lang;
    let profiles = ctx.sources.profiles;
    ctx.sources.watch(ctx.base);
    let found = Memo::new(move |_| {
        let today = ctx.today?;
        ctx.sources
            .with_books(|books| deadlines::applying(books, today))
            .flatten()
    });
    let today = ctx.today;
    let day = RwSignal::new(today.map(Date::iso).unwrap_or_default());
    let filled = day.get_untracked();
    ctx.forms
        .hold_while(move || day.with(|text| *text != filled));
    let chosen = move || {
        Date::from_iso(day.get().trim()).filter(|day| today.is_none_or(|today| *day <= today))
    };
    let tried = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failure = RwSignal::new(None::<StoreError>);
    // Сделанное — над карточкой: день отметки или снятая отметка.
    let done = RwSignal::new(None::<Option<Date>>);
    let set = move |value: Option<Date>| {
        if busy.get_untracked() {
            return;
        }
        let Some(store) = ctx.base.get() else {
            failure.set(Some(StoreError::Failed));
            return;
        };
        busy.set(true);
        failure.set(None);
        leptos::task::spawn_local(async move {
            let outcome = profiles.mark_applied(&store, Filing::NewIe, value).await;
            busy.set(false);
            match outcome {
                Ok(()) => {
                    ctx.backups.data_saved();
                    done.set(Some(value));
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    let mark = move |_| {
        tried.set(true);
        if let Some(day) = chosen() {
            set(Some(day));
        }
    };
    let field_problem = move || {
        day.with(|text| Date::from_iso(text.trim()))
            .map_or(Some(Key::DocDateMissing), |_| {
                chosen().is_none().then_some(Key::TurnoverAppliedInvalid)
            })
    };
    view! {
        {move || done.get().map(|value| view! {
            <div class="notice" role="status">
                <p>{move || {
                    let lang = lang.get();
                    match value {
                        Some(day) => fill(t(lang, Key::ApplyMarked), &[&i18n::date(lang, day)]),
                        None => t(lang, Key::ApplyUnmarked).to_owned(),
                    }
                }}</p>
                {value.is_some().then(|| view! {
                    <button type="button" class="secondary" disabled=move || busy.get() on:click=move |_| set(None)>
                        <span class="label">{tr(lang, Key::DocUnannul)}</span>
                    </button>
                })}
            </div>
        })}
        {move || {
            let shown = found.get().filter(|_| !profiles.form_open())?;
            // У ՍՊԸ — новая организация и день госрегистрации (задача 148,
            // этап 5а).
            let company = profiles.company();
            let (key, deadline) = match shown {
                Applying::Due(deadline) if company => (Key::ApplyDueLlc, deadline),
                Applying::Due(deadline) => (Key::ApplyDue, deadline),
                Applying::Missed(deadline) if company => (Key::ApplyMissedLlc, deadline),
                Applying::Missed(deadline) => (Key::ApplyMissed, deadline),
            };
            Some(view! {
                <div class="notice due application-card" role="status">
                    {icon(Icon::Calendar)}
                    <p class="reminder">{move || fill(t(lang.get(), key), &[&i18n::date(lang.get(), deadline.day)])}</p>
                    {move || deadlines::moved(lang.get(), deadline.kind, deadline.by_law).map(|note| view! { <p>{note}</p> })}
                    <label>
                        {tr(lang, Key::ApplyDay)}
                        <input type="date" max=today.map(Date::iso) bind:value=day />
                    </label>
                    <FieldError lang tried error=field_problem />
                    <button type="button" disabled=move || busy.get() on:click=mark>
                        <span class="label">{tr(lang, Key::ApplyMark)}</span>
                    </button>
                    {move || failure.get().map(|error| view! { <p role="alert">{tr(lang, error_key(error))}</p> })}
                </div>
            })
        }}
    }
}

/// Строка на экране налога — к экрану сроков: ближайший срок.
#[component]
pub fn DeadlinesEntry(ctx: tax::Ctx) -> impl IntoView {
    let lang = ctx.lang;
    let next = Memo::new(move |_| {
        let today = ctx.today?;
        let until = today.add_days(AHEAD_DAYS)?;
        ctx.sources
            .with_books(|books| {
                deadlines::between(books, today, until)
                    .into_iter()
                    .find(|deadline| !deadline.finished())
            })
            .flatten()
    });
    view! {
        <ul class="list deadlines-entry">
            <li>
                <a class="entry" href=Screen::Deadlines.href()>
                    <span class="entry-main">
                        <span class="entry-title">{tr(lang, Key::DeadlinesTitle)}</span>
                        {move || next.get().map(|deadline| view! {
                            <span class="entry-meta">
                                <span>{move || fill(t(lang.get(), Key::DeadlinesNext), &[&i18n::date(lang.get(), deadline.day)])}</span>
                                <span>{move || what(lang.get(), deadline.kind)}</span>
                            </span>
                        })}
                    </span>
                    <span class="entry-side">{icon(Icon::Forward)}</span>
                </a>
            </li>
        </ul>
    }
}

/// Строка списка сроков: день, насколько он близок или что уже сделано, что
/// сделать, — и откуда день, если его перенесли с нерабочего. Квартал,
/// закрытый без отметки уплаты, — «расчёт подан, уплата не отмечена»
/// и близость срока: он ещё не сделан (задача 140), а с отметкой, после
/// которой квартал закрыт снова с налогом больше (`short`, задача 149), —
/// «закрыт снова: налог больше, чем при отметке». Близость —
/// строкой под днём, а не справа: на телефоне колонка справа сжала бы
/// слова срока в узкий столбец (глазной прогон задачи 21).
#[component]
fn Row(
    lang: ReadSignal<Lang>,
    deadline: Deadline,
    soon: Option<(When, Date)>,
    today: Option<Date>,
    short: bool,
    #[prop(default = None)] withheld: Option<Due>,
) -> impl IntoView {
    let soon = soon.filter(|_| !deadline.finished());
    view! {
        <li class="deadline">
            <a class="entry" href=place(deadline.kind).href()>
                <span class="entry-main">
                    <span class="entry-title">{move || i18n::date(lang.get(), deadline.day)}</span>
                    {soon.map(|(soon, day)| view! {
                        <span class="deadline-soon">{move || when(lang.get(), soon, day)}</span>
                    })}
                    {deadline.done.then(|| {
                        let done = match deadline.kind {
                            Kind::Application(_) | Kind::MicroApplication(_) => Key::DeadlineApplied,
                            Kind::Turnover(_) if !deadline.paid && short => Key::DeadlineFiledShort,
                            Kind::Turnover(_) if !deadline.paid => Key::DeadlineFiledUnpaid,
                            Kind::Turnover(_)
                            | Kind::MicroReport(_)
                            | Kind::ProfitReturn { .. }
                            | Kind::MicroAnnual(_)
                            | Kind::Annual(_)
                            | Kind::HealthYear(_)
                            | Kind::HealthMonth { .. }
                            | Kind::Payroll { .. }
                            | Kind::Declaration(_) => Key::DeadlineDone,
                        };
                        view! { <span class="deadline-done">{tr(lang, done)}</span> }
                    })}
                    <span class="entry-meta">
                        <span>{move || what(lang.get(), deadline.kind)}</span>
                        {move || {
                            deadlines::notes(lang.get(), deadline.kind, deadline.by_law, today)
                                .into_iter()
                                .map(|note| view! { <span>{note}</span> })
                                .collect_view()
                        }}
                        // Месячный расчёт: сколько перечислить с зарплаты месяца
                        // — со взносами медстраховки или без них, и так
                        // и сказано (задача 148).
                        {withheld.map(|Due { counted, with_health, complete }| view! {
                            {counted.map(|sum| {
                                let key = if with_health {
                                    Key::DeadlinePayrollDue
                                } else {
                                    Key::DeadlinePayrollWithheld
                                };
                                view! {
                                    <span>{move || fill(t(lang.get(), key), &[&i18n::money(lang.get(), Money::new(sum, Currency::Amd))])}</span>
                                }
                            })}
                            {(!complete).then(|| view! { <span>{tr(lang, Key::DeadlinePayrollPartial)}</span> })}
                        })}
                    </span>
                </span>
                {icon(Icon::Forward)}
            </a>
        </li>
    }
}

/// Строка срока заявления года микропредпринимательства ([`filing`], задача
/// 139): день, близость и что сделать, как у [`Row`], но не ссылкой — она
/// вела бы на этот же экран, — а под ней «Подано» с днём подачи: отметка —
/// день в профиле (`Profiles::mark_applied`), и напоминаний о сделанном нет.
/// Отмеченное — днём и «Вернуть». День — по умолчанию сегодня и не позже него,
/// как у заявления нового ИП. Форма профиля, открытая раньше, отметку не
/// сотрёт: дни она берёт из профиля транзакции записи.
///
/// Срок заявления после ухода с микропредпринимательства прошёл
/// (`deadlines::after_micro_passed`, KV-182), а день не отмечен: подал ли человек
/// вовремя, программа не знает, и над полем — спокойные слова вместо «Срок
/// прошёл …», а поле пустое — сегодняшний день отметил бы поданное в срок
/// опоздавшим. Отмеченный день не в срок — позже него или до самого ухода — строка
/// так и называет и ведёт на экран налога, на последний начавшийся квартал того
/// года: сам экран к весне открывается уже на другом, где о заявлении ни слова.
#[component]
fn FiledRow(
    ctx: tax::Ctx,
    deadline: Deadline,
    soon: Option<(When, Date)>,
    filing: Filing,
) -> impl IntoView {
    let lang = ctx.lang;
    let profiles = ctx.sources.profiles;
    let today = ctx.today;
    let marked = Memo::new(move |_| {
        profiles.with(|data| {
            data.and_then(|data| match filing {
                Filing::Micro(year) => data.micro_applied_in(year),
                Filing::AfterMicro(year) => data.turnover_after_micro_in(year),
                Filing::AfterRelated(year) => data.turnover_after_related_in(year),
                Filing::NewIe => data.person.turnover_applied,
            })
        })
    });
    let passed =
        matches!(filing, Filing::AfterMicro(_)) && today.is_some_and(|today| deadline.day < today);
    let filled = today.filter(|_| !passed).map(Date::iso).unwrap_or_default();
    let day = RwSignal::new(filled.clone());
    ctx.forms
        .hold_while(move || day.with(|text| *text != filled));
    let chosen = move || {
        Date::from_iso(day.get().trim()).filter(|day| today.is_none_or(|today| *day <= today))
    };
    let tried = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failure = RwSignal::new(None::<StoreError>);
    let set = move |value: Option<Date>| {
        if busy.get_untracked() {
            return;
        }
        let Some(store) = ctx.base.get() else {
            failure.set(Some(StoreError::Failed));
            return;
        };
        busy.set(true);
        failure.set(None);
        leptos::task::spawn_local(async move {
            let outcome = profiles.mark_applied(&store, filing, value).await;
            // Строку могли снять, пока шла запись: отметка уже в профиле.
            busy.try_set(false);
            match outcome {
                Ok(()) => {
                    ctx.backups.data_saved();
                    tried.try_set(false);
                }
                Err(error) => {
                    failure.try_set(Some(error));
                }
            }
        });
    };
    let mark = move |_| {
        tried.set(true);
        if let Some(day) = chosen() {
            set(Some(day));
        }
    };
    let field_problem = move || {
        day.with(|text| Date::from_iso(text.trim()))
            .map_or(Some(Key::DocDateMissing), |_| {
                chosen().is_none().then_some(Key::TurnoverAppliedInvalid)
            })
    };
    view! {
        <li class="deadline">
            <div class="entry">
                <span class="entry-main">
                    <span class="entry-title">{move || i18n::date(lang.get(), deadline.day)}</span>
                    {move || soon.filter(|_| marked.get().is_none()).map(|(soon, day)| view! {
                        <span class="deadline-soon">{move || when(lang.get(), soon, day)}</span>
                    })}
                    <span class="entry-meta">
                        <span>{move || what(lang.get(), deadline.kind)}</span>
                        {move || {
                            deadlines::notes(lang.get(), deadline.kind, deadline.by_law, today)
                                .into_iter()
                                .map(|note| view! { <span>{note}</span> })
                                .collect_view()
                        }}
                    </span>
                </span>
            </div>
            <div class="filed-mark" role="group" aria-label=move || what(lang.get(), deadline.kind)>
                {move || match marked.get() {
                    Some(filed) => {
                        let last = |year| {
                            let fourth = Quarter::new(year, 4)?;
                            Some(today.map_or(fourth, |today| fourth.min(today.quarter())))
                        };
                        let (key, outside) = match filing {
                            Filing::AfterRelated(_) if filed > deadline.day => (Key::DeadlineAppliedLate, None),
                            Filing::AfterMicro(year) if filed > deadline.day => {
                                (Key::DeadlineAppliedLate, last(year))
                            }
                            // Не позже срока, а не сделано — подано до ухода.
                            Filing::AfterMicro(year) if !deadline.done => {
                                (Key::DeadlineAppliedEarly, last(year))
                            }
                            Filing::AfterRelated(_)
                            | Filing::AfterMicro(_)
                            | Filing::Micro(_)
                            | Filing::NewIe => (Key::DeadlineAppliedOn, None),
                        };
                        let words = move || {
                            let lang = lang.get();
                            fill(t(lang, key), &[&i18n::date(lang, filed)])
                        };
                        let words = match outside {
                            Some(quarter) => view! {
                                <a href=Screen::Tax.href() on:click=move |_| ctx.quarter.set(Some(quarter))>{words}</a>
                            }
                            .into_any(),
                            None => words.into_any(),
                        };
                        view! {
                            <div class="notice-row">
                                <p class="deadline-done">{words}</p>
                                <button type="button" class="secondary" disabled=move || busy.get() on:click=move |_| set(None)>
                                    <span class="label">{tr(lang, Key::DocUnannul)}</span>
                                </button>
                            </div>
                        }
                        .into_any()
                    }
                    None => view! {
                        {passed.then(|| view! { <p>{tr(lang, Key::ApplyPassed)}</p> })}
                        <label>
                            {tr(lang, Key::ApplyDay)}
                            <input type="date" max=today.map(Date::iso) bind:value=day />
                        </label>
                        <FieldError lang tried error=field_problem />
                        <button type="button" class="secondary" disabled=move || busy.get() on:click=mark>
                            <span class="label">{tr(lang, Key::ApplyMark)}</span>
                        </button>
                    }
                    .into_any(),
                }}
                {move || failure.get().map(|error| view! { <p role="alert">{tr(lang, error_key(error))}</p> })}
            </div>
        </li>
    }
}

/// Чего не хватает профилю, чтобы список был полон (Правило 6: «нет
/// значения» — не «срока нет»): слова и ссылка на профиль, а о
/// медстраховке — на экран годовых платежей, где сказано, что с ней.
#[component]
fn Gaps(lang: ReadSignal<Lang>, gaps: deadlines::Gaps, company: bool) -> impl IntoView {
    let profile = gaps.registered || gaps.residency;
    let registered = if company {
        Key::DeadlinesNeedRegisteredLlc
    } else {
        Key::DeadlinesNeedRegistered
    };
    (profile || gaps.health || gaps.payroll).then(|| {
        view! {
            <div class="notice deadline-gaps">
                {gaps.registered.then(|| view! { <p>{tr(lang, registered)}</p> })}
                {gaps.residency.then(|| view! { <p>{tr(lang, Key::DeadlinesNeedResidency)}</p> })}
                {profile.then(|| view! {
                    <a class="button" href=Screen::Profile.href()><span class="label">{tr(lang, Key::ProfileFill)}</span></a>
                })}
                {gaps.health.then(|| view! {
                    <p>
                        <a href=Screen::Annual.href()>{tr(lang, Key::DeadlinesHealthUnclear)}</a>
                    </p>
                })}
                {gaps.payroll.then(|| view! { <p>{tr(lang, Key::DeadlinesPayrollUnreadable)}</p> })}
            </div>
        }
    })
}

/// Содержимое экрана сроков: что прошло и не сделано, сроки на год вперёд
/// и почему напоминания только при открытии.
#[component]
pub fn DeadlinesPage(ctx: tax::Ctx) -> impl IntoView {
    let lang = ctx.lang;
    ctx.sources.watch(ctx.base);
    let list = Memo::new(move |_| {
        let today = ctx.today?;
        let until = today.add_days(AHEAD_DAYS)?;
        ctx.sources.with_books(|books| {
            let gaps = deadlines::gaps(books, today, until);
            // Заявления после ухода с микропредпринимательства, чей срок прошёл:
            // день отмечают и поправляют и потом (KV-182).
            let passed = deadlines::after_micro_passed(books, today);
            let overdue = deadlines::overdue(books, today);
            // Близость — к тому дню, к которому напоминает и главный экран
            // (`deadlines::remind_day`): у первого взноса медстраховки — до
            // 20 января, а не до самого срока.
            let ahead: Vec<Ahead> = deadlines::between(books, today, until)
                .into_iter()
                .map(|deadline| {
                    let day = deadlines::remind_day(&deadline, today);
                    let soon = match day.days_since(today) {
                        0 => Some(When::Today),
                        1 => Some(When::Tomorrow),
                        days if days <= deadlines::REMIND_DAYS => Some(When::In(days)),
                        _ => None,
                    };
                    (
                        deadline,
                        soon.map(|soon| (soon, day)),
                        withheld(books, deadline.kind, today),
                    )
                })
                .collect();
            // Кварталы, чья отметка уплаты — до повторного закрытия с налогом
            // больше (задача 149): у них свои слова.
            let shorts: Vec<Quarter> = overdue
                .iter()
                .map(|reminder| reminder.deadline)
                .chain(ahead.iter().map(|(deadline, _, _)| *deadline))
                .filter_map(|deadline| match deadline.kind {
                    Kind::Turnover(quarter) => Some(quarter),
                    Kind::Application(_)
                    | Kind::MicroApplication(_)
                    | Kind::MicroReport(_)
                    | Kind::ProfitReturn { .. }
                    | Kind::Annual(_)
                    | Kind::MicroAnnual(_)
                    | Kind::HealthYear(_)
                    | Kind::HealthMonth { .. }
                    | Kind::Payroll { .. }
                    | Kind::Declaration(_) => None,
                })
                .filter(|quarter| {
                    matches!(
                        Payment::of(books.paid, books.closings, *quarter),
                        Payment::Short(_)
                    )
                })
                .collect();
            (gaps, passed, overdue, ahead, shorts)
        })
    });
    // Есть ли в списке взнос медстраховки — его срок: слова о дне его уплаты
    // стоят под списком один раз (`deadlines::premium_early`).
    let premium = Memo::new(move |_| {
        list.with(|list| {
            let (_, _, _, ahead, _) = list.as_ref()?;
            ahead
                .iter()
                .map(|(deadline, _, _)| deadline.kind)
                .find(|kind| matches!(kind, Kind::HealthYear(_) | Kind::HealthMonth { .. }))
        })
    });
    view! {
        // У ՍՊԸ — свой перечень: годовых платежей, медстраховки и декларации
        // у организации нет (задача 148, этапы 2–3).
        {move || {
            let key = if ctx.sources.profiles.company() {
                Key::DeadlinesAboutLlc
            } else {
                Key::DeadlinesAbout
            };
            view! { <p>{tr(lang, key)}</p> }
        }}
        {move || list.get().map(|(gaps, passed, overdue, ahead, shorts)| {
            let short = |deadline: &Deadline| {
                matches!(deadline.kind, Kind::Turnover(quarter) if shorts.contains(&quarter))
            };
            let empty = passed.is_empty() && overdue.is_none() && ahead.is_empty();
            // Заявление первого года без связи, чей срок прошёл: отметить
            // поданное или поправить день можно и после (KV-148).
            let related = ctx.today.and_then(|today| {
                ctx.sources.profiles.with(|data| {
                    data.and_then(|data| deadlines::after_related_passed(data, today))
                })
            });
            let declaration = ahead.iter().any(|(deadline, _, _)| matches!(deadline.kind, Kind::Declaration(_)));
            // Слова о месячном расчёте микропредприятия говорят, что этих сроков
            // в списке нет, — а со сроками зарплаты (задача 148, этап 5б) они
            // в нём есть, и слов не нужно (ревью налога 0.0.264).
            let payroll = ahead
                .iter()
                .any(|(deadline, _, _)| matches!(deadline.kind, Kind::Payroll { .. }));
            let micro = !payroll
                && ahead.iter().any(|(deadline, _, _)| {
                    matches!(deadline.kind, Kind::MicroApplication(_) | Kind::MicroReport(_) | Kind::MicroAnnual(_))
                });
            // Первый взнос медстраховки — день без переноса, а слова ниже
            // говорят о переносе: строкой под списком (`deadlines::no_shift`).
            let no_shift = ahead
                .iter()
                .map(|(deadline, _, _)| deadline.kind)
                .find(|kind| deadlines::safe(*kind).is_some());
            view! {
                <ul class="list deadlines">
                    {related.map(|(year, deadline)| {
                        let soon = Some((When::Overdue, deadline.day));
                        view! { <FiledRow ctx deadline soon filing=Filing::AfterRelated(year) /> }
                    })}
                    {passed
                        .into_iter()
                        .filter_map(|deadline| {
                            let filing = ctx.sources.profiles.with(|data| filing(data, deadline.kind))?;
                            Some(view! { <FiledRow ctx deadline soon=None filing /> })
                        })
                        .collect_view()}
                    {overdue.map(|Reminder { deadline, when: soon, day }| view! { <Row lang deadline soon=Some((soon, day)) today=ctx.today short=short(&deadline) /> })}
                    {ahead
                        .into_iter()
                        .map(|(deadline, soon, withheld)| {
                            match ctx.sources.profiles.with(|data| filing(data, deadline.kind)) {
                                Some(filing) => view! { <FiledRow ctx deadline soon filing /> }.into_any(),
                                None => view! { <Row lang deadline soon today=ctx.today short=short(&deadline) withheld /> }.into_any(),
                            }
                        })
                        .collect_view()}
                </ul>
                {empty.then(|| view! { <p class="hint">{tr(lang, Key::DeadlinesNone)}</p> })}
                {declaration.then(|| view! { <p class="hint">{tr(lang, Key::DeadlinesDeclarationAbout)}</p> })}
                // Зарплата открыта — слова зовут завести работников: их сроки
                // встанут в список сами.
                {micro.then(|| {
                    let key = if PAYROLL_OPEN {
                        Key::DeadlinesMicroMonthlyPayroll
                    } else {
                        Key::DeadlinesMicroMonthly
                    };
                    view! { <p class="hint">{tr(lang, key)}</p> }
                })}
                {no_shift.map(|kind| view! { <p class="hint">{move || deadlines::no_shift(lang.get(), kind)}</p> })}
                <Gaps lang gaps company=ctx.sources.profiles.company() />
            }
        })}
        <p class="hint">{tr(lang, Key::DeadlinesShiftRule)}</p>
        <p class="hint">{move || paid::pay_early(lang.get())}</p>
        {move || premium.get().map(|kind| view! { <p class="hint">{move || deadlines::premium_early(lang.get(), kind)}</p> })}
        <Calendar ctx mine=Signal::derive(move || {
            list.with(|list| {
                list.as_ref()
                    .is_some_and(|(_, _, _, ahead, _)| ahead.iter().any(|(deadline, _, _)| !deadline.finished()))
            })
        }) />
        <p class="tax-check">{tr(lang, Key::TaxCheck)}</p>
    }
}

/// Сроки в календаре телефона и почты (задача 22): программа без сервера
/// не напомнит, пока закрыта, а календарь — напомнит. Свои сроки с суммами
/// — файлом (`tax::calendar::personal`), когда есть несделанные (`mine`);
/// общий календарь всех ИП — подпиской на файл сайта (`calendar::public`).
///
/// Файл собирается в самом нажатии на ссылку, а не заранее: он нужен
/// редко, и пересобирать его на каждое изменение данных — лишняя работа
/// (Правило 1). Сборка синхронная, и ссылка получает адрес файла ещё
/// в обработчике нажатия: переход по ссылке браузер делает после
/// обработчиков, по адресу на этот момент (по спецификации HTML,
/// «activation behavior» у `a`), — скачивание идёт от того же нажатия.
#[component]
fn Calendar(ctx: tax::Ctx, mine: Signal<bool>) -> impl IntoView {
    let lang = ctx.lang;
    // Файл держит адрес `blob:`, пока его не сменит следующий: начатое
    // скачивание адрес уже разобрало (`platform::file::Download`).
    let file = StoredValue::new_local(None::<Download>);
    let failed = RwSignal::new(false);
    // Ссылка — по `NodeRef`, а не `currentTarget` события: Leptos слушает
    // нажатия выше по дереву, и `currentTarget` там — не ссылка (по
    // исходникам tachys 0.2.19, `add_event_listener_delegated`).
    let link = NodeRef::<A>::new();
    let (origin, page) = platform::address().unzip();
    let page = page.unwrap_or_else(|| calendar::APP_URL.to_owned());
    let origin = StoredValue::new(origin);
    let export = move |event: MouseEvent| {
        let lang = lang.get_untracked();
        let made = ctx
            .today
            .and_then(|today| {
                ctx.sources
                    .with_books(|books| calendar::personal(books, today, lang, &page))
            })
            .flatten()
            .and_then(|text| Download::bytes(text.as_bytes(), FILE_NAME, MIME));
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
    // Адрес общего календаря — на этом же сайте: на kvartik.com — его,
    // на адресе проверки — свой. Подписка по ссылке `webcal:` открывает
    // календарь устройства, а адрес `https:` вставляют в календарь сами.
    let shared = move || {
        origin.with_value(|origin| {
            origin
                .as_ref()
                .map(|origin| format!("{origin}/{}", calendar::path(lang.get())))
        })
    };
    let subscribe = move || {
        shared().map(|url| {
            url.replacen("https://", "webcal://", 1)
                .replacen("http://", "webcal://", 1)
        })
    };
    // Ссылку `webcal:` на Windows открывает Outlook, а он, по жалобам людей,
    // переписывает её в `http://` (Smartsheet, Mozilla bug 429061; поиск
    // 2026-11-21): в чужом Wi-Fi ответ подменят, и в календаре встанут
    // чужие события от имени Kvartik (задача 75, Правило 13). Там кнопки
    // нет — подписываются адресом `https:`, его Outlook берёт как есть.
    // У Apple и Android кнопка остаётся: подписчик на Android в журнале
    // Cloudflare за 30 дней ходил только по TLS 1.3, а у Apple подписка
    // одним нажатием — единственный короткий путь (2026-11-21).
    let webcal = !platform::pwa::windows();
    // Адрес — в буфер в самом нажатии, до первого `await`
    // (`platform::clipboard`); не легло — словами, а адрес ниже
    // выделяется целиком одним касанием.
    let copied = RwSignal::new(None::<bool>);
    let copy = move |_| {
        let Some(url) = origin.with_value(|origin| {
            origin
                .as_ref()
                .map(|origin| format!("{origin}/{}", calendar::path(lang.get_untracked())))
        }) else {
            return;
        };
        let written = platform::clipboard::copy(&url);
        leptos::task::spawn_local(async move { copied.set(Some(written.await.is_ok())) });
    };
    view! {
        <section class="calendar">
            <h2>{tr(lang, Key::CalendarTitle)}</h2>
            <p>{tr(lang, Key::DeadlinesNoAlerts)}</p>
            <p>{tr(lang, Key::CalendarAbout)}</p>
            {move || mine.get().then(|| view! {
                <a class="button" node_ref=link href=Screen::Deadlines.href() download=FILE_NAME on:click=export.clone()>
                    {icon(Icon::Download)}
                    <span class="label">{tr(lang, Key::CalendarMine)}</span>
                </a>
                <p class="hint">{tr(lang, Key::CalendarMineHint)}</p>
            })}
            {move || failed.get().then(|| view! { <p role="alert">{tr(lang, Key::CalendarFailed)}</p> })}
            <div class="actions">
                {webcal.then(|| view! {
                    <a class="button secondary" href=subscribe>
                        {icon(Icon::Calendar)}
                        <span class="label">{tr(lang, Key::CalendarSubscribe)}</span>
                    </a>
                })}
                <button type="button" class="secondary" on:click=copy>
                    {icon(Icon::Copy)}
                    <span class="label">{tr(lang, Key::CalendarCopy)}</span>
                </button>
            </div>
            {move || copied.get().map(|done| view! {
                <p class="key-status" role="status">
                    {tr(lang, if done { Key::ReportCopied } else { Key::CalendarCopyFailed })}
                </p>
            })}
            <p class="hint">{tr(lang, Key::CalendarSubscribeHint)}</p>
            <p class="calendar-address">{shared}</p>
        </section>
    }
}

/// Имя файла личного календаря: одно на всех языках, как у копии.
const FILE_NAME: &str = "Kvartik-deadlines.ics";

/// Тип файла — настоящий, а не `application/octet-stream`, как у копии:
/// iPhone с ним открывает лист «Добавить в Календарь», а безымянный тип
/// молча кладёт файл в «Загрузки» (вторичный: tsml-ui, issue 560 и PR 562,
/// iOS 27, 2026-10-04). Во вкладке, как текст копии, его WebKit не
/// показывает: `text/calendar` у него в списке неподдержанных текстовых
/// типов (по исходникам WebKit, `MIMETypeRegistry.cpp`, 2026-10-21).
/// «Поделиться» нет: Chromium такой файл в меню не пустит (по исходникам,
/// `share_service_impl.cc`, 2026-10-21; `platform::share`).
const MIME: &str = "text/calendar;charset=utf-8";
