"""The list of signs (#301): the rows of SIGNS.tsv, the ways to write each one from the files of strokes, and what the answer to a
picture of it has to be. letters.txt says how the strokes are written down. Original code, no packages.
"""

import functools
import math
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
FILES = ("letters.txt", "sizes.txt", "marks.txt", "welds.txt", "views.txt", "modifiers.txt")
FILLED, NARROW, WIDE = 0, 0.5, 1  # the pen of a stroke, in widths of the pen; a filled shape has none
COLUMNS = ("name", "family", "means", "unicode", "written_as", "looks_like", "stands", "at_a_number", "standards", "read_today", "reader_must", "source")

# What stands in a picture whose name does not say it: one answer for each way, or one for all.
SAYS = {
    "point": ".", "comma": ",", "plus": "+", "minus": "-", "number-sign": "#", "prime": "'", "double-prime": '"',
    "fraction-bar": ("1/2", "3/4", "1/8", "5/8"), "slanted-fraction-bar": ("1/2", "3/8", "1/4", "5/8"),
    "diameter": "Ø", "radius": "R", "spherical-diameter": "SØ", "spherical-radius": "SR", "controlled-radius": "CR", "square": "□",
    "arc-length": "⌒", "slope": "⌳", "conical-taper": "⌲", "counterbore": "⌴", "spotface": "⌴SF", "countersink": "⌵", "depth": "↧",
    "times": "X", "degree": "°", "plus-minus": "±", "plus-over-minus": ("+.1/-.2", "+.1/-.2", "+.3/-.5", "+.2/-.3"),
    "reference-brackets": "(25)", "basic-frame": "[25]", "not-to-scale": "25 not to scale", "statistical": "<ST>", "between": "↔", "all-around": "all around",
    "all-over": "all over", "origin": "⌱", "continuous-feature": "<CF>", "datum-translation": "▷",
    "straightness": "⏤", "flatness": "⏥", "circularity": "○", "cylindricity": "⌭", "line-profile": "⌒", "surface-profile": "⌓", "angularity": "∠",
    "perpendicularity": "⟂", "parallelism": "∥", "position": "⌖", "concentricity": "◎", "symmetry": "⌯", "circular-runout": "↗", "total-runout": "⌰",
    "old-symmetry": "⌯", "old-position": "⌖", "old-concentricity": "◎", "old-parallelism": "∥", "old-flatness": "⏥", "old-straight-or-flat": "⏤ or ⏥",
    "circled-M": "Ⓜ", "circled-L": "Ⓛ", "circled-S": "Ⓢ", "circled-P": "Ⓟ", "circled-F": "Ⓕ", "circled-T": "Ⓣ", "circled-U": "Ⓤ", "circled-E": "Ⓔ", "circled-I": "Ⓘ",
    "common-zone": "CZ", "counterdrill": "⌴", "thickness": "⍆⍅", "thread-text": ("M6X1", "M8X1", "1/4-20", "M10"),
}
CHARACTERISTICS = ("straightness", "flatness", "circularity", "cylindricity", "line-profile", "surface-profile", "angularity", "perpendicularity",
                   "parallelism", "position", "concentricity", "symmetry", "circular-runout", "total-runout",
                   "old-symmetry", "old-position", "old-concentricity", "old-parallelism", "old-flatness", "old-straight-or-flat")


def bow(x, y, a, b, start, end):
    """A part of an ellipse as points, one about every 12 degrees."""
    n = max(4, math.ceil(abs(end - start) / 12))
    return [(x + a * math.cos(t), y + b * math.sin(t)) for t in (math.radians(start + (end - start) * i / n) for i in range(n + 1))]


@functools.cache
def ways():
    """The ways to write each sign, as the files have them."""
    out = {}
    for file in FILES:
        for line in (HERE / file).read_text(encoding="utf-8").splitlines():
            if line.startswith("  "):
                out[name].append(line.strip())
            elif line and not line.startswith("#"):
                name = line.strip()
                if name in out:
                    raise ValueError(f"{file}: {name} stands there twice")
                out[name] = []
    return out


@functools.cache
def strokes(name, way):
    """One way to write a sign: [(pen, points)], a capital is 1 high and stands on 0. `pen`: FILLED, NARROW or WIDE."""
    all_ways = ways()[name]
    out = []
    for part in all_ways[way % len(all_ways)].split(";"):
        words = part.split()
        if words[0][0] == "@":
            u, v, k = map(float, words[1].split(","))
            out += [(pen, tuple((u + k * x, v + k * y) for x, y in points)) for pen, points in strokes(words[0][1:], way)]
            continue
        pen = {"#": FILLED, "~": NARROW}.get(words[0][0], WIDE)
        points = []
        for word in (words[0].lstrip("#~"), *words[1:]):
            points += bow(*map(float, word[1:].split(","))) if word[0] == "o" else [tuple(map(float, word.split(",")))]
        out.append((pen, tuple(points)))
    return tuple(out)


def box(name, way):
    """Left, foot, right, head of a sign."""
    xs, ys = zip(*(p for _, points in strokes(name, way) for p in points))
    return min(xs), min(ys), max(xs), max(ys)


def says(name, way=0):
    """The answer to a picture of this sign; none when all that the reader must know is that it is no size."""
    if len(name) == 1:
        return name
    said = SAYS.get(name)
    return said[way % len(said)] if isinstance(said, tuple) else said


def letters_in(name):
    """The letters that a sign is made of or has in its ring: M of circled-M, LP of criterion-LP, SEP REQT of word-SEP-REQT."""
    kind, _, letters = name.partition("-")
    return letters.replace("-", " ") if kind in ("circled", "criterion", "word") and letters.replace("-", "").isupper() else ""


@functools.cache
def rows():
    """The list, one dict for each sign."""
    head, *lines = (HERE / "SIGNS.tsv").read_text(encoding="utf-8").splitlines()
    if tuple(head.split("\t")) != COLUMNS:
        raise ValueError("SIGNS.tsv: other columns than signs.py knows")
    out = [dict(zip(COLUMNS, line.split("\t"), strict=True)) for line in lines]
    return {row["name"]: row for row in out}


def write_read(read):
    """Puts what was measured into the column `read_today`."""
    at = COLUMNS.index("read_today")
    head, *lines = (HERE / "SIGNS.tsv").read_text(encoding="utf-8").splitlines()
    cells = [line.split("\t") for line in lines]
    done = ["\t".join([*c[:at], read[c[0]], *c[at + 1:]]) for c in cells]
    (HERE / "SIGNS.tsv").write_text("\n".join([head, *done]) + "\n", encoding="utf-8")
