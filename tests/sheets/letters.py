"""Letters of our own for the made-up sheets (#266): each one as the strokes of a pen, plain as a plotter writes them, or uneven as by
hand. A sheet draws them as lines or as filled shapes, and font.py makes a font of them. Each letter was thought out on a grid here,
3 to 5 steps wide and 6 high; none is taken from a font. Original code, no packages.
"""

import functools
import math

from styles import Luck

DIA, DEEP, CBORE, PM, DEG = "\u00d8", "\u21a7", "\u2334", "\u00b1", "\u00b0"

ACROSS, UP = 0.1, 0.12  # one step of the grid, in sizes of the letter: capitals are 0.72 high, as in Helvetica
BESIDE, SPACE = 1.7, 3.4  # steps between two letters, and between two words


def bow(x, y, rx, ry, start, end):
    """A part of an ellipse around (x, y), from one angle to another."""
    n = max(4, math.ceil(abs(end - start) / 24))
    turns = [math.radians(start + (end - start) * i / n) for i in range(n + 1)]
    return [(x + rx * math.cos(a), y + ry * math.sin(a)) for a in turns]


def dot(y=0.0):
    return [(0, y), (0.5, y), (0.5, y + 0.45), (0, y + 0.45), (0, y)]


P = [(0, 0), (0, 6), (2.4, 6), *bow(2.4, 4.4, 1.7, 1.6, 90, -90), (0, 2.8)]
O = bow(2.3, 3, 2.3, 3, 90, 450)
GRID = {
    "A": [[(0, 0), (2.2, 6), (4.4, 0)], [(0.8, 2.1), (3.6, 2.1)]],
    "B": [[(0, 0), (0, 6), (2.4, 6), *bow(2.4, 4.6, 1.4, 1.4, 90, -90), (0, 3.2)], [(2.4, 3.2), *bow(2.4, 1.6, 1.7, 1.6, 90, -90), (0, 0)]],
    "C": [bow(2.2, 3, 2.2, 3, 45, 315)],
    "D": [[(0, 0), (0, 6), (1.6, 6), *bow(1.6, 3, 2.6, 3, 90, -90), (0, 0)]],
    "E": [[(3.6, 6), (0, 6), (0, 0), (3.6, 0)], [(0, 3.1), (2.8, 3.1)]],
    "F": [[(3.6, 6), (0, 6), (0, 0)], [(0, 3.1), (2.8, 3.1)]],
    "G": [[*bow(2.2, 3, 2.2, 3, 45, 350), (4.4, 2.7), (2.6, 2.7)]],
    "H": [[(0, 0), (0, 6)], [(4, 0), (4, 6)], [(0, 3.1), (4, 3.1)]],
    "I": [[(0.2, 0), (0.2, 6)]],
    "J": [[(3, 6), *bow(1.5, 1.6, 1.5, 1.6, 0, -170)]],
    "K": [[(0, 0), (0, 6)], [(4, 6), (0, 2.2)], [(1.3, 3.4), (4.1, 0)]],
    "L": [[(0, 6), (0, 0), (3.4, 0)]],
    "M": [[(0, 0), (0, 6), (2.4, 1.8), (4.8, 6), (4.8, 0)]],
    "N": [[(0, 0), (0, 6), (4.1, 0), (4.1, 6)]],
    "O": [O],
    "P": [P],
    "Q": [O, [(2.8, 1.5), (4.5, -0.4)]],
    "R": [P, [(2.2, 2.8), (4.1, 0)]],
    "S": [[*bow(2, 4.5, 1.9, 1.5, 30, 270), *bow(2, 1.5, 2, 1.5, 90, -150)]],
    "T": [[(0, 6), (4.2, 6)], [(2.1, 6), (2.1, 0)]],
    "U": [[(0, 6), *bow(2.1, 2, 2.1, 2, 180, 360), (4.2, 6)]],
    "V": [[(0, 6), (2.2, 0), (4.4, 6)]],
    "W": [[(0, 6), (1.4, 0), (2.9, 5), (4.4, 0), (5.8, 6)]],
    "X": [[(0, 0), (4.2, 6)], [(0, 6), (4.2, 0)]],
    "Y": [[(0, 6), (2.1, 3), (4.2, 6)], [(2.1, 3), (2.1, 0)]],
    "Z": [[(0, 6), (4, 6), (0, 0), (4, 0)]],
    "0": [bow(1.9, 3, 1.9, 3, 90, 450)],
    "1": [[(0.8, 4.8), (2.1, 6), (2.1, 0)]],
    "2": [[*bow(1.9, 4.3, 1.8, 1.7, 165, -30), (0, 0), (3.8, 0)]],
    "3": [[*bow(1.8, 4.55, 1.7, 1.45, 150, -90), *bow(1.8, 1.55, 1.95, 1.55, 90, -150)]],
    "4": [[(2.8, 0), (2.8, 6), (0, 1.8), (3.9, 1.8)]],
    "5": [[(3.4, 6), (0.5, 6), (0.2, 3.1), *bow(1.8, 1.95, 1.95, 1.95, 130, -150)]],
    "6": [[*bow(3.4, 2, 3.4, 4, 100, 180), *bow(1.9, 1.9, 1.9, 1.9, 180, 540)]],
    "7": [[(0, 6), (3.8, 6), (1.3, 0)]],
    "8": [bow(1.9, 4.5, 1.55, 1.5, 270, 630), bow(1.9, 1.5, 1.9, 1.5, 90, 450)],
    "9": [[*bow(0.4, 4, 3.4, 4, -80, 0), *bow(1.9, 4.1, 1.9, 1.9, 0, 360)]],
    ".": [dot()], ":": [dot(), dot(3.4)], ",": [[(0.5, 0.4), (0, -1)]],
    "-": [[(0, 2.8), (2, 2.8)]], "+": [[(0, 2.8), (3.6, 2.8)], [(1.8, 1), (1.8, 4.6)]], "/": [[(0, -0.4), (2.6, 6.4)]],
    "(": [bow(2.4, 3, 2.2, 4, 130, 230)], ")": [bow(-0.8, 3, 2.2, 4, 50, -50)],
    DIA: [bow(2.7, 3, 2.7, 2.6, 90, 450), [(0.8, -0.9), (4.6, 6.9)]],
    PM: [[(0, 3.6), (3.8, 3.6)], [(1.9, 1.7), (1.9, 5.5)], [(0, 0.3), (3.8, 0.3)]],
    DEG: [bow(1, 5, 1, 0.9, 90, 450)],
    DEEP: [[(0, 6), (5.6, 6)], [(2.8, 6), (2.8, 0)], [(1, 2.6), (2.8, 0), (4.6, 2.6)]],
    CBORE: [[(0, 4.6), (0, 0), (5.4, 0), (5.4, 4.6)]],
}
DIGITS = 3.8  # steps: all digits are as wide, so that numbers stand in columns
ALL = sorted(GRID)  # the order of the shapes in a font of them


def broad(c):
    """How far the next letter stands, in steps."""
    if c == " ":
        return SPACE
    return (DIGITS if c.isdigit() else max(x for stroke in GRID[c] for x, _ in stroke)) + BESIDE


@functools.lru_cache(maxsize=4096)
def strokes(c, hand=None):
    """(how far the next letter stands, the strokes of a letter as points), in sizes. `hand`: a number for each person who writes, or none
    for a plotter: then no letter is as upright, as high or as straight as the next one."""
    if c == " ":
        return SPACE * ACROSS, ()
    if hand is None:
        return broad(c) * ACROSS, tuple(tuple((x * ACROSS, y * UP) for x, y in stroke) for stroke in GRID[c])
    person, own = Luck(f"hand/{hand}"), Luck(f"hand/{hand}/{c}")
    lean, wide = math.tan(math.radians(person.between(-2, 14))), person.between(0.9, 1.12)
    lean += own.between(-0.1, 0.1)
    wide, high, drop = wide * own.between(0.88, 1.12), own.between(0.88, 1.08), own.between(-0.03, 0.03)
    out = []
    for stroke in GRID[c]:
        points = [stroke[0]]
        for (a, b), (x, y) in zip(stroke, stroke[1:]):
            long = math.hypot(x - a, y - b)
            if long > 1.5:  # a straight line by hand bends a little
                off = own.between(-0.08, 0.08)
                points += [(a + (x - a) * t - (y - b) * off * 4 * t * (1 - t), b + (y - b) * t + (x - a) * off * 4 * t * (1 - t)) for t in (0.25, 0.5, 0.75)]
            points.append((x, y))
        # Its ends go a little too far, or not far enough.
        points[-1] = tuple(n + own.between(-0.35, 0.35) for n in points[-1])
        out.append(tuple((x * ACROSS * wide + y * UP * high * lean, y * UP * high + drop) for x, y in points))
    return broad(c) * ACROSS * wide, tuple(out)


def shapes(c, hand, pen):
    """The same letter as a pen of this width leaves it, as filled outlines that lie over each other: one for each piece of a stroke."""
    out, half = [], pen / 2
    for stroke in strokes(c, hand)[1]:
        for (a, b), (x, y) in zip(stroke, stroke[1:]):
            way = math.atan2(y - b, x - a)
            ends = [(x, y, way + math.radians(t)) for t in (90, 45, 0, -45, -90)] + [(a, b, way + math.radians(t)) for t in (-90, -135, 180, 135, 90)]
            out.append([(u + half * math.cos(t), v + half * math.sin(t)) for u, v, t in ends])
    return out


def wide(words, hand=None):
    """How long words are, in sizes."""
    return sum(strokes(c, hand)[0] for c in words)
