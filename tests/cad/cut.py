"""Cuts each dimension out of the sheets of a CAD program and paints it (issue #47): tests/cad/README.md.

    python3 -I tests/cad/cut.py SHEETS OUT NAME [--most 200] [--without FONT]

SHEETS is a folder of PDFs, one sheet each. It writes OUT/NAME.png and OUT/NAME.tsv, and prints what was left out and why. Each cutting
is painted six times: alone and with the lines beside it, at 100, 150 and 300 dots per inch, on the dots on which they fall when the
whole sheet is painted. Equal ones are kept once: same text, font, height and direction. `--most`: so many cuttings, all kinds in turn.
`--without`: no cutting with a letter of this font. The same sheets give the same files, byte for byte, with the same zlib.

Provenance: original code, no packages. The painter is tests/signs/paint.py.
"""

import argparse
import collections
import hashlib
import math
import pathlib
import re
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "signs")]
import group  # noqa: E402
import paint  # noqa: E402
import pdf  # noqa: E402

DPIS = (100, 150, 300)
MARGIN = 0.8  # paper around the ink, in parts of an em
LEVELS = [(g + 8) // 17 * 17 for g in range(256)]  # 16 greys, about as many as a painter with 4 x 4 samples in a dot has
WIDE = 2400   # dots of a sheet of cuttings
HEAD = ("number", "says", "way", "height", "fonts", "sheet", "box", *(f"{how}-{dpi}" for how in ("alone", "beside") for dpi in DPIS))


def key(text):
    fonts = "+".join(sorted({l.font for l in text.letters if l.rings}))
    return text.says, fonts, round(text.size, 1), round(text.way) % 360


def kind(text):
    """What sort of cutting it is, so that a small set has some of each."""
    shape = re.sub(r"\d+", "9", text.says)
    turn = "level" if round(text.way) % 360 == 0 else "quarter" if round(text.way) % 90 == 0 else "aslant"
    return shape, turn


def chosen(texts, most):
    """At most so many, one of each kind in turn. Within a kind a sum of their words decides, and not the order of the sheets."""
    kinds = collections.defaultdict(list)
    for t in sorted(texts, key=lambda t: hashlib.sha256(repr(key(t)).encode()).digest()):
        kinds[kind(t)].append(t)
    out, rows = [], [kinds[k] for k in sorted(kinds)]
    for i in range(max(map(len, rows), default=0)):
        out += [row[i] for row in rows if i < len(row)]
    return out[:most]


def painted(sheet, text, dpi, beside):
    """(width, height, its greys, the left and the upper edge on the sheet in dots)"""
    dots, room = dpi / 72, MARGIN * text.size
    left, low, right, top = text.box
    x0, y0 = math.floor((left - room) * dots), math.floor((sheet.height - top - room) * dots)
    w, h = math.ceil((right + room) * dots) - x0, math.ceil((sheet.height - low + room) * dots) - y0
    paper = paint.Paper(w, h)
    place = lambda p: (p[0] * dots - x0, (sheet.height - p[1]) * dots - y0)
    if beside:
        for line in sheet.lines:
            runs = [[place(p) for p in run] for run in (line.points, *line.more)]
            xs, ys = zip(*(p for run in runs for p in run))
            reach = (line.pen or 0) * dots + 1
            if max(xs) < -reach or min(xs) > w + reach or max(ys) < -reach or min(ys) > h + reach:
                continue
            if line.dark < 0.02:  # white paint covers what lies under it
                if any(paper.ink):
                    over = paint.Paper(w, h)
                    shape(over, runs, line.pen, dots, 1.0)
                    paper.ink = [a * (1 - min(1.0, b)) for a, b in zip(paper.ink, over.ink)]
                continue
            shape(paper, runs, line.pen, dots, line.dark)
    for l in text.letters:
        if l.rings:
            paper.fill([[place(p) for p in ring] for ring in l.rings])
    return w, h, bytes(map(LEVELS.__getitem__, paper.grey())), x0, y0


def shape(paper, runs, pen, dots, dark):
    if pen is None:
        paper.fill(runs, dark)
        return
    for run in runs:
        for p, q in zip(run, run[1:]):
            paper.segment(p, q, pen * dots / 2, dark)


class Sheets:
    """Puts pictures beside each other on one large one, row by row."""

    def __init__(self):
        self.rows, self.x, self.y, self.high = [], 0, 0, 0

    def put(self, w, h, grey):
        if self.x + w > WIDE:
            self.x, self.y, self.high = 0, self.y + self.high, 0
        self.high = max(self.high, h)
        while len(self.rows) < self.y + self.high:
            self.rows.append(bytearray(b"\xff" * WIDE))
        for i in range(h):
            self.rows[self.y + i][self.x:self.x + w] = grey[i * w:(i + 1) * w]
        at = self.x, self.y
        self.x += w
        return at


def cut(folder, without=()):
    """([(sheet, its name, text)], {why: how many were left out}), equal ones once."""
    out, left, seen = [], collections.Counter(), set()
    for path in sorted(folder.glob("*.pdf")):
        sheet = pdf.Sheet(path.read_bytes())
        for t in group.texts(sheet):
            why = t.why or ("a font that may not be here" if any(f in l.font for f in without for l in t.letters) else "the same again" if key(t) in seen else "")
            left[why or "cut"] += 1
            if not why:
                seen.add(key(t))
                out.append((sheet, path.stem, t))
    return out, left


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("sheets", type=pathlib.Path)
    ask.add_argument("out", type=pathlib.Path)
    ask.add_argument("name")
    ask.add_argument("--most", type=int, default=10**6)
    ask.add_argument("--without", action="append", default=[])
    given = ask.parse_args()
    found, left = cut(given.sheets, given.without)
    for why, n in left.most_common():
        print(f"{n:5} {why}")
    of = {id(t): (sheet, name) for sheet, name, t in found}
    some = chosen([t for _, _, t in found], given.most)
    places = {}
    jobs = [(t, how, dpi) for dpi in DPIS for how in ("alone", "beside") for t in some]
    sheets = Sheets()
    for t, how, dpi in jobs:
        sheet, _ = of[id(t)]
        w, h, grey, x0, y0 = painted(sheet, t, dpi, how == "beside")
        x, y = sheets.put(w, h, grey)
        places[id(t), how, dpi] = f"{x},{y},{w},{h},{x0},{y0}"
    rows = ["\t".join(HEAD)]
    for i, t in enumerate(some, 1):
        sheet, name = of[id(t)]
        left, low, right, top = t.box
        box = ",".join(f"{v:.2f}" for v in (left, sheet.height - top, right, sheet.height - low))
        rows.append("\t".join([str(i), t.says, f"{t.way:.1f}", f"{t.size:.1f}", key(t)[1], name, box, *(places[id(t), how, dpi] for how in ("alone", "beside") for dpi in DPIS)]))
    given.out.mkdir(parents=True, exist_ok=True)
    (given.out / f"{given.name}.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")
    data = paint.png(WIDE, len(sheets.rows), b"".join(sheets.rows))
    (given.out / f"{given.name}.png").write_bytes(data)
    print(f"{len(some)} cuttings of {len(found)} different ones, {len(data)} bytes")


if __name__ == "__main__":
    main()
