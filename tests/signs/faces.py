"""Each sign in each font (#301). A font that has the sign gives its own shape. One that has not gets it as CAD programs do it: from our own
strokes, as wide as the strokes of that font. Three more faces are single strokes alone, as a plotter writes them. tests/fonts/FONTS.md names the
fonts. Original code, no packages.
"""

import functools
import math

import signs
from fonts import FONTS, font

# Letters that a font may have for a sign, the best first. A sign that is not here is a drawing in every font.
TEXT = {
    "diameter": ("⌀", "Ø"), "radius": ("R",), "spherical-diameter": ("S⌀", "SØ"), "spherical-radius": ("SR",), "controlled-radius": ("CR",), "square": ("□",),
    "point": (".",), "comma": (",",), "prime": ("′", "'"), "double-prime": ("″", '"'), "plus": ("+",), "minus": ("−", "-"), "number-sign": ("#",),
    "slanted-fraction-bar": ("1/2",), "slope": ("⌳",), "conical-taper": ("⌲",), "counterbore": ("⌴",), "countersink": ("⌵",), "depth": ("↧",), "times": ("×",), "degree": ("°",),
    "plus-minus": ("±",), "reference-brackets": ("(25)",), "between": ("↔",), "origin": ("⌱",), "all-around": ("⌮",),
    "straightness": ("⏤",), "flatness": ("⏥",), "circularity": ("○",), "cylindricity": ("⌭",), "line-profile": ("⌒",), "surface-profile": ("⌓",), "angularity": ("∠",),
    "perpendicularity": ("⟂", "⊥"), "parallelism": ("∥",), "position": ("⌖",), "concentricity": ("◎",), "symmetry": ("⌯",), "circular-runout": ("↗",), "total-runout": ("⌰",),
    "common-zone": ("CZ",), "thread-text": ("M6X1",), "centre-line": ("℄",), "old-finish-f": ("f",), "old-triangle": ("▽",),
} | {f"circled-{c}": (chr(0x24B6 + ord(c) - 65),) for c in "MLSPFTUEIARGXNC"} | {name: (signs.letters_in(name),) for name in signs.ways() if name.startswith("word-")}
# The faces of single strokes: how much they lean, how wide they are, half the width of the pen in heights of a capital.
CAD = {"cad": (0.0, 1.0, 0.05), "cad-slanted": (math.tan(math.radians(15)), 1.0, 0.05), "cad-narrow": (0.0, 0.62, 0.05)}
FACES = (*CAD, *FONTS)


@functools.cache
def pen(face):
    """Half the width of the strokes of a font, in heights of a capital: of its I, in the middle."""
    if face in CAD:
        return CAD[face][2]
    f = font(face)
    if not f.has("I"):
        return 0.05
    y = f.cap * 0.42
    hits = sorted(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) for c in f.outline("I") for a, b in zip(c, (*c[1:], c[0])) if (a[1] <= y) != (b[1] <= y))
    return min(0.12, max(0.012, (hits[-1] - hits[0]) / f.cap / 2)) if hits else 0.05


def text_in(face, name):
    """The letters by which this font has the sign, or none."""
    if face in CAD:
        return None
    f = font(face)
    return next((t for t in TEXT.get(name, (name,) if len(name) == 1 else ()) if all(c == " " or (f.has(c) and f.outline(c)) for c in t)), None)


def set_in(face, text):
    """The letters of a text in a font, side by side: [contours], a capital is 1 high."""
    f, out, at = font(face), [], 0.0
    for c in text:
        out += [[((x + at) / f.cap, y / f.cap) for x, y in contour] for contour in f.outline(c)] if c != " " else []
        at += f.wide(c)
    return out


def piece(p, q, half):
    """One piece of a stroke as a filled shape with round ends, running the same way round as all others."""
    way = math.atan2(q[1] - p[1], q[0] - p[0])
    ends = [(p, way + math.radians(t)) for t in (90, 120, 150, 180, 210, 240, 270)] + [(q, way + math.radians(t)) for t in (-90, -60, -30, 0, 30, 60, 90)]
    return [(x + half * math.cos(a), y + half * math.sin(a)) for (x, y), a in ends]


def widened(shapes, half):
    """Strokes as filled shapes, one for each piece."""
    out = []
    for nib, points in shapes:
        if not nib:
            turned = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, (*points[1:], points[0]))) < 0
            out.append(list(reversed(points)) if turned else list(points))
        else:
            out += [piece(p, q, half * nib) for p, q in zip(points, points[1:])]
    return out


def strokes_in(face, name, way=0):
    """Our own strokes of a sign, made to go with this font."""
    lean, wide, _ = CAD.get(face, CAD["cad"])
    return [(nib, [(x * wide + y * lean, y) for x, y in points]) for nib, points in signs.strokes(name, way)]


@functools.lru_cache(maxsize=4096)
def shape(face, name):
    """(the filled contours of a sign in this font, is it a shape of the font itself). A capital is 1 high."""
    text = text_in(face, name)
    if text:
        return set_in(face, text), True
    return widened(strokes_in(face, name), pen(face)), False


def lacks(face):
    """The signs that a font has no shape for, of those that a font could have."""
    return [name for name in (*signs.ways(),) if (name in TEXT or len(name) == 1) and not text_in(face, name)]
