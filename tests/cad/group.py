"""Which letters of a sheet are one dimension (issue #47): by place, size and direction. The text of the PDF is what it says.

Letters in one direction, on one line and about as high are a row, when no line was painted between them: a program writes a text in
one go, and two sizes that touch each other have their arrows painted in between. What stands in the title block or in the border is
left out by its place, and so are notes of more than one row and each text that is no size and no note of a hole. Where a neighbour is
so near that it could belong to the text or not, the text is left out too, and counted.

Provenance: original code, no packages.
"""

import collections
import dataclasses
import math
import re

# What a program writes for a sign, and the sign that is painted there. Each sign of each font was looked at in a picture: README.md.
SIGNS = {"\t": " ", "\u00a0": " ", "⌀": "Ø", "∅": "Ø", "º": "°", "−": "-", "×": "x"}

NUMBER = r"(?:\d+(?:[.,]\d+)?|[.,]\d+)"
LIMIT = rf"[+-]?{NUMBER}°?|±{NUMBER}°?"
SIZE = rf"(?:(?:SØ|SR|CR|Ø|R|M|C|□) ?)?{NUMBER}(?:°|\"| ?in| ?mm)?"
BEHIND = r"(?: (?:THRU(?: ALL)?|EQ SP|B\.C\.|DEEP))*"
ROW = re.compile(rf"(?:\(?\d+ ?[xX] ?)?(?:ON )?{SIZE}(?: ?[xX] ?{SIZE})?(?: ?±{NUMBER}°?)?(?: ?[↧⌴⌵] ?{SIZE})*{BEHIND}\)?")
# The words of the title blocks of the four programs. Where they stand is the title block.
TITLE = re.compile(
    r"TITLE:?|DRAWING N(O\.|UMBER:?)|DWG NO\.?|MATERIAL|MASS|WEIGHT|SCALE:?|REV(\.|ISION:?)?|SHEET:?|SIZE|CODE|DRAWN( BY)?|CHECKED|APPROVED( BY:?)?|CREATED BY:?|DATE( OF ISSUE)?|ISSUE DATE:?|"
    r"PART NO\.|UNITS|PROJECTION(: .*)?|PROJECT|FINISH|MADE WITH|MITCAD|OWNER:?|LANGUAGE:?|DOCUMENT (TYPE:?|STATUS)|PART MATERIAL:?|GENERAL TOLERANCES:?|DEPT\.|TECHNICAL REFERENCE", re.I)
FRAME = 0.075   # so near to the edge of the sheet, in parts of it, stand the lines of its border
ROOM = 0.08    # a gap from this part of an em on is a blank
TOGETHER = 0.9  # wider than this part of an em is no gap within a text
APART = 1.5    # a text so near on the same line, in parts of an em, could belong to it


@dataclasses.dataclass
class Text:
    letters: list
    says: str
    way: float
    size: float
    box: tuple = None  # left, low, right, top of its ink on the page, in points, y up
    why: str = ""      # why it is no cutting; empty: it is one


def inked(letters):
    points = [p for l in letters for ring in l.rings for p in ring]
    if not points:
        return None
    xs, ys = zip(*points)
    return min(xs), min(ys), max(xs), max(ys)


def along(way, p):
    """A place in the direction of a row, and across it (up is more)."""
    a = math.radians(way)
    return p[0] * math.cos(a) + p[1] * math.sin(a), p[1] * math.cos(a) - p[0] * math.sin(a)


def turned(a, b):
    """The angle between two directions, 0 to 180."""
    return abs((a - b + 180) % 360 - 180)


def said(row):
    out, before = "", None
    for l in row:
        here = along(l.way, l.at)[0]
        sign = "".join(SIGNS.get(c, c) for c in l.says)
        if before is not None and here - before > ROOM * l.size:
            out += " "
        out += sign
        before = along(l.way, l.end)[0]
    return " ".join(out.split())


def rows(letters):
    """The letters that follow each other on one line, in the order in which they are read."""
    left = sorted(letters, key=lambda l: (round(l.way), along(l.way, l.at)[0]))
    open_rows = []
    for l in left:
        here, up = along(l.way, l.at)
        best = None
        for row in open_rows:
            last = row[-1]
            if l.drawn != last.drawn or turned(last.way, l.way) > 1 or not 0.7 < l.size / last.size < 1.43:
                continue
            end, line = along(l.way, last.end)
            size = max(l.size, last.size)
            if abs(line - up) < 0.12 * size and -0.25 * size < here - end < TOGETHER * size:
                best = row if best is None or end > along(l.way, best[-1].end)[0] else best
        if best is None:
            open_rows.append([l])
        else:
            best.append(l)
    return [row for row in (trimmed(r) for r in open_rows) if row]


def trimmed(row):
    """Without the blanks at its ends."""
    full = [i for i, l in enumerate(row) if l.rings]
    return row[full[0]:full[-1] + 1] if full else []


def frame(sheet):
    """(left, low, right, top) of the innermost border."""
    w, h = sheet.width, sheet.height
    sides = [0.0, 0.0, w, h]
    for line in sheet.lines:
        if line.dark < 0.5:
            continue
        for (a, b), (c, d) in zip(line.points, line.points[1:]):
            if abs(b - d) < 0.1 and abs(a - c) > 0.6 * w:
                if b < FRAME * h:
                    sides[1] = max(sides[1], b)
                elif b > (1 - FRAME) * h:
                    sides[3] = min(sides[3], b)
            elif abs(a - c) < 0.1 and abs(b - d) > 0.6 * h:
                if a < FRAME * w:
                    sides[0] = max(sides[0], a)
                elif a > (1 - FRAME) * w:
                    sides[2] = min(sides[2], a)
    return sides


def within(box, area, room=0.0):
    x, y = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
    return area[0] - room < x < area[2] + room and area[1] - room < y < area[3] + room


def texts(sheet):
    """All texts of a sheet; those with an empty `why` are its dimensions."""
    found = [Text(row, said(row), row[0].way, max(l.size for l in row), inked(row)) for row in rows(sheet.letters)]
    names = [t.box for t in found if TITLE.fullmatch(t.says)]
    block = [f(b[i] for b in names) for i, f in enumerate((min, min, max, max))] if names else None
    inner = frame(sheet)
    for t in found:
        if not within(t.box, inner):
            t.why = "border"
        elif block and within(t.box, block, 1.6 * t.size):
            t.why = "title block"
    left = [t for t in found if not t.why]
    for t in left:
        for o in left:
            if o is not t and not t.why:
                t.why = beside(t, o, sheet.lines)
    for t in left:
        if not t.why or t.why.startswith("not sure"):
            if not ROW.fullmatch(t.says):
                t.why = "no dimension"
    return found


def parted(t, o, lines):
    """Does a line run between two rows, as a dimension line does under its size?"""
    a, b = (sorted(along(t.way, p)[0] for p in ((x.letters[0].at), (x.letters[-1].end))) for x in (t, o))
    low, high = sorted(along(t.way, x.letters[0].at)[1] for x in (t, o))
    first, last = max(a[0], b[0]), min(a[1], b[1])
    for line in lines:
        if line.dark < 0.5 or line.pen is None:
            continue
        for p, q in zip(line.points, line.points[1:]):
            (x, y), (u, v) = along(t.way, p), along(t.way, q)
            if abs(y - v) < 0.1 and low - 0.3 * t.size < y < high and min(x, u) <= first + 0.5 * t.size and max(x, u) >= last - 0.5 * t.size:
                return True
    return False


def beside(t, o, lines):
    """Could `o` belong to `t`?"""
    size = max(t.size, o.size)
    if turned(t.way, o.way) > 1:
        return ""
    ends = [along(t.way, p)[0] for p in (t.letters[0].at, t.letters[-1].end, o.letters[0].at, o.letters[-1].end)]
    up = along(t.way, o.letters[0].at)[1] - along(t.way, t.letters[0].at)[1]
    apart = max(ends[2] - ends[1], ends[0] - ends[3])
    if abs(up) < 0.5 * size and apart < APART * size:
        return "not sure: a text close beside it"
    if 0 < abs(up) < 1.8 * size and apart < 0.5 * size and not parted(t, o, lines):
        return "a row of a text of more rows"
    return ""


def count(sheets):
    """{(why, what it says)}: how often."""
    out = collections.Counter()
    for sheet in sheets:
        for t in texts(sheet):
            out[t.why, t.says] += 1
    return out
