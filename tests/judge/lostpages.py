"""The pages of lost.py: signs that look like a line of the drawing, stand at the end of one, at the edge of two pictures, or are pale.

lost.py says what each kind is. It shares no code with the reader. Original code, no packages.
"""

import functools
import itertools
import math
import random

import doors
import turned
import whole

STEP, ROOM = 72 / 200, 30  # points of a pixel; pixels of paper around the ink
BLANK, APART = 0.6, 0.24  # a blank and the room between two signs in the faces of single strokes, in heights of a capital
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
# How dark a pale sign is, where 1 is the ink of the rest.
PALE = (0.12, 0.45)
# What stands at the line, and what is behind or before it.
EDGES = (".", "-", "1", "l", "I", "0", "Ø")
BODIES = ("5", "8", "25", "75", "12", "16", "250", "375", "750", "0", "00", "1", "2.5", "1.25", "0.05", "12.5", "3.75", "10", "100", "Ø1.25", "Ø0.5", "Ø.75")
LETTERS = ("N", "D", "T", "F", "R", "B", "BO", "TO", "HO", "AB", "M", "BORE", "HOLE", "SLOT", "BOLT", "TOP", "FOR")


class Page:
    """A page that is painted: `cap` pixels are a capital, y goes up from 0 at the foot of the first text."""

    def __init__(self, s, name):
        self.s, self.name = s, name
        self.shapes, self.strokes, self.texts, self.signs, self.cut = [], [], [], [], []
        # The place between a text and its first or last sign, and the way to that sign; how dark the sign is; whether the page is two
        # pictures, and how many pixels from that place they meet.
        self.between, self.faint, self.edge = None, None, None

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
        if self.faint:
            (x, y), (across, up) = self.between
            for i, v in enumerate(paper.ink):
                if v and (i % wide + 0.5 + left - x) * across + (top - i // wide - 0.5 - y) * up > 0:
                    paper.ink[i] = v * self.faint
        grey = paper.grey()
        self.texts = [(says, way, [(x0 - left) * STEP, (top - y1) * STEP, (x1 - left) * STEP, (top - y0) * STEP]) for says, way, (x0, y0, x1, y1) in self.texts]
        out = [f"case {number}",
               f"size {wide * STEP:.3f} {high * STEP:.3f}"]
        for x0, y0, x1, y1 in self.pictures(wide, high, left, top):
            out.append(f"p {x1 - x0} {y1 - y0} {len(pixels)} {STEP:.6f} 0 0 {STEP:.6f} {(x0 + 0.5) * STEP:.6f} {(y0 + 0.5) * STEP:.6f}")
            for y in range(y0, y1):
                pixels += grey[y * wide + x0:y * wide + x1]
        return [*out, "end"]

    def pictures(self, wide, high, left, top):
        """The boxes of the pictures in pixels: one, or two that meet between a text and its first or last sign."""
        if self.edge is None:
            return [(0, 0, wide, high)]
        (x, y), (across, up) = self.between
        if abs(across) >= abs(up):
            at = min(max(round(x - left) + self.edge, 1), wide - 1)
            return [(0, 0, at, high), (at, 0, wide, high)]
        at = min(max(round(top - y) + self.edge, 1), high - 1)
        return [(0, 0, wide, at), (0, at, wide, high)]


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


def ends(s, seed, many, line=True):
    """Values by chance, and a line of the drawing that ends at their first or last sign. `line`: no, only the values."""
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
        page.between = gap(page.signs, first, degrees)
        if not line:
            page.name = f"{says} in {face}, {cap} high, at {degrees} degrees, its {'first' if first else 'last'} sign"
            yield page
            continue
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


def cuts(s, seed, many, line=True):
    """One of them, a sign more behind it, and a line that ends at that sign. `line`: no, only the two."""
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
        page.between = ((wide + x) / 2, 0.0), (1.0, 0.0)
        if not line:
            page.name = f"{says} {cap} high, {sign} at {x - wide:.1f} behind it,"
            yield page
            continue
        page.leader(((a[0] + b[0]) / 2 + across * far, (a[1] + b[1]) / 2 + up * far), way, dice.randint(90, 180), thick)
        yield page


def gap(signs, first, degrees):
    """The middle between the first or the last sign of a text and the sign beside it, and the way to that sign."""
    way = turned.turned([(1.0, 0.0)], degrees)[0]
    way = (-way[0], -way[1]) if first else way
    along = lambda sign: [x * way[0] + y * way[1] for x, y in sign]
    last, beside = (signs[0], signs[1]) if first else (signs[-1], signs[-2])
    middle = (min(along(last)) + max(along(beside))) / 2
    return (way[0] * middle, way[1] * middle), way


def bands(s, seed, many):
    """Pages of `ends` and `cuts` as two pictures, which meet before the sign at the line."""
    dice, few = random.Random(f"edges {seed}"), many // 3
    for page in itertools.chain(ends(s, f"bands {seed}", many - few), cuts(s, f"bands {seed}", few)):
        page.edge = dice.choice((-1, 0, 0, 0, 1))
        page.name = f"bands: {page.name}; two pictures that meet {page.edge} from the middle before that sign"
        yield page


def pale(s, seed, many):
    """Values and diameters without a line, and the first or the last sign is pale; one of three as two pictures."""
    dice, few = random.Random(f"pale {seed}"), many // 3
    for page in itertools.chain(ends(s, f"pale {seed}", many - few, line=False), cuts(s, f"pale {seed}", few, line=False)):
        page.faint, page.edge = round(dice.uniform(*PALE), 2), dice.choice((None, None, 0))
        page.name = f"pale: {page.name} {page.faint:.0%} as dark as the rest" + ", in a picture of its own" * (page.edge is not None)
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
