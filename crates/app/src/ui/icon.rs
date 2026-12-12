//! Значки окна — линии толщиной и скруглением как в дизайне «Kvartik
//! Design». Нарисованы здесь простой геометрией на сетке 24×24, а не взяты
//! из набора значков: чужие пути — чужой код со своей лицензией (задача
//! 51), а дому, листу и человеку она не нужна. Цвет — `currentColor`:
//! значок берёт цвет текста рядом (Правило 4).

use leptos::prelude::*;

/// Какой значок.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    /// Главная — дом.
    Home,
    /// Счета и акты — лист с загнутым углом и строками.
    Document,
    /// Книга доходов и расходов — раскрытая книга.
    Book,
    /// Вложение — скрепка.
    Clip,
    /// Профиль — один человек.
    Person,
    /// Новое — плюс.
    Plus,
    /// Резервная копия — щит.
    Shield,
    /// Назад — угол влево.
    Back,
    /// Дальше — угол вправо.
    Forward,
    /// Поиск — лупа.
    Search,
    /// Сделано — галочка.
    Check,
    /// Сохранить файл — стрелка вниз на полку.
    Download,
    /// Отправить файл — стрелка вверх из лотка, как «Поделиться» у
    /// телефона.
    Share,
    /// Налог — знак процента, как в дизайне «Kvartik Design» (задача 19).
    Percent,
    /// Сроки — лист календаря (задача 21).
    Calendar,
    /// Скопировать — два листа один на другом (задача 24).
    Copy,
    /// Настройки — шестерёнка (задача 88): шесть зубцов, а не восемь, —
    /// при толщине линии 2,5 у восьми впадины заплывают.
    Gear,
    /// Лицензия — ключ (задача 92): кольцо, стержень и две бородки.
    Key,
    /// Меню на телефоне — три полосы ☰ (задача 168).
    Menu,
    /// Закрыть — косой крест.
    Close,
    /// Группа меню раскрывается — угол вниз; раскрытая поворачивает его
    /// стилем (`base.css`).
    Chevron,
    /// Данные — цилиндр базы.
    Data,
    /// Контора — дом с окнами.
    Office,
    /// Ждут оплаты — часы.
    Clock,
    /// Налог по кварталам — столбцы.
    Bars,
    /// Изменение к прошлому периоду — стрелка вверх вправо и вниз вправо:
    /// рост от падения отличает не только цвет (Правило 4).
    Up,
    Down,
}

/// Знак Kvartik «Kvartik Night» (задача 168, стр. 2 дизайна): четыре квадрата,
/// светится один — квартал из четырёх. Квадраты — CSS (`.logo` в `base.css`,
/// цвета `--logo-dim` и `--logo-lit`), без шрифта и картинки: тот же знак
/// рисует первый кадр до wasm (`index.html`), и в светлой теме он меняется
/// сам. Рядом всегда стоит слово «Kvartik», поэтому диктору знак не читается.
pub fn logo() -> impl IntoView {
    view! {
        <span class="logo" aria-hidden="true">
            <span></span>
            <span></span>
            <span></span>
            <span></span>
        </span>
    }
}

/// Значок для разметки. Он только украшает: что делает кнопка или ссылка,
/// говорит подпись рядом, поэтому диктору значок не читается
/// (`aria-hidden`).
pub fn icon(icon: Icon) -> impl IntoView {
    let shape = match icon {
        Icon::Home => view! {
            <path d="M4 10.5 12 4l8 6.5V20a1 1 0 0 1-1 1h-4v-6h-6v6H5a1 1 0 0 1-1-1z" />
        }
        .into_any(),
        Icon::Document => view! {
            <path d="M14 3H6a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8z" />
            <path d="M14 3v5h5M9 13h6M9 17h6" />
        }
        .into_any(),
        Icon::Book => view! {
            <path d="M12 6.5C10.3 5 7.8 4.5 4 4.5v13c3.8 0 6.3.5 8 2 1.7-1.5 4.2-2 8-2v-13c-3.8 0-6.3.5-8 2z" />
            <path d="M12 6.5v13" />
        }
        .into_any(),
        Icon::Clip => view! {
            <path d="m20 11.5-7.6 7.6a5 5 0 0 1-7-7l8.2-8.2a3.3 3.3 0 0 1 4.7 4.7l-8.2 8.2a1.7 1.7 0 0 1-2.4-2.4l7.5-7.5" />
        }
        .into_any(),
        Icon::Person => view! {
            <circle cx="12" cy="8" r="4" />
            <path d="M4 21c0-4.4 3.6-8 8-8s8 3.6 8 8" />
        }
        .into_any(),
        Icon::Plus => view! { <path d="M12 5v14M5 12h14" /> }.into_any(),
        Icon::Shield => view! { <path d="M12 3 5 6v6c0 4.5 3 7.8 7 9 4-1.2 7-4.5 7-9V6z" /> }.into_any(),
        Icon::Back => view! { <path d="m15 18-6-6 6-6" /> }.into_any(),
        Icon::Forward => view! { <path d="m9 18 6-6-6-6" /> }.into_any(),
        Icon::Search => view! {
            <circle cx="11" cy="11" r="7" />
            <path d="m20 20-4-4" />
        }
        .into_any(),
        Icon::Check => view! { <path d="M20 6 9 17l-5-5" /> }.into_any(),
        Icon::Download => view! { <path d="M12 4v11M7 10l5 5 5-5M5 20h14" /> }.into_any(),
        Icon::Share => view! { <path d="M12 15V4M7 9l5-5 5 5M5 13v7h14v-7" /> }.into_any(),
        Icon::Percent => view! {
            <path d="M19 5 5 19" />
            <circle cx="6.5" cy="6.5" r="2.5" />
            <circle cx="17.5" cy="17.5" r="2.5" />
        }
        .into_any(),
        Icon::Calendar => view! {
            <rect x="4" y="5" width="16" height="16" rx="2" />
            <path d="M8 3v4M16 3v4M4 10h16" />
        }
        .into_any(),
        Icon::Copy => view! {
            <rect x="9" y="9" width="11" height="11" rx="2" />
            <path d="M15 9V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v9a1 1 0 0 0 1 1h4" />
        }
        .into_any(),
        // Зубцы — до радиуса 10, впадины — дугами радиуса 7,2 вокруг
        // середины; в центре — ось.
        Icon::Gear => view! {
            <path d="M9.9 5.1L10.4 2.1A10 10 0 0 1 13.6 2.1L14.1 5.1A7.2 7.2 0 0 1 16.9 6.7L19.8 5.7A10 10 0 0 1 21.3 8.4L19 10.4A7.2 7.2 0 0 1 19 13.6L21.3 15.6A10 10 0 0 1 19.8 18.3L16.9 17.3A7.2 7.2 0 0 1 14.1 18.9L13.6 21.9A10 10 0 0 1 10.4 21.9L9.9 18.9A7.2 7.2 0 0 1 7.1 17.3L4.2 18.3A10 10 0 0 1 2.7 15.6L5 13.6A7.2 7.2 0 0 1 5 10.4L2.7 8.4A10 10 0 0 1 4.2 5.7L7.1 6.7A7.2 7.2 0 0 1 9.9 5.1z" />
            <circle cx="12" cy="12" r="3" />
        }
        .into_any(),
        // Кольцо — в левом нижнем углу, стержень — от него к правому
        // верхнему, бородки — поперёк стержня.
        Icon::Key => view! {
            <circle cx="7.5" cy="16.5" r="4.5" />
            <path d="M10.7 13.3 20.5 3.5M17 7l2.5 2.5M14 10l2 2" />
        }
        .into_any(),
        Icon::Menu => view! { <path d="M4 6h16M4 12h16M4 18h16" /> }.into_any(),
        Icon::Close => view! { <path d="M6 6l12 12M18 6 6 18" /> }.into_any(),
        Icon::Chevron => view! { <path d="m6 9 6 6 6-6" /> }.into_any(),
        Icon::Data => view! {
            <ellipse cx="12" cy="6" rx="7" ry="3" />
            <path d="M5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6M5 12c0 1.7 3.1 3 7 3s7-1.3 7-3" />
        }
        .into_any(),
        Icon::Office => view! {
            <rect x="5" y="3" width="14" height="18" rx="1" />
            <path d="M9 7h2M13 7h2M9 11h2M13 11h2M9 15h2M13 15h2M10 21v-3h4v3" />
        }
        .into_any(),
        Icon::Clock => view! {
            <circle cx="12" cy="12" r="8" />
            <path d="M12 8v4l3 2" />
        }
        .into_any(),
        Icon::Bars => view! { <path d="M5 20V11M12 20V5M19 20v-6" /> }.into_any(),
        Icon::Up => view! { <path d="M7 17 17 7M9 7h8v8" /> }.into_any(),
        Icon::Down => view! { <path d="M7 7l10 10M17 9v8H9" /> }.into_any(),
    };
    view! {
        <svg
            class="icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            {shape}
        </svg>
    }
}

/// Значки, которые рисуют только части wasm (задача 168, этап 3): статусы
/// списков, меню выбора. Своей функцией, а не вариантами [`Icon`]: `icon`
/// зовёт и главный wasm, и каждая ветка его `match` легла бы в него
/// (Правило 1), а эта функция — в части, которые её зовут.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    /// Треугольник с восклицательным знаком — просрочено, не отмечено.
    Alert,
    /// Карандаш — черновик.
    Pencil,
    /// Воронка — меню статуса.
    Filter,
    /// Стрелки вверх и вниз — меню порядка.
    Sort,
}

/// Значок части — тем же рисунком, что [`icon`]: украшает, диктору не
/// читается.
pub fn glyph(glyph: Glyph) -> impl IntoView {
    let shape = match glyph {
        Glyph::Alert => view! {
            <path d="M12 4 2.5 20h19z" />
            <path d="M12 10v4M12 17.5v.01" />
        }
        .into_any(),
        Glyph::Pencil => view! {
            <path d="M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16z" />
            <path d="m13.5 6.5 4 4" />
        }
        .into_any(),
        Glyph::Filter => view! { <path d="M4 5h16l-6 8v6l-4-2v-4z" /> }.into_any(),
        Glyph::Sort => view! { <path d="M8 4v16M4 8l4-4 4 4M16 20V4M12 16l4 4 4-4" /> }.into_any(),
    };
    view! {
        <svg
            class="icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            {shape}
        </svg>
    }
}
