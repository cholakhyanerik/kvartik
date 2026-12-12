//! Карточки с числами и графики главной («Kvartik Night», задача 168, этап 2;
//! стр. 12 и 17 дизайна): доход квартала с изменением к прошлому месяцу,
//! ждут оплаты, до срока квартала, график дохода и расхода по месяцам года
//! с выбором года, налог по кварталам столбцами и ближайшие сроки.
//!
//! Суммы, проценты и шкалу считает ядро (`kvartik_core::tax::overview`): окно
//! деньги не считает (таблица слоёв). Здесь — только где что нарисовать.
//! Всё это — в части книги, как карточка налога (`Part::Card`): строки книги
//! читает она, и график в главном wasm стоил бы каждому первому заходу
//! (`.claude/rules/speed.md`).
//!
//! Графики — SVG своим кодом, без зависимостей (Правило 1 и «Общее»): линии
//! и столбцы — атрибутами SVG (`d`, `y`, `height`), а цвета — классами
//! `base.css` с `var(--chart-…)`: `style="…"` CSP не пускает, а цвет
//! атрибутом SVG — литерал (Правило 4). Подписи оси — записью чисел
//! `i18n::compact`, месяцы — `i18n::month_short`. Каждый месяц графика —
//! кнопка со словами для диктора и подсказкой под мышью и в фокусе: точку
//! на линии рукой не поймать, а цифры графика иначе видны только глазам.

use kvartik_core::i18n::{self, Key, Lang, fill, plural, t};
use kvartik_core::model::ledger::Totals;
use kvartik_core::model::money::{Currency, Lumas, Money};
use kvartik_core::tax::deadlines::{self, AHEAD_DAYS, When};
use kvartik_core::tax::overview::{self, Bar, Change, STEPS, YearIncome};
use leptos::prelude::*;

use super::{Ctx, Home, Shown, due_words};
use crate::ui::deadlines::place;
use crate::ui::icon::{Icon, icon};
use crate::ui::route::Screen;
use crate::ui::tr;

/// Ширина и высота поля графика в единицах `viewBox`: двенадцать месяцев по
/// сотне, высота — делимая на [`STEPS`] без остатка.
const PLOT_WIDTH: i64 = 1200;
const PLOT_HEIGHT: i64 = 300;
/// Сколько лет назад можно выбрать на графике, считая этот: дальше — уже
/// не «главная».
const YEARS: u16 = 5;
/// Ближайших сроков — три (стр. 12); все — на экране сроков.
const NEXT: usize = 3;

/// Изменение к прошлому периоду — значком и процентом, а для диктора ещё
/// и словом: рост от падения отличает не только цвет (Правило 4).
fn trend(lang: ReadSignal<Lang>, change: Change) -> impl IntoView {
    view! {
        <span class="trend" class:down=!change.up>
            {icon(if change.up { Icon::Up } else { Icon::Down })}
            <span class="visually-hidden">{move || format!("{} ", t(lang.get(), if change.up { Key::HomeUp } else { Key::HomeDown }))}</span>
            {move || i18n::percent(lang.get(), change.hundredths())}
        </span>
    }
}

/// Месяц до месяца `month` года `year`.
const fn month_before(year: u16, month: u8) -> (u16, u8) {
    if month <= 1 {
        (year.saturating_sub(1), 12)
    } else {
        (year, month - 1)
    }
}

/// Доход квартала (стр. 12): сумма книги за квартал сегодняшнего дня и
/// изменение последнего целого месяца к месяцу до него — «ноябрь — к
/// прошлому месяцу». Строки без курса в сумму не вошли — и это сказано.
#[component]
pub(super) fn IncomeStat(ctx: Ctx) -> impl IntoView {
    let Ctx {
        lang,
        sources,
        today,
        ..
    } = ctx;
    let numbers = Memo::new(move |_| {
        let today = today?;
        let quarter = today.quarter();
        let (year, month) = month_before(today.year(), today.month());
        let (before_year, before_month) = month_before(year, month);
        sources
            .with_books(|books| {
                let (documents, operations) = (books.documents, books.operations);
                let now = overview::between(
                    documents,
                    operations,
                    quarter.first_day(),
                    quarter.last_day(),
                )
                .ok()?;
                let last = overview::month(documents, operations, year, month).ok()?;
                let before =
                    overview::month(documents, operations, before_year, before_month).ok()?;
                Some((now, month, overview::change(last.income, before.income)))
            })
            .flatten()
    });
    move || {
        numbers.get().map(|(now, month, change)| {
            view! {
                <a class="stat" href=Screen::Ledger.href()>
                    <span class="stat-title">{icon(Icon::Up)}{tr(lang, Key::HomeIncome)}</span>
                    <span class="stat-line">
                        <span class="stat-value">{move || i18n::lumas(lang.get(), now.income)}</span>
                        {change.map(|change| trend(lang, change))}
                    </span>
                    {change.map(|_| view! {
                        <span class="stat-note">{move || {
                            let lang = lang.get();
                            fill(t(lang, Key::HomeIncomeChange), &[i18n::month_name(lang, month)])
                        }}</span>
                    })}
                    {(now.unrated > 0).then(|| view! {
                        <span class="stat-note">{move || {
                            let lang = lang.get();
                            fill(t(lang, Key::LedgerUnrated), &[&i18n::integer(lang, unrated(now))])
                        }}</span>
                    })}
                </a>
            }
        })
    }
}

/// Строк без курса — числом для записи.
fn unrated(totals: Totals) -> i64 {
    i64::try_from(totals.unrated).unwrap_or(i64::MAX)
}

/// Ждут оплаты (стр. 12): сколько счетов, сколько просрочено — словом
/// и значком, — и неоплаченный остаток по валютам: в драмы он не
/// переводится, курса на сегодня у программы нет (`overview::Unpaid`).
#[component]
pub(super) fn UnpaidStat(ctx: Ctx) -> impl IntoView {
    let Ctx {
        lang,
        sources,
        today,
        ..
    } = ctx;
    let unpaid = Memo::new(move |_| {
        let today = today?;
        sources
            .with_books(|books| overview::unpaid(books.documents, today))
            .filter(|unpaid| unpaid.count > 0)
    });
    move || {
        unpaid.get().map(|unpaid| {
            let count = unpaid.count;
            let overdue = unpaid.overdue;
            let sums = unpaid.sums;
            view! {
                <a class="stat" href=Screen::Documents.href()>
                    <span class="stat-title">{icon(Icon::Clock)}{tr(lang, Key::HomeAwaiting)}</span>
                    <span class="stat-line">
                        <span class="stat-value">{move || {
                            let lang = lang.get();
                            let n = u64::try_from(count).unwrap_or(u64::MAX);
                            fill(
                                plural(lang, n, Key::HomeInvoicesOne, Key::HomeInvoicesFew, Key::HomeInvoicesMany),
                                &[&i18n::integer(lang, i64::try_from(count).unwrap_or(i64::MAX))],
                            )
                        }}</span>
                        {(overdue > 0).then(|| view! {
                            <span class="tag late">
                                {icon(Icon::Down)}
                                {move || {
                                    let lang = lang.get();
                                    fill(t(lang, Key::HomeOverdue), &[&i18n::integer(lang, i64::try_from(overdue).unwrap_or(i64::MAX))])
                                }}
                            </span>
                        })}
                    </span>
                    <span class="stat-note">{move || {
                        let lang = lang.get();
                        sums.iter().map(|sum| i18n::money(lang, *sum)).collect::<Vec<_>>().join(" · ")
                    }}</span>
                </a>
            }
        })
    }
}

/// До срока (стр. 12): срок квартала с карточки налога — сколько дней,
/// день меткой, что за срок и перенос с нерабочего (задача 21). Квартал
/// к уплате, о котором пора напомнить, — словами напоминания (`Home::when`):
/// «Завтра последний день», «Срок прошёл». Нет срока у квартала карточки
/// (год микропредпринимательства, квартал вне налога с оборота) — карточки
/// нет. Вся карточка — ссылка на экран налога этого квартала.
#[component]
pub(super) fn DeadlineStat(ctx: Ctx, home: Home) -> impl IntoView {
    let Ctx {
        lang,
        sources,
        today,
        ..
    } = ctx;
    let chosen = ctx.quarter;
    let found = Memo::new(move |_| {
        let today = today?;
        let quarter = home
            .shown
            .with(|shown| shown.as_ref().map(|Shown { tax, .. }| tax.quarter))?;
        let deadline = sources
            .with_books(|books| deadlines::quarter_deadline(books, quarter))
            .flatten()?;
        let when = home
            .when(quarter)
            .unwrap_or(match deadline.day.days_since(today) {
                ..0 => When::Overdue,
                0 => When::Today,
                1 => When::Tomorrow,
                days => When::In(days),
            });
        Some((quarter, deadline, when))
    });
    move || {
        found.get().map(|(quarter, deadline, when)| {
            let late = matches!(when, When::Overdue | When::Today | When::Tomorrow);
            view! {
                <a class="stat deadline-stat" href=Screen::Tax.href() on:click=move |_| chosen.set(Some(quarter))>
                    <span class="stat-title">{icon(Icon::Calendar)}{tr(lang, Key::HomeDeadline)}</span>
                    <span class="stat-line">
                        <span class="stat-value" class:words=!matches!(when, When::In(_))>{move || {
                            let lang = lang.get();
                            match when {
                                When::In(days) => fill(
                                    plural(lang, u64::from(days.unsigned_abs()), Key::DaysOne, Key::DaysFew, Key::DaysMany),
                                    &[&i18n::integer(lang, i64::from(days))],
                                ),
                                other => due_words(lang, other),
                            }
                        }}</span>
                        <span class="tag soon" class:late=late>{move || i18n::day_month(lang.get(), deadline.day)}</span>
                    </span>
                    <span class="stat-note">{move || deadlines::what(lang.get(), deadline.kind)}</span>
                    {move || deadlines::moved(lang.get(), deadline.kind, deadline.by_law).map(|note| view! {
                        <span class="stat-note">{note}</span>
                    })}
                </a>
            }
        })
    }
}

/// Данные графика: доход и расход по месяцам выбранного года, доход года
/// с изменением и шкала. `None` — книга читается.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Plot {
    months: [Totals; 12],
    year: YearIncome,
    /// Месяцев на графике: у идущего года — по сегодняшний, у прошедшего —
    /// все двенадцать.
    shown: usize,
    top: i64,
}

/// Точка месяца `at` со значением `lumas` при верхе оси `top` — в единицах
/// `viewBox`, середина своей двенадцатой.
fn point(at: usize, lumas: Lumas, top: i64) -> (i64, i64) {
    let x = i64::try_from(at).unwrap_or(0) * 100 + 50;
    let value = lumas.drams().clamp(0, top);
    let y = PLOT_HEIGHT
        - i64::try_from(i128::from(value) * i128::from(PLOT_HEIGHT) / i128::from(top.max(1)))
            .unwrap_or(PLOT_HEIGHT);
    (x, y)
}

/// Линия по точкам `points`: `M x y L x y …`. Одна точка — отрезок нулевой
/// длины: с круглым концом линии он рисуется точкой.
fn line(points: &[(i64, i64)]) -> String {
    let mut out = String::new();
    for (at, (x, y)) in points.iter().enumerate() {
        out.push_str(if at == 0 { "M" } else { "L" });
        out.push_str(&format!("{x} {y}"));
    }
    if points.len() == 1 {
        out.push_str("h0");
    }
    out
}

/// Пути линии: сплошной — по прошедшим месяцам, пунктир — к идущему (его
/// сумма растёт до конца месяца, стр. 12), и заливка под сплошным.
fn paths(values: &[Lumas], top: i64, going: bool) -> (String, String, String) {
    let points: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(at, value)| point(at, *value, top))
        .collect();
    let split = if going && points.len() > 1 {
        points.len() - 1
    } else {
        points.len()
    };
    let solid = &points[..split.max(1).min(points.len())];
    let dashed = if split < points.len() {
        line(&points[split - 1..])
    } else {
        String::new()
    };
    let area = match (solid.first(), solid.last()) {
        (Some((first, _)), Some((last, _))) if solid.len() > 1 => {
            format!(
                "{}L{last} {PLOT_HEIGHT}L{first} {PLOT_HEIGHT}Z",
                line(solid)
            )
        }
        _ => String::new(),
    };
    (line(solid), dashed, area)
}

/// График дохода и расхода по месяцам года (стр. 12): доход года с изменением
/// к прошлому, легенда, выбор года, ось, линии и месяцы. Книга пуста — нет
/// и графика; год без строк — словами.
#[component]
pub(super) fn Chart(ctx: Ctx) -> impl IntoView {
    let Ctx {
        lang,
        sources,
        today,
        ..
    } = ctx;
    let today = today?;
    let year = RwSignal::new(today.year());
    let first = Memo::new(move |_| {
        sources
            .with_books(|books| overview::first_year(books.documents, books.operations))
            .flatten()
    });
    let plot = Memo::new(move |_| {
        let year = year.get();
        sources
            .with_books(|books| {
                let (documents, operations) = (books.documents, books.operations);
                let months = overview::months(documents, operations, year).ok()?;
                let income = overview::year_income(documents, operations, year, today).ok()?;
                let shown = if year == today.year() {
                    usize::from(today.month())
                } else {
                    12
                };
                let max = months[..shown]
                    .iter()
                    .map(|month| month.income.drams().max(month.expense.drams()))
                    .max()
                    .unwrap_or(0);
                Some(Plot {
                    months,
                    year: income,
                    shown,
                    top: overview::scale(max).top,
                })
            })
            .flatten()
    });
    let years = move || {
        let last = today.year();
        let from = first
            .get()
            .unwrap_or(last)
            .max(last.saturating_sub(YEARS - 1))
            .min(last);
        (from..=last).rev().collect::<Vec<_>>()
    };
    Some(move || {
        first.get()?;
        let plot = plot.get()?;
        let chosen = year.get_untracked();
        let going = chosen == today.year();
        let incomes: Vec<Lumas> = plot.months[..plot.shown]
            .iter()
            .map(|month| month.income)
            .collect();
        let expenses: Vec<Lumas> = plot.months[..plot.shown]
            .iter()
            .map(|month| month.expense)
            .collect();
        let (income_line, income_soon, income_area) = paths(&incomes, plot.top, going);
        let (expense_line, expense_soon, _) = paths(&expenses, plot.top, going);
        let empty = incomes
            .iter()
            .chain(&expenses)
            .all(|value| *value == Lumas::ZERO);
        let step = plot.top / STEPS;
        let grid: String = (0..=STEPS)
            .map(|at| format!("M0 {}H{PLOT_WIDTH}", at * PLOT_HEIGHT / STEPS))
            .collect();
        let income = plot.year;
        Some(view! {
            <section class="card chart-card">
                <div class="card-head">
                    <div class="card-heading">
                        <h2 class="card-title">{move || fill(t(lang.get(), Key::HomeChartYear), &[&chosen.to_string()])}</h2>
                        <p class="stat-line">
                            <span class="stat-value">{move || i18n::lumas(lang.get(), income.income)}</span>
                            {income.change.map(|change| view! {
                                {trend(lang, change)}
                                <span class="stat-note">{move || fill(t(lang.get(), Key::HomeChartVs), &[&chosen.saturating_sub(1).to_string()])}</span>
                            })}
                        </p>
                        {income.until.map(|until| view! {
                            <p class="stat-note">{move || {
                                let lang = lang.get();
                                fill(t(lang, Key::HomeChartUntil), &[&i18n::day_month(lang, until)])
                            }}</p>
                        })}
                    </div>
                    <div class="chart-tools">
                        <span class="legend income">{tr(lang, Key::LedgerIncome)}</span>
                        <span class="legend expense">{tr(lang, Key::LedgerExpense)}</span>
                        <label class="visually-hidden" for="chart-year">{tr(lang, Key::HomeChartPick)}</label>
                        <select
                            id="chart-year"
                            on:change=move |event| {
                                if let Ok(picked) = event_target_value(&event).parse::<u16>() {
                                    year.set(picked);
                                }
                            }
                        >
                            {years()
                                .into_iter()
                                .map(|option| view! {
                                    <option value=option.to_string() selected=option == chosen>{option.to_string()}</option>
                                })
                                .collect_view()}
                        </select>
                    </div>
                </div>
                {empty.then(|| view! { <p class="hint">{tr(lang, Key::HomeChartEmpty)}</p> })}
                <div class="chart" class:quiet=empty>
                    <ol class="chart-axis" aria-hidden="true">
                        {(0..=STEPS)
                            .rev()
                            .map(|at| view! { <li>{move || i18n::compact(lang.get(), at * step)}</li> })
                            .collect_view()}
                    </ol>
                    <div class="chart-plot">
                        <svg viewBox=format!("0 0 {PLOT_WIDTH} {PLOT_HEIGHT}") preserveAspectRatio="none" aria-hidden="true">
                            <path class="grid" d=grid />
                            <path class="area" d=income_area />
                            <path class="line income" d=income_line />
                            <path class="line income soon" d=income_soon />
                            <path class="line expense" d=expense_line />
                            <path class="line expense soon" d=expense_soon />
                        </svg>
                        <ol class="chart-months">
                            {(0..12_usize)
                                .map(|at| {
                                    let month = u8::try_from(at + 1).unwrap_or(12);
                                    let totals = plot.months[at];
                                    let shown = at < plot.shown;
                                    let words = move || {
                                        let lang = lang.get();
                                        fill(
                                            t(lang, Key::HomeChartMonth),
                                            &[i18n::month_name(lang, month), &i18n::lumas(lang, totals.income), &i18n::lumas(lang, totals.expense)],
                                        )
                                    };
                                    view! {
                                        <li>
                                            {if shown {
                                                view! {
                                                    <button type="button" class="chart-month" aria-label=words>
                                                        <span class="tip" aria-hidden="true">{words}</span>
                                                        <span class="month" aria-hidden="true">{move || i18n::month_short(lang.get(), month)}</span>
                                                    </button>
                                                }
                                                .into_any()
                                            } else {
                                                view! {
                                                    <span class="chart-month" aria-hidden="true">
                                                        <span class="month">{move || i18n::month_short(lang.get(), month)}</span>
                                                    </span>
                                                }
                                                .into_any()
                                            }}
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ol>
                    </div>
                </div>
            </section>
        })
    })
}

/// Налог по кварталам года столбцами (стр. 12): сумма года — посчитано ли
/// всё, — четыре столбца с суммой над каждым и «Как посчитали» — к экрану
/// налога. Высота — атрибутом `height` прямоугольника SVG. Квартал после
/// сегодняшнего и без налога (до регистрации, микропредпринимательство) —
/// пустое место; квартал у бухгалтера — без столбца и суммы.
#[component]
pub(super) fn QuarterBars(ctx: Ctx) -> impl IntoView {
    let Ctx {
        lang,
        sources,
        today,
        ..
    } = ctx;
    let bars = Memo::new(move |_| {
        let today = today?;
        sources.with_books(|books| (today.year(), overview::quarters(books, today.year(), today)))
    });
    move || {
        let (year, bars) = bars.get()?;
        let total = overview::year(&bars);
        if !total.any {
            return None;
        }
        let now = today.map(|today| usize::from(today.quarter().number()));
        let top = bars
            .iter()
            .flatten()
            .filter_map(|bar| bar.tax())
            .max()
            .unwrap_or(0)
            .max(1);
        Some(view! {
            <section class="card quarters-card">
                <h2 class="card-title">{icon(Icon::Bars)}{tr(lang, Key::HomeQuarters)}</h2>
                <p class="stat-line">
                    <span class="stat-value">{move || i18n::money(lang.get(), Money::new(total.tax, Currency::Amd))}</span>
                    <span class="tag">{year.to_string()}</span>
                </p>
                {(!total.complete).then(|| view! { <p class="stat-note">{tr(lang, Key::HomeYearPartial)}</p> })}
                <ol class="bars">
                    {bars
                        .into_iter()
                        .enumerate()
                        .map(|(at, bar)| {
                            let number = u8::try_from(at + 1).unwrap_or(4);
                            let tax = bar.and_then(Bar::tax);
                            let height = tax.map_or(0, |tax| {
                                i64::try_from(i128::from(tax.max(0)) * 100 / i128::from(top)).unwrap_or(100).max(2)
                            });
                            view! {
                                <li class:now=now == Some(at + 1)>
                                    <span class="bar-value">{move || tax.map(|tax| i18n::integer(lang.get(), tax))}</span>
                                    <svg viewBox="0 0 40 100" preserveAspectRatio="none" aria-hidden="true">
                                        {tax.map(|_| view! { <rect x="0" y=(100 - height).to_string() width="40" height=height.to_string() rx="3" /> })}
                                    </svg>
                                    <span class="bar-label">{move || i18n::quarter_short(lang.get(), number)}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
                <a class="see-all" href=Screen::Tax.href()>{tr(lang, Key::HomeHowCounted)}{icon(Icon::Forward)}</a>
            </section>
        })
    }
}

/// Ближайшие сроки (стр. 12): три несделанных срока на год вперёд — день
/// крупно, месяц коротко, что за срок, — и «Все сроки». Каждый ведёт туда,
/// где дело делается (`deadlines::place`).
#[component]
pub(super) fn NextDeadlines(ctx: Ctx) -> impl IntoView {
    let Ctx {
        lang,
        sources,
        today,
        ..
    } = ctx;
    let next = Memo::new(move |_| {
        let today = today?;
        let until = today.add_days(AHEAD_DAYS)?;
        sources.with_books(|books| {
            deadlines::between(books, today, until)
                .into_iter()
                .filter(|deadline| !deadline.finished())
                .take(NEXT)
                .collect::<Vec<_>>()
        })
    });
    move || {
        let next = next.get().filter(|next| !next.is_empty())?;
        Some(view! {
            <section class="card next-card">
                <div class="card-head">
                    <h2 class="card-title">{icon(Icon::Calendar)}{tr(lang, Key::HomeNextDeadlines)}</h2>
                    <a class="see-all" href=Screen::Deadlines.href()>{tr(lang, Key::DeadlinesAll)}{icon(Icon::Forward)}</a>
                </div>
                <ul class="next">
                    {next
                        .into_iter()
                        .map(|deadline| view! {
                            <li>
                                <a href=place(deadline.kind).href()>
                                    <span class="next-day" aria-hidden="true">
                                        <span class="next-number">{deadline.day.day().to_string()}</span>
                                        <span class="next-month">{move || i18n::month_short(lang.get(), deadline.day.month())}</span>
                                    </span>
                                    <span class="next-what">
                                        <span class="visually-hidden">{move || format!("{} ", i18n::date(lang.get(), deadline.day))}</span>
                                        {move || deadlines::what(lang.get(), deadline.kind)}
                                    </span>
                                </a>
                            </li>
                        })
                        .collect_view()}
                </ul>
            </section>
        })
    }
}

/// Тесты путей графика — без браузера.
#[cfg(test)]
mod tests {
    use super::*;

    fn drams(drams: i64) -> Lumas {
        Lumas::from_drams(drams).expect("сумма")
    }

    /// Точка — середина своей двенадцатой, высота — доля верха оси; больше
    /// верха — на верхнем краю, меньше нуля — на нижнем.
    #[test]
    fn points_sit_in_their_month() {
        assert_eq!(point(0, drams(0), 400), (50, PLOT_HEIGHT));
        assert_eq!(point(11, drams(400), 400), (1150, 0));
        assert_eq!(point(1, drams(200), 400), (150, PLOT_HEIGHT / 2));
        assert_eq!(point(2, drams(900), 400), (250, 0));
        assert_eq!(point(3, drams(-5), 400), (350, PLOT_HEIGHT));
    }

    /// У идущего года последний отрезок — пунктиром, а заливка — под
    /// сплошным; у прошедшего пунктира нет; одна точка — точкой.
    #[test]
    fn the_going_month_is_dashed() {
        let values = [drams(0), drams(200), drams(400)];
        let (solid, dashed, area) = paths(&values, 400, true);
        assert_eq!(solid, "M50 300L150 150");
        assert_eq!(dashed, "M150 150L250 0");
        assert_eq!(area, "M50 300L150 150L150 300L50 300Z");
        let (solid, dashed, _) = paths(&values, 400, false);
        assert_eq!(solid, "M50 300L150 150L250 0");
        assert_eq!(dashed, "");
        let (solid, dashed, area) = paths(&values[..1], 400, true);
        assert_eq!(
            (solid.as_str(), dashed.as_str(), area.as_str()),
            ("M50 300h0", "", "")
        );
    }
}
