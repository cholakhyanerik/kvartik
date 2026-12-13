//! Первый запуск и первые шаги (задача 28):
//! десять минут от первого открытия до PDF первого счёта.
//!
//! Экран первого запуска — что это за программа, выбор языка окна и «У меня
//! есть копия» — стоит, пока язык окна на этом устройстве не выбран. Окно под
//! ним уже открывает базу и готовит экраны, только спрятанным: после
//! «Продолжить» оно открывается сразу, а не начинает с начала. Где
//! установленная программа не видит данных браузера — на iPhone, iPad и Mac
//! (Правило 6), — вторым шагом того же экрана идёт установка: до данных.
//!
//! Дальше ведёт карточка на главном экране: реквизиты, вид деятельности,
//! первый клиент, первый счёт, его PDF и пробный ключ — после PDF, а не до
//! него (задача 135, выбор агента 2026-11-30: первые документы выпускаются
//! без ключа, и ждать ответа продавца до первой пользы незачем; с задачи 113
//! ключ просили сразу после реквизитов). Своих форм у неё нет: шаг открывает
//! форму, которая и так есть, а какой шаг следующий, говорят сами данные, а не
//! своя запись. Поэтому прерваться можно где угодно, а после восстановления
//! копии с документами карточки нет вовсе. Скрыть её можно на любом шаге:
//! это запись устройства, как и язык окна.
//!
//! Карточка — в части профиля (`ui/profile.rs`), а не в главном wasm: в главном
//! она стоила первому заходу на телефоне 0,06 с (замер задачи 28), а нужна она
//! только новичку и только после экрана первого запуска: пока он стоит, часть
//! не грузится и не делит канал со шрифтами, а первый шаг ведёт в ту же часть.

use kvartik_core::i18n::{Key, Lang, fill, plural, t};
use kvartik_core::license::{FREE_DOCUMENTS, TRIAL_KEY_DAYS};
use kvartik_core::model::record::RecordId;
use leptos::prelude::*;

use super::clients::Clients;
use super::documents::Documents;
use super::icon::{Icon, icon, logo};
use super::lang::WindowLang;
use super::license::Licenses;
use super::office::Office;
use super::profile::{Profiles, handoff_part, steps_part};
use super::pwa::{InstallSection, Program};
use super::route::{self, Router, Screen};
use super::tr;
use crate::store::device::Device;

/// Нужен ли экран первого запуска: язык окна на устройстве ещё не выбран.
pub fn needed() -> bool {
    WindowLang::remembered().is_none()
}

/// Экран первого запуска. Язык выбирается сразу: экран переводится на
/// выбранный, и выбор запоминается (Правило 2). «Продолжить» запоминает
/// и язык, который предложил браузер, — экран больше не появится.
/// «У меня есть копия» ведёт к восстановлению из файла копии, «Перенести
/// с другого устройства» — на экран кода передачи (задача 124). Где программу
/// ставят до данных, и то и другое сначала ведёт на шаг установки: копия,
/// восстановленная во вкладке, в установленной программе не появится.
#[component]
pub fn Welcome(
    window_lang: WindowLang,
    open: RwSignal<bool>,
    router: Router,
    program: Program,
) -> impl IntoView {
    let lang = window_lang.signal();
    // Шаг установки — и экран, на который идти после него; `None` — шаг языка.
    let installing = RwSignal::new(None::<Option<Screen>>);
    // Раздел установки — из части wasm (задача 161): там, где он следующий
    // шаг, часть грузится, пока человек выбирает язык, — и шаг встаёт сразу.
    if program.install_first() {
        leptos::task::spawn_local(super::pwa::preload());
    }
    let close = move |screen: Option<Screen>| {
        window_lang.keep();
        open.set(false);
        match screen {
            Some(screen) => router.go(screen),
            // Окно уже на своём экране: показать его с начала и с фокусом
            // на заголовке, как при переходе.
            None => route::shown(untrack(|| router.screen())),
        }
    };
    let next = move |screen: Option<Screen>| {
        if program.install_first() {
            installing.set(Some(screen));
        } else {
            close(screen);
        }
    };
    // Пробный ключ и что без ключа (задачи 98 и 113) — одним абзацем под
    // кнопками, как на лендинге: о том, что запирает отсутствие ключа,
    // человек узнаёт до первых данных, а не у кнопки «Выпустить».
    // Над выбором языка эти шесть строк мелкого текста уводили «Продолжить»
    // за край первого экрана телефона (360×780: низ кнопки — 818–860 точек
    // вместо 734, глазной прогон задачи 98), а в дизайне экрана 01 под
    // вводной — сразу выбор языка.
    let trial = move || {
        let lang = lang.get();
        let days = u64::from(TRIAL_KEY_DAYS.unsigned_abs());
        let days = fill(
            plural(lang, days, Key::DaysOne, Key::DaysFew, Key::DaysMany),
            &[&days.to_string()],
        );
        // Первые документы — без ключа (задача 135): число из ядра.
        let count = FREE_DOCUMENTS as u64;
        let documents = fill(
            plural(
                lang,
                count,
                Key::DocumentsOne,
                Key::DocumentsFew,
                Key::DocumentsMany,
            ),
            &[&count.to_string()],
        );
        let trial = fill(t(lang, Key::WelcomeTrial), &[&documents, &days]);
        format!("{trial} {}", t(lang, Key::WelcomeWithoutKey))
    };
    view! {
        <section class="welcome">
            <div class="welcome-decor" aria-hidden="true">
                <span></span>
                <span></span>
            </div>
            <div class="welcome-body">
                <p class="brand">{logo()}{tr(lang, Key::Brand)}</p>
                // Шаг языка спрятан, а не убран: он в первом кадре каждого нового
                // устройства, а реактивная ветка вокруг него — лишний код в
                // главном wasm (Правило 1).
                <div class="welcome-first" hidden=move || installing.get().is_some()>
                    <h1>{tr(lang, Key::WelcomeHeadline)}</h1>
                    <p class="lead">{tr(lang, Key::WelcomeAbout)}</p>
                    <fieldset class="welcome-langs">
                        <legend>{tr(lang, Key::WelcomeLang)}</legend>
                        {Lang::ALL
                            .into_iter()
                            .map(|option| view! {
                                // `lang` у варианта: имя языка диктор читает на
                                // нём самом.
                                <label class="lang-option" lang=option.code()>
                                    <input
                                        type="radio"
                                        name="welcome-lang"
                                        class="visually-hidden"
                                        prop:checked=move || lang.get() == option
                                        on:change=move |_| window_lang.choose(option)
                                    />
                                    <span>{option.native_name()}</span>
                                    <span class="radio-mark" aria-hidden="true">{icon(Icon::Check)}</span>
                                </label>
                            })
                            .collect_view()}
                    </fieldset>
                    <button type="button" class="wide" on:click=move |_| next(None)>
                        <span class="label">{tr(lang, Key::WelcomeContinue)}</span>
                    </button>
                    <button type="button" class="link" on:click=move |_| next(Some(Screen::Backup))>
                        <span class="label">{tr(lang, Key::WelcomeHaveBackup)}</span>
                    </button>
                    // Второе устройство заводят и без файла (задача 124): кодом
                    // с первого, на экране «Другое устройство».
                    <button type="button" class="link" on:click=move |_| next(Some(Screen::Sync))>
                        <span class="label">{tr(lang, Key::WelcomeFromDevice)}</span>
                    </button>
                    <p class="hint">{trial}</p>
                </div>
                // Во встроенном браузере приложения шаг — его карточка
                // (задача 170): данных на новом устройстве ещё нет, а кнопка —
                // остаться здесь, а не «без установки».
                {move || installing.get().map(|screen| view! {
                    <InstallSection lang program data=false />
                    <button type="button" class="secondary wide" on:click=move |_| close(screen)>
                        <span class="label">{tr(lang, if program.in_app() { Key::InAppStay } else { Key::WelcomeInstallLater })}</span>
                    </button>
                }
                .into_any())}
            </div>
        </section>
    }
}

/// Скрыты ли первые шаги — одно на главный экран: пока они не скрыты, слова
/// о незаполненном профиле говорят они. У каждого ИП свои (задача 38): какой
/// открыт, решается при открытии — тогда и перечитывается.
#[derive(Clone, Copy)]
pub struct Steps {
    hidden: RwSignal<bool>,
    office: Office,
}

impl Steps {
    pub fn new(office: Office) -> Self {
        let hidden = RwSignal::new(Device::new().steps_hidden(&office.open_name()));
        Effect::new(move |_| hidden.set(Device::new().steps_hidden(&office.base())));
        Self { hidden, office }
    }

    /// Скрыты — отслеживаемое.
    pub fn hidden(self) -> bool {
        self.hidden.get()
    }

    fn hide(self) {
        Device::new().set_steps_hidden(&self.office.open_name());
        self.hidden.set(true);
    }

    /// Отправлено ли письмо о пробном ключе для открытого ИП
    /// (`Device::trial_key_asked`).
    fn key_asked(self) -> bool {
        Device::new().trial_key_asked(&self.office.open_name())
    }

    /// Собирало ли устройство PDF выпущенного документа открытого ИП
    /// (`Device::pdf_made`, задача 135).
    fn pdf_made(self) -> bool {
        Device::new().pdf_made(&self.office.open_name())
    }
}

/// Подписи шагов по порядку.
const STEPS: [Key; 6] = [
    Key::StepRequisites,
    Key::StepActivity,
    Key::StepClient,
    Key::StepInvoice,
    Key::StepPdf,
    Key::StepKey,
];

/// Какой шаг следующий.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Next {
    Requisites,
    Activity,
    Client,
    Invoice,
    /// Документ выпущен: осталось открыть его и взять PDF.
    Pdf(RecordId),
    /// Пробный ключ (задачи 113 и 135): PDF собран, срока нет, и письмо
    /// продавцу ещё не отправлено.
    Key,
    /// Все шаги пройдены.
    Done,
}

impl Next {
    /// Шаг по данным: есть ли имя ИП, коды деятельности, живой клиент,
    /// выпущенный документ, собирало ли устройство его PDF (`pdf`) и есть ли
    /// срок или письмо о пробном ключе (`keyed`). Выпущенный документ решает
    /// всё, что до него: значит, те шаги пройдены, что бы с данными ни стало
    /// потом. Ключ — после PDF (задача 135): первые документы выпускаются без
    /// него, а приходит он в течение рабочего дня, и отправленного письма
    /// хватает, чтобы шаг был пройден.
    fn of(
        named: bool,
        coded: bool,
        client: bool,
        issued: Option<RecordId>,
        pdf: bool,
        keyed: bool,
    ) -> Self {
        match issued {
            None if !named => Self::Requisites,
            None if !coded => Self::Activity,
            None if !client => Self::Client,
            None => Self::Invoice,
            Some(id) if !pdf => Self::Pdf(id),
            Some(_) if !keyed => Self::Key,
            Some(_) => Self::Done,
        }
    }

    /// Номер шага в [`STEPS`]; у [`Next::Done`] — за последним.
    const fn index(self) -> usize {
        match self {
            Self::Requisites => 0,
            Self::Activity => 1,
            Self::Client => 2,
            Self::Invoice => 3,
            Self::Pdf(_) => 4,
            Self::Key => 5,
            Self::Done => 6,
        }
    }

    /// Подпись кнопки шага; `None` — шагов не осталось.
    const fn action(self) -> Option<Key> {
        Some(match self {
            Self::Requisites => Key::StepsFillRequisites,
            Self::Activity => Key::StepsFillActivity,
            Self::Client => Key::ClientAdd,
            Self::Invoice => Key::DocNewInvoice,
            Self::Pdf(_) => Key::StepsOpenInvoice,
            Self::Key => Key::LicenseGetTrial,
            Self::Done => return None,
        })
    }
}

/// Сколько выпущенных документов уже не новичок: у него первые шаги позади,
/// а копию с документами восстанавливают тоже не новички.
const SETTLED_IN: usize = 2;

/// Первые шаги на главном экране — частью профиля (шапка модуля). Пока стоит
/// экран первого запуска или не прочитаны документы, их нет: окно читает
/// документы последними, не прочитав их, шаг не узнать, а мигать первым шагом
/// перед опытным человеком незачем. Пока часть грузится или если не загрузилась
/// — карточки нет: ничего не потеряно, формы открываются и из меню.
#[component]
pub fn FirstSteps(card: Card, welcome: RwSignal<bool>) -> impl IntoView {
    let wanted = Memo::new(move |_| {
        !welcome.get()
            && !card.steps.hidden()
            && card.documents.ready()
            && card.documents.issued().0 < SETTLED_IN
    });
    move || {
        wanted
            .get()
            .then(|| Suspend::new(super::split::dressed(Box::pin(steps_part(card)))))
    }
}

/// Предложение взять в профиль введённое в калькуляторе лендинга (задача 34)
/// — частью профиля, как первые шаги: нужно оно один раз, а чтение и разбор
/// записи главному wasm ни к чему (Правило 1). Есть ли запись, окно знает
/// с открытия (`Profiles`); пока стоит экран первого запуска, профиль не
/// прочитан или открыта его форма — предложения нет: его считают по
/// сохранённому профилю, а в открытую форму не подставляют.
#[component]
pub fn HandoffOffer(card: Card, welcome: RwSignal<bool>) -> impl IntoView {
    let profiles = card.profiles;
    let wanted = Memo::new(move |_| {
        profiles.handoff_waiting() && !welcome.get() && profiles.ready() && !profiles.form_open()
    });
    move || {
        wanted
            .get()
            .then(|| Suspend::new(super::split::dressed(Box::pin(handoff_part(card)))))
    }
}

/// Что нужно карточке первых шагов: через границу части — одним значением.
#[derive(Clone, Copy)]
pub struct Card {
    pub lang: ReadSignal<Lang>,
    pub router: Router,
    pub steps: Steps,
    pub profiles: Profiles,
    pub clients: Clients,
    pub documents: Documents,
    /// Срок без проверки подписи — для шага пробного ключа (задача 113).
    pub licenses: Licenses,
}

/// Карточка первых шагов — уже в части.
#[component]
pub fn StepsCard(card: Card) -> impl IntoView {
    let Card {
        lang,
        router,
        steps,
        profiles,
        clients,
        documents,
        licenses,
    } = card;
    let next = Memo::new(move |_| {
        // Письмо о пробном ключе пишут на экране лицензии, а PDF собирают на
        // карточке документа, и записи устройства не отслеживаются: шаг
        // перечитывает их, когда человек вернулся.
        router.screen();
        let keyed = licenses.open_now() || steps.key_asked();
        let (_, first) = documents.issued();
        let (named, coded) = profiles.with(|data| {
            data.map_or((false, false), |data| {
                let named = Lang::ALL
                    .into_iter()
                    .any(|lang| !data.name.get(lang).is_empty());
                (named, !data.activities.is_empty())
            })
        });
        let pdf = first.is_some() && steps.pdf_made();
        Next::of(named, coded, !clients.alive().is_empty(), first, pdf, keyed)
    });
    let act = move |now: Next| match now {
        Next::Requisites => {
            profiles.open_brief(false);
            router.guide(Screen::Profile);
        }
        Next::Activity => {
            profiles.open_brief(true);
            router.guide(Screen::Profile);
        }
        Next::Client => {
            clients.new_client();
            router.guide(Screen::Clients);
        }
        Next::Invoice => {
            documents.new_invoice(clients);
            router.guide(Screen::Documents);
        }
        Next::Pdf(id) => router.go(Screen::Document(id)),
        Next::Key => router.go(Screen::License),
        Next::Done => {}
    };
    move || {
        let now = next.get();
        // Счёт и его PDF позади — «Готово»: пробный ключ советуют, а не
        // требуют, первые документы выпускаются и без него (задача 135).
        let finishing = matches!(now, Next::Key | Next::Done);
        let rows = STEPS
            .into_iter()
            .enumerate()
            .map(|(at, label)| {
                let done = at < now.index();
                let current = (at == now.index()).then_some("step");
                let mark = (at + 1).to_string();
                view! {
                    <li class:done=done aria-current=current>
                        <span class="step-mark" aria-hidden="true">
                            {if done { icon(Icon::Check).into_any() } else { mark.into_any() }}
                        </span>
                        <span>{tr(lang, label)}</span>
                        {done.then(|| view! {
                            <span class="visually-hidden">{tr(lang, Key::StepDone)}</span>
                        })}
                    </li>
                }
            })
            .collect_view();
        view! {
            <section class="notice first-steps">
                <h2>{tr(lang, Key::StepsTitle)}</h2>
                <p>{tr(lang, Key::StepsAbout)}</p>
                <ol>{rows}</ol>
                {now.action().map(|action| view! {
                    <button type="button" on:click=move |_| act(now)>
                        <span class="label">{tr(lang, action)}</span>
                    </button>
                })}
                // Шагов не осталось — «Готово» главной кнопкой.
                <button type="button" class:link=now.action().is_some() on:click=move |_| steps.hide()>
                    <span class="label">{tr(lang, if finishing { Key::StepsFinish } else { Key::StepsHide })}</span>
                </button>
            </section>
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Шаг — первый непройденный, а выпущенный документ решает всё, что до
    /// него: после него клиента могли удалить, а коды убрать, и назад к ним
    /// не ведём. Пробный ключ (задача 135) — после PDF: первые документы
    /// выпускаются без ключа, и до первого счёта его не ждут.
    #[test]
    fn the_next_step_follows_the_data() {
        let id = RecordId::random();
        let mut wrong = Vec::new();
        for (named, coded, client, issued, pdf, keyed, expected) in [
            (false, false, false, None, false, false, Next::Requisites),
            (false, true, true, None, false, true, Next::Requisites),
            (true, false, true, None, false, false, Next::Activity),
            (true, true, false, None, false, false, Next::Client),
            (true, true, true, None, false, false, Next::Invoice),
            (true, true, true, None, false, true, Next::Invoice),
            (true, true, true, Some(id), false, false, Next::Pdf(id)),
            (false, false, false, Some(id), false, true, Next::Pdf(id)),
            (true, true, true, Some(id), true, false, Next::Key),
            (false, false, false, Some(id), true, false, Next::Key),
            (true, true, true, Some(id), true, true, Next::Done),
        ] {
            let got = Next::of(named, coded, client, issued, pdf, keyed);
            if got != expected {
                wrong.push(format!(
                    "{named}, {coded}, {client}, {issued:?}, {pdf}, {keyed}: {got:?}"
                ));
            }
        }
        assert!(wrong.is_empty(), "следующий шаг: {wrong:#?}");
        let order = [
            Next::Requisites,
            Next::Activity,
            Next::Client,
            Next::Invoice,
            Next::Pdf(id),
            Next::Key,
        ];
        assert!(
            order
                .iter()
                .enumerate()
                .all(|(at, step)| step.index() == at)
        );
        assert_eq!(order.len(), STEPS.len());
        assert_eq!(Next::Done.index(), STEPS.len());
        assert_eq!(Next::Done.action(), None);
    }
}
