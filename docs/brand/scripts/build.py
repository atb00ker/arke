"""Builds the Arke brand kit into docs/brand.

Needs `pip install fonttools cairosvg pillow` and the variable fonts Sora and Manrope from Google Fonts:
python3 docs/brand/scripts/build.py Sora.ttf Manrope.ttf
"""

import sys
from io import BytesIO
from pathlib import Path

import cairosvg
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
from PIL import Image

OUT = Path(__file__).resolve().parent.parent
SORA, MANROPE = sys.argv[1:3]

INK, GRAPHITE, MINT, WHITE = "#16181d", "#2a2e36", "#3ddc97", "#ffffff"
PAPER, LINE, MIST, MUTED = "#f4f6f5", "#d5ddd8", "#f3f5f4", "#a9b3ac"

# The digits on the lock: 101, 011, 110 with their left edge or centre.
ONES = [(38, 66), (66, 66), (80, 66), (52, 80), (66, 80), (38, 94), (52, 94), (80, 94)]
ZEROS = [(55, 71), (41, 85), (83, 85), (69, 99)]


def shackle(color, width=11):
    return (
        f'<path d="M42 58 V42 A22 22 0 0 1 86 42 V58" stroke="{color}" stroke-width="{width}" '
        'fill="none" stroke-linecap="round"/>'
    )


def mark(shackle_color, digits=INK):
    ones = "".join(
        f'<rect x="{x}" y="{y}" width="5" height="10" rx="2" fill="{digits}"/>' for x, y in ONES
    )
    zeros = "".join(
        f'<circle cx="{x}" cy="{y}" r="4.2" fill="none" stroke="{digits}" stroke-width="2.6"/>'
        for x, y in ZEROS
    )
    body = f'<rect x="26" y="54" width="76" height="60" rx="10" fill="{MINT}"/>'
    return shackle(shackle_color) + body + ones + zeros


def small_mark():
    """One large 1, 0, 1 instead of nine digits, which blur below 64 px."""
    return (
        shackle(WHITE, 13)
        + f'<rect x="20" y="52" width="88" height="64" rx="11" fill="{MINT}"/>'
        + f'<rect x="33" y="68" width="11" height="32" rx="3" fill="{INK}"/>'
        + f'<rect x="84" y="68" width="11" height="32" rx="3" fill="{INK}"/>'
        + f'<ellipse cx="64" cy="84" rx="8" ry="11.5" fill="none" stroke="{INK}" stroke-width="9"/>'
    )


def one_color(color):
    """The digits are holes, so the mark works on any background."""

    def circle(x, y, r):
        return f"M{x - r:g} {y} a{r} {r} 0 1 0 {2 * r:g} 0 a{r} {r} 0 1 0 {-2 * r:g} 0 Z"

    body = "M36 54 H92 a10 10 0 0 1 10 10 V104 a10 10 0 0 1 -10 10 H36 a10 10 0 0 1 -10 -10 V64 a10 10 0 0 1 10 -10 Z"
    ones = "".join(
        f"M{x + 2} {y} h1 a2 2 0 0 1 2 2 v6 a2 2 0 0 1 -2 2 h-1 a2 2 0 0 1 -2 -2 v-6 a2 2 0 0 1 2 -2 Z"
        for x, y in ONES
    )
    zeros = "".join(circle(x, y, 5.5) + circle(x, y, 2.9) for x, y in ZEROS)
    return shackle(color) + f'<path fill="{color}" fill-rule="evenodd" d="{body}{ones}{zeros}"/>'


def tile(color, radius=28, edge=None):
    if edge:
        return f'<rect x="1" y="1" width="126" height="126" rx="{radius - 1}" fill="{color}" stroke="{edge}" stroke-width="2"/>'
    return f'<rect width="128" height="128" rx="{radius}" fill="{color}"/>'


def centered(body, scale):
    offset = 64 * (1 - scale)
    return f'<g transform="translate({offset:g} {offset:g}) scale({scale:g})">{body}</g>'


def svg(body, width=128, height=128):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width:g}" height="{height:g}" '
        f'viewBox="0 0 {width:g} {height:g}" role="img"><title>Arke</title>{body}</svg>\n'
    )


def font(path, weight):
    return instancer.instantiateVariableFont(TTFont(path), {"wght": weight})


def text(face, words, size, x, baseline, color):
    """Outlines, so the files need no font. Returns the path and its right edge."""
    glyphs, names = face.getGlyphSet(), face.getBestCmap()
    scale, cursor = size / face["head"].unitsPerEm, x
    pen, bounds = SVGPathPen(glyphs, lambda v: f"{v:.2f}".rstrip("0").rstrip(".")), BoundsPen(glyphs)
    for char in words:
        glyph = glyphs[names[ord(char)]]
        place = (scale, 0, 0, -scale, cursor, baseline)
        glyph.draw(TransformPen(pen, place))
        glyph.draw(TransformPen(bounds, place))
        cursor += glyph.width * scale
    return f'<path d="{pen.getCommands()}" fill="{color}"/>', bounds.bounds[2]


def png(source, size=None):
    data = cairosvg.svg2png(bytestring=source.encode(), output_width=size, scale=1 if size else 2)
    return Image.open(BytesIO(data))


def write(path, content):
    target = OUT / path
    target.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(content, str):
        target.write_text(content)
    else:
        content.save(target)


sora, manrope = font(SORA, 700), font(MANROPE, 500)


def lockup(icon, color):
    words, right = text(sora, "Arke", 80, 156, 92, color)
    return svg(icon + words, round(right + 4), 128)


def wordmark(color):
    words, right = text(sora, "Arke", 96, 4, 78, color)
    return svg(words, round(right + 4), 88)


ICON = tile(GRAPHITE) + mark(WHITE)
ICON_LIGHT = tile(PAPER, edge=LINE) + mark(INK)
SMALL = tile(GRAPHITE) + small_mark()
MASKABLE = svg(tile(GRAPHITE, 0) + centered(mark(WHITE), 0.74))
APPLE = svg(tile(GRAPHITE, 0) + centered(mark(WHITE), 0.86))

LOGOS = {
    "icon": svg(ICON),
    "icon-light": svg(ICON_LIGHT),
    "lockup": lockup(ICON, INK),
    "lockup-white": lockup(ICON, MIST),
    "wordmark": wordmark(INK),
    "wordmark-white": wordmark(MIST),
    "monochrome": svg(one_color("#000000")),
    "monochrome-white": svg(one_color(WHITE)),
    "favicon": svg(SMALL),
    "maskable": MASKABLE,
}
for name, source in LOGOS.items():
    write(f"logo/svg/arke-{name}.svg", source)
    width = 512 if 'width="128"' in source else None
    write(f"logo/png/arke-{name}.png", png(source, width))

write("icons/favicon.svg", svg(SMALL))
for size in (16, 32, 48, 64, 128, 256, 512, 1024):
    write(f"icons/icon-{size}.png", png(svg(SMALL if size < 64 else ICON), size))
write("icons/apple-touch-icon-180.png", png(APPLE, 180))
write("icons/android-chrome-192.png", png(svg(ICON), 192))
write("icons/android-chrome-512.png", png(svg(ICON), 512))
write("icons/maskable-512.png", png(MASKABLE, 512))
sizes = [Image.open(OUT / f"icons/icon-{size}.png") for size in (48, 32, 16)]
sizes[0].save(OUT / "icons/favicon.ico", sizes=[s.size for s in sizes], append_images=sizes[1:])

write("social/github-avatar-500.png", png(APPLE, 500))
name, _ = text(sora, "Arke", 128, 500, 318, MIST)
first, _ = text(manrope, "Protect and sign messages,", 36, 504, 386, MUTED)
second, _ = text(manrope, "files and folders on your device.", 36, 504, 434, MUTED)
banner = svg(
    f'<rect width="1280" height="640" fill="{INK}"/>'
    f'<g transform="translate(152 184) scale(2.125)">{ICON}</g>' + name + first + second,
    1280,
    640,
)
write("social/banner-1280x640.svg", banner)
write("social/banner-1280x640.png", png(banner, 1280))
