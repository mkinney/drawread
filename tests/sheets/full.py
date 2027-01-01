"""A sheet as full as a real one of a large part (#288): a base with many ribs and holes in three views, one of them a hatched section, long
chains of sizes, a border with zones, notes, a list of parts, a table of changes, and a stamp in letters that are lines. What a reader does with
each line for each other line, or with the whole sheet for each size, takes long here and is not seen on the small sheets.

make.py --full 14 makes it: 14 ribs. All of it is made up. Original code, no packages.
"""

import math

from drawn import View
from paper import CAP, Paper
from parts import Bar, Long, Part, Rod, Round
from styles import BASE, Luck, looks
from title import MARGIN, Title, fields, frame

PAPERS = ((2384, 1684), (3370, 2384))  # A1 and A0
PITCH, GAP, BASE_HIGH, DEEP, LOW, HIGH = 30, 16, 20, 90, 45, 60
ROWS = (20, 70)  # where the holes are, from the front
NOTES = ["BREAK SHARP EDGES", "REMOVE ALL BURRS", "PARTS TO BE CLEAN AND DRY", "NO SCRATCHES ON THE FACES", "PACK EACH PART ALONE", "MARK THE NUMBER OF THE DRAWING ON A TAG",
         "DO NOT PAINT", "KEEP THE CHIPS OUT OF THE HOLES", "ASK BEFORE ANY CHANGE", "SEE THE LIST OF PARTS FOR WHAT IS PACKED WITH IT"]
THINGS = ["BASE WITH RIBS", "COVER", "SEAL", "PIN", "WASHER", "NUT", "LABEL", "PLUG", "SPRING", "CLIP"]


def ribbed(ribs, left_out=0):
    """`ribs`: how many. `left_out`: how many of the places of the holes have no size."""
    long = PITCH * ribs
    high = lambda i: LOW if (ribs - 1 - i) % 2 == 0 else HIGH  # the last one is low, so that the section shows both
    corners = [(0, 0), (long, 0)]
    for i in reversed(range(ribs)):
        a, b = PITCH * i + GAP, PITCH * (i + 1)
        corners += [(b, BASE_HIGH)] * (i < ribs - 1) + [(b, high(i)), (a, high(i)), (a, BASE_HIGH)]
    corners.append((0, BASE_HIGH))
    places = [PITCH * i + GAP / 2 for i in range(ribs)]
    holes = [[Rod(2, (x, y), d, 0, BASE_HIGH) for x in places] for y, d in zip(ROWS, (6, 9))]
    ends = [n for i in range(ribs) for n in (PITCH * i, PITCH * i + GAP)] + [long]
    chain = [Long("front", (a, 0, 0), (b, 0, 0), "below") for a, b in zip(ends, ends[1:])]
    steps = [0, *places]
    across = [Long("above", (a, 0 if i == 0 else ROWS[0], 0), (b, ROWS[0], 0), "below") for i, (a, b) in enumerate(zip(steps, steps[1:]))]
    first = PITCH * (ribs - 2) + GAP  # a high rib
    sizes = [*chain, Long("front", (0, 0, 0), (long, 0, 0), "below", 1),
             Long("front", (0, 0, 0), (0, 0, BASE_HIGH), "left"), Long("front", (long, 0, 0), (long, 0, LOW), "right"),
             Long("front", (0, 0, 0), (first, 0, HIGH), "left", 1),
             *across[:len(across) - left_out],
             Long("above", (0, 0, 0), (places[0], ROWS[0], 0), "left"), Long("above", (places[0], ROWS[0], 0), (places[0], ROWS[1], 0), "left"),
             Long("side", (0, 0, 0), (0, DEEP, 0), "below"),
             Round("above", holes[0][-1], "right", count=ribs, through=True), Round("above", holes[1][0], "left", count=ribs, through=True)]
    return Part("BASE WITH RIBS", "mm", "ALUMINUM", ("front", "side", "above"), (Bar(tuple(corners), DEEP),), (*holes[0], *holes[1]), tuple(sizes), "many ribs and holes")


def hatched(s, box, step=5):
    """Lines at 45 degrees in a box of the sheet."""
    a, b, c, d = box
    for n in range(math.ceil((b - c) / step), math.floor((d - a) / step) + 1):
        off = n * step + 1.3  # y = x + off
        u, v = max(a, b - off), min(c, d - off)
        if v - u > 0.5:
            s.line(u, u + off, v, v + off, 0.25)


def table(s, x, top, columns, rows, kind):
    """`columns`: how wide each is. The first row names them."""
    high, right = 15, x + sum(columns)
    for i in range(len(rows) + 1):
        s.line(x, top - i * high, right, top - i * high, 0.5)
    for i in range(len(columns) + 1):
        s.line(x + sum(columns[:i]), top, x + sum(columns[:i]), top - len(rows) * high, 0.5)
    for i, row in enumerate(rows):
        for k, words in enumerate(row):
            s.put(x + sum(columns[:k]) + 4, top - (i + 1) * high + 4.5, words, 8)
    s.is_other(kind, (x, top - len(rows) * high, right, top), [list(r) for r in rows])


def around_it(s, ribs, luck):
    """What stands beside the views, in the corners of the sheet: more of it with more ribs."""
    left, right, top = MARGIN, s.width - MARGIN, s.height - MARGIN
    lines = ["NOTES:", *(f"{i + 1}. {NOTES[i % len(NOTES)]}" for i in range(ribs))]
    boxes = [s.put(left + 12, MARGIN + 14 + 12 * (len(lines) - 1 - i), words, 8) for i, words in enumerate(lines)]
    s.is_other("notes", (left + 12, boxes[-1][1], max(b[2] for b in boxes), boxes[0][3]), lines)
    parts = [("ITEM", "QTY", "NAME", "DRAWING", "MATERIAL")]
    parts += [(str(i + 1), str(int(luck.between(1, 9))), THINGS[i % len(THINGS)], f"{luck.pick('ABCDEF')}{int(luck.between(1000, 9999))}", luck.pick(["STEEL", "ALUMINUM", "BRASS"])) for i in range(2 * ribs)]
    table(s, right - 390, top, (40, 40, 130, 90, 90), parts, "list of parts")
    changes = [("REV", "WHAT", "DATE")] + [("ABCDEFGH"[i % 8], luck.pick(["FIRST ISSUE", "NOTE ADDED", "TABLE CHANGED"]), f"2026-0{1 + i % 9}-1{i % 10}") for i in range(ribs // 2)]
    table(s, left, top, (40, 130, 90), changes, "table of changes")
    s.letters, before = "lines", s.letters  # no program can copy these
    words = "THIS SHEET IS MADE UP FOR A TEST. DO NOT MAKE A PART FROM IT."
    boxes = [s.put(left + 420, MARGIN + 20 + 14 * i, words, 9) for i in range(max(1, ribs // 3))]
    s.is_other("stamp", (boxes[0][0], boxes[0][1], boxes[0][2], boxes[-1][3]), words)
    s.letters = before


def full(ribs, left_out=0, seed=0):
    """(the sheet, the truth of its part), as make.sheet gives them."""
    if not (2 <= ribs <= 30 and 0 <= left_out <= ribs):
        raise ValueError("2 to 30 ribs, and no more places without a size than ribs")
    words = f"full/{ribs}/{left_out}/{seed}"
    part, luck = ribbed(ribs, left_out), Luck(words)
    look = {**looks("tidy", Luck(words)), "size": 9, "arrows": "fill", "arrow": 7, "words": "above", "title": "rows", "zones": True, "upright": False, "first": 30, "step": 24, "space": 60}
    look["asides"] = BASE["asides"]
    k = 72 / 25.4
    paper = PAPERS[PITCH * ribs * k + DEEP * k + 500 > PAPERS[0][0]]
    s = Paper(*paper, look)
    frame(s, look)
    Title(look, fields(part, look, "1:1", luck), s.width).draw(s, s.width - MARGIN, MARGIN)
    around_it(s, ribs, luck)
    left, low = 190, 560
    places = {"front": (left, low), "right": (left + PITCH * ribs * k + 200, low), "above": (left, low + HIGH * k + 200)}
    for name, (x, y) in places.items():
        view = View(s, part, name, [one for one in part.sizes if one.view == {"right": "side"}.get(name, name)], k)
        view.x, view.y = x, y
        view.draw()
    x, y = places["right"]
    hatched(s, (x, y, x + DEEP * k, y + LOW * k))
    title = "SECTION A-A"
    s.is_other("name of a view", s.put(x + DEEP * k / 2 - s.wide(title) / 2, y - 60 - CAP * 9, title), title)
    s.labels = {"format": "pdf2sc made-up sheet, 1", "made": {"full": ribs, "left_out": left_out, "seed": seed}, "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "scale": "1:1", "points_per_unit": round(k, 6), **s.labels}
    return s, part.truth()
