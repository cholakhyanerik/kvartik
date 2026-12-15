//! Боковое меню («Kvartik Night», задача 168, этап 2; стр. 4, 10, 11 и 17
//! дизайна): все разделы программы — в одном дереве слева. От ширины 64rem
//! (1024 px) оно стоит колонкой в 17rem (272 px), уже — выдвигается слева
//! панелью в 18,75rem (300 px) по кнопке ☰ верхней строки, где рядом знак
//! Kvartik и «+» — «Новый счёт». Разметка одна, раскладку меняет CSS
//! (`base.css`, «Боковое меню»). Нижних вкладок с этапа 2 нет: на телефоне —
//! только ☰ (решение человека 2026-12-12).
//!
//! Пункт — ссылка на адрес экрана (`ui/route.rs`): переход делает сам
//! браузер, «Назад» возвращает прежний экран, адреса `#/…` — прежние,
//! и старые закладки открываются. Открытый пункт — `aria-current="page"`,
//! заливкой `--fill-selected` и полосой слева, а не одним цветом
//! (Правило 4). Группа — кнопкой с `aria-expanded`: «Документы», «Налоги»,
//! «Данные», «Профиль». Группа открытого экрана раскрывается сама,
//! а какие раскрыты — запись устройства (`Device::nav_open`, стр. 21, Б).
//! Книга, контора, главная и настройки — по одному экрану, и пункт —
//! сразу ссылка: группа из одного пункта — лишнее нажатие (решение агента
//! 2026-12-12, в отчёте). Контора — пункт с меткой «Pro», когда ИП больше
//! одного (стр. 11).
//!
//! Счётчики — словом (стр. 4): у «Счетов и актов» — сколько ждут оплаты,
//! у копии — дни без неё, когда пора (`BackupCount`), у лицензии — дни до
//! конца срока, когда он близко (`LicenseCount`); у свёрнутой группы —
//! на ней самой. Внизу — ИП: имя и ИНН (ՀՎՀՀ), ссылкой на профиль, а у кого
//! ИП несколько — на экран ИП, где открыть другого; и «Новый счёт». Метки
//! срока лицензии и последней копии — на главном и, когда пора, под
//! заголовками остальных экранов (`LicenseChip`, `BackupChip`).
//!
//! Выдвижное меню закрывают ✕, свайп влево, нажатие на затемнение, Esc
//! и переход по пункту (стр. 10). Пока оно открыто, экран под ним `inert`
//! (`ui/mod.rs`): Tab ходит только по меню, диктор не читает экран. Фокус —
//! на ✕ при открытии и на ☰ после закрытия, кроме перехода: тогда он на
//! заголовке нового экрана (`route::shown`). Стала ширина компьютера — меню
//! закрывается само: колонка видна и так, а `inert` у экрана остался бы.
//!
//! Сверху меню — поиск (задача 169, стр. 11–17): клиент, номер документа или
//! сумма. Ctrl K (на Mac — Cmd K) ставит фокус в поле с любого экрана — на
//! телефоне сначала открыв меню, — Esc снимает его, оставив меню открытым.
//! Здесь — только поле и сочетание: находки рисует часть книги, где окно
//! читает документы и клиентов (`documents::search`, Правило 1), — она
//! грузится с первого ввода.

use kvartik_core::i18n::{self, Key, Lang, fill, t};
use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::PointerEvent;

use super::avatar;
use super::backup::{BackupCount, Backups};
use super::clients::Clients;
use super::documents::Documents;
use super::documents::search::Search;
use super::icon::{Icon, icon, logo};
use super::ledger::{BookView, book_view};
use super::license::{LicenseCount, Licenses};
use super::office::Office;
use super::payroll::PAYROLL_OPEN;
use super::profile::{Profiles, name_for};
use super::route::{Router, Screen};
use super::split::part;
use super::tr;
use crate::store::device::Device;

/// Ширина, с которой меню стоит колонкой, — та же, что у `@media`
/// в `base.css`.
const WIDE: &str = "(min-width: 64rem)";

/// Свайп влево, закрывающий выдвижное меню: на столько точек влево больше,
/// чем вверх или вниз.
const SWIPE: i32 = 48;

/// Группа бокового меню.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Group {
    Documents,
    Taxes,
    Data,
    Profile,
}

impl Group {
    const ALL: [Group; 4] = [Group::Documents, Group::Taxes, Group::Data, Group::Profile];

    /// Код группы в записи устройства — навсегда: его читают и следующие
    /// версии.
    const fn code(self) -> &'static str {
        match self {
            Group::Documents => "documents",
            Group::Taxes => "taxes",
            Group::Data => "data",
            Group::Profile => "profile",
        }
    }

    /// Бит группы в наборе раскрытых.
    const fn bit(self) -> u8 {
        match self {
            Group::Documents => 1,
            Group::Taxes => 2,
            Group::Data => 4,
            Group::Profile => 8,
        }
    }

    const fn label(self) -> Key {
        match self {
            Group::Documents => Key::NavDocumentsGroup,
            Group::Taxes => Key::NavTaxes,
            Group::Data => Key::NavData,
            Group::Profile => Key::NavProfile,
        }
    }

    const fn glyph(self) -> Icon {
        match self {
            Group::Documents => Icon::Document,
            Group::Taxes => Icon::Percent,
            Group::Data => Icon::Data,
            Group::Profile => Icon::Person,
        }
    }

    /// Пункты группы — экран и подпись. Зарплата — только когда открыта
    /// (`PAYROLL_OPEN`, задача 148): людям её пункта нет.
    fn items(self) -> Vec<(Screen, Key)> {
        match self {
            Group::Documents => vec![
                (Screen::Documents, Key::DocsTitle),
                (Screen::Clients, Key::ClientsTitle),
            ],
            Group::Taxes => {
                let mut items = vec![
                    (Screen::Tax, Key::NavTaxQuarter),
                    (Screen::Annual, Key::AnnualTitle),
                    (Screen::Deadlines, Key::DeadlinesTitle),
                    (Screen::Report, Key::ReportTitle),
                    (Screen::Assistant, Key::AiTitle),
                ];
                if PAYROLL_OPEN {
                    items.push((Screen::Payroll, Key::PayrollTitle));
                }
                items
            }
            Group::Data => vec![
                (Screen::Backup, Key::BackupTitle),
                (Screen::Sync, Key::SyncTitle),
            ],
            Group::Profile => vec![
                (Screen::Profile, Key::ProfileTitle),
                (Screen::License, Key::LicenseTitle),
                (Screen::About, Key::AboutTitle),
            ],
        }
    }

    /// Группа экрана; `None` — экран сам пункт меню.
    const fn of(screen: Screen) -> Option<Group> {
        match screen {
            Screen::Documents | Screen::Document(_) | Screen::Clients => Some(Group::Documents),
            Screen::Tax
            | Screen::Annual
            | Screen::Deadlines
            | Screen::Report
            | Screen::Assistant
            | Screen::Payroll => Some(Group::Taxes),
            Screen::Backup | Screen::Sync => Some(Group::Data),
            Screen::Profile | Screen::License | Screen::About => Some(Group::Profile),
            Screen::Home | Screen::Ledger | Screen::Office | Screen::Settings => None,
        }
    }
}

/// Раскрытые группы из записи устройства: коды через пробел, незнакомые —
/// мимо.
fn read_open(record: &str) -> u8 {
    record
        .split(' ')
        .filter_map(|code| Group::ALL.into_iter().find(|group| group.code() == code))
        .fold(0, |bits, group| bits | group.bit())
}

/// Запись устройства из раскрытых групп.
fn write_open(bits: u8) -> String {
    Group::ALL
        .into_iter()
        .filter(|group| bits & group.bit() != 0)
        .map(Group::code)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Открыто ли выдвижное меню — одно на окно: его открывает ☰ верхней
/// строки, а `ui/mod.rs` делает экран под ним `inert`.
#[derive(Clone, Copy)]
pub struct Drawer {
    open: RwSignal<bool>,
}

impl Drawer {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
        }
    }

    /// Открыто ли — отслеживаемое.
    pub fn is_open(self) -> bool {
        self.open.get()
    }
}

/// Всё, что меню показывает из окна, — одним значением.
#[derive(Clone, Copy)]
pub struct Sources {
    pub documents: Documents,
    pub clients: Clients,
    pub backups: Backups,
    pub licenses: Licenses,
    pub office: Office,
    pub profiles: Profiles,
}

/// Верхняя строка телефона, затемнение и само меню на языке окна.
#[component]
pub fn Nav(
    lang: ReadSignal<Lang>,
    router: Router,
    drawer: Drawer,
    sources: Sources,
) -> impl IntoView {
    let Sources {
        documents,
        clients,
        backups,
        licenses,
        office,
        profiles,
    } = sources;
    let opener = NodeRef::<leptos::html::Button>::new();
    let closer = NodeRef::<leptos::html::Button>::new();
    // Закрыть меню: фокус — на ☰, откуда его открыли, если не переход.
    let close = move |back: bool| {
        if drawer.open.get_untracked() {
            drawer.open.set(false);
            if back && let Some(button) = opener.get_untracked() {
                let _ = button.focus();
            }
        }
    };
    let open = move |_| {
        drawer.open.set(true);
        request_animation_frame(move || {
            if let Some(button) = closer.get_untracked() {
                let _ = button.focus();
            }
        });
    };
    // Поиск (задача 169): запрос, поле и загружена ли часть с находками —
    // с первого ввода.
    let query = RwSignal::new(String::new());
    let searched = RwSignal::new(false);
    // Esc закрывает открытое меню, Ctrl K (на Mac — Cmd K) ставит фокус
    // в поиск; слушатель один на окно и в покое ничего не делает (Правило 1).
    // Снимается вместе с окном: снятое окно освобождает сигнал меню.
    let escape = window_event_listener(ev::keydown, move |event| {
        // `code`, а не `key`: в русской раскладке та же клавиша пишет «л».
        // Свой Ctrl K браузера (строка адреса, поиск в сети) страница
        // перехватывает, пока фокус в ней.
        if (event.ctrl_key() || event.meta_key())
            && !event.alt_key()
            && !event.shift_key()
            && event.code() == "KeyK"
        {
            event.prevent_default();
            // На телефоне поле — в выдвижном меню: сначала открыть его,
            // а фокус — следующим кадром, когда меню видно.
            if !wide() && drawer.open.try_get_untracked() == Some(false) {
                drawer.open.set(true);
            }
            request_animation_frame(move || {
                if let Some(input) = search_field() {
                    let _ = input.focus();
                    input.select();
                }
            });
            return;
        }
        if event.key() == "Escape" && drawer.open.try_get_untracked() == Some(true) {
            close(true);
        }
    });
    on_cleanup(move || escape.remove());
    close_when_wide(drawer);

    // Свайп влево по открытому меню закрывает его (стр. 10): где палец лёг.
    let start = StoredValue::new(None::<(i32, i32)>);
    let down = move |event: PointerEvent| {
        start.set_value(Some((event.client_x(), event.client_y())));
    };
    let up = move |event: PointerEvent| {
        if let Some((x, y)) = start.get_value() {
            let (dx, dy) = (event.client_x() - x, event.client_y() - y);
            if dx < -SWIPE && dx.abs() > dy.abs() {
                close(true);
            }
        }
        start.set_value(None);
    };

    // Раскрытые группы: запись устройства, а без неё — ни одной; группа
    // открытого экрана раскрывается сама и тоже запоминается — с первого
    // кадра, а не следующей задачей: иначе она мелькала бы свёрнутой.
    let device = Device::new();
    let recorded = device.nav_open().as_deref().map_or(0, read_open);
    let opened =
        RwSignal::new(recorded | Group::of(untrack(|| router.screen())).map_or(0, Group::bit));
    if opened.get_untracked() != recorded {
        device.set_nav_open(&write_open(opened.get_untracked()));
    }
    Effect::new(move |_| {
        if let Some(group) = Group::of(router.screen())
            && opened.get_untracked() & group.bit() == 0
        {
            opened.update(|bits| *bits |= group.bit());
            Device::new().set_nav_open(&write_open(opened.get_untracked()));
        }
    });
    let toggle = move |group: Group| {
        opened.update(|bits| *bits ^= group.bit());
        Device::new().set_nav_open(&write_open(opened.get_untracked()));
    };

    // «Новый счёт» — главное действие программы: в меню на любом экране и
    // «+» в верхней строке телефона. Без клиента откроется раздел документов
    // со словами, что сначала нужен клиент.
    let new_invoice = move |_| {
        close(false);
        documents.new_invoice(clients);
        router.go(Screen::Documents);
    };
    // Сколько счетов ждут оплаты — счётчик у «Счетов и актов»: пересчитывают
    // части, которые меняют список (`Documents::recount`), а здесь только
    // число (Правило 1).
    // Подсказка сочетания в поле поиска: на Mac — Cmd K.
    let keys = if apple_keys() {
        Key::MenuSearchKeysMac
    } else {
        Key::MenuSearchKeys
    };
    let counter = move |screen: Screen| -> AnyView {
        match screen {
            Screen::Documents => (move || {
                let count = documents.unpaid();
                (count > 0).then(|| {
                    view! { <span class="count">{move || i18n::integer(lang.get(), i64::from(count))}</span> }
                })
            })
            .into_any(),
            Screen::Backup => view! { <BackupCount lang backups /> }.into_any(),
            Screen::License => view! { <LicenseCount lang licenses /> }.into_any(),
            _ => ().into_any(),
        }
    };
    // Пункты и группы — со стёртым типом (`into_any`): с вложенным типом всего
    // меню браузерный тест копии частями, чей `Future` и так велик, падал
    // в отладочной сборке «memory access out of bounds» в самом начале —
    // по всем признакам переполнение стека wasm (1 МиБ): окно строится
    // в кадре теста. Со стёртыми — зелёный (Chrome 159, 2026-12-12). Всё меню
    // целиком не стирается: лишний код в главном wasm, а стеку хватает.
    let item = move |screen: Screen, key: Key| {
        view! {
            <li>
                <a
                    href=screen.href()
                    aria-current=move || (router.screen().page() == screen).then_some("page")
                >
                    <span class="label">{tr(lang, key)}</span>
                    {counter(screen)}
                </a>
            </li>
        }
        .into_any()
    };
    let link = move |screen: Screen, glyph: Icon, key: Key| {
        view! {
            <li>
                <a
                    class="top"
                    href=screen.href()
                    aria-current=move || (router.screen() == screen).then_some("page")
                >
                    {icon(glyph)}
                    <span class="label">{tr(lang, key)}</span>
                </a>
            </li>
        }
        .into_any()
    };
    let group = move |group: Group| {
        let id = format!("nav-{}", group.code());
        let expanded = move || opened.get() & group.bit() != 0;
        let here = move || Group::of(router.screen()) == Some(group);
        let items = group.items();
        // На свёрнутой группе — счётчики её пунктов: «Данные 8 дн.».
        let counters = items
            .iter()
            .map(|(screen, _)| counter(*screen))
            .collect_view();
        view! {
            <li class="group">
                <button
                    type="button"
                    class="top"
                    class:here=here
                    aria-expanded=move || if expanded() { "true" } else { "false" }
                    aria-controls=id.clone()
                    on:click=move |_| toggle(group)
                >
                    {icon(group.glyph())}
                    <span class="label">{tr(lang, group.label())}</span>
                    <span class="counts" hidden=expanded>{counters}</span>
                    {icon(Icon::Chevron)}
                </button>
                <ul id=id hidden=move || !expanded()>
                    {items.into_iter().map(|(screen, key)| item(screen, key)).collect_view()}
                </ul>
            </li>
        }
        .into_any()
    };
    view! {
        <header class="topbar">
            <button
                type="button"
                class="round menu-open"
                node_ref=opener
                aria-label=move || t(lang.get(), Key::NavOpen)
                aria-expanded=move || if drawer.open.get() { "true" } else { "false" }
                aria-controls="nav"
                on:click=open
            >
                {icon(Icon::Menu)}
            </button>
            <a class="brand" href=Screen::Home.href()>{logo()}{tr(lang, Key::Brand)}</a>
            <button
                type="button"
                class="round new-top"
                aria-label=move || t(lang.get(), Key::DocNewInvoice)
                on:click=new_invoice
            >
                {icon(Icon::Plus)}
            </button>
        </header>
        <div class="scrim" hidden=move || !drawer.open.get() on:click=move |_| close(true)></div>
        <nav
            class="nav"
            id="nav"
            class:open=move || drawer.open.get()
            aria-label=move || t(lang.get(), Key::NavSections)
            on:pointerdown=down
            on:pointerup=up
            on:pointercancel=move |_| start.set_value(None)
            // Переход по пункту закрывает выдвижное меню: фокус — на
            // заголовке нового экрана (`route::shown`), а не на ☰.
            on:click=move |event: ev::MouseEvent| {
                let link = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    .and_then(|element| element.closest("a[href]").ok().flatten());
                if link.is_some() {
                    close(false);
                }
            }
        >
            <div class="nav-head">
                <a class="brand" href=Screen::Home.href()>{logo()}{tr(lang, Key::Brand)}</a>
                <button
                    type="button"
                    class="round nav-close"
                    node_ref=closer
                    aria-label=move || t(lang.get(), Key::NavClose)
                    on:click=move |_| close(true)
                >
                    {icon(Icon::Close)}
                </button>
            </div>
            <div class="nav-search" role="search">
                <label class="search-field">
                    <span class="visually-hidden">{tr(lang, Key::MenuSearch)}</span>
                    {icon(Icon::Search)}
                    <input
                        type="search"
                        id=SEARCH_FIELD
                        placeholder=move || t(lang.get(), Key::MenuSearchShort)
                        title=move || t(lang.get(), Key::MenuSearch)
                        autocomplete="off"
                        aria-keyshortcuts="Control+K Meta+K"
                        // Значение — из события, а не `bind:value` и не
                        // `NodeRef`: их обобщённый код стоил главному wasm
                        // 2–4 КБ после brotli (замер задачи 169), а поле
                        // очищает часть с находками сама (`Search::clear`).
                        on:input=move |event| {
                            query.set(event_target_value(&event));
                            searched.set(true);
                        }
                        // Esc в поле снимает фокус, а меню оставляет открытым:
                        // до слушателя окна, который закрыл бы его, событие
                        // не доходит.
                        on:keydown=move |event: ev::KeyboardEvent| {
                            if event.key() == "Escape" {
                                event.stop_propagation();
                                if let Some(input) = search_field() {
                                    let _ = input.blur();
                                }
                            }
                        }
                    />
                    <kbd aria-hidden="true">{tr(lang, keys)}</kbd>
                </label>
                {move || searched.get().then(|| {
                    let search = Search { lang, query, documents, clients };
                    // «Отмена» части, которая не загрузилась: поле пустое,
                    // и следующий ввод пробует снова.
                    part(lang, book_view(BookView::Search(search)), move || {
                        search.clear();
                        searched.set(false);
                    })
                })}
            </div>
            <Identity lang office profiles />
            <ul class="tree">
                {link(Screen::Home, Icon::Home, Key::NavHome)}
                {group(Group::Documents)}
                {link(Screen::Ledger, Icon::Book, Key::NavLedger)}
                {group(Group::Taxes)}
                {move || office.several().then(|| view! {
                    <li>
                        <a
                            class="top"
                            href=Screen::Office.href()
                            aria-current=move || (router.screen() == Screen::Office).then_some("page")
                        >
                            {icon(Icon::Office)}
                            <span class="label">{tr(lang, Key::NavOffice)}</span>
                            <span class="count pro">{tr(lang, Key::PlanPro)}</span>
                        </a>
                    </li>
                })}
            </ul>
            <ul class="tree rare">
                {group(Group::Data)}
                {group(Group::Profile)}
                {link(Screen::Settings, Icon::Gear, Key::SettingsTitle)}
            </ul>
            <button type="button" class="new" on:click=new_invoice>
                {icon(Icon::Plus)}
                <span class="label">{tr(lang, Key::DocNewInvoice)}</span>
            </button>
        </nav>
    }
}

/// `id` поля поиска меню: фокус по Ctrl K и очистка после выбора находки
/// (`documents::search`) находят его по нему.
pub(super) const SEARCH_FIELD: &str = "menu-search";

/// Поле поиска меню.
pub(super) fn search_field() -> Option<web_sys::HtmlInputElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id(SEARCH_FIELD)?
        .dyn_into()
        .ok()
}

/// Стоит ли меню колонкой — ширина компьютера (`WIDE`).
fn wide() -> bool {
    web_sys::window()
        .and_then(|window| window.match_media(WIDE).ok().flatten())
        .is_some_and(|query| query.matches())
}

/// Клавиатура Apple — подсказка «Cmd K»: по `navigator.platform` (`MacIntel`,
/// `iPad`): он есть у всех движков, а `userAgentData` — только у Chromium
/// (`platform::clipboard`). Через `Reflect` — без новой привязки `web-sys`
/// в главном wasm (Правило 6, «Импорт JS — в главном wasm»).
fn apple_keys() -> bool {
    web_sys::window()
        .and_then(|window| js_sys::Reflect::get(&window.navigator(), &"platform".into()).ok())
        .and_then(|platform| platform.as_string())
        .is_some_and(|platform| platform.starts_with("Mac") || platform.starts_with("iP"))
}

/// ИП внизу меню (на телефоне — сверху, стр. 17): кружок с инициалами, имя
/// на языке окна и ИНН (ՀՎՀՀ). Ссылка — на профиль, а у кого ИП несколько, —
/// на экран ИП, где открыть другого. Профиля нет — строки нет: о нём говорит
/// главный экран.
#[component]
fn Identity(lang: ReadSignal<Lang>, office: Office, profiles: Profiles) -> impl IntoView {
    move || {
        let profile = profiles.profile()?;
        let data = profile.data();
        let names = data.full_names();
        let tin = data.tin.as_ref().map(|tin| tin.as_str().to_owned());
        let href = if office.several() {
            Screen::Office.href()
        } else {
            Screen::Profile.href()
        };
        Some(view! {
            <a class="identity-link" href=href>
                <span class="avatar" aria-hidden="true">
                    {
                        let names = names.clone();
                        move || avatar::initials(&name_for(&names, lang.get()))
                    }
                </span>
                <span class="identity-words">
                    <span class="identity-name">{move || name_for(&names, lang.get())}</span>
                    {tin.map(|tin| view! {
                        <span class="identity-tin">{move || fill(t(lang.get(), Key::TinShort), &[&tin])}</span>
                    })}
                </span>
            </a>
        })
    }
}

/// Стала ширина компьютера — закрыть выдвижное меню: колонка видна и так,
/// а `inert` у экрана под ним остался бы. Слушатель — событие `change`
/// запроса ширины, без таймеров (Правило 1); живёт, пока живо окно.
fn close_when_wide(drawer: Drawer) {
    let Some(query) = web_sys::window().and_then(|window| window.match_media(WIDE).ok().flatten())
    else {
        return;
    };
    let watched = query.clone();
    let on_change = Closure::<dyn Fn()>::new(move || {
        if watched.matches() {
            let _ = drawer.open.try_set(false);
        }
    });
    let _ = query.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref());
    on_change.forget();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Запись раскрытых групп читается тем же, чем пишется, а незнакомый код
    /// — запись прежней или будущей версии — пропускается, а не ломает меню.
    #[test]
    fn open_groups_round_trip() {
        let all = Group::ALL.iter().fold(0, |bits, group| bits | group.bit());
        assert_eq!(read_open(&write_open(all)), all);
        assert_eq!(
            write_open(Group::Taxes.bit() | Group::Data.bit()),
            "taxes data"
        );
        assert_eq!(
            read_open("taxes ledger data"),
            Group::Taxes.bit() | Group::Data.bit()
        );
        assert_eq!(read_open(""), 0);
    }

    /// Каждый экран с адресом — либо пункт группы, либо сам пункт меню,
    /// и группа экрана знает его своим пунктом: экран без места в меню был
    /// бы недостижим из меню.
    #[test]
    fn every_screen_has_its_place() {
        let tops = [
            Screen::Home,
            Screen::Ledger,
            Screen::Office,
            Screen::Settings,
        ];
        let mut wrong = Vec::new();
        for screen in Screen::PLAIN {
            if screen == Screen::Payroll && !PAYROLL_OPEN {
                continue;
            }
            match Group::of(screen) {
                Some(group) if group.items().iter().any(|(item, _)| *item == screen) => {}
                None if tops.contains(&screen) => {}
                other => wrong.push(format!("{screen:?}: {other:?}")),
            }
        }
        assert!(wrong.is_empty(), "экраны без места в меню: {wrong:#?}");
    }
}
