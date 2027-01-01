"""Writing by hand for the made-up sheets that look old (#266): no two signs are the same. Each sign has one to four shapes, each of a few
strokes that were thought out here on a grid 4 steps wide and 6 high. A person has favourite shapes, a slant and a pressure; each time a
sign is written its points move a little, its curve is drawn anew through them, and the pen presses in another way. Capitals and signs
only, as people lettered drawings. None is taken from a font or a drawing. Original code, no packages.
"""

import functools
import math
import re

from letters import ACROSS, DEG, DIA, PM, UP
from styles import Luck

FRACTION = re.compile(r"(\d+)/(\d+)")
LITTLE = 0.7  # how large the digits of a fraction are, in those beside them
SPACE = 3.4  # steps

# The shapes of each sign, the strokes of a shape between "|". A point with * is a corner; through the others runs a curve.
SHAPES = {
    "0": ["2.2,6 .8,5.3 .1,3 .7,.6 2,0 3.3,.8 3.8,3 3.2,5.4 1.8,6", "2.8,5.7 1.3,5.9 .3,4.1 .3,1.7 1.5,.1 3,.6 3.7,2.7 3.4,4.9 2.3,6.2", "1.6,5.9 .4,4.4 .2,1.8 1.3,.1 2.7,.4 3.4,2.2 3.2,4.8 2,6"],
    "1": ["1.5,6 1.4,0", "1.4,6.1 1.5,3 1.4,-.1", ".5,4.7 1.6,6* 1.5,0", ".3,4.9 1.5,6.1* 1.5,0"],
    "2": [".3,4.7 1.1,5.9 2.6,5.8 3.2,4.5 2.3,2.6 .1,.1* 3.8,.1", ".2,4.9 1.2,6 2.9,5.6 3,3.9 1.5,1.5 .3,.2 .5,.8 1.6,.5 2.8,0 3.9,.4", ".4,4.6 1.3,6 3,5.5 2.9,3.9 1.4,1.7 0,.1* 2,.3 3.9,0"],
    "3": [".3,5.1 1.5,6 3,5.3 2.7,3.8 1.4,3.2* 3,2.9 3.6,1.5 2.5,.1 1,0 .1,.9", ".3,6 3.4,5.9* 1.6,3.7* 3.2,3.2 3.6,1.5 2.3,0 .9,0 .1,.8", ".5,5.5 1.9,6.1 3.1,5 2.3,3.6 1.6,3.3 3.1,2.6 3.4,1.1 2,-.1 .2,.6"],
    "4": ["1.2,6 .2,2.1* 3.9,2.2|3,4.3 2.8,-.1", "3.9,1.8 .1,1.8* 2.8,6* 2.7,0", ".9,6 .3,2.5* 3.8,2.3|2.9,5.6 2.6,0", "2.6,6.1 .1,1.9* 4,1.9|2.8,6 2.7,0"],
    "5": [".9,6 .6,3.4* 1.8,3.9 3.3,3.1 3.4,1.2 2,0 .2,.5|.9,6 3.6,6.1", "3.5,6 .9,5.8* .5,3.3* 2.1,3.7 3.5,2.5 3.1,.7 1.6,0 .1,.7", "1.1,5.8 .5,3.5* 2.2,3.6 3.5,2.2 2.6,.3 .3,.2|1.2,5.8 3.8,6.3"],
    "6": ["3.1,5.9 1.2,4.4 .2,1.9 1,.2 2.6,.1 3.5,1.6 2.6,3 1.1,2.8 .3,1.6", "2.9,6.1 1.1,3.6 .2,1.5 1.4,0 3.1,.6 3.1,2.5 1.7,3 .5,1.9", "2.5,6 .8,4.2 .1,1.8 1.2,0 2.9,.4 3.2,2.2 1.8,3.2 .4,2.2"],
    "7": [".1,6 3.8,6* 1.4,0", ".1,5.1 .2,6* 3.8,5.9* 2.1,3 1.5,-.1", ".1,6 3.7,6* 1.5,0|1,3.1 3.4,3.2", "0,5.7 1.8,5.9 3.8,6* 2.4,3.4 1.7,0|1.2,2.8 3.6,3.2"],
    "8": ["3.2,5 2.1,6 .8,5.2 1.1,3.9 2.7,2.7 3.5,1.4 2.2,0 .5,.7 .7,2.2 2.5,3.7 3.3,5 2.8,5.7", "1.9,6 .7,5.3 .8,3.8 1.9,3.2 3,3.8 3.1,5.2 1.9,6|1.9,3.1 .4,2.2 .3,.7 1.9,0 3.5,.7 3.4,2.2 1.9,3.1", "2.7,5.7 1.3,6 .7,4.8 1.8,3.5 3.2,2.3 3,.6 1.5,0 .2,1.1 .9,2.7 2.7,4.1 2.9,5.5"],
    "9": ["3.3,5 2,6 .6,5.3 .4,3.7 1.6,2.9 2.9,3.7 3.4,5.4* 3,0", "3.3,4.7 2.2,6 .7,5.4 .4,3.8 1.6,3 3,3.9 3.4,5 3.4,2.6 2.4,.6 .8,.1", "3.1,5.3 1.7,6 .4,4.9 .8,3.2 2.3,3.3 3.3,5.2* 2.4,0"],
    "A": ["0,0 2.2,6* 4.2,0|.8,2 3.5,2.1", "0,0 2,6*|1.9,6 3.9,0|.6,1.8 3.6,2"],
    "B": [".2,6 .1,0|.1,6 2.6,5.9 3.2,4.6 2.3,3.3 .3,3.1* 2.8,3 3.7,1.6 2.7,.1 0,0"],
    "C": ["3.8,5 2.6,6.1 .9,5.3 .1,3 .8,.6 2.3,0 3.8,1", "3.5,5.3 2.1,6 .5,4.6 .2,2.2 1.3,.1 3.6,.6"],
    "D": [".2,6 .1,0|0,6 2.2,5.8 3.8,4.2 3.7,1.8 2.2,.1 -.1,0"],
    "E": [".2,6 .1,0* 3.4,0|.2,6 3.4,6|.2,3.2 2.7,3.2", "3.3,6 .3,6* .1,0* 3.3,.1|.2,3 2.6,3.2"],
    "F": [".2,6 .1,0|.2,6 3.5,6|.2,3.2 2.6,3.2"],
    "G": ["3.8,5.1 2.5,6.1 .8,5.2 .1,2.8 .9,.5 2.4,0 3.9,1 4,2.7* 2.5,2.7"],
    "H": [".2,6 .1,0|3.8,6 3.7,0|.2,3.1 3.8,3.2"],
    "I": ["1,6 .9,0"],
    "J": ["2.9,6 2.8,1.6 1.7,0 .3,.5 .1,1.6"],
    "K": [".2,6 .1,0|3.6,6 .2,2.4|1.4,3.6 3.8,0", ".2,6 .1,0|3.5,5.9 .3,2.8* 3.7,-.1"],
    "L": [".3,6 .1,0* 3.4,.1"],
    "M": ["0,0 .4,6* 2.4,1.4* 4.5,6* 4.8,0"],
    "N": ["0,0 .2,6* 3.7,0* 3.9,6"],
    "O": ["2.5,6 .9,5.3 .1,3 .9,.6 2.3,0 3.8,.9 4.3,3 3.6,5.4 2,6", "1.9,5.9 .4,4.4 .2,1.9 1.5,.1 3.2,.4 4.1,2.5 3.7,4.9 2.3,6.1"],
    "P": [".2,6 .1,0|0,6 2.7,5.9 3.5,4.5 2.6,3 .2,2.8"],
    "Q": ["2.5,6 .9,5.3 .1,3 .9,.6 2.3,0 3.8,.9 4.3,3 3.6,5.4 2,6|2.6,1.6 4.4,-.5"],
    "R": [".2,6 .1,0|0,6 2.6,5.9 3.4,4.6 2.5,3.1 .2,3|1.6,3 3.8,0", ".1,0 .2,6* 2.7,5.8 3.3,4.4 2,3.1 .6,2.9* 3.7,-.1"],
    "S": ["3.5,5.1 2.2,6.1 .6,5.3 .8,3.8 2.7,2.8 3.6,1.5 2.2,0 .1,.9", "3.2,5.5 1.6,6 .5,4.8 1.4,3.4 3,2.4 3.1,.8 1.6,0 0,.6"],
    "T": ["0,6 4,6.1|2,6 1.9,0", "0,5.8 3.9,6.2|2.1,6 1.7,0"],
    "U": [".1,6 .1,1.9 1.6,0 3.3,.6 3.8,2.3 3.9,6"],
    "V": ["0,6 2,0* 4,6.1"],
    "W": ["0,6 1.2,0* 2.7,4.6* 4.1,0* 5.5,6"],
    "X": ["0,0 3.9,6|.2,6 3.8,0"],
    "Y": ["0,6 2,3.1|4,6 1.6,0", "0,6 2,3* 2,0|2,3 4,6"],
    "Z": ["0,6 3.8,6* 0,0* 3.9,.1"],
    ".": [".3,.1 .6,.2"], ",": [".4,.4 0,-1"], ":": ["0,.5 .3,.6|0,3.6 .3,3.7"],
    "-": ["0,2.9 2,3"], "+": ["0,2.9 3.4,3|1.7,1.2 1.7,4.7"], "/": ["0,-.4 2.5,6.4"],
    "(": ["1.3,7 .1,3 1.2,-.9"], ")": ["0,7 1.2,3 .1,-.9"], "\"": [".3,6.8 .1,5.1|1.4,6.8 1.1,5.2", ".5,6.9 0,5.2|1.5,6.8 1,5"], "'": [".4,6.8 .1,5"],
    DIA: ["2.7,5.6 1,5 .2,3 1.1,.7 2.8,.4 4.3,1.6 4.5,3.7 3.3,5.4 2.4,5.7|.6,-.8 4.3,6.8"],
    PM: ["0,3.7 3.4,3.8|1.7,2 1.7,5.5|0,.4 3.4,.5"], DEG: ["1,6.2 .1,5.4 .8,4.5 1.6,5.3 .9,6.3"],
}


@functools.lru_cache(maxsize=None)
def grid(c):
    """The shapes of a sign: strokes of (x, y, is it a corner)."""
    point = lambda words: (*map(float, words.rstrip("*").split(",")), words.endswith("*"))
    return [[[point(p) for p in stroke.split()] for stroke in shape.split("|")] for shape in SHAPES[c]]


@functools.lru_cache(maxsize=256)
def person(hand):
    """How this person writes: the slant, how wide and how close, how much each sign differs, and which shape of a sign they like."""
    luck = Luck(f"writes/{hand}")
    return {"lean": math.tan(math.radians(luck.between(-3, 21))), "wide": luck.between(0.94, 1.2), "beside": luck.between(1.35, 2.0), "loose": luck.pick([0.14, 0.2, 0.27, 0.36]),
            "likes": {c: int(luck.chance.random() * len(some)) for c, some in SHAPES.items()}, "level": luck.pick([True, False]), "climbs": luck.between(-0.012, 0.02)}


def broad(c, who):
    if c == " ":
        return SPACE * ACROSS * who["wide"]
    most = max(x for shape in grid(c) for stroke in shape for x, _, _ in stroke)
    return (most + who["beside"] + (0.6 if c == "I" else 0)) * ACROSS * who["wide"]  # an I beside an N would be lost


def pieces(words):
    """Words and fractions, in their order: "2 3/4 DIA." gives "2", (3, 4), " DIA."."""
    out, at = [], 0
    for found in FRACTION.finditer(words):
        out += [words[at:found.start()].rstrip() if words[:found.start()].rstrip()[-1:].isdigit() else words[at:found.start()], (found[1], found[2])]
        at = found.end()
    return [p for p in (*out, words[at:]) if p]


def stacked(pair, who):
    """How wide a fraction is: with a level line its digits stand over each other, with a slanted one a little aside."""
    top, low = (sum(broad(c, who) for c in n) * LITTLE for n in pair)
    return max(top, low) + 0.18 if who["level"] else top + low + 0.16


def wide(words, hand):
    """The most that these words take, in sizes: each time they are written they take a little less."""
    who = person(hand)
    return sum(stacked(p, who) if isinstance(p, tuple) else sum(broad(c, who) for c in p) for p in pieces(words))


def reach(words, hand):
    """From where to where these words go, down and up from their line, in sizes: a fraction with a level line takes more."""
    return (-0.42, 1.12) if FRACTION.search(words) and person(hand)["level"] else (-0.24, 1.02)


def curve(points, steps=5):
    """A line through these points, round except at the corners (after Catmull and Rom)."""
    out = [points[0][:2]]
    for i in range(len(points) - 1):
        a, b = points[i], points[i + 1]
        before = a if i == 0 or a[2] else points[i - 1]
        after = b if i + 2 == len(points) or b[2] else points[i + 2]
        for n in range(1, steps + 1):
            t = n / steps
            out.append(tuple(0.5 * (2 * a[k] + (b[k] - before[k]) * t + (2 * before[k] - 5 * a[k] + 4 * b[k] - after[k]) * t * t + (3 * a[k] - before[k] - 3 * b[k] + after[k]) * t**3)
                             for k in (0, 1)))
    return out


def pressed(points, width, luck):
    """The width of the pen at each point: it lands, runs, and lifts."""
    first, last, swell, turn = luck.between(0.95, 1.3), luck.between(0.5, 0.95), luck.between(-0.18, 0.22), luck.between(0.25, 0.75)
    n = max(1, len(points) - 1)
    return [(x, y, width * (first + (last - first) * i / n + swell * math.sin(math.pi * min(1, i / n / (2 * turn))))) for i, (x, y) in enumerate(points)]


def sign(c, who, pen, luck, scale=1.0):
    """One sign as somebody writes it this time: its strokes as (x, y, width), in sizes, from its lower left corner."""
    some = grid(c)
    shape = some[who["likes"][c] if luck.chance.random() < 0.72 else int(luck.chance.random() * len(some))]
    small = c in ".,:'\""
    loose, turn = who["loose"] * (0.5 if small else 1), math.radians(luck.between(-4, 4))
    fat, high, drop, lean = luck.between(0.88, 1.04), luck.between(0.9, 1.08), luck.between(-0.28, 0.28), who["lean"] + luck.between(-0.07, 0.07)
    press = pen * luck.between(0.92, 1.08) * (luck.between(0.75, 1.35) if small else 1)
    out = []
    for stroke in shape:
        off = luck.between(-loose, loose), luck.between(-loose, loose)
        points = [(x + off[0] + luck.between(-loose, loose), y + off[1] + luck.between(-loose, loose), corner) for x, y, corner in stroke]
        line = curve(points) if len(points) > 2 else bent(points, luck)
        if len(stroke) > 6 and not any(corner for _, _, corner in stroke) and luck.chance.random() < 0.5:  # it does not close
            line = line[:-int(luck.between(1, 4))]
        place = lambda x, y: ((x * fat - (y - 3) * math.sin(turn)) * ACROSS * who["wide"] + y * UP * lean, (y * high + (x - 2) * math.sin(turn) + drop) * UP)
        out.append(pressed([tuple(scale * n for n in place(*p)) for p in line], press, luck))
    return out


def bent(points, luck):
    """A straight stroke of a hand is not quite straight."""
    (a, b, _), (x, y, _) = points
    off = luck.between(-0.07, 0.07)
    return [(a + (x - a) * t - (y - b) * off * 4 * t * (1 - t), b + (y - b) * t + (x - a) * off * 4 * t * (1 - t)) for t in (0, 0.25, 0.5, 0.75, 1)]


def write(words, hand, pen, luck):
    """All strokes of these words as (x, y, width), in sizes: from the left end of their line, and no wider than wide() says."""
    who, u, out, pen = person(hand), 0.0, [], pen * luck.between(0.86, 1.16)

    def put(strokes, x, y):
        out.extend([(a + x, b + y + (a + x) * who["climbs"], w) for a, b, w in stroke] for stroke in strokes)

    def run(some, x, y, scale=1.0):
        x += y * who["lean"]  # one line of the slant for both parts of a fraction
        for c in some:
            if c != " ":
                put(sign(c, who, pen * (0.86 if scale < 1 else 1), luck, scale), x, y)
            x += broad(c, who) * scale * luck.between(0.86, 1)
        return x

    for piece in pieces(words):
        if not isinstance(piece, tuple):
            u = run(piece, u, 0)
            continue
        top, low = (sum(broad(c, who) for c in n) * LITTLE for n in piece)
        u += 0.06
        lift, sink = luck.between(0.4, 0.46), luck.between(-0.13, -0.07)
        if who["level"]:
            both, middle = max(top, low), 0.34
            run(piece[0], u + 0.04 + (both - top) / 2, lift + 0.07, LITTLE)
            run(piece[1], u + 0.04 + (both - low) / 2, sink - 0.24, LITTLE)
            bar = [(u, middle + luck.between(-0.02, 0.02), 0), (u + both, middle + luck.between(-0.02, 0.04), 0)]
            u += both + 0.12
        else:
            run(piece[0], u, lift, LITTLE)
            x = u + top - 0.02
            run(piece[1], x + 0.12, sink, LITTLE)
            bar = [(x - 0.1 + luck.between(-0.03, 0.03), -0.1, 0), (x + 0.2 + luck.between(-0.03, 0.05), luck.between(0.74, 0.86), 0)]
            u += top + low + 0.1
        out.append(pressed(bent(bar, luck), pen * 0.85, luck))
    return out
