"""Значки программы: вкладка браузера, установка, экран «Домой» (задача 8),
и значки корня сайта для поисковиков (задача 176).

Пишет PNG в crates/app/public/icons/, а favicon.ico и favicon.svg — в
crates/app/public/root/: их сборка кладёт в корень сайта; там же — их копии
и копии icon-192.png и apple-touch-icon.png под именами с -2 (с 0.0.300,
COPIES ниже). Цвета не придуманы, а взяты из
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

favicon.ico (задача 176) — 16, 32 и 48 точек картинками BMP (32 бита
с прозрачностью), а не PNG внутри ICO: Яндекс ищет значок файлом в корне
сайта, и BMP читает любая программа, которая читает ICO. favicon.svg —
тот же знак, что icon-192.png, вектором: прямоугольники со скруглением,
без скрипта, ссылок и обработчиков (CSP и Правило 13).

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

# Значки корня сайта (задача 176): стороны картинок favicon.ico — знак
# и зазор, как у значка вкладки; favicon.svg — как у icon-192.png.
ROOT_OUT = ROOT / "crates" / "app" / "public" / "root"
FAVICON_SIZES = (16, 32, 48)
FAVICON_GLYPH = (0.72, 0.10)
SVG_GLYPH = (0.56, 0.06)

# Копии в корне сайта под именами с -2 (с 0.0.300; заказ человека
# 2026-12-20): значок сменился в 0.0.272 и 0.0.290, а Google и Яндекс
# держали старый по прежним адресам. Страницы сайта и /app/ ссылаются на
# копии, а прежние адреса остаются с теми же байтами. Байт в байт — это
# сверяет тест crates/app/tests/pwa.rs.
COPIES = [
    (ROOT_OUT / "favicon.ico", ROOT_OUT / "favicon-2.ico"),
    (ROOT_OUT / "favicon.svg", ROOT_OUT / "favicon-2.svg"),
    (OUT / "icon-192.png", ROOT_OUT / "icon-192-2.png"),
    (OUT / "apple-touch-icon.png", ROOT_OUT / "apple-touch-icon-2.png"),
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


def pixel(cell, background, dim_color, lit_color):
    """Цвет пикселя (r, g, b, a): смесь подложки и квадрата по доле квадрата
    (квадраты не касаются друг друга, и в пикселе их не больше одного),
    прозрачность — по доле подложки."""
    dim, lit, backed = cell
    if backed == 0:
        return (0, 0, 0, 0)
    foreground = lit_color if lit else dim_color
    t = (dim + lit) / backed
    rgb = tuple(round(b + (f - b) * t) for b, f in zip(background, foreground))
    return (*rgb, round(255 * backed / (SAMPLES * SAMPLES)))


def write_png(path, rows, background, dim_color, lit_color):
    """PNG с палитрой — цвета пикселей `pixel`."""
    palette = {}
    indexed = []
    for row in rows:
        line = bytearray([0])  # фильтр строки: нет
        for cell in row:
            key = pixel(cell, background, dim_color, lit_color)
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


def bmp(rows, background, dim_color, lit_color):
    """Картинка ICO форматом BMP: заголовок BITMAPINFOHEADER с удвоенной
    высотой (цвет и маска), строки BGRA снизу вверх, потом маска AND —
    бит 1 у прозрачной точки, строка дополнена до 4 байт."""
    size = len(rows)
    colors = bytearray()
    mask = bytearray()
    stride = (size + 31) // 32 * 4
    for row in reversed(rows):
        bits = bytearray(stride)
        for x, cell in enumerate(row):
            r, g, b, a = pixel(cell, background, dim_color, lit_color)
            colors += bytes((b, g, r, a))
            if a == 0:
                bits[x // 8] |= 0x80 >> (x % 8)
        mask += bits
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, len(colors) + len(mask), 0, 0, 0, 0)
    return header + bytes(colors) + bytes(mask)


def write_ico(path, images):
    """ICO: каталог, по записи на картинку, картинки подряд."""
    count = len(images)
    offset = 6 + 16 * count
    directory = struct.pack("<HHH", 0, 1, count)
    body = b""
    for size, data in images:
        side = 0 if size >= 256 else size
        directory += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(data), offset + len(body))
        body += data
    path.write_bytes(directory + body)
    return len(directory) + len(body)


def write_svg(path, background, dim_color, lit_color):
    """Знак icon-192.png вектором: подложка и четыре квадрата в долях сотни."""
    hex_ = lambda color: "#" + "".join(f"{channel:02x}" for channel in color)
    grid, gap = SVG_GLYPH
    side = (grid - gap) / 2
    start = 0.5 - grid / 2
    num = lambda value: f"{value * 100:.2f}".rstrip("0").rstrip(".")
    shapes = [
        f'<rect width="100" height="100" rx="{num(CORNER)}" fill="{hex_(background)}"/>'
    ]
    for row in range(2):
        for col in range(2):
            color = lit_color if (row, col) == (0, 1) else dim_color
            shapes.append(
                f'<rect x="{num(start + col * (side + gap))}" y="{num(start + row * (side + gap))}"'
                f' width="{num(side)}" height="{num(side)}" rx="{num(side * SQUARE_CORNER)}" fill="{hex_(color)}"/>'
            )
    svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">' + "".join(shapes) + "</svg>\n"
    path.write_bytes(svg.encode("ascii"))
    return len(svg)


def main():
    background = main_color("--surface")
    dim = main_color("--logo-dim")
    lit = main_color("--logo-lit")
    OUT.mkdir(parents=True, exist_ok=True)
    for name, size, backing, grid, gap in ICONS:
        rows = render(size, backing, grid, gap)
        bytes_, colors = write_png(OUT / name, rows, background, dim, lit)
        print(f"{name}: {size}×{size}, {colors} цветов, {bytes_} Б")
    images = [(size, bmp(render(size, "rounded", *FAVICON_GLYPH), background, dim, lit)) for size in FAVICON_SIZES]
    print(f"favicon.ico: {', '.join(str(size) for size in FAVICON_SIZES)}, {write_ico(ROOT_OUT / 'favicon.ico', images)} Б")
    print(f"favicon.svg: {write_svg(ROOT_OUT / 'favicon.svg', background, dim, lit)} Б")
    for source, copy in COPIES:
        copy.write_bytes(source.read_bytes())
        print(f"{copy.name}: копия {source.name}")


if __name__ == "__main__":
    main()
