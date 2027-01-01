"""What a sheet does with a view to show more in less room (#266): a section with its hatching and the line that says where it is cut, a detail
that shows a small place larger, and a view that is broken because the part is long. Which part can have which of them follows from its data.
Drawn as anybody sees it on published sheets and in schoolbooks. Original code, no packages.
"""

import math

import ruler
from drawn import View
from paper import CAP, apart
from parts import Long
from solid import VIEWS, dot, hatching, span, view
from styles import Luck

LETTERS = "ABCDEFGH"


def plane(part, name):
    """How far towards the eye the cut of this view lies, or none when the view is not cut."""
    if not part.section or part.section[0] != ("side" if name in ("left", "right") else name):
        return None
    axis = 1 if name == "front" else 0
    return part.section[1] * VIEWS[name][0][axis]


class Cut(View):
    """A view of what is left when all before a plane is taken away: `at`, how far the plane lies towards the eye."""

    def __init__(self, s, part, name, asked, k, at, letter):
        super().__init__(s, part, name, asked, k, at)
        self.at, self.letter = at, letter

    def has(self, rod):
        eye = VIEWS[self.name][0]
        return min(dot(p, eye) for p in rod.box()) < self.at - 1e-9

    def draw(self):
        super().draw()
        s, look, box = self.s, self.look, self.box()
        s.ink(look["ink"])
        slope = look["hatch_turn"]
        for a, b in self.uneven(slope) if look["ruled"] else hatching(self.part, self.name, self.at, look["hatch"] / self.k, slope):
            if look["ruled"]:
                s.ribbon(ruler.line(self.on(a), self.on(b), look["thin"], 0.7 * look["ruled"], s.luck, free=True))
                continue
            s.line(*self.on(a), *self.on(b), look["thin"])
        s.ink((0, 0, 0))
        caption(s, (box[0] + box[2]) / 2, s.reach[1] - 8, [f"SECTION {self.letter}-{self.letter}"])


    def uneven(self, slope):
        """Hatching by eye: one line for each step of six, or five, or eight, of a finer one."""
        step, turn = self.look["hatch"] * 1.1 / self.k / 6, math.radians(slope)
        rows = {}
        for a, b in hatching(self.part, self.name, self.at, step, slope):
            rows.setdefault(round((a[1] * math.cos(turn) - a[0] * math.sin(turn)) / step), []).append((a, b))
        luck, last = Luck(f"{self.look['sheet']}/hatching"), -math.inf
        for i in sorted(rows):
            if i >= last:
                yield from rows[i]
                last = i + int(luck.between(4, 8.99))


def caption(s, x, top, lines):
    """Words below a view, around the middle x."""
    size = 1.1 * s.look["size"]
    for i, words in enumerate(lines):
        put = s.put(x - s.wide(words, size) / 2, top - (CAP + i * 1.4) * size, words, size)
        s.is_other("caption", put, words)


def trace(seen, cut, letter):
    """Where the other view `cut` is cut, on the view `seen`: a thick line at both sides of it, arrows the way the eye looks, and a letter."""
    s, look, box = seen.s, seen.look, seen.box()
    eye, _, _ = VIEWS[cut.name]
    _, right, up = VIEWS[seen.name]
    axis = 1 if cut.name == "front" else 0
    at = seen.flat(tuple(cut.at * eye[axis] if k == axis else 0 for k in range(3)))
    way = -dot(eye, right), -dot(eye, up)
    level = abs(way[1]) > 0.5  # the line runs level on this view
    on = lambda u, v: (u, v) if level else (v, u)
    low, high, line = (box[0], box[2], at[1]) if level else (box[1], box[3], at[0])
    sign, thick, size = way[1] if level else way[0], 1.3 * look["thick"], 1.2 * look["size"]
    s.ink(look["ink"])
    if look["cut_across"]:
        s.line(*on(low - 4, line), *on(high + 4, line), look["thick"] * 0.8, "16 3 4 3 4 3")
    for end, out in ((low, -1), (high, 1)):
        near, far, tip = end + out * 7, end + out * 17, line + sign * 17
        s.line(*on(near, line), *on(far, line), thick)
        s.line(*on(far, line), *on(far, tip - sign * 0.8 * look["arrow"]), thick)
        s.tip(*on(far, tip), math.degrees(math.atan2(way[1], way[0])), "fill")
        x, y = on(far, tip + sign * (0.5 * size + 3))
        put = s.put(x - s.wide(letter, size) / 2, y - CAP / 2 * size, letter, size)
        s.is_other("section letter", put, letter)
    s.ink((0, 0, 0))


class Broken(View):
    """A view with a piece taken out of its length, from `gone[0]` to `gone[1]` along x: its sizes stay those of the whole part."""

    ROOM = 7  # points between the two ends

    def __init__(self, s, part, name, asked, k, gone):
        self.gone = None
        super().__init__(s, part, name, asked, k)
        self.gone = gone
        self.size = self.size[0] - (gone[1] - gone[0]) + self.ROOM / k, self.size[1]

    def on(self, p):
        a, b = self.gone
        u = p[0] if p[0] <= a else a if p[0] < b else p[0] - (b - a) + self.ROOM / self.k
        return super().on((u, p[1]))

    def pieces(self, a, b):
        a, b = sorted((a, b))
        low, high = self.gone
        if a[0] <= low and b[0] >= high:
            return [(a, (low, a[1])), ((high, b[1]), b)]
        return [(a, b)]

    def is_broken(self, one):
        a, b = sorted(p[0] for p in (one.a, one.b))
        return one.side in ("below", "above") and a <= self.gone[0] and b >= self.gone[1]

    def draw(self):
        super().draw()
        s, look = self.s, self.look
        across = [a[1] for a, b, _ in self.lines if min(a[0], b[0]) <= self.gone[0] and max(a[0], b[0]) >= self.gone[1]]
        low, high = min(across), max(across)
        for n in self.gone:
            (x, bottom), (_, top) = self.on((n, low)), self.on((n, high))
            long, steps = top - bottom, 24
            if look["break"] == "wave":
                points = [(x + 2.2 * math.sin(2 * math.pi * i / steps) * (1 if long < 60 else 1.4), bottom + long * i / steps) for i in range(steps + 1)]
            else:
                points = [(x, bottom - 4), *((x + dx, bottom + long * t) for t, dx in ((0.42, 0), (0.47, -3), (0.53, 3), (0.58, 0))), (x, top + 4)]
            s.path(points, look["thin"] * (1.5 if look["break"] == "wave" else 1))


def broken(part):
    """The piece of the length that can be taken out, or none: nothing ends or is measured there, and no round is cut."""
    taken, rounds = set(), []
    for name in {"front", *part.views} & {"front", "above"}:
        lines, rings = view(part, name)
        taken |= {p[0] for a, b, _ in lines for p in (a, b)}
        rounds += [(c[0] - r, c[0] + r) for c, r, *_ in rings]
    taken |= {p[0] for one in part.sizes if isinstance(one, Long) and one.view != "side" for p in (one.a, one.b)}
    taken |= {n for ends in rounds for n in ends}
    places = sorted(taken)
    a, b = max(((a, b) for a, b in zip(places, places[1:]) if not any(u < (a + b) / 2 < v for u, v in rounds)), key=lambda p: p[1] - p[0], default=(0, 0))
    if b - a < 0.28 * part.box()[1][0]:
        return None
    return a + 0.25 * (b - a), b - 0.25 * (b - a)


class Detail(View):
    """A small place of the view `whole`, `times` as large in a circle, with the size that has no room there."""

    def __init__(self, s, part, whole, one, times, letter, scale):
        super().__init__(s, part, whole.name, [one], whole.k * times)
        self.times, self.letter, self.scale = times, letter, scale
        self.middle, self.r = place(part, whole.name, one)
        self.low = self.middle[0] - self.r, self.middle[1] - self.r
        self.size = 2 * self.r, 2 * self.r
        self.lines = [(*c, there) for a, b, there in self.lines if (c := clipped(a, b, self.middle, self.r))]

    def label(self):
        return {"name": "detail", "of": self.name, "times": self.times}

    def centres(self):
        x, y = self.on(self.middle)
        self.s.ring(x, y, self.r * self.k, self.look["thin"])

    def draw(self):
        super().draw()
        box = self.box()
        caption(self.s, (box[0] + box[2]) / 2, self.s.reach[1] - 8, [f"DETAIL {self.letter}", f"SCALE {self.scale}"])

    def mark(self, whole):
        """The circle on the whole view, and its letter beside it where nothing else stands."""
        s, look, size = whole.s, self.look, 1.2 * self.look["size"]
        (x, y), r = whole.on(self.middle), self.r * whole.k
        s.ink(look["ink_sizes"])
        s.ring(x, y, r, look["thin"])
        full = [one["box"] for one in s.labels["sizes"] + s.labels["views"]]
        half = s.wide(self.letter, size) / 2, CAP / 2 * size
        for turn in range(45, 405, 15):
            for far in (r + 9, r + 18, r + 30, r + 45):
                u, v = x + far * math.cos(math.radians(turn)), y + far * math.sin(math.radians(turn))
                box = s.box_down((u - half[0] - 3, v - half[1] - 3, u + half[0] + 3, v + half[1] + 3))
                if all(apart(box, other) for other in full):
                    put = s.put(u - half[0], v - half[1], self.letter, size)
                    s.is_other("detail letter", put, self.letter)
                    s.ink((0, 0, 0))
                    return True
        return False


def place(part, name, one):
    """Around which point of the view a detail stands, and how far it reaches."""
    _, right, up = VIEWS[name]
    a, b = ((dot(p, right), dot(p, up)) for p in (one.a, one.b))
    # Around the edge of the part on the side of the size, so that its corners are in the circle.
    level = one.side in ("below", "above")
    ends = [p for u, v, _ in view(part, name)[0] for p in (u, v)]
    edge = (min if one.side in ("below", "left") else max)(p[1 if level else 0] for p in ends)
    middle = ((a[0] + b[0]) / 2, edge) if level else (edge, (a[1] + b[1]) / 2)
    return middle, 0.95 * abs(a[0] - b[0] if level else a[1] - b[1])


def small_size(part):
    """The size that a detail shows larger, or none: the shortest one between two edges, in a view without a round."""
    found = []
    for one in part.sizes:
        if isinstance(one, Long) and not one.round:
            middles = any(math.dist(p, rod.point(p[rod.axis])) < 1e-9 for rod in part.cuts if hasattr(rod, "axis") for p in (one.a, one.b))
            long = max(abs(a - b) for a, b in zip(one.a, one.b))
            if not middles and long < 0.3 * span(part) and not view(part, {"side": "right"}.get(one.view, one.view))[1]:
                found.append((long, one))
    return min(found, key=lambda f: f[0])[1] if found else None


def clipped(a, b, middle, r):
    """What of a line lies in a circle, or none."""
    way = b[0] - a[0], b[1] - a[1]
    from_middle = a[0] - middle[0], a[1] - middle[1]
    p, q, c = way[0]**2 + way[1]**2, way[0] * from_middle[0] + way[1] * from_middle[1], from_middle[0]**2 + from_middle[1]**2 - r * r
    root = q * q - p * c
    if root <= 0:
        return None
    s, t = max(0, (-q - math.sqrt(root)) / p), min(1, (-q + math.sqrt(root)) / p)
    return ((a[0] + s * way[0], a[1] + s * way[1]), (a[0] + t * way[0], a[1] + t * way[1])) if t - s > 1e-6 else None
