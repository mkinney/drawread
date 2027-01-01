"""What fifty years do to a sheet of paper, for the made-up old scans (#266): folds, stains, a torn corner, a hole, dust, a stamp or a pencil note over a
size. aged.py paints the sheet and asks here what lies on it. Forms and places come from chance, none from a picture of a real sheet.
Places are those of the labels (points, y down); `on` leads from there to a dot of the picture. Original code, no packages.
"""

import math

import script
from asides import STAMP_INKS, stamp
from paper import Paper, apart

PENCIL = (0.3, 0.3, 0.34)
NOTES = ["CHECK THIS", "SEE FOREMAN", "25 PCS", "OK  J.D.", "RUSH", "DONE", "OLD PRINT"]


class Dirt:
    """How much darker or lighter than its paper each dot is: 64 is not at all. It is kept in blocks of 2 by 2 dots."""

    def __init__(self, wide, high):
        self.wide, self.high = wide // 2 + 1, high // 2 + 1
        self.rows = [bytearray(b"\x40") * self.wide for _ in range(self.high)]

    def add(self, x, y, much):
        """At one block."""
        if 0 <= x < self.wide and 0 <= y < self.high:
            row = self.rows[y]
            row[x] = max(0, min(255, int(row[x] + much)))

    def calm(self, box, most):
        """In this box of dots nothing is darker than so much."""
        x1, y1, x2, y2 = (n // 2 for n in box)
        for row in self.rows[y1:y2 + 1]:
            row[x1:x2 + 1] = bytes(min(64 + most, n) for n in row[x1:x2 + 1])

    def row(self, y):
        """The dots of a row, or none when all of it is clean."""
        row = self.rows[y // 2]
        if row.count(64) == len(row):
            return None
        out = bytearray(2 * len(row))
        out[::2] = out[1::2] = row
        return out


def round_form(luck, uneven):
    """How far the edge of a stain is from its middle, for each of 128 ways."""
    waves = [(k, luck.between(0, uneven / k), luck.between(0, 6.28)) for k in (2, 3, 5, 7, 11)]
    return [1 + sum(a * math.sin(k * n / 128 * 6.283 + turn) for k, a, turn in waves) for n in range(128)]


def stain(dirt, middle, r, much, ring, luck):
    """A wet round that dried: darker at its edge; with `ring` it is what a cup leaves, and has nothing inside."""
    (x, y), r, form = (n / 2 for n in middle), r / 2, round_form(luck, 0.05 if ring else 0.28)
    edge, gap, open_way = max(1.5, r * (0.05 if ring else 0.09)), luck.between(0.3, 1.1), luck.between(-3, 3)
    x, y = int(x), int(y)
    for v in range(-int(1.4 * r), int(1.4 * r) + 1):
        for u in range(-int(1.4 * r), int(1.4 * r) + 1):
            way = math.atan2(v, u)
            off = math.hypot(u, v) - r * form[int(way / 6.2832 * 128) % 128]
            if off > 3 * edge or ring and off < -4 * edge:
                continue
            rim = math.exp(-(off / edge)**2)
            if ring:
                rim *= min(1, max(0.12, abs(way - open_way) / gap - 0.4))
            dirt.add(x + u, y + v, much * (rim if off > 0 or ring else max(rim, 0.42 + 0.2 * math.exp(off / r))))


def smudge(dirt, box, much, luck):
    """Something rubbed over this box of dots."""
    x1, y1, x2, y2 = (n / 2 for n in box)
    cx, cy, a, b = (x1 + x2) / 2, (y1 + y2) / 2, (x2 - x1) * 0.72, (y2 - y1) * 0.85
    form = round_form(luck, 0.3)
    for v in range(int(cy - 1.4 * b), int(cy + 1.4 * b) + 1):
        streak = luck.between(0.6, 1.2)
        for u in range(int(cx - 1.4 * a), int(cx + 1.4 * a) + 1):
            far = math.hypot((u - cx) / a, (v - cy) / b) / form[int(math.atan2(v - cy, u - cx) / 6.2832 * 128) % 128]
            if far < 1:
                dirt.add(u, v, much * streak * min(1, 2.5 * (1 - far)))


def folds(page, strength, luck):
    """Where the sheet was folded, and some short creases near its edges: runs of places."""
    w, h = page
    out = []
    for level, count in ((False, luck.pick([1, 1, 2, 3] if strength > 0.7 else [1, 1])), (True, luck.pick([0, 1, 1]))):
        long, across = (w, h) if level else (h, w)
        for i in range(count):
            at = across * (i + 1) / (count + 1) + luck.between(-14, 14)
            run, off = [], 0.0
            for n in range(int(long / 9) + 2):
                off += luck.between(-0.35, 0.35)
                run.append((n * 9, at + off) if level else (at + off, n * 9))
            out.append((run, 1.0))
    for _ in range(int(5 * strength)):
        x, y = luck.pick([luck.between(0, 0.2), luck.between(0.8, 1)]) * w, luck.between(0, 1) * h
        way, run = luck.between(0, 6.28), [(x, y)]
        for _ in range(int(luck.between(4, 14))):
            way += luck.between(-0.35, 0.35)
            x, y = x + 8 * math.cos(way), y + 8 * math.sin(way)
            run.append((x, y))
        out.append((run, 0.5))
    return out


def crease(dirt, run, deep, strength, on, luck):
    """A fold: a dark line that comes and goes, and beside it paper that shines."""
    for p, q in zip(run, run[1:]):
        (x1, y1), (x2, y2) = on(p), on(q)
        n = max(1, int(max(abs(x2 - x1), abs(y2 - y1)) / 2))
        dark = strength * deep * luck.between(20, 85)
        flat = abs(x2 - x1) > abs(y2 - y1)
        for i in range(n):
            x, y = int((x1 + (x2 - x1) * i / n) / 2), int((y1 + (y2 - y1) * i / n) / 2)
            dirt.add(x, y, dark * luck.between(0.5, 1.2))
            for far, much in ((1, 0.3), (-1, -0.25), (-2, -0.12)):
                dirt.add(*((x, y + far) if flat else (x + far, y)), dark * much)


def free_corner(labels, page, reach):
    """The corners of the sheet that can go without a view, a size, a note or the title block: (is it on the right, is it below)."""
    w, h = page
    full = [one["box"] for k in ("views", "sizes") for one in labels[k]] + [one["box"] for one in labels["others"] if one["kind"] != "frame"]
    return [(right, low) for right in (False, True) for low in (False, True)
            if all(apart((w - reach if right else 0, h - reach if low else 0, w if right else reach, reach if not low else h), box) for box in full)]


def outline(labels, page, torn, luck):
    """The edge of the sheet as corners in turn, a little inside of the picture; and where a corner is gone, if one is."""
    w, h = page
    m = [luck.between(-3, 4) for _ in range(4)]
    corners = {(False, False): (m[0], m[1]), (True, False): (w - m[2], m[1]), (True, True): (w - m[2], h - m[3]), (False, True): (m[0], h - m[3])}
    gone, reach = None, 0
    if torn:
        reach = 30 + 62 * torn * luck.between(0.7, 1.2)
        may = free_corner(labels, page, reach)
        gone = luck.pick(may) if may else None
    out, cut = [], luck.pick([True, False])
    for key, (x, y) in corners.items():
        if key != gone:
            out.append((x, y))
            continue
        a, b = luck.between(0.65, 1) * reach, luck.between(0.65, 1) * reach
        along = (x, y + (-b if key[1] else b)), (x + (-a if key[0] else a), y)
        start, end = along if key in ((False, False), (True, True)) else along[::-1]
        n = 2 if cut else 26
        for i in range(n + 1):
            t, off = i / n, 0 if cut else luck.between(-2.2, 2.2) + 5 * math.sin(i / n * 9 + a)
            out.append((start[0] + (end[0] - start[0]) * t + off * 0.6, start[1] + (end[1] - start[1]) * t + off * 0.6))
    box = gone and [w - reach if gone[0] else 0, h - reach if gone[1] else 0, w if gone[0] else reach, h if gone[1] else reach]
    return out, box


def ragged(box, luck):
    """The edge of a hole over all of this box."""
    x1, y1, x2, y2 = box
    form = round_form(luck, 0.22)
    least = min(form)
    cx, cy, a, b = (x1 + x2) / 2, (y1 + y2) / 2, (x2 - x1) * 0.74 / least + 2, (y2 - y1) * 0.74 / least + 2
    return [(cx + a * f * math.cos(n / 128 * 6.283) + luck.between(-0.5, 0.5), cy + b * f * math.sin(n / 128 * 6.283) + luck.between(-0.5, 0.5)) for n, f in enumerate(form)]


def runs(outline, y):
    """Where a row of dots is inside of an outline: (from, to) pairs."""
    hits = sorted(x1 + (y - y1) / (y2 - y1) * (x2 - x1) for (x1, y1), (x2, y2) in zip(outline, outline[1:] + outline[:1]) if min(y1, y2) <= y < max(y1, y2))
    return list(zip(hits[::2], hits[1::2]))


def atop(s, kind, luck):
    """A stamp or a pencil note that stands partly over a size, never so that its number is gone: (what to paint, its colour, its label)."""
    look = {**s.look, "by_hand": False, "ruled": 0, "letters": "lines", "hand": None, "pen": 0.13}
    one = luck.pick([n for n in s.labels["sizes"] if n["kind"] != "depth"])
    left, top, right, low = one["box"]
    over = Paper(s.width, s.height, look)
    if kind == "stamp":
        colour, name = luck.pick(STAMP_INKS), f"{look['sheet']}/stamp"
        words = stamp(over, None, 0, 0, type(luck)(name))
        a, b, c, d = over.reach
        # One side of its frame runs through the number.
        x = (left + right) / 2 - (a if luck.pick([True, False]) else c) + luck.between(-4, 4)
        y = s.height - (top + low) / 2 - (b + (d - b) * luck.between(0.25, 0.75))
    else:
        colour, words, size, hand = PENCIL, luck.pick(NOTES), luck.between(15, 21), f"{look['hand']}/pencil"
        turn = math.radians(luck.between(-14, 14))
        for stroke in script.write(words, hand, 0.075, luck):
            over.ribbon([[((u * math.cos(turn) - v * math.sin(turn)) * size, (u * math.sin(turn) + v * math.cos(turn)) * size, w * size) for u, v, w in stroke]])
            over.reaches(*[((u * math.cos(turn) - v * math.sin(turn)) * size, (u * math.sin(turn) + v * math.cos(turn)) * size) for u, v, _ in stroke])
        a, b, c, d = over.reach
        x = (left + right) / 2 - (a + (c - a) * luck.between(0.1, 0.9))
        y = s.height - (top - 0.25 * (low - top)) - b if luck.pick([True, False]) else s.height - (low + 0.25 * (low - top)) - d
    x, y = max(8 - a, min(s.width - 8 - c, x)), max(8 - b, min(s.height - 8 - d, y))
    box = [round(n, 2) for n in (a + x, s.height - d - y, c + x, s.height - b - y)]
    return over.out, (x, y), colour, {"kind": "stamp" if kind == "stamp" else "pencil note", "text": words, "box": box, "size": one["text"]}


def blot(luck, box):
    """Ink that was spilled over this box: rounds as (x, y, radius)."""
    x1, y1, x2, y2 = box
    high = y2 - y1
    out = [(x1 + (x2 - x1) * i / 6, (y1 + y2) / 2 + luck.between(-0.1, 0.1) * high, high * luck.between(0.62, 0.85)) for i in range(7)]
    for _ in range(9):
        way, far = luck.between(0, 6.28), luck.between(0.8, 1.9)
        out.append(((x1 + x2) / 2 + math.cos(way) * far * (x2 - x1 + high) / 2, (y1 + y2) / 2 + math.sin(way) * far * high, luck.between(0.5, 2.4)))
    return out
