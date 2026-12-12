//! Меню выбора («Kvartik Night», задача 168, этап 3; стр. 4, 13, 15 и 16
//! дизайна): кнопка со значком, словами выбранного и стрелкой, а под ней —
//! карточка с вариантами. Им выбирают статус, период и порядок списков
//! и файл выгрузки книги.
//!
//! Это раскрывающийся блок, а не `role="menu"`: варианты — обычные кнопки
//! с `aria-pressed` и ссылки, Tab ходит по ним по порядку, и стрелок
//! клавиатуры диктору ждать не нужно. Кнопка — `aria-expanded`
//! и `aria-controls`. Закрывают меню выбор варианта (элемент с `data-close`),
//! Esc — с фокусом обратно на кнопку, — нажатие мимо и уход фокуса из меню.
//! Слушатель нажатий мимо ставится, только пока меню открыто, и снимается
//! вместе с ним: в покое меню ничего не делает (Правило 1).
//!
//! Зовут его только части wasm (списки, книга, контора) — в главном wasm его
//! нет.

use std::sync::atomic::{AtomicU32, Ordering};

use kvartik_core::i18n::{Key, Lang, t};
use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::icon::{Icon, icon};

/// Номер меню в окне — для `id` его карточки.
static NEXT: AtomicU32 = AtomicU32::new(0);

/// Меню: `mark` — значок кнопки, `label` — её слова (выбранное), `name` —
/// что за меню, для диктора; `end` — карточка прижата к правому краю
/// кнопки (меню у правого края экрана). Варианты — `children`.
#[component]
pub fn Menu(
    lang: ReadSignal<Lang>,
    mark: AnyView,
    #[prop(into)] label: Signal<String>,
    name: Key,
    #[prop(optional)] end: bool,
    #[prop(optional)] primary: bool,
    /// Карточка шире вариантов — в ней форма (выгрузка книги).
    #[prop(optional)]
    wide: bool,
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let id = format!("menu-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let root = NodeRef::<leptos::html::Div>::new();
    let button = NodeRef::<leptos::html::Button>::new();
    let away = StoredValue::new_local(None::<WindowListenerHandle>);
    let close = move |back: bool| {
        if open.try_get_untracked() != Some(true) {
            return;
        }
        open.set(false);
        if let Some(handle) = away.try_update_value(Option::take).flatten() {
            handle.remove();
        }
        if back && let Some(button) = button.get_untracked() {
            let _ = button.focus();
        }
    };
    let toggle = move |_| {
        if open.get_untracked() {
            close(false);
            return;
        }
        open.set(true);
        // Нажатие мимо меню закрывает его. Слушатель — только пока открыто.
        let handle = window_event_listener(ev::pointerdown, move |event| {
            let inside = event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                .zip(root.get_untracked())
                .is_some_and(|(target, root)| root.contains(Some(&target)));
            if !inside {
                close(false);
            }
        });
        away.set_value(Some(handle));
    };
    on_cleanup(move || {
        if let Some(handle) = away.try_update_value(Option::take).flatten() {
            handle.remove();
        }
    });
    let panel = id.clone();
    view! {
        <div
            class="menu"
            class:end=end
            class:wide=wide
            node_ref=root
            on:keydown=move |event: ev::KeyboardEvent| {
                if event.key() == "Escape" && open.get_untracked() {
                    event.stop_propagation();
                    close(true);
                }
            }
            // Фокус ушёл из меню (Tab дальше) — закрыть.
            on:focusout=move |event: ev::FocusEvent| {
                let stays = event
                    .related_target()
                    .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                    .zip(root.get_untracked())
                    .is_some_and(|(target, root)| root.contains(Some(&target)));
                if !stays && event.related_target().is_some() {
                    close(false);
                }
            }
        >
            <button
                type="button"
                class="menu-button"
                class:secondary=!primary
                node_ref=button
                aria-expanded=move || if open.get() { "true" } else { "false" }
                aria-controls=id
                aria-label=move || format!("{}: {}", t(lang.get(), name), label.get())
                on:click=toggle
            >
                {mark}
                <span class="label">{move || label.get()}</span>
                {icon(Icon::Chevron)}
            </button>
            <div
                class="menu-panel"
                id=panel
                hidden=move || !open.get()
                // Выбор варианта закрывает меню: фокус — на кнопку меню.
                on:click=move |event: ev::MouseEvent| {
                    let chosen = event
                        .target()
                        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                        .and_then(|element| element.closest("[data-close]").ok().flatten());
                    if chosen.is_some() {
                        close(true);
                    }
                }
            >
                {children()}
            </div>
        </div>
    }
}

/// Вариант меню — кнопка с `aria-pressed` и галочкой у выбранного; нажатие
/// выбирает и закрывает меню.
#[component]
pub fn Pick(
    lang: ReadSignal<Lang>,
    label: Key,
    #[prop(into)] chosen: Signal<bool>,
    #[prop(into)] on_pick: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="pick"
            data-close=""
            aria-pressed=move || if chosen.get() { "true" } else { "false" }
            on:click=move |_| on_pick.run(())
        >
            <span class="label">{move || t(lang.get(), label)}</span>
            {icon(Icon::Check)}
        </button>
    }
}
