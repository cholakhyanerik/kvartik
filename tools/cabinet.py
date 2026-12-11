"""Снимки руководств сайта: кабинет ՊԵԿ для «Как подать расчёт» (задача 156)
и кабинет и приложение банка для «Как уплатить налог» (задача 163).

Подача (по умолчанию). Из оригиналов — снимков file-online, сделанных
2026-12-07 с входом автора (форма 286 за IV квартал 2026 года, числа
выдуманные, расчёт не сохранён и не подан), — пишет файлы сайта
в crates/app/site/media/: по каждому снимку `cabinet-<имя>.webp` во всю
ширину вырезки (не больше 800 точек: оригиналы — 800, и растягивать их
нельзя) и `cabinet-<имя>-360.webp` для телефона с плотностью 1. Сборка
кладёт их в корень сайта под именем с хэшем, как остальные снимки
(`crates/sw/src/landing.rs`, `CABINET`).

Уплата (`--pay`). Из снимков человека 2026-12-11 — кабинет ՊԵԿ (800 точек,
«Էլեկտրոնային վճարումներ», платёжное поручение с суммой и комиссией, не
созданное) и приложение
FastBank на телефоне (1080 точек, перевод в бюджет на 1 000 ֏ не
отправлен) — пишет `pay-<имя>.webp` и `pay-<имя>-360.webp`
(`landing.rs`, `PAYING`). Кабинет — во всю ширину вырезки, не шире 800, как
у подачи; телефон — не шире 540: на странице он стоит узкой колонкой
телефона (18rem), и 540 хватает плотности 2.

Оригиналы в репозиторий не кладутся никогда: на них имя, ՀՎՀՀ, адрес,
имя пользователя, счёт и остаток автора. На снимках уплаты человек их
размыл, но размытое читается обратно — скрипт закрывает всё личное
сплошной заливкой, а лишнее срезает вырезкой, — до уменьшения: на
уменьшенном края букв расползлись бы за прямоугольник. Каждый готовый файл
смотрят глазами до коммита (CLAUDE.md, Правило 13; задачи 156 и 163).

Метки — кружки с номером, которые подпись снимка на странице расшифровывает
словами своего языка: на самом снимке слов нет, он один на три языка.
Рисуются они после уменьшения, своим размером у каждой ширины: уменьшенный
вместе со снимком кружок у 360 точек был бы не прочесть. Цвета — светлой
темы tokens.css: кружок — --accent, цифра — --on-accent (их контраст там
записан и проверен), обводка — --fill-paper, чтобы кружок был виден и на
тёмной заливке; заливка личного — --text. Цифра — Noto Sans 600 из шрифтов
программы.

Запуск из корня репозитория (Pillow с WebP; на машине автора — Python 3.15
полным путём, `python` в PATH — сломанное окружение):

    python -I -X utf8 tools/cabinet.py <папка оригиналов> [<куда>]
    python -I -X utf8 tools/cabinet.py --pay <папка оригиналов> [<куда>]
"""

import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
TOKENS = ROOT / "crates" / "app" / "style" / "tokens.css"
FONT = ROOT / "crates" / "app" / "public" / "fonts" / "noto-sans-latin-600.ttf"
OUT = ROOT / "crates" / "app" / "site" / "media"

# Ширина файла для телефона и наибольшая ширина полного.
PHONE = 360
FULL = 800
# Наибольшая ширина полного у снимка экрана телефона (набор уплаты).
FULL_PHONE_SHOT = 540

# Радиус метки в точках файла: у полного и у телефонного. У телефонного
# меньше — иначе кружок закрыл бы полстроки формы, — но цифра ещё читается.
RADIUS_FULL = 13
RADIUS_PHONE = 9
# У снимка экрана телефона — крупнее: на странице он в колонке 18rem, и
# файл 540 точек показан почти вдвое меньше, а 360 — на пятую часть.
RADIUS_FULL_PHONE_SHOT = 22
RADIUS_PHONE_PHONE_SHOT = 15
# Качество WebP: мелкий армянский текст формы при 82 ещё не плывёт, а файл —
# десятки килобайт (подобрано на глаз по снимку справки, 2026-12-07).
QUALITY = 82

# Снимки подачи по порядку на странице: имя файла сайта, оригинал, вырезка
# (лево, верх, право, низ в точках оригинала), что залить (прямоугольники
# в точках оригинала) и метки по номерам — центры в точках оригинала.
# Номер метки — её место в списке, с единицы.
SHOTS = [
    (
        "login",
        "01-login.jpg",
        (40, 62, 440, 275),
        [],
        [(320, 117), (320, 150), (320, 192), (280, 262)],
    ),
    (
        "forms",
        "03-forms-turnover.jpg",
        (0, 0, 800, 372),
        # «Իմ Մասին»: имя, ՀՎՀՀ, адрес и имя пользователя — столбец значений.
        [(52, 236, 168, 372)],
        [(355, 56), (140, 95), (525, 107), (183, 347)],
    ),
    (
        "period",
        "08-form286-period-2026-IV.jpg",
        (246, 120, 760, 502),
        # Строки 1–3 формы: ՀՎՀՀ, имя и адрес.
        [(458, 345, 642, 442)],
        [(543, 490), (510, 250)],
    ),
    (
        "period-change",
        "08a-period-change-dialog.jpg",
        (182, 393, 605, 595),
        [],
        [(322, 492)],
    ),
    (
        "prefill",
        "11-prefill-info.jpg",
        (66, 292, 721, 693),
        [],
        [(660, 399), (660, 507)],
    ),
    (
        "income",
        "09-form286-line19-filled.jpg",
        (270, 455, 770, 645),
        [],
        [(574, 476), (748, 491), (748, 626)],
    ),
    (
        "code",
        "10-form286-bottom-filled.jpg",
        (248, 688, 770, 952),
        [],
        [(748, 704), (268, 862), (648, 836), (593, 916), (707, 916)],
    ),
]

# Снимки уплаты (задача 163) по порядку на странице — как `SHOTS`, и ещё
# размер оригинала (кабинет — 800×1000, телефон — 1080×2340: другой — не тот
# файл или переснятый экран с другой раскладкой, и заливка легла бы мимо
# личного; ревью reviewer-security задачи 163) и наибольшая ширина полного
# файла.
PAY_SHOTS = [
    (
        "cabinet",
        "01-pek-cabinet-electronic-payments.png",
        (800, 1000),
        FULL,
        # Верх кабинета до конца меню слева: «Իմ Մասին» с именем и ՀՎՀՀ
        # (ниже 860) вырезка срезает.
        (0, 0, 800, 575),
        [],
        # «Անձնական գրասենյակ», «Էլեկտրոնային վճարումներ», «Ստեղծել
        # Վճարման Կարգադրություն».
        [(340, 80), (200, 550), (500, 424)],
    ),
    (
        "order",
        # Форма с суммой 10 000 ֏ и посчитанной кабинетом комиссией сверху
        # (снимок человека 2026-12-11, поручение не создано; вместо прежнего
        # «02-pek-cabinet-payment-order-form.png» без суммы — решение
        # человека 2026-12-11: комиссию видно на снимке). Номер поручения
        # на нём — 35963, не личный.
        "02b-pek-cabinet-payment-order-fee-on-top.png",
        (800, 1000),
        FULL,
        # Форма поручения и надписи под ней; меню слева и «Իմ Մասին» вырезка
        # срезает.
        (232, 120, 800, 790),
        # ՀՎՀՀ и имя плательщика — закрыты человеком, заливаются.
        [(596, 184, 800, 233)],
        # Способ, получатель (вид и счёт под ним), сумма, комиссия и сумма
        # к списанию (одной меткой между строк), «Վճարել», надписи.
        [(580, 243), (580, 289), (580, 335), (582, 382), (264, 680), (252, 750)],
    ),
    (
        "home",
        "03-fastbank-home.png",
        (1080, 2340),
        FULL_PHONE_SHOT,
        # Только «Ծառայություններ»: имя, фото и счета выше вырезка срезает.
        (0, 1185, 1080, 1840),
        [],
        # «Փոխանցում».
        [(300, 1640)],
    ),
    (
        "transfer",
        "06-fastbank-transfer.png",
        (1080, 2340),
        FULL_PHONE_SHOT,
        (0, 100, 1080, 1300),
        [],
        # «Բյուջե».
        [(300, 1110)],
    ),
    (
        "budget",
        "07-fastbank-budget-tax-office-list.png",
        (1080, 2340),
        FULL_PHONE_SHOT,
        # До списка: счёт списания ниже вырезка срезает.
        (0, 100, 1080, 1170),
        [],
        # «20 ՊԵԿ հարկեր և տուրքեր».
        [(770, 780)],
    ),
    (
        "form",
        "08-fastbank-budget-form-filled-top.png",
        (1080, 2340),
        FULL_PHONE_SHOT,
        # До суммы: счёт списания ниже вырезка срезает.
        (0, 100, 1080, 1360),
        [],
        # «Ստացող», «Հաշվեհամար», «Գումար».
        [(270, 560), (350, 817), (290, 1118)],
    ),
    (
        "payer",
        "09-fastbank-budget-form-filled-bottom.png",
        (1080, 2340),
        FULL_PHONE_SHOT,
        # От счёта списания до кнопки.
        (0, 790, 1080, 2170),
        # Счёт списания и ՀՎՀՀ — размыты человеком, заливаются.
        [(275, 895, 905, 1045), (90, 1850, 420, 1960)],
        # «Ելքագրվող», «Նպատակ», «Վճարողի ՀՎՀՀ», поле ՀՎՀՀ, «Փոխանցել».
        [(310, 853), (285, 1147), (410, 1708), (480, 1903), (760, 2090)],
    ),
]


def light_color(name):
    """Цвет переменной светлой темы tokens.css — (r, g, b)."""
    text = TOKENS.read_text(encoding="utf-8")
    root = text.split("@media", 1)[0]
    found = re.search(rf"^\s*--{re.escape(name)}:\s*#([0-9a-fA-F]{{6}})\s*;", root, re.M)
    if not found:
        sys.exit(f"нет --{name} в {TOKENS}")
    value = found.group(1)
    return tuple(int(value[i : i + 2], 16) for i in (0, 2, 4))


def label(draw, center, number, radius, font, colors):
    """Кружок с номером: обводка, заливка и цифра по центру."""
    x, y = center
    ring = max(2, radius // 6)
    draw.ellipse(
        (x - radius - ring, y - radius - ring, x + radius + ring, y + radius + ring),
        fill=colors["paper"],
    )
    draw.ellipse((x - radius, y - radius, x + radius, y + radius), fill=colors["accent"])
    draw.text((x, y), str(number), fill=colors["on_accent"], font=font, anchor="mm")


def write(image, name, box, fills, labels, full, out, colors):
    """Файлы снимка `name`: заливка, вырезка, полный не шире `full` и 360."""
    draw = ImageDraw.Draw(image)
    for rect in fills:
        draw.rectangle(rect, fill=colors["text"])
    left, top, right, bottom = box
    crop = image.crop(box)
    written = []
    for width, suffix in ((min(crop.width, full), ""), (min(crop.width, PHONE), "-360")):
        scale = width / crop.width
        height = round(crop.height * scale)
        sized = crop if width == crop.width else crop.resize((width, height), Image.LANCZOS)
        sized = sized.copy()
        if full == FULL_PHONE_SHOT:
            radius = RADIUS_FULL_PHONE_SHOT if suffix == "" else RADIUS_PHONE_PHONE_SHOT
        else:
            radius = RADIUS_FULL if suffix == "" else RADIUS_PHONE
        font = ImageFont.truetype(str(FONT), round(radius * 1.35))
        draw = ImageDraw.Draw(sized)
        for number, (x, y) in enumerate(labels, start=1):
            center = (round((x - left) * scale), round((y - top) * scale))
            label(draw, center, number, radius, font, colors)
        path = out / f"{name}{suffix}.webp"
        sized.save(path, "WEBP", quality=QUALITY, method=6)
        written.append(f"{path.name} {sized.width}×{sized.height} {path.stat().st_size} Б")
    return written


def main():
    args = sys.argv[1:]
    pay = bool(args) and args[0] == "--pay"
    if pay:
        args = args[1:]
    if len(args) not in (1, 2):
        sys.exit(__doc__)
    originals = Path(args[0])
    out = Path(args[1]) if len(args) == 2 else OUT
    out.mkdir(parents=True, exist_ok=True)
    colors = {
        "accent": light_color("accent"),
        "on_accent": light_color("on-accent"),
        "paper": light_color("fill-paper"),
        "text": light_color("text"),
    }
    if pay:
        for name, source, size, full, box, fills, labels in PAY_SHOTS:
            image = Image.open(originals / source).convert("RGB")
            if image.size != size:
                sys.exit(f"{source}: размер {image.size}, а вырезки и заливка рассчитаны на {size}")
            for line in write(image, f"pay-{name}", box, fills, labels, full, out, colors):
                print(line)
        return
    for name, source, box, fills, labels in SHOTS:
        image = Image.open(originals / source).convert("RGB")
        if image.width > FULL:
            sys.exit(f"{source}: шире {FULL} точек — вырезки рассчитаны на оригинал 800")
        for line in write(image, f"cabinet-{name}", box, fills, labels, FULL, out, colors):
            print(line)


if __name__ == "__main__":
    main()
