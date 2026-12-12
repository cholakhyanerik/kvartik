"""Значки программы: вкладка браузера, установка, экран «Домой» (задача 8).

Пишет PNG в crates/app/public/icons/. Цвета не придуманы, а взяты из
crates/app/style/tokens.css, тёмная тема — основная («Kvartik Night»,
задача 168): подложка — --surface, знак — --logo-dim и --logo-lit. Тест
crates/app/tests/pwa.rs сверяет палитру каждого значка с tokens.css:
поменяли цвет и не перезапустили скрипт — тест красный.

Знак Kvartik — четыре квадрата, светится правый верхний: один квартал из
четырёх, ради которого программа и нужна (стр. 2 дизайна), — и от имени
программы он не зависит.
Рисуется геометрией, без шрифтов и без сторонних библиотек: только
стандартная библиотека Python.

PNG — с палитрой (тип 3), а не RGBA: палитра лежит в файле несжатой,
и тест читает цвета без распаковки. Края сглажены выборкой 4×4 на точку:
цветов выходит три десятка, а не миллионы, и файлы меньше.

Запуск из корня репозитория:

    python -I -X utf8 tools/icons.py
"""

import math
import re
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKENS = ROOT / "crates" / "app" / "style" / "tokens.css"
OUT = ROOT / "crates" / "app" / "public" / "icons"

# Сглаживание: выборок на сторону точки.
SAMPLES = 4

# Значки: имя, сторона в точках, с подложкой во весь квадрат или со
# скруглёнными углами, сторона знака (два квадрата и зазор) и зазор — доли
# стороны.
#
# Во весь квадрат — «maskable» и для iPhone: форму значка там задаёт
# система, а прозрачные углы iPhone закрасил бы чёрным. Знак maskable
# обязан уместиться в круг радиусом 0,4 стороны от центра (W3C Web App
# Manifest, «icon masks»): у нас угол знака — 0,25·√2 ≈ 0,354.
#
# Значок вкладки — 32 точки: на 16–32 точках зазор в 0,06 стороны слипается,
# поэтому у него знак и зазор крупнее.
ICONS = [
    ("icon-32.png", 32, "rounded", 0.72, 0.10),
    ("icon-192.png", 192, "rounded", 0.56, 0.06),
    ("icon-512.png", 512, "rounded", 0.56, 0.06),
    ("icon-maskable-512.png", 512, "full", 0.50, 0.055),
    ("apple-touch-icon.png", 180, "full", 0.50, 0.055),
]

# Радиус скругления подложки — доля стороны, скругления квадрата знака —
# доля его стороны.
CORNER = 0.22
SQUARE_CORNER = 0.22


def main_color(name):
    """Цвет переменной основной, тёмной темы tokens.css — (r, g, b): всё до
    блока светлой темы."""
    text = TOKENS.read_text(encoding="utf-8")
    main = text.split("\n:root[data-theme", 1)[0]
    match = re.search(r"^\s*" + re.escape(name) + r":\s*#([0-9a-fA-F]{6});", main, re.M)
    if not match:
        sys.exit(f"{name} не найдена в тёмной теме {TOKENS}")
    value = match.group(1)
    return tuple(int(value[i : i + 2], 16) for i in (0, 2, 4))


def in_rounded(x, y):
    """Точка (доли стороны) внутри квадрата со скруглёнными углами."""
    cx = min(max(x, CORNER), 1 - CORNER)
    cy = min(max(y, CORNER), 1 - CORNER)
    return (x - cx) ** 2 + (y - cy) ** 2 <= CORNER**2


def in_square(x, y, left, top, side):
    """Точка внутри квадрата знака со скруглёнными углами."""
    r = side * SQUARE_CORNER
    cx = min(max(x, left + r), left + side - r)
    cy = min(max(y, top + r), top + side - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def in_glyph(x, y, grid, gap):
    """Какой квадрат знака под точкой: 0 — никакой, 1 — тусклый, 2 —
    светящийся (правый верхний). Ось y — вниз, как на экране; знак стоит
    посередине."""
    side = (grid - gap) / 2
    start = 0.5 - grid / 2
    for row in range(2):
        for col in range(2):
            left = start + col * (side + gap)
            top = start + row * (side + gap)
            if in_square(x, y, left, top, side):
                return 2 if (row, col) == (0, 1) else 1
    return 0


def render(size, backing, grid, gap):
    """Значок: строки пикселей, пиксель — (выборок тусклого квадрата,
    выборок светящегося, выборок подложки) из шестнадцати."""
    n = SAMPLES
    rows = []
    for py in range(size):
        row = []
        for px in range(size):
            dim = lit = backed = 0
            for sy in range(n):
                y = (py + (sy + 0.5) / n) / size
                for sx in range(n):
                    x = (px + (sx + 0.5) / n) / size
                    if backing == "full" or in_rounded(x, y):
                        backed += 1
                        square = in_glyph(x, y, grid, gap)
                        dim += square == 1
                        lit += square == 2
            row.append((dim, lit, backed))
        rows.append(row)
    return rows


def chunk(kind, data):
    body = kind + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def write_png(path, rows, background, dim_color, lit_color):
    """PNG с палитрой: цвет пикселя — смесь подложки и квадрата по доле
    квадрата (квадраты не касаются друг друга, и в пикселе их не больше
    одного), прозрачность — по доле подложки."""
    full = SAMPLES * SAMPLES
    palette = {}
    indexed = []
    for row in rows:
        line = bytearray([0])  # фильтр строки: нет
        for dim, lit, backed in row:
            if backed == 0:
                key = (0, 0, 0, 0)
            else:
                foreground = lit_color if lit else dim_color
                t = (dim + lit) / backed
                rgb = tuple(round(b + (f - b) * t) for b, f in zip(background, foreground))
                key = (*rgb, round(255 * backed / full))
            if key not in palette:
                palette[key] = len(palette)
            line.append(palette[key])
        indexed.append(bytes(line))
    if len(palette) > 256:
        sys.exit(f"{path.name}: цветов {len(palette)}, в палитру PNG влезает 256")
    entries = sorted(palette, key=palette.get)
    plte = b"".join(bytes(entry[:3]) for entry in entries)
    trns = bytes(entry[3] for entry in entries)
    size = len(rows)
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 3, 0, 0, 0))
    png += chunk(b"PLTE", plte)
    png += chunk(b"tRNS", trns)
    png += chunk(b"IDAT", zlib.compress(b"".join(indexed), 9))
    png += chunk(b"IEND", b"")
    path.write_bytes(png)
    return len(png), len(palette)


def main():
    background = main_color("--surface")
    dim = main_color("--logo-dim")
    lit = main_color("--logo-lit")
    OUT.mkdir(parents=True, exist_ok=True)
    for name, size, backing, grid, gap in ICONS:
        rows = render(size, backing, grid, gap)
        bytes_, colors = write_png(OUT / name, rows, background, dim, lit)
        print(f"{name}: {size}×{size}, {colors} цветов, {bytes_} Б")


if __name__ == "__main__":
    main()
