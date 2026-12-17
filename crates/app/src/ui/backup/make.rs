//! Сделать копию (задача 119 — файлом из `backup.rs`): копия под паролем
//! и её файл, копия только этого ИП, проверка пароля копий, а снаружи —
//! напоминание о копии на главном экране, метка под заголовком и строка
//! профиля, слова о размере копии и файлах книги в ней.

use super::*;

/// Напоминание о копии — карточкой на главном экране, под днём, со
/// словами, зачем копия; на остальных экранах телефона о том же говорит
/// короткая метка ([`BackupChip`] с `nudge`), а на компьютере метка всегда
/// видна в меню: напоминать обязано каждое открытие, на каком бы экране оно
/// ни было (Правило 2). Ссылка ведёт на экран копии.
#[component]
pub fn BackupReminder(lang: ReadSignal<Lang>, backups: Backups) -> impl IntoView {
    move || {
        backups.due().then(|| {
            let key = if backups.last.get().is_some() {
                Key::BackupDueOld
            } else {
                Key::BackupDueNone
            };
            view! {
                <div class="notice due" role="status">
                    {icon(Icon::Shield)}
                    <p class="reminder">{tr(lang, key)}</p>
                    <a class="button" href=Screen::Backup.href()><span class="label">{tr(lang, Key::BackupGoTo)}</span></a>
                </div>
            }
        })
    }
}

/// Когда была последняя копия — словами: «сегодня», «3 дня назад», «копии
/// ещё нет». Часы без даты — `None`.
pub(super) fn ago(lang: Lang, last: Option<Date>, today: Option<Date>) -> Option<String> {
    let Some(last) = last else {
        return Some(t(lang, Key::BackupChipNone).to_owned());
    };
    let days = today?.days_since(last).max(0);
    Some(if days == 0 {
        t(lang, Key::BackupChipToday).to_owned()
    } else {
        let n = days.unsigned_abs().into();
        let count = fill(
            i18n::plural(lang, n, Key::DaysOne, Key::DaysFew, Key::DaysMany),
            &[&i18n::integer(lang, i64::from(days))],
        );
        fill(t(lang, Key::BackupChipAgo), &[&count])
    })
}

/// Метка копии: когда была последняя — словами,
/// а пора ли сделать новую, говорит и заливка, и слова. В меню на
/// компьютере она видна всегда; `nudge` — она же под заголовком экрана на
/// телефоне, и только когда пора; `home` — на главном телефона, рядом
/// с меткой срока лицензии, и только когда не пора: тогда о копии говорит
/// карточка [`BackupReminder`], и метка её не повторяет (задача 132). Ссылка
/// ведёт на экран копии.
#[component]
pub fn BackupChip(
    lang: ReadSignal<Lang>,
    backups: Backups,
    #[prop(optional)] nudge: bool,
    #[prop(optional)] home: bool,
) -> impl IntoView {
    move || {
        let due = backups.due();
        if (nudge && !due) || (home && due) {
            return None;
        }
        let text = ago(lang.get(), backups.last.get(), backups.today)?;
        Some(chip(
            Screen::Backup.href(),
            Icon::Shield,
            text,
            due,
            nudge || home,
        ))
    }
}

/// Счётчик копии в боковом меню («Kvartik Night», задача 168, стр. 4 и 12):
/// пора сделать копию — сколько дней её нет, коротко — «8 дн.», — а копии не
/// было вовсе — «нет»; не пора — счётчика нет. Пора — и словом, и заливкой
/// напоминания (Правило 4). Когда была последняя копия, всегда говорит метка
/// на главном ([`BackupChip`] с `home`), а под заголовками остальных экранов,
/// когда пора, — она же с `nudge`.
#[component]
pub fn BackupCount(lang: ReadSignal<Lang>, backups: Backups) -> impl IntoView {
    move || {
        if !backups.due() {
            return None;
        }
        let lang = lang.get();
        let words = match (backups.last.get(), backups.today) {
            (Some(last), Some(today)) => fill(
                t(lang, Key::NavDays),
                &[&i18n::integer(
                    lang,
                    i64::from(today.days_since(last).max(0)),
                )],
            ),
            _ => t(lang, Key::NavNone).to_owned(),
        };
        Some(view! { <span class="count due">{words}</span> })
    }
}

/// Метка — ссылка со значком и словами: у копии
/// и у срока лицензии (задача 92) одна разметка — и одна её копия в главном
/// wasm (Правило 1). `due` — пора: и заливкой, и словами; `nudge` — она же
/// на телефоне, на экране, а не в меню. Сменилось что-то — метку рисуют
/// заново, её слова короткие.
pub(in crate::ui) fn chip(
    href: String,
    glyph: Icon,
    words: String,
    due: bool,
    nudge: bool,
) -> impl IntoView {
    view! {
        <a class="chip" class:due=due class:nudge=nudge href=href>
            {icon(glyph)}
            <span>{words}</span>
        </a>
    }
}

/// Строка «Резервная копия» в группе «Программа» на экране профиля —
/// ссылка на экран копии с тем, когда была последняя; пора сделать новую —
/// и словами метки, и точкой цвета напоминания.
#[component]
pub fn BackupEntry(lang: ReadSignal<Lang>, backups: Backups) -> impl IntoView {
    view! {
        <a class="entry" href=Screen::Backup.href()>
            <span class="entry-main">
                <span class="entry-title">{tr(lang, Key::BackupTitle)}</span>
                <span class="entry-meta" class:due=move || backups.due()>
                    {move || ago(lang.get(), backups.last.get(), backups.today)}
                </span>
            </span>
            {icon(Icon::Forward)}
        </a>
    }
}

/// Мегабайты целыми — вверх: файл в 30 КБ — «1 МБ», а не ноль. Целыми,
/// а не с десятыми: запись дробного (`i18n::decimal`) легла бы общим куском
/// и в части копии и кода передачи — новый файл wasm в 16 КБ (замер
/// задачи 64), — а целое у них уже есть.
pub(super) fn megabytes(lang: Lang, bytes: u64) -> String {
    i18n::integer(
        lang,
        i64::try_from(bytes.div_ceil(1 << 20)).unwrap_or(i64::MAX),
    )
}

/// Слова о файлах книги в последней копии: сколько весят они и вся копия,
/// в скольких она файлах, если их больше одного (задача 117), а убранные из
/// записей — если они есть. До 0.0.181 здесь был ещё предел файла и с трёх
/// четвертей его — предупреждение: дальше копию было не сделать, а теперь
/// она делится на части.
pub(super) fn files_words(lang: Lang, size: u64, files: Files, parts: usize) -> String {
    let mut words = fill(
        t(lang, Key::BackupFiles),
        &[&megabytes(lang, files.bytes), &megabytes(lang, size)],
    );
    if parts > 1 {
        words.push(' ');
        words.push_str(&fill(
            t(lang, Key::BackupFilesParts),
            &[
                &i18n::integer(lang, parts as i64),
                &i18n::integer(lang, (MAX_FILE_BYTES >> 20) as i64),
            ],
        ));
    }
    if files.removed > 0 {
        words.push(' ');
        words.push_str(&fill(
            t(lang, Key::BackupFilesRemoved),
            &[&megabytes(lang, files.removed)],
        ));
    }
    words
}

/// Слова над файлами копии частями (задача 117): почему файлов несколько
/// и что с ними делать.
fn parts_words(lang: Lang, count: usize) -> String {
    fill(
        t(lang, Key::BackupParts),
        &[
            &i18n::integer(lang, (MAX_FILE_BYTES >> 20) as i64),
            &i18n::integer(lang, count as i64),
        ],
    )
}

/// Копия открытого ИП для клиента (задача 38, решение человека 2026-11-05):
/// только его база — без других ИП и без списка, — под новым паролем: его
/// вводят дважды и не запоминают. Ни пароль копий устройства, ни день
/// последней копии она не трогает: копией программы она не считается, —
/// а копией этого ИП — да: сводка конторы считает дни без копии и от неё
/// (решение человека 2026-12-16, задача 172), когда отданы все её файлы.
/// Имя файла — по ՀՎՀՀ (`backup::client_file_name`).
#[component]
pub(super) fn ClientCopy(lang: ReadSignal<Lang>, backups: Backups, forms: Forms) -> impl IntoView {
    let password = RwSignal::new(String::new());
    let repeat = RwSignal::new(String::new());
    let shown = RwSignal::new(false);
    let making = RwSignal::new_local(Making::Idle);
    // Какие её файлы уже отданы: копия ИП — когда отданы все.
    let handed = RwSignal::new(Vec::<bool>::new());
    let hand = move |index: usize| {
        handed.update(|parts| {
            if let Some(part) = parts.get_mut(index) {
                *part = true;
            }
        });
        if let Making::Ready(ready) = making.get_untracked()
            && handed.with_untracked(|parts| parts.iter().all(|&done| done))
        {
            Device::new().note_copied(&ready.bases, clock::now());
        }
    };
    let busy = move || matches!(making.get(), Making::Busy);
    forms.hold_while(move || {
        password.with(|text| !text.is_empty())
            || repeat.with(|text| !text.is_empty())
            || matches!(making.get(), Making::Busy)
    });
    let submit = move |event: SubmitEvent| {
        conceal(&event, shown);
        event.prevent_default();
        if busy() {
            return;
        }
        let job = Job::Client {
            typed: password.get_untracked(),
            repeat: repeat.get_untracked(),
        };
        making.set(Making::Busy);
        leptos::task::spawn_local(async move {
            let outcome = match making_task(backups, job).await {
                Ok(task) => task.await.and_then(|made| match made {
                    Made::File(ready) => Ok(ready),
                    _ => Err(Problem::Say(Key::BackupFailed)),
                }),
                Err(_) => Err(Problem::Say(Key::PartFailed)),
            };
            if let Ok(ready) = &outcome {
                password.set(String::new());
                repeat.set(String::new());
                handed.set(vec![false; ready.downloads.len()]);
            }
            making.set(match outcome {
                Ok(ready) => Making::Ready(Rc::new(ready)),
                Err(problem) => Making::Failed(problem),
            });
        });
    };
    view! {
        <h2>{tr(lang, Key::BackupClientTitle)}</h2>
        <p class="hint">{tr(lang, Key::BackupClientAbout)}</p>
        // Без поля логина (задача 124): пароль копии для клиента — разовый,
        // и менеджер паролей не должен записать его поверх пароля копий.
        <form class="backup" on:submit=submit>
            <PasswordInput lang label=Key::BackupFilePassword value=password shown fresh=true />
            <PasswordInput lang label=Key::BackupRepeatPassword value=repeat shown fresh=true />
            <PasswordShow lang shown />
            <p class="hint">{counted(lang, Key::BackupClientPasswordHint, MIN_PASSWORD_CHARS as i64)}</p>
            <button type="submit" class="secondary" disabled=busy>
                {icon(Icon::Download)}
                <span class="label">{tr(lang, Key::BackupClientMake)}</span>
            </button>
        </form>
        {move || match making.get() {
            Making::Idle => None,
            Making::Busy => Some(view! { <p role="status">{tr(lang, Key::BackupMaking)}</p> }.into_any()),
            Making::Failed(problem) => Some(view! {
                <p role="alert">{move || problem.text(lang.get())}</p>
            }.into_any()),
            Making::Ready(ready) => {
                let count = ready.downloads.len();
                let links = ready
                    .downloads
                    .iter()
                    .enumerate()
                    .map(|(index, download)| {
                        let name = download.name();
                        view! {
                            <div class="actions backup-file">
                                <a
                                    class="button"
                                    href=download.url().to_owned()
                                    download=download.name()
                                    on:click=move |_: MouseEvent| hand(index)
                                >
                                    <span class="label">{move || fill(t(lang.get(), Key::BackupSaveFile), &[&name])}</span>
                                </a>
                            </div>
                        }
                    })
                    .collect_view();
                Some(view! {
                    <p role="status">{counted(lang, Key::BackupReady, ready.records as i64)}</p>
                    {(count > 1).then(|| view! { <p class="hint">{move || parts_words(lang.get(), count)}</p> })}
                    {(ready.unreadable > 0).then(|| view! {
                        <p role="alert">{counted(lang, Key::BackupUnreadable, ready.unreadable as i64)}</p>
                    })}
                    {links}
                }.into_any())
            }
        }}
    }
}

/// Сделать копию: пароль, сборка и шифр, потом ссылка на файл. Введённый
/// пароль, копию в работе и готовый файл, пока открыт экран копии, новая
/// версия ждёт ([`Forms`]): ссылка на файл живёт, пока жива страница, а нажатие
/// на неё копию ещё не заканчивает — Safari на iPhone сначала спрашивает
/// о загрузке, и перезагрузка в этот миг оставила бы дату копии без файла.
#[component]
pub(super) fn MakeBackup(
    lang: ReadSignal<Lang>,
    backups: Backups,
    forms: Forms,
    router: Router,
    /// Спрятать: выбран файл копии или база пуста ([`BackupSection`]).
    quiet: Signal<bool>,
) -> impl IntoView {
    let password = RwSignal::new(String::new());
    let repeat = RwSignal::new(String::new());
    // «Забыли пароль?» — новый пароль поверх заданного.
    let resetting = RwSignal::new(false);
    let making = RwSignal::new_local(Making::Idle);
    // Как файл отдан: что сказать о нём.
    let saved = RwSignal::new(None::<Key>);
    // Какие файлы копии частями уже отданы (задача 117): копия — когда отданы
    // все, и только тогда сдвигается день последней.
    let handed_parts = RwSignal::new(Vec::<bool>::new());
    let share_failed = RwSignal::new(false);
    let shown = RwSignal::new(false);
    let new_password = move || !backups.key_set.get() || resetting.get();
    let busy = move || matches!(making.get(), Making::Busy);
    let ready = move || matches!(making.get(), Making::Ready(_));
    // Копия в одно нажатие (задача 124, часть C): ключ пароля копий —
    // в базе устройства; `Some(true)` — есть и запомнен под нынешним паролем.
    // Перечитывается, когда показан экран копии и когда копия собрана.
    let remembered_key = RwSignal::new(None::<bool>);
    let reload_key = move || {
        leptos::task::spawn_local(async move {
            let usable = copy_key_usable().await;
            remembered_key.try_set(Some(usable));
        });
    };
    Effect::new(move |_| {
        if router.shows(Screen::Backup) {
            reload_key();
        }
    });
    // Пароль — раз в 30 дней, той же меркой, что у автокопии
    // (`format::autobackup::check_due`, одна проверка на устройство): иначе
    // одна кнопка, а пароль, который давно не вводили, забылся бы.
    let check_due = move || {
        clock::today().is_none_or(|today| {
            autobackup::check_due(
                Device::new().password_entered().and_then(clock::local_date),
                today,
            )
        })
    };
    let one_tap = move || {
        remembered_key.get() == Some(true)
            && backups.key_set.get()
            && !resetting.get()
            && !check_due()
    };
    forms.hold_while(move || {
        let typed = password.with(|text| !text.is_empty()) || repeat.with(|text| !text.is_empty());
        typed
            || making.with(|state| match state {
                Making::Busy => true,
                Making::Ready(_) => router.shows(Screen::Backup),
                Making::Idle | Making::Failed(_) => false,
            })
    });
    // Готовая копия, отданная целиком, уходит с экрана вместе с человеком
    // (задача 124): форма пароля прячется, пока копия на экране, и иначе
    // вернувшийся через день увидел бы вчерашние ссылки без формы. Отдана
    // не вся — ссылки ждут его.
    Effect::new(move |_| {
        if !router.shows(Screen::Backup)
            && untrack(ready)
            && handed_parts
                .with_untracked(|parts| !parts.is_empty() && parts.iter().all(|&done| done))
        {
            making.set(Making::Idle);
            saved.set(None);
            handed_parts.set(Vec::new());
        }
    });

    // Собрать копию — паролем из формы или ключом, который передал код
    // передачи (задача 124, п. 18).
    let start = move |job: Job| {
        // Копия в одно нажатие пароль не вводила: просьба ввести его не
        // сдвигается.
        let typed = !matches!(job, Job::Remembered);
        making.set(Making::Busy);
        saved.set(None);
        share_failed.set(false);
        handed_parts.set(Vec::new());
        leptos::task::spawn_local(async move {
            let outcome = match making_task(backups, job).await {
                Ok(task) => task.await.and_then(|made| match made {
                    Made::File(ready) => Ok(ready),
                    _ => Err(Problem::Say(Key::BackupFailed)),
                }),
                Err(_) => Err(Problem::Say(Key::PartFailed)),
            };
            if let Ok(ready) = &outcome {
                password.set(String::new());
                repeat.set(String::new());
                resetting.set(false);
                if typed {
                    backups.password_entered();
                }
                handed_parts.set(vec![false; ready.downloads.len()]);
            }
            // Ключ копии в одно нажатие запомнен, забыт или пропал — снова
            // прочитать, что помнит устройство.
            reload_key();
            making.set(match outcome {
                Ok(ready) => Making::Ready(Rc::new(ready)),
                Err(problem) => Making::Failed(problem),
            });
        });
    };
    let submit = move |event: SubmitEvent| {
        conceal(&event, shown);
        event.prevent_default();
        if busy() {
            return;
        }
        let fresh = new_password();
        let (typed, again) = (password.get_untracked(), repeat.get_untracked());
        start(Job::Manual {
            typed,
            repeat: fresh.then_some(again),
        });
    };
    // Файлов больше, чем вмещает серия кодов (задача 124, п. 18): экран
    // открылся с ключом, который код передачи только что получил из пароля
    // копий, — копия собирается сразу, без второго ввода.
    Effect::new(move |_| {
        if router.shows(Screen::Backup)
            && !untrack(busy)
            && let Some(key) = backups.take_handoff()
        {
            start(Job::Prepared(key));
        }
    });

    // Файл отдан браузеру или меню «Поделиться»: это и есть копия, а у копии
    // частями — когда отданы все её файлы (задача 117). Сохранили ли они
    // файл, они не говорят.
    let handed = move |index: usize, said: Key| {
        handed_parts.update(|parts| {
            if let Some(part) = parts.get_mut(index) {
                *part = true;
            }
        });
        if !handed_parts.with_untracked(|parts| parts.iter().all(|&done| done)) {
            return;
        }
        let now = clock::now();
        let device = Device::new();
        device.set_last_backup(now);
        // Сколько весит отданная копия (задача 64): экран говорит это под
        // меткой последней копии и перечитывает по её сигналу.
        if let Making::Ready(ready) = making.get_untracked() {
            device.set_last_size(ready.size, ready.files, ready.downloads.len());
            // И каждый ИП в ней — с копией сегодня (задача 172).
            device.note_copied(&ready.bases, now);
        }
        backups.last.set(clock::local_date(now));
        // Частей несколько — и слова о частях, а не об одном файле.
        let parts = handed_parts.with_untracked(Vec::len) > 1;
        saved.set(Some(if parts { Key::BackupPartsSaved } else { said }));
    };

    view! {
        // Готовая копия — на экране вместо формы (задача 124): у неё одна
        // главная кнопка — сохранить файл, — а менеджер паролей предлагает
        // сохранить пароль, только когда форма пропала (`ui/password.rs`).
        // Копия в одно нажатие (задача 124, часть C): пароль копий это
        // устройство помнит ключом и спрашивает раз в 30 дней — одна кнопка.
        // В разметке — только в этом режиме: вторая спрятанная «Сделать
        // копию» рядом с формой пароля путала бы и чтеца экрана.
        {move || (one_tap() && !quiet.get() && !ready()).then(|| view! {
            <form
                class="backup"
                on:submit=move |event: SubmitEvent| {
                    event.prevent_default();
                    if !busy() {
                        start(Job::Remembered);
                    }
                }
            >
                <p class="hint">{tr(lang, Key::BackupOneTap)}</p>
                <button type="submit" class="wide" disabled=busy>
                    {icon(Icon::Download)}
                    <span class="label">{tr(lang, Key::BackupMake)}</span>
                </button>
                <button type="button" class="link" disabled=busy on:click=move |_| resetting.set(true)>
                    <span class="label">{tr(lang, Key::BackupForgot)}</span>
                </button>
            </form>
        })}
        <form class="backup" hidden=move || quiet.get() || ready() || one_tap() on:submit=submit>
            <PasswordLogin />
            {move || if new_password() {
                view! {
                    <PasswordInput lang label=Key::BackupNewPassword value=password shown fresh=true />
                    <PasswordInput lang label=Key::BackupRepeatPassword value=repeat shown fresh=true />
                    <PasswordShow lang shown />
                    <p class="hint">
                        {counted(lang, Key::BackupPasswordHint, MIN_PASSWORD_CHARS as i64)}
                    </p>
                    {move || resetting.get().then(|| view! {
                        <p class="hint">{tr(lang, Key::BackupForgotNote)}</p>
                    })}
                }
                .into_any()
            } else {
                view! {
                    <PasswordInput lang label=Key::BackupPassword value=password shown />
                    <PasswordShow lang shown />
                }
                .into_any()
            }}
            <button type="submit" class="wide" disabled=busy>
                {icon(Icon::Download)}
                <span class="label">{tr(lang, Key::BackupMake)}</span>
            </button>
            {move || (!new_password()).then(|| view! {
                <button
                    type="button"
                    class="link"
                    disabled=busy
                    on:click=move |_| resetting.set(true)
                >
                    <span class="label">{tr(lang, Key::BackupForgot)}</span>
                </button>
            })}
        </form>
        {move || match making.get() {
            _ if quiet.get() => None,
            Making::Idle => None,
            Making::Busy => Some(view! {
                <p role="status">{tr(lang, Key::BackupMaking)}</p>
            }.into_any()),
            Making::Failed(problem) => Some(view! {
                <p role="alert">{move || problem.text(lang.get())}</p>
            }.into_any()),
            Making::Ready(ready) => {
                let (records, unreadable) = (ready.records as i64, ready.unreadable as i64);
                let count = ready.downloads.len();
                // По строке на файл: у копии частями (задача 117) — на каждую
                // часть, с номером в имени файла.
                let files = ready
                    .downloads
                    .iter()
                    .enumerate()
                    .map(|(index, download)| {
                        let name = download.name();
                        // На iPhone и iPad — ещё и меню «Поделиться» (задача 13):
                        // `platform::share::can_share_any`. Меню открывается в самом
                        // нажатии, до первого `await` (Правило 6).
                        let file = download.file().clone();
                        let shares = share::can_share_any(&file);
                        let send = move |_: MouseEvent| {
                            share_failed.set(false);
                            let sent = share::share(&file);
                            leptos::task::spawn_local(async move {
                                match sent.await {
                                    Ok(()) => handed(index, Key::BackupShared),
                                    Err(error) => share_failed.set(error == ShareError::Failed),
                                }
                            });
                        };
                        // Где меню есть, оно — главная кнопка, а файл — второй
                        // (задача 124): скачанное на телефоне теряется в
                        // загрузках, а «Сохранить в Файлы» человек выбирает сам.
                        view! {
                            <div class="actions backup-file">
                                {shares.then(|| view! {
                                    <button type="button" on:click=send>
                                        {icon(Icon::Share)}
                                        <span class="label">{tr(lang, Key::BackupShare)}</span>
                                    </button>
                                })}
                                <a
                                    class=if shares { "button secondary" } else { "button" }
                                    href=download.url().to_owned()
                                    download=download.name()
                                    on:click=move |_: MouseEvent| handed(index, Key::BackupSaved)
                                >
                                    <span class="label">{move || fill(t(lang.get(), Key::BackupSaveFile), &[&name])}</span>
                                </a>
                            </div>
                        }
                    })
                    .collect_view();
                Some(view! {
                    <p role="status">{counted(lang, Key::BackupReady, records)}</p>
                    {(count > 1).then(|| view! { <p class="hint">{move || parts_words(lang.get(), count)}</p> })}
                    {(unreadable > 0).then(|| view! {
                        <p role="alert">{counted(lang, Key::BackupUnreadable, unreadable)}</p>
                    })}
                    {files}
                    // Сколько частей отдано, пока отданы не все.
                    {move || {
                        let (done, of) = handed_parts.with(|parts| (parts.iter().filter(|&&done| done).count(), parts.len()));
                        (done > 0 && done < of).then(|| view! {
                            <p role="status">{move || {
                                let lang = lang.get();
                                fill(t(lang, Key::BackupPartsHanded), &[&i18n::integer(lang, done as i64), &i18n::integer(lang, of as i64)])
                            }}</p>
                        })
                    }}
                    {move || saved.get().map(|said| view! {
                        <p role="status">{tr(lang, said)}</p>
                    })}
                    {move || share_failed.get().then(|| view! {
                        <p role="alert">{tr(lang, Key::ShareFailed)}</p>
                    })}
                    // Форма спрятана, пока копия на экране: собрать её снова —
                    // словами, ссылкой.
                    <button
                        type="button"
                        class="link"
                        on:click=move |_| {
                            making.set(Making::Idle);
                            saved.set(None);
                            share_failed.set(false);
                            handed_parts.set(Vec::new());
                        }
                    >
                        <span class="label">{tr(lang, Key::BackupMakeAgain)}</span>
                    </button>
                }.into_any())
            }
        }}
    }
}

/// Собрать и зашифровать копию. `repeat` — повтор нового пароля; `None` —
/// пароль на устройстве уже задан, и введённый сверяется с ним.
pub(super) async fn make(
    backups: Backups,
    typed: &str,
    repeat: Option<&str>,
) -> Result<Ready, Problem> {
    let (key, device_key, fresh) = key_for(backups, typed, repeat).await?;
    let ready = sealed_copy(backups, &key, &device_key).await?;
    // Новый пароль запоминается, когда копия под ним уже собрана.
    // Включённая автокопия на него сама не переходит: её следующая попытка
    // скажет, что пароль сменился, и попросит его ввести (`write_file`), —
    // иначе «Забыли пароль?» у открытой программы молча отдавало бы все
    // следующие автокопии под чужим паролем (ревью задачи 29).
    if fresh {
        Device::new().set_backup_key(&device_key);
        backups.key_set.set(true);
    }
    // Дальше — в одно нажатие (задача 124, часть C): ключ этого пароля —
    // в базе устройства. Не запомнился — дальше снова форма, а копия готова.
    remember_copy(typed, &device_key).await;
    Ok(ready)
}

/// Запомнить ключ ручной копии (задача 124, часть C; решение человека
/// 2026-11-25): неизвлекаемым `CryptoKey` в базе устройства, со своей солью —
/// как ключ автокопии (`store::autobackup`): байты такого ключа Chromium
/// держит на диске открыто, и своя соль не даёт им открыть копии, сделанные
/// паролем. Записанный читается обратно: браузер, не сохранивший ключ
/// (WebKit отдавал `null` вместо неизвлекаемого ключа некоторых видов, bug
/// 312279), оставляет форму с паролем, как раньше. `true` — запомнен.
async fn remember_copy(typed: &str, device: &DeviceKey) -> bool {
    let Ok(salt) = crypto::random(SALT_BYTES) else {
        return false;
    };
    let Ok(key) = crypto::derive(&crypto::normalize(typed), &salt, KDF_ITERATIONS).await else {
        return false;
    };
    let Some(lock) = DeviceKey::new(KDF_ITERATIONS, salt, key.check().to_vec()) else {
        return false;
    };
    let copy = CopyKey {
        key: key.aes().clone(),
        lock,
        device: device.clone(),
    };
    remembered::save_copy(&copy).await.is_ok()
        && matches!(remembered::load_copy().await, Ok(Some(_)))
}

/// Годится ли ключ ручной копии, который помнит устройство: он есть и запомнен
/// под нынешним паролем копий. Пароль сменили — ключ забыт (задача 124,
/// часть C).
pub(super) async fn copy_key_usable() -> bool {
    let current = Device::new().backup_key();
    match remembered::load_copy().await {
        Ok(Some(copy)) if current.as_ref() == Some(&copy.device) => true,
        Ok(Some(_)) => {
            let _ = remembered::forget_copy().await;
            false
        }
        _ => false,
    }
}

/// Ручная копия в одно нажатие (задача 124, часть C): ключом, который помнит
/// устройство, и его солью — пароль не спрашивается. Ключа нет или он не
/// нынешнего пароля — слова и снова форма.
pub(super) async fn make_remembered(backups: Backups) -> Result<Ready, Problem> {
    let current = Device::new().backup_key();
    let copy = match remembered::load_copy().await {
        Ok(Some(copy)) if current.as_ref() == Some(&copy.device) => copy,
        _ => {
            let _ = remembered::forget_copy().await;
            return Err(Problem::Say(Key::BackupOneTapLost));
        }
    };
    let key = crypto::Key::stored(copy.key, copy.lock.check().to_vec());
    sealed_copy(backups, &key, &copy.lock).await
}

/// Ручная копия ключом, который только что дал пароль копий для кода
/// передачи (задача 124, п. 18, [`Backups::hand_off`]). Пароль устройства —
/// тот же: ключ сверяется с ним, как введённый.
pub(super) async fn make_prepared(backups: Backups, key: &crypto::Key) -> Result<Ready, Problem> {
    let device_key = Device::new()
        .backup_key()
        .ok_or(Problem::Say(Key::BackupPasswordLost))?;
    if !device_key.accepts(key.check()) {
        return Err(Problem::Say(Key::PasswordWrong));
    }
    sealed_copy(backups, key, &device_key).await
}

/// Собрать и зашифровать копию программы ключом пароля копий устройства.
async fn sealed_copy(
    backups: Backups,
    key: &crypto::Key,
    device_key: &DeviceKey,
) -> Result<Ready, Problem> {
    let store = backups.base.get().ok_or(Problem::Say(Key::BackupFailed))?;
    let now = clock::now();
    let today = clock::local_date(now).ok_or(Problem::Say(Key::BackupFailed))?;
    let header = Header::new(env!("CARGO_PKG_VERSION"), now);
    let sealing = Sealing {
        header: &header,
        key,
        salt: device_key.salt(),
        iterations: device_key.iterations(),
        limit: part_limit(),
    };
    let name = backup::file_name(today);
    let mut downloads = Downloads::new(&name);
    let made = make_file(backups, &store, &sealing, &mut downloads).await?;
    Ok(Ready {
        downloads: downloads.into_files(),
        records: made.records,
        unreadable: made.unreadable,
        size: made.size,
        files: made.files,
        bases: made.bases,
    })
}

/// Копия открытого ИП для клиента (задача 38): своя соль и свой ключ из
/// нового пароля — пароль копий устройства тут ни при чём и не меняется.
pub(super) async fn make_client(
    backups: Backups,
    typed: &str,
    repeat: &str,
) -> Result<Ready, Problem> {
    let password = crypto::normalize(typed);
    if let Some(problem) = backup::new_password_problem(&password, &crypto::normalize(repeat)) {
        return Err(problem.into());
    }
    let salt = crypto::random(SALT_BYTES)?;
    let key = crypto::derive(&password, &salt, KDF_ITERATIONS).await?;
    let store = backups.base.get().ok_or(Problem::Say(Key::BackupFailed))?;
    let now = clock::now();
    let today = clock::local_date(now).ok_or(Problem::Say(Key::BackupFailed))?;
    let header = Header::new(env!("CARGO_PKG_VERSION"), now);
    let sealing = Sealing {
        header: &header,
        key: &key,
        salt: &salt,
        iterations: KDF_ITERATIONS,
        limit: part_limit(),
    };
    // ՀՎՀՀ — из профиля этой базы; не читается — имя без него. До копии:
    // файлы уходят в ссылки с именем, как только готовы (задача 122).
    let tin = match store.read() {
        Ok(tx) => tx
            .all::<Profile>()
            .await
            .ok()
            .and_then(Profile::current)
            .and_then(|profile| profile.data().tin.clone()),
        Err(_) => None,
    };
    let name = backup::client_file_name(tin.as_ref(), today);
    let mut downloads = Downloads::new(&name);
    let made = stored::make(&store, KINDS, &sealing, &mut downloads).await?;
    Ok(Ready {
        downloads: downloads.into_files(),
        records: made.records,
        unreadable: made.unreadable,
        size: made.size,
        files: made.files,
        bases: made.bases,
    })
}

/// Копия программы — ручная и автокопия: у кого список ИП (задача 38) —
/// всех ИП ([`stored::make_all`]), у кого его нет — базы открытого ИП, как
/// всегда. Файлы — приёмнику `sink`, по одному.
pub(super) async fn make_file(
    backups: Backups,
    store: &Store,
    sealing: &Sealing<'_>,
    sink: &mut dyn stored::Sink,
) -> Result<stored::Made, Failure> {
    if let Some(office) = backups.office()
        && let Some((office, open_name)) = office.full().await?
    {
        return stored::make_all(store, &open_name, &office, sealing, sink).await;
    }
    stored::make(store, KINDS, sealing, sink).await
}

/// Проверить пароль копий: тот ли, что на устройстве.
pub(super) async fn check_password(typed: &str) -> Result<Made, Problem> {
    let current = Device::new()
        .backup_key()
        .ok_or(Problem::Say(Key::BackupPasswordLost))?;
    let key = crypto::derive(
        &crypto::normalize(typed),
        current.salt(),
        current.iterations(),
    )
    .await?;
    if current.accepts(key.check()) {
        Ok(Made::Checked)
    } else {
        Err(Problem::Say(Key::PasswordWrong))
    }
}
