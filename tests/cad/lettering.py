"""The fonts that CAD drawings use (#45), for tests/judge/cadfonts.py alone: which ones, and the ink of a text in each. The stroke fonts are
lines of a pen, as a CAD program writes them, the others filled shapes. tests/fonts/FONTS.md has the source and the licence of each file;
tests/signs/fonts.py reads the TrueType files. The Hershey files are read after the description that goes round with them
(tests/fonts/Hershey.NOTICE.txt). None of it teaches the reader, but for Arimo, which was there before. Original code, no packages.

    python3 -I tests/cad/lettering.py cut IN.ttf OUT.ttf       only the signs of the set: so the two files of Tinos were made
"""

import functools
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "tests/signs"), str(ROOT / "tests/cad")]
import blocky  # noqa: E402
import fonts  # noqa: E402

DIA, PM, DEG = "\u00d8", "\u00b1", "\u00b0"
DIGITS, LARGE, SMALL, MARKS = "0123456789", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz", f'{DIA}{PM}{DEG}.,/-()"'
NEEDED = DIGITS + LARGE + SMALL + MARKS
# The style, and what of a CAD drawing it stands for. Txt is blocky.py, Arimo is `plain` of fonts.py, the others are its DRAWINGS.
STYLES = {
    "txt": "blocky strokes, as AutoCAD Txt", "simplex": "one line for each stroke, as Roman Simplex", "duplex": "two lines side by side, as Roman Duplex",
    "times": "serif, as Times New Roman", "times-italic": "the same, italic", "baskerville": "serif, as Baskerville", "baskerville-italic": "the same, italic",
    "plain": "sans serif, as Arial", "letter-gothic": "thin, equally wide, as Letter Gothic", "playbill": "heavy slab, as Playbill",
}
TOP, BASE = -12, 9  # of a capital in a Hershey file, y down


def made_of(signs):
    """The two signs that Hershey's files do not have, out of their own: an O with a stroke through it, and a + over a -."""
    far, ring = signs["O"]
    (x0, x1), high = (f(x for line in ring for x, _ in line) for f in (min, max)), BASE - TOP
    wide, plus = signs["+"]
    (dash,) = signs["-"][1][:1]
    small, foot = 0.8, sum(y for _, y in dash) / len(dash)
    raised = [[(x * small, (y - foot) * small + 0.6 * high) for x, y in line] for line in plus]
    return {DIA: (far, [*ring, [(x0, -0.1 * high), (x1, 1.1 * high)]]), PM: (wide * small, [*raised, [(x * small, 0.08 * high) for x, _ in dash]])}


def hershey(data):
    """{sign: (how far the next one stands, its strokes)} of a file of 96 records: the signs from the blank to ~ in their order, and a degree sign."""
    out, lines = {}, data.decode("ascii").splitlines()
    for c, line in zip([*map(chr, range(32, 127)), DEG], lines, strict=True):
        pairs = [(ord(a) - ord("R"), ord(b) - ord("R"), a + b) for a, b in zip(line[8::2], line[9::2])]
        if len(pairs) != int(line[5:8]):
            raise ValueError(f"the record of {c!r} is not whole")
        left, right, _ = pairs[0]
        strokes = [[]]
        for x, y, said in pairs[1:]:
            if said == " R":  # the pen goes up
                strokes.append([])
            else:
                strokes[-1].append((x - left, BASE - y))
        out[c] = (right - left, [line for line in strokes if line])
    return out | made_of(out)


class Strokes:
    """A font of single lines; a capital is 1 high."""
    of_strokes = True

    def __init__(self, signs, high):
        self.signs, self.high = signs, high

    def has(self, c):
        return c in self.signs

    def wide(self, c):
        return self.signs[c][0] / self.high

    def ink(self, c):
        return [[(x / self.high, y / self.high) for x, y in line] for line in self.signs[c][1]]


class Shapes:
    """A font of filled shapes; a capital is 1 high."""
    of_strokes = False

    def __init__(self, font):
        self.font, self.cap = font, font.cap

    def has(self, c):
        return self.font.has(c) and (c == " " or bool(self.font.outline(c)))

    def wide(self, c):
        return self.font.wide(c) / self.cap

    def ink(self, c):
        return [[(x / self.cap, y / self.cap) for x, y in ring] for ring in self.font.outline(c)]


@functools.cache
def face(style):
    if style == "txt":
        return Strokes({c: blocky.strokes(c) for c in [" ", *blocky.SIGNS]}, blocky.HEAD - blocky.FOOT)
    if style in ("simplex", "duplex"):
        return Strokes(hershey(fonts.kept(style)), BASE - TOP)
    return Shapes(fonts.font(style))


def from_file(path):
    """A font of somebody, by its path: a TrueType file, or a stroke font in the form of Hershey's files (.jhf)."""
    data = pathlib.Path(path).read_bytes()
    return Strokes(hershey(data), BASE - TOP) if str(path).lower().endswith(".jhf") else Shapes(fonts.Font("yours", data))


def written(face, text):
    """([strokes], [shapes, each with its outlines]) of a text, side by side as the font sets them; its foot is at 0, and y goes up."""
    strokes, shapes, at = [], [], 0.0
    for c in text:
        lines = [[(x + at, y) for x, y in line] for line in face.ink(c)] if c != " " else []
        if face.of_strokes:
            strokes += lines
        elif lines:
            shapes.append(lines)
        at += face.wide(c)
    return strokes, shapes


def dense(face, c, step=0.03):
    """Places all along the ink of a sign, from its left side on."""
    lines = face.ink(c) if face.of_strokes else [[*ring, ring[0]] for ring in face.ink(c)]
    left, out = min(x for line in lines for x, _ in line), []
    for line in lines:
        for (a, b), (x, y) in zip(line, line[1:]):
            n = max(1, math.ceil(math.hypot(x - a, y - b) / step))
            out += [(a + (x - a) * i / n - left, b + (y - b) * i / n) for i in range(n + 1)]
    return out


def same_shape(p, q, high=0.06, near=0.03):
    """Is one sign the other but for its height, and that by no more than `high` of a capital? Then nobody can tell them apart where they
    stand alone. `near`: so far the ink may lie from that of the other, when both are made equally high."""
    (low, top), (foot, head) = ((min(y for _, y in some), max(y for _, y in some)) for some in (p, q))
    if max(abs(low - foot), abs(top - head)) > high or abs(max(x for x, _ in p) - max(x for x, _ in q)) > near:
        return False
    k = (top - low) / (head - foot) if head - foot > high else 1
    q = [(x, low + (y - foot) * k) for x, y in q]
    lies_on = lambda some, others: all(any(math.dist(u, v) <= near for v in others) for u in some)
    return lies_on(p, q) and lies_on(q, p)


def alike(face):
    """["Il", ...]: the groups of signs that have one shape in this font."""
    groups = []
    for c in filter(face.has, NEEDED):
        own = dense(face, c)
        mine = next((g for g in groups if same_shape(g[0][1], own)), None)
        if mine is None:
            groups.append([(c, own)])
        else:
            mine.append((c, own))
    return ["".join(c for c, _ in g) for g in groups if len(g) > 1]


def cut(source, target):
    sys.path.insert(0, str(ROOT / "tests/charts"))
    import typeface
    whole = typeface.Typeface(pathlib.Path(source).read_bytes())
    for table in ("cvt", "fpgm", "prep"):  # orders for small screens, which nothing here follows
        whole.tables.pop(table, None)
    pathlib.Path(target).write_bytes(typeface.cut(whole, [" ", *NEEDED], True)[0])


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] != "cut":
        sys.exit(__doc__)
    cut(*sys.argv[2:])
