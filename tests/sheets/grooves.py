"""Two things that are cut out of a made-up part and are only round in part (#266): a slot with round ends, and a half round groove. Both run
from the front to the back, along y. School geometry: each is convex, so a ray is in it once at most. Original code, no packages.
"""

import math
from dataclasses import dataclass

from parts import Rod


def once(found):
    """From the first to the last of a few pieces that hang together."""
    found = [f for f in found if f]
    return (min(a for a, _ in found), max(b for _, b in found)) if found else None


def between(p, way, low, high):
    if abs(way) < 1e-12:
        return (-math.inf, math.inf) if low < p < high else None
    a, b = (low - p) / way, (high - p) / way
    return min(a, b), max(a, b)


def both(*some):
    if None in some:
        return None
    a, b = max(s[0] for s in some), min(s[1] for s in some)
    return (a, b) if b > a else None


def in_round(p, way, x, z, r):
    """Where a ray is inside of an endless round along y."""
    u, v = p[0] - x, p[2] - z
    a, b, c = way[0]**2 + way[2]**2, u * way[0] + v * way[2], u * u + v * v - r * r
    if a < 1e-12:
        return (-math.inf, math.inf) if c < 0 else None
    root = b * b - a * c
    return ((-b - math.sqrt(root)) / a, (-b + math.sqrt(root)) / a) if root > 0 else None


def turning(eye):
    """The two ways across y to where a round turns away from this eye: (x, z), or nothing for an eye that looks along y."""
    long = math.hypot(eye[0], eye[2])
    return [(s * eye[2] / long, -s * eye[0] / long) for s in (1, -1)] if long > 1e-9 else []


@dataclass(frozen=True)
class Slot:
    """`at`: its middle (x, z); `long`: from one end to the other, along x; `d`: how wide; it goes through, `deep` far."""
    at: tuple
    long: float
    d: float
    deep: float

    def ends(self):
        half = (self.long - self.d) / 2
        return self.at[0] - half, self.at[0] + half

    def rods(self):
        return [Rod(1, (x, self.at[1]), self.d, 0, self.deep) for x in self.ends()]

    def volume(self):
        return (math.pi / 4 * self.d**2 + (self.long - self.d) * self.d) * self.deep

    def middle(self):
        return self.at[0], self.deep / 2, self.at[1]

    def box(self):
        return [self.at[0] - self.long / 2, 0, self.at[1] - self.d / 2], [self.at[0] + self.long / 2, self.deep, self.at[1] + self.d / 2]

    def ray(self, p, way):
        (a, b), z, r = self.ends(), self.at[1], self.d / 2
        flat = both(between(p[0], way[0], a, b), between(p[2], way[2], z - r, z + r))
        return both(once([flat, in_round(p, way, a, z, r), in_round(p, way, b, z, r)]), between(p[1], way[1], 0, self.deep))

    def lines(self, eye):
        """Its straight edges, and where its round ends turn away from the eye."""
        (a, b), z, r = self.ends(), self.at[1], self.d / 2
        out = [((a, y, z + s * r), (b, y, z + s * r)) for y in (0, self.deep) for s in (1, -1)]
        turns = [(x + r * u, z + r * w) for u, w in turning(eye) for x, s in ((a, -1), (b, 1)) if s * u > -1e-9]
        return out + [((x, 0, up), (x, self.deep, up)) for x, up in turns]

    def arcs(self):
        """(middle, axis, radius, from, to) in degrees, as the front view shows them."""
        a, b = self.ends()
        return [((x, y, self.at[1]), 1, self.d / 2, start, start + 180) for y in (0, self.deep) for x, start in ((a, 90), (b, -90))]

    def outline(self):
        a, b = self.ends()
        turn = lambda x, start: [(x + self.d / 2 * math.cos(math.radians(start + 10 * i)), self.at[1] + self.d / 2 * math.sin(math.radians(start + 10 * i))) for i in range(19)]
        return turn(b, -90) + turn(a, 90)

    def walls(self, p):
        a, b = self.ends()
        x = min(b, max(a, p[0]))
        u, v = p[0] - x, p[2] - self.at[1]
        far = math.hypot(u, v) or 1
        return [(abs(far - self.d / 2), (u / far, 0, v / far), True)]


@dataclass(frozen=True)
class Groove:
    """The lower half of a round that lies along y, open at the top: `at`: the middle (x, z) of its round."""
    at: tuple
    d: float
    a: float
    b: float
    axis = 1

    def point(self, along):
        return self.at[0], along, self.at[1]

    def volume(self):
        return math.pi / 8 * self.d**2 * (self.b - self.a)

    def middle(self):
        return self.at[0], (self.a + self.b) / 2, self.at[1] - 2 * self.d / (3 * math.pi)

    def box(self):
        return [self.at[0] - self.d / 2, self.a, self.at[1] - self.d / 2], [self.at[0] + self.d / 2, self.b, self.at[1]]

    def ray(self, p, way):
        # It goes on a little above the part, so that nothing is left of the face over it.
        return both(in_round(p, way, *self.at, self.d / 2), between(p[2], way[2], -math.inf, self.at[1] + self.d / 100), between(p[1], way[1], self.a, self.b))

    def lines(self, eye):
        x, z, r = *self.at, self.d / 2
        out = [((x + s * r, self.a, z), (x + s * r, self.b, z)) for s in (1, -1)]
        return out + [((x + r * u, self.a, z + r * w), (x + r * u, self.b, z + r * w)) for u, w in turning(eye) if w < 1e-9]

    def arcs(self):
        return [((self.at[0], y, self.at[1]), 1, self.d / 2, 180, 360) for y in (self.a, self.b)]

    def outline(self):
        return [(self.at[0] + self.d / 2 * math.cos(math.radians(180 + 10 * i)), self.at[1] + self.d / 2 * math.sin(math.radians(180 + 10 * i))) for i in range(19)]

    def walls(self, p):
        u, v = p[0] - self.at[0], p[2] - self.at[1]
        far = math.hypot(u, v) or 1
        return [(abs(far - self.d / 2), (u / far, 0, v / far), v < 1e-6)]

