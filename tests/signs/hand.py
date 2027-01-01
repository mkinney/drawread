"""A sign as a person writes it (#301): one of its ways from the lists of strokes, a hand that is never quite steady, a pen, and one trouble. No
font has a part in it. The same sign, way, trouble and seed give the same strokes and the same picture. Original code, no packages.
Usage, to look at some: python3 tests/signs/hand.py <sign> [seed]   writes target/signs/<sign>.png, one row for each trouble.
"""

import math
import pathlib
import random
import sys

import paint
import signs

# The troubles, each alone, so that a fault says which one it was.
TROUBLES = {
    "plain": "written with care",
    "slanted": "leans by 15 to 30 degrees",
    "unsteady": "a line that shakes",
    "out of proportion": "too wide, too narrow or bent out of shape",
    "ends": "line ends that miss each other or cross",
    "round corners": "corners that are bows",
    "pencil": "grey, with the grain of the paper in it",
    "ball pen": "thin, and it skips",
    "drafting pen": "one even width, very black",
    "pressure": "thick where the pen is pressed, thin where it lifts",
    "gaps": "pieces of the line are missing",
    "too thick": "so thick that holes fill",
    "dirt": "specks beside and on it",
    "grain": "dark, uneven paper",
    "line through it": "a line of the drawing runs through it",
    "small": "8 pixels high",
    "large": "90 pixels high",
    "turned": "lies on its side",
}
HIGH = 32  # pixels of a capital: 2.7 mm at 300 dots per inch
PENS = {  # half the width of the line in heights of a capital, how black, how much the grain of the paper shows in it
    "ink": (0.05, 25, 0.1), "pencil": (0.045, 105, 0.75), "ball pen": (0.032, 60, 0.35), "drafting pen": (0.055, 5, 0.0)}


def dense(points, step=0.06):
    """The same line with a point at least every `step`."""
    out = [points[0]]
    for a, b in zip(points, points[1:]):
        n = max(1, math.ceil(math.dist(a, b) / step))
        out += [(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n) for i in range(1, n + 1)]
    return out


def rounded(points, times):
    """Corners cut off again and again: Chaikin's textbook way to a smooth line."""
    for _ in range(times):
        if len(points) < 3:
            return points
        out = [points[0]]
        for a, b in zip(points, points[1:]):
            out += [(0.75 * a[0] + 0.25 * b[0], 0.75 * a[1] + 0.25 * b[1]), (0.25 * a[0] + 0.75 * b[0], 0.25 * a[1] + 0.75 * b[1])]
        points = [*out, points[-1]]
    return points


class Waves:
    """Shaking: a few slow waves and a quick one, for the two directions of a point."""

    def __init__(self, luck, wide):
        self.all = [[(wide * luck.uniform(0.5, 1) / f, 2 * math.pi * f * luck.uniform(0.8, 1.2), luck.uniform(0, 6.3)) for f in (0.7, 1.6, 4.0)] for _ in (0, 1)]

    def at(self, s):
        return [sum(a * math.sin(w * s + p) for a, w, p in waves) for waves in self.all]


def written(name, way, trouble="plain", seed=0):
    """The strokes of a sign by hand: [(pen, points)] as signs.strokes, a capital is about 1 high."""
    return by_hand(signs.strokes(name, way), f"{name}/{way}/{trouble}/{seed}", trouble)


def by_hand(shapes, words, trouble="plain"):
    """Clean strokes as a hand makes them. `words`: what the chance follows from."""
    luck = random.Random(words)
    strong = lambda what, much, little: much if trouble == what else little
    lean = math.tan(math.radians(luck.uniform(15, 30) * luck.choice([1, 1, 1, -0.6]) if trouble == "slanted" else luck.uniform(-3, 7)))
    wide = luck.choice([luck.uniform(0.62, 0.75), luck.uniform(1.3, 1.55)]) if trouble == "out of proportion" else luck.uniform(0.92, 1.1)
    tilt = strong("out of proportion", luck.uniform(-0.18, 0.18), 0.0)
    waves = Waves(luck, strong("unsteady", 0.045, 0.012))
    xs = [x for _, points in shapes for x, _ in points]
    x0, x1 = min(xs), max(xs)
    loose, run = strong("ends", 0.05, 0.012), strong("ends", 0.13, 0.025)
    out, gone = [], luck.uniform(0, 5)
    for nib, points in shapes:
        points = list(points)
        if nib and len(points) > 1:
            closed = math.dist(points[0], points[-1]) < 0.02
            for end, before in ((0, 1), (-1, -2)):  # a little too far, or not far enough
                (a, b), (c, d) = points[end], points[before]
                long = math.dist((a, b), (c, d)) or 1
                k = luck.uniform(-run, run) * (0.7 if closed else 1) * min(1, long / 0.2)
                points[end] = (a + (a - c) / long * k, b + (b - d) / long * k)
            points = rounded(points, 3) if trouble == "round corners" else points
            points = dense(points)
        off = luck.uniform(-loose, loose), luck.uniform(-loose, loose)
        done = []
        for i, (x, y) in enumerate(points):
            if i:
                gone += math.dist((x, y), points[i - 1])
            dx, dy = waves.at(gone)
            x, y = x + dx + off[0], y + dy + off[1]
            x, y = x * wide, y + tilt * (x - (x0 + x1) / 2) + strong("out of proportion", 0.12, 0) * y * (y - 1)
            done.append((x + lean * y, y))
        out.append((nib, done))
        gone += 3.7
    return out


def picture(name, way, trouble="plain", seed=0, high=None):
    """{w, h, grey, cap}: the sign on its paper, with a white margin. `cap`: how many pixels high a capital is."""
    return on_paper(written(name, way, trouble, seed), f"{name}/{way}/{trouble}/{seed}/paper", trouble, high)


def on_paper(shapes, words, trouble="plain", high=None):
    """Strokes as a picture. `words`: what the chance follows from."""
    luck = random.Random(words)
    cap = high or {"small": 8, "large": 90}.get(trouble, HIGH)
    pen = trouble if trouble in PENS else "ink"  # one trouble at a time
    half, black, tooth = PENS[pen]
    half *= luck.uniform(0.85, 1.15) * (luck.uniform(2.4, 3.0) if trouble == "too thick" else 1)
    xs, ys = zip(*(p for _, points in shapes for p in points))
    room = 0.7  # around it, in heights of a capital
    w, h = math.ceil((max(xs) - min(xs) + 2 * room) * cap), math.ceil((max(ys) - min(ys) + 2 * room) * cap)
    at = lambda p: ((p[0] - min(xs) + room) * cap, (max(ys) - p[1] + room) * cap)
    paper = paint.Paper(w, h)
    press = luck.uniform(0, 6.3), luck.uniform(1.2, 2.5)
    for nib, points in shapes:
        points = [at(p) for p in points]
        if not nib:
            paper.fill([points])
        line = half * (nib or 1)
        missing = set()
        if trouble == "gaps" and len(points) > 5:
            for _ in range(luck.choice([1, 1, 2])):
                start = luck.randrange(1, len(points) - 2)
                missing |= set(range(start, start + luck.choice([1, 2, 2])))
        for i, (p, q) in enumerate(zip(points, points[1:])):
            if i in missing or (pen == "ball pen" and luck.random() < 0.03):
                continue
            wide, dark = line, 1.0
            if trouble == "pressure":
                force = 0.5 + 0.5 * math.sin(press[0] + press[1] * i / 6)
                wide, dark = line * (0.45 + 1.4 * force), 0.55 + 0.45 * force
            paper.segment(p, q, wide * cap, dark)
        if len(points) == 1:
            paper.segment(points[0], points[0], line * cap)
    if trouble == "line through it":
        y, x = luck.uniform(0.25, 0.75) * h, luck.uniform(0.25, 0.75) * w
        ends = ((0, y), (w, y)) if luck.random() < 0.5 else ((x - 0.4 * h, h), (x + 0.4 * h, 0))
        paper.segment(*ends, 0.02 * cap + 0.4)
    if trouble == "dirt":
        for _ in range(luck.randint(5, 9)):
            x, y = luck.uniform(0.1, 0.9) * w, luck.uniform(0.1, 0.9) * h
            paper.segment((x, y), (x + luck.uniform(-0.08, 0.08) * cap, y + luck.uniform(-0.05, 0.05) * cap), luck.uniform(0.01, 0.045) * cap, luck.uniform(0.5, 1))
    if trouble != "drafting pen":
        paper.soft()
    dark_paper = trouble == "grain"
    grey = paper.grey(luck, luck.uniform(165, 200) if dark_paper else luck.uniform(236, 252), black, 26 if dark_paper else 5, tooth)
    if trouble == "turned":
        w, h, grey = paint.quarter(w, h, grey)
    return {"w": w, "h": h, "grey": grey, "cap": cap}


def beside(pictures, room=6):
    """Pictures in one row as one: (w, h, grey)."""
    h = max(p["h"] for p in pictures)
    w = sum(p["w"] + room for p in pictures)
    rows = []
    for y in range(h):
        rows.append(b"".join((p["grey"][y * p["w"]:(y + 1) * p["w"]] if y < p["h"] else b"\xff" * p["w"]) + b"\xff" * room for p in pictures))
    return w, h, b"".join(rows)


def main():
    name, seed = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 0
    rows = [beside([picture(name, way, trouble, seed) for way in range(len(signs.ways()[name]))]) for trouble in TROUBLES]
    w = max(r[0] for r in rows)
    grey = b"".join(b"".join(g[y * v:(y + 1) * v].ljust(w, b"\xff") for y in range(h)) for v, h, g in rows)
    out = pathlib.Path(__file__).resolve().parents[2] / "target/signs"
    out.mkdir(parents=True, exist_ok=True)
    (out / f"{name}.png").write_bytes(paint.png(w, len(grey) // w, grey))


if __name__ == "__main__":
    main()
