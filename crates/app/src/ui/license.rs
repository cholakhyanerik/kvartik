//! Лицензия и пробный период (задача 25): ключ на ИНН профиля, срок и что
//! без него заперто — выпуск счетов и актов и числа для расчёта
//! (`kvartik_core::license`, решение человека 2026-10-27).
//!
//! Главному экрану ключи не нужны, и в главном wasm их нет: ключи читают
//! и подпись проверяют части, которым они нужны (Правило 1), — форма
//! документа (выпуск), форма профиля (ИНН ключа), числа для расчёта
//! и экран лицензии с карточкой на главном — из части книги
//! (`ledger::book_part`): карточка налога и так грузит её, когда в базе
//! есть данные. Своя часть у экрана лицензии завела бы новые общие куски
//! (CLAUDE.md, Правило 6). Проверка Ed25519 — 22,5 КБ после brotli —
//! легла общим куском частей книги и документов; чтение ключей в главном
//! wasm стоило бы ему 4,5 КБ (замер 0.0.60, docs/measurements.md).
//!
//! Ключ «Pro» (задача 38) вводится здесь же, но ложится не в базу ИП,
//! а в контору (`Office::enter_pro`): он открывает первых N живых ИП списка
//! по дню добавления, и срок открытого ИП — ещё и его место в ключе
//! ([`Licenses::access`], `license::seat`). О конце ключа «Pro» окно поверх
//! программы говорит один раз на устройство, а не на каждого ИП.
//!
//! Пробовать программу — ключом продавца (задача 113; условия, п. 3,
//! редакция от 21.11.2026): без ключа срока нет, и экран лицензии говорит,
//! как получить пробный — письмом продавцу, где ИНН профиля и слова согласия
//! уже вписаны ([`TrialKey`]). Ключ — запись базы: он выдан на ИП, а не на
//! устройство, и переезжает с копией.
//!
//! Первые `license::FREE_DOCUMENTS` документа базы выпускаются и без срока
//! (задача 135; условия, п. 3 и 4.4, редакция от 01.12.2026): выпуск запирает
//! `Access::issue` по сроку и числу выпущенных документов базы
//! (`Documents::issued`, `license::issued`) — счётчика нет, считают сами
//! данные. Сколько осталось, говорит метка — в меню, на главном
//! ([`LicenseChip`]) и над «Выпустить» ([`IssueFree`]), — а после последнего
//! форма говорит, что они выпущены, и зовёт за пробным ключом
//! ([`IssueLocked`]). Числа для расчёта без срока заперты по-прежнему.
//!
//! Пробный период без ключа, начатый не позже `license::LAST_TRIAL_START`,
//! идёт до конца, а новых нет (`license::trial_last`): день его начала —
//! первый запуск, который помнит устройство (новая программа его не
//! заводит), первый день данных (задача 99, `license::data_since`; его
//! считают части по моментам записей открытой базы и запоминают на
//! устройстве) и ответ сервера о ՀՎՀՀ, запомненный до 0.0.162 (задача 106;
//! сервера больше нет).
//!
//! Сколько дней осталось — всегда на виду (задача 92, решение человека
//! 2026-11-11): меткой ([`LicenseChip`]) в меню на компьютере и на главном
//! экране телефона, а в последние [`license::SOON_DAYS`] дней и после конца срока — и
//! над остальными экранами телефона; срока не было вовсе — метка тихо
//! говорит, сколько документов база ещё выпустит без ключа, а выпустила —
//! зовёт за пробным ключом. Кончился срок — программа открывается экраном
//! лицензии (`Licenses::show`), а за неделю до конца ключа встаёт окно
//! ([`RenewDialog`]). Метке нужен срок с первого кадра, а подпись
//! проверяет часть, поэтому главный wasm берёт срок без проверки
//! ([`Licenses::shown`]): у пустой базы ключей нет, а иначе — какой ключ
//! в прошлый раз нашла часть, помнит устройство. Часть, проверив подписи,
//! ставит срок сама и обновляет запись. Запирает выпуск и числа по-прежнему
//! только срок с проверкой ([`Licenses::access`]).

use std::sync::Arc;

use kvartik_core::format::Stored;
use kvartik_core::i18n::{self, Key, Lang, fill, plural, t};
use kvartik_core::license::{
    self, Access, KeyError, License, MAX_KEYS, OfficeLicense, PUBLIC_KEY_BYTES, Paid, Plan, Term,
};
use kvartik_core::model::date::{Date, Quarter};
use kvartik_core::model::record::RecordMeta;
use kvartik_core::model::tin::Tin;
use kvartik_core::release;
use leptos::ev::SubmitEvent;
use leptos::portal::Portal;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent};

use super::backup::{BackupChip, chip};
use super::clients::Clients;
use super::documents::Documents;
use super::form::Forms;
use super::icon::{Icon, icon};
use super::ledger::tax_part;
use super::office::{Office, ProEntry};
use super::profile::Profiles;
use super::pwa::Program;
use super::route::{Router, Screen};
use super::split::screen;
use super::storage::error_key;
use super::tax::{self, Part};
use super::{Base, tr};
use crate::platform::{self, clipboard, clock};
use crate::store::device::{self, Device};
use crate::store::{Store, StoreError, Writes};

/// За столько дней до конца ключа окно напоминает его продлить: месяц —
/// время написать автору и получить новый ключ, не прерывая выпуск. У ключа
/// короче двух таких сроков — пробного (задача 113, `license::TRIAL_KEY_DAYS`)
/// — только в последние `license::SOON_DAYS` дней ([`Licenses::renew_days`]):
/// иначе пробный ключ с первого дня стоял бы под «продлите ключ».
const RENEW_DAYS: i32 = 30;

/// Открытые ключи, которыми окно проверяет подпись: автора и сервера сайта
/// (`license::TRUSTED`, задача 90) — ссылкой: `Licenses` копируется с каждым
/// `Ctx`, и ссылка в нём короче ключа.
#[cfg(not(all(test, target_arch = "wasm32")))]
pub(super) const fn signers() -> &'static [[u8; PUBLIC_KEY_BYTES]] {
    license::TRUSTED
}

/// В браузерных тестах — пары проб автора и сервера: подписать ключ закрытым
/// ключом автора или сервера тест не может (Правило 9), а окно под тестом то
/// же.
#[cfg(all(test, target_arch = "wasm32"))]
pub(super) fn signers() -> &'static [[u8; PUBLIC_KEY_BYTES]] {
    super::tests::license::signers()
}

#[cfg(all(test, target_arch = "wasm32"))]
thread_local! {
    /// Открыт ли выпуск и числа в браузерных тестах без ключа (задача 113):
    /// пробного периода у свежего устройства больше нет, а тесты документов,
    /// чисел для расчёта и конторы выпускают и считают, и ключ им писать
    /// незачем. Тесты лицензии закрывают его ([`RealTerms`]) и проверяют
    /// настоящий срок. Не сигнал: окно каждого теста читает его заново при
    /// расчёте срока, а будить экраны снятых окон нечем.
    static OPEN_FOR_TESTS: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Открыт ли выпуск без ключа ([`OPEN_FOR_TESTS`]): в программе — никогда.
#[cfg(not(all(test, target_arch = "wasm32")))]
pub(super) const fn open_for_tests() -> bool {
    false
}

/// Открыт ли выпуск без ключа в браузерных тестах ([`OPEN_FOR_TESTS`]).
#[cfg(all(test, target_arch = "wasm32"))]
pub(super) fn open_for_tests() -> bool {
    OPEN_FOR_TESTS.with(std::cell::Cell::get)
}

/// Пока жив — у браузерного теста настоящий срок, а не открытый тестам
/// выпуск ([`OPEN_FOR_TESTS`]); снятый, открывает его снова.
#[cfg(all(test, target_arch = "wasm32"))]
pub(super) struct RealTerms;

#[cfg(all(test, target_arch = "wasm32"))]
impl RealTerms {
    /// Закрыть открытый тестам выпуск — и забыть, что о сроке помнит
    /// устройство от прошлых тестов: дни пробного периода (их пишет и окно
    /// с открытым выпуском, по данным теста) и найденный частью ключ базы —
    /// у окна с открытым выпуском он тестовый.
    pub(super) fn new() -> Self {
        OPEN_FOR_TESTS.with(|open| open.set(false));
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            for name in [
                "kvartik.trial",
                "kvartik.trial_data",
                "kvartik.trial_tin",
                "kvartik.license",
            ] {
                let _ = storage.remove_item(name);
            }
        }
        Self
    }
}

#[cfg(all(test, target_arch = "wasm32"))]
impl Drop for RealTerms {
    fn drop(&mut self) {
        OPEN_FOR_TESTS.with(|open| open.set(true));
    }
}

/// Введённые ключи и пробный период — одни на окно.
#[derive(Clone, Copy)]
pub struct Licenses {
    state: RwSignal<State>,
    /// Следит ли уже кто-то за базой (`watch`).
    watched: StoredValue<bool>,
    /// Владелец корня окна: слежение за базой живёт у него, а не у того,
    /// кто позвал `watch` первым, — первой может позвать форма, а она
    /// закрывается (ревью задачи 25).
    root: StoredValue<Option<Owner>>,
    /// День начала пробного периода без ключа на этом устройстве — первый
    /// запуск, первый день данных (`Device::trial_data`) или ответ сервера
    /// о ՀՎՀՀ до 0.0.162 (`Device::trial_tin`), самый ранний из тех, что
    /// устройство помнит; `None` — не помнит ни одного. Данные, открытые в
    /// этом окне, части добавляют сами ([`Licenses::access`]); начатый позже
    /// `license::LAST_TRIAL_START` срока не даёт.
    trial: Option<Date>,
    /// Открытые ключи, которыми проверяется подпись ([`signers`]): в программе —
    /// автора и сервера, в тестах — пары проб.
    signers: &'static [[u8; PUBLIC_KEY_BYTES]],
    /// Сегодня — один раз (Архитектура, «Время — параметр»).
    today: Option<Date>,
    /// Срок, который окно показывает, — метка, экран лицензии при запуске
    /// и окно о конце ключа: без проверки подписи (шапка модуля). `None` —
    /// ещё неизвестен.
    shown: RwSignal<Option<Access>>,
    /// Имя открытой базы: под ним устройство помнит её ключ; пусто — база
    /// ещё не выбрана. Сигналом и строкой — тем же типом, что у конторы:
    /// новый тип сигнала — новый код в главном wasm (Правило 1).
    base_name: RwSignal<String>,
    /// Стоит ли окно о конце ключа: программа под ним неактивна.
    covering: RwSignal<bool>,
    /// Запуск ли это программы во вкладке, а срок ещё не стал известен:
    /// тогда кончившийся срок открывает экран лицензии ([`Licenses::show`]).
    launch: StoredValue<bool>,
    /// Что мешает увести на экран лицензии и поднять окно о конце ключа,
    /// и данные открытой базы — одной ручкой: `Licenses` лежит в `Ctx`
    /// каждого экрана, и поле в нём — байты при каждом переносе `Ctx`, а у
    /// профиля — ещё и вариант перечисления больше порога клиппи.
    around: StoredValue<Around>,
}

/// Что вокруг срока. Что мешает увести на экран лицензии и поднять окно
/// о конце ключа (задача 92): начатая форма, экран первого запуска, окно
/// «Что нового» — и экран, с которым окно открылось. И данные открытой базы:
/// по моментам их записей пробный период идёт с первого дня данных
/// (задача 99, [`Licenses::data_since`]). И контора: её ключ «Pro» открывает
/// первых ИП списка (задача 38, `license::seat`).
#[derive(Clone, Copy)]
pub struct Around {
    pub router: Router,
    pub forms: Forms,
    pub welcome: RwSignal<bool>,
    pub program: Program,
    pub documents: Documents,
    pub clients: Clients,
    pub office: Office,
    /// Ключи «Pro» конторы, сколько их записей не читается и у каких ИП свой
    /// ключ — сигнал, который заводят части ([`Licenses::pro_signal`]);
    /// главный wasm кладёт `None`.
    /// Сигнал нового типа в главном wasm, как и поле в состоянии ключей,
    /// стоил ему сотен байт после brotli (замеры задачи 38, 2026-11-16).
    pub pro: Option<RwSignal<OfficeKeys>>,
}

/// Ключи «Pro» конторы — записи и сколько не читается, — и базы ИП со своим
/// действующим ключом: места в ключе «Pro» они не занимают (задача 103,
/// `Office::own_keys`). Их читают, только когда ключ «Pro» есть.
#[derive(Clone, Default)]
pub struct OfficeKeys {
    keys: Vec<OfficeLicense>,
    unreadable: usize,
    own: Vec<String>,
}

/// О конце какого ключа говорит окно поверх программы (задача 92): тариф
/// и последний день. О конце пробного периода без ключа окна больше нет
/// (задача 113): новых таких периодов нет, а о сроке говорит метка.
type Ending = Paid;

/// Где ключи.
#[derive(Clone, PartialEq, Debug)]
enum State {
    Loading,
    /// Прочитаны — все, и сколько не читается.
    Ready {
        licenses: Arc<Vec<License>>,
        unreadable: usize,
    },
    Failed(StoreError),
}

impl Licenses {
    /// Ключи окна и пробный период без ключа, начатый до задачи 113: с первого
    /// запуска, который помнит устройство, а были на устройстве данные раньше —
    /// с первого их дня (задача 99, `Device::trial_data`), и сервер сайта
    /// ответил днём на ՀՎՀՀ раньше — с него (задача 106, `Device::trial_tin`).
    /// Нового дня первого запуска окно не заводит: пробного периода без ключа
    /// после `license::LAST_TRIAL_START` нет. Документы и клиенты — базы,
    /// которую откроет окно: по моментам их записей части считают день данных
    /// ([`Licenses::data_since`]).
    pub fn start(today: Option<Date>, around: Around) -> Self {
        let device = Device::new();
        let trial = license::trial_start(
            license::trial_start(device.trial_start(), device.trial_data()),
            device.trial_tin(),
        );
        Self {
            state: RwSignal::new(State::Loading),
            watched: StoredValue::new(false),
            root: StoredValue::new(Owner::current()),
            trial,
            signers: signers(),
            today,
            shown: RwSignal::new(None),
            base_name: RwSignal::new(String::new()),
            covering: RwSignal::new(false),
            launch: StoredValue::new(!device::relaunched()),
            around: StoredValue::new(around),
        }
    }

    /// Вкладка выбрала базу `name`: её ключ — каким его в прошлый раз нашла
    /// часть, если устройство это помнит. Так метка срока стоит с первого
    /// кадра, а не ждёт части.
    pub fn chosen(&self, name: &str) {
        self.base_name.set(name.to_owned());
        if let Some(key) = Device::new().key_term(name) {
            self.show(self.known(key));
        }
    }

    /// База открылась пустой: ключей в ней нет — ни записи, ни удалённой, —
    /// и срок — один пробный период, что бы ни помнило устройство. Кроме
    /// конторы: у пустой базы бывает место в её ключе «Pro», и «пробный
    /// период кончился» мигнул бы, а при запуске увёл бы на экран лицензии
    /// (ревью задачи 38). Там срок скажет часть, проверив ключи.
    pub fn empty(&self) {
        if !Device::new().office() {
            self.show(self.known(None));
        }
    }

    /// Срок по ключу, проверенному раньше, и пробному периоду устройства.
    fn known(&self, key: Option<Paid>) -> Access {
        Access::known(self.trial.and_then(license::trial_last), key)
    }

    /// Показать срок; тот же — подписчиков не будить.
    ///
    /// Первый известный срок при запуске программы решает и экран: кончился
    /// он — пробный период или ключ — программа открывается экраном лицензии,
    /// где всё о покупке (задача 92, решение человека 2026-11-11). Только
    /// при запуске, а не при перезагрузке, возврате «Назад» и включённой
    /// новой версии — перезагрузка открывает тот же экран (CLAUDE.md,
    /// Правило 2), а какой это из них, помнит вкладка (`device::relaunched`).
    /// Данные это не запирает: с экрана лицензии человек уходит куда хочет,
    /// а «Назад» вернёт его на экран, с которым программа открылась. Успел
    /// он уйти с первого экрана или открыть форму — остаётся где был; стоит
    /// экран первого запуска — тоже. Решение одно, своего эффекта у него нет:
    /// эффект в главном wasm — около килобайта (Правило 1).
    fn show(&self, access: Access) {
        if self.shown.get_untracked() != Some(access) {
            self.shown.set(Some(access));
        }
        if self.launch.get_value() {
            self.launch.set_value(false);
            // Кончился — не «срока не было»: без ключа вовсе (задача 113) каждый
            // запуск на экране лицензии мешал бы смотреть программу, а о
            // пробном ключе зовёт метка.
            let ended = self
                .today
                .is_some_and(|today| access.term().is_some() && !access.runs(today));
            let calm = self.around.get_value();
            // Адресом, а не `Router::go`: окно идёт за адресом само, и «Назад»
            // вернёт прежний экран.
            if ended
                && !calm.welcome.get_untracked()
                && calm.router.untouched()
                && !calm.forms.busy()
            {
                platform::set_hash(&Screen::License.href());
            }
        }
    }

    /// Срок, который окно показывает, — отслеживаемое. Без проверки подписи:
    /// только для показа (шапка модуля); `None` — ещё неизвестен.
    pub(super) fn shown(&self) -> Option<Access> {
        self.shown.get()
    }

    /// Идёт ли сегодня срок, который окно показывает ([`Licenses::shown`]), —
    /// без проверки подписи: шагу пробного ключа первых шагов (задача 113),
    /// а запирает выпуск по-прежнему [`Licenses::access`]. Отслеживаемое.
    pub(super) fn open_now(&self) -> bool {
        open_for_tests()
            || self
                .today
                .zip(self.shown())
                .is_some_and(|(today, access)| access.runs(today))
    }

    /// Читать ключи, когда база открылась и когда её заменило
    /// восстановление из копии: ключ переезжает с копией. Зовут части,
    /// которым ключи нужны, а слежение одно и живёт у корня окна, до его
    /// конца: эффект Leptos умирает с владельцем, а первой может позвать
    /// форма профиля или документа — после её закрытия восстановленный
    /// ключ остался бы непрочитанным (ревью задачи 25).
    ///
    /// Там же срок, проверенный подписью, идёт в метку и в запись устройства
    /// ([`Licenses::shown`]) — когда прочитаны и ключи, и профиль: ключ на
    /// ՀՎՀՀ профиля, и до профиля любой ключ казался бы чужим, а у купившего
    /// мелькнуло бы «пробный период кончился». `profiles` — профиль открытой
    /// базы, у всех, кто зовёт, один.
    pub(super) fn watch(&self, base: Base, profiles: Profiles) {
        if self.watched.get_value() {
            return;
        }
        self.watched.set_value(true);
        let licenses = *self;
        let office = self.around.get_value().office;
        let follow = move || {
            // И когда список конторы перечитали или поправили: ключи «Pro» —
            // в конторе, и восстановленная копия или ключ, введённый в другой
            // вкладке, приходят с ним (ревью задачи 38).
            Effect::watch(
                move || {
                    office.track();
                    (base.is_open(), base.replacements())
                },
                move |(open, _), _, _| {
                    if !*open {
                        return;
                    }
                    if let Some(store) = base.get() {
                        leptos::task::spawn_local(async move { licenses.load(&store).await });
                    }
                },
                true,
            );
            Effect::new(move |_| {
                if !licenses.ready() || !profiles.ready() {
                    return;
                }
                let access = licenses.access(profiles);
                licenses.show(access);
                let name = licenses.base_name.get_untracked();
                let device = Device::new();
                if !name.is_empty() && device.key_term(&name) != Some(access.key()) {
                    device.set_key_term(&name, access.key());
                }
                // Данные открытой базы старше того, с чего устройство считает
                // пробный период, — запомнить их первый день: со следующего
                // запуска метка срока и экран лицензии знают его сразу, без
                // части (задача 99). Только раньше прежнего: день данных
                // устройства не «молодеет», когда открыт другой ИП. И только
                // день, с которого пробный период ещё мог начаться (задача 113):
                // свежие данные нового человека срока не дают, и писать их
                // незачем.
                if let Some(day) = licenses.data_since(profiles)
                    && day <= license::LAST_TRIAL_START
                    && licenses.trial.is_none_or(|start| day < start)
                    && device.trial_data().is_none_or(|known| day < known)
                {
                    device.set_trial_data(day);
                }
            });
            // Записи сверки ՀՎՀՀ с сервером до 0.0.162 (задача 106): сервера
            // больше нет, а согласие и время вопроса устройству ни к чему
            // (политика конфиденциальности, п. 2, редакция от 21.11.2026).
            // Ответ сервера (`Device::trial_tin`) остаётся: по нему досчитывается
            // начатый пробный период.
            Device::new().forget_trial_server();
        };
        match self.root.get_value() {
            Some(root) => root.with(follow),
            None => follow(),
        }
    }

    /// Ключ, о конце которого пора сказать окном поверх программы, — по сроку
    /// `access`, проверенному частью, если о нём ещё не сказано: в этом окне
    /// (`told`) или раньше, по записи устройства. Не по сроку метки
    /// ([`Licenses::shown`]): запись устройства могла отстать. Отслеживаемое.
    fn ending(&self, access: Access, told: RwSignal<Option<Ending>>) -> Option<Ending> {
        let today = self.today?;
        let base = self.base_name.get_untracked();
        if base.is_empty() {
            return None;
        }
        let device = Device::new();
        let key = access.ending_key(today)?;
        let said = match key.0 {
            Plan::Pro => device.pro_told(),
            Plan::Standard => device.key_told(&base),
        };
        (said != Some(key.1) && told.get() != Some(key)).then_some(key)
    }

    /// Окно о конце ключа `up` закрыли: о нём сказано — больше не встанет,
    /// ни в этом окне (`told`, и когда устройство не записало), ни потом.
    /// О ключе «Стандарт» помнит запись базы, о ключе «Pro» — одна на
    /// устройство: он у всех ИП устройства общий (задача 38).
    fn renewed(&self, up: RwSignal<Option<Ending>>, told: RwSignal<Option<Ending>>) {
        if let Some(ending) = up.get_untracked() {
            told.set(Some(ending));
            let device = Device::new();
            match ending {
                (Plan::Pro, last) => device.set_pro_told(last),
                (Plan::Standard, last) => {
                    device.set_key_told(&self.base_name.get_untracked(), last)
                }
            };
        }
        self.covering.set(false);
        up.set(None);
    }

    /// Стоит ли окно о конце ключа — отслеживаемое: программа под ним
    /// неактивна (`ui/mod.rs`).
    pub fn covering(&self) -> bool {
        self.covering.get()
    }

    /// Прочитать ключи. Есть в конторе ключ «Pro» — ещё и у каких ИП списка
    /// свой действующий ключ (задача 103): места они не занимают.
    async fn load(&self, store: &Store) {
        let office = self.around.get_value().office;
        let read = async {
            let base = store.read()?.list::<License>().await?;
            let office = office.pro_keys().await?;
            Ok::<_, StoreError>((base, office))
        };
        let state = match read.await {
            Ok((base, keys)) => {
                let own = match self.today {
                    Some(today) if !keys.records.is_empty() => {
                        office.own_keys(store, self.signers, today).await
                    }
                    _ => Vec::new(),
                };
                // Ключи конторы — раньше, чем «прочитано»: срок без них был бы
                // без места в ключе «Pro».
                self.pro_signal().set(OfficeKeys {
                    keys: keys.records,
                    unreadable: keys.unreadable,
                    own,
                });
                State::Ready {
                    licenses: Arc::new(base.records),
                    unreadable: base.unreadable,
                }
            }
            Err(error) => State::Failed(error),
        };
        self.state.set(state);
    }

    /// Сигнал ключей «Pro» конторы: заводит его первая часть, которой он нужен,
    /// у корня окна — сигнал, заведённый внутри расчёта, умер бы с ним, — и
    /// помнит в [`Around::pro`].
    fn pro_signal(&self) -> RwSignal<OfficeKeys> {
        if let Some(signal) = self.around.with_value(|around| around.pro) {
            return signal;
        }
        let make = || RwSignal::new(OfficeKeys::default());
        let signal = match self.root.get_value() {
            Some(root) => root.with(make),
            None => make(),
        };
        self.around.update_value(|around| around.pro = Some(signal));
        signal
    }

    /// Места ключей «Pro» конторы с верной подписью (`license::pro_seats`) —
    /// отслеживаемое. Подпись каждого ключа — раз на расчёт (ревью задачи 38).
    pub(super) fn pro_seats(&self) -> Vec<(u8, Date)> {
        self.pro_signal()
            .with(|office| license::pro_seats(self.signers, OfficeLicense::keys(&office.keys)))
    }

    /// Самый долгий ключ «Pro» конторы, который идёт в день `today`: число мест
    /// и последний день. Отслеживаемое.
    pub(super) fn pro_term(&self, today: Date) -> Option<(u8, Date)> {
        self.pro_seats()
            .into_iter()
            .filter(|&(_, last)| today <= last)
            .max_by_key(|&(_, last)| last)
    }

    /// Ключи «Pro» живых записей конторы — отслеживаемое.
    fn office_keys(&self) -> Vec<license::Key> {
        self.pro_signal()
            .with(|office| OfficeLicense::keys(&office.keys).cloned().collect())
    }

    /// Записанный ключ — в конец списка.
    fn put(&self, license: License) {
        self.state.update(|state| {
            if let State::Ready { licenses, .. } = state {
                Arc::make_mut(licenses).push(license);
            }
        });
    }

    /// Что-то, посчитанное по ключам; пока их нет — значение по умолчанию.
    /// Отслеживаемое.
    pub(super) fn with_keys<T: Default>(&self, read: impl FnOnce(&[License]) -> T) -> T {
        self.state.with(|state| match state {
            State::Ready { licenses, .. } => read(licenses),
            State::Loading | State::Failed(_) => T::default(),
        })
    }

    /// Прочитаны ли ключи — отслеживаемое: пока нет, выпуск не запирается,
    /// иначе у купившего ключ мигали бы слова о запертом выпуске.
    pub(super) fn ready(&self) -> bool {
        self.state
            .with(|state| matches!(state, State::Ready { .. }))
    }

    /// Что открыто — по ключам на ИНН профиля, месту открытого ИП в ключе
    /// «Pro» конторы (задача 38) и пробному периоду без ключа, начатому до
    /// задачи 113: с самого раннего из дней устройства и данных открытой базы.
    /// Отслеживаемое. Проверяет подпись каждого ключа — зовут только части
    /// (шапка модуля); пока ключи читаются, считается один пробный период.
    pub(super) fn access(&self, profiles: Profiles) -> Access {
        if open_for_tests() {
            let until = self.today.and_then(|today| today.add_days(365));
            return Access::known(None, until.map(|until| (Plan::Standard, until)));
        }
        let tin = profiles.with(|data| data.and_then(|data| data.tin.clone()));
        let trial = license::trial_start(self.trial, self.data_since(profiles));
        let seats = self.pro_seats();
        let own = self.state.with(|state| {
            let licenses: &[License] = match state {
                State::Ready { licenses, .. } => licenses,
                State::Loading | State::Failed(_) => &[],
            };
            Access::new(self.signers, License::keys(licenses), tin.as_ref(), trial)
        });
        own.with_seat(self.seat(&seats, own.key()))
    }

    /// Место открытого ИП в ключе «Pro» конторы (задача 38): ключ `seats`, у
    /// которого мест хватает до его места в списке. ИП со своим действующим
    /// ключом стоят в списке после остальных (задача 103, `office::place`):
    /// у других ИП — как их прочитала часть ([`Office::own_keys`]), а у
    /// открытого — по его ключу `key` сейчас, и введённый только что ключ
    /// место освобождает сразу. Отслеживаемое; `None` — ключа «Pro» нет или
    /// места не хватило.
    fn seat(&self, seats: &[(u8, Date)], key: Option<Paid>) -> Option<Paid> {
        if seats.is_empty() {
            return None;
        }
        let office = self.around.get_value().office;
        let current = office.current();
        let keyed = self
            .today
            .zip(key)
            .is_some_and(|(today, (_, last))| today <= last);
        let mut own: Vec<String> = self.pro_signal().with(|keys| {
            keys.own
                .iter()
                .filter(|name| **name != current)
                .cloned()
                .collect()
        });
        if keyed {
            own.push(current);
        }
        license::seat(seats, office.place(&own))
    }

    /// Идёт ключ «Pro» конторы, а у открытого ИП из списка нет ни места в нём,
    /// ни своего действующего ключа (задачи 38 и 103): об этом экран лицензии
    /// говорит словами. `access` — срок ИП с местом ([`Licenses::access`]): его
    /// ключ — самый долгий из своего и места. Отслеживаемое.
    pub(super) fn pro_seat_missing(&self, access: Access, today: Date) -> bool {
        self.pro_term(today).is_some()
            && access.key().is_none_or(|(_, last)| last < today)
            && self.around.get_value().office.place(&[]).is_some()
    }

    /// Первый день данных открытой базы (задача 99, `license::data_since`) —
    /// по моментам записей профиля, клиентов, документов, повторов и ключей,
    /// удалённых тоже. Отслеживаемое: восстановленная копия приносит свои
    /// моменты сразу. Пока что-то читается — по прочитанному: день станет
    /// только раньше. Проход по всем записям — только в частях (шапка модуля).
    fn data_since(&self, profiles: Profiles) -> Option<Date> {
        let today = self.today?;
        let Around {
            documents, clients, ..
        } = self.around.get_value();
        let since = |metas: &mut dyn Iterator<Item = &RecordMeta>| {
            license::data_since(metas.flat_map(license::moments), today)
        };
        let profile = profiles
            .profile()
            .and_then(|profile| since(&mut std::iter::once(profile.meta())));
        let clients = clients.with(|list, _| since(&mut list.iter().map(Stored::meta)));
        let documents = documents.with(|documents, recurrings, _| {
            since(
                &mut documents
                    .iter()
                    .map(Stored::meta)
                    .chain(recurrings.iter().map(Stored::meta)),
            )
        });
        let keys = self.with_keys(|licenses| since(&mut licenses.iter().map(Stored::meta)));
        [profile, clients, documents, keys]
            .into_iter()
            .flatten()
            .min()
    }

    /// За сколько дней до конца ключа срока `access` просить его продлить:
    /// [`RENEW_DAYS`], а у короткого ключа — пробного — `license::SOON_DAYS`.
    /// Короткий — по дню выпуска самого ключа среди введённых, своих и «Pro»
    /// конторы: в сроке его нет (`Paid` — тариф и последний день, и запись
    /// устройства о нём — договор между версиями). Отслеживаемое.
    fn renew_days(&self, access: Access) -> i32 {
        let Some((plan, last)) = access.key() else {
            return RENEW_DAYS;
        };
        let same = |key: &license::Key| key.plan() == plan && key.until() == last;
        let issued = self
            .with_keys(|list| {
                License::keys(list)
                    .find(|key| same(key))
                    .map(license::Key::issued)
            })
            .or_else(|| {
                self.office_keys()
                    .iter()
                    .find(|key| same(key))
                    .map(license::Key::issued)
            });
        match issued {
            Some(issued) if last.days_since(issued) < 2 * RENEW_DAYS => license::SOON_DAYS,
            _ => RENEW_DAYS,
        }
    }

    /// Сколько документов открытая база ещё выпустит без ключа (задача 135,
    /// `license::free_left`) — для метки, без срока: `Some(None)` — документы
    /// без ключа выпущены, `None` — документы ещё читаются. Отслеживаемое;
    /// зовёт и главный wasm — счёт по уже прочитанным документам
    /// (`Documents::issued`, им же считают первые шаги).
    fn free_left(&self) -> Option<Option<usize>> {
        let documents = self.around.get_value().documents;
        documents
            .ready()
            .then(|| Some(license::free_left(documents.issued().0)).filter(|&left| left > 0))
    }

    /// Введён ли ключ, выданный на `tin`, — по записи, без проверки
    /// подписи: форма профиля предупреждает, что ключ на прежний ИНН
    /// с новым не подойдёт. Отслеживаемое.
    pub(super) fn issued_to(&self, tin: &Tin) -> bool {
        self.with_keys(|licenses| License::keys(licenses).any(|key| key.tin() == tin))
    }

    /// Почему ключи не прочитались — отслеживаемое.
    fn failure(&self) -> Option<StoreError> {
        self.state.with(|state| match state {
            State::Failed(error) => Some(*error),
            State::Loading | State::Ready { .. } => None,
        })
    }

    /// Сколько записей ключей не читается — отслеживаемое.
    fn unreadable(&self) -> usize {
        let base = self.state.with(|state| match state {
            State::Ready { unreadable, .. } => *unreadable,
            State::Loading | State::Failed(_) => 0,
        });
        base + self.pro_signal().with(|office| office.unreadable)
    }
}

/// Строка «Лицензия» в группе «Программа» на экране профиля — ссылка на
/// экран лицензии. Без срока рядом: срок — это проверка подписи, а ей
/// в главном wasm не место (шапка модуля).
#[component]
pub fn LicenseEntry(lang: ReadSignal<Lang>) -> impl IntoView {
    view! {
        <a class="entry" href=Screen::License.href()>
            <span class="entry-main">
                <span class="entry-title">{tr(lang, Key::LicenseTitle)}</span>
            </span>
            {icon(Icon::Forward)}
        </a>
    }
}

/// Экран лицензии на языке окна: «назад» к профилю, заголовок и метка
/// копии, когда пора её сделать (Правило 2), — сразу, остальное — частью
/// книги с первого показа (`split::screen`).
#[component]
pub fn LicenseScreen(ctx: tax::Ctx, router: Router) -> impl IntoView {
    let lang = ctx.lang;
    view! {
        <a class="back" href=Screen::Profile.href()>
            {icon(Icon::Back)}
            <span>{tr(lang, Key::NavProfile)}</span>
        </a>
        <h1 tabindex="-1">{tr(lang, Key::LicenseTitle)}</h1>
        <BackupChip lang backups=ctx.backups nudge=true />
        {screen(lang, router, Screen::License, move || tax_part(ctx, Part::License))}
    }
}

/// Число дней — «14 дней», «1 день».
fn days(lang: Lang, n: i32) -> String {
    fill(
        plural(
            lang,
            u64::from(n.unsigned_abs()),
            Key::DaysOne,
            Key::DaysFew,
            Key::DaysMany,
        ),
        &[&i18n::integer(lang, i64::from(n))],
    )
}

/// Имя тарифа.
const fn plan_key(plan: Plan) -> Key {
    match plan {
        Plan::Standard => Key::PlanStandard,
        Plan::Pro => Key::PlanPro,
    }
}

/// Срок словами: что идёт, до какого дня и сколько дней осталось, а кончился —
/// когда.
pub(super) fn term_words(lang: Lang, access: Access, today: Date) -> String {
    let date = |day| i18n::date(lang, day);
    match (access.term(), access.days_left(today)) {
        (Some(Term::Trial { last }), Some(left)) => fill(
            t(lang, Key::LicenseTrialUntil),
            &[&date(last), &days(lang, left)],
        ),
        (Some(Term::Key { plan, last }), Some(left)) => fill(
            t(lang, Key::LicenseKeyUntil),
            &[t(lang, plan_key(plan)), &date(last), &days(lang, left)],
        ),
        (Some(Term::Trial { last }), None) => fill(t(lang, Key::LicenseTrialEnded), &[&date(last)]),
        (Some(Term::Key { last, .. }), None) => fill(t(lang, Key::LicenseKeyEnded), &[&date(last)]),
        (None, _) => t(lang, Key::LicenseNone).to_owned(),
    }
}

/// Какие кварталы открыты и после срока — «числа кварталов, кончившихся до
/// 9 ноября 2026 года включительно». Без срока — ничего.
fn quarters_open(lang: Lang, access: Access) -> Option<String> {
    access.term().map(|term| {
        fill(
            t(lang, Key::LicenseQuartersOpen),
            &[&i18n::date(lang, term.last())],
        )
    })
}

/// Строка «Купить ключ» с тарифами и ценами (задачи 35 и 103): ссылка на
/// страницу «Купить» сайта на языке окна — в новой вкладке, как условия
/// лицензии в «О программе»: страница вне программы, и программа остаётся
/// на своём экране. Цены и места — из ядра (`release::PRICE`, `PRO_PRICE`,
/// `PRO_SEATS`), те же, что на сайте; тарифы — частями строки, через точку
/// (`.entry-meta` в `base.css`).
#[component]
fn BuyEntry(lang: ReadSignal<Lang>) -> impl IntoView {
    view! {
        <ul class="list">
            <li>
                <a class="entry" href=move || release::buy_path(lang.get()) target="_blank" rel="noopener">
                    <span class="entry-main">
                        <span class="entry-title">{tr(lang, Key::LicenseBuy)}</span>
                        <span class="entry-meta">
                            <span>{move || {
                                let lang = lang.get();
                                let price = i18n::money(lang, release::PRICE);
                                fill(t(lang, Key::LicenseBuyPrice), &[t(lang, Key::PlanStandard), &price])
                            }}</span>
                            <span>{move || {
                                let lang = lang.get();
                                let price = i18n::money(lang, release::PRO_PRICE);
                                let seats = release::PRO_SEATS.to_string();
                                fill(t(lang, Key::LicenseBuyProPrice), &[t(lang, Key::PlanPro), &seats, &price])
                            }}</span>
                        </span>
                    </span>
                    {icon(Icon::Forward)}
                </a>
            </li>
        </ul>
    }
}

/// Ссылка на экран лицензии — из слов о запертом: «Купить или ввести ключ»
/// (задача 93) — «Ввести ключ» тому, кто его не покупал, звучит загадкой, —
/// а срока не было вовсе (`fresh`, задача 113) — «Получить пробный ключ»:
/// на экране лицензии письмо продавцу.
#[component]
pub(super) fn LicenseLink(lang: ReadSignal<Lang>, #[prop(optional)] fresh: bool) -> impl IntoView {
    let label = if fresh {
        Key::LicenseGetTrial
    } else {
        Key::LicenseBuyOrEnter
    };
    view! { <a class="button" href=Screen::License.href()><span class="label">{tr(lang, label)}</span></a> }
}

/// Письмо продавцу о пробном ключе (задача 113; условия, п. 3, редакция от
/// 21.11.2026): сколько дней и что ключ — на ИНН, кнопка «Написать продавцу»,
/// которая открывает почту человека с темой, ИНН и именем ИП из профиля
/// и словами согласия с условиями (`Key::BuyAccept`: пробный ключ — тот же
/// договор), и Telegram — для вопросов: ՀՎՀՀ и согласие — только почтой
/// (условия, п. 2; политика, п. 5). Сама программа ничего не отправляет.
/// Нажатие помнит устройство (`Device::trial_key_asked`): первые шаги идут
/// дальше, не дожидаясь ключа, — он приходит в течение рабочего дня.
#[component]
fn TrialKey(
    lang: ReadSignal<Lang>,
    profiles: Profiles,
    base_name: RwSignal<String>,
) -> impl IntoView {
    let tin = Memo::new(move |_| profiles.with(|data| data.and_then(|data| data.tin.clone())));
    let mail = move || {
        let lang = lang.get();
        let name = profiles.with(|data| {
            data.map(|data| {
                // Имя на языке окна, а нет его — первое записанное.
                std::iter::once(lang)
                    .chain(Lang::ALL)
                    .map(|lang| data.name.get(lang).as_str())
                    .find(|name| !name.is_empty())
                    .unwrap_or_default()
                    .to_owned()
            })
            .unwrap_or_default()
        });
        let tin = tin.with(|tin| {
            tin.as_ref()
                .map(|tin| tin.as_str().to_owned())
                .unwrap_or_default()
        });
        release::mailto(
            t(lang, Key::TrialMailSubject),
            &fill(
                t(lang, Key::TrialMailBody),
                &[&tin, &name, t(lang, Key::BuyAccept)],
            ),
        )
    };
    let asked = move |_| {
        Device::new().set_trial_key_asked(&base_name.get_untracked());
    };
    view! {
        <section class="notice trial-key">
            <p>{move || {
                let lang = lang.get();
                fill(t(lang, Key::LicenseTrialKeyAbout), &[&days(lang, license::TRIAL_KEY_DAYS)])
            }}</p>
            {move || tin.with(Option::is_none).then(|| view! { <p class="hint">{tr(lang, Key::LicenseTrialKeyNoTin)}</p> })}
            <div class="actions">
                <a class="button" href=mail on:click=asked>
                    <span class="label">{tr(lang, Key::LicenseTrialKeyWrite)}</span>
                </a>
                <a class="button link" href=release::TELEGRAM target="_blank" rel="noopener">
                    <span class="label">{tr(lang, Key::LicenseTrialKeyTelegram)}</span>
                </a>
            </div>
        </section>
    }
}

/// Карточка на главном экране: ключ — когда пора продлить, кончился срок —
/// что заперто. Сколько дней идёт пробный период или ключ, говорит метка
/// срока над карточками ([`LicenseChip`], задача 92), и карточки тогда нет.
/// Из части книги, как карточка налога.
#[component]
pub(super) fn LicenseCard(ctx: tax::Ctx) -> impl IntoView {
    let tax::Ctx {
        lang,
        sources,
        base,
        licenses,
        today,
        ..
    } = ctx;
    licenses.watch(base, sources.profiles);
    let access = Memo::new(move |_| licenses.access(sources.profiles));
    move || {
        let today = today?;
        // Пока ключи или профиль читаются — карточки нет: у купившего ключ
        // мелькнуло бы «пробный период кончился», а ключ — на ՀՎՀՀ профиля.
        if !licenses.ready() || !sources.profiles.ready() {
            return None;
        }
        let access = access.get();
        let left = access.days_left(today);
        let renew = matches!(access.term(), Some(Term::Key { .. }))
            && left.is_some_and(|left| left <= licenses.renew_days(access));
        // Срока не было вовсе (задача 113) — карточки нет: о пробном ключе
        // зовут метка срока и первые шаги, а «кончился» было бы неправдой.
        let over = access.term().is_some() && left.is_none();
        (renew || over).then(|| {
            view! {
                <div class="notice due" role="status">
                    {icon(Icon::Document)}
                    <p class="reminder">{move || {
                        let lang = lang.get();
                        let mut words = term_words(lang, access, today);
                        if renew {
                            for key in [Key::LicenseRenew, Key::LicenseRenewKeeps] {
                                words.push(' ');
                                words.push_str(t(lang, key));
                            }
                        }
                        if over {
                            words.push(' ');
                            words.push_str(t(lang, Key::LicenseLockedShort));
                        }
                        words
                    }}</p>
                    <LicenseLink lang />
                </div>
            }
        })
    }
}

/// Где стоит метка срока. В боковом меню метки нет («Kvartik Night», задача
/// 168): там — счётчик у «Лицензии», когда срок близко ([`LicenseCount`]).
#[derive(Clone, Copy)]
pub enum Place {
    /// На главном экране под днём — всегда.
    Home,
    /// Над остальными экранами — в последние [`license::SOON_DAYS`] дней
    /// и после конца срока; на главном и на экране лицензии её нет — там
    /// о сроке сказано и так.
    Screens(Router),
}

/// Метка срока (задача 92, решение человека 2026-11-11): сколько дней
/// осталось — пробного периода или ключа, — а кончился — что кончился;
/// срока не было вовсе — сколько документов база ещё выпустит без ключа,
/// «Без ключа: осталось 2 из 3 документов» (задача 135), а выпустила —
/// «Пробный ключ — бесплатно» (задача 113).
/// Ведёт на экран лицензии; где стоит и когда видна — [`Place`], на любой
/// ширине (с задачи 168 меню её не показывает). Громче — и заливкой,
/// и словами, не одним цветом (Правило 4).
///
/// В главном wasm — срок без проверки подписи ([`Licenses::shown`]); пока он
/// неизвестен или часы без даты, метки нет: у купившего ключ мелькнуло бы
/// «пробный период кончился».
#[component]
pub fn LicenseChip(lang: ReadSignal<Lang>, licenses: Licenses, place: Place) -> impl IntoView {
    move || {
        let today = licenses.today?;
        let access = licenses.shown()?;
        let term = access.term();
        let left = access.days_left(today);
        // Срока не было вовсе (задача 113) — тихо: ничего не кончилось, а
        // метка зовёт за пробным ключом; над остальными экранами её нет.
        let loud = term.is_some() && access.soon(today);
        if let Place::Screens(router) = place
            && (!loud || matches!(router.screen(), Screen::Home | Screen::License))
        {
            return None;
        }
        // Срока не было вовсе, а база ещё выпустит документ без ключа (задача
        // 135) — сколько осталось. Пока документы читаются, метки нет: иначе
        // мелькнули бы прежние слова или «3 из 3» у того, кто уже выпускал.
        let free = match term {
            None => licenses.free_left()?,
            Some(_) => None,
        };
        // Язык читается здесь же: сменился — метка рисуется заново, и своё
        // замыкание у слов было бы лишним кодом в главном wasm.
        let lang = lang.get();
        let words = match free {
            Some(free) => free_words(lang, free),
            None => chip_words(lang, term, left),
        };
        Some(chip(Screen::License.href(), Icon::Key, words, loud, true))
    }
}

/// Счётчик срока в боковом меню («Kvartik Night», задача 168): когда срок
/// подходит к концу ([`license::SOON_DAYS`]) — сколько дней осталось, «8 дн.»,
/// а кончился — «кончился»; иначе счётчика нет, и срока не было вовсе —
/// тоже: метка на главном ([`LicenseChip`]) говорит о нём всегда. И словом,
/// и заливкой напоминания (Правило 4).
#[component]
pub fn LicenseCount(lang: ReadSignal<Lang>, licenses: Licenses) -> impl IntoView {
    move || {
        let today = licenses.today?;
        let access = licenses.shown()?;
        access.term()?;
        if !access.soon(today) {
            return None;
        }
        let lang = lang.get();
        let words = match access.days_left(today) {
            Some(left) => fill(
                t(lang, Key::NavDays),
                &[&i18n::integer(lang, i64::from(left))],
            ),
            None => t(lang, Key::NavEnded).to_owned(),
        };
        Some(view! { <span class="count due">{words}</span> })
    }
}

/// Слова метки срока; срока не было вовсе — о пробном ключе (задача 113).
fn chip_words(lang: Lang, term: Option<Term>, left: Option<i32>) -> String {
    match (term, left) {
        (Some(Term::Trial { .. }), Some(left)) => {
            fill(t(lang, Key::LicenseChipTrial), &[&days(lang, left)])
        }
        (Some(Term::Key { .. }), Some(left)) => {
            fill(t(lang, Key::LicenseChipKey), &[&days(lang, left)])
        }
        (Some(Term::Trial { .. }), None) => t(lang, Key::LicenseChipTrialEnded).to_owned(),
        (Some(Term::Key { .. }), None) => t(lang, Key::LicenseChipKeyEnded).to_owned(),
        (None, _) => t(lang, Key::LicenseChipNone).to_owned(),
    }
}

/// Окно «Срок лицензии подходит к концу» (задача 92, решение человека
/// 2026-11-11): до конца ключа не больше [`license::SOON_DAYS`] дней — окно
/// поверх программы, один раз на ключ: закрытое, оно больше не встаёт,
/// а дальше говорят метка цветом напоминания и карточка «продлите ключ». Ждёт,
/// пока стоят первый запуск или «Что нового» и пока открыта форма. О конце
/// пробного периода без ключа окна больше нет (задача 113): новых таких
/// периодов нет, а о сроке начатых говорит метка.
///
/// Всё окно — в части книги, с карточками главного экрана (`Part::Card`): оно
/// встаёт раз в срок, а часть грузится при открытии, когда в базе есть данные;
/// у пустой базы окна нет — терять ей нечего. Карточки — внутри главного
/// экрана, спрятанного, когда открыт другой, поэтому окно встаёт в конец
/// страницы (`Portal`), а не на месте карточек. Программа под ним неактивна
/// ([`Licenses::covering`]).
#[component]
pub(super) fn RenewDialog(ctx: tax::Ctx) -> impl IntoView {
    let licenses = ctx.licenses;
    let profiles = ctx.sources.profiles;
    licenses.watch(ctx.base, profiles);
    let access = Memo::new(move |_| licenses.access(profiles));
    let up = RwSignal::new(None::<Ending>);
    // О каком сроке сказано в этом окне: карточки главного экрана живут, пока
    // живо окно, и вместе с ними — это.
    let told = RwSignal::new(None::<Ending>);
    Effect::new(move |_| {
        if up.get_untracked().is_some() {
            return;
        }
        // Пока ключи или профиль читаются, срока с проверкой ещё нет: ключ —
        // на ՀՎՀՀ профиля, и до них у купившего был бы один пробный период.
        if !licenses.ready() || !profiles.ready() {
            return;
        }
        let Some(ending) = licenses.ending(access.get(), told) else {
            return;
        };
        let calm = licenses.around.get_value();
        if !calm.welcome.get() && !calm.program.blocks() && !ctx.forms.any() {
            licenses.covering.set(true);
            up.set(Some(ending));
        }
    });
    let shown = Memo::new(move |_| up.with(Option::is_some));
    move || {
        shown
            .get()
            .then(|| view! { <Portal><RenewCard ctx up told /></Portal> })
    }
}

/// `id` заголовка окна о конце ключа: по нему окно названо для диктора и на
/// нём встаёт фокус.
const RENEW_TITLE: &str = "renew-title";

/// Само окно о конце ключа — уже в части книги: сколько дней и до какого дня,
/// что запрёт конец срока и что дни прежнего при продлении не пропадут;
/// «Продлить» — на экран лицензии — и «Понятно». Закрывают его обе кнопки
/// и Escape. Фокус — на заголовке, после кадра, как у «Что нового».
#[component]
fn RenewCard(
    ctx: tax::Ctx,
    up: RwSignal<Option<Ending>>,
    told: RwSignal<Option<Ending>>,
) -> impl IntoView {
    let tax::Ctx { lang, licenses, .. } = ctx;
    request_animation_frame(|| {
        let title = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(RENEW_TITLE));
        if let Some(title) = title {
            let _ = title.unchecked_into::<HtmlElement>().focus();
        }
    });
    let close = move || licenses.renewed(up, told);
    let keydown = move |event: KeyboardEvent| {
        if event.key() == "Escape" {
            close();
        }
    };
    let renew = move |_| {
        close();
        platform::set_hash(&Screen::License.href());
    };
    let words = move || {
        let lang = lang.get();
        let ending = up.get()?;
        let left = Access::known(None, Some(ending)).days_left(licenses.today?)?;
        Some(fill(
            t(lang, Key::LicenseSoonText),
            &[&days(lang, left), &i18n::date(lang, ending.1)],
        ))
    };
    view! {
        <div class="update" role="dialog" aria-modal="true" aria-labelledby=RENEW_TITLE on:keydown=keydown>
            <div class="update-card">
                <h2 id=RENEW_TITLE tabindex="-1">{tr(lang, Key::LicenseSoonTitle)}</h2>
                <p class="renew-words">{words}</p>
                <p class="renew-words">{tr(lang, Key::LicenseRenewKeeps)}</p>
                <button type="button" class="wide" on:click=renew>
                    <span class="label">{tr(lang, Key::LicenseSoonRenew)}</span>
                </button>
                <button type="button" class="wide secondary" on:click=move |_| close()>
                    <span class="label">{tr(lang, Key::LicenseSoonOk)}</span>
                </button>
            </div>
        </div>
    }
}

/// Что сказать после «Ввести ключ».
#[derive(Clone, PartialEq, Debug)]
enum Said {
    /// Ключ записан; ИНН — его и профиля, когда они не сходятся.
    Entered {
        key_tin: Tin,
        profile_tin: Option<Tin>,
    },
    /// Ключ «Pro» записан в контору (задача 38): столько в нём мест.
    EnteredPro { seats: u8 },
    /// Ключей «Pro» в конторе уже `license::MAX_KEYS` — больше не бывает.
    ProFull,
    /// Ключей у этого ИП уже `license::MAX_KEYS` — больше не бывает.
    KeysFull,
    /// Этот ключ уже введён.
    Known,
    /// Не ключ, ключ новее программы или подпись не сходится.
    Refused(KeyError),
    /// Хранилище не записало.
    Failed(StoreError),
}

/// Содержимое экрана лицензии: срок и что заперто, ввод ключа и введённые
/// ключи.
#[component]
pub(super) fn LicensePage(ctx: tax::Ctx) -> impl IntoView {
    let tax::Ctx {
        lang,
        sources,
        base,
        licenses,
        forms,
        today,
        ..
    } = ctx;
    let profiles = sources.profiles;
    let office = licenses.around.get_value().office;
    licenses.watch(base, profiles);
    let access = Memo::new(move |_| licenses.access(profiles));
    let profile_tin =
        Memo::new(move |_| profiles.with(|data| data.and_then(|data| data.tin.clone())));
    let typed = RwSignal::new(String::new());
    let said = RwSignal::new(None::<Said>);
    let busy = RwSignal::new(false);
    forms.hold_while(move || busy.get() || typed.with(|text| !text.is_empty()));

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let key = match license::Key::read(&typed.get_untracked(), licenses.signers) {
            Ok(key) => key,
            Err(error) => {
                said.set(Some(Said::Refused(error)));
                return;
            }
        };
        // Ключ «Pro» — в контору (задача 38): он открывает ИП списка по местам,
        // а не ИП своего ՀՎՀՀ, и в копию одного ИП не идёт.
        if let Some(seats) = key.seats() {
            busy.set(true);
            let profile = profiles.profile();
            leptos::task::spawn_local(async move {
                let entered = office.enter_pro(key, profile).await;
                busy.set(false);
                said.set(Some(match entered {
                    Ok(ProEntry::Entered) => {
                        typed.set(String::new());
                        Said::EnteredPro { seats }
                    }
                    Ok(ProEntry::Known) => Said::Known,
                    Ok(ProEntry::Full) => Said::ProFull,
                    Err(error) => Said::Failed(error),
                }));
            });
            return;
        }
        let Some(store) = base.get() else {
            said.set(Some(Said::Failed(StoreError::Unavailable)));
            return;
        };
        busy.set(true);
        leptos::task::spawn_local(async move {
            let entered = enter(&store, key.clone()).await;
            busy.set(false);
            said.set(Some(match entered {
                Ok(KeyEntry::New(license)) => {
                    licenses.put(license);
                    typed.set(String::new());
                    let profile_tin = profile_tin.get_untracked();
                    Said::Entered {
                        key_tin: key.tin().clone(),
                        profile_tin,
                    }
                }
                // Ключ уже в базе, а окно его, может быть, не прочитало —
                // показать то, что в базе.
                Ok(KeyEntry::Known) => {
                    licenses.load(&store).await;
                    Said::Known
                }
                Ok(KeyEntry::Full) => Said::KeysFull,
                Err(error) => Said::Failed(error),
            }));
        });
    };

    // Срок известен: ключи и профиль прочитаны — до того у купившего мелькнуло
    // бы «пробный период кончился», а ключ — на ՀՎՀՀ профиля.
    let known = Memo::new(move |_| licenses.ready() && profiles.ready());
    let status = move || {
        let lang = lang.get();
        let access = access.get();
        let today = today?;
        if !known.get() {
            return None;
        }
        let mut lines = vec![(term_words(lang, access, today), false)];
        // Ключ «Pro» конторы идёт, а места в нём у этого ИП нет (задача 38):
        // места заняли ИП, добавленные раньше. Громко — только когда из-за
        // этого заперт выпуск. Со своим действующим ключом ИП места не нужно,
        // и о нём ни слова (задача 103).
        if licenses.pro_seat_missing(access, today) {
            lines.push((
                t(lang, Key::LicenseProNoSeat).to_owned(),
                !access.runs(today),
            ));
        }
        match access.days_left(today) {
            Some(left)
                if matches!(access.term(), Some(Term::Key { .. }))
                    && left <= licenses.renew_days(access) =>
            {
                lines.push((t(lang, Key::LicenseRenew).to_owned(), true));
                lines.push((t(lang, Key::LicenseRenewKeeps).to_owned(), false));
            }
            Some(_) => {}
            // Что заперто и что нет — списками ниже (`Gives`), а здесь —
            // одной строкой, как у карточки на главном. Без срока база ещё
            // выпустит документы без ключа (задача 135) — сколько; выпустила,
            // а срока не было вовсе, — что они уже выпущены. Пока документы
            // читаются — как прежде.
            None => match licenses.free_left() {
                Some(Some(free)) => {
                    let all = i18n::integer(lang, license::FREE_DOCUMENTS as i64);
                    let words = fill(
                        t(lang, Key::LicenseFreeLeft),
                        &[&i18n::integer(lang, free as i64), &all],
                    );
                    lines.push((words, false));
                }
                free => {
                    if free.is_some() && access.term().is_none() {
                        lines.push((free_used(lang), false));
                    }
                    lines.push((t(lang, Key::LicenseLockedShort).to_owned(), true));
                }
            },
        }
        Some(
            lines
                .into_iter()
                .map(|(words, strong)| view! { <p class:reminder=strong>{words}</p> })
                .collect_view(),
        )
    };
    // «Уже купили ключ?» — пока не идёт ключ (задача 93): новое устройство
    // купившего начинает без ключа.
    let unkeyed = move || {
        known.get()
            && today.is_some_and(|today| {
                let access = access.get();
                !(matches!(access.term(), Some(Term::Key { .. })) && access.runs(today))
            })
    };

    // Пробный ключ (задача 113) — тому, у кого ключа на ИНН профиля и места
    // в ключе «Pro» нет и не было: купившему, у которого ключ кончился,
    // пробный не нужен. Наверху: это шаг, который нужен сейчас.
    let keyless = move || known.get() && access.with(|access| access.key().is_none());
    let base_name = licenses.base_name;

    view! {
        {move || status().map(|lines| view! { <div class="notice" role="status">{lines}</div> })}
        {move || keyless().then(|| view! { <TrialKey lang profiles base_name /> })}
        {move || unkeyed().then(|| view! { <p class="have-key">{tr(lang, Key::LicenseHaveKey)}</p> })}
        <BuyEntry lang />
        {move || licenses.failure().map(|error| view! { <p role="alert">{tr(lang, error_key(error))}</p> })}
        {move || {
            let count = licenses.unreadable();
            (count > 0).then(|| view! {
                <p role="alert">{move || {
                    let lang = lang.get();
                    fill(t(lang, Key::LicenseUnreadable), &[&i18n::integer(lang, count as i64)])
                }}</p>
            })
        }}
        <form on:submit=submit>
            <label>
                {tr(lang, Key::LicenseKey)}
                <textarea
                    rows="4"
                    autocomplete="off"
                    autocapitalize="characters"
                    spellcheck="false"
                    maxlength="1000"
                    bind:value=typed
                ></textarea>
            </label>
            <p class="hint">{tr(lang, Key::LicenseKeyHint)}</p>
            {move || said.get().map(|said| view! { <Said lang said /> })}
            <button type="submit" class="wide" disabled=move || busy.get()>
                <span class="label">{tr(lang, Key::LicenseEnter)}</span>
            </button>
        </form>
        <EnteredKeys lang licenses profile_tin />
        <Gives lang access known today />
        <Devices lang />
    }
}

/// «Что даёт ключ» (задача 93): что открывает срок и что работает всегда —
/// двумя списками, и всегда, а не одной фразой после конца срока:
/// пробующему это нужно заранее. Кончился срок — у первого списка «сейчас
/// закрыто» словом, а не только цветом (Правило 4); числа кварталов,
/// кончившихся в срок, — с днём конца срока, когда он известен. Те же списки
/// — в ответе «Что будет без ключа?» страницы «Купить»
/// (`i18n::LICENSE_WITH_TERM`, `i18n::LICENSE_ALWAYS`).
#[component]
fn Gives(
    lang: ReadSignal<Lang>,
    access: Memo<Access>,
    known: Memo<bool>,
    today: Option<Date>,
) -> impl IntoView {
    let closed = move || known.get() && today.is_some_and(|today| !access.get().runs(today));
    let last = move || {
        known
            .get()
            .then(|| access.get().term().map(Term::last))
            .flatten()
    };
    view! {
        <h2>{tr(lang, Key::LicenseGives)}</h2>
        <p>{move || free_documents(lang.get())}</p>
        <h3 class="gives-title">
            {tr(lang, Key::LicenseWithTerm)}
            {move || closed().then(|| view! { <span class="gives-closed">{tr(lang, Key::LicenseClosedNow)}</span> })}
        </h3>
        <ul class="gives">
            {i18n::LICENSE_WITH_TERM.into_iter().map(|key| view! { <li>{tr(lang, key)}</li> }).collect_view()}
        </ul>
        <h3 class="gives-title">{tr(lang, Key::LicenseAlways)}</h3>
        <ul class="gives">
            {i18n::LICENSE_ALWAYS
                .into_iter()
                .map(|key| view! {
                    <li>{move || {
                        let lang = lang.get();
                        match last() {
                            Some(last) if key == Key::LicenseAlwaysReport => {
                                fill(t(lang, Key::LicenseAlwaysReportUntil), &[&i18n::date(lang, last)])
                            }
                            _ => t(lang, key).to_owned(),
                        }
                    }}</li>
                })
                .collect_view()}
        </ul>
    }
}

/// «Первые 3 документа — счета или акты — у каждого ИП можно выпустить и без
/// ключа» (задача 135) — над списками «Что даёт ключ», здесь и на странице
/// «Купить»: число — из ядра (`license::FREE_DOCUMENTS`).
fn free_documents(lang: Lang) -> String {
    let count = license::FREE_DOCUMENTS as u64;
    let documents = fill(
        plural(
            lang,
            count,
            Key::DocumentsOne,
            Key::DocumentsFew,
            Key::DocumentsMany,
        ),
        &[&i18n::integer(lang, count as i64)],
    );
    fill(t(lang, Key::LicenseFreeDocuments), &[&documents])
}

/// «На других устройствах» (задача 93): ключ выдан на ИНН, а не на
/// устройство, и два пути — копией (переедут и данные, и ключ) или только
/// ключом; что данные сами не переходят, копия сливается, а выпуск на
/// остальных устройствах выключают в настройках — два устройства порознь
/// выдадут одинаковые номера (задача 41);
/// что Safari и программа с «Домой» или из Dock — два места (Правило 6).
/// Ссылка — на экран копии. Те же строки — в ответах страницы «Купить».
#[component]
fn Devices(lang: ReadSignal<Lang>) -> impl IntoView {
    view! {
        <h2>{tr(lang, Key::LicenseDevices)}</h2>
        <p>{tr(lang, Key::LicenseDevicesKey)}</p>
        <p class="devices-way">{move || {
            let lang = lang.get();
            fill(
                t(lang, Key::LicenseMoveBackup),
                &[t(lang, Key::BackupMake), t(lang, Key::WelcomeHaveBackup), t(lang, Key::BackupRestore)],
            )
        }}</p>
        <ul class="list">
            <li>
                <a class="entry" href=Screen::Backup.href()>
                    <span class="entry-main">
                        <span class="entry-title">{tr(lang, Key::BackupTitle)}</span>
                    </span>
                    {icon(Icon::Forward)}
                </a>
            </li>
        </ul>
        <p class="devices-way">{move || {
            let lang = lang.get();
            fill(
                t(lang, Key::LicenseMoveKey),
                &[t(lang, Key::NavProfile), t(lang, Key::LicenseTitle), t(lang, Key::LicenseCopy)],
            )
        }}</p>
        <p class="devices-way warning">{tr(lang, Key::LicenseDevicesData)}</p>
        <p class="devices-way hint">{tr(lang, Key::LicenseDevicesApple)}</p>
    }
}

/// Слова после «Ввести ключ».
#[component]
fn Said(lang: ReadSignal<Lang>, said: Said) -> impl IntoView {
    match said {
        Said::Entered {
            key_tin,
            profile_tin,
        } => {
            let mismatch = (profile_tin.as_ref() != Some(&key_tin)).then(|| {
                let key_tin = key_tin.as_str().to_owned();
                let profile_tin = profile_tin.map(|tin| tin.as_str().to_owned());
                view! {
                    <p class="warning" role="alert">{move || {
                        let lang = lang.get();
                        match &profile_tin {
                            Some(profile_tin) => fill(t(lang, Key::LicenseOtherTin), &[&key_tin, profile_tin]),
                            None => fill(t(lang, Key::LicenseNoTin), &[&key_tin]),
                        }
                    }}</p>
                }
            });
            view! {
                <p role="status">{tr(lang, Key::LicenseEntered)}</p>
                {mismatch}
            }
            .into_any()
        }
        Said::EnteredPro { seats } => view! {
            <p role="status">{move || {
                let lang = lang.get();
                fill(
                    t(lang, Key::LicenseProEntered),
                    &[&i18n::integer(lang, i64::from(seats)), t(lang, Key::OfficeTitle)],
                )
            }}</p>
        }
        .into_any(),
        Said::ProFull => full_words(lang, Key::LicenseProFull).into_any(),
        Said::KeysFull => full_words(lang, Key::LicenseKeysFull).into_any(),
        Said::Known => view! { <p role="status">{tr(lang, Key::LicenseKnown)}</p> }.into_any(),
        Said::Refused(error) => {
            let key = match error {
                KeyError::Malformed => Key::LicenseMalformed,
                KeyError::Newer => Key::LicenseNewer,
                KeyError::Forged => Key::LicenseForged,
            };
            view! { <p role="alert">{tr(lang, key)}</p> }.into_any()
        }
        Said::Failed(error) => {
            view! { <p role="alert">{tr(lang, error_key(error))}</p> }.into_any()
        }
    }
}

/// Введённые ключи — новые сверху: тариф, ИНН, срок и что с ключом не так.
/// Ключи «Pro» конторы (задача 38) — здесь же, с числом мест и словами, что
/// они — для ИП списка: ИНН профиля им не нужен.
#[component]
fn EnteredKeys(
    lang: ReadSignal<Lang>,
    licenses: Licenses,
    profile_tin: Memo<Option<Tin>>,
) -> impl IntoView {
    let keys = Memo::new(move |_| {
        let mut keys: Vec<(license::Key, bool)> = licenses.with_keys(|list| {
            License::keys(list)
                .cloned()
                .map(|key| (key, false))
                .collect()
        });
        keys.extend(licenses.office_keys().into_iter().map(|key| (key, true)));
        keys.sort_by_key(|(key, _)| std::cmp::Reverse((key.until(), key.issued())));
        keys
    });
    move || {
        let keys = keys.get();
        (!keys.is_empty()).then(|| {
            let rows = keys
                .into_iter()
                .map(|(key, in_office)| {
                    let signed = key.signed_by(licenses.signers);
                    let tin = key.tin().as_str().to_owned();
                    // Ключ «Pro» без ИНН (подарок на пробу) — словами, а не
                    // номером из нулей (`license::NO_TIN`).
                    let no_tin = key.without_tin();
                    let (plan, issued, until) = (key.plan(), key.issued(), key.until());
                    let seats = key.seats().filter(|_| in_office);
                    // Ключ с чужой подписью копировать незачем: он ничего не
                    // откроет и на другом устройстве.
                    let copy = signed.then(|| view! { <KeyCopy lang text=key.text() /> });
                    let other =
                        move || !in_office && profile_tin.with(|profile| profile.as_ref() != Some(key.tin()));
                    view! {
                        <li class="entry">
                            <span class="entry-main">
                                <span class="entry-title">{tr(lang, plan_key(plan))}</span>
                                <span class="entry-meta">{move || {
                                    let lang = lang.get();
                                    // День выдачи и последний день — порознь, а не
                                    // промежутком: ключ, оплаченный заранее,
                                    // считается со дня после прежнего (условия,
                                    // п. 4.1).
                                    let mut facts = vec![
                                        if no_tin {
                                            t(lang, Key::LicenseKeyNoTin).to_owned()
                                        } else {
                                            fill(t(lang, Key::TinShort), &[&tin])
                                        },
                                        fill(t(lang, Key::LicenseIssuedOn), &[&i18n::date(lang, issued)]),
                                        fill(t(lang, Key::LicenseLastDay), &[&i18n::date(lang, until)]),
                                    ];
                                    if let Some(seats) = seats {
                                        facts.push(fill(t(lang, Key::LicenseSeats), &[&i18n::integer(lang, i64::from(seats))]));
                                        facts.push(t(lang, Key::LicenseForOffice).to_owned());
                                    }
                                    if !signed {
                                        facts.push(t(lang, Key::LicenseNotSigned).to_owned());
                                    } else if other() {
                                        facts.push(t(lang, Key::LicenseNotProfileTin).to_owned());
                                    }
                                    facts.join(" · ")
                                }}</span>
                                {copy}
                            </span>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <h2>{tr(lang, Key::LicenseKeys)}</h2>
                <ul class="list">{rows}</ul>
            }
        })
    }
}

/// «Скопировать ключ» у введённого ключа с верной подписью (задача 93): после
/// ввода окно ключа не показывало, и за ним шли в письмо продавца. Ключ —
/// записью, как его выдал автор (`license::Key::text`), для своих устройств
/// (условия, п. 4.3). В буфер — в самом нажатии, до первого `await`
/// (`platform::clipboard`); не легло — словами, и ключ встаёт текстом,
/// который выделяется целиком одним касанием
/// (`.claude/rules/pitfalls/browser-api.md`, «Буфер обмена»).
#[component]
fn KeyCopy(lang: ReadSignal<Lang>, text: String) -> impl IntoView {
    let text = StoredValue::new(text);
    let copied = RwSignal::new(None::<bool>);
    let copy = move |_| {
        let written = clipboard::copy(&text.get_value());
        leptos::task::spawn_local(async move { copied.set(Some(written.await.is_ok())) });
    };
    view! {
        <span class="key-copy">
            <button type="button" class="secondary" on:click=copy>
                {icon(Icon::Copy)}
                <span class="label">{tr(lang, Key::LicenseCopy)}</span>
            </button>
            <span class="hint">{tr(lang, Key::LicenseCopyFor)}</span>
        </span>
        {move || copied.get().map(|done| if done {
            view! { <span class="key-status" role="status">{tr(lang, Key::ReportCopied)}</span> }.into_any()
        } else {
            view! {
                <span class="key-status" role="status">{tr(lang, Key::LicenseCopyFailed)}</span>
                <span class="key-text">{text.get_value()}</span>
            }
            .into_any()
        })}
    }
}

/// Слова о пределе записей ключей `license::MAX_KEYS` — шаблоном `words`.
fn full_words(lang: ReadSignal<Lang>, words: Key) -> impl IntoView {
    view! {
        <p role="alert">{move || {
            let lang = lang.get();
            fill(t(lang, words), &[&i18n::integer(lang, MAX_KEYS as i64)])
        }}</p>
    }
}

/// Ввести ключ — одной транзакцией: прочитать введённые, записать новый
/// (команда ядра `License::enter`). `None` — этот ключ уже введён.
async fn enter(store: &Store, key: license::Key) -> Result<KeyEntry, StoreError> {
    let tx = store.write()?;
    let entered = tx.list::<License>().await?;
    // Записей ключей больше `MAX_KEYS` не бывает (ревью задачи 38):
    // транзакция без записи кончается сама.
    if entered.records.len() >= MAX_KEYS {
        return Ok(KeyEntry::Full);
    }
    let Some(license) = License::enter(key, &entered.records, clock::now()) else {
        return Ok(KeyEntry::Known);
    };
    let mut writes = Writes::default();
    writes.insert(&license);
    tx.commit(writes).await?;
    Ok(KeyEntry::New(license))
}

/// Чем кончился ввод ключа в базу ИП ([`enter`]).
enum KeyEntry {
    /// Записан.
    New(License),
    /// Этот ключ уже введён.
    Known,
    /// Записей ключей у ИП уже `license::MAX_KEYS`: больше не бывает.
    Full,
}

/// Слова о запертом выпуске — в форме документа вместо «Выпустить»: срок,
/// что выпуск с ключом, а черновик сохраняется и без него. Срока не было
/// вовсе — ещё и что документы без ключа уже выпущены (задача 135): иначе
/// замок после трёх выпущенных выглядел бы поломкой.
#[component]
pub(super) fn IssueLocked(lang: ReadSignal<Lang>, access: Access, today: Date) -> impl IntoView {
    let fresh = access.term().is_none();
    view! {
        <div class="notice due" role="status">
            {icon(Icon::Document)}
            <p class="reminder">{move || {
                let lang = lang.get();
                let mut words = term_words(lang, access, today);
                if fresh {
                    words.push(' ');
                    words.push_str(&free_used(lang));
                }
                words.push(' ');
                words.push_str(t(lang, Key::DocIssueLocked));
                words
            }}</p>
            <LicenseLink lang fresh />
        </div>
    }
}

/// «Документы без ключа у этого ИП уже выпущены: 3 из 3» (задача 135).
fn free_used(lang: Lang) -> String {
    let all = i18n::integer(lang, license::FREE_DOCUMENTS as i64);
    fill(t(lang, Key::LicenseFreeUsed), &[&all, &all])
}

/// Метка «Без ключа: осталось 2 из 3 документов» (задача 135) — словами
/// `LicenseChipFree`, сколько база ещё выпустит без срока.
fn free_words(lang: Lang, left: usize) -> String {
    fill(
        t(lang, Key::LicenseChipFree),
        &[
            &i18n::integer(lang, left as i64),
            &i18n::integer(lang, license::FREE_DOCUMENTS as i64),
        ],
    )
}

/// Метка над «Выпустить» (задача 135): срок не идёт, а база ещё выпустит
/// `left` документов без ключа — та же разметка, что у метки срока в меню
/// и на главном ([`LicenseChip`]), и ведёт она туда же, на экран лицензии.
/// Видна и на компьютере (`.issue-free` в `base.css`): в меню она одна из
/// многих, а здесь — у самого выпуска.
#[component]
pub(super) fn IssueFree(lang: ReadSignal<Lang>, left: usize) -> impl IntoView {
    view! {
        <p class="issue-free">
            {move || chip(Screen::License.href(), Icon::Key, free_words(lang.get(), left), false, false)}
        </p>
    }
}

/// Слова о запертых числах квартала — на экране чисел для расчёта вместо
/// полей: срок и какие кварталы открыты.
#[component]
pub(super) fn ReportLocked(lang: ReadSignal<Lang>, access: Access, today: Date) -> impl IntoView {
    view! {
        <div class="notice due" role="status">
            {icon(Icon::Document)}
            <p class="reminder">{move || {
                let lang = lang.get();
                let mut words = format!("{} {}", term_words(lang, access, today), t(lang, Key::ReportLocked));
                if let Some(open) = quarters_open(lang, access) {
                    words.push(' ');
                    words.push_str(&open);
                }
                words
            }}</p>
            <LicenseLink lang fresh=access.term().is_none() />
        </div>
    }
}

/// Заперт ли выпуск сегодня — срока нет или он кончился, а документы без
/// ключа база уже выпустила (задача 135, `Access::issue`); тогда — сегодня,
/// для слов. `issued` — сколько документов база выпустила
/// (`Documents::issued`); `None` — документы ещё читаются. `None` в ответе —
/// выпуск открыт, ключи или документы ещё читаются или часы без даты: без
/// сегодня срок не сравнить, и выпуск не запирается. Отслеживаемое.
pub(super) fn issue_locked(
    licenses: Licenses,
    access: Access,
    issued: Option<usize>,
    today: Option<Date>,
) -> Option<Date> {
    let today = today?;
    let issued = issued?;
    (licenses.ready() && !access.issue(today, issued)).then_some(today)
}

/// Сколько документов база ещё выпустит без ключа (задача 135), когда срок
/// не идёт: тогда над «Выпустить» — метка ([`IssueFree`]). `None` — срок
/// идёт, документы без ключа выпущены, ключи или документы ещё читаются или
/// часы без даты. Отслеживаемое.
pub(super) fn issue_free(
    licenses: Licenses,
    access: Access,
    issued: Option<usize>,
    today: Option<Date>,
) -> Option<usize> {
    let today = today?;
    let left = license::free_left(issued?);
    (licenses.ready() && !access.runs(today) && left > 0).then_some(left)
}

/// Заперты ли числа квартала `quarter` — так же, как выпуск
/// ([`issue_locked`]). Отслеживаемое.
pub(super) fn report_locked(
    licenses: Licenses,
    access: Access,
    quarter: Quarter,
    today: Option<Date>,
) -> Option<Date> {
    let today = today?;
    (licenses.ready() && !access.report(quarter, today)).then_some(today)
}
