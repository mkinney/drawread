"""Strokes, the made-up letters of the charts (#266): one skeleton of our own, made thicker, narrower, slanted or wider in ten ways, on the grid of
tests/sheets/letters.py, with the small letters and the signs that it does not have. They are no fonts: a 4 has the same shape in all ten, and "serif" has
feet on straight strokes only. Real typefaces are in faces.py. A kind is data: how wide its pen is, how far it leans, if it has feet or gaps. None is taken from a font of
others, so no licence is needed. Which sign means what: the names of the signs in the Unicode standard. Original code, no packages.
"""

import functools
import importlib.util
import math
import pathlib
import sys

SHEETS = pathlib.Path(__file__).resolve().parent.parent / "sheets"
sys.path.insert(0, str(SHEETS))


def own_copy(name):
    """A module of tests/sheets once more, so that the letters that are added here change nothing there."""
    spec = importlib.util.spec_from_file_location(f"charts_{name}", SHEETS / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


base = own_copy("letters")
bow, dot, ACROSS, UP = base.bow, base.dot, base.ACROSS, base.UP

BOWL = bow(1.5, 2, 1.5, 2, 0, 360)
ROUND = bow(3, 3, 3, 3, 90, 450)
MINUS = "\u2212"
SMALL = {
    "a": [BOWL, [(3, 4), (3, 0)]], "b": [[(0, 6), (0, 0)], BOWL], "c": [bow(1.7, 2, 1.7, 2, 45, 315)], "d": [BOWL, [(3, 6), (3, 0)]],
    "e": [[(0.1, 2.1), (3.3, 2.1), *bow(1.7, 2, 1.65, 2, 10, 310)]], "f": [[*bow(1.9, 4.9, 1.1, 1.1, 60, 180), (0.8, 0)], [(0, 4), (2.2, 4)]],
    "g": [BOWL, [(3, 4), (3, -0.4), *bow(1.5, -0.4, 1.5, 1.3, -20, -150)]], "h": [[(0, 6), (0, 0)], [(0, 2.5), *bow(1.5, 2.6, 1.5, 1.4, 170, 0), (3, 0)]],
    "i": [[(0.2, 4), (0.2, 0)], dot(5.2)], "j": [[(1.2, 4), (1.2, -0.6), *bow(0.2, -0.6, 1, 1.1, -20, -120)], [(x + 0.95, y) for x, y in dot(5.2)]],
    "k": [[(0, 6), (0, 0)], [(2.9, 4), (0, 1.4)], [(1, 2.3), (3.1, 0)]], "l": [[(0.2, 6), (0.2, 0)]],
    "m": [[(0, 4), (0, 0)], [(0, 2.6), *bow(1.2, 2.7, 1.2, 1.3, 170, 0), (2.4, 0)], [(2.4, 2.6), *bow(3.6, 2.7, 1.2, 1.3, 170, 0), (4.8, 0)]],
    "n": [[(0, 4), (0, 0)], [(0, 2.5), *bow(1.5, 2.6, 1.5, 1.4, 170, 0), (3, 0)]], "o": [bow(1.7, 2, 1.7, 2, 90, 450)], "p": [[(0, 4), (0, -1.7)], BOWL],
    "q": [BOWL, [(3, 4), (3, -1.7)]], "r": [[(0, 4), (0, 0)], [(0, 2.3), *bow(1.4, 2.4, 1.4, 1.6, 170, 50)]],
    "s": [[*bow(1.4, 3, 1.35, 1, 30, 270), *bow(1.4, 1, 1.45, 1, 90, -150)]], "t": [[(0.9, 5.6), (0.9, 0.9), *bow(1.9, 0.9, 1, 0.9, 190, 290)], [(0, 4), (2.2, 4)]],
    "u": [[(0, 4), (0, 1.4), *bow(1.5, 1.4, 1.5, 1.4, 190, 350), (3, 1.4)], [(3, 4), (3, 0)]], "v": [[(0, 4), (1.6, 0), (3.2, 4)]],
    "w": [[(0, 4), (1.1, 0), (2.3, 3.4), (3.5, 0), (4.6, 4)]], "x": [[(0, 0), (3, 4)], [(0, 4), (3, 0)]], "y": [[(0, 4), (1.6, 0)], [(3.2, 4), (1.6, 0), (0.6, -1.7)]],
    "z": [[(0, 4), (2.9, 4), (0, 0), (2.9, 0)]],
}
SIGNS = {
    "[": [[(1.2, 7), (0, 7), (0, -1), (1.2, -1)]], "]": [[(0, 7), (1.2, 7), (1.2, -1), (0, -1)]], "=": [[(0, 3.8), (3.4, 3.8)], [(0, 2.1), (3.4, 2.1)]],
    "#": [[(1.2, 0), (1.9, 6)], [(3, 0), (3.7, 6)], [(0.2, 2), (4.4, 2)], [(0.5, 4), (4.7, 4)]], "'": [[(0.3, 6.2), (0.1, 4.6)]],
    '"': [[(0.3, 6.2), (0.1, 4.6)], [(1.5, 6.2), (1.3, 4.6)]], ";": [dot(3.4), [(0.5, 0.4), (0, -1)]], "&": [[(4.2, 0), (0.9, 4.6), *bow(1.7, 5, 1, 1, 200, -20), (0.6, 2.4), *bow(1.6, 1.4, 1.5, 1.4, 140, 340), (4.2, 2.6)]],
    "<": [[(3.4, 5), (0, 3), (3.4, 1)]], ">": [[(0, 5), (3.4, 3), (0, 1)]], "%": [[(0.3, 0), (4, 6)], bow(0.9, 4.9, 0.9, 1.1, 90, 450), bow(3.4, 1.1, 0.9, 1.1, 90, 450)],
    MINUS: [[(0, 2.8), (3.6, 2.8)]], "\u00f8": [bow(1.8, 2, 1.8, 2, 90, 450), [(0.2, -0.6), (3.4, 4.6)]],  # small o with a stroke
    "\u2300": [bow(2.9, 3, 2.7, 2.7, 90, 450), [(0.2, -0.2), (5.6, 6.2)]],  # the sign for a diameter
    "\u00d7": [[(0.2, 1.2), (3.6, 4.6)], [(0.2, 4.6), (3.6, 1.2)]], "\u25a1": [[(0, 0.2), (5, 0.2), (5, 5.2), (0, 5.2), (0, 0.2)]],
    "\u2335": [[(0, 5), (2.7, 0.3), (5.4, 5)]], "\u2312": [bow(3, 1.2, 3, 2.9, 180, 0)],  # countersink, arc
    "\u2333": [[(0, 0.4), (5.6, 0.4), (5.6, 3.4), (0, 0.4)]], "\u2332": [[(0, 3), (1.4, 3), (1.4, 4.6), (6.4, 3), (1.4, 1.4), (1.4, 3)], [(6.4, 3), (7.8, 3)]],  # slope, taper
    "\u2316": [bow(3, 3, 1.9, 1.9, 90, 450), [(0, 3), (6, 3)], [(3, 0), (3, 6)]], "\u23e5": [[(0, 1), (4.4, 1), (6, 5), (1.6, 5), (0, 1)]],  # position, flatness
    "\u27c2": [[(0, 0.4), (5.4, 0.4)], [(2.7, 0.4), (2.7, 5.6)]], "\u2225": [[(0.4, 0.4), (2, 5.6)], [(2.4, 0.4), (4, 5.6)]], "\u25ce": [ROUND, bow(3, 3, 1.5, 1.5, 90, 450)],
    "\u2220": [[(5, 5.2), (0, 0.4), (5.4, 0.4)]], "\u2197": [[(0.4, 0.4), (4.8, 5.6)], [(2.8, 5), (4.8, 5.6), (4.8, 3.4)]], "\u2313": [[(0.1, 1), (5.9, 1)], bow(3, 1, 2.9, 3.2, 180, 0)],
    "\u25cb": [ROUND], "\u232d": [bow(3.2, 3, 1.7, 1.7, 90, 450), [(0, 0.4), (2, 5.6)], [(4.4, 0.4), (6.4, 5.6)]],
    "\u24ba": [bow(3.6, 3, 3.6, 3.6, 90, 450), [(4.9, 4.8), (2.5, 4.8), (2.5, 1.2), (4.9, 1.2)], [(2.5, 3), (4.5, 3)]], "\u24be": [bow(3.6, 3, 3.6, 3.6, 90, 450), [(3.6, 1.2), (3.6, 4.8)]],  # E and I in a circle
    "\u24c5": [bow(3.6, 3, 3.6, 3.6, 90, 450), [(2.6, 1), (2.6, 4.9), *bow(3.6, 3.9, 1.2, 1, 90, -90), (2.6, 2.9)]],  # P in a circle
    "\u24c2": [bow(3.6, 3, 3.6, 3.6, 90, 450), [(1.9, 1.2), (1.9, 4.8), (3.6, 2.4), (5.3, 4.8), (5.3, 1.2)]],  # M in a circle
    "\u24c1": [bow(3.6, 3, 3.6, 3.6, 90, 450), [(2.4, 4.8), (2.4, 1.2), (4.8, 1.2)]], "\u24c8": [bow(3.6, 3, 3.6, 3.6, 90, 450), [*bow(3.6, 3.9, 1.2, 0.9, 30, 270), *bow(3.6, 2.1, 1.2, 0.9, 90, -150)]],
    "\u00b7": [dot(3)], "@": [bow(3, 2.6, 1.2, 1.4, 0, 360), [(4.2, 4), (4.2, 1.8), *bow(3, 2.6, 2.9, 3.2, -20, 310)]], "\u2193": [[(1.4, 6), (1.4, 0)], [(0, 1.8), (1.4, 0), (2.8, 1.8)]], "\u2194": [[(0, 3), (6, 3)], [(1.6, 4.2), (0, 3), (1.6, 1.8)], [(4.4, 4.2), (6, 3), (4.4, 1.8)]], "~": [bow(1, 2.6, 1, 0.8, 180, 0), bow(3, 2.6, 1, 0.8, 180, 360)],
}
ACCENTED = {"\u00e1": [*SMALL["a"], [(1.3, 5), (2.4, 6.2)]], "\u00fa": [*SMALL["u"], [(1.3, 5), (2.4, 6.2)]]}  # a and u with an accent
base.GRID.update(SMALL | SIGNS | ACCENTED)
base.ALL = ALL = sorted(base.GRID)

# What each kind is. `pen`: how wide it writes, in sizes; `flat`: how much thinner a level stroke is; `lean`: in degrees; `narrow`: how wide the letters are;
# `mono`: each letter takes the same room, in steps; `feet`: half of the short bar at the ends; `gaps`: closed letters have bridges, as a stencil needs.
FONTS = {
    "strokes, cad": {"about": "single strokes of a plotter, upright", "pen": 0.06},
    "strokes, cad slanted": {"about": "the same, leaning by 15 degrees", "pen": 0.06, "lean": 15},
    "strokes, narrow": {"about": "tall and narrow", "pen": 0.075, "narrow": 0.66},
    "strokes, monospace": {"about": "each letter takes the same room", "pen": 0.075, "mono": 5.8},
    "strokes, sans": {"about": "a plain book letter without feet", "pen": 0.1},
    "strokes, serif": {"about": "thick and thin strokes, with feet", "pen": 0.115, "flat": 0.45, "feet": 0.75},
    "strokes, typewriter": {"about": "feet, and each letter takes the same room", "pen": 0.065, "mono": 6.2, "feet": 0.85},
    "strokes, stencil": {"about": "heavy, with gaps in the closed letters", "pen": 0.15, "gaps": True},
    "strokes, hand one": {"about": "lettering by one hand", "pen": 0.075, "hand": 0.31},
    "strokes, hand two": {"about": "lettering by another hand, more uneven", "pen": 0.095, "hand": 0.77},
}
# Where a stencil has its bridges: in steps across, and between which heights. One or two for each closed letter, so that the rest of it stays whole.
FLOOR, TOP = (-0.5, 1), (5, 6.5)
MIDDLE = {"A": (2.2, (0.5, 3)), "4": (1.6, (0.5, 2.4)), "6": (1.9, FLOOR), "9": (1.9, TOP), "P": (1.7, TOP), "R": (1.7, TOP), "e": (1.7, (3.4, 4.5)),
          **{c: (x, FLOOR, TOP) for c, x in {"0": 1.9, "8": 1.9, "B": 1.7, "D": 2.1, "O": 2.3, "Q": 2.3}.items()}, **{c: (1.5, FLOOR) for c in "abdgpq"}, "o": (1.7, FLOOR, (3.4, 4.5))}
FOOTED = {"1", "4", *(chr(n) for n in range(65, 91)), *SMALL} - set("COQSUZJcegosuzaxd")


def bridged(points, middle, *spans, room=0.95):
    """The pieces of a stroke that are left when all within `room` of `middle` is cut away, between the heights of each span."""
    out, now = [], [points[0]]
    for (x1, y1), (x2, y2) in zip(points, points[1:]):
        n = max(1, math.ceil(math.hypot(x2 - x1, y2 - y1) / 0.15))
        for i in range(1, n + 1):
            x, y = x1 + (x2 - x1) * i / n, y1 + (y2 - y1) * i / n
            if abs(x - middle) < room and any(low < y < high for low, high in spans):
                if len(now) > 1:
                    out.append(now)
                now = []
            else:
                now.append((x, y))
    return [stroke for stroke in [*out, now] if len(stroke) > 1]


def feet(c, some, half):
    """The short bars where an upright or a slanted stroke ends at the line, or at the height of the letters."""
    ends = {(x, y) for stroke in some for (a, b), (u, v) in zip(stroke, stroke[1:]) if abs(v - b) > 2 for x, y in ((a, b), (u, v)) if y in (0, 6) or (y == 4 and c.islower())}
    if c in "14":
        ends = {(x, y) for x, y in ends if y == 0}
    return [[(x - half, y), (x + half, y)] for x, y in sorted(ends)]


@functools.lru_cache(maxsize=8192)
def strokes(c, name):
    """(how far the next letter stands, the strokes of a letter as points), in sizes, for one kind of letters."""
    font = FONTS[name]
    if "hand" in font:
        return base.strokes(c, font["hand"])
    if c == " ":
        return (font.get("mono") or base.SPACE) * ACROSS * font.get("narrow", 1), ()
    some, far = [list(stroke) for stroke in base.GRID[c]], base.broad(c)
    if font.get("gaps") and c in MIDDLE:
        some = [piece for stroke in some for piece in bridged(stroke, *MIDDLE[c])]
    if "feet" in font and c in FOOTED:
        some += feet(c, some, font["feet"])
    if "mono" in font:
        left, right = (f(x for stroke in some for x, _ in stroke) for f in (min, max))
        far = font["mono"]
        shrink = min(1, (far - 1) / max(right - left, 0.01))
        some = [[((x - (left + right) / 2) * shrink + (far - base.BESIDE) / 2, y) for x, y in stroke] for stroke in some]
    lean, across = math.tan(math.radians(font.get("lean", 0))), ACROSS * font.get("narrow", 1)
    return far * across, tuple(tuple((x * across + y * UP * lean, y * UP) for x, y in stroke) for stroke in some)


def shapes(c, name, pen=None):
    """The same letter as filled outlines, one for each piece of a stroke, as a pen leaves it whose tip can be wider than high."""
    font, out = FONTS[name], []
    half, flat = font["pen"] / 2, font.get("flat", 1)
    for stroke in strokes(c, name)[1]:
        for (a, b), (x, y) in zip(stroke, stroke[1:]):
            way = math.atan2((y - b) / flat, x - a)
            ends = [(x, y, way + math.radians(t)) for t in (90, 45, 0, -45, -90)] + [(a, b, way + math.radians(t)) for t in (-90, -135, 180, 135, 90)]
            out.append([(u + half * math.cos(t), v + half * flat * math.sin(t)) for u, v, t in ends])
    return out


def wide(words, name):
    return sum(strokes(c, name)[0] for c in words)


# The font file and its objects in a PDF are made by tests/sheets/font.py, from these letters.
file = own_copy("font")
file.ALL, file.shapes, file.strokes = ALL, shapes, strokes


def table_of(chars, whole=file.table_of):
    """The table of the letters in pieces of at most 100 rows, as the format asks."""
    chars = list(chars)
    head, rest = whole(chars[:1]).split("1 beginbfchar\n")
    tail = rest.split("endbfchar\n")[1]
    pieces = [chars[i:i + 100] for i in range(0, len(chars), 100)]
    return head + "".join(f"{len(p)} beginbfchar\n" + "".join(f"<{file.code(c):04X}> <{ord(c):04X}>\n" for c in p) + "endbfchar\n" for p in pieces) + tail


file.table_of = table_of
