"""Снимки кабинета ՊԵԿ для руководства «Как подать расчёт» (задача 156).

Из оригиналов — снимков file-online, сделанных 2026-12-07 с входом автора
(форма 286 за IV квартал 2026 года, числа выдуманные, расчёт не сохранён
и не подан), — пишет файлы сайта в crates/app/site/media/: по каждому
снимку `cabinet-<имя>.webp` во всю ширину вырезки (не больше 800 точек:
оригиналы — 800, и растягивать их нельзя) и `cabinet-<имя>-360.webp` для
телефона с плотностью 1. Сборка кладёт их в корень сайта под именем
с хэшем, как остальные снимки (`crates/sw/src/landing.rs`, `CABINET`).

Оригиналы в репозиторий не кладутся никогда: на них имя, ՀՎՀՀ, адрес
и имя пользователя автора. Скрипт закрывает их сплошной заливкой, а не
размытием — размытое читается обратно, — до уменьшения: на уменьшенном
края букв расползлись бы за прямоугольник. Каждый готовый файл смотрят
глазами до коммита (CLAUDE.md, Правило 13; задача 156).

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

# Радиус метки в точках файла: у полного и у телефонного. У телефонного
# меньше — иначе кружок закрыл бы полстроки формы, — но цифра ещё читается.
RADIUS = {FULL: 13, PHONE: 9}
# Качество WebP: мелкий армянский текст формы при 82 ещё не плывёт, а файл —
# десятки килобайт (подобрано на глаз по снимку справки, 2026-12-07).
QUALITY = 82

# Снимки по порядку на странице: имя файла сайта, оригинал, вырезка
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


def write(shot, originals, out, colors):
    name, source, box, fills, labels = shot
    image = Image.open(originals / source).convert("RGB")
    if image.width > FULL:
        sys.exit(f"{source}: шире {FULL} точек — вырезки рассчитаны на оригинал 800")
    draw = ImageDraw.Draw(image)
    for rect in fills:
        draw.rectangle(rect, fill=colors["text"])
    left, top, right, bottom = box
    crop = image.crop(box)
    written = []
    for width, suffix in ((min(crop.width, FULL), ""), (min(crop.width, PHONE), "-360")):
        scale = width / crop.width
        height = round(crop.height * scale)
        sized = crop if width == crop.width else crop.resize((width, height), Image.LANCZOS)
        sized = sized.copy()
        radius = RADIUS[FULL] if suffix == "" else RADIUS[PHONE]
        font = ImageFont.truetype(str(FONT), round(radius * 1.35))
        draw = ImageDraw.Draw(sized)
        for number, (x, y) in enumerate(labels, start=1):
            center = (round((x - left) * scale), round((y - top) * scale))
            label(draw, center, number, radius, font, colors)
        path = out / f"cabinet-{name}{suffix}.webp"
        sized.save(path, "WEBP", quality=QUALITY, method=6)
        written.append(f"{path.name} {sized.width}×{sized.height} {path.stat().st_size} Б")
    return written


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    originals = Path(sys.argv[1])
    out = Path(sys.argv[2]) if len(sys.argv) == 3 else OUT
    out.mkdir(parents=True, exist_ok=True)
    colors = {
        "accent": light_color("accent"),
        "on_accent": light_color("on-accent"),
        "paper": light_color("fill-paper"),
        "text": light_color("text"),
    }
    for shot in SHOTS:
        for line in write(shot, originals, out, colors):
            print(line)


if __name__ == "__main__":
    main()
