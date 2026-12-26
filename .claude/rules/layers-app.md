---
paths:
  - "crates/app/src/**"
  - "crates/app/style/**"
  - "crates/app/public/fonts/**"
  - "crates/ai/**"
trigger: model_decision
description: "What each layer of the window may and may not do: store, platform, ui, styles, the AI assistant frame. Read before adding a module or moving logic in crates/app or crates/ai."
---

# Слои окна: что можно и что нельзя

> Details of the architecture: the layer table, the window and the assistant frame. The Russian text is moved here word for word from the earlier CLAUDE.md: «этот файл» and
> «сюда» in it mean the rules as a whole. New text is written in English.

| Слой | Где | Что можно | Что нельзя |
|---|---|---|---|
| Хранилище | `crates/app/src/store/` | IndexedDB — база на каждого ИП и база конторы со списком ИП (`store/office.rs`, с 0.0.87), просьба о постоянном хранении, запись и чтение файла копии и кода передачи (`store/sync.rs`, с 0.0.166); состояние устройства в `localStorage` (`store/device.rs`), а папка и ключ автокопии — в базе устройства (`store/autobackup.rs`) | решать бизнес-правила; знать про компоненты |
| Платформа | `crates/app/src/platform/` | часы устройства, шифр WebCrypto, сохранение и чтение файла, уменьшение фото, пауза в долгой работе, файлы своего сайта (шрифты документа, тексты лицензий, курсы ЦБ) и вопрос к нему о пробном периоде (`platform::site::post`, с 0.0.152); service worker и обновление, установка, Web Share, буфер обмена, камера для QR-кода (`platform/camera.rs`, с 0.0.166), папка для автокопий, файл календаря `.ics`; переход между экранами (View Transitions) и что система говорит о движении (`platform/motion.rs`, с 0.0.89); свои цвета на `<html>` (`platform/look.rs`, с 0.0.95), тема окна (с 0.0.272) и полоса окна — мета-тег `theme-color` (с 0.0.273), их копия для первого кадра в кэше (с 0.0.156); стили частей — полный `base.css` по ссылке, которую вписала сборка, с первым видом из части, без `split::preload` и service worker (`platform/styles.rs`, с 0.0.281) | бизнес-логика |
| Окно | `crates/app/src/ui/` | экраны и компоненты Leptos, боковое меню (`ui/nav.rs`, с 0.0.273), состояние экрана, команды пользователя | считать налог и деньги самому; писать в IndexedDB в обход `store`; текст литералом |
| Рамка помощника | `crates/ai/` | экран ИИ-помощника на своём происхождении `ai.kvartik.com` (с 0.0.160, задача 111): ключ — своей записью (`store`), вопрос поставщику и ответ потоком (`net`), сообщения окну своей пары (`bridge`, по `ai::frame`), язык и свои цвета окна на `<html>` (`look`) | данные программы — окно шлёт ей только язык, день, свои цвета и текст «моих данных» в ответ на нажатие в ней; ключ от окна (с 0.0.161); слушать и писать кому-либо, кроме окна своей пары; отправить вопрос без нажатия в самой рамке; текст литералом |
| Оформление | `crates/app/style/`, `crates/app/public/fonts/` | `tokens.css` — цвета, отступы, радиусы, шрифты, движение (с 0.0.89); `fonts.css` и файлы шрифтов (пишет `tools/fonts.py`); стили компонентов — одним `base.css`, а что из него идёт в `<head>`, решает сборка по строкам главного wasm (`crates/sw/src/styles.rs`, с 0.0.281) | цвет литералом вне `tokens.css`; править `fonts.css` руками; делить `base.css` руками |
