"""The cases of the sign tests (#301): which sign, by which hand or font, at which size, with which trouble, through which door. And the
picture or the strokes of a case. A case names all that it follows from, so the same case is always the same picture. Original code.
"""

import random
import zlib

import by_shape
import faces
import hand
import paint
import signs

DPI = 300
SIZES = (1.0, 1.5, 2.0, 2.7, 3.5)  # mm, height of a capital
# The doors. "letters": a picture for the letter reader of scans; "symbol": a picture as the first cell of a tolerance frame; "strokes":
# the same as strokes; "beside" and "filled": a sign as strokes or as a filled shape at a number that is text; "words": a sign with its number.
OTHERS = ("diameter", "square", "counterbore", "countersink", "depth", "plus-minus", "times")  # no characteristic: the symbol door has to ask
AFTER = ("degree", "prime", "double-prime", "times", "common-zone", *(f"circled-{c}" for c in "MLSPFTUEI"))
BEFORE = ("diameter", "radius", "spherical-diameter", "spherical-radius", "controlled-radius", "square", "arc-length", "slope", "conical-taper",
          "counterbore", "spotface", "countersink", "depth", "plus-minus", "number-sign", "surface-any", "surface-cut", "surface-as-is", "old-finish-f",
          "old-triangle", "weld-fillet", "revision-triangle", "centre-line")
OF_STROKES = ("plain", "slanted", "unsteady", "out of proportion", "ends", "round corners")  # the troubles that strokes can have; the others are of ink
TEXTS = ("Ø.250", "R.06", "45°", "±.005", "2X", ".250", "1.375", "12,5", "Ø12", "SR.25", "(25)", "M6X1", "1/4-20", "25±.1", "⌴Ø.5", "⌵82°", "↧.25", "#10-32")
NAMES = {"Ø": "diameter", "°": "degree", "±": "plus-minus", ".": "point", ",": "comma", "⌴": "counterbore", "⌵": "countersink", "↧": "depth", "-": "minus", "#": "number-sign"}


def of(door, sign, by, way=0, trouble="plain", mm=None, turned=False, **more):
    return {"door": door, "sign": sign, "by": by, "way": way, "trouble": trouble, "mm": mm, "turned": turned, **more}


def title(c):
    """A fault says this: Ø in the narrow font at 1.5 mm."""
    where = f"by hand, way {c['way'] + 1}" if c["by"] == "hand" else f"in the font {c['by']}"
    size = f" at {c['mm']} mm" if c["mm"] else ""
    return f"{c['door']}: {c.get('text', c['sign'])} {where}{size}, {c['trouble']}{', on its side' if c['turned'] and c['trouble'] != 'turned' else ''}"


def line_of(text, way):
    """The strokes of a sign with its number, side by side."""
    out, at = [], 0.0
    for c in text:
        if c in "()/":
            shapes = {"(": ((signs.WIDE, signs.bow(0.32, 0.5, 0.3, 0.75, 130, 230)),), ")": ((signs.WIDE, signs.bow(0, 0.5, 0.3, 0.75, 50, -50)),), "/": ((signs.WIDE, [(0, -0.05), (0.4, 1.05)]),)}[c]
        else:
            shapes = signs.strokes(NAMES.get(c, c), way)
        xs = [x for _, points in shapes for x, _ in points]
        out += [(nib, [(x - min(xs) + at, y) for x, y in points]) for nib, points in shapes]
        at += max(xs) - min(xs) + 0.24
    return out


def in_font(face, text):
    """The same as filled shapes of a font; a sign that it lacks is drawn by our strokes."""
    out, at = [], 0.0
    for c in text:
        name = NAMES.get(c, c)
        if c in "()/":
            own = face not in faces.CAD and faces.font(face).has(c)
            contours = faces.set_in(face, c) if own else faces.widened(line_of(c, 0), faces.pen(face))
        else:
            contours = faces.shape(face, name)[0]
        xs = [x for k in contours for x, _ in k]
        out += [[(x - min(xs) + at, y) for x, y in k] for k in contours]
        at += max(xs) - min(xs) + 0.24
    return out


def printed(contours, words, mm, rough, turned):
    """Filled shapes as a picture: clean as a program paints it, or as a bad copy: soft, grey, with grain and specks."""
    luck = random.Random(words)
    cap = mm / 25.4 * DPI
    xs, ys = zip(*(p for c in contours for p in c))
    room = 0.7
    paper = paint.Paper(int((max(xs) - min(xs) + 2 * room) * cap) + 1, int((max(ys) - min(ys) + 2 * room) * cap) + 1)
    paper.fill([[((x - min(xs) + room) * cap, (max(ys) - y + room) * cap) for x, y in c] for c in contours])
    if rough:
        for _ in range(4):
            x, y = luck.uniform(0, paper.w), luck.uniform(0, paper.h)
            paper.segment((x, y), (x + 0.5, y), luck.uniform(0.3, 0.9), luck.uniform(0.4, 1))
        paper.soft()
        paper.soft()
    grey = paper.grey(luck, luck.uniform(205, 235), 60, 16, 0.35) if rough else paper.grey()
    w, h = paper.w, paper.h
    if turned:
        w, h, grey = paint.quarter(w, h, grey)
    return {"w": w, "h": h, "grey": grey, "cap": cap}


def picture(c):
    words, text = title(c), c.get("text")
    if c["by"] == "hand":
        if not text:
            return hand.picture(c["sign"], c["way"], c["trouble"], 1)
        return hand.on_paper(hand.by_hand(line_of(text, c["way"]), words, c["trouble"]), words, c["trouble"])
    contours = in_font(c["by"], text) if text else faces.shape(c["by"], c["sign"])[0]
    return printed(contours, words, c["mm"], c["trouble"] == "rough", c["turned"])


def strokes(c):
    if c["by"] == "hand":
        return hand.written(c["sign"], c["way"], c["trouble"], 1)
    return faces.strokes_in(c["by"], c["sign"])


def page(c):
    after = c["sign"] in AFTER
    if c["door"] == "filled":
        return by_shape.page(faces.shape(c["by"], c["sign"])[0], c["number"], c["mm"], c["turned"], filled=True, after=after)
    return by_shape.page(strokes(c), c["number"], c["mm"], c["turned"], after=after)


def door(name):
    return "symbol" if name in signs.CHARACTERISTICS else "letters"


def large():
    """All: a few ten thousand cases, for once a day."""
    ways = {name: len(all_ways) for name, all_ways in signs.ways().items()}
    drawn = [n for n in ways if n in faces.TEXT or len(n) == 1]
    for name in ways:
        for way in range(ways[name]):
            for trouble in hand.TROUBLES:
                yield of(door(name), name, "hand", way, trouble, turned=trouble == "turned")
        for face in faces.FACES:
            for mm in SIZES if name in drawn else (2.7,):
                for turned in (False, True) if name in drawn and name not in signs.CHARACTERISTICS else (False,):
                    for trouble in ("clean", "rough"):
                        yield of(door(name), name, face, 0, trouble, mm, turned)
    for name in (*signs.CHARACTERISTICS, *OTHERS):
        for way in range(ways[name]):
            for trouble in OF_STROKES:
                yield of("strokes", name, "hand", way, trouble)
                if name in OTHERS:
                    yield of("symbol", name, "hand", way, trouble)
        for face in faces.CAD:
            yield of("strokes", name, face)
    for name in (*BEFORE, *AFTER):
        for turned in (False, True):
            for way in range(ways[name]):
                for trouble in OF_STROKES:
                    yield of("beside", name, "hand", way, trouble, 3.5, turned, number="25")
            for mm in SIZES:
                for face in faces.CAD:
                    yield of("beside", name, face, 0, "clean", mm, turned, number="25")
                for face in faces.FONTS:
                    yield of("filled", name, face, 0, "clean", mm, turned, number="25")
    for text in TEXTS:
        for way in range(4):
            for trouble in hand.TROUBLES:
                yield of("words", text, "hand", way, trouble, turned=trouble == "turned", text=text)
        for face in faces.FACES:
            for mm in SIZES:
                for turned in (False, True):
                    for trouble in ("clean", "rough"):
                        yield of("words", text, face, 0, trouble, mm, turned, text=text)


def small():
    """A few of each, for each pull request: always the same ones, taken by a sum over their names."""
    kept = {}
    for c in large():
        by_whom = "hand" if c["by"] == "hand" else "font"
        kept.setdefault((c["door"], c["sign"], by_whom), []).append(c)
    for (kind, _, by_whom), cases in kept.items():
        cases.sort(key=lambda c: zlib.crc32(title(c).encode()))
        yield from cases[:3 if kind in ("beside", "strokes") else 1 if by_whom == "font" else 2]
        if by_whom == "hand":
            plain = next(c for c in cases if c["trouble"] == "plain")
            if plain not in cases[:3]:
                yield plain
