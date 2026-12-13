//! Главный экран («Kvartik Night», задача 168, этап 2; стр. 12 и 17
//! дизайна): какой сегодня день — заголовком, под ним квартал и его месяцы,
//! метки срока лицензии и последней копии, напоминание о копии плашкой,
//! а дальше — из части книги — что ждёт внимания (сроки, расчётные документы
//! ՊԵԿ, автокопия), четыре карточки с числами (налог квартала, доход
//! квартала, ждут оплаты, до срока), график дохода и расхода по месяцам,
//! налог по кварталам и ближайшие сроки (`ui/tax.rs`, `Part::Card`), и список
//! «Ждут оплаты». «Новый счёт» — в меню на любом экране, «+» верхней строки
//! телефона и кнопкой справа от заголовка на компьютере (стр. 12).

use kvartik_core::i18n::{self, Key, Lang, fill, t};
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
    // Во встроенном браузере приложения раздел — его карточка (задача 170),
    // и есть ли данные, она говорит: тогда сначала копия.
    let install = move || {
        (!welcome.get()).then(|| {
            view! { <InstallSection lang program data=Signal::derive(move || backups.has_data()) /> }
        })
    };
    view! {
        // Заголовок — сам день, без «Добрый день, …» (задача 132; решение
        // агента этапа 2 задачи 168): имя в профиле — одной строкой, и где
        // в нём имя, а где фамилия, программе не узнать, а приветствие по
        // часам устройства врало бы с ними (Правило 6). Под днём — квартал
        // и его месяцы (стр. 12). Часы без даты — название раздела и без
        // квартала. Фокус «К содержимому» встаёт на заголовок экрана.
        <header class="home-head">
            <div class="home-title">
                <h1 tabindex="-1">{move || {
                    let lang = lang.get();
                    match today {
                        Some(day) => i18n::day_long(lang, day),
                        None => t(lang, Key::NavHome).to_owned(),
                    }
                }}</h1>
                {today.map(|day| {
                    let quarter = day.quarter();
                    let (first, last) = (quarter.first_day().month(), quarter.last_day().month());
                    view! {
                        <p class="home-sub">{move || {
                            let lang = lang.get();
                            fill(
                                t(lang, Key::HomeQuarterSpan),
                                &[&i18n::quarter(lang, quarter), i18n::month_name(lang, first), i18n::month_name(lang, last)],
                            )
                        }}</p>
                    }
                })}
            </div>
            // «Новый счёт» справа от заголовка — на компьютере (стр. 12); на
            // телефоне он — «+» в верхней строке (стр. 17).
            <button type="button" class="home-new" on:click=new_invoice>
                {icon(Icon::Plus)}
                <span class="label">{tr(lang, Key::DocNewInvoice)}</span>
            </button>
        </header>
        // Срок лицензии и последняя копия — метками в ряд под днём на любой
        // ширине: в боковом меню о них — только счётчики, когда пора (задача
        // 168). Пора сделать копию — вместо метки плашка со словами, зачем.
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
    }
}
