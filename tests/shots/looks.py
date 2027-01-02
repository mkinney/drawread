"""Paints a dimension as a screenshot has it (issue #47): tests/shots/README.md says what each look is.

A look is one choice for each of SETTINGS. The first choice of each is the plain screenshot: with the lines beside it, grey edges, as it was
painted, PNG, black on white, whole. The reader takes grey pixels, so a coloured picture is given to it as examples/read does it: by its
luma. Scaling and JPEG are done on the luma too; for both this is the same but for the rounding, as both treat the luma by itself.

Provenance: original code, no packages. JPEG: the equations of A.3.3 and Table K.1 (printed page 143) of CCITT Rec. T.81,
https://www.w3.org/Graphics/JPEG/itu-t81.pdf, and the way in which libjpeg-turbo scales that table by a quality (src/jcparam.c). Only what
changes the picture is done: the coding of the numbers behind it loses nothing and is left out. Scaling: the cubic of Keys with a = -0.5,
made wider where the picture gets smaller.
"""

import itertools
import math
import pathlib
import random
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "signs"))
import paint  # noqa: E402

SETTINGS = {
    "lines": ("beside", "alone"),
    "edges": ("grey", "colour"),
    "scaled": ("no", "smaller", "larger"),
    "file": ("png", "jpeg", "jpeg-low"),
    "paper": ("white", "light-grey", "dark"),
    "cut": ("whole", "cut-start", "cut-end", "cut-side"),
}
PLAIN = tuple(some[0] for some in SETTINGS.values())
PAPER = {"white": (255, 0), "light-grey": (225, 40), "dark": (33, 230)}  # the grey of the paper and of the ink
QUALITY = {"jpeg": 75, "jpeg-low": 30}
SCALES = {"smaller": (0.5, 0.9), "larger": (1.15, 2.0)}  # the size after it, in parts of that before, by chance between these
MARGIN = 0.8       # paper around the ink, in parts of an em, as tests/cad has it
CUT = (0.35, 0.65)  # where the edge of a picture cuts through a dimension, in parts of it
COLOUR = (1 / 9, 2 / 9, 3 / 9, 2 / 9, 1 / 9)  # how a screen spreads a third of a dot over its neighbours
LUMA = (0.299, 0.587, 0.114)
TABLE = (16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62,
         18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99)
HALF = 0.5 + 1e-9  # a half goes up on every machine, also when its last bits say a little less
WAVES = [[(math.sqrt(0.5) if u == 0 else 1.0) / 2 * math.cos((2 * x + 1) * u * math.pi / 16) for x in range(8)] for u in range(8)]
WAVES_BACK = [list(row) for row in zip(*WAVES)]


def name(look):
    """What is not plain in a look: `dark+jpeg`."""
    return "+".join(now for now, usual in zip(look, PLAIN) if now != usual) or "plain"


def singles():
    """The plain look, and each other choice alone."""
    return [PLAIN] + [PLAIN[:i] + (one,) + PLAIN[i + 1:] for i, some in enumerate(SETTINGS.values()) for one in some[1:]]


def pairs():
    """Each two other choices together, with all the rest plain."""
    out = []
    for (i, a), (j, b) in itertools.combinations(enumerate(SETTINGS.values()), 2):
        for one, two in itertools.product(a[1:], b[1:]):
            look = list(PLAIN)
            look[i], look[j] = one, two
            out.append(tuple(look))
    return out


def look_of(said):
    """The look of a name."""
    parts = set() if said == "plain" else set(said.split("+"))
    return tuple(next((c for c in some[1:] if c in parts), some[0]) for some in SETTINGS.values())


def resized(w, h, grey, wide, high):
    """The picture with other sides."""
    def near(t):
        t = abs(t)
        return 1.5 * t**3 - 2.5 * t * t + 1 if t < 1 else -0.5 * t**3 + 2.5 * t * t - 4 * t + 2 if t < 2 else 0.0

    def weights(old, new):
        step = old / new
        reach = max(step, 1.0)
        out = []
        for i in range(new):
            middle = (i + 0.5) * step - 0.5
            places = range(math.ceil(middle - 2 * reach), math.floor(middle + 2 * reach) + 1)
            some = [(min(max(k, 0), old - 1), near((k - middle) / reach)) for k in places]
            total = sum(n for _, n in some)
            out.append([(k, n / total) for k, n in some if n])
        return out

    across, down = weights(w, wide), weights(h, high)
    rows = [[sum(row[k] * n for k, n in some) for some in across] for row in (grey[y * w:(y + 1) * w] for y in range(h))]
    out = bytearray()
    for some in down:
        for column in range(wide):
            out.append(max(0, min(255, int(sum(rows[k][column] * n for k, n in some) + 0.5))))
    return bytes(out)


def jpeg(w, h, grey, quality):
    """The picture after it was written as a JPEG and read again."""
    percent = 5000 // quality if quality < 50 else 200 - 2 * quality
    steps = [min(255, max(1, (n * percent + 50) // 100)) for n in TABLE]
    out = bytearray(w * h)

    def through(block, waves):
        """waves x block x waves turned over"""
        half = [[sum(map(float.__mul__, wave, column)) for column in zip(*block)] for wave in waves]
        return [[sum(map(float.__mul__, row, wave)) for wave in waves] for row in half]

    for top in range(0, h, 8):
        rows = [min(y, h - 1) * w for y in range(top, top + 8)]
        for left in range(0, w, 8):
            columns = [min(x, w - 1) for x in range(left, left + 8)]  # the edge goes on to the end of a block
            block = [[grey[r + x] - 128.0 for x in columns] for r in rows]
            turned = through(block, WAVES)
            kept = [[math.copysign(math.floor(abs(v) / q + HALF), v) * q for v, q in zip(row, steps[i * 8:i * 8 + 8])] for i, row in enumerate(turned)]
            back = through(kept, WAVES_BACK)
            for y in range(min(8, h - top)):
                for x in range(min(8, w - left)):
                    out[rows[y] + left + x] = max(0, min(255, int(back[y][x] + 128 + HALF)))
    return bytes(out)


class Shot:
    """`w`, `h`, `grey`; `box`: where the dimension stands on it, in its dots; `cap`: how high a capital is, in its dots; `through`: the
    edge of the picture runs through a sign, and not between two."""

    def __init__(self, scene, look, cap, luck):
        lines, edges, scaled, file, paper, cut = look
        scale = luck.uniform(*SCALES[scaled]) if scaled in SCALES else 1.0
        dots = cap / scale / scene["cap"]
        room = MARGIN * scene["size"] * dots
        wide, high = scene["wide"] * dots, scene["high"] * dots
        # The corner of the ink falls anywhere within a dot.
        x0, y0 = room + luck.random(), room + luck.random()
        w, h = math.ceil(x0 + wide + room), math.ceil(y0 + high + room)
        window = self.window(scene, cut, (x0, y0, wide, high), (w, h), luck)
        self.through = self.cuts(scene, (x0, y0, dots), window, (w, h))
        x0, y0, w, h = x0 - window[0], y0 - window[1], window[2] - window[0], window[3] - window[1]
        ink = self.ink(scene, (x0, y0, dots), (w, h), lines == "beside", edges == "colour")
        light, dark = PAPER[paper]
        grey = bytes(int(light - (light - dark) * min(1.0, n) + 0.5) for n in ink)
        new = (max(1, round(w * scale)), max(1, round(h * scale))) if scale != 1 else (w, h)
        if new != (w, h):
            grey = resized(w, h, grey, *new)
        if file in QUALITY:
            grey = jpeg(*new, grey, QUALITY[file])
        sides = new[0] / w, new[1] / h
        box = (max(0.0, x0), max(0.0, y0), min(float(w), x0 + wide), min(float(h), y0 + high))
        self.w, self.h, self.grey, self.cap = *new, grey, cap
        self.box = [v * sides[i % 2] for i, v in enumerate(box)]

    @staticmethod
    def window(scene, cut, ink, size, luck):
        """(left, top, right, bottom) of what is on the picture. `start` and `end` are those of the longer side, as the picture lies."""
        window = [0, 0, *size]
        if cut == "whole":
            return window
        long = 0 if scene["wide"] >= scene["high"] else 1
        axis = 1 - long if cut == "cut-side" else long
        at = round(ink[axis] + ink[axis + 2] * luck.uniform(*CUT))
        first = cut == "cut-start" or cut == "cut-side" and luck.random() < 0.5
        window[axis if first else axis + 2] = at
        return window

    @staticmethod
    def cuts(scene, place, window, size):
        """Does a sign stand on both sides of an edge that was cut, with half a dot or more?"""
        edges = [(i % 2, at) for i, (at, usual) in enumerate(zip(window, (0, 0, *size))) if at != usual]
        sides = [[p[axis] * place[2] + place[axis] for ring in rings for p in ring] for axis, _ in edges for rings in scene["letters"]]
        return any(min(some) < at - 0.5 and max(some) > at + 0.5 for _, at in edges for some in sides)

    @staticmethod
    def ink(scene, place, size, beside, colour):
        (x0, y0, dots), (w, h) = place, size
        paper = paint.Paper(w, h)
        put = lambda runs, k=1: [[((x * dots + x0) * k, y * dots + y0) for x, y in run] for run in runs]
        for pen, dark, runs in scene["lines"] if beside else ():
            white = dark < 0.02  # white paint covers what lies under it
            over = paint.Paper(w, h) if white else paper
            if pen is None:
                over.fill(put(runs), 1.0 if white else dark)
            else:
                for run in put(runs):
                    for p, q in zip(run, run[1:]):
                        # A screen shows no line that is thinner than a dot.
                        over.segment(p, q, max(pen * dots, 1.0) / 2, 1.0 if white else dark)
            if white:
                paper.ink = [a * (1 - min(1.0, b)) for a, b in zip(paper.ink, over.ink)]
        if not colour:
            for rings in scene["letters"]:
                paper.fill(put(rings))
            return paper.ink
        thirds = paint.Paper(3 * w, h)
        for rings in scene["letters"]:
            thirds.fill(put(rings, 3))
        out = []
        for y in range(h):
            row = [0.0] * 2 + thirds.ink[3 * w * y:3 * w * (y + 1)] + [0.0] * 2
            spread = [sum(map(float.__mul__, row[i:i + 5], COLOUR)) for i in range(3 * w)]
            out += [sum(map(float.__mul__, spread[i:i + 3], LUMA)) for i in range(0, 3 * w, 3)]
        return [max(a, b) for a, b in zip(paper.ink, out)]


def shot(scene, look, band, seed):
    """The picture of a dimension in a look, with a capital of `band` to `band` + 1 dots. The same seed gives the same one."""
    luck = random.Random(f"{seed}/{scene['scene']}/{name(look)}/{band}")
    return Shot(scene, look, band + luck.random(), luck)
