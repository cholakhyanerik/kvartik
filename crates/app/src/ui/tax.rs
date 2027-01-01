//! Налог с оборота (задача 19): карточка на главном экране и экран «Налог».
//!
//! Считает ядро (`kvartik_core::tax::turnover`) — по книге, профилю
//! и снимкам закрытых кварталов; здесь — показ, закрытие квартала, снятие
//! закрытия и «Вернуть», отметка уплаты и её снятие (задача 140). Каждое
//! действие — команда ядра (`Closing::close`, `reopen`, `restore`,
//! `Paid::mark`, `unmark`) и одна транзакция хранилища (CLAUDE.md, «Данные
//! меняются одним путём»).
//!
//! У закрытого квартала экран показывает числа снимка: это поданный расчёт.
//! Пересчёт виден расхождением — на экране квартала и своей карточкой на
//! главном (`turnover::drifted`): недоплату за прошлый квартал иначе увидел
//! бы только тот, кто сам перелистнёт. Эта карточка стоит над обычной, а не
//! вместо неё: квартал к уплате не должен пропасть с главного экрана.
//!
//! Карточка и экран — частью wasm книги (`ledger::book_part`): расчёт
//! и разбор файла правил в главном wasm стоили рабочему экрану на телефоне
//! 0,27 с (2,72 → 2,99 с, замер 0.0.47 — docs/measurements.md). В главном
//! — только оболочки: карточка грузит часть, когда в базе есть данные,
//! экран — с первого показа (`split::screen`), а книгу и снимки закрытых
//! кварталов читает сама часть (`Sources::watch`).
//!
//! Число налога — расчёт, а не пример, но расчёт по прочтению закона:
//! экран говорит «сверьте с бухгалтером» и называет всё, чего расчёту не
//! хватило (Правило 6).
//!
//! С экрана налога кнопка ведёт к числам для расчёта (`ui/report.rs`,
//! задача 24), и квартал у двух экранов один ([`shown`]).

use std::sync::Arc;

mod board;

use kvartik_core::i18n::{self, Key, Lang, fill, t};
use kvartik_core::model::activity::IncomeKind;
use kvartik_core::model::date::{Date, Quarter};
use kvartik_core::model::document::Document;
use kvartik_core::model::money::{Currency, Lumas, Money};
use kvartik_core::model::payroll::{Employee, Salary};
use kvartik_core::model::profile::{ProfileData, Related};
use kvartik_core::model::record::{RecordId, Timestamp};
use kvartik_core::release;
use kvartik_core::tax::annual::{self, Annual};
use kvartik_core::tax::closing::Closing;
use kvartik_core::tax::deadlines::{self, AfterRelated, Kind, Reminder, When};
use kvartik_core::tax::opening::{self, Opening};
use kvartik_core::tax::paid::{Paid, PaidError, Payment};
use kvartik_core::tax::report;
use kvartik_core::tax::rules::{self, Percent};
use kvartik_core::tax::steps::{self, Outcome, Paperwork};
use kvartik_core::tax::turnover::{
    self, Books, Leaving, Line, NotYet, QuarterTax, Regime, kind_key,
};
use leptos::prelude::*;

use super::about::AboutPage;
use super::annual::{AnnualCard, AnnualEntry, AnnualPage};
use super::assistant::{AssistantEntry, AssistantFrame};
use super::backup::{AutoCards, BackupChip, Backups};
use super::deadlines::{ApplicationCard, DeadlineReminder, DeadlinesEntry, DeadlinesPage};
use super::documents::{DocLinks, Documents, SettlementReminder, documents_count, title};
use super::form::{FieldError, Forms};
use super::icon::{Icon, icon};
use super::ledger::{Operations, tax_part};
use super::license::{LicenseCard, LicensePage, Licenses, RenewDialog};
use super::opening::OpeningEntry;
use super::payroll::{self, PayrollEntry};
use super::profile::Profiles;
use super::pwa::CarryCard;
use super::report::ReportPage;
use super::route::{Router, Screen};
use super::split::screen;
use super::storage::error_key;
use super::{Base, tr};
use crate::platform::clock;
use crate::platform::pwa::Browser;
use crate::store::device::Device;
use crate::store::{Store, StoreError, Writes};

/// Квартал, когда часы без даты.
const FALLBACK_QUARTER: Quarter = match Quarter::new(2026, 1) {
    Some(quarter) => quarter,
    None => panic!("первый квартал 2026 года существует"),
};

/// Закрытые кварталы — снимки (`tax::closing`) — и перенос с кварталов до
/// программы (`tax::opening`), одни на окно: цепочка переноса начинается с них.
/// И отметки уплаты кварталов (`tax::paid`, задача 140): их читают сроки
/// и шаг 4 закрытия, а живут они рядом со снимками. И работники с зарплатами
/// месяцев (`model::payroll`, задача 148, этап 5б): их сроки — в том же
/// списке сроков, а экран зарплаты (`ui/payroll.rs`) — в той же части книги.
#[derive(Clone, Copy)]
pub struct Closings {
    state: RwSignal<State>,
    /// Следит ли уже кто-то за базой (`watch`).
    watched: StoredValue<bool>,
}

/// Где снимки.
#[derive(Clone, PartialEq, Debug)]
enum State {
    Loading,
    /// Прочитаны — все, включая открытые снова и снятые, — снимки, перенос
    /// и отметки уплаты, и сколько каждых не читается.
    Ready {
        closings: Arc<Vec<Closing>>,
        openings: Arc<Vec<Opening>>,
        paid: Arc<Vec<Paid>>,
        employees: Arc<Vec<Employee>>,
        salaries: Arc<Vec<Salary>>,
        unreadable: usize,
        unreadable_openings: usize,
        unreadable_paid: usize,
        /// Сколько записей работников и зарплат не читается.
        unreadable_payroll: usize,
    },
    Failed(StoreError),
}

impl Closings {
    pub fn new() -> Self {
        Self {
            state: RwSignal::new(State::Loading),
            watched: StoredValue::new(false),
        }
    }

    /// Читать снимки, когда база открылась и когда её заменило
    /// восстановление из копии. Зовут карточка и экран налога, а следит тот,
    /// кто позвал первым: он живёт до конца окна.
    fn watch(&self, base: Base) {
        if self.watched.get_value() {
            return;
        }
        self.watched.set_value(true);
        let closings = *self;
        Effect::watch(
            move || (base.is_open(), base.replacements()),
            move |(open, _), _, _| {
                if !*open {
                    return;
                }
                if let Some(store) = base.get() {
                    leptos::task::spawn_local(async move { closings.load(&store).await });
                }
            },
            true,
        );
    }

    /// Прочитать снимки, перенос, отметки уплаты, работников и зарплаты.
    pub(super) async fn load(&self, store: &Store) {
        let read = async {
            let tx = store.read()?;
            let closings = tx.list::<Closing>().await?;
            let openings = tx.list::<Opening>().await?;
            let paid = tx.list::<Paid>().await?;
            let employees = tx.list::<Employee>().await?;
            let salaries = tx.list::<Salary>().await?;
            Ok::<_, StoreError>((closings, openings, paid, employees, salaries))
        };
        self.state.set(match read.await {
            Ok((closings, openings, paid, employees, salaries)) => State::Ready {
                closings: Arc::new(closings.records),
                openings: Arc::new(openings.records),
                paid: Arc::new(paid.records),
                employees: Arc::new(employees.records),
                salaries: Arc::new(salaries.records),
                unreadable: closings.unreadable,
                unreadable_openings: openings.unreadable,
                unreadable_paid: paid.unreadable,
                unreadable_payroll: employees.unreadable + salaries.unreadable,
            },
            Err(error) => State::Failed(error),
        });
    }

    /// Записанный работник — на место прежнего или в конец списка.
    pub(super) fn put_employee(&self, employee: Employee) {
        self.state.update(|state| {
            if let State::Ready { employees, .. } = state {
                let list = Arc::make_mut(employees);
                match list.iter_mut().find(|known| known.id() == employee.id()) {
                    Some(known) => *known = employee,
                    None => list.push(employee),
                }
            }
        });
    }

    /// Записанные зарплаты — на место прежних или в конец списка.
    pub(super) fn put_salaries(&self, changed: Vec<Salary>) {
        self.state.update(|state| {
            if let State::Ready { salaries, .. } = state {
                let list = Arc::make_mut(salaries);
                for salary in changed {
                    match list.iter_mut().find(|known| known.id() == salary.id()) {
                        Some(known) => *known = salary,
                        None => list.push(salary),
                    }
                }
            }
        });
    }

    /// Что-то, посчитанное по работникам, зарплатам и числу нечитаемых;
    /// `None` — ещё читаются или не прочитались. Отслеживаемое.
    pub(super) fn with_payroll<T>(
        &self,
        read: impl FnOnce(&[Employee], &[Salary], usize) -> T,
    ) -> Option<T> {
        self.state.with(|state| match state {
            State::Ready {
                employees,
                salaries,
                unreadable_payroll,
                ..
            } => Some(read(employees, salaries, *unreadable_payroll)),
            State::Loading | State::Failed(_) => None,
        })
    }

    /// Записанный снимок — на место прежнего или в конец списка.
    fn put(&self, closing: Closing) {
        self.state.update(|state| {
            if let State::Ready { closings, .. } = state {
                let list = Arc::make_mut(closings);
                match list.iter_mut().find(|known| known.id() == closing.id()) {
                    Some(known) => *known = closing,
                    None => list.push(closing),
                }
            }
        });
    }

    /// Записанный перенос — на место прежнего или в конец списка.
    pub(super) fn put_opening(&self, opening: Opening) {
        self.state.update(|state| {
            if let State::Ready { openings, .. } = state {
                let list = Arc::make_mut(openings);
                match list.iter_mut().find(|known| known.id() == opening.id()) {
                    Some(known) => *known = opening,
                    None => list.push(opening),
                }
            }
        });
    }

    /// Записанная отметка уплаты — на место прежней или в конец списка.
    fn put_paid(&self, paid: Paid) {
        self.state.update(|state| {
            if let State::Ready { paid: list, .. } = state {
                let list = Arc::make_mut(list);
                match list.iter_mut().find(|known| known.id() == paid.id()) {
                    Some(known) => *known = paid,
                    None => list.push(paid),
                }
            }
        });
    }

    /// Сколько отметок уплаты не читается — отслеживаемое.
    pub(super) fn unreadable_paid(&self) -> usize {
        self.state.with(|state| match state {
            State::Ready {
                unreadable_paid, ..
            } => *unreadable_paid,
            State::Loading | State::Failed(_) => 0,
        })
    }

    /// Сколько записей переноса не читается — отслеживаемое.
    pub(super) fn unreadable_openings(&self) -> usize {
        self.state.with(|state| match state {
            State::Ready {
                unreadable_openings,
                ..
            } => *unreadable_openings,
            State::Loading | State::Failed(_) => 0,
        })
    }

    /// Почему снимки не прочитались — отслеживаемое.
    fn failure(&self) -> Option<StoreError> {
        self.state.with(|state| match state {
            State::Failed(error) => Some(*error),
            State::Loading | State::Ready { .. } => None,
        })
    }

    /// Что-то, посчитанное по снимкам, переносу и отметкам уплаты, и числу
    /// нечитаемых снимков; пока их нет — значение по умолчанию.
    /// Отслеживаемое.
    pub(super) fn with<T: Default>(
        &self,
        read: impl FnOnce(&[Closing], &[Opening], &[Paid], usize) -> T,
    ) -> T {
        self.state.with(|state| match state {
            State::Ready {
                closings,
                openings,
                paid,
                unreadable,
                ..
            } => read(closings, openings, paid, *unreadable),
            State::Loading | State::Failed(_) => T::default(),
        })
    }
}

/// Откуда окно берёт расчёт: документы, книга, профиль и снимки.
#[derive(Clone, Copy)]
pub struct Sources {
    pub documents: Documents,
    pub operations: Operations,
    pub profiles: Profiles,
    pub closings: Closings,
}

impl Sources {
    /// Книгу и снимки — читать (`Operations::watch`, `Closings::watch`).
    pub(super) fn watch(&self, base: Base) {
        self.operations.watch(base);
        self.closings.watch(base);
    }

    /// Почему расчёта не будет: документы, профиль, книга или снимки не
    /// прочитались. Отслеживаемое.
    pub(super) fn failure(&self) -> Option<StoreError> {
        self.documents
            .failure()
            .or_else(|| self.profiles.failure())
            .or_else(|| self.operations.failure())
            .or_else(|| self.closings.failure())
    }

    /// Расчёт по всей книге — отслеживаемое; `None` — что-то ещё читается
    /// или не прочиталось: неполные данные дали бы неверное число.
    pub(super) fn with_books<T>(&self, read: impl FnOnce(Books<'_>) -> T) -> Option<T> {
        let Self {
            documents,
            operations,
            profiles,
            closings,
        } = *self;
        documents.with(|documents, _, documents_unreadable| {
            operations.with(|operations, operations_unreadable| {
                profiles.with(|profile| {
                    closings.with(|closings, openings, paid, _| {
                        self.closings
                            .with_payroll(|employees, salaries, payroll_unreadable| {
                                read(Books {
                                    documents,
                                    operations,
                                    profile,
                                    closings,
                                    openings,
                                    paid,
                                    employees,
                                    salaries,
                                    payroll_unreadable,
                                    unreadable: documents_unreadable + operations_unreadable,
                                })
                            })
                    })
                })
            })
        })
    }

    /// Налог квартала — отслеживаемое; `None` — как у [`Self::with_books`].
    pub(super) fn quarter(&self, quarter: Quarter) -> Option<QuarterTax> {
        self.with_books(|books| turnover::quarter(books, quarter))
    }

    /// Снимок квартала, если он закрыт. Отслеживаемое.
    pub(super) fn closing(&self, quarter: Quarter) -> Option<Closing> {
        self.closings
            .with(|closings, _, _, _| Closing::current(closings, quarter).cloned())
    }

    /// Налоги живых снимков квартала, закрытого на двух устройствах разными
    /// расчётами (задача 174, `Closing::differing`): пусто — снимок один или
    /// числа те же. Отслеживаемое.
    pub(super) fn closed_twice(&self, quarter: Quarter) -> Vec<i64> {
        self.closings
            .with(|closings, _, _, _| {
                Some(
                    Closing::differing(closings, quarter)
                        .into_iter()
                        .map(|closing| closing.data().tax)
                        .collect(),
                )
            })
            .unwrap_or_default()
    }

    /// Счета с актами больше их суммы (задача 174, `Document::over_acted`),
    /// у которых хоть один акт оказан в квартале `quarter`, — названием
    /// и переизбытком: доход квартала по ним больше суммы счёта. Отслеживаемое.
    pub(super) fn over_acted(&self, quarter: Quarter) -> Vec<(Document, Money)> {
        self.documents.with(|documents, _, _| {
            Document::over_acted(documents)
                .into_iter()
                .filter(|(invoice, _)| {
                    invoice.acts(documents).any(|act| {
                        let day = act.data().service_date;
                        quarter.first_day() <= day && day <= quarter.last_day()
                    })
                })
                .map(|(invoice, over)| (invoice.clone(), over))
                .collect()
        })
    }

    /// Черновики, выпущенные дважды (задача 174, `Document::issued_twice`),
    /// у которых хоть один выпуск оказан в квартале `quarter`: доход квартала
    /// по ним может быть посчитан неверно, пока лишний не аннулирован.
    /// Отслеживаемое.
    pub(super) fn issued_twice(&self, quarter: Quarter) -> Vec<Vec<Document>> {
        self.documents.with(|documents, _, _| {
            Document::issued_twice(documents)
                .into_iter()
                .filter(|group| {
                    group.iter().any(|document| {
                        let day = document.data().service_date;
                        quarter.first_day() <= day && day <= quarter.last_day()
                    })
                })
                .map(|group| group.into_iter().cloned().collect())
                .collect()
        })
    }

    /// Перенос на начало квартала, если его указали. Отслеживаемое.
    pub(super) fn opening(&self, quarter: Quarter) -> Option<Opening> {
        self.closings
            .with(|_, openings, _, _| Opening::current(openings, quarter).cloned())
    }

    /// Уплата квартала по отметке и снимкам (задачи 140 и 149): отметка,
    /// после которой квартал закрыли снова с налогом больше, его не покрывает.
    /// Пока отметки читаются — не отмечена, как было с `Option<Paid>` до
    /// задачи 149. Отслеживаемое.
    pub(super) fn payment(&self, quarter: Quarter) -> Payment {
        self.closings
            .with(|closings, _, paid, _| Some(Payment::of(paid, closings, quarter)))
            .unwrap_or(Payment::Unmarked)
    }

    /// Первый закрытый квартал, чей расчёт разошёлся со снимком, и снимок —
    /// отслеживаемое; `None` — такого нет, данные ещё читаются или часы без
    /// даты.
    fn drifted(&self, today: Option<Date>) -> Option<(QuarterTax, Closing)> {
        let today = today?;
        self.with_books(|books| {
            turnover::drifted(books, today).map(|(tax, closing)| (tax, closing.clone()))
        })
        .flatten()
    }

    /// Закрытые кварталы с `first` по `last` с их расчётом — для выгрузки
    /// (`ui/ledger/export.rs`, задача 83). Отслеживаемое; `None` — документы,
    /// книга, профиль или снимки ещё читаются или не прочитались, или часы
    /// без даты: пустой список читался бы «закрытых кварталов нет» (ревью
    /// задачи 83).
    pub(super) fn closed_in(
        &self,
        today: Option<Date>,
        first: Quarter,
        last: Quarter,
    ) -> Option<Vec<(QuarterTax, Closing)>> {
        let today = today?;
        self.with_books(|books| {
            turnover::closed_in(books, today, first..=last)
                .into_iter()
                .map(|(tax, closing)| (tax, closing.clone()))
                .collect()
        })
    }

    /// Годовые платежи года — отслеживаемое; `None` — как у
    /// [`Self::with_books`].
    pub(super) fn annual(&self, year: u16) -> Option<Annual> {
        self.with_books(|books| annual::year(books, year))
    }
}

/// Код строки налога для `value` у `<option>` — как в данных.
pub(super) const fn kind_code(kind: IncomeKind) -> &'static str {
    match kind {
        IncomeKind::Trade => "trade",
        IncomeKind::Recyclables => "recyclables",
        IncomeKind::Newspapers => "newspapers",
        IncomeKind::Production => "production",
        IncomeKind::Rent => "rent",
        IncomeKind::Catering => "catering",
        IncomeKind::CateringOther => "catering_other",
        IncomeKind::HighTech => "high_tech",
        IncomeKind::Assets => "assets",
        IncomeKind::Other => "other",
    }
}

/// Строка налога со ставкой на день `on` — для списка выбора: «Прочая
/// деятельность — 10 %». Правила на этот день нет — только слова.
pub(super) fn kind_label(lang: Lang, kind: IncomeKind, on: Option<Date>) -> String {
    let name = t(lang, kind_key(kind));
    match on.and_then(|on| turnover::rate(kind, on)) {
        Some(rule) => fill(
            t(lang, Key::KindWithRate),
            &[name, &percent(lang, rule.rate)],
        ),
        None => name.to_owned(),
    }
}

/// Процент по правилам языка.
pub(super) fn percent(lang: Lang, value: Percent) -> String {
    i18n::percent(lang, i64::from(value.hundredths()))
}

/// Сумма налога — драмы.
pub(super) fn drams(lang: Lang, drams: i64) -> String {
    i18n::money(lang, Money::new(drams, Currency::Amd))
}

/// Есть ли о квартале что сказать: налог, пропуск или уход с режима. О
/// квартале до регистрации ИП — нечего: расчёта за него нет, и «к уплате»
/// на главном было бы неправдой.
fn has_news(tax: &QuarterTax) -> bool {
    tax.not_yet.is_none()
        && (!tax.lines.is_empty() || !tax.gaps.is_empty() || tax.regime != Regime::Turnover)
}

/// Квартал на карточке налога главного экрана.
#[derive(Clone, PartialEq, Debug)]
struct Shown {
    tax: QuarterTax,
    /// Прошлый квартал к уплате.
    due: bool,
    /// Оборот этого года у порога (задача 141) — по текущему кварталу,
    /// и когда на карточке прошлый: порог — о годе, который идёт.
    near: Option<Near>,
}

/// Какой квартал показать сразу и к уплате ли он: прошлый — пока он не
/// закрыт и о нём есть что сказать (его расчёт подают в этом месяце),
/// иначе — текущий. `None` — данные читаются или сказать нечего. Квартал
/// микропредприятия к уплате не бывает: расчёта за него не подают, налога
/// нет, и закрывать его не нужно (задача 100); а ушедшему с режима — как
/// ушедшему с налога с оборота: «с бухгалтером».
fn shown_quarter(sources: Sources, today: Date) -> Option<Shown> {
    let current = today.quarter();
    let now = sources.quarter(current)?;
    let near = Near::of(&now);
    if let Some(previous) = current.previous()
        && sources.closing(previous).is_none()
    {
        let tax = sources.quarter(previous)?;
        if has_news(&tax) && tax.regime != Regime::Micro {
            return Some(Shown {
                tax,
                due: true,
                near,
            });
        }
    }
    has_news(&now).then_some(Shown {
        tax: now,
        due: false,
        near,
    })
}

/// Главный экран: квартал карточки налога и напоминания о сроках — одним
/// расчётом на обе карточки. Срок квартала к уплате говорит карточка налога
/// («к уплате до …» и насколько он близок), а напоминание его не повторяет
/// (задача 141, решение человека 2026-12-02): иначе в последние дни до срока
/// и после него об одном сроке говорили бы две карточки подряд.
#[derive(Clone, Copy)]
pub(super) struct Home {
    shown: Memo<Option<Shown>>,
    /// Напоминания дня; `None` — данные читаются или часы без даты.
    reminders: Memo<Option<Vec<Reminder>>>,
}

impl Home {
    fn new(ctx: Ctx) -> Self {
        let Ctx {
            sources,
            base,
            today,
            ..
        } = ctx;
        sources.watch(base);
        Self {
            shown: Memo::new(move |_| today.and_then(|today| shown_quarter(sources, today))),
            reminders: Memo::new(move |_| {
                let today = today?;
                sources.with_books(|books| deadlines::reminders(books, today))
            }),
        }
    }

    /// Напоминания, кроме срока квартала, который к уплате на карточке
    /// налога, — отслеживаемое; `None` — данные читаются.
    pub(super) fn reminders(&self) -> Option<Vec<Reminder>> {
        let card = self.shown.with(|shown| {
            shown
                .as_ref()
                .filter(|shown| shown.due)
                .map(|shown| shown.tax.quarter)
        });
        self.reminders.with(|reminders| {
            reminders.as_ref().map(|reminders| {
                reminders
                    .iter()
                    .filter(|reminder| !on_card(reminder, card))
                    .copied()
                    .collect()
            })
        })
    }

    /// Насколько близок срок квартала `quarter` к уплате на карточке, если
    /// о нём пора напомнить, — отслеживаемое.
    fn when(&self, quarter: Quarter) -> Option<When> {
        self.reminders.with(|reminders| {
            reminders
                .iter()
                .flatten()
                .find(|reminder| on_card(reminder, Some(quarter)))
                .map(|reminder| reminder.when)
        })
    }
}

/// Срок ли это квартала `card`, к уплате на карточке налога.
fn on_card(reminder: &Reminder, card: Option<Quarter>) -> bool {
    matches!(reminder.deadline.kind, Kind::Turnover(quarter) if Some(quarter) == card)
}

/// Оборот года у порога (`QuarterTax::near_threshold`, задача 141).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Near {
    year: u16,
    turnover: i64,
    threshold: i64,
    /// Порог микропредпринимательства (задача 100).
    micro: bool,
}

impl Near {
    fn of(tax: &QuarterTax) -> Option<Self> {
        let threshold = tax.threshold.filter(|_| tax.near_threshold())?;
        Some(Self {
            year: tax.quarter.year(),
            turnover: tax.year_turnover,
            threshold,
            micro: tax.regime == Regime::Micro,
        })
    }

    /// На экране налога — с тем, что будет за порогом, словами
    /// предупреждения об уходе с режима (`Alert::Left`).
    fn text(self, lang: Lang) -> String {
        let key = if self.micro {
            Key::TaxMicroThresholdNear
        } else {
            Key::TaxThresholdNear
        };
        fill(
            t(lang, key),
            &[
                &self.year.to_string(),
                &drams(lang, self.turnover),
                &share(lang, self.turnover, self.threshold),
                &drams(lang, self.threshold),
            ],
        )
    }

    /// Строкой на карточке главного.
    fn short(self, lang: Lang) -> String {
        fill(
            t(lang, Key::TaxThresholdNearShort),
            &[
                &share(lang, self.turnover, self.threshold),
                &drams(lang, self.threshold),
            ],
        )
    }
}

/// Доля порога целыми процентами, с отбросом: «99 %» у 114,9 млн не обещает
/// лишнего.
fn share_percent(turnover: i64, threshold: i64) -> i64 {
    let share = i128::from(turnover) * 100 / i128::from(threshold.max(1));
    i64::try_from(share).unwrap_or(i64::MAX)
}

/// Доля порога словами языка.
fn share(lang: Lang, turnover: i64, threshold: i64) -> String {
    i18n::percent(lang, share_percent(turnover, threshold).saturating_mul(100))
}

/// Насколько близок срок квартала на карточке, где день уже сказан
/// «к уплате до …».
fn due_words(lang: Lang, when: When) -> String {
    match when {
        When::Overdue => t(lang, Key::TaxDueOverdue).to_owned(),
        // Квартала, закрытого до отметок уплаты, на карточке «к уплате» нет:
        // закрытый на ней не стоит (`shown_quarter`). Слова — те же, что
        // у напоминания.
        When::Unmarked => t(lang, Key::RemindUnmarked).to_owned(),
        When::Today => t(lang, Key::RemindToday).to_owned(),
        When::Tomorrow => t(lang, Key::RemindTomorrow).to_owned(),
        When::In(days) => {
            let count = fill(
                i18n::plural(
                    lang,
                    u64::from(days.unsigned_abs()),
                    Key::DaysOne,
                    Key::DaysFew,
                    Key::DaysMany,
                ),
                &[&i18n::integer(lang, i64::from(days))],
            );
            fill(t(lang, Key::TaxDueIn), &[&count])
        }
    }
}

/// Что сказать под суммой на карточке.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Note {
    /// С этого дня — общий режим.
    Left(Date),
    /// С этого дня — не микропредприятие (задача 100).
    LeftMicro(Date),
    /// Посчитано не всё.
    Partial,
    /// Квартал к уплате: подали расчёт — закройте.
    Close,
}

impl Note {
    fn of(tax: &QuarterTax, due: bool) -> Option<Self> {
        if let Regime::Left { from, why } = tax.regime {
            return Some(if why.micro() {
                Self::LeftMicro(from)
            } else {
                Self::Left(from)
            });
        }
        if !tax.complete() {
            return Some(Self::Partial);
        }
        due.then_some(Self::Close)
    }

    fn text(self, lang: Lang) -> String {
        match self {
            Self::Left(from) => fill(t(lang, Key::TaxLeftShort), &[&i18n::date(lang, from)]),
            Self::LeftMicro(from) => {
                fill(t(lang, Key::TaxLeftMicroShort), &[&i18n::date(lang, from)])
            }
            Self::Partial => t(lang, Key::TaxPartial).to_owned(),
            Self::Close => t(lang, Key::TaxCloseReminder).to_owned(),
        }
    }
}

/// Карточки налога квартала и годовых
/// платежей (`ui/annual.rs`) на главном экране и напоминания о сроках
/// и о расчётных документах ՊԵԿ (`ui/deadlines.rs`, `ui/documents/`) —
/// из части книги, где считается налог и разобран файл правил. Часть грузится, когда в базе есть данные: на пустой
/// карточке сказать нечего, и первый заход её не качает. Пока часть
/// грузится или если не загрузилась — карточек нет: о сбое скажет экран
/// налога, а налог открывается и вкладкой. Там же — карточки автокопии
/// (`ui/backup/`, задача 29): с ними часть её и запускает.
#[component]
pub fn TaxCard(ctx: Ctx) -> impl IntoView {
    let wanted = Memo::new(move |_| ctx.backups.has_data());
    move || {
        wanted
            .get()
            .then(|| Suspend::new(super::split::dressed(Box::pin(tax_part(ctx, Part::Card)))))
    }
}

/// Карточка: квартал, налог к уплате или пока набежавший — и что не так.
/// Вся карточка — ссылка на экран налога, а под ней, когда числа для расчёта
/// есть, — ссылка на них (задача 132): ссылка в ссылке — неверный HTML. Пока
/// данные читаются или сказать нечего — карточки нет: ноль без дохода
/// выглядел бы расчётом. У оборота года у порога — строка о нём (задача 141).
/// Срок квартала — день, насколько он близок, и перенос — с этапа 2 задачи
/// 168 на соседней карточке «До срока» (`board::DeadlineStat`, стр. 12
/// дизайна), а не здесь: один срок — одна карточка (решение человека
/// 2026-12-02), а напоминание над карточками его по-прежнему не повторяет
/// (`Home`).
#[component]
fn Card(ctx: Ctx, home: Home) -> impl IntoView {
    let Ctx { lang, sources, .. } = ctx;
    move || {
        home.shown.get().map(|Shown { tax, due, near }| {
            let quarter = tax.quarter;
            // Год микропредпринимательства (задача 100): налога нет, и на
            // карточке — оборот года, по которому кончается режим.
            let micro = tax.micro();
            // Квартал целиком вне налога с оборота — оборот прошлого года
            // больше порога или взаимосвязанные лица ՍՊԸ (задача 148, этап 2):
            // налог считает бухгалтер, и «0 ֏ к уплате» было бы неправдой
            // (Правило 6) — суммы нет, а почему — в строке под ней.
            let outside = !micro
                && matches!(tax.regime, Regime::Left { from, .. } if from <= quarter.first_day());
            let sum = (!outside).then_some(if micro { tax.year_turnover } else { tax.tax });
            let note = Note::of(&tax, due);
            let chosen = ctx.quarter;
            let label = if tax.regime == Regime::Micro {
                Key::TaxMicroTurnover
            } else if micro {
                Key::TaxYearTurnover
            } else if due {
                Key::TaxToPay
            } else {
                Key::TaxSoFar
            };
            // Числа для расчёта — то же условие, что у кнопки на экране налога.
            let numbers = report::report(&tax, sources.closing(quarter).as_ref()).is_ok();
            // Квартал к уплате, а уплата уже отмечена (задача 140): заплатить
            // можно до подачи — «к уплате» без этих слов было бы неправдой.
            let payment = sources.payment(quarter);
            let paid = payment.day().filter(|_| due && payment.covered());
            view! {
                <a class="hero-card" data-tilt="" href=Screen::Tax.href() on:click=move |_| chosen.set(Some(quarter))>
                    <span class="hero-meta">{move || i18n::quarter(lang.get(), quarter)}</span>
                    <span class="hero-label">{icon(Icon::Percent)}{tr(lang, label)}</span>
                    {sum.map(|sum| view! { <span class="hero-sum">{move || drams(lang.get(), sum)}</span> })}
                    {(tax.regime == Regime::Micro && note.is_none()).then(|| view! { <span class="hero-note">{tr(lang, Key::TaxMicroNone)}</span> })}
                    {paid.map(|day| view! {
                        <span class="hero-note">{move || {
                            let lang = lang.get();
                            fill(t(lang, Key::TaxPaidMarked), &[&i18n::date(lang, day)])
                        }}</span>
                    })}
                    {note.map(|note| view! { <span class="hero-note">{move || note.text(lang.get())}</span> })}
                    {near.map(|near| view! { <span class="hero-note reminder">{move || near.short(lang.get())}</span> })}
                </a>
                {numbers.then(|| view! {
                    <a class="button link hero-numbers" href=Screen::Report.href() on:click=move |_| chosen.set(Some(quarter))>
                        <span class="label">{tr(lang, Key::ReportTitle)}</span>
                    </a>
                })}
            }
        })
    }
}

/// Карточка над обычной: закрытый квартал, чей расчёт разошёлся со снимком, —
/// налог сейчас и в снимке. Ведёт на экран этого квартала, где сказано, что
/// делать. Нет такого квартала — карточки нет. Суммы сейчас может и не быть:
/// с ухода с режима налог считает бухгалтер, и ноль был бы неправдой.
#[component]
fn DriftCard(ctx: Ctx) -> impl IntoView {
    let Ctx {
        lang,
        sources,
        today,
        ..
    } = ctx;
    let drifted = Memo::new(move |_| sources.drifted(today));
    move || {
        drifted.get().map(|(tax, closing)| {
            let quarter = tax.quarter;
            let (now, before) = (tax.known(), closing.data().tax);
            let note = Note::of(&tax, false);
            let chosen = ctx.quarter;
            view! {
                <a class="hero-card" data-tilt="" href=Screen::Tax.href() on:click=move |_| chosen.set(Some(quarter))>
                    <span class="hero-meta">{move || i18n::quarter(lang.get(), quarter)}</span>
                    <span class="hero-label">{tr(lang, Key::TaxDrift)}</span>
                    {now.map(|now| view! { <span class="hero-sum">{move || drams(lang.get(), now)}</span> })}
                    <span class="hero-note">{move || {
                        let lang = lang.get();
                        if now == Some(before) {
                            t(lang, Key::TaxDriftSameTax).to_owned()
                        } else {
                            fill(t(lang, Key::TaxDriftBefore), &[&drams(lang, before)])
                        }
                    }}</span>
                    {note.map(|note| view! { <span class="hero-note">{move || note.text(lang.get())}</span> })}
                </a>
            }
        })
    }
}

/// Что нужно карточке и экранам налога и годовых платежей из окна — одно
/// на окно.
#[derive(Clone, Copy)]
pub struct Ctx {
    pub(super) lang: ReadSignal<Lang>,
    pub(super) sources: Sources,
    pub(super) base: Base,
    pub(super) backups: Backups,
    /// Ключи лицензии: числа для расчёта открыты по сроку (задача 25),
    /// а экран лицензии — в той же части.
    pub(super) licenses: Licenses,
    /// Начатое на экранах — поле ключа лицензии — ждёт новая версия.
    pub(super) forms: Forms,
    /// Сегодня — один раз (Архитектура, «Время — параметр»).
    pub(super) today: Option<Date>,
    /// Квартал экранов налога и чисел для расчёта — один на оба
    /// ([`shown`]); `None` — ещё не выбран.
    pub(super) quarter: RwSignal<Option<Quarter>>,
}

impl Ctx {
    pub fn new(
        lang: ReadSignal<Lang>,
        sources: Sources,
        base: Base,
        backups: Backups,
        licenses: Licenses,
        forms: Forms,
    ) -> Self {
        Self {
            lang,
            sources,
            base,
            backups,
            licenses,
            forms,
            today: clock::today(),
            quarter: RwSignal::new(None),
        }
    }
}

/// Квартал экранов налога и чисел для расчёта — один на оба: числа
/// открывают с экрана налога на том же квартале, а «Назад» возвращает на
/// него. Сразу — закрытый, чей расчёт разошёлся со снимком, иначе тот же, что
/// на карточке главного экрана, и выбирается один раз, когда данные
/// прочитаны: закрыли его — экран остаётся на нём, а не уходит к следующему
/// вслед за карточкой. Нажатая карточка открывает свой квартал сама.
pub(super) fn shown(ctx: Ctx) -> Memo<Quarter> {
    let chosen = ctx.quarter;
    Effect::new(move |_| {
        if chosen.get_untracked().is_some() {
            return;
        }
        let drifted = ctx.sources.drifted(ctx.today).map(|(tax, _)| tax);
        let first = drifted.or_else(|| {
            ctx.today
                .and_then(|today| shown_quarter(ctx.sources, today))
                .map(|shown| shown.tax)
        });
        if let Some(tax) = first {
            chosen.set(Some(tax.quarter));
        }
    });
    Memo::new(move |_| {
        chosen
            .get()
            .unwrap_or_else(|| ctx.today.map_or(FALLBACK_QUARTER, Date::quarter))
    })
}

/// Квартал стрелками — на экранах налога и чисел для расчёта.
#[component]
pub(super) fn QuarterBar(ctx: Ctx, quarter: Memo<Quarter>) -> impl IntoView {
    let lang = ctx.lang;
    let step = move |next: bool| {
        let now = quarter.get_untracked();
        if let Some(moved) = if next { now.next() } else { now.previous() } {
            ctx.quarter.set(Some(moved));
        }
    };
    view! {
        <div class="quarter-bar">
            <button
                type="button"
                class="round"
                aria-label=move || t(lang.get(), Key::LedgerPrevQuarter)
                on:click=move |_| step(false)
            >
                {icon(Icon::Back)}
            </button>
            <p class="quarter-name" aria-live="polite">{move || i18n::quarter(lang.get(), quarter.get())}</p>
            <button
                type="button"
                class="round"
                aria-label=move || t(lang.get(), Key::LedgerNextQuarter)
                on:click=move |_| step(true)
            >
                {icon(Icon::Forward)}
            </button>
        </div>
    }
}

/// Экран налога на языке окна: заголовок — сразу, остальное — частью wasm
/// с первого показа (`split::screen`).
#[component]
pub fn TaxScreen(ctx: Ctx, router: Router) -> impl IntoView {
    let Ctx { lang, backups, .. } = ctx;
    view! {
        <h1 tabindex="-1">{tr(lang, Key::TaxTitle)}</h1>
        <BackupChip lang backups nudge=true />
        {screen(lang, router, Screen::Tax, move || tax_part(ctx, Part::Screen(router)))}
    }
}

/// Что рисует налог в части книги.
#[derive(Clone, Copy)]
pub(super) enum Part {
    /// Карточки главного экрана: напоминания о сроках и о расчётных
    /// документах, разошедшийся закрытый квартал, налог квартала и годовые
    /// платежи.
    Card,
    /// Содержимое экрана налога: роутер — чтобы перечитать шаг 2 закрытия
    /// квартала, когда человек вернулся с экрана чисел (задача 136).
    Screen(Router),
    /// Содержимое экрана годовых платежей (`ui/annual.rs`, задача 20).
    Annual,
    /// Содержимое экрана сроков (`ui/deadlines.rs`, задача 21).
    Deadlines,
    /// Содержимое экрана чисел для расчёта (`ui/report.rs`, задача 24).
    Report,
    /// Содержимое экрана зарплаты (`ui/payroll.rs`, задача 148, этап 5б).
    Payroll,
    /// Содержимое экрана лицензии (`ui/license.rs`, задача 25).
    License,
    /// Содержимое экрана «О программе» (`ui/about.rs`, задача 31).
    About,
    /// Содержимое экрана ИИ-помощника (`ui/assistant.rs`, задача 102):
    /// разговор держит новую версию, пока экран на виду, — по адресу.
    Assistant(Router),
}

/// Карточки или экран — зовёт часть книги (`ledger::book_part`). Годовые
/// платежи и числа для расчёта — в той же части: они считаются из книги
/// и профиля, а своя часть делила бы с налогом почти весь код (CLAUDE.md,
/// Правило 6). Лицензия — тоже: числа для расчёта открывает её срок, а
/// карточку на главном часть книги грузит и так. И «О программе»: правила
/// и срок лицензии у неё — отсюда.
pub(super) fn content(ctx: Ctx, part: Part) -> AnyView {
    match part {
        // Перенос данных вкладки в установленную программу (задача 124) —
        // первым: без него в программе с экрана «Домой» их не будет.
        Part::Card => {
            let home = Home::new(ctx);
            view! {
                <CarryCard lang=ctx.lang browser=Browser::detect() />
                <AutoCards lang=ctx.lang backups=ctx.backups />
                <LicenseCard ctx />
                <RenewDialog ctx />
                <ApplicationCard ctx />
                <DeadlineReminder ctx home />
                <SettlementReminder lang=ctx.lang documents=ctx.sources.documents today=ctx.today />
                <DriftCard ctx />
                // Четыре карточки с числами (стр. 12): на компьютере — в ряд,
                // на телефоне — по две (стр. 17).
                <div class="stats">
                    <div class="stat-tax">
                        <Card ctx home />
                    </div>
                    <board::IncomeStat ctx />
                    <board::UnpaidStat ctx />
                    <board::DeadlineStat ctx home />
                </div>
                <AnnualCard ctx />
                // График дохода и расхода и справа — налог по кварталам
                // и ближайшие сроки (стр. 12); на телефоне — одним столбцом.
                <div class="board">
                    <board::Chart ctx />
                    <div class="board-side">
                        <board::QuarterBars ctx />
                        <board::NextDeadlines ctx />
                    </div>
                </div>
            }
            .into_any()
        }
        Part::Screen(router) => view! { <TaxBody ctx router /> }.into_any(),
        Part::Annual => view! { <AnnualPage ctx /> }.into_any(),
        Part::Deadlines => view! { <DeadlinesPage ctx /> }.into_any(),
        Part::Report => view! { <ReportPage ctx /> }.into_any(),
        // Зарплата людям не видна (`payroll::PAYROLL_OPEN`): в сборке для них
        // экрана нет вовсе, и его код компилятор выбрасывает (Правило 1).
        Part::Payroll => payroll::page(ctx),
        Part::License => view! { <LicensePage ctx /> }.into_any(),
        Part::About => view! { <AboutPage ctx /> }.into_any(),
        Part::Assistant(router) => view! { <AssistantFrame ctx router /> }.into_any(),
    }
}

/// Закрыть квартал — записать снимок одной транзакцией.
async fn close(store: &Store, closing: &Closing) -> Result<(), StoreError> {
    let tx = store.write()?;
    let mut writes = Writes::default();
    writes.insert(closing);
    tx.commit(writes).await
}

/// Команда над записанным снимком: сам снимок и все снимки базы.
type Command = fn(&Closing, &[Closing], Timestamp) -> Option<Closing>;

/// Открыть квартал снова или вернуть снимок — снимки читаются и снимок
/// меняется в одной транзакции. `None` — его или квартал уже поменяли, или
/// снимок стёрли, в другой вкладке.
/// «Открыть снова» — все живые снимки квартала `quarter`, одной транзакцией
/// (задача 174): после слияния двух устройств, закрывших квартал, их два, и
/// помеченный один оставлял квартал закрытым снимком другого — он
/// открывался вторым нажатием. Пусто — открывать нечего: квартал открыли
/// в другой вкладке.
async fn reopen(store: &Store, quarter: Quarter) -> Result<Vec<Closing>, StoreError> {
    let tx = store.write()?;
    let closings = tx.list::<Closing>().await?.records;
    let now = clock::now();
    let mut writes = Writes::default();
    let mut reopened = Vec::new();
    for closing in Closing::live(&closings, quarter) {
        if let Some(marked) = closing.reopen(now) {
            writes.update(closing, &marked);
            reopened.push(marked);
        }
    }
    if !reopened.is_empty() {
        tx.commit(writes).await?;
    }
    Ok(reopened)
}

async fn apply(
    store: &Store,
    id: RecordId,
    command: Command,
) -> Result<Option<Closing>, StoreError> {
    let tx = store.write()?;
    let closings = tx.list::<Closing>().await?.records;
    let Some(closing) = closings.iter().find(|closing| closing.id() == id) else {
        return Ok(None);
    };
    let Some(changed) = command(closing, &closings, clock::now()) else {
        return Ok(None);
    };
    let mut writes = Writes::default();
    writes.update(closing, &changed);
    tx.commit(writes).await?;
    Ok(Some(changed))
}

/// Сообщение о сделанном — внизу, у кнопок закрытия, где нажимали (задача
/// 133). О закрытии сообщения нет: о нём говорит строка закрытого квартала
/// над карточкой, а «Квартал закрыт.» над ней повторяло её.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Notice {
    /// Открыт снова — с кнопкой «Вернуть» рядом.
    Reopened(RecordId),
    Restored,
}

/// Содержимое экрана: квартал стрелками, налог карточкой, что не так,
/// доход по месяцам, расчёт по строкам формы, числа для расчёта и закрытие
/// квартала.
#[component]
fn TaxBody(ctx: Ctx, router: Router) -> impl IntoView {
    let lang = ctx.lang;
    let sources = ctx.sources;
    sources.watch(ctx.base);
    let quarter = shown(ctx);
    let tax = Memo::new(move |_| sources.quarter(quarter.get()));
    let closing = Memo::new(move |_| sources.closing(quarter.get()));
    // Числа для расчёта есть — к ним кнопка, как в дизайне (экран 10).
    let numbers = Memo::new(move |_| {
        tax.with(|tax| {
            tax.as_ref().is_some_and(|tax| {
                closing.with(|closing| report::report(tax, closing.as_ref()).is_ok())
            })
        })
    });
    // Срок расчёта и налога квартала — пока он не закрыт (задача 21).
    let deadline = Memo::new(move |_| {
        sources
            .with_books(|books| deadlines::quarter_deadline(books, quarter.get()))
            .flatten()
    });
    let unreadable = Memo::new(move |_| sources.closings.with(|_, _, _, unreadable| unreadable));
    let unreadable_paid = Memo::new(move |_| sources.closings.unreadable_paid());
    // Уплата квартала (задачи 140 и 149) — шаг 4 и итог закрытого.
    let payment = Memo::new(move |_| sources.payment(quarter.get()));
    // Шаги закрытия (задача 136) — у кончившегося открытого квартала на
    // налоге с оборота, а у закрытого — итог. Шаг 1 — по документам сейчас,
    // и у закрытого тоже: снимок прежний, а данные могли поменяться.
    let stepped = Memo::new(move |_| {
        closing.with(Option::is_none)
            && tax.with(|tax| {
                tax.as_ref().zip(ctx.today).is_some_and(|(tax, today)| {
                    deadline.with(|deadline| steps::applies(tax, today, deadline.as_ref()))
                })
            })
    });
    let paperwork = Memo::new(move |_| {
        tax.with(|tax| {
            tax.as_ref().map(|tax| {
                sources
                    .documents
                    .with(|list, _, _| Paperwork::of(list, tax))
            })
        })
    });
    // Шаг 2 — запись устройства (`Device::numbers_handed`): перечитывается
    // при смене квартала, при возвращении на экран — числа копируют на
    // соседнем, а этот спрятан, но не снят, — и после флажка.
    let marked = RwSignal::new(0_u32);
    let handed = Memo::new(move |_| {
        // Имя базы — у открытой: до открытия записи не прочесть.
        ctx.base.is_open();
        router.screen();
        marked.get();
        let quarter = quarter.get();
        ctx.base.get().is_some_and(|store| {
            Device::new()
                .numbers_handed(store.name())
                .contains(&quarter)
        })
    });
    let hand = move |on: bool| {
        if let Some(store) = ctx.base.get() {
            Device::new().set_numbers_handed(store.name(), quarter.get_untracked(), on);
        }
        marked.update(|count| *count = count.wrapping_add(1));
    };
    // Итог закрытого квартала — со сроком квартала (`deadline`) и отметкой
    // уплаты (задача 140).
    let outcome = Memo::new(move |_| {
        let closed = closing.get()?;
        let work = paperwork.get()?;
        let payment = payment.get();
        Some(deadline.with(|deadline| Outcome::of(&closed, &work, deadline.as_ref(), payment)))
    });
    // Платить нечего: у закрытого — налог снимка 0 ֏, у открытого — полный
    // расчёт с налогом 0 ֏ (`steps::nothing_to_pay`).
    let nothing = Memo::new(move |_| match closing.get() {
        Some(closed) => closed.data().tax == 0,
        None => tax.with(|tax| tax.as_ref().is_some_and(steps::nothing_to_pay)),
    });
    let busy = RwSignal::new(false);
    let notice = RwSignal::new(None::<Notice>);
    let failure = RwSignal::new(None::<StoreError>);
    // Слова о закрытии — о своём квартале и о базе, какой она была: сменился
    // квартал (стрелками здесь или на экране чисел) или копию восстановили —
    // они уходят, а с ними и «Вернуть».
    Effect::watch(
        move || (quarter.get(), ctx.base.replacements()),
        move |_, _, _| {
            notice.set(None);
            failure.set(None);
        },
        false,
    );
    let close_quarter = move |_| {
        if busy.get_untracked() {
            return;
        }
        let (Some(current), Some(today)) = (tax.get_untracked(), ctx.today) else {
            return;
        };
        let Ok(snapshot) = Closing::close(&current, today, clock::now()) else {
            return;
        };
        let Some(store) = ctx.base.get() else {
            failure.set(Some(StoreError::Failed));
            return;
        };
        busy.set(true);
        failure.set(None);
        leptos::task::spawn_local(async move {
            let outcome = close(&store, &snapshot).await;
            busy.set(false);
            match outcome {
                Ok(()) => {
                    sources.closings.put(snapshot);
                    ctx.backups.data_saved();
                    notice.set(None);
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    // Открыть снова или вернуть: не вышло — сообщение с «Вернуть» остаётся,
    // и нажать можно снова.
    let change = move |id: RecordId, command: Command, done: Notice| {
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
            let outcome = apply(&store, id, command).await;
            busy.set(false);
            match outcome {
                Ok(Some(changed)) => {
                    sources.closings.put(changed);
                    notice.set(Some(done));
                }
                // Снимок поменяла другая вкладка: окно показывает, что в базе.
                Ok(None) => {
                    notice.set(None);
                    sources.closings.load(&store).await;
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    // «Открыть снова» открывает квартал — все живые снимки (задача 174), —
    // а «Вернуть» возвращает тот, что был на экране (`Notice::Reopened`).
    let reopen_quarter = move |_| {
        let Some(id) = closing.with_untracked(|closing| closing.as_ref().map(Closing::id)) else {
            return;
        };
        if busy.get_untracked() {
            return;
        }
        let Some(store) = ctx.base.get() else {
            failure.set(Some(StoreError::Failed));
            return;
        };
        busy.set(true);
        failure.set(None);
        let shown = quarter.get_untracked();
        leptos::task::spawn_local(async move {
            let outcome = reopen(&store, shown).await;
            busy.set(false);
            match outcome {
                Ok(reopened) if !reopened.is_empty() => {
                    for marked in reopened {
                        sources.closings.put(marked);
                    }
                    notice.set(Some(Notice::Reopened(id)));
                }
                // Квартал открыли в другой вкладке: окно показывает, что в базе.
                Ok(_) => {
                    notice.set(None);
                    sources.closings.load(&store).await;
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    // Квартал закрыт на двух устройствах разными расчётами (задача 174).
    let closed_twice = Memo::new(move |_| sources.closed_twice(quarter.get()));
    // Акты больше счёта и черновики, выпущенные дважды, в этом квартале
    // (задача 174): там, где виден доход.
    let over_acted = Memo::new(move |_| sources.over_acted(quarter.get()));
    let issued_twice = Memo::new(move |_| sources.issued_twice(quarter.get()));
    // Квартал кончился, но не закрыт: закрыть — или сказать, чего не хватает.
    let ended = move || {
        ctx.today
            .is_some_and(|today| quarter.get().last_day() < today)
    };
    // Квартал кончился, открыт и не раньше регистрации ИП — его закрывают
    // (или окно говорит, чего не хватает).
    let open_ended = move || {
        ended()
            && closing.with(Option::is_none)
            && tax.with(|tax| tax.as_ref().is_some_and(|tax| tax.not_yet.is_none()))
    };
    // Что под карточкой: закрыт ли квартал, кончился ли открытым, с шагами ли.
    // Мемо, а не прямое чтение расчёта: правка книги меняет расчёт, а блок
    // с флажком шага 2 перерисовывался бы и терял фокус клавиатуры.
    let area = Memo::new(move |_| (closing.with(Option::is_some), open_ended(), stepped.get()));
    // Нечитаемая запись переноса: налог без неё мог бы быть другим, и
    // закрывать нельзя, а о ней окно говорит своими словами (`ui/opening.rs`).
    let closable = move || {
        sources.closings.unreadable_openings() == 0
            && tax.with(|tax| {
                tax.as_ref()
                    .zip(ctx.today)
                    .is_some_and(|(tax, today)| tax.closable(today))
            })
    };
    // Перенос с кварталов до программы неизвестен (задача 178, вариант (а)):
    // у «Закрыть квартал» — что вписанный в форму перенос указывают и здесь,
    // «Указать перенос», до закрытия, иначе закрытый квартал сохранит 0
    // (`opening::before_closing`; позже начала цепочки — из расчёта за
    // квартал перед ней). Само закрытие ничего не спрашивает.
    let carry_unknown =
        Memo::new(move |_| tax.with(|tax| tax.as_ref().and_then(|tax| tax.carry_unknown)));
    let before_closing = move || {
        carry_unknown.get().map(|start| {
            view! {
                <p class="hint">{move || opening::before_closing(lang.get(), quarter.get(), start)}</p>
            }
        })
    };

    view! {
        <QuarterBar ctx quarter />
        {move || sources.failure().map(|error| view! { <p role="alert">{tr(lang, error_key(error))}</p> })}
        {move || (unreadable.get() > 0).then(|| view! {
            <p role="alert">{move || {
                let lang = lang.get();
                fill(t(lang, Key::TaxUnreadable), &[&i18n::integer(lang, unreadable.get() as i64)])
            }}</p>
        })}
        {move || {
            let taxes = closed_twice.get();
            (!taxes.is_empty()).then(|| view! {
                <p role="status" class="warning">{move || {
                    let lang = lang.get();
                    let joined = taxes
                        .iter()
                        .map(|tax| i18n::money(lang, Money::new(*tax, Currency::Amd)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    fill(t(lang, Key::TaxClosedTwice), &[&joined])
                }}</p>
            })
        }}
        {move || issued_twice.get().into_iter().map(|group| {
            let first = group.first().cloned();
            view! {
                <div class="notice" role="status">
                    <p class="warning">{move || {
                        let lang = lang.get();
                        let named = first.as_ref().map(|first| title(lang, first)).unwrap_or_default();
                        fill(t(lang, Key::DocsIssuedTwice), &[&named])
                    }}</p>
                    <p>{tr(lang, Key::DocsIssuedTwiceWhy)}</p>
                    <DocLinks lang linked=group />
                </div>
            }
        }).collect_view()}
        // Ссылкой — только название счёта: подчёркнутый абзац читается тяжело
        // (глазной прогон задачи 174).
        {move || over_acted.get().into_iter().map(|(invoice, over)| {
            let href = Screen::Document(invoice.id()).href();
            let words = move |part: usize| {
                let lang = lang.get();
                let template = t(lang, Key::ActsOverInvoice);
                let (before, after) = template.split_once("{}").unwrap_or(("", template));
                if part == 0 {
                    before.to_owned()
                } else {
                    fill(after, &[&i18n::money(lang, over)])
                }
            };
            view! {
                <p role="status" class="warning">
                    {move || words(0)}
                    <a href=href>{move || title(lang.get(), &invoice)}</a>
                    {move || words(1)}
                </p>
            }
        }).collect_view()}
        {move || (unreadable_paid.get() > 0).then(|| view! {
            <p role="alert">{move || {
                let lang = lang.get();
                fill(t(lang, Key::TaxPaidUnreadable), &[&i18n::integer(lang, unreadable_paid.get() as i64)])
            }}</p>
        })}
        {move || closing.get().map(|closed| {
            let closed_rules = closed.data().rules;
            let version = closed_rules.to_string();
            let before = closed.data().tax;
            // Одной строкой, днём сверки правил снимка словами лендинга, а не
            // номером версии (задача 133): день есть только у правил этой
            // сборки, у прежних — «по прежним правилам» с версией.
            let checked = rules::armenia().checked_for(closed_rules);
            view! {
                <p class="tax-closed" role="status">{move || {
                    let lang = lang.get();
                    match checked {
                        Some(day) => fill(t(lang, Key::TaxClosed), &[&i18n::date(lang, day)]),
                        None => fill(t(lang, Key::TaxClosedEarlier), &[&version]),
                    }
                }}</p>
                {move || {
                    let (now, rules) = tax.with(|tax| {
                        let tax = tax.as_ref().filter(|tax| tax.differs_from(&closed))?;
                        Some((tax.known(), tax.rules))
                    })?;
                    // Поменялся файл правил — часть расхождения от него, а не
                    // от данных.
                    let versions = (rules != closed_rules).then(|| (closed_rules.to_string(), rules.to_string()));
                    Some(view! {
                        <div class="tax-closed">
                            <p role="alert">{move || {
                                let lang = lang.get();
                                match now {
                                    None => fill(t(lang, Key::TaxChangedNotCounted), &[&drams(lang, before)]),
                                    Some(now) if now == before => fill(t(lang, Key::TaxChangedSameTax), &[&drams(lang, now)]),
                                    Some(now) => fill(t(lang, Key::TaxChangedAfterClose), &[&drams(lang, now), &drams(lang, before)]),
                                }
                            }}</p>
                            {versions.map(|(then, now)| view! {
                                <p class="hint">{move || fill(t(lang.get(), Key::TaxClosedRulesChanged), &[&then, &now])}</p>
                            })}
                        </div>
                    })
                }}
            }
        })}
        // Две колонки на широком (стр. 14 «Kvartik Night», задача 168, этап 3):
        // слева — карточки чисел, что не так, закрытие квартала по шагам;
        // справа — «Как посчитали» с правилом и оговоркой. На телефоне —
        // одна под другой.
        <div class="tax-layout">
        <div class="tax-main">
        {move || closing.with(Option::is_none).then(|| deadline.get()).flatten().map(|deadline| view! {
            <div class="tax-deadline">
                <p>{move || fill(t(lang.get(), Key::TaxDeadline), &[&i18n::date(lang.get(), deadline.day)])}</p>
                {move || deadlines::moved(lang.get(), deadline.kind, deadline.by_law).map(|note| view! { <p class="hint">{note}</p> })}
            </div>
        })}
        // Квартал до регистрации ИП — словами, без налога и без закрытия;
        // закрытый человеком раньше — как любой закрытый: это его снимок.
        {move || tax.get().map(|tax| {
            // О доле в фирме ԱՁ окно говорит словами (задача 152), а ՍՊԸ
            // отвечает о ней в профиле (задача 148, этап 2).
            let ie = ctx.sources.profiles.with(|profile| profile.is_none_or(ProfileData::pays_for_self));
            let link_ended = ctx.sources.profiles.with(|profile| {
                profile.and_then(|data| data.related).and_then(Related::until)
            });
            match (tax.not_yet, closing.get()) {
                (Some(not_yet), None) => view! { <NotYetNotice lang not_yet ie /> }.into_any(),
                (None, None) if tax.micro() => view! { <MicroQuarter lang tax today=ctx.today ie link_ended /> }.into_any(),
                (_, closing) => view! { <Quarterly lang tax closing today=ctx.today ie link_ended side=false /> }.into_any(),
            }
        })}
        // Первый год без связи ՍՊԸ (`Related::freed_in`, задача 148, этап 5а):
        // налог с оборота — только по заявлению до 20 февраля. Подано ли оно
        // и в срок ли, говорит день, отмеченный на экране сроков (KV-148).
        {move || {
            // В году микропредпринимательства налога с оборота программа не
            // считает, и слов о нём нет (ревью налога этапа 5а).
            if tax.with(|tax| tax.as_ref().is_none_or(QuarterTax::micro)) {
                return None;
            }
            let year = quarter.get().year();
            let (until, filed) = sources.profiles.with(|profile| {
                let data = profile?;
                let filed = deadlines::after_related(data, year)?;
                let filed = match filed {
                    AfterRelated::Unmarked => None,
                    AfterRelated::OnTime(day) => Some(day),
                    // Год без налога с оборота — своим предупреждением вместо
                    // расчёта (`Leaving::LateAfterRelated`).
                    AfterRelated::Late { .. } => return None,
                };
                Some((data.related.and_then(Related::until)?, filed))
            })?;
            Some(view! {
                <p class="hint">{move || {
                    let lang = lang.get();
                    let until = i18n::date(lang, until);
                    match filed {
                        None => fill(t(lang, Key::TaxAfterRelated), &[&until]),
                        Some(day) => {
                            fill(t(lang, Key::TaxAfterRelatedFiled), &[&until, &i18n::date(lang, day)])
                        }
                    }
                }}</p>
            })
        }}
        <OpeningEntry ctx quarter tax />
        // Числа для расчёта — кнопкой, как в дизайне (экран 10); у квартала
        // с шагами закрытия она — в шаге 2 (задача 136), а не дважды.
        {move || (numbers.get() && !stepped.get()).then(|| view! { <NumbersButton lang /> })}
        // Закрыть квартал или открыть снова — после суммы и чисел, и слова
        // о сделанном — тут же, у кнопки, а не над карточкой за краем экрана
        // телефона (задача 133). Над «Закрыть квартал» — шаги, а у закрытого
        // — итог с «Открыть снова» второстепенной: это редкое действие
        // (задача 136).
        {move || {
            let (closed, open, stepped) = area.get();
            let said = notice.with(Option::is_some) || failure.with(Option::is_some);
            (closed || open || said).then(|| view! {
                <div class="tax-close">
                    {move || notice.get().map(|shown| match shown {
                        Notice::Restored => view! { <p role="status">{tr(lang, Key::TaxRestoredNotice)}</p> }.into_any(),
                        Notice::Reopened(id) => view! {
                            <div class="notice-row">
                                <p role="status">{tr(lang, Key::TaxReopenedNotice)}</p>
                                <button
                                    type="button"
                                    class="secondary"
                                    disabled=move || busy.get()
                                    on:click=move |_| change(id, Closing::restore, Notice::Restored)
                                >
                                    <span class="label">{tr(lang, Key::DocUnannul)}</span>
                                </button>
                            </div>
                        }
                        .into_any(),
                    })}
                    {move || failure.get().map(|error| view! { <p role="alert">{tr(lang, error_key(error))}</p> })}
                    {closed.then(|| view! {
                        <section class="notice quarter-done">
                            <h2>
                                {icon(Icon::Check)}
                                <span>{move || {
                                    let lang = lang.get();
                                    fill(t(lang, Key::TaxDoneTitle), &[&i18n::quarter(lang, quarter.get())])
                                }}</span>
                            </h2>
                            {move || outcome.get().map(|result| view! {
                                <OutcomeLines lang result deadline=deadline.get() />
                            })}
                            <PayMark ctx quarter deadline payment nothing main=true />
                            {move || paperwork.get().filter(|work| !work.done()).map(|work| view! {
                                <p class="hint">{tr(lang, Key::TaxDoneNow)}</p>
                                <PaperworkLines lang documents=sources.documents work />
                            })}
                            <button type="button" class="secondary" disabled=move || busy.get() on:click=reopen_quarter>
                                <span class="label">{tr(lang, Key::TaxReopen)}</span>
                            </button>
                        </section>
                    })}
                    {(open && stepped).then(|| {
                        let papers = Memo::new(move |_| paperwork.with(|work| work.is_some_and(|work| work.done())));
                        let given = Memo::new(move |_| numbers.get() && handed.get());
                        let current = Memo::new(move |_| match (papers.get(), given.get()) {
                            (false, _) => 1,
                            (true, false) => 2,
                            (true, true) => 3,
                        });
                        view! {
                            <section class="notice quarter-steps">
                                <h2>{tr(lang, Key::TaxStepsTitle)}</h2>
                                <ol>
                                    <Step lang number=1 title=Key::DocsTitle done=papers.into() current=Signal::derive(move || current.get() == 1)>
                                        {move || paperwork.get().map(|work| view! { <PaperworkLines lang documents=sources.documents work /> })}
                                    </Step>
                                    <Step lang number=2 title=Key::ReportTitle done=given.into() current=Signal::derive(move || current.get() == 2)>
                                        {move || if numbers.get() {
                                            view! {
                                                <p class="hint">{tr(lang, Key::TaxStepNumbersAbout)}</p>
                                                <NumbersButton lang secondary=true />
                                                <label class="choice">
                                                    <input
                                                        type="checkbox"
                                                        prop:checked=move || handed.get()
                                                        on:change=move |event| hand(event_target_checked(&event))
                                                    />
                                                    {tr(lang, Key::TaxStepNumbersHanded)}
                                                </label>
                                            }
                                            .into_any()
                                        } else {
                                            view! { <p class="hint">{tr(lang, Key::TaxStepNumbersLater)}</p> }.into_any()
                                        }}
                                    </Step>
                                    <Step lang number=3 title=Key::TaxStepFiling done=Signal::stored(false) current=Signal::derive(move || current.get() == 3)>
                                        // Как подать самому — руководство сайта
                                        // на языке окна (задача 156), новой вкладкой.
                                        <p class="hint">
                                            <a href=move || release::filing_path(lang.get()) target="_blank" rel="noopener">
                                                {tr(lang, Key::GuideFileLink)}
                                            </a>
                                        </p>
                                        {move || if closable() {
                                            view! {
                                                <button type="button" disabled=move || busy.get() on:click=close_quarter>
                                                    {icon(Icon::Check)}
                                                    <span class="label">{tr(lang, Key::TaxClose)}</span>
                                                </button>
                                                <p class="hint">{tr(lang, Key::TaxCloseHint)}</p>
                                                {before_closing}
                                            }
                                            .into_any()
                                        } else {
                                            view! { <p class="hint">{tr(lang, Key::TaxCannotClose)}</p> }.into_any()
                                        }}
                                    </Step>
                                    // Шаг 4 (задача 140): заплатить можно и до
                                    // подачи, поэтому он открыт и у открытого
                                    // квартала, а нынешним не становится —
                                    // главная в карточке одна, «Закрыть квартал».
                                    <Step
                                        lang
                                        number=4
                                        title=Key::TaxStepPaid
                                        done=Signal::derive(move || payment.get().covered() || nothing.get())
                                        current=Signal::stored(false)
                                    >
                                        <PayMark ctx quarter deadline payment nothing />
                                    </Step>
                                </ol>
                            </section>
                        }
                    })}
                    // Без шагов — как до задачи 136: квартал целиком
                    // в остановке закрывают кнопкой (расчёт за него не
                    // подают, и шагов «подача расчёта» нет), а квартал года
                    // микропредпринимательства или с уходом с режима — не
                    // закрывают, словами.
                    {(open && !stepped).then_some(move || if closable() {
                        view! {
                            <button type="button" disabled=move || busy.get() on:click=close_quarter>
                                {icon(Icon::Check)}
                                <span class="label">{tr(lang, Key::TaxClose)}</span>
                            </button>
                            <p class="hint">{tr(lang, Key::TaxCloseHint)}</p>
                            {before_closing}
                        }
                        .into_any()
                    } else {
                        let key = tax.with(|tax| match tax.as_ref().map(|tax| tax.regime) {
                            Some(Regime::Micro) => Key::TaxCannotCloseMicro,
                            Some(Regime::Left { why, .. }) if why.micro() => Key::TaxCannotCloseLeftMicro,
                            // ՍՊԸ со связью могло на налоге с оборота и не быть
                            // (задача 148, этап 5а).
                            Some(Regime::Left { .. }) if sources.profiles.company() => {
                                Key::TaxCannotCloseLeftLlc
                            }
                            Some(Regime::Left { .. }) => Key::TaxCannotCloseLeft,
                            Some(Regime::Turnover) | None => Key::TaxCannotClose,
                        });
                        view! { <p class="hint">{tr(lang, key)}</p> }.into_any()
                    })}
                </div>
            })
        }}
        </div>
        <div class="tax-side">
            // «Как посчитали» — у квартала с расчётом: доход по месяцам
            // и строки формы; у квартала до регистрации и года
            // микропредпринимательства — только оговорка.
            {move || tax.get().filter(|tax| tax.not_yet.is_none() || closing.with(Option::is_some)).filter(|tax| !tax.micro() || closing.with(Option::is_some)).map(|tax| {
                let ie = ctx.sources.profiles.with(|profile| profile.is_none_or(ProfileData::pays_for_self));
                let link_ended = ctx.sources.profiles.with(|profile| {
                    profile.and_then(|data| data.related).and_then(Related::until)
                });
                view! { <Quarterly lang tax closing=closing.get() today=ctx.today ie link_ended side=true /> }
            })}
            <p class="tax-check">{tr(lang, Key::TaxCheck)}</p>
            {rules_checked(lang)}
        </div>
        </div>
        <AnnualEntry ctx />
        <DeadlinesEntry ctx />
        <PayrollEntry ctx />
        <AssistantEntry lang />
    }
}

/// Кнопка к числам для расчёта — названием экрана со значком копирования
/// (задача 133): под карточкой — главной, а в шаге 2 закрытия —
/// второстепенной и без значка: главная в карточке шагов одна — «Закрыть
/// квартал» (задача 136).
#[component]
fn NumbersButton(lang: ReadSignal<Lang>, #[prop(optional)] secondary: bool) -> impl IntoView {
    view! {
        <a class="button report-open" class:secondary=secondary href=Screen::Report.href()>
            // В шаге узко: армянская подпись со значком шла на 360 точек в две
            // строки (глазной прогон задачи 136) — там она без значка.
            {(!secondary).then(|| icon(Icon::Copy))}
            <span class="label">{tr(lang, Key::ReportTitle)}</span>
        </a>
    }
}

/// Шаг закрытия квартала (задача 136) — как у первых шагов
/// (`ui/onboarding.rs`): сделанный — галочкой в кружке и словом для диктора,
/// нынешний — номером на акценте, а не одним цветом (Правило 4). Под
/// заголовком — что сказать и что нажать.
#[component]
fn Step(
    lang: ReadSignal<Lang>,
    number: u8,
    title: Key,
    done: Signal<bool>,
    current: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <li class:done=move || done.get() aria-current=move || current.get().then_some("step")>
            <span class="step-mark" aria-hidden="true">
                {move || if done.get() { icon(Icon::Check).into_any() } else { number.to_string().into_any() }}
            </span>
            <div class="step-body">
                <h3>
                    {tr(lang, title)}
                    {move || done.get().then(|| view! {
                        <span class="visually-hidden">{tr(lang, Key::StepDone)}</span>
                    })}
                </h3>
                {children()}
            </div>
        </li>
    }
}

/// Шаг 1 закрытия словами (`steps::Paperwork`, задача 136): сделан —
/// сколько документов выпущено и отмечено; нет — чего не хватает, у каждой
/// недоделки — ссылкой, где её исправить. Недоделки — абзацами: ссылку
/// в абзаце окно красит цветом ссылок программы (`main p a:not([class])`),
/// а в пункте списка она была бы синей браузера (глазной прогон задачи 136).
#[component]
fn PaperworkLines(lang: ReadSignal<Lang>, documents: Documents, work: Paperwork) -> impl IntoView {
    let Paperwork {
        documents: count,
        drafts,
        unsettled,
        unrated,
        unreadable,
    } = work;
    if work.done() {
        return view! {
            <p class="hint">{move || {
                let lang = lang.get();
                if count == 0 {
                    t(lang, Key::TaxStepPapersNone).to_owned()
                } else {
                    fill(t(lang, Key::TaxStepPapersDone), &[&documents_count(lang, count)])
                }
            }}</p>
        }
        .into_any();
    }
    view! {
        <div class="step-issues">
            {(drafts > 0).then(|| view! {
                <p>
                    <span>{move || {
                        let lang = lang.get();
                        fill(t(lang, Key::TaxStepDrafts), &[&documents_count(lang, drafts)])
                    }}</span>
                    " "
                    <a href=Screen::Documents.href() on:click=move |_| documents.show_all()>
                        {tr(lang, Key::TaxStepOpenDocuments)}
                    </a>
                </p>
            })}
            {(unsettled > 0).then(|| view! {
                <p>
                    <span>{move || {
                        let lang = lang.get();
                        fill(t(lang, Key::TaxStepUnsettled), &[&documents_count(lang, unsettled)])
                    }}</span>
                    " "
                    <a href=Screen::Documents.href() on:click=move |_| documents.show_unsettled()>
                        {tr(lang, Key::SettleOpen)}
                    </a>
                </p>
            })}
            {(unrated > 0).then(|| view! {
                <p>
                    <span>{move || {
                        let lang = lang.get();
                        fill(t(lang, Key::TaxStepUnrated), &[&i18n::integer(lang, unrated as i64)])
                    }}</span>
                    " "
                    <a href=Screen::Ledger.href()>{tr(lang, Key::TaxStepOpenLedger)}</a>
                </p>
            })}
            {(unreadable > 0).then(|| view! {
                <p>{move || {
                    let lang = lang.get();
                    fill(t(lang, Key::TaxStepUnreadable), &[&i18n::integer(lang, unreadable as i64)])
                }}</p>
            })}
        </div>
    }
    .into_any()
}

/// Итог закрытого квартала (`steps::Outcome`, задача 136): документы
/// дохода, доход и налог снимка и «расчёт подан в срок» — только когда это
/// правда по данным, — а когда и уплата отмечена не позже дня по закону —
/// «ни один срок не пропущен» (задача 140). Об уплате — отметка под итогом
/// ([`PayMark`]).
#[component]
fn OutcomeLines(
    lang: ReadSignal<Lang>,
    result: Outcome,
    deadline: Option<deadlines::Deadline>,
) -> impl IntoView {
    let Outcome {
        documents,
        income,
        tax,
        on_time,
        all_on_time,
        ..
    } = result;
    view! {
        <dl class="pairs">
            <div>
                <dt>{tr(lang, Key::TaxDoneDocuments)}</dt>
                <dd>{move || i18n::integer(lang.get(), documents as i64)}</dd>
            </div>
            <div>
                <dt>{tr(lang, Key::LedgerIncome)}</dt>
                <dd>{move || drams(lang.get(), income)}</dd>
            </div>
            <div>
                <dt>{tr(lang, Key::TaxTitle)}</dt>
                <dd>{move || drams(lang.get(), tax)}</dd>
            </div>
        </dl>
        {deadline.filter(|_| on_time).map(|deadline| view! {
            <p>{move || {
                let lang = lang.get();
                // Налога 0 ֏ — платить было нечего, и об отметке уплаты
                // слов нет (ревью задачи 140).
                let key = match (all_on_time, tax) {
                    (true, 0) => Key::TaxDoneAllOnTimeNoTax,
                    (true, _) => Key::TaxDoneAllOnTime,
                    (false, _) => Key::TaxDoneOnTime,
                };
                fill(t(lang, key), &[&i18n::date(lang, deadline.by_law)])
            }}</p>
        })}
    }
}

/// Отметить уплату квартала днём `day` или снять отметку (`None`) — отметки
/// читаются и пишутся в одной транзакции (задача 140). Снимаются все живые
/// отметки квартала: после слияния копий двух устройств их бывает две, и
/// «Вернуть» иначе пришлось бы нажимать дважды (ревью задачи 140). Снимки
/// квартала — из той же транзакции: отметку, которая не покрывает квартал,
/// закрытый снова с налогом больше, тот же день правит (`Paid::mark`, задача
/// 149), а снимки окна могли отстать от другой вкладки. Отдаёт записанные
/// отметки; `Ok(Ok(None))` — записывать нечего: тот же день, и отметка
/// покрывает, или отметку уже сняли в другой вкладке.
async fn pay(
    store: &Store,
    quarter: Quarter,
    day: Option<Date>,
    today: Date,
) -> Result<Result<Option<Vec<Paid>>, PaidError>, StoreError> {
    let tx = store.write()?;
    let all = tx.list::<Paid>().await?.records;
    let now = clock::now();
    let changed: Vec<Paid> = match day {
        Some(day) => {
            let closings = tx.list::<Closing>().await?.records;
            match Paid::mark(
                Paid::current(&all, quarter),
                &closings,
                quarter,
                day,
                today,
                now,
            ) {
                Ok(changed) => changed.into_iter().collect(),
                Err(error) => return Ok(Err(error)),
            }
        }
        None => all
            .iter()
            .filter(|paid| paid.quarter() == quarter)
            .filter_map(|paid| paid.unmark(now))
            .collect(),
    };
    if changed.is_empty() {
        return Ok(Ok(None));
    }
    let mut writes = Writes::default();
    for paid in &changed {
        match all.iter().find(|known| known.id() == paid.id()) {
            Some(before) => writes.update(before, paid),
            None => writes.insert(paid),
        }
    }
    tx.commit(writes).await?;
    Ok(Ok(Some(changed)))
}

/// Уплата налога квартала (задача 140): отмечена — день и «Вернуть», который
/// снимает отметку; платить нечего — так и сказано; иначе — пока срок не
/// прошёл, до какого дня заплатить (с переносом и словами о нём), после —
/// что уплата не отмечена, и поле дня с «Налог оплачен». Отметка, после
/// которой квартал закрыли снова с налогом больше (`Payment::Short`, задача
/// 149), — её день с «Вернуть» и просьба отметить его ещё раз, заплатив
/// разницу, с тем же полем и кнопкой: тот же день правит отметку
/// (`Paid::mark`). Шаг 4 карточки шагов
/// и под итогом закрытого квартала — одно и то же. День — по умолчанию
/// сегодня, не позже него и не раньше начала квартала, как у команды ядра.
/// Поле начато — новая версия ждёт (`Forms::hold_while`). «Налог оплачен» —
/// главной кнопкой под итогом закрытого (`main`): там это главное, что
/// осталось, — а в шагах второстепенной: главная там — «Закрыть квартал».
#[component]
fn PayMark(
    ctx: Ctx,
    quarter: Memo<Quarter>,
    deadline: Memo<Option<deadlines::Deadline>>,
    payment: Memo<Payment>,
    nothing: Memo<bool>,
    #[prop(optional)] main: bool,
) -> impl IntoView {
    let lang = ctx.lang;
    let today = ctx.today;
    let filled = today.map(Date::iso).unwrap_or_default();
    let day = RwSignal::new(filled.clone());
    ctx.forms
        .hold_while(move || day.with(|text| *text != filled));
    let chosen = move || {
        Date::from_iso(day.get().trim()).filter(|day| {
            *day >= quarter.get().first_day() && today.is_some_and(|today| *day <= today)
        })
    };
    let tried = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failure = RwSignal::new(None::<StoreError>);
    // Снятая отметка — словами у поля, пока квартал тот же.
    let removed = RwSignal::new(false);
    Effect::watch(
        move || (quarter.get(), ctx.base.replacements()),
        move |_, _, _| {
            removed.set(false);
            failure.set(None);
            tried.set(false);
        },
        false,
    );
    let set = move |value: Option<Date>| {
        if busy.get_untracked() {
            return;
        }
        let (Some(store), Some(today)) = (ctx.base.get(), today) else {
            failure.set(Some(StoreError::Failed));
            return;
        };
        let quarter = quarter.get_untracked();
        busy.set(true);
        failure.set(None);
        leptos::task::spawn_local(async move {
            let outcome = pay(&store, quarter, value, today).await;
            busy.set(false);
            match outcome {
                Ok(Ok(Some(changed))) => {
                    for paid in changed {
                        ctx.sources.closings.put_paid(paid);
                    }
                    ctx.backups.data_saved();
                    removed.set(value.is_none());
                    tried.set(false);
                }
                // Отметку поменяла другая вкладка: окно показывает, что в базе.
                Ok(Ok(None)) => ctx.sources.closings.load(&store).await,
                // Поле этого не пропускает: день — в пределах команды.
                Ok(Err(_)) => tried.set(true),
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
                chosen().is_none().then_some(Key::TaxPaidInvalid)
            })
    };
    let first = move || quarter.get().first_day().iso();
    view! {
        <div class="pay-mark">
            {move || {
                // Отметка до повторного закрытия с налогом больше (задача 149)
                // — её день, «Вернуть» и просьба отметить ещё раз тем же полем;
                // срок под ней — как у не отмеченной.
                let short = match (payment.get(), nothing.get()) {
                    (Payment::Marked(marked), _) => {
                        return view! {
                            <div class="notice-row">
                                <p>{move || {
                                    let lang = lang.get();
                                    fill(t(lang, Key::TaxPaidMarked), &[&i18n::date(lang, marked)])
                                }}</p>
                                <button type="button" class="secondary" disabled=move || busy.get() on:click=move |_| set(None)>
                                    <span class="label">{tr(lang, Key::DocUnannul)}</span>
                                </button>
                            </div>
                        }
                        .into_any();
                    }
                    (Payment::Unmarked, true) => {
                        return view! { <p class="hint">{tr(lang, Key::TaxPaidNothing)}</p> }.into_any();
                    }
                    (Payment::Unmarked, false) => None,
                    (Payment::Short(before), _) => Some(before),
                };
                view! {
                    {move || removed.get().then(|| view! { <p role="status">{tr(lang, Key::ApplyUnmarked)}</p> })}
                    {short.map(|before| view! {
                        <div class="notice-row">
                            <p>{move || {
                                let lang = lang.get();
                                fill(t(lang, Key::TaxPaidShort), &[&i18n::date(lang, before)])
                            }}</p>
                            <button type="button" class="secondary" disabled=move || busy.get() on:click=move |_| set(None)>
                                <span class="label">{tr(lang, Key::DocUnannul)}</span>
                            </button>
                        </div>
                    })}
                    {move || deadline.get().map(|deadline| {
                        if today.is_some_and(|today| today <= deadline.day) {
                            view! {
                                <p class="hint">{move || {
                                    let lang = lang.get();
                                    fill(t(lang, Key::TaxDonePay), &[&i18n::date(lang, deadline.day)])
                                }}</p>
                                {move || deadlines::moved(lang.get(), deadline.kind, deadline.by_law).map(|note| view! { <p class="hint">{note}</p> })}
                            }
                            .into_any()
                        } else if short.is_none() {
                            view! { <p class="hint">{tr(lang, Key::TaxPaidNone)}</p> }.into_any()
                        } else {
                            ().into_any()
                        }
                    })}
                    // Как заплатить — руководство сайта на языке окна
                    // (задача 163), новой вкладкой: только когда платить есть
                    // что и отметки, покрывающей налог, нет.
                    <p class="hint">
                        <a href=move || release::paying_path(lang.get()) target="_blank" rel="noopener">
                            {tr(lang, Key::GuidePayLink)}
                        </a>
                    </p>
                    <label>
                        {tr(lang, Key::TaxPaidDay)}
                        <input type="date" min=first max=today.map(Date::iso) bind:value=day />
                    </label>
                    <p class="hint">{tr(lang, Key::TaxPaidDayHint)}</p>
                    <FieldError lang tried error=field_problem />
                    <button type="button" class:secondary=!main disabled=move || busy.get() on:click=mark>
                        <span class="label">{tr(lang, Key::TaxPaidMark)}</span>
                    </button>
                }
                .into_any()
            }}
            {move || failure.get().map(|error| view! { <p role="alert">{tr(lang, error_key(error))}</p> })}
        </div>
    }
}

/// День последней сверки правил с законом — внизу экранов налога и чисел,
/// словами лендинга (задача 133; до неё — номер версии файла правил, а он
/// человеку ничего не говорит и стоит в «О программе»). День — файла правил,
/// а не расчёта: пока данные читаются, расчёта нет.
pub(super) fn rules_checked(lang: ReadSignal<Lang>) -> impl IntoView {
    rules::armenia().checked().map(|day| {
        view! {
            <p class="hint">{move || {
                let lang = lang.get();
                fill(t(lang, Key::TaxRulesChecked), &[&i18n::date(lang, day)])
            }}</p>
        }
    })
}

/// Квартал до регистрации ИП (`turnover::NotYet`): слова вместо налога —
/// расчёта за него нет, — и сколько в нём записей книги, если они есть: их
/// расчёт обошёл бы молча (Правило 6).
#[component]
fn NotYetNotice(lang: ReadSignal<Lang>, not_yet: NotYet, ie: bool) -> impl IntoView {
    let NotYet {
        registered,
        records,
    } = not_yet;
    // У ՍՊԸ — день госрегистрации (задача 148, этап 5а).
    let (said, about) = if ie {
        (Key::TaxNotYet, Key::TaxNotYetRecords)
    } else {
        (Key::TaxNotYetLlc, Key::TaxNotYetRecordsLlc)
    };
    view! {
        <div class="notice">
            <p>{move || {
                let lang = lang.get();
                fill(t(lang, said), &[&i18n::date(lang, registered)])
            }}</p>
            {(records > 0).then(|| view! {
                <p class="hint">{move || {
                    let lang = lang.get();
                    fill(t(lang, about), &[&i18n::integer(lang, records as i64)])
                }}</p>
            })}
        </div>
    }
}

/// Квартал года микропредпринимательства (задача 100): налогов с деятельности
/// нет — на карточке оборот года, по которому режим кончается, — что не так
/// с порогом и уходом с режима, и что программа по записям не узнаёт.
#[component]
fn MicroQuarter(
    lang: ReadSignal<Lang>,
    tax: QuarterTax,
    today: Option<Date>,
    ie: bool,
    link_ended: Option<Date>,
) -> impl IntoView {
    let alerts = alerts(&tax, link_ended);
    let near = near(&tax, today);
    let hints = hints(&tax, near.is_some());
    let turnover = tax.year_turnover;
    let left = match tax.regime {
        Regime::Left { from, .. } => Some(from),
        Regime::Micro | Regime::Turnover => None,
    };
    let partial = !tax.complete();
    view! {
        <div class="hero-card" data-tilt="">
            <span class="hero-label">{tr(lang, if left.is_some() { Key::TaxYearTurnover } else { Key::TaxMicroTurnover })}</span>
            <span class="hero-sum">{move || drams(lang.get(), turnover)}</span>
            <span class="hero-note">{move || {
                let lang = lang.get();
                match left {
                    Some(from) => fill(t(lang, Key::TaxLeftMicroShort), &[&i18n::date(lang, from)]),
                    None if partial => t(lang, Key::TaxPartial).to_owned(),
                    None => t(lang, Key::TaxMicroNone).to_owned(),
                }
            }}</span>
        </div>
        {alerts.into_iter().map(|alert| view! {
            <p role="alert">{move || alert.text(lang.get())}</p>
        }).collect_view()}
        {near.map(|near| view! { <p class="warning">{move || near.text(lang.get())}</p> })}
        {hints.into_iter().map(|hint| view! {
            <p class="hint">{move || hint.text(lang.get())}</p>
        }).collect_view()}
        <p class="hint">{tr(lang, Key::TaxMicroAbout)}</p>
        // Доля 20 % и больше в фирме закрывает и микропредпринимательство
        // (НК, ст. 267, ч. 5, п. 6; задача 153, решение человека 2026-12-05):
        // доли программа не знает и говорит это словами, пока квартал —
        // в режиме; после ухода с него — нет, как у налога с оборота. ՍՊԸ
        // отвечает о долях в профиле (задача 148, этап 2): ему — пропуск или
        // уход, а не слова ԱՁ.
        {(ie && left.is_none()).then(|| view! { <p class="hint">{tr(lang, Key::MicroRelatedShare)}</p> })}
    }
}

/// Налог квартала: карточка, что не так, доход по месяцам и расчёт по
/// строкам формы. У закрытого квартала (`closing`) сумма и строки — снимка:
/// это поданный расчёт, а пересчёт виден расхождением над карточкой
/// (`TaxBody`). Что не так и что не вошло в вычет — по данным сейчас: только
/// они и говорят, отчего расчёт разошёлся или чего ему не хватает, — и окно
/// отделяет их словами от числа снимка.
#[component]
fn Quarterly(
    lang: ReadSignal<Lang>,
    tax: QuarterTax,
    closing: Option<Closing>,
    today: Option<Date>,
    ie: bool,
    link_ended: Option<Date>,
    /// Правая колонка экрана («Kvartik Night», задача 168, этап 3): доход по
    /// месяцам и «Как посчитали»; левая — карточки чисел и слова.
    side: bool,
) -> impl IntoView {
    let snapshot = closing.as_ref().map(Closing::data);
    let sum = snapshot.map_or(tax.tax, |data| data.tax);
    let lines = snapshot.map_or_else(|| tax.lines.clone(), |data| data.lines.clone());
    // Строк нет, а доход, пропуск или уход с режима есть — «дохода нет» и
    // ноль были бы неправдой (Правило 6).
    let subtitle = match lines.as_slice() {
        [] if snapshot.is_some() => Subtitle::FiledNoIncome,
        [] if tax.known().is_some() => Subtitle::NoIncome,
        [] => Subtitle::NotCounted,
        [line] => Subtitle::One(line.income, line.rate),
        _ => Subtitle::Several,
    };
    let alerts = alerts(&tax, link_ended);
    let near = near(&tax, today);
    let hints = hints(&tax, near.is_some());
    let changed = closing
        .as_ref()
        .is_some_and(|closing| tax.differs_from(closing));
    let about_now = closing.is_some() && (changed || !alerts.is_empty());
    let months: Vec<(u16, u8, i64)> = tax
        .months
        .iter()
        .enumerate()
        .map(|(index, lumas)| {
            let month = tax.quarter.first_day().month() + index as u8;
            (tax.quarter.year(), month, lumas.drams())
        })
        .collect();
    let this_year = tax.quarter.year();
    // Доля 20 % и больше в фирме — резиденте Армении — закрывает налог с оборота при
    // любом обороте (НК, ст. 30, ч. 1; ст. 254, ч. 3, п. 5; задача 152):
    // доли программа не знает и говорит это словами, пока квартал — на налоге
    // с оборота. ՍՊԸ отвечает о долях в профиле (задача 148, этап 2): у него
    // слов ԱՁ нет.
    let turnover = ie && tax.regime == Regime::Turnover;
    if side {
        // Месяцы снимок не хранит: разошёлся — месяцы расчёта не сошлись бы
        // с доходом снимка.
        return view! {
            <section class="tax-how-card">
                {(!changed).then(|| view! {
                    <h2>{tr(lang, Key::TaxByMonth)}</h2>
                    <dl class="pairs months">
                        {months.into_iter().map(|(year, month, income)| view! {
                            <div>
                                <dt>{move || i18n::month_heading(lang.get(), year, month, this_year)}</dt>
                                <dd>{move || drams(lang.get(), income)}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                })}
                {(!lines.is_empty()).then(|| view! {
                    <details class="tax-how">
                        <summary>{tr(lang, Key::TaxHow)}</summary>
                        {lines.into_iter().map(|line| view! { <LineCard lang line /> }).collect_view()}
                    </details>
                })}
            </section>
        }
        .into_any();
    }
    // Доход квартала — суммой месяцев расчёта, в драмах с лумами; у
    // разошедшегося закрытого его нет, как и месяцев.
    let income = (!changed && subtitle != Subtitle::NotCounted)
        .then(|| Lumas::new(tax.months.iter().map(|lumas| lumas.get()).sum()));
    // Порог года (стр. 14) — карточкой со шкалой: доля оборота года и те же
    // слова, что раньше стояли подсказкой (`Hint::Threshold`); у оборота
    // у порога вместо них — предупреждение под карточками (`near`).
    let threshold = tax
        .threshold
        .filter(|_| matches!(tax.regime, Regime::Turnover | Regime::Micro) && tax.year_turnover > 0)
        .map(|threshold| {
            (
                share_percent(tax.year_turnover, threshold).clamp(0, 100),
                Hint::Threshold {
                    year: tax.quarter.year(),
                    turnover: tax.year_turnover,
                    threshold,
                },
                (tax.year_turnover, threshold),
            )
        });
    let close_to = near.is_some();
    view! {
        <div class="stats tax-stats">
            <div class="stat-tax">
                <div class="hero-card" data-tilt="">
                    <span class="hero-label">{icon(Icon::Percent)}{tr(lang, Key::TaxTurnover)}</span>
                    {(subtitle != Subtitle::NotCounted).then(|| view! {
                        <span class="hero-sum">{move || drams(lang.get(), sum)}</span>
                    })}
                    <span class="hero-note">{move || subtitle.text(lang.get())}</span>
                </div>
            </div>
            {income.map(|income| view! {
                <div class="stat">
                    <span class="stat-title">{icon(Icon::Up)}{tr(lang, Key::HomeIncome)}</span>
                    <span class="stat-value">{move || i18n::lumas(lang.get(), income)}</span>
                </div>
            })}
            {threshold.map(|(percent, hint, (turnover, threshold))| view! {
                <div class="stat tax-threshold">
                    <span class="stat-title">{icon(Icon::Shield)}{tr(lang, Key::TaxThresholdTitle)}</span>
                    <span class="stat-value">{move || share(lang.get(), turnover, threshold)}</span>
                    <svg class="meter" viewBox="0 0 100 4" preserveAspectRatio="none" aria-hidden="true">
                        <rect class="meter-track" width="100" height="4" rx="2" />
                        <rect class="meter-fill" class:near=close_to width=percent height="4" rx="2" />
                    </svg>
                    // У порога — не спокойные слова доли, а предупреждение под
                    // карточками (`near`, задача 141): одно вместо другого.
                    {(!close_to).then(|| view! { <span class="stat-note">{move || hint.text(lang.get())}</span> })}
                </div>
            })}
        </div>
        {about_now.then(|| view! { <p class="hint">{tr(lang, Key::TaxClosedNow)}</p> })}
        // Закрытый квартал года, который потом отметили
        // микропредпринимательством (задача 100): расходится он со снимком
        // из-за отметки, и окно говорит это, а не только «сейчас иначе».
        {(closing.is_some() && tax.regime == Regime::Micro).then(|| view! {
            <p role="alert">{tr(lang, Key::ReportMicro)}</p>
        })}
        {alerts.into_iter().map(|alert| view! {
            <p role="alert">{move || alert.text(lang.get())}</p>
        }).collect_view()}
        {near.map(|near| view! { <p class="warning">{move || near.text(lang.get())}</p> })}
        // Доля порога — на карточке выше, а не подсказкой.
        {hints.into_iter().filter(|hint| !matches!(hint, Hint::Threshold { .. })).map(|hint| view! {
            <p class="hint">{move || hint.text(lang.get())}</p>
        }).collect_view()}
        {turnover.then(|| view! { <p class="hint">{tr(lang, Key::RelatedShare)}</p> })}
    }
    .into_any()
}

/// Строка расчёта по полям формы ՊԵԿ (приказ 299-Ն): доход, ставка, налог
/// по ставке, у строк с вычетом — расходы, вычет, перенос и предел.
#[component]
fn LineCard(lang: ReadSignal<Lang>, line: Line) -> impl IntoView {
    let Line {
        kind,
        income,
        rate,
        gross,
        deduction,
        tax,
    } = line;
    let pair = move |label: String, value: String| {
        view! {
            <div>
                <dt>{label}</dt>
                <dd>{value}</dd>
            </div>
        }
    };
    view! {
        <section class="tax-line">
            <h3>{move || t(lang.get(), kind_key(kind))}</h3>
            <p class="hint">{move || fill(t(lang.get(), Key::TaxRow), &[&kind.row().to_string()])}</p>
            {move || {
                let lang = lang.get();
                let mut rows = vec![
                    pair(t(lang, Key::LedgerIncome).to_owned(), drams(lang, income)),
                    pair(t(lang, Key::TaxLineRate).to_owned(), percent(lang, rate)),
                    pair(t(lang, Key::TaxLineGross).to_owned(), drams(lang, gross)),
                ];
                if let Some(deduction) = deduction {
                    rows.push(pair(t(lang, Key::TaxLineExpenses).to_owned(), drams(lang, deduction.expenses)));
                    if deduction.shared > 0 && deduction.attributed > 0 {
                        rows.push(pair(t(lang, Key::TaxLineShared).to_owned(), drams(lang, deduction.shared)));
                    }
                    rows.push(pair(
                        fill(t(lang, Key::TaxLineDeduction), &[&percent(lang, deduction.percent)]),
                        drams(lang, deduction.current),
                    ));
                    rows.push(pair(t(lang, Key::TaxLineCarryIn).to_owned(), drams(lang, deduction.carry_in)));
                    rows.push(pair(
                        fill(t(lang, Key::TaxLineFloor), &[&percent(lang, deduction.floor_percent)]),
                        drams(lang, deduction.floor),
                    ));
                }
                rows.push(pair(t(lang, Key::TaxLineTax).to_owned(), drams(lang, tax)));
                if let Some(deduction) = deduction {
                    rows.push(pair(t(lang, Key::TaxLineCarryOut).to_owned(), drams(lang, deduction.carry_out)));
                }
                view! { <dl class="pairs">{rows}</dl> }
            }}
            {deduction.is_none().then(|| view! { <p class="hint">{tr(lang, Key::TaxLineNoDeduction)}</p> })}
        </section>
    }
}

/// Подпись под суммой налога на экране.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Subtitle {
    NoIncome,
    /// Закрытый квартал без строк: дохода нет в снимке.
    FiledNoIncome,
    /// Строк нет, а доход или пропуск есть.
    NotCounted,
    /// Одна строка: доход и ставка, как в дизайне.
    One(i64, Percent),
    Several,
}

impl Subtitle {
    fn text(self, lang: Lang) -> String {
        match self {
            Self::NoIncome => t(lang, Key::TaxNoIncome).to_owned(),
            Self::FiledNoIncome => t(lang, Key::TaxFiledNoIncome).to_owned(),
            Self::NotCounted => t(lang, Key::TaxNotCounted).to_owned(),
            Self::One(income, rate) => fill(
                t(lang, Key::TaxIncomeTimesRate),
                &[&drams(lang, income), &percent(lang, rate)],
            ),
            Self::Several => t(lang, Key::TaxSeveralLines).to_owned(),
        }
    }
}

/// Что окно обязано сказать о квартале — красным: число без этого неполно
/// или уже не всё (Правило 6). Их же говорит экран чисел для расчёта,
/// когда чисел нет (`ui/report.rs`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Alert {
    Left {
        from: Date,
        why: Leaving,
        threshold: Option<i64>,
        /// Ушёл с микропредпринимательства по порогу, а заявление о налоге
        /// с оборота отмечено поданным позже срока (задача 139).
        late: Option<Date>,
        /// Ушёл с микропредпринимательства по порогу и заявлению, а доход по
        /// коду, закрывающему налог с оборота, был в этом году до дня ухода
        /// или в сам этот день: дня налога с оборота нет вовсе (задача 151).
        at_joining: bool,
        /// День, когда кончилась связь ՍՊԸ (`Related::Ended`): у ухода по
        /// связанности — свои слова (ревью налога этапа 5а задачи 148).
        link_ended: Option<Date>,
    },
    Unrated(usize),
    YearUnrated(usize),
    Unreadable(usize),
    Previous(Quarter),
    Unassigned(usize),
    NoCodes,
    Unallocated(usize),
    Undirected(usize),
    NoRule(IncomeKind),
    Excluded(String, Date),
    /// Код профиля закрывает микропредпринимательство (задача 100).
    MicroExcluded(String, Date),
    /// Код похож на вид, которому кодекс словами закрывает режим (задача 101).
    MicroDoubtful(String),
    /// Год микропредпринимательства: строк без курса, нечитаемых записей —
    /// оборот для порога без них неизвестен; кодов нет — не узнать,
    /// не закрыт ли режим; доходов «аренда, проценты, роялти» (задача 100).
    MicroUnrated(usize),
    MicroUnreadable(usize),
    MicroNoCodes,
    MicroRent(usize),
    CateringPlace,
    /// ՍՊԸ не ответил, есть ли у него взаимосвязанные лица
    /// (`Gaps::related`, задача 148, этап 2).
    RelatedUnknown,
}

impl Alert {
    pub(super) fn text(&self, lang: Lang) -> String {
        let count = |count: usize| i18n::integer(lang, count as i64);
        match self {
            Self::Left {
                from,
                why,
                threshold,
                late,
                at_joining,
                link_ended,
            } => {
                let limit = threshold
                    .map(|limit| drams(lang, limit))
                    .unwrap_or_default();
                match why {
                    Leaving::Threshold => fill(
                        t(lang, Key::TaxLeftThreshold),
                        &[&i18n::date(lang, *from), &limit],
                    ),
                    Leaving::Code(code) if *at_joining => fill(
                        t(lang, Key::TaxJoinedCode),
                        &[&i18n::date(lang, *from), &code.to_string()],
                    ),
                    Leaving::Code(code) => fill(
                        t(lang, Key::TaxLeftCode),
                        &[&i18n::date(lang, *from), &code.to_string()],
                    ),
                    Leaving::PreviousYear => fill(t(lang, Key::TaxLeftPrevious), &[&limit]),
                    Leaving::MicroThreshold => match late {
                        Some(applied) => fill(
                            t(lang, Key::TaxLeftMicroOutside),
                            &[
                                &i18n::date(lang, *from),
                                &limit,
                                &i18n::date(lang, *applied),
                            ],
                        ),
                        None => fill(
                            t(lang, Key::TaxLeftMicroThreshold),
                            &[&i18n::date(lang, *from), &limit],
                        ),
                    },
                    Leaving::MicroPreviousYear => {
                        fill(t(lang, Key::TaxLeftMicroPrevious), &[&limit])
                    }
                    Leaving::MicroCode(code) => fill(
                        t(lang, Key::TaxLeftMicroCode),
                        &[&i18n::date(lang, *from), &code.to_string()],
                    ),
                    // День связи из профиля, а не день ухода: в следующие годы
                    // уход — с 1 января (ревью этапа 3 задачи 148).
                    Leaving::Related(since) => match link_ended {
                        Some(until) => fill(
                            t(lang, Key::TaxLeftRelatedEnded),
                            &[&i18n::date(lang, *since), &i18n::date(lang, *until)],
                        ),
                        None => fill(t(lang, Key::TaxLeftRelated), &[&i18n::date(lang, *since)]),
                    },
                    // Заявление на первый год без связи подано позже срока
                    // (KV-148): уход — с 1 января этого года.
                    Leaving::LateAfterRelated { until, filed, due } => fill(
                        t(lang, Key::TaxAfterRelatedLate),
                        &[
                            &i18n::date(lang, *until),
                            &from.year().to_string(),
                            &i18n::date(lang, *filed),
                            &i18n::date(lang, *due),
                        ],
                    ),
                }
            }
            Self::Unrated(rows) => fill(t(lang, Key::TaxUnrated), &[&count(*rows)]),
            Self::YearUnrated(rows) => fill(t(lang, Key::TaxYearUnrated), &[&count(*rows)]),
            Self::Unreadable(records) => {
                fill(t(lang, Key::TaxUnreadableRecords), &[&count(*records)])
            }
            Self::Previous(quarter) => fill(
                t(lang, Key::TaxPreviousIncomplete),
                &[&i18n::quarter(lang, *quarter)],
            ),
            Self::Unassigned(rows) => fill(t(lang, Key::TaxUnassigned), &[&count(*rows)]),
            Self::NoCodes => t(lang, Key::TaxNoCodes).to_owned(),
            Self::Unallocated(rows) => fill(t(lang, Key::TaxUnallocated), &[&count(*rows)]),
            Self::Undirected(rows) => fill(t(lang, Key::TaxUndirected), &[&count(*rows)]),
            Self::NoRule(kind) => fill(t(lang, Key::TaxNoRule), &[t(lang, kind_key(*kind))]),
            Self::Excluded(code, from) => fill(
                t(lang, Key::ActivityExcluded),
                &[code, &i18n::date(lang, *from)],
            ),
            Self::MicroExcluded(code, from) => fill(
                t(lang, Key::MicroExcluded),
                &[code, &i18n::date(lang, *from)],
            ),
            Self::MicroDoubtful(code) => fill(t(lang, Key::MicroDoubtful), &[code]),
            Self::MicroUnrated(rows) => fill(t(lang, Key::TaxMicroUnrated), &[&count(*rows)]),
            Self::MicroUnreadable(records) => {
                fill(t(lang, Key::TaxMicroUnreadable), &[&count(*records)])
            }
            Self::MicroNoCodes => t(lang, Key::TaxMicroNoCodes).to_owned(),
            Self::MicroRent(rows) => fill(t(lang, Key::TaxMicroRent), &[&count(*rows)]),
            Self::CateringPlace => t(lang, Key::TaxCateringPlace).to_owned(),
            Self::RelatedUnknown => t(lang, Key::TaxRelatedUnknown).to_owned(),
        }
    }
}

/// Предупреждения квартала `tax`; `link_ended` — день конца связи ՍՊԸ из
/// профиля (`Related::until`), если она кончилась.
pub(super) fn alerts(tax: &QuarterTax, link_ended: Option<Date>) -> Vec<Alert> {
    let mut alerts = Vec::new();
    if let Regime::Left { from, why } = tax.regime {
        alerts.push(Alert::Left {
            from,
            why,
            threshold: tax.threshold,
            late: tax.applied_outside,
            at_joining: matches!(why, Leaving::Code(_))
                && tax.joined.is_some_and(|joined| from <= joined.from),
            link_ended,
        });
    }
    let gaps = &tax.gaps;
    // Без ответа ՍՊԸ о взаимосвязанных лицах не узнать, идёт ли режим
    // вовсе, — первым из пропусков (задача 148, этап 2).
    if gaps.related {
        alerts.push(Alert::RelatedUnknown);
    }
    // У года микропредпринимательства налога нет: пропуски говорят о пороге
    // и режиме (задача 100).
    let micro = tax.micro();
    if gaps.unrated > 0 {
        alerts.push(if micro {
            Alert::MicroUnrated(gaps.unrated)
        } else {
            Alert::Unrated(gaps.unrated)
        });
    }
    if gaps.year_unrated > 0 {
        alerts.push(Alert::YearUnrated(gaps.year_unrated));
    }
    if gaps.unreadable > 0 {
        alerts.push(if micro {
            Alert::MicroUnreadable(gaps.unreadable)
        } else {
            Alert::Unreadable(gaps.unreadable)
        });
    }
    if let Some(quarter) = gaps.previous {
        alerts.push(Alert::Previous(quarter));
    }
    if gaps.micro_rent > 0 {
        alerts.push(Alert::MicroRent(gaps.micro_rent));
    }
    if gaps.no_codes {
        alerts.push(if micro {
            Alert::MicroNoCodes
        } else {
            Alert::NoCodes
        });
    } else if gaps.unassigned > 0 {
        alerts.push(Alert::Unassigned(gaps.unassigned));
    }
    if gaps.unallocated > 0 {
        alerts.push(Alert::Unallocated(gaps.unallocated));
    }
    if gaps.undirected > 0 {
        alerts.push(Alert::Undirected(gaps.undirected));
    }
    alerts.extend(gaps.no_rule.iter().map(|kind| Alert::NoRule(*kind)));
    // У года микропредпринимательства коды — закрывающие его (задача 100).
    alerts.extend(tax.excluded_codes.iter().map(|(code, from)| {
        if micro {
            Alert::MicroExcluded(code.to_string(), *from)
        } else {
            Alert::Excluded(code.to_string(), *from)
        }
    }));
    // Коды, похожие на закрытые словами виды (задача 101): ядро даёт их
    // только в году микропредпринимательства.
    alerts.extend(
        tax.doubtful_codes
            .iter()
            .map(|code| Alert::MicroDoubtful(code.to_string())),
    );
    if tax.place_unknown() {
        alerts.push(Alert::CateringPlace);
    }
    alerts
}

/// Что окно говорит о квартале спокойно: вычет, которого не было, перенос
/// до программы, оборот года.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Hint {
    /// Перенос из расчётов до программы неизвестен у цепочки от квартала:
    /// слова называют x.11 прошлого расчёта, только когда он той же формы
    /// (`report::carry_unknown_words`, задача 178).
    CarryUnknown(Quarter),
    /// Перенос вычета через год микропредпринимательства цепочка не несёт
    /// (`QuarterTax::carry_dropped`, задача 139).
    CarryThroughMicro(u16),
    /// То же, когда перенос кончает сам закон (`QuarterTax::carry_cut`): год и
    /// день правила.
    CarryCutByMicro(u16, Date),
    /// Какой перенос годится после года микропредпринимательства
    /// (`QuarterTax::carry_after_micro`): год и день правила.
    CarryOnlyAfterMicro(u16, Date),
    /// В переносе может быть остаток из расчётов до года
    /// микропредпринимательства (`QuarterTax::carry_kept`).
    CarryKept,
    /// Налог с оборота после ухода с микропредпринимательства по заявлению
    /// (`QuarterTax::joined`, задача 139): с какого дня и по какому прочтению.
    Joined {
        from: Date,
        applied: Date,
    },
    NoDocument(usize),
    PaymentOnly(usize),
    Excluded(usize),
    NonCulinary(usize),
    MicroServices(usize),
    /// Вычет есть, а услуг микропредпринимателей не отмечено: день правила.
    MicroServicesAsk(Date),
    NoBase(usize),
    Split(usize),
    IncomeRow(usize),
    CateringDeclared,
    Threshold {
        year: u16,
        turnover: i64,
        threshold: i64,
    },
}

impl Hint {
    fn text(&self, lang: Lang) -> String {
        let count = |count: usize| i18n::integer(lang, count as i64);
        match self {
            Self::CarryUnknown(start) => t(lang, report::carry_unknown_words(*start)).to_owned(),
            Self::CarryThroughMicro(year) => {
                fill(t(lang, Key::TaxCarryThroughMicro), &[&year.to_string()])
            }
            Self::CarryOnlyAfterMicro(year, from) => fill(
                t(lang, Key::TaxCarryOnlyAfterMicro),
                &[&year.to_string(), &i18n::date(lang, *from)],
            ),
            Self::CarryCutByMicro(year, from) => fill(
                t(lang, Key::TaxCarryCutByMicro),
                &[&year.to_string(), &i18n::date(lang, *from)],
            ),
            Self::CarryKept => t(lang, Key::TaxCarryKept).to_owned(),
            Self::Joined { from, applied } => fill(
                t(lang, Key::TaxJoined),
                &[&i18n::date(lang, *from), &i18n::date(lang, *applied)],
            ),
            Self::NoDocument(rows) => fill(t(lang, Key::TaxRefusedNoDocument), &[&count(*rows)]),
            Self::PaymentOnly(rows) => fill(t(lang, Key::TaxRefusedPayment), &[&count(*rows)]),
            Self::Excluded(rows) => fill(t(lang, Key::TaxRefusedExcluded), &[&count(*rows)]),
            Self::NonCulinary(rows) => fill(t(lang, Key::TaxRefusedNonCulinary), &[&count(*rows)]),
            Self::MicroServices(rows) => {
                fill(t(lang, Key::TaxRefusedMicroServices), &[&count(*rows)])
            }
            Self::MicroServicesAsk(from) => fill(
                t(lang, Key::TaxMicroServicesAsk),
                &[
                    &i18n::date(lang, *from),
                    t(lang, Key::OpNature),
                    t(lang, Key::NatureMicroServices),
                ],
            ),
            Self::NoBase(rows) => fill(t(lang, Key::TaxRefusedNoBase), &[&count(*rows)]),
            Self::Split(rows) => fill(t(lang, Key::TaxRefusedSplit), &[&count(*rows)]),
            Self::IncomeRow(rows) => fill(t(lang, Key::TaxRefusedIncomeRow), &[&count(*rows)]),
            Self::CateringDeclared => fill(
                t(lang, Key::TaxCateringDeclared),
                &[t(lang, Key::KindCateringOther)],
            ),
            Self::Threshold {
                year,
                turnover,
                threshold,
            } => {
                // Доля порога — целыми процентами, с отбросом ([`share`]).
                // Меньше процента у ненулевого оборота — «меньше 1 %», а не
                // «0 %»: ноль читался бы «оборота нет» (полный прогон
                // 2026-11-10, п. 20).
                let tiny = share_percent(*turnover, *threshold) == 0 && *turnover > 0;
                let percent = share(lang, *turnover, *threshold);
                let (year, turnover, threshold) = (
                    year.to_string(),
                    drams(lang, *turnover),
                    drams(lang, *threshold),
                );
                if tiny {
                    // По-армянски порог стоит перед процентом: «շեմի 1%-ից պակաս».
                    let one = i18n::percent(lang, 100);
                    let args: [&str; 4] = match lang {
                        Lang::Am => [&year, &turnover, &threshold, &one],
                        Lang::Ru | Lang::En => [&year, &turnover, &one, &threshold],
                    };
                    return fill(t(lang, Key::TaxThresholdUnderOne), &args);
                }
                fill(
                    t(lang, Key::TaxThreshold),
                    &[&year, &turnover, &percent, &threshold],
                )
            }
        }
    }
}

/// Оборот года квартала у порога — предупреждением на экране налога вместо
/// спокойной доли (`Hint::Threshold`), пока год идёт (задача 141): у года,
/// который кончился, порог уже не перейти, и доля — просто число. Часы без
/// даты — год считается идущим: лишнее предупреждение безопаснее пропущенного.
fn near(tax: &QuarterTax, today: Option<Date>) -> Option<Near> {
    let near = Near::of(tax)?;
    today
        .is_none_or(|today| today.year() <= near.year)
        .then_some(near)
}

/// Подсказки квартала; `near` — об обороте у порога уже говорит
/// предупреждение ([`near`]), и доли порога среди них нет.
fn hints(tax: &QuarterTax, near: bool) -> Vec<Hint> {
    let mut hints = Vec::new();
    // Переход по заявлению — если на налоге с оборота был хоть день: доход по
    // закрывающему коду в день перехода (ревью задачи 139) или раньше в этом
    // году (задача 151) не даёт и дня, и об этом говорит предупреждение
    // (`Alert::Left`, `at_joining`).
    if let Some(joined) = tax.joined
        && !matches!(tax.regime, Regime::Left { from, why: Leaving::Code(_) } if from <= joined.from)
    {
        hints.push(Hint::Joined {
            from: joined.from,
            applied: joined.applied,
        });
    }
    if let Some(start) = tax.carry_unknown {
        hints.push(Hint::CarryUnknown(start));
    }
    if let Some((year, from)) = tax.carry_after_micro {
        hints.push(Hint::CarryOnlyAfterMicro(year, from));
    }
    if let Some(year) = tax.carry_dropped {
        hints.push(match tax.carry_cut {
            Some(from) => Hint::CarryCutByMicro(year, from),
            None => Hint::CarryThroughMicro(year),
        });
    }
    if tax.carry_kept {
        hints.push(Hint::CarryKept);
    }
    let refused = tax.refused;
    if refused.no_document > 0 {
        hints.push(Hint::NoDocument(refused.no_document));
    }
    if refused.payment_only > 0 {
        hints.push(Hint::PaymentOnly(refused.payment_only));
    }
    if refused.excluded > 0 {
        hints.push(Hint::Excluded(refused.excluded));
    }
    if refused.non_culinary > 0 {
        hints.push(Hint::NonCulinary(refused.non_culinary));
    }
    if refused.micro_services > 0 {
        hints.push(Hint::MicroServices(refused.micro_services));
    } else if let Some(from) = tax.micro_services_unmarked() {
        hints.push(Hint::MicroServicesAsk(from));
    }
    if refused.no_base > 0 {
        hints.push(Hint::NoBase(refused.no_base));
    }
    if refused.split > 0 {
        hints.push(Hint::Split(refused.split));
    }
    if refused.income_row > 0 {
        hints.push(Hint::IncomeRow(refused.income_row));
    }
    if tax.declaration_unknown() {
        hints.push(Hint::CateringDeclared);
    }
    if let Some(threshold) = tax.threshold
        && !near
        && matches!(tax.regime, Regime::Turnover | Regime::Micro)
        && tax.year_turnover > 0
    {
        hints.push(Hint::Threshold {
            year: tax.quarter.year(),
            turnover: tax.year_turnover,
            threshold,
        });
    }
    hints
}

#[cfg(test)]
mod tests {
    use kvartik_core::model::activity::ActivityCode;
    use kvartik_core::model::ledger::{Flow, Nature, Operation, OperationData, Proof};
    use kvartik_core::model::text::Line;

    use super::*;

    /// Срок квартала на карточке главного (задача 141): день уже в подписи
    /// «к уплате до …», и слова о близости — без него: сколько дней,
    /// сегодня, завтра, прошёл.
    #[test]
    fn the_card_says_how_near_the_deadline_is_without_the_day() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let three = fill(
                i18n::plural(lang, 3, Key::DaysOne, Key::DaysFew, Key::DaysMany),
                &[&i18n::integer(lang, 3)],
            );
            let cases = [
                (When::In(3), fill(t(lang, Key::TaxDueIn), &[&three])),
                (When::Tomorrow, t(lang, Key::RemindTomorrow).to_owned()),
                (When::Today, t(lang, Key::RemindToday).to_owned()),
                (When::Overdue, t(lang, Key::TaxDueOverdue).to_owned()),
            ];
            for (when, expected) in cases {
                let got = due_words(lang, when);
                if got != expected {
                    wrong.push(format!("{lang:?} {when:?}: «{got}», а не «{expected}»"));
                }
            }
        }
        assert!(wrong.is_empty(), "близость срока: {wrong:#?}");
    }

    /// Оборот у порога (задача 141): у налога с оборота и у
    /// микропредпринимательства — свои слова о том, что за порогом, а доля —
    /// целыми процентами с отбросом: 19 199 999 из 24 000 000 — 79 %, не 80.
    #[test]
    fn near_the_threshold_speaks_of_its_own_regime() {
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            for (micro, key, turnover, threshold, share) in [
                (false, Key::TaxThresholdNear, 92_000_000, 115_000_000, 8_000),
                (
                    true,
                    Key::TaxMicroThresholdNear,
                    19_199_999,
                    24_000_000,
                    7_900,
                ),
            ] {
                let near = Near {
                    year: 2026,
                    turnover,
                    threshold,
                    micro,
                };
                let expected = fill(
                    t(lang, key),
                    &[
                        "2026",
                        &drams(lang, turnover),
                        &i18n::percent(lang, share),
                        &drams(lang, threshold),
                    ],
                );
                if near.text(lang) != expected {
                    wrong.push(format!(
                        "{lang:?}: «{}», а не «{expected}»",
                        near.text(lang)
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "оборот у порога: {wrong:#?}");
    }

    /// Перенос после микропредпринимательства и услуги микропредпринимателей
    /// (KV-188): слова о законе — с днём правила, когда вернулся по нему, и
    /// прежнее «сверьте», когда закон молчал; просьба отметить расходы — только
    /// пока не отмечен ни один.
    #[test]
    fn the_rules_of_2027_are_said_with_their_day() {
        let law = Date::new(2027, 1, 1).expect("день в календаре");
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let day = i18n::date(lang, law);
            let kind = t(lang, Key::NatureMicroServices);
            for (hint, expected) in [
                (
                    Hint::CarryCutByMicro(2026, law),
                    fill(t(lang, Key::TaxCarryCutByMicro), &["2026", &day]),
                ),
                (
                    Hint::CarryOnlyAfterMicro(2026, law),
                    fill(t(lang, Key::TaxCarryOnlyAfterMicro), &["2026", &day]),
                ),
                (
                    Hint::CarryThroughMicro(2026),
                    fill(t(lang, Key::TaxCarryThroughMicro), &["2026"]),
                ),
                (Hint::CarryKept, t(lang, Key::TaxCarryKept).to_owned()),
                (
                    Hint::MicroServices(3),
                    fill(t(lang, Key::TaxRefusedMicroServices), &["3"]),
                ),
                (
                    Hint::MicroServicesAsk(law),
                    fill(
                        t(lang, Key::TaxMicroServicesAsk),
                        &[&day, t(lang, Key::OpNature), kind],
                    ),
                ),
            ] {
                let got = hint.text(lang);
                if got != expected || got.contains("{}") {
                    wrong.push(format!("{lang:?}: «{got}», а не «{expected}»"));
                }
            }
        }
        assert!(wrong.is_empty(), "слова правил 2027 года: {wrong:#?}");
    }

    /// Вычет из расчётов до 2026 года — года микропредпринимательства, с которого
    /// ИП ушёл в I квартале, — дошёл до I квартала 2027-го: сумма прежняя, а
    /// подсказка о нём говорит (`QuarterTax::carry_kept`, KV-188; решение человека
    /// 2027-01-01). Кварталу 2026 года, где правила ещё нет, — не говорит. Числа — в тесте ядра
    /// `an_old_carry_kept_by_a_return_in_2026_is_named_from_2027`: I квартал
    /// 2027-го — 225 000 ֏.
    #[test]
    fn an_old_carry_that_reached_2027_is_said() {
        let day = |year, month, day| Date::new(year, month, day).expect("день в календаре");
        let record = |flow, date, drams| {
            let expense = flow == Flow::Expense;
            Operation::create(
                OperationData {
                    flow,
                    date,
                    paid: None,
                    amount: Money::new(drams, Currency::Amd),
                    rate: None,
                    text: Line::new("Дизайн сайта").expect("текст"),
                    client: None,
                    supplier: Line::default(),
                    proof: expense.then_some(Proof::SettlementInvoice),
                    nature: expense.then_some(Nature::Ordinary),
                    cost: None,
                    activity: None,
                    income_kind: None,
                    attachments: Vec::new(),
                },
                Timestamp::from_unix_millis(1_798_761_600_000),
            )
            .expect("годная запись")
        };
        let operations = [
            record(Flow::Income, day(2025, 10, 1), 1_200_000),
            record(Flow::Expense, day(2025, 10, 2), 34_750_000),
            record(Flow::Income, day(2026, 3, 10), 30_000_000),
            record(Flow::Income, day(2027, 1, 15), 5_000_000),
        ];
        let mut profile = ProfileData {
            activities: vec![ActivityCode::parse("90.01.0").expect("код")],
            ..ProfileData::default()
        };
        profile.micro.insert(2026);
        profile.turnover_after_micro.insert(2026, day(2026, 3, 20));
        let books = Books {
            documents: &[],
            operations: &operations,
            profile: Some(&profile),
            closings: &[],
            openings: &[],
            paid: &[],
            employees: &[],
            salaries: &[],
            payroll_unreadable: 0,
            unreadable: 0,
        };
        let mut wrong = Vec::new();
        for (year, number, tax_due, said) in [(2026, 1, 1_350_000, false), (2027, 1, 225_000, true)]
        {
            let quarter = Quarter::new(year, number).expect("квартал есть");
            let tax = turnover::quarter(books, quarter);
            let hints = hints(&tax, false);
            if tax.tax != tax_due || hints.contains(&Hint::CarryKept) != said {
                wrong.push(format!("{quarter:?}: {}, {hints:?}", tax.tax));
            }
        }
        assert!(wrong.is_empty(), "прежний перенос на экране: {wrong:#?}");
    }

    /// Доля порога (полный прогон 2026-11-10, п. 20): у оборота меньше процента
    /// порога — «меньше 1 %», а не «0 %», по-армянски — порог перед процентом;
    /// у нулевого оборота — «0 %»; ровно процент и больше — целыми процентами
    /// с отбросом.
    #[test]
    fn a_tiny_share_of_the_threshold_is_not_zero() {
        let threshold = 115_000_000;
        let hint = |turnover| Hint::Threshold {
            year: 2026,
            turnover,
            threshold,
        };
        let mut wrong = Vec::new();
        for lang in Lang::ALL {
            let one = i18n::percent(lang, 100);
            let (year, small, limit) = (
                "2026".to_owned(),
                drams(lang, 638_205),
                drams(lang, threshold),
            );
            let args: [&str; 4] = match lang {
                Lang::Am => [&year, &small, &limit, &one],
                Lang::Ru | Lang::En => [&year, &small, &one, &limit],
            };
            let cases = [
                (
                    hint(638_205),
                    fill(t(lang, Key::TaxThresholdUnderOne), &args),
                ),
                (
                    hint(0),
                    fill(
                        t(lang, Key::TaxThreshold),
                        &[&year, &drams(lang, 0), &i18n::percent(lang, 0), &limit],
                    ),
                ),
                (
                    hint(1_150_000),
                    fill(
                        t(lang, Key::TaxThreshold),
                        &[&year, &drams(lang, 1_150_000), &one, &limit],
                    ),
                ),
                (
                    hint(114_999_999),
                    fill(
                        t(lang, Key::TaxThreshold),
                        &[
                            &year,
                            &drams(lang, 114_999_999),
                            &i18n::percent(lang, 9_900),
                            &limit,
                        ],
                    ),
                ),
            ];
            for (hint, expected) in cases {
                let got = hint.text(lang);
                if got != expected {
                    wrong.push(format!("{lang:?}: «{got}», а не «{expected}»"));
                }
            }
        }
        assert!(wrong.is_empty(), "доля порога: {wrong:#?}");
    }
}
