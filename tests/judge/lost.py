"""Signs that look like a line of the drawing: does a rule that takes lines out of a picture take one of them, or its mark?

    python3 -I tests/judge/lost.py [--ask <the example ask>] [--than <the example ask of another build>] [--many 1] [--chance SEED [--pages 1000]] [--tell] [--write]

Small pages, painted in grey at 200 dots per inch, of eight kinds:

- rows: three texts under each other that begin with a plain 1, close together;
- lists: a column of plain 1, and words far behind them;
- dashes: a dashed line that runs to a text from before it or from above its first sign, and text with three hyphens;
- rings: a text with a round O or 0, larger than the notes beside it, level, on its side and aslant;
- codes: letters with a true 0 among them, small;
- words: words of drawings with an O, small: here only what is wrong counts, and how many have no mark;
- ends: values by chance that begin or end with a point, a minus, 1, l, I, 0 or Ø, at any angle, and at that sign the end of a line of the
  drawing, with the head of an arrow or without one, on it or up to a few pixels beside it;
- cut: a diameter cut out of a sheet of tests/whole, whose Ø looks like a #, a 1, a point or a minus behind it, and at that sign the end of
  a line.

Four verdicts for each text that stands there, by what was read on its place: `right`; `right, marked`; `marked`: not right, and something on
its place says so; `WRONG`: not right, and nothing says so, or nothing was read there. And a sure text where none stands is `WRONG`. In a code a
sure O for a 0 is WRONG. `known-lost.txt` names what is WRONG today; the judge is red when one is new, and when one went.
`--than` asks another build too, and names each text that is WRONG here and not there. `--many 3` takes more pages than the list has.
`--chance SEED` takes only pages of the kinds `ends` and `cut`, others for each seed: with `--than`, to ask whether anything is newly WRONG.
It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import functools
import itertools
import json
import math
import pathlib
import random
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import doors  # noqa: E402
import score  # noqa: E402
import turned  # noqa: E402
import whole  # noqa: E402

STEP, ROOM = 72 / 200, 30  # points of a pixel; pixels of paper around the ink
BLANK, APART = 0.6, 0.24  # a blank and the room between two signs in the faces of single strokes, in heights of a capital
GRADES = ("right", "right, marked", "marked", "WRONG")

# The texts under each other, the fonts, and how far it is from row to row, in heights of a capital.
ROWS = (("15 NUTS", "12 BOLTS", "16 PINS"), ("12.5 REF", "16.5 REF", "18.5 REF"), ("115", "112", "118"), ("IN", "IF", "IS"), ("1.5", "1.25", "1.75"),
        ("11", "11", "11"), ("-5", "-7", "-3"), ("10", "10", "10"))
ROWS_IN = ("cad", "cad-narrow", "stencil-round", "geometric", "plain", "mono")
PITCH = (1.3, 1.4, 1.5)
# A list of parts: a column of these, and the words so many heights of a capital behind them.
COLUMNS, NAMES, AWAY = (("1", "2", "1"), ("1", "1", "1", "2")), ("NUT", "PIN", "BODY", "SCREW"), 3
# The text, and where the dashes come from; dashes in pixels: how long, the gap between them, the room before the text.
ENDS = (("-0.05", "before"), ("-12", "before"), ("125", "before"), ("125", "above"), ("115", "above"), ("1.5", "above"), ("0.05", "before"))
DASHES = ((14, 5, 5), (14, 5, 10), (18, 6, 6), (10, 4, 12))
ENDS_IN = ("cad", "plain", "signs", "letter-gothic", "stencil-round")
HYPHENS = ("5 --- 7", "5 ---- 7")
RINGS = ("NO", "ON", "BORE", "20", "M10", "R30", "10", "0.05", "O-5", "○12")
RINGS_IN = ("geometric", "hand-1", "signs", "plain", "cad", "mono")
RING_TURNS = (0, 90, 270, 30)
CODES, CODES_IN = ("TR0H", "AB0CD", "PN0A", "KF0T"), ("stencil-round", "geometric", "slanted", "plain", "cad")
WORDS, WORDS_IN = ("SLOT", "BORE", "BOLT", "HOLE", "SCREW TO BLOCK"), ("stencil-round", "geometric", "slanted", "plain", "cad")
SMALL = (13, 17, 24)  # pixels of a capital
# What stands at the line, and what is behind or before it. The seed and the number of the pages in the list.
EDGES, CHANCE_SEED, CHANCE_MANY = (".", "-", "1", "l", "I", "0", "Ø"), 1, 120
BODIES = ("5", "8", "25", "75", "12", "16", "250", "375", "750", "0", "00", "1", "2.5", "1.25", "0.05", "12.5", "3.75", "10", "100", "Ø1.25", "Ø0.5", "Ø.75")
LETTERS = ("N", "D", "T", "F", "R", "B", "BO", "TO", "HO", "AB", "M", "BORE", "HOLE", "SLOT", "BOLT", "TOP", "FOR")


class Page:
    """A page that is painted: `cap` pixels are a capital, y goes up from 0 at the foot of the first text."""

    def __init__(self, s, name):
        self.s, self.name = s, name
        self.shapes, self.strokes, self.texts, self.signs, self.cut = [], [], [], [], []

    def text(self, face, says, cap, at=(0.0, 0.0), degrees=0):
        """A text that begins at a place, in pixels."""
        faces, x, shapes, strokes, signs = self.s.faces, 0.0, [], [], []
        for c in says:
            if face in faces.CAD:
                if c == " ":
                    x += BLANK
                    continue
                own = doors.cad_line(self.s, face, c) if c != "○" else faces.strokes_in(face, "circularity")
                left = min(px for _, points in own for px, _ in points)
                own = [[(px - left + x, y) for px, y in points] for _, points in own]
                strokes += own
                signs.append([p for points in own for p in points])
                x = max(px for points in own for px, _ in points) + APART
            else:
                font = faces.font(face)
                shapes.append([[((px + x) / font.cap, y / font.cap) for px, y in ring] for ring in font.outline(c)])
                signs.append([p for ring in shapes[-1] for p in ring])
                x += font.wide(c)
        placed = lambda points: [(px * cap + at[0], y * cap + at[1]) for px, y in turned.turned(points, degrees)]
        shapes, strokes = [[placed(ring) for ring in shape] for shape in shapes if shape], [placed(points) for points in strokes]
        places = [p for shape in shapes for ring in shape for p in ring] + [p for points in strokes for p in points]
        xs, ys = zip(*places)
        box = [min(xs), min(ys), max(xs), max(ys)]
        self.shapes += shapes
        self.strokes += [(points, self.s.faces.CAD[face][2] * cap) for points in strokes]
        self.texts.append((says, degrees, box))
        self.signs = [placed(points) for points in signs if points]
        return box

    def line(self, a, b, thick=2.0):
        """A dash as a filled box."""
        (x0, y0), (x1, y1) = a, b
        half = thick / 2
        level = y0 == y1
        box = (x0, y0 - half, x1, y1 + half) if level else (x0 - half, y0, x1 + half, y1)
        self.shapes.append([[(box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3])]])

    def leader(self, end, degrees, long, thick, head=None, back=False):
        """A line that ends at a place and runs away from it at this angle. `head`: how long and wide the head of its arrow is; its tip is
        at the place, or, `back`, its foot, and the tip points along the line."""
        out = lambda along, aside=0.0: tuple(a + b for a, b in zip(end, turned.turned([(along, aside)], degrees)[0]))
        foot, tip = (0.0, head[0]) if back else (head[0], 0.0) if head else (0.0, 0.0)
        self.strokes.append(([out(foot), out(long)], thick / 2))
        if head:
            self.shapes.append([[out(tip), out(foot, head[1] / 2), out(foot, -head[1] / 2)]])

    def painted(self, number, pixels):
        """The lines of the pack; the boxes of the texts are set to points of the page, y down."""
        from paint import Paper  # of tests/signs
        places = [p for shape in self.shapes for ring in shape for p in ring] + [p for points, _ in self.strokes for p in points]
        xs, ys = zip(*places)
        left, top = math.floor(min(xs)) - ROOM, math.ceil(max(ys)) + ROOM
        wide, high = math.ceil(max(xs)) + ROOM - left, top - math.floor(min(ys)) + ROOM
        paper, at = Paper(wide, high), lambda points: [(x - left, top - y) for x, y in points]
        for shape in self.shapes:
            paper.fill([at(ring) for ring in shape])
        for points, half in self.strokes:
            for p, q in itertools.pairwise(at(points)):
                paper.segment(p, q, half)
        for down, row in enumerate(self.cut):  # its left foot is at 0, 0
            for along, v in enumerate(row):
                i = (top - len(self.cut) + down) * wide + along - left
                paper.ink[i] = max(paper.ink[i], 1 - v / 255)
        grey = paper.grey()
        self.texts = [(says, way, [(x0 - left) * STEP, (top - y1) * STEP, (x1 - left) * STEP, (top - y0) * STEP]) for says, way, (x0, y0, x1, y1) in self.texts]
        out = [f"case {number}", f"size {wide * STEP:.3f} {high * STEP:.3f}",
               f"p {wide} {high} {len(pixels)} {STEP:.6f} 0 0 {STEP:.6f} {STEP / 2:.6f} {STEP / 2:.6f}", "end"]
        pixels += grey
        return out


def has(s, face, says):
    return face in s.faces.CAD or all(c == " " or s.faces.font(face).has(c) for c in says)


def pages(s, many):
    """All pages; `many`: how many heights of a capital each kind is painted with."""
    for face, rows, pitch, degrees in itertools.product(ROWS_IN, ROWS, PITCH, (0, 90)):
        for cap in (20, 16, 28)[:many]:
            page = Page(s, f"rows: {' / '.join(rows)} in {face}, {cap} high, {pitch:g} from row to row, at {degrees} degrees")
            for i, says in enumerate(rows):
                down = i * pitch * cap
                page.text(face, says, cap, (down, 0.0) if degrees else (0.0, -down), degrees)
            yield page
    for face, column, degrees in itertools.product(ROWS_IN, COLUMNS, (0, 90)):
        for cap in (20, 16, 28)[:many]:
            page = Page(s, f"lists: {' / '.join(column)} in {face}, {cap} high, {AWAY} before the words, at {degrees} degrees")
            for i, (says, word) in enumerate(zip(column, NAMES)):
                down = i * 1.4 * cap
                page.text(face, says, cap, (down, 0.0) if degrees else (0.0, -down), degrees)
                page.text(face, word, cap, (down, (1 + AWAY) * cap) if degrees else ((1 + AWAY) * cap, -down), degrees)
            yield page
    for face, (says, where), (long, gap, room) in itertools.product(ENDS_IN, ENDS, DASHES):
        for cap in (16, 22, 30)[:many]:
            page = Page(s, f"dashes: five of {long} with {gap} between them, {room} {where} {says} in {face}, {cap} high")
            x0, y0, x1, y1 = page.text(face, says, cap)
            for i in range(5):
                near = room + i * (long + gap)
                if where == "before":
                    page.line((x0 - near - long, cap / 2), (x0 - near, cap / 2))
                else:
                    first = first_of(s, face, says, cap)
                    page.line((first, y1 + near), (first, y1 + near + long))
            yield page
    for face, says in itertools.product(ENDS_IN, HYPHENS):
        page = Page(s, f"dashes: {says} in {face}, 20 high")
        page.text(face, says, 20)
        yield page
    for face, says, degrees in itertools.product(RINGS_IN, RINGS, RING_TURNS):
        for cap in (25, 20, 32)[:many]:
            if not has(s, face, says):
                continue
            page = Page(s, f"rings: {says} in {face}, {cap} high, at {degrees} degrees beside notes of 14")
            for i, note in enumerate(("DRILL 4 HOLES", "REAM 25 DEEP", "MAT STEEL 37", "TAP 6 PLACES")):
                page.text("plain", note, 14, (0.0, -30.0 * i))
            page.text(face, says, cap, (260.0, -60.0), degrees)
            yield page
    for kind, some, fonts in (("codes", CODES, CODES_IN), ("words", WORDS, WORDS_IN)):
        for face, says, cap in itertools.product(fonts, some, SMALL):
            page = Page(s, f"{kind}: {says} in {face}, {cap} high")
            page.text(face, says, cap)
            yield page


def ends(s, seed, many):
    """Values by chance, and a line of the drawing that ends at their first or last sign."""
    dice, faces, made = random.Random(seed), (*s.faces.CAD, *s.faces.FONTS), 0
    while made < many:
        face, sign, first = dice.choice(faces), dice.choice(EDGES), dice.random() < 0.5
        body = dice.choice(LETTERS if sign in "lI0" and dice.random() < 0.4 else BODIES)
        says = sign + body if first else body + sign
        if face in s.faces.CAD and "l" in says:  # it has no small letters
            continue
        if not has(s, face, says):
            continue
        made += 1
        cap, degrees = dice.randint(14, 40), dice.choice((0, 0, 90, 270, dice.randrange(360)))
        page = Page(s, "")
        page.text(face, says, cap, degrees=degrees)
        # A place at the edge of the sign, seen from its middle, and so many pixels away from it, or into it.
        xs, ys = zip(*page.signs[0 if first else -1])
        x, y = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        way = (degrees + dice.choice((0, 90, 180, 270, dice.randrange(360)))) % 360
        across, up = turned.turned([(1.0, 0.0)], way)[0]
        room, thick = dice.choice((-2, -1, 0, 1, 2, 4, 7)), dice.choice((1.0, 1.5, 2.0, 3.0))
        far = max((px - x) * across + (py - y) * up for px, py in zip(xs, ys)) + room
        head = dice.choice((None, (dice.randint(8, 30), dice.randint(4, 12))))
        back = head is not None and dice.random() < 0.3
        page.leader((x + across * far, y + up * far), way, dice.randint(90, 180), thick, head, back)
        shown = "a line" if head is None else f"the {'foot' if back else 'tip'} of a head of {head[0]} by {head[1]}"
        page.name = (f"ends: {says} in {face}, {cap} high, at {degrees} degrees; {shown}, its line {thick:g} thick, {room} from its "
                     f"{'first' if first else 'last'} sign, from {way} degrees")
        yield page


@functools.cache
def diameters():
    """[(what it says, its rows of grey)]: the level diameters with a point on the sheets of tests/whole, cut at their ink."""
    out = []
    for name, rows in whole.sheets().items():
        for view in whole.VIEWS:
            wide, data = whole.cad.pixels(whole.FOLDER / f"{name}-{view}.png")
            for row in rows:
                if row["says"][0] == "Ø" and "." in row["says"] and float(row["way"]) == 0:
                    x0, y0, x1, y1 = [round(v * int(view.split("-")[0]) / 72) for v in row["box"]]
                    grid = [data[y * (wide + 1) + x0:(y + 1) * (wide + 1)][:x1 - x0 + 3] for y in range(y0 - 1, y1 + 2)]
                    inked = [i for i, line in enumerate(grid) if min(line) < 128]
                    across = [i for i in range(len(grid[0])) if min(line[i] for line in grid) < 128]
                    out.append((row["says"], [line[across[0]:across[-1] + 1] for line in grid[inked[0]:inked[-1] + 1]]))
    return out


def cuts(s, seed, many):
    """One of them, a sign more behind it, and a line that ends at that sign."""
    dice = random.Random(seed)
    for _ in range(many):
        (says, grid), sign = dice.choice(diameters()), dice.choice("11.-")
        wide, cap = len(grid[0]), len(grid)
        pen, x = 0.06 * cap, wide + dice.choice((dice.uniform(0.12, 0.35), dice.uniform(0.6, 0.9))) * cap
        a, b = {"1": ((x + pen, pen), (x + pen, cap - pen)), ".": ((x + pen, pen), (x + pen, pen)), "-": ((x, cap / 2), (x + 0.4 * cap, cap / 2))}[sign]
        way, room, thick = dice.choice((0, 90, 270, dice.randrange(-80, 80))), dice.choice((-2, -1, 0, 1, 2)), dice.choice((1.0, 1.5, 2.0, 3.0))
        across, up = turned.turned([(1.0, 0.0)], way)[0]
        far = abs(across) * (b[0] - a[0]) / 2 + abs(up) * (b[1] - a[1]) / 2 + pen + room
        page = Page(s, f"cut: {says} {cap} high, {sign} at {x - wide:.1f} behind it, a line {thick:g} thick, {room} from that, from {way} degrees")
        page.cut, page.texts = grid, [(says + sign, 0, [0.0, 0.0, b[0] + pen, float(cap)])]
        page.strokes.append(([a, b], pen))
        page.shapes.append([[(0.0, 0.0), (0.0, float(cap)), (0.0, 0.0)]])  # no ink: the paper reaches around the cut
        page.leader(((a[0] + b[0]) / 2 + across * far, (a[1] + b[1]) / 2 + up * far), way, dice.randint(90, 180), thick)
        yield page


def first_of(s, face, says, cap):
    """The middle of the stem of a 1 at the head of a text, in pixels: the ink at 0.4 of its height."""
    if face in s.faces.CAD:
        points = [p for _, line in doors.cad_line(s, face, says[0]) for p in line]
        return max(x for x, _ in points) * cap
    font, y = s.faces.font(face), 0.4
    sides = [(a, b) for ring in font.outline(says[0]) for a, b in zip(ring, (*ring[1:], ring[0]))]
    at = [a[0] + (y * font.cap - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) for a, b in sides if (a[1] <= y * font.cap) != (b[1] <= y * font.cap)]
    return (min(at) + max(at)) / 2 / font.cap * cap


def same(says, got):
    """A blank counts only between two signs of a number. The circularity sign is an O for the reader."""
    return turned.joined([got]) == turned.joined([says]) or "○" in says and turned.joined([got]) in {turned.joined([says.replace("○", o)]) for o in "0O"}


def grades(page, texts):
    """[(the verdict, the text that stands there, what was read)], and the sure texts that stand on none."""
    boxes, out = [box for _, _, box in page.texts], []
    homes = [[] for _ in boxes]
    for t in texts:
        on, i = max((shared(t["area"], box), -i) for i, box in enumerate(boxes))
        if on > 0.3:
            homes[-i].append(t)
        elif score.is_sure(t):
            out.append(("WRONG", "nothing", t["letters"]))
    for (says, way, _), own in zip(page.texts, homes):
        own = score.in_order(own, way)
        sure, got = bool(own) and all(map(score.is_sure, own)), " ".join(t["letters"] for t in own)
        good = same(says, got)
        out.append(((("right" if sure else "right, marked") if good else "WRONG" if sure or not own else "marked"), says,
                    " ¦ ".join(t["letters"] + "?" * (not score.is_sure(t)) for t in own) or "nothing"))
    return out


def shared(a, b):
    """How much of the smaller one of two boxes lies on the other."""
    wide, high = min(a[2], b[2]) - max(a[0], b[0]), min(a[3], b[3]) - max(a[1], b[1])
    size = lambda c: max((c[2] - c[0]) * (c[3] - c[1]), 1e-9)
    return wide * high / min(size(a), size(b)) if wide > 0 and high > 0 else 0.0


def asked(ask, pack):
    done = subprocess.run([ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    return [json.loads(line)["texts"] for line in done.stdout.splitlines()]


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--than", help="another build of `ask`, to hold each text against")
    ask.add_argument("--many", type=int, default=1, choices=(1, 2, 3), help="heights of a capital; there is a list only for 1")
    ask.add_argument("--chance", type=int, metavar="SEED", help="only the pages by chance, without the list")
    ask.add_argument("--pages", type=int, default=1000, help="how many of them")
    ask.add_argument("--tell", action="store_true", help="print each text that is not right")
    ask.add_argument("--write", action="store_true", help="make the list of what is WRONG today new")
    given = ask.parse_args()
    s = doors.Signs(ROOT / "tests/signs")
    listed = given.chance is None
    drawn = itertools.chain(pages(s, given.many), ends(s, CHANCE_SEED, CHANCE_MANY), cuts(s, CHANCE_SEED, CHANCE_MANY // 3)) if listed else itertools.chain(
        ends(s, given.chance, given.pages), cuts(s, given.chance, given.pages // 3))
    some, lines, pixels = list(drawn), [], bytearray()
    for number, page in enumerate(some):
        lines += page.painted(number, pixels)
    pack = ROOT / f"target/letters/lost/lost{'' if listed else given.chance}.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
    pathlib.Path(f"{pack}.bin").write_bytes(pixels)
    here = asked(given.ask, pack)
    there = asked(given.than, pack) if given.than else here
    counts, other, faults, new = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter), [], []
    for page, texts, old in zip(some, here, there, strict=True):
        now, was = grades(page, texts), grades(page, old)
        kind = page.name.split(":")[0]
        for what, says, got in was:
            other[kind][what] += 1
        for (what, says, got), times in collections.Counter(now).items():
            counts[kind][what] += times
            if what == "WRONG":
                faults.append(f"{page.name}: {says}: {got}" + f" ({times} times)" * (times > 1))
                if (what, says, got) not in was:
                    new.append(faults[-1] + "   [other: " + "; ".join(f"{g}: {r}" for g, t, r in was if t == says) + "]")
            elif given.tell and what != "right":
                print(f"{what}: {page.name}: {says}: {got}")
    for kind in counts:
        print(f"{kind:8}" + "".join(f"{counts[kind][g]:6} {g}" for g in GRADES) + (f"   [other: {', '.join(str(other[kind][g]) for g in GRADES)}]" if given.than else ""))
    total = sum(counts.values(), collections.Counter())
    print(f"lost: {len(some)} pages with signs that look like lines: " + ", ".join(f"{total[g]} {g}" for g in GRADES) + " without a mark")
    if given.than or given.many != 1 or not listed:
        shown = new if given.than else faults
        print("\n".join(shown))
        sys.exit(1 if shown else 0)
    off = doors.against(HERE / "known-lost.txt", faults, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
