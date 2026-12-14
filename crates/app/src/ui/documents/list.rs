//! Список счетов и актов (задача 119 — файлом из `documents.rs`; «Kvartik
//! Night», задача 168, этап 3, стр. 13 дизайна): над списком — сколько
//! показано и сколько ждут оплаты, «Новый акт» и «Новый счёт»; поиск, вид со
//! счётчиками (все, счета, акты, черновики), меню статуса, периода
//! и сортировки; строки — по месяцам или подряд и страницами, на широком —
//! таблицей. Что подходит и в каком порядке, решает ядро
//! (`model::document::listing`), здесь — разметка. Период, порядок и «по
//! месяцам» помнит устройство (`Device::docs_look`). На главном экране —
//! счета, которые ждут оплаты, и напоминание об отметке ՊԵԿ. Состояние,
//! команды и общие помощники — в `mod.rs`.

use kvartik_core::model::document::listing::{self, Filter, Look, Period, Sort, View, Wanted};

use super::*;
use crate::store::device::Device;
use crate::ui::icon::{Glyph, glyph};
use crate::ui::menu::{Menu, Pick};

/// Слова вида списка.
const fn view_key(view: View) -> Key {
    match view {
        View::All => Key::FilterAll,
        View::Invoices => Key::NavDocuments,
        View::Acts => Key::FilterActs,
        View::Drafts => Key::FilterDrafts,
    }
}

/// Слова статуса в меню.
const fn wanted_key(wanted: Wanted) -> Key {
    match wanted {
        Wanted::Any => Key::WantedAny,
        Wanted::Awaiting => Key::HomeAwaiting,
        Wanted::Overdue => Key::WantedOverdue,
        Wanted::Paid => Key::WantedPaid,
        Wanted::Annulled => Key::WantedAnnulled,
    }
}

/// Слова порядка в меню.
const fn sort_key(sort: Sort) -> Key {
    match sort {
        Sort::Newest => Key::SortNewest,
        Sort::Oldest => Key::SortOldest,
        Sort::AmountDown => Key::SortAmountDown,
        Sort::AmountUp => Key::SortAmountUp,
        Sort::Client => Key::SortClient,
        Sort::Due => Key::SortDue,
    }
}

/// Периоды меню без своего — по порядку.
const PERIODS: [(Period, Key); 4] = [
    (Period::All, Key::PeriodAll),
    (Period::ThisQuarter, Key::PeriodThisQuarter),
    (Period::LastQuarter, Key::PeriodLastQuarter),
    (Period::ThisYear, Key::PeriodThisYear),
];

/// Период словами кнопки меню: свой — днями.
fn period_words(lang: Lang, period: Period) -> String {
    match period {
        Period::Between(from, until) => fill(
            t(lang, Key::PeriodBetween),
            &[
                &i18n::date(lang, from.min(until)),
                &i18n::date(lang, from.max(until)),
            ],
        ),
        other => PERIODS
            .iter()
            .find(|(known, _)| *known == other)
            .map_or_else(String::new, |(_, key)| t(lang, *key).to_owned()),
    }
}

/// Список («Kvartik Night», стр. 13): над ним — сколько показано, сколько
/// ждут оплаты и «Новый акт» с «Новым счётом»; строка «Клиенты» (задача
/// 137); поиск по клиенту и номеру, вид со счётчиками, меню статуса,
/// периода и сортировки; документы по месяцам или подряд — и по страницам;
/// удалённые черновики — по кнопке. Новый счёт на телефоне — ещё и круглой
/// кнопкой «+» внизу, как до этапа 3 (её держит проверка движения).
#[component]
pub(super) fn DocList(ctx: Ctx) -> impl IntoView {
    let Ctx {
        lang,
        documents,
        clients,
        mode,
        notice,
        ..
    } = ctx;
    let query = RwSignal::new(String::new());
    let view_of = RwSignal::new(View::All);
    let wanted = RwSignal::new(Wanted::Any);
    // Период, порядок и «по месяцам» — запись устройства: как человек любит
    // видеть список. Вид и статус — нет: это вопрос на минуту.
    let look = RwSignal::new(Look::read(&Device::new().docs_look().unwrap_or_default()));
    let unsettled = documents.unsettled;
    let limit = RwSignal::new(PAGE);
    let show_deleted = RwSignal::new(false);
    let failure = RwSignal::new(None::<Problem>);
    let busy = RwSignal::new(false);
    let set_look = move |next: Look| {
        look.set(next);
        Device::new().set_docs_look(&next.write());
        limit.set(PAGE);
    };
    // Производные от списка, поиска и выбора — пересчитываются, только когда
    // меняется одно из них (Правило 1).
    let any = Memo::new(move |_| documents.with(|list, _, _| list.iter().any(|d| !d.is_deleted())));
    // Документы без отметки о расчётном документе и их последние дни
    // (задача 23).
    let pending = Memo::new(move |_| {
        documents.with(|list, _, _| {
            settlement::pending(list)
                .iter()
                .map(|item| (item.document.id(), item.due))
                .collect::<BTreeMap<_, _>>()
        })
    });
    let filter = Memo::new(move |_| Filter {
        view: view_of.get(),
        wanted: wanted.get(),
        period: look.with(|look| look.period),
        today: ctx.today,
    });
    // Поиск и «только без отметки» — условия окна поверх фильтра ядра:
    // название клиента у черновика знает только окно.
    let found = move |document: &Document, query: &str, only: bool, lang: Lang| {
        (!only || pending.with(|pending| pending.contains_key(&document.id())))
            && document.matches(query, &client_label(lang, document, clients))
    };
    let shown = Memo::new(move |_| {
        let (query, only, filter) = (query.get(), unsettled.get(), filter.get());
        let sort = look.with(|look| look.sort);
        let lang = lang.get_untracked();
        documents.with(|list, _, _| {
            listing::sorted(list, sort, |document| client_label(lang, document, clients))
                .into_iter()
                .filter(|document| filter.holds(document) && found(document, &query, only, lang))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let counts = Memo::new(move |_| {
        let (query, only, filter) = (query.get(), unsettled.get(), filter.get());
        let lang = lang.get_untracked();
        documents
            .with(|list, _, _| filter.counts(list, |document| found(document, &query, only, lang)))
    });
    // Страница — по месяцам или подряд; у каждого месяца — его документы.
    let months = Memo::new(move |_| {
        let limit = limit.get();
        let (sort, by_month) = look.with(|look| (look.sort, look.by_month));
        shown.with(|shown| {
            let page: Vec<&Document> = shown.iter().take(limit).collect();
            if page.is_empty() {
                Vec::new()
            } else if by_month {
                listing::by_month(&page, sort)
                    .into_iter()
                    .map(|(month, list)| {
                        (Some(month), list.into_iter().cloned().collect::<Vec<_>>())
                    })
                    .collect()
            } else {
                vec![(None, page.into_iter().cloned().collect())]
            }
        })
    });
    // Сколько из показанных ждут оплаты — под заголовком (стр. 13).
    let waiting = Memo::new(move |_| {
        shown.with(|shown| {
            shown
                .iter()
                .filter(|document| {
                    Wanted::Awaiting.holds(document, ctx.today_or(document.data().date))
                })
                .count()
        })
    });
    let deleted = Memo::new(move |_| {
        documents.with(|list, _, _| {
            Document::deleted(list)
                .into_iter()
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let unreadable = Memo::new(move |_| documents.with(|_, _, unreadable| unreadable));
    // Номера, которые выдали два устройства порознь (задача 41): слияние
    // копий оставило оба документа.
    let repeated =
        Memo::new(move |_| documents.with(|list, _, _| Document::repeated_numbers(list)));
    // Один черновик, выпущенный на двух устройствах (задача 174): оба выпуска
    // остались, и окно называет их ссылками на карточки.
    let twins = Memo::new(move |_| {
        documents.with(|list, _, _| {
            Document::issued_twice(list)
                .into_iter()
                .map(|group| group.into_iter().cloned().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        })
    });
    // Акты больше счёта — после слияния двух устройств, где каждое выпустило
    // свой акт (задача 174): доход по ним больше суммы счёта.
    let over_acted = Memo::new(move |_| {
        documents.with(|list, _, _| {
            Document::over_acted(list)
                .into_iter()
                .map(|(invoice, over)| (invoice.clone(), over))
                .collect::<Vec<_>>()
        })
    });
    // Живые клиенты — числом в строке «Клиенты» (задача 137); нет ни
    // одного — слова, что документ выписывается клиенту.
    let alive_clients = Memo::new(move |_| {
        clients.with(|list, _| list.iter().filter(|client| !client.is_deleted()).count())
    });
    let has_clients = Memo::new(move |_| alive_clients.get() > 0);
    // Год «этого» месяца — без года в заголовке: сегодня, а часы без даты —
    // год самого свежего документа.
    let this_year = move || {
        ctx.today.map(Date::year).unwrap_or_else(|| {
            shown.with(|shown| {
                shown
                    .iter()
                    .map(|d| d.data().date.year())
                    .max()
                    .unwrap_or(Date::MIN_YEAR)
            })
        })
    };

    let restore = move |id: RecordId| {
        act(ctx, busy, failure, id, Change::Restore, move |_| {
            notice.set(Some(Notice::Restored));
        });
    };
    let start = move |doc_kind: DocKind| {
        notice.set(None);
        documents.created.set(0);
        mode.set(Mode::New(doc_kind));
    };
    // Свой период — двумя днями; выбран — сразу днями этого квартала (или
    // прежнего периода), и поля их правят.
    let custom_days = move || match look.with(|look| look.period) {
        Period::Between(from, until) => Some((from, until)),
        other => other
            .span(ctx.today)
            .or_else(|| Period::ThisQuarter.span(ctx.today)),
    };
    let pick_custom = move || {
        if let Some((from, until)) = custom_days() {
            set_look(Look {
                period: Period::Between(from, until),
                ..look.get_untracked()
            });
        }
    };
    let set_day = move |first: bool, text: String| {
        let (Some(day), Some((from, until))) = (Date::from_iso(&text), custom_days()) else {
            return;
        };
        let (from, until) = if first { (day, until) } else { (from, day) };
        set_look(Look {
            period: Period::Between(from, until),
            ..look.get_untracked()
        });
    };
    let is_custom = move || matches!(look.with(|look| look.period), Period::Between(..));

    let menus = move || {
        view! {
            <div class="docs-menus">
                <Menu
                    lang
                    mark=glyph(Glyph::Filter).into_any()
                    label=Signal::derive(move || t(lang.get(), wanted_key(wanted.get())).to_owned())
                    name=Key::DocsStatus
                >
                    <p class="menu-head">{tr(lang, Key::DocsStatus)}</p>
                    {Wanted::ALL
                        .into_iter()
                        .map(|value| view! {
                            <Pick
                                lang
                                label=wanted_key(value)
                                chosen=Signal::derive(move || wanted.get() == value)
                                on_pick=move |()| {
                                    wanted.set(value);
                                    limit.set(PAGE);
                                }
                            />
                        })
                        .collect_view()}
                </Menu>
                <Menu
                    lang
                    mark=icon(Icon::Calendar).into_any()
                    label=Signal::derive(move || period_words(lang.get(), look.with(|look| look.period)))
                    name=Key::DocsPeriod
                >
                    <p class="menu-head">{tr(lang, Key::DocsPeriod)}</p>
                    {PERIODS
                        .into_iter()
                        .map(|(value, key)| view! {
                            <Pick
                                lang
                                label=key
                                chosen=Signal::derive(move || look.with(|look| look.period) == value)
                                on_pick=move |()| set_look(Look { period: value, ..look.get_untracked() })
                            />
                        })
                        .collect_view()}
                    <hr />
                    // «Свой период» меню не закрывает: под ним — два дня.
                    <button
                        type="button"
                        class="pick"
                        aria-pressed=move || if is_custom() { "true" } else { "false" }
                        on:click=move |_| pick_custom()
                    >
                        <span class="label">{tr(lang, Key::PeriodCustom)}</span>
                        {icon(Icon::Check)}
                    </button>
                    {move || is_custom().then(custom_days).flatten().map(|(from, until)| {
                        view! {
                            <div class="period-days">
                                <label>
                                    {tr(lang, Key::PeriodFirst)}
                                    <input
                                        type="date"
                                        prop:value=from.iso()
                                        on:change=move |event| set_day(true, event_target_value(&event))
                                    />
                                </label>
                                <label>
                                    {tr(lang, Key::PeriodLast)}
                                    <input
                                        type="date"
                                        prop:value=until.iso()
                                        on:change=move |event| set_day(false, event_target_value(&event))
                                    />
                                </label>
                            </div>
                        }
                    })}
                </Menu>
                <Menu
                    lang
                    mark=glyph(Glyph::Sort).into_any()
                    label=Signal::derive(move || t(lang.get(), sort_key(look.with(|look| look.sort))).to_owned())
                    name=Key::DocsSort
                    end=true
                >
                    <p class="menu-head">{tr(lang, Key::DocsSort)}</p>
                    {Sort::ALL
                        .into_iter()
                        .map(|value| view! {
                            <Pick
                                lang
                                label=sort_key(value)
                                chosen=Signal::derive(move || look.with(|look| look.sort) == value)
                                on_pick=move |()| set_look(Look { sort: value, ..look.get_untracked() })
                            />
                        })
                        .collect_view()}
                    <hr />
                    <p class="menu-head">{tr(lang, Key::DocsLook)}</p>
                    <label class="choice">
                        <input
                            type="checkbox"
                            prop:checked=move || look.with(|look| look.by_month)
                            on:change=move |event| set_look(Look {
                                by_month: event_target_checked(&event),
                                ..look.get_untracked()
                            })
                        />
                        {tr(lang, Key::DocsByMonth)}
                    </label>
                </Menu>
            </div>
        }
        .into_any()
    };

    view! {
        {move || (unreadable.get() > 0).then(|| view! {
            <p role="alert">
                {move || {
                    let lang = lang.get();
                    fill(t(lang, Key::DocsUnreadable), &[&i18n::integer(lang, unreadable.get() as i64)])
                }}
            </p>
        })}
        // Номера искать в поиске списка: он находит документ и по номеру.
        // Плашкой, как другие слова, которые просят действия: абзац жирным
        // над поиском читался тяжело (глазной прогон задачи 41).
        {move || repeated.with(|list| !list.is_empty()).then(|| view! {
            <div class="notice" role="status">
                <p class="warning">{move || {
                    let lang = lang.get();
                    let named = repeated.with(|list| {
                        list.iter()
                            .map(|&(kind, number)| {
                                fill(t(lang, Key::DocNumbered), &[t(lang, kind_key(kind)), &number.to_string()])
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    });
                    fill(t(lang, Key::DocsRepeated), &[&named])
                }}</p>
                <p>{tr(lang, Key::DocsRepeatedWhy)}</p>
                <a class="button secondary" href=Screen::Settings.href()>
                    <span class="label">{tr(lang, Key::SettingsTitle)}</span>
                </a>
            </div>
        })}
        {move || twins.get().into_iter().map(|group| {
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
        {move || over_acted.get().into_iter().map(|(invoice, over)| {
            let named = invoice.clone();
            view! {
                <div class="notice" role="status">
                    <p class="warning">{move || {
                        let lang = lang.get();
                        fill(t(lang, Key::ActsOverInvoice), &[&title(lang, &named), &i18n::money(lang, over)])
                    }}</p>
                    <DocLinks lang linked=vec![invoice] />
                </div>
            }
        }).collect_view()}
        {move || (documents.created.get() > 0).then(|| view! {
            <p role="status">
                {move || {
                    let lang = lang.get();
                    let count = i18n::integer(lang, documents.created.get() as i64);
                    fill(t(lang, Key::RecurCreated), &[&count])
                }}
            </p>
        })}
        // Сколько показано и ждут оплаты, «Новый акт» и «Новый счёт» — под
        // заголовком справа (стр. 13). На телефоне «Новый счёт» — «+»
        // верхней строки и круглая кнопка внизу, здесь — только акт.
        <div class="docs-head">
            <p class="docs-summary dotted">
                {move || any.get().then(|| view! {
                    <span>{move || documents_count(lang.get(), shown.with(Vec::len))}</span>
                    {move || (waiting.get() > 0).then(|| view! {
                        <span>{move || {
                            let lang = lang.get();
                            fill(t(lang, Key::DocsAwaitingCount), &[&i18n::integer(lang, waiting.get() as i64)])
                        }}</span>
                    })}
                })}
            </p>
            <div class="actions docs-new">
                <button
                    type="button"
                    class="secondary"
                    disabled=move || !has_clients.get()
                    on:click=move |_| start(DocKind::Act)
                >
                    {icon(Icon::Plus)}
                    <span class="label">{tr(lang, Key::DocNewAct)}</span>
                </button>
                <button
                    type="button"
                    class="docs-new-invoice"
                    disabled=move || !has_clients.get()
                    on:click=move |_| start(DocKind::Invoice)
                >
                    {icon(Icon::Plus)}
                    <span class="label">{tr(lang, Key::DocNewInvoice)}</span>
                </button>
            </div>
        </div>
        {move || (!any.get()).then(|| view! { <p class="docs-about">{tr(lang, Key::DocsAbout)}</p> })}
        // Без клиента документ не выписать: слова и «Добавить клиента»
        // плашкой, как другие слова, что просят действия; форма клиента,
        // закрывшись, вернёт сюда (`Router::lead`, задача 137).
        {move || (!has_clients.get()).then(|| view! {
            <div class="notice">
                <p>{tr(lang, Key::DocsNeedClient)}</p>
                <button
                    type="button"
                    class="secondary"
                    on:click=move |_| {
                        clients.new_client();
                        ctx.router.lead(Screen::Clients, Screen::Documents);
                    }
                >
                    {icon(Icon::Plus)}
                    <span class="label">{tr(lang, Key::ClientAdd)}</span>
                </button>
            </div>
        })}
        // Сообщение о сделанном — в карточке, когда она открыта, иначе здесь:
        // дважды на экране оно было бы лишним.
        <Show when=move || !matches!(ctx.router.screen(), Screen::Document(_))>
            <NoticeLine ctx busy failure />
        </Show>
        {move || failure.get().map(|problem| view! { <p role="alert">{tr(lang, problem.key())}</p> })}
        // Клиенты — внутри счетов (задача 137): своей вкладки у них нет, и
        // вход — строкой над поиском, как экраны внутри профиля, с числом
        // живых клиентов.
        <ul class="list docs-clients">
            <li>
                <a class="entry" href=Screen::Clients.href()>
                    <span class="entry-main">
                        <span class="entry-title">{tr(lang, Key::ClientsTitle)}</span>
                        <span class="entry-meta">{move || clients_count(lang.get(), alive_clients.get())}</span>
                    </span>
                    {icon(Icon::Forward)}
                </a>
            </li>
        </ul>
        <Show when=move || any.get()>
            <div class="docs-tools">
                <label class="search-field">
                    <span class="visually-hidden">{tr(lang, Key::DocsSearch)}</span>
                    {icon(Icon::Search)}
                    <input
                        type="search"
                        bind:value=query
                        placeholder=move || t(lang.get(), Key::DocsSearch)
                        autocomplete="off"
                        maxlength=Line::MAX_CHARS.to_string()
                        on:input=move |_| limit.set(PAGE)
                    />
                </label>
                // Вид — со счётчиками при нынешних статусе, периоде и поиске
                // (стр. 13): «Все 12 · Счета 7 · Акты 4 · Черновики 1».
                <div class="seg docs-views" role="group" aria-label=move || t(lang.get(), Key::DocsFilter)>
                    {View::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(at, value)| view! {
                            <button
                                type="button"
                                aria-pressed=move || (view_of.get() == value).to_string()
                                on:click=move |_| {
                                    view_of.set(value);
                                    limit.set(PAGE);
                                }
                            >
                                <span class="label">{tr(lang, view_key(value))}</span>
                                <span class="seg-count">{move || {
                                    i18n::integer(lang.get(), counts.with(|counts| counts[at]) as i64)
                                }}</span>
                            </button>
                        })
                        .collect_view()}
                </div>
                {menus}
            </div>
            // Расчётный документ в системе ՊԵԿ (задача 23): сколько документов
            // без отметки — и список только их.
            {move || {
                let count = pending.with(BTreeMap::len);
                (count > 0 || unsettled.get()).then(|| view! {
                    <div class="notice-row settle-row">
                        <p>{move || {
                            let lang = lang.get();
                            if unsettled.get() {
                                t(lang, Key::SettleShown).to_owned()
                            } else {
                                fill(t(lang, Key::SettlePending), &[&documents_count(lang, count)])
                            }
                        }}</p>
                        <button
                            type="button"
                            class="secondary"
                            on:click=move |_| {
                                unsettled.update(|only| *only = !*only);
                                limit.set(PAGE);
                            }
                        >
                            <span class="label">{move || {
                                let key = if unsettled.get() { Key::SettleShowAll } else { Key::SettleShow };
                                t(lang.get(), key)
                            }}</span>
                        </button>
                    </div>
                })
            }}
            {move || shown.with(Vec::is_empty).then(|| view! {
                <p class="hint">{tr(lang, Key::DocsNotFound)}</p>
            })}
            // Шапка таблицы — на широком (`base.css`); строки сами говорят
            // всё словами, поэтому диктору она не нужна.
            {move || (!shown.with(Vec::is_empty)).then(|| view! {
                <div class="docs-columns" aria-hidden="true">
                    <span>{tr(lang, Key::DocsColDocument)}</span>
                    <span>{tr(lang, Key::DocClient)}</span>
                    <span>{tr(lang, Key::DocsColDate)}</span>
                    <span>{tr(lang, Key::DocDue)}</span>
                    <span class="end">{tr(lang, Key::DocsColAmount)}</span>
                    <span>{tr(lang, Key::DocsStatus)}</span>
                    <span>{tr(lang, Key::DocsColSettle)}</span>
                </div>
            })}
        </Show>
        <For each=move || months.with(|months| months.iter().map(|(month, _)| *month).collect::<Vec<_>>()) key=|month| *month let(month)>
            {month.map(|(year, number)| view! {
                <h2 class="month">{move || i18n::month_heading(lang.get(), year, number, this_year())}</h2>
            })}
            <ul class="list documents">
                <For
                    each=move || months.with(|months| {
                        months.iter().find(|(known, _)| *known == month).map(|(_, list)| list.clone()).unwrap_or_default()
                    })
                    key=|document| (document.id(), document.meta().modified())
                    let(document)
                >
                    <DocEntry ctx document pending />
                </For>
            </ul>
        </For>
        {move || (shown.with(Vec::len) > limit.get()).then(|| view! {
            <button type="button" class="secondary" on:click=move |_| limit.update(|limit| *limit += PAGE)>
                <span class="label">{tr(lang, Key::DocsMore)}</span>
            </button>
        })}
        // Новый счёт — главное действие экрана: на телефоне круглой кнопкой
        // внизу, на широком он над списком и в меню (`ui/nav.rs`).
        <button
            type="button"
            class="fab"
            aria-label=move || t(lang.get(), Key::DocNewInvoice)
            disabled=move || !has_clients.get()
            on:click=move |_| start(DocKind::Invoice)
        >
            {icon(Icon::Plus)}
        </button>
        <Show when=move || { !deleted.with(Vec::is_empty) }>
            <button
                type="button"
                class="secondary"
                aria-expanded=move || show_deleted.get().to_string()
                on:click=move |_| show_deleted.update(|open| *open = !*open)
            >
                <span class="label">{move || {
                    let lang = lang.get();
                    if show_deleted.get() {
                        t(lang, Key::DocsDeletedHide).to_owned()
                    } else {
                        let count = deleted.with(Vec::len) as i64;
                        fill(t(lang, Key::DocsDeleted), &[&i18n::integer(lang, count)])
                    }
                }}</span>
            </button>
            <Show when=move || show_deleted.get()>
                <ul class="documents deleted">
                    <For each=move || deleted.get() key=|document| (document.id(), document.meta().modified()) let(document)>
                        <li>
                            <p class="doc-title">{
                                let document = document.clone();
                                move || title(lang.get(), &document)
                            }</p>
                            <div class="actions">
                                <button
                                    type="button"
                                    class="secondary"
                                    disabled=move || busy.get()
                                    on:click={
                                        let id = document.id();
                                        move |_| restore(id)
                                    }
                                >
                                    <span class="label">{tr(lang, Key::ClientRestore)}</span>
                                </button>
                            </div>
                        </li>
                    </For>
                </ul>
            </Show>
        </Show>
    }
}

/// Значок статуса — рядом со словом (стр. 4): слово говорит, значок
/// и цвет помогают (Правило 4).
fn status_mark(status: Status) -> AnyView {
    match status {
        Status::Paid | Status::Issued | Status::Signed => icon(Icon::Check).into_any(),
        Status::Unpaid | Status::PartlyPaid => icon(Icon::Clock).into_any(),
        Status::Overdue => glyph(Glyph::Alert).into_any(),
        Status::Draft => glyph(Glyph::Pencil).into_any(),
        Status::Annulled => icon(Icon::Close).into_any(),
    }
}

/// Отметка расчётного документа ՊԵԿ в строке списка.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    Settled,
    Receipt,
    /// Без отметки, а пора или будет пора (`settlement::pending`).
    Pending,
}

/// Где клиент документа и валюта — «Германия · EUR»: у выпущенного — из
/// копии реквизитов, у черновика — из записи клиента.
fn client_place(lang: Lang, document: &Document, clients: Clients) -> Vec<String> {
    let country = match document.issued() {
        Some(issued) => issued.buyer().country,
        None => clients.with(|list, _| {
            list.iter()
                .find(|client| client.id() == document.data().client)
                .and_then(|client| client.data().country)
        }),
    };
    country
        .map(|country| country.name(lang).to_owned())
        .into_iter()
        .chain([currency_code(document.data().currency).to_owned()])
        .collect()
}

/// Документ в списке (стр. 13): вид с номером, клиент кружком с инициалами,
/// где он и валюта, дата, срок оплаты, итог и под ним — в драмах (у
/// документа в валюте; на стр. 13 — своим столбцом, но восемь столбцов
/// в список у меню 1280 точек не встают), статус словом и значком
/// и отметка ՊԵԿ. На телефоне — строкой карточки, на широком —
/// строкой таблицы (`base.css`). Вся строка — ссылка: выпущенный
/// открывается карточкой по своему адресу, черновик — формой. Открытый на
/// широком — отмечен (`aria-current`) и подсвечен. В списке без расчётного
/// документа (задача 23) вместо статуса — его срок.
#[component]
pub(super) fn DocEntry(
    ctx: Ctx,
    document: Document,
    pending: Memo<BTreeMap<RecordId, Option<Date>>>,
) -> impl IntoView {
    let Ctx {
        lang,
        clients,
        router,
        ..
    } = ctx;
    let data = document.data();
    let status = document.status(ctx.today_or(data.date));
    let (status_key, status_class) = status_look(status);
    let total = document.total().ok();
    // В драмах — у документа в валюте: по его курсу, а без курса — «—».
    let foreign = data.currency != Currency::Amd;
    let amd = data.total_lumas().ok();
    let date = data.date;
    let due = data
        .due
        .filter(|_| data.kind == DocKind::Invoice && document.annulled().is_none());
    let id = document.id();
    let client = data.client;
    let issued = document.issued().is_some();
    let mark = match document.settlement() {
        _ if !issued || document.annulled().is_some() => None,
        Some(settled) if settled.kind == SettlementKind::Receipt => Some(Mark::Receipt),
        Some(_) => Some(Mark::Settled),
        None if pending.with_untracked(|map| map.contains_key(&id)) => Some(Mark::Pending),
        None => None,
    };
    let href = if issued {
        Screen::Document(id).href()
    } else {
        Screen::Documents.href()
    };
    let label = document.clone();
    let place = document.clone();
    let named = client_label(lang.get_untracked(), &document, clients);
    let settle = move || {
        let today = ctx.today?;
        let due = ctx
            .documents
            .unsettled
            .get()
            .then(|| pending.with(|map| map.get(&id).copied()))??;
        Some(settle_look(lang.get(), due, today))
    };
    // Нет значения — чертой из CSS (`.doc-row .none`): «—» литералом в окне
    // было бы текстом мимо таблицы строк.
    let dash = || view! { <span class="none"></span> };
    view! {
        <li>
            <a
                class="entry doc-row"
                href=href
                aria-current=move || (router.screen() == Screen::Document(id)).then_some("page")
                on:click=move |_| {
                    if !issued {
                        ctx.notice.set(None);
                        ctx.mode.set(Mode::Edit(id));
                    }
                }
            >
                <span class="doc-name">{move || row_title(lang.get(), &document)}</span>
                <span class="doc-client">
                    <Avatar name=named tone=tone(client) />
                    <span class="entry-main">
                        <span class="entry-title">{move || client_label(lang.get(), &label, clients)}</span>
                        <span class="entry-meta">{move || {
                            client_place(lang.get(), &place, clients)
                                .into_iter()
                                .map(|words| view! { <span>{words}</span> })
                                .collect_view()
                        }}</span>
                    </span>
                </span>
                <span class="doc-date">{move || i18n::date(lang.get(), date)}</span>
                <span class="doc-due">{match due {
                    Some(due) => view! { <span>{move || i18n::date(lang.get(), due)}</span> }.into_any(),
                    None => dash().into_any(),
                }}</span>
                // Итог и под ним — в драмах по курсу документа: у документа
                // в валюте, на широком (на телефоне — только итог).
                <span class="doc-sum">
                    <span class="entry-amount">{move || money_text(lang.get(), total)}</span>
                    {foreign.then(|| view! {
                        <span class="doc-amd">{match amd {
                            Some(amd) => view! { <span>{move || i18n::lumas(lang.get(), amd)}</span> }.into_any(),
                            None => dash().into_any(),
                        }}</span>
                    })}
                </span>
                {move || match settle() {
                    Some((text, class)) => view! { <span class=format!("{class} doc-status")>{text}</span> }.into_any(),
                    None => view! {
                        <span class=format!("{status_class} doc-status")>
                            {status_mark(status)}
                            {tr(lang, status_key)}
                        </span>
                    }
                    .into_any(),
                }}
                <span class="doc-settle">{match mark {
                    Some(Mark::Settled) => view! {
                        <span class="settle-mark done">{icon(Icon::Check)}{tr(lang, Key::RowSettled)}</span>
                    }
                    .into_any(),
                    Some(Mark::Receipt) => view! {
                        <span class="settle-mark done">{icon(Icon::Check)}{tr(lang, Key::RowReceipt)}</span>
                    }
                    .into_any(),
                    Some(Mark::Pending) => view! {
                        <span class="settle-mark due">{glyph(Glyph::Alert)}{tr(lang, Key::SettleNone)}</span>
                    }
                    .into_any(),
                    None => ().into_any(),
                }}</span>
            </a>
        </li>
    }
    .into_any()
}

/// Срок расчётного документа словом и класс оформления: слово говорит, цвет
/// помогает (Правило 4). Прошёл, сегодня, до какого дня; правила на день
/// услуги нет — «не отмечен», без срока.
pub(super) fn settle_look(lang: Lang, due: Option<Date>, today: Date) -> (String, &'static str) {
    match due {
        Some(due) if due < today => (t(lang, Key::SettleLate).to_owned(), "status late"),
        Some(due) if due == today => (t(lang, Key::SettleToday).to_owned(), "status waiting"),
        Some(due) => (
            fill(t(lang, Key::SettleBy), &[&i18n::date(lang, due)]),
            "status waiting",
        ),
        None => (t(lang, Key::SettleNone).to_owned(), "status muted"),
    }
}

/// «3 клиента» — по правилам множественного числа языка (задача 137).
fn clients_count(lang: Lang, count: usize) -> String {
    fill(
        plural(
            lang,
            count as u64,
            Key::ClientsOne,
            Key::ClientsFew,
            Key::ClientsMany,
        ),
        &[&i18n::integer(lang, count as i64)],
    )
}

/// «3 документа» — по правилам множественного числа языка.
pub(in crate::ui) fn documents_count(lang: Lang, count: usize) -> String {
    let n = count as u64;
    fill(
        plural(
            lang,
            n,
            Key::DocumentsOne,
            Key::DocumentsFew,
            Key::DocumentsMany,
        ),
        &[&i18n::integer(lang, count as i64)],
    )
}

/// Счета, которые ждут оплаты, — на главном экране (дизайн «Kvartik
/// Design»): кому, номер и срок, сколько осталось и статус словом.
/// Строка — ссылка на карточку счёта. Пока база открывается — пусто, а не
/// «неоплаченных нет»: это было бы неправдой.
///
/// Сам список — из части книги ([`awaiting_list`], задача 161): документы
/// есть, только когда в базе есть данные, а тогда часть книги и так грузит
/// карточка налога над ним. Без живых документов неоплаченных нет — это
/// окно говорит само, без части: первому заходу она не нужна.
#[component]
pub fn Awaiting(lang: ReadSignal<Lang>, documents: Documents, clients: Clients) -> impl IntoView {
    // Сегодня — один раз (Архитектура, «Время — параметр»); часы без даты —
    // списка нет: без сегодня не сказать, что просрочено.
    let today = clock::today();
    let ready = Memo::new(move |_| {
        documents
            .state
            .with(|state| matches!(state, State::Ready { .. }))
    });
    let any = Memo::new(move |_| documents.with(|list, _, _| list.iter().any(|d| !d.is_deleted())));
    let none = move || view! { <p class="hint">{tr(lang, Key::HomeNoneAwaiting)}</p> };
    view! {
        <Show when=move || ready.get() && today.is_some()>
            // «Все счета ›» — справа от заголовка (стр. 12 дизайна, задача 168).
            <div class="section-head">
                <h2>{tr(lang, Key::HomeAwaiting)}</h2>
                <a class="see-all" href=Screen::Documents.href()>{tr(lang, Key::HomeAllInvoices)}{icon(Icon::Forward)}</a>
            </div>
            {move || {
                if any.get() {
                    let view = BookView::Awaiting(lang, documents, clients, today);
                    Suspend::new(super::super::split::dressed(Box::pin(book_view(view)))).into_any()
                } else {
                    none().into_any()
                }
            }}
        </Show>
    }
}

/// Список «ждут оплаты» или слова, что их нет, — уже в части книги
/// ([`Awaiting`]). Пересчитывается, только когда меняются документы
/// (Правило 1).
pub(in crate::ui) fn awaiting_list(
    lang: ReadSignal<Lang>,
    documents: Documents,
    clients: Clients,
    today: Option<Date>,
) -> AnyView {
    let awaiting = Memo::new(move |_| {
        let Some(today) = today else {
            return Vec::new();
        };
        documents.with(|list, _, _| {
            Document::awaiting(list, today)
                .into_iter()
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    view! {
        <Show
            when=move || !awaiting.with(Vec::is_empty)
            fallback=move || view! { <p class="hint">{tr(lang, Key::HomeNoneAwaiting)}</p> }
        >
            <ul class="list">
                <For each=move || awaiting.get() key=|document| (document.id(), document.meta().modified()) let(document)>
                    <AwaitingRow lang document clients today />
                </For>
            </ul>
        </Show>
    }
    .into_any()
}

/// Напоминание на главном экране (задача 23): документы, по которым пора
/// выписать расчётный документ в системе ՊԵԿ — срок наступил или прошёл, —
/// а отметки нет. Нет таких — карточки нет; часы без даты — тоже: без
/// сегодня не сказать, что пора. «Открыть список» открывает список только
/// документов без отметки. Зовёт её часть книги (`ui/tax.rs`), как
/// напоминание о сроках: срок — запись файла правил, а его разбору в главном
/// wasm не место (Правило 1).
#[component]
pub fn SettlementReminder(
    lang: ReadSignal<Lang>,
    documents: Documents,
    today: Option<Date>,
) -> impl IntoView {
    let count = Memo::new(move |_| match today {
        Some(today) => documents.with(|list, _, _| settlement::due_count(list, today)),
        None => 0,
    });
    move || {
        let count = count.get();
        (count > 0).then(|| view! {
            <div class="notice due" role="status">
                {icon(Icon::Document)}
                <p class="reminder">{move || {
                    let lang = lang.get();
                    fill(t(lang, Key::SettleRemind), &[&documents_count(lang, count)])
                }}</p>
                <a class="button" href=Screen::Documents.href() on:click=move |_| documents.show_unsettled()>
                    <span class="label">{tr(lang, Key::SettleOpen)}</span>
                </a>
            </div>
        })
    }
}

/// Счёт в списке «ждут оплаты».
#[component]
pub(super) fn AwaitingRow(
    lang: ReadSignal<Lang>,
    document: Document,
    clients: Clients,
    today: Option<Date>,
) -> impl IntoView {
    let today = today.unwrap_or(document.data().date);
    let status = document.status(today);
    let (status_key, status_class) = status_look(status);
    // Просроченный — на сколько дней (задача 136): «Просрочен» без числа не
    // говорил, давно ли. Просрочен — значит, срок раньше сегодня.
    let late = document
        .data()
        .due
        .filter(|_| status == Status::Overdue)
        .map(|due| u64::try_from(today.days_since(due)).unwrap_or_default());
    let left = document.left().ok();
    let number = document
        .number()
        .map(|number| number.to_string())
        .unwrap_or_default();
    let due = document.data().due;
    let href = Screen::Document(document.id()).href();
    view! {
        <li>
            <a class="entry" href=href>
                <span class="entry-main">
                    <span class="entry-title">{move || client_label(lang.get(), &document, clients)}</span>
                    <span class="entry-meta">
                        <span>{number}</span>
                        {due.map(|due| view! {
                            <span>{move || {
                                let lang = lang.get();
                                fill(t(lang, Key::DueBy), &[&i18n::date(lang, due)])
                            }}</span>
                        })}
                    </span>
                </span>
                <span class="entry-side">
                    <span class="entry-amount">{move || money_text(lang.get(), left)}</span>
                    <span class=status_class>{move || {
                        let lang = lang.get();
                        match late {
                            Some(days) => {
                                let count = fill(
                                    plural(lang, days, Key::DaysOne, Key::DaysFew, Key::DaysMany),
                                    &[&i18n::integer(lang, days as i64)],
                                );
                                fill(t(lang, Key::StatusOverdueFor), &[&count])
                            }
                            None => t(lang, status_key).to_owned(),
                        }
                    }}</span>
                </span>
            </a>
        </li>
    }
}

/// Сообщение о сделанном: с кнопкой «Вернуть» после аннулирования, оплаты,
/// убранной оплаты и курса и «Восстановить» после удаления черновика.
#[component]
pub(super) fn NoticeLine(
    ctx: Ctx,
    busy: RwSignal<bool>,
    failure: RwSignal<Option<Problem>>,
) -> impl IntoView {
    let Ctx { lang, notice, .. } = ctx;
    move || {
        notice.get().map(|shown| match shown {
            Notice::Saved => view! { <p role="status">{tr(lang, Key::DocSaved)}</p> }.into_any(),
            Notice::Paid(id, payment) => view! {
                <div class="notice-row">
                    <p role="status">{tr(lang, Key::PaymentSaved)}</p>
                    <button
                        type="button"
                        class="secondary"
                        disabled=move || busy.get()
                        on:click=move |_| {
                            act(ctx, busy, failure, id, Change::RemovePayment(payment), move |_| {
                                ctx.notice.set(Some(Notice::PaymentRemoved(id, payment)));
                            });
                        }
                    >
                        <span class="label">{tr(lang, Key::DocUnannul)}</span>
                    </button>
                </div>
            }
            .into_any(),
            Notice::PaymentReturned => view! { <p role="status">{tr(lang, Key::PaymentReturned)}</p> }.into_any(),
            Notice::PaymentRemoved(id, payment) => view! {
                <div class="notice-row">
                    <p role="status">{tr(lang, Key::PaymentRemoved)}</p>
                    <button
                        type="button"
                        class="secondary"
                        disabled=move || busy.get()
                        on:click=move |_| {
                            act(ctx, busy, failure, id, Change::AddPayment(payment), move |_| {
                                ctx.notice.set(Some(Notice::PaymentReturned));
                            });
                        }
                    >
                        <span class="label">{tr(lang, Key::DocUnannul)}</span>
                    </button>
                </div>
            }
            .into_any(),
            Notice::RateSaved(id, before) => view! {
                <div class="notice-row">
                    <p role="status">{tr(lang, Key::DocRateSaved)}</p>
                    <button
                        type="button"
                        class="secondary"
                        disabled=move || busy.get()
                        on:click=move |_| {
                            act(ctx, busy, failure, id, Change::SetRate(before), move |_| {
                                ctx.notice.set(Some(Notice::RateUndone));
                            });
                        }
                    >
                        <span class="label">{tr(lang, Key::DocUnannul)}</span>
                    </button>
                </div>
            }
            .into_any(),
            Notice::RateUndone => view! { <p role="status">{tr(lang, Key::DocRateUndone)}</p> }.into_any(),
            Notice::ActivitySaved => view! { <p role="status">{tr(lang, Key::DocActivitySaved)}</p> }.into_any(),
            Notice::IncomeKindSaved => view! { <p role="status">{tr(lang, Key::DocIncomeKindSaved)}</p> }.into_any(),
            Notice::Signed => view! { <p role="status">{tr(lang, Key::SignSaved)}</p> }.into_any(),
            Notice::Unsigned => view! { <p role="status">{tr(lang, Key::SignRemoved)}</p> }.into_any(),
            Notice::Settled => view! { <p role="status">{tr(lang, Key::SettleSaved)}</p> }.into_any(),
            Notice::Unsettled => view! { <p role="status">{tr(lang, Key::SettleRemoved)}</p> }.into_any(),
            Notice::Receipted => view! { <p role="status">{tr(lang, Key::ReceiptSaved)}</p> }.into_any(),
            Notice::Restored => {
                view! { <p role="status">{tr(lang, Key::DocRestoredNotice)}</p> }.into_any()
            }
            Notice::Issued(title) => view! {
                <p role="status">{move || fill(t(lang.get(), Key::DocIssuedNotice), &[&title])}</p>
            }
            .into_any(),
            Notice::Unannulled(title) => view! {
                <p role="status">{move || fill(t(lang.get(), Key::DocUnannulledNotice), &[&title])}</p>
            }
            .into_any(),
            Notice::Annulled(id, title) => {
                let shown = title.clone();
                view! {
                    <div class="notice-row">
                        <p role="status">{move || fill(t(lang.get(), Key::DocAnnulledNotice), &[&shown])}</p>
                        <button
                            type="button"
                            class="secondary"
                            disabled=move || busy.get()
                            on:click=move |_| {
                                let title = title.clone();
                                act(ctx, busy, failure, id, Change::Unannul, move |_| {
                                    ctx.notice.set(Some(Notice::Unannulled(title)));
                                });
                            }
                        >
                            <span class="label">{tr(lang, Key::DocUnannul)}</span>
                        </button>
                    </div>
                }
                .into_any()
            }
            Notice::Deleted(id) => view! {
                <div class="notice-row">
                    <p role="status">{tr(lang, Key::DocDeletedNotice)}</p>
                    <button
                        type="button"
                        class="secondary"
                        disabled=move || busy.get()
                        on:click=move |_| {
                            act(ctx, busy, failure, id, Change::Restore, move |_| {
                                ctx.notice.set(Some(Notice::Restored));
                            });
                        }
                    >
                        <span class="label">{tr(lang, Key::ClientRestore)}</span>
                    </button>
                </div>
            }
            .into_any(),
        })
    }
}
