"""Builds the Arke brand kit into docs/brand.

Needs `pip install fonttools cairosvg pillow` (and `brotli` for .woff2 fonts) and the variable fonts Sora and Manrope:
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
# In the repository the kit is docs/brand, so the app files go two folders up.
APPS = "../../" if OUT.name == "brand" else ""
SORA, MANROPE = sys.argv[1:3]

INK, GRAPHITE, MINT, WHITE = "#16181d", "#2a2e36", "#3ddc97", "#ffffff"
PAPER, LINE, MIST, MUTED = "#f4f6f5", "#d5ddd8", "#f3f5f4", "#a9b3ac"

DEEP = "#157a4e"

# The Low Arc lock: the left half is a plain lock, the right half breaks into squares,
# and the right leg of the shackle drops one square onto them.
# "F" is the structure color (graphite on light, white on dark), "M" mint, "D" deep mint.
CELLS = [(0, 0, "M"), (1, 0, "F"), (0, 1, "F"), (1, 1, "M"), (0, 2, "M"), (1, 2, "D"), (0, 3, "M")]
SMALL_CELLS = [(0, 0, "M"), (1, 0, "F"), (0, 1, "F"), (1, 1, "M"), (0, 2, "M")]
GRID = ((67, 83.5), (54, 69.5, 85, 100.5), (14.5, 13.5))
SMALL_GRID = ((68, 86), (54, 75, 96), (14, 18))
DROP = (80.5, 42.5, 11, 9.5)
BODY = "M38 54 H64 V114 H38 A10 10 0 0 1 28 104 V64 A10 10 0 0 1 38 54 Z"
KEYHOLE = f'<circle cx="47" cy="79" r="8" fill="{INK}"/><rect x="43" y="80" width="8" height="18" rx="3" fill="{INK}"/>'
# A square viewBox around the mark, so it fills its space with no box behind it.
VIEW = "11 11.75 104 104"


def shackle(color, width=11):
    return f'<path d="M42 62 V41 A22 22 0 0 1 86 41" stroke="{color}" stroke-width="{width:g}" fill="none"/>'


def drop(fill, extra=""):
    x, y, w, h = DROP
    return f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}" rx="1.8" {fill}{extra}/>'


def squares(cells, grid, colors, extra=""):
    cols, rows, size = grid
    return "".join(
        f'<rect x="{cols[x]:g}" y="{rows[y]:g}" width="{size[0]:g}" height="{size[1]:g}" rx="2.2" {colors[c]}{extra}/>'
        for x, y, c in cells
    )


def mark(f=None, halo=False, small=False):
    """f is the structure color. With f=None it follows the light or dark setting of the viewer."""
    if f is None:
        style = (f"<style>.s{{stroke:{GRAPHITE}}}.f{{fill:{GRAPHITE}}}"
                 f"@media (prefers-color-scheme:dark){{.s{{stroke:{WHITE}}}.f{{fill:{WHITE}}}}}</style>")
        f_fill, line = 'class="f"', GRAPHITE
    else:
        style, f_fill, line = "", f'fill="{f}"', f
    colors = {"M": f'fill="{MINT}"', "D": f'fill="{DEEP}"', "F": f_fill}
    cells, grid, width = (SMALL_CELLS, SMALL_GRID, 13) if small else (CELLS, GRID, 11)
    bow = shackle(line, width)
    if f is None:
        bow = bow.replace("<path ", '<path class="s" ')
    under = ""
    if halo:
        # A thin white edge keeps the dark parts visible on a dark tab bar or dock.
        dark = [c for c in cells if c[2] == "F"]
        edge = f' stroke="{WHITE}" stroke-width="4"'
        under = (shackle(WHITE, width + 5) + drop(f'fill="{WHITE}"', edge)
                 + squares(dark, grid, {"F": f'fill="{WHITE}"'}, edge))
    lock = f'<path d="{BODY}" fill="{MINT}"/>' + KEYHOLE
    return style + under + bow + lock + drop(f_fill) + squares(cells, grid, colors)


def one_color(color):
    """One color, with the keyhole as a hole, so the mark works on any background."""
    hole = ("M47 71 a8 8 0 0 1 4 14.93 V95 a3 3 0 0 1 -3 3 h-2 a3 3 0 0 1 -3 -3 V85.93 "
            "A8 8 0 0 1 47 71 Z")
    cells = squares(CELLS, GRID, {c: f'fill="{color}"' for c in "MDF"})
    return shackle(color) + f'<path fill="{color}" fill-rule="evenodd" d="{BODY} {hole}"/>' + drop(f'fill="{color}"') + cells


def bare(body, size=128, view=VIEW):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" '
        f'viewBox="{view}" role="img"><title>Arke</title>{body}</svg>\n'
    )


def nested(body, size=128):
    """The mark as a group, because an inner <svg> would need a title of its own."""
    x, y, side, _ = map(float, VIEW.split())
    return f'<g transform="scale({size / side:.6g}) translate({-x:g} {-y:g})">{body}</g>'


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


def lockup(color, f):
    words, right = text(sora, "Arke", 80, 140, 92, color)
    return svg(nested(mark(f)) + words, round(right + 4), 128)


def wordmark(color):
    words, right = text(sora, "Arke", 96, 4, 78, color)
    return svg(words, round(right + 4), 88)


def square(radius=28):
    """The mark on a Graphite square, for sites that ask for a square picture."""
    return svg(tile(GRAPHITE, radius) + centered(f'<g transform="translate(1 0.25)">{mark(WHITE)}</g>', 0.86))


def on_graphite(scale):
    """Phones force a shape behind app icons, so only these keep a background."""
    return svg(tile(GRAPHITE, 0) + centered(f'<g transform="translate(1 0.25)">{mark(WHITE)}</g>', scale))


MASKABLE = on_graphite(0.74)
APPLE = on_graphite(0.86)

LOGOS = {
    "icon": bare(mark()),
    "icon-light": bare(mark(GRAPHITE)),
    "icon-dark": bare(mark(WHITE)),
    "icon-square": square(),
    "lockup": lockup(INK, GRAPHITE),
    "lockup-white": lockup(MIST, WHITE),
    "wordmark": wordmark(INK),
    "wordmark-white": wordmark(MIST),
    "monochrome": bare(one_color("#000000")),
    "monochrome-white": bare(one_color(WHITE)),
    "favicon": bare(mark(small=True)),
    "maskable": MASKABLE,
}
for name, source in LOGOS.items():
    write(f"logo/svg/arke-{name}.svg", source)
    if name in ("icon", "favicon"):
        # These two follow the viewer's setting as SVG. A PNG cannot, so it gets the white edge.
        source = bare(mark(GRAPHITE, halo=True, small=name == "favicon"))
    write(f"logo/png/arke-{name}.png", png(source, None if name.startswith(("lockup", "wordmark")) else 512))

write("icons/favicon.svg", bare(mark(small=True)))
for size in (16, 32, 48, 64, 128, 256, 512, 1024):
    write(f"icons/icon-{size}.png", png(bare(mark(GRAPHITE, halo=True, small=size < 64)), size))
write("icons/apple-touch-icon-180.png", png(APPLE, 180))
write("icons/android-chrome-192.png", png(bare(mark(GRAPHITE, halo=True)), 192))
write("icons/android-chrome-512.png", png(bare(mark(GRAPHITE, halo=True)), 512))
write("icons/maskable-512.png", png(MASKABLE, 512))
sizes = [Image.open(OUT / f"icons/icon-{size}.png") for size in (48, 32, 16)]
sizes[0].save(OUT / "icons/favicon.ico", sizes=[s.size for s in sizes], append_images=sizes[1:])

write("social/github-avatar-500.png", png(square(0), 500))
name, _ = text(sora, "Arke", 128, 500, 318, MIST)
first, _ = text(manrope, "Protect and sign messages,", 36, 504, 386, MUTED)
second, _ = text(manrope, "files and folders on your device.", 36, 504, 434, MUTED)
banner = svg(
    f'<rect width="1280" height="640" fill="{INK}"/>'
    f'<g transform="translate(152 184) scale(2.125)">{nested(mark(WHITE))}</g>' + name + first + second,
    1280,
    640,
)
write("social/banner-1280x640.svg", banner)
write("social/banner-1280x640.png", png(banner, 1280))

# Files the apps need, laid out as in the repository.
write(APPS + "apps/web/src/assets/logo.svg", bare(mark(small=True), size=34))
for name in ("android-chrome-192", "android-chrome-512", "maskable-512"):
    write(APPS + f"apps/web/public/icons/{name}.png", Image.open(OUT / f"icons/{name}.png"))


def vector(one=False):
    """The mark as an Android drawable, inside the adaptive icon's safe zone."""
    def box(x, y, w, h, r=2.5):
        return (f"M{x + r:g},{y:g}h{w - 2 * r:g}a{r},{r} 0 0 1 {r},{r}v{h - 2 * r:g}a{r},{r} 0 0 1 {-r},{r}"
                f"h{-(w - 2 * r):g}a{r},{r} 0 0 1 {-r},{-r}v{-(h - 2 * r):g}a{r},{r} 0 0 1 {r},{-r}z")

    def fill(color, data, rule=""):
        return f'        <path\n            android:fillColor="{color}"{rule}\n            android:pathData="{data}" />\n'

    (cols, rows, (w, h)) = GRID
    hole = "M47,71a8,8 0 0 1 4,14.93V95a3,3 0 0 1 -3,3h-2a3,3 0 0 1 -3,-3V85.93A8,8 0 0 1 47,71z"
    paths = (f'        <path\n            android:pathData="M42,62V41A22,22 0 0 1 86,41"\n'
             f'            android:strokeWidth="11"\n            android:strokeColor="{WHITE}" />\n')
    if one:
        paths += fill(WHITE, BODY + " " + hole, '\n            android:fillType="evenOdd"')
        paths += fill(WHITE, box(*DROP, r=1.8) + "".join(box(cols[x], rows[y], w, h) for x, y, _ in CELLS))
    else:
        paths += fill(MINT.upper(), BODY)
        paths += fill(INK.upper(), hole)
        for key, color in (("M", MINT), ("D", DEEP), ("F", WHITE)):
            data = "".join(box(cols[x], rows[y], w, h) for x, y, c in CELLS if c == key)
            if key == "F":
                data = box(*DROP, r=1.8) + data
            paths += fill(color.upper(), data)
    source = "arke-monochrome.svg" if one else "arke-icon-dark.svg"
    return ('<?xml version="1.0" encoding="utf-8"?>\n'
            f'<!-- The mark of docs/brand/logo/svg/{source}, inside the adaptive icon\'s safe zone. -->\n'
            '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
            '    android:width="108dp"\n    android:height="108dp"\n'
            '    android:viewportWidth="108"\n    android:viewportHeight="108">\n'
            '    <group\n        android:scaleX="0.6"\n        android:scaleY="0.6"\n'
            '        android:translateX="16.2"\n        android:translateY="15.75">\n'
            + paths + '    </group>\n</vector>\n')


DRAWABLE = APPS + "apps/apk/gen/android/app/src/main/res/drawable"
write(f"{DRAWABLE}/icon_foreground.xml", vector())
write(f"{DRAWABLE}/icon_monochrome.xml", vector(one=True))
