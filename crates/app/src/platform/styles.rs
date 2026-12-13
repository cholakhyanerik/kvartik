//! Стили частей окна (задача 171). В `<head>` страницы программы — только
//! правила `base.css`, которые могут сработать на элементах главного wasm:
//! их выбирает сборка (`crates/sw/src/styles.rs`), а ссылку на полный
//! `base.css` пишет сразу за ними с меткой [`LATER_STYLES`] вместо
//! `stylesheet`, и такой файл браузер не грузит. Здесь метка меняется на
//! `stylesheet` — браузер берёт файл из кэша service worker или из сети, —
//! а [`ready`] говорит, легли ли стили. Вид из части wasm встаёт только после
//! них (`ui/split.rs`): без них экран части был бы голым.
//!
//! Это не ждёт ни загрузки частей заранее (`split::preload`), ни service
//! worker: его бывает нет — во встроенных браузерах приложений, куда
//! приходят из соцсетей (задача 170), — и тогда первый вид из части сам
//! начинает загрузку, вместе со своей частью. Под service worker окно
//! начинает её заранее, после рабочего экрана, — из кэша, без сети.
//!
//! Вид от этого не меняется ни до, ни после: подмножество первого кадра —
//! те же правила в том же порядке, а полный файл ложится сразу за ним,
//! раньше копии своих цветов (`look.css`), — порядок одного `base.css`
//! (шапка `crates/sw/src/styles.rs`). Легли — подмножество снимается: его
//! правила есть в полном файле, и браузеру незачем сверять каждое дважды.
//! Не легли (нет сети, а кэша ещё нет) — метка возвращается, и следующий
//! вид из части пробует снова.
//!
//! Обещание браузера ждёт своя задача, а будущее [`ready`] держит только
//! номер попытки: `Suspend` Leptos берёт лишь будущее `Send`, а обещание JS
//! таким не бывает. Страницы без метки — тесты в браузере, где страница —
//! раннер: стили там вставляет сам тест, и ждать нечего.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use js_sys::Promise;
use kvartik_core::release::LATER_STYLES;
use web_sys::Element;

/// Где загрузка стилей частей.
enum Sheet {
    /// Не начата или не удалась: следующий вид из части начнёт её.
    Waiting,
    /// Идёт: ссылка и номер попытки.
    Loading(Element, u32),
    /// Легли — или ждать нечего: в странице нет ссылки с меткой.
    Ready,
}

/// Загрузка, номер последней попытки и кто её ждёт.
struct State {
    sheet: Sheet,
    turn: u32,
    waiting: Vec<Waker>,
}

thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { sheet: Sheet::Waiting, turn: 0, waiting: Vec::new() })
    };
}

/// Стили частей: начать загрузку — сразу, в самом вызове, чтобы файл шёл
/// вместе с частью, а не после неё, — и будущее: `true`, когда легли.
/// Легли раньше — будущее готово с первого опроса, и вид из части встаёт
/// в том же кадре.
pub fn ready() -> Ready {
    Ready(STATE.with(|state| begin(&mut state.borrow_mut())))
}

/// Будущее [`ready`]: номер попытки, которую ждут; `None` — ждать нечего.
pub struct Ready(Option<u32>);

impl Future for Ready {
    type Output = bool;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<bool> {
        let Some(turn) = self.0 else {
            return Poll::Ready(true);
        };
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            match state.sheet {
                Sheet::Ready => Poll::Ready(true),
                Sheet::Loading(_, current) if current == turn => {
                    state.waiting.push(context.waker().clone());
                    Poll::Pending
                }
                // Эта попытка не удалась: метка вернулась, а новую начнёт
                // следующий вид.
                _ => Poll::Ready(false),
            }
        })
    }
}

/// Начать загрузку, если её нет; какую попытку ждать.
fn begin(state: &mut State) -> Option<u32> {
    match state.sheet {
        Sheet::Ready => None,
        Sheet::Loading(_, turn) => Some(turn),
        Sheet::Waiting => {
            let Some(link) = later() else {
                state.sheet = Sheet::Ready;
                return None;
            };
            // Слушать — до смены метки: из кэша файл может лечь сразу.
            let promise = Promise::new(&mut |resolve, reject| {
                let _ = link.add_event_listener_with_callback("load", &resolve);
                let _ = link.add_event_listener_with_callback("error", &reject);
            });
            let _ = link.set_attribute("rel", "stylesheet");
            state.turn += 1;
            let turn = state.turn;
            state.sheet = Sheet::Loading(link, turn);
            leptos::task::spawn_local(async move {
                let loaded = promise.await.is_ok();
                let waiting = STATE.with(|state| settle(&mut state.borrow_mut(), turn, loaded));
                for waker in waiting {
                    waker.wake();
                }
            });
            Some(turn)
        }
    }
}

/// Попытка `turn` кончилась; кого будить.
fn settle(state: &mut State, turn: u32, loaded: bool) -> Vec<Waker> {
    let Sheet::Loading(link, current) = &state.sheet else {
        return Vec::new();
    };
    if *current != turn {
        return Vec::new();
    }
    if loaded {
        // Подмножество первого кадра сборка пишет прямо перед ссылкой.
        if let Some(first) = link.previous_element_sibling()
            && first.get_attribute("rel").as_deref() == Some("stylesheet")
        {
            first.remove();
        }
        state.sheet = Sheet::Ready;
    } else {
        let _ = link.set_attribute("rel", LATER_STYLES);
        state.sheet = Sheet::Waiting;
    }
    std::mem::take(&mut state.waiting)
}

/// Ссылка на полный `base.css` с меткой сборки.
fn later() -> Option<Element> {
    web_sys::window()?
        .document()?
        .query_selector(&format!("link[rel={LATER_STYLES}]"))
        .ok()?
}
