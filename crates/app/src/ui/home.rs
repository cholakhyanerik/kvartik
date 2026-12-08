//! Главный экран (дизайн «Kvartik Design»): какой сегодня день — заголовком,
//! сколько дней осталось пробного периода или ключа и когда была последняя
//! копия (задачи 92 и 132; на компьютере — в меню), и что ждёт внимания —
//! копия, установка, первые шаги, сроки, расчётные документы ՊԵԿ, налог
//! квартала, незаполненный профиль, неоплаченные счета, — и главное
//! действие, «Новый счёт».

use kvartik_core::i18n::{self, Key, Lang, t};
use leptos::prelude::*;

use super::backup::{BackupChip, BackupReminder, Backups};
use super::clients::Clients;
use super::documents::{Awaiting, Documents};
use super::icon::{Icon, icon};
use super::license::{LicenseChip, Place};
use super::office::Office;
use super::onboarding::{Card, FirstSteps, HandoffOffer, Steps};
use super::profile::Profiles;
use super::pwa::{InstallSection, Program};
use super::route::{Router, Screen};
use super::tax::{self, TaxCard};
use super::tr;
use crate::platform::clock;

/// Главный экран на языке окна.
#[component]
pub fn Home(
    lang: ReadSignal<Lang>,
    router: Router,
    program: Program,
    backups: Backups,
    profiles: Profiles,
    documents: Documents,
    clients: Clients,
    tax: tax::Ctx,
    /// Стоит ли ещё экран первого запуска.
    welcome: RwSignal<bool>,
    /// ИП в программе: первые шаги — у каждого свои (задача 38).
    office: Office,
) -> impl IntoView {
    // Сегодня — один раз (Архитектура, «Время — параметр»).
    let today = clock::today();
    let steps = Steps::new(office);
    let card = Card {
        lang,
        router,
        steps,
        profiles,
        clients,
        documents,
        licenses: tax.licenses,
    };
    let new_invoice = move |_| {
        documents.new_invoice(clients);
        router.go(Screen::Documents);
    };
    // Установка на iPhone, iPad и Mac — выше всего о данных: программа
    // с экрана «Домой» данных браузера не видит (Правило 6). У остальных —
    // ниже карточек налога, сроков и счетов: на телефоне она стояла сверху
    // и отодвигала их (полный прогон 2026-11-10, п. 21). С главного экрана
    // она не уходит (Правило 2).
    let first = program.install_first();
    // Раздел — из части wasm (задача 161), и пока стоит экран первого
    // запуска, главного не видно: часть не делит первый заход со шрифтами.
    // На iPhone, iPad и Mac её загрузил шаг установки того экрана.
    let install = move || (!welcome.get()).then(|| view! { <InstallSection lang program /> });
    view! {
        // Заголовок — сам день, без «Здравствуйте» (задача 132): строкой
        // приветствия под днём он отодвигал главное за первый экран телефона,
        // а фокус «К содержимому» встаёт на заголовок экрана. Часы без
        // даты — название раздела. Шестерёнки настроек справа больше нет
        // (задача 137): на телефоне они — строкой профиля, а профиль —
        // вкладкой на любом экране (решение человека 2026-11-30).
        <header class="greeting">
            <h1 tabindex="-1">{move || {
                let lang = lang.get();
                match today {
                    Some(day) => i18n::day_long(lang, day),
                    None => t(lang, Key::NavHome).to_owned(),
                }
            }}</h1>
        </header>
        // Срок лицензии и последняя копия — метками в ряд под днём (в 360
        // точек обычно двумя строками); пора сделать копию — вместо метки
        // карточка со словами, зачем.
        <div class="home-chips">
            <LicenseChip lang licenses=tax.licenses place=Place::Home />
            <BackupChip lang backups home=true />
        </div>
        <BackupReminder lang backups />
        {first.then_some(install)}
        // Введённое в калькуляторе лендинга — до первых шагов: первый шаг —
        // тот же профиль.
        <HandoffOffer card welcome />
        <FirstSteps card welcome />
        <TaxCard ctx=tax />
        <Show when=move || profiles.missing() && steps.hidden()>
            <div class="notice">
                <p>{tr(lang, Key::HomeProfileMissing)}</p>
                <a class="button" href=Screen::Profile.href()><span class="label">{tr(lang, Key::ProfileFill)}</span></a>
            </div>
        </Show>
        <Awaiting lang documents clients />
        {(!first).then_some(install)}
        // «Новый счёт» — главное действие (задача 132): на телефоне круглой
        // кнопкой над вкладками, как у счетов, — на первом экране, а не
        // после всего, что ждёт внимания; на компьютере — как было, в конце
        // главного и в меню. Без клиента откроются счета со словами, что
        // сначала нужен клиент (`ui/nav.rs`).
        <button type="button" class="wide home-new" on:click=new_invoice>
            {icon(Icon::Plus)}
            <span class="label">{tr(lang, Key::DocNewInvoice)}</span>
        </button>
        <button
            type="button"
            class="fab"
            aria-label=move || t(lang.get(), Key::DocNewInvoice)
            on:click=new_invoice
        >
            {icon(Icon::Plus)}
        </button>
    }
}
