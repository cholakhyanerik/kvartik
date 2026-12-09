//! Выбор правовой формы нового профиля (задача 148, этап 5а).
//!
//! ՍՊԸ людям не видно до последнего этапа задачи 148 — запуска (решение
//! человека 2026-12-07): выбор открыт только браузерным тестам окна
//! ([`LLC_OPEN`]), а в сборке для людей его нет, и новый профиль — ԱՁ, как
//! раньше. Только этот файл окна называет ՍՊԸ вариантом формы: остальной код
//! спрашивает `LegalForm::is_company`, а не вариант, — и это держит тест
//! `crates/app/tests/llc_hidden.rs`. Этап 6 откроет выбор всем и уберёт тест.
//!
//! Форму выбирают только у нового профиля: сменить её потом нельзя — смена
//! и слияние по полям смешали бы имя одной формы с данными другой (запись
//! задачи 148, «Риски»), а прежние версии программы такой профиль назвали бы
//! порчей. Поэтому сохранение берёт форму прежнего профиля из транзакции
//! (`ProfileData::keep_unshown`).

use kvartik_core::i18n::{Key, Lang};
use kvartik_core::model::profile::LegalForm;
use leptos::prelude::*;

use super::profile::Choice;
use super::tr;

/// Виден ли выбор формы: до запуска ՍՊԸ — только в браузерных тестах окна.
/// В выпускной сборке это `false`, и выбора нет вовсе.
pub(super) const LLC_OPEN: bool = cfg!(test);

/// Выбор формы у нового профиля — ԱՁ или ՍՊԸ. `chosen` всегда `Some`: `Option`
/// — ради общего выбора-переключателя (`Choice`).
#[component]
pub(super) fn LegalFormChoice(
    lang: ReadSignal<Lang>,
    chosen: RwSignal<Option<LegalForm>>,
) -> impl IntoView {
    LLC_OPEN.then(|| {
        view! {
            <fieldset class="group">
                <legend>{tr(lang, Key::LegalFormLegend)}</legend>
                <Choice lang name="legal-form" label=Key::LegalFormIe value=LegalForm::Ie chosen />
                <Choice lang name="legal-form" label=Key::LegalFormLlc value=LegalForm::Llc chosen />
                <p class="hint">{tr(lang, Key::LegalFormHint)}</p>
            </fieldset>
        }
    })
}
