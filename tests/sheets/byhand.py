"""The sizes of a view as somebody writes them by hand (#266): none is as large, as level or at the same place of its line as the next one, a
hole has its notes in uneven rows, and an old number can be crossed out with the new one beside it. drawn.py asks here at each size; on
sheets that are not by hand all of it changes nothing. Original code, no packages.
"""

import dataclasses
import math

import script
import wording
from paper import CAP, around
from styles import Luck


def crossed(part, look, luck):
    """The part with one size or two that somebody changed, and what the truth says of them. The size that counts is the one of the part."""
    may = [i for i, one in enumerate(part.sizes) if not getattr(one, "wide", None) and not getattr(one, "deep", False)]
    sizes, said = list(part.sizes), []
    for letter in "AB"[:luck.pick([1, 1, 2])]:
        i = may.pop(int(luck.chance.random() * len(may)))
        value, what = measured(sizes[i], part)
        # A number that this sheet can write: in 16ths where it has fractions, else with no more than three digits behind the point.
        as_fraction = look["fractions"] and value * 64 % 1 == 0
        step = luck.pick([1, 2, 3]) if part.unit == "mm" else luck.pick([0.0625, 0.125, 0.25] if as_fraction else [0.03, 0.05, 0.125])
        old = round(value + (step if value <= 3 * step else luck.pick([1, -1]) * step), 6)
        sizes[i] = dataclasses.replace(sizes[i], old=(old, letter))
        said.append({"what": what, "was": old, "is": value, "mark": letter})
    return dataclasses.replace(part, sizes=tuple(sizes)), said


def measured(one, part):
    """The value of a size, in the unit of the part, and what it is."""
    if hasattr(one, "rod"):
        half = hasattr(one.rod, "outline")
        return (one.rod.d / 2, "radius") if half else (one.rod.d, "diameter")
    axis = (1 if one.view == "side" else 0) if one.side in ("below", "above") else (1 if one.view == "above" else 2)
    return round(abs(one.a[axis] - one.b[axis]), 6), "diameter" if one.round else "length"


class Handwork:
    """What a View has more, for a sheet by hand."""

    def luck(self, one, what):
        """What is by chance at this size: the same each time that the view is drawn."""
        return Luck(f"{self.look['sheet']}/{self.name}/{self.asked.index(one)}/{what}")

    def size_of(self, one):
        return self.look["size"] * (self.luck(one, "size").between(0.9, 1.1) if self.look["by_hand"] else 1)

    def slide(self, one, room):
        """How far from the middle of its line the words stand."""
        return self.luck(one, "slide").between(-0.3, 0.3) * min(room, 60) if self.look["by_hand"] else 0

    def has_arrow(self, one, end, way):
        """If the next size in the same row has its own arrow at this end already: nobody draws it twice, right through the next number."""
        row = [o for o in self.asked if self.look["by_hand"] and o is not one and hasattr(o, "side") and (o.side, o.row) == (one.side, one.row)]
        return any(spare >= 0 and abs((a if way > 0 else b) - end) < 0.01 for a, b, spare in map(self.along, row))

    def lift(self, one, words):
        """How much higher over its line: a fraction with a level line goes farther down."""
        if not self.look["by_hand"]:
            return 0
        return self.luck(one, "lift").between(0, 2.5) - (script.reach(words, self.look["hand"])[0] + 0.24) * self.size_of(one)

    def second(self):
        """Somebody else made the change."""
        return f"{self.look['hand']}/second"

    def takes(self, one, words):
        """How long the words are, with an old number that is crossed out before them, and the triangle of the change behind them."""
        s, size = self.s, self.size_of(one)
        if not one.old:
            return s.wide(words, size)
        return s.wide(self.before(one), size) + 0.5 * size + script.wide(words, self.second()) * size + 2 * size

    def before(self, one):
        """The old number, as it stood there."""
        return wording.number(one.old[0], self.part.unit, self.look, self.luck(one, "words"))

    def write(self, one, x, y, words, turn=0):
        """Puts the words of a size: (the box around them, their turn, the old number that is crossed out, if there is one)."""
        s, size = self.s, self.size_of(one)
        if not self.look["by_hand"]:
            return s.put(x, y, words, turn=turn), turn, None
        luck, half = self.luck(one, "write"), self.takes(one, words) / 2
        lean = luck.between(-1, 1) * min(2.5, math.degrees(2 / half))
        a, b = math.radians(turn), math.radians(turn + lean)
        # Turned around the middle of the words.
        x, y = x + half * (math.cos(a) - math.cos(b)), y + half * (math.sin(a) - math.sin(b))
        on = lambda n, up=0: (x + n * math.cos(b) - up * math.sin(b), y + n * math.sin(b) + up * math.cos(b))
        turn = round(turn + lean, 1)
        if not one.old:
            return s.put(x, y, words, size, turn), turn, None
        old = self.before(one)
        gone, long = s.put(x, y, old, size, turn), s.wide(old, size)
        for up in luck.pick([(0.3,), (0.22, 0.46), (0.44, 0.24)]):  # one line or two, and never so that nobody can read it
            tilt = luck.between(-0.16, 0.16)
            s.ribbon([[(*on(-0.12 * size, (up - tilt) * size), 0.8), (*on(long / 2, (up + luck.between(-0.05, 0.05)) * size), 1.2), (*on(long, (up + tilt) * size), 0.7)]])
        s.hand = self.second()
        put = s.put(*on(long + 0.5 * size), words, size, turn)
        s.hand = self.look["hand"]
        self.triangle(one.old[1], on(2 * half - 0.8 * size, 0.36 * size), size)
        return put, turn, {"text": old, "value": one.old[0], "box": s.box_down(gone)}

    def triangle(self, letter, middle, size):
        """The mark of a change, with its letter."""
        s, (x, y), a = self.s, middle, 1.5 * size
        s.path([(x - 0.5 * a, y - 0.38 * a), (x + 0.5 * a, y - 0.38 * a), (x, y + 0.5 * a)], 0.8, close=True)
        s.put(x - s.wide(letter, 0.6 * size) / 2, y - 0.42 * size, letter, 0.6 * size)
        s.is_other("small symbol", (x - a / 2, y - 0.4 * a, x + a / 2, y + 0.52 * a), letter, "revision")

    def hole(self, one, rows, nth, half):
        """The notes at a leader, in rows that do not begin below each other."""
        s, look, luck = self.s, self.look, self.luck(one, "rows")
        found = wording.hole(one, self.part.unit, look, self.luck(one, "words"), half)
        lines = [(words, i) for i, (said, *_) in enumerate(found) for words in said]
        size = self.size_of(one)
        end, sign = self.leader(one, rows, nth, half, len(lines)), 1 if one.way == "right" else -1
        long = [self.takes(one, words) if n == 0 else s.wide(words, size) for n, (words, _) in enumerate(lines)]
        (x, y), left = self.flat(one.rod.point(one.rod.a)), end[0] + 3 if sign > 0 else end[0] - 3 - max(long)
        v, boxes, notes = end[1] - CAP / 2 * size, {}, {}
        for n, (words, i) in enumerate(lines):
            u = left + (0 if n == 0 else luck.between(-0.1, 1.2) * size)
            if sign < 0:  # the first row ends at the line
                u = left + max(long) - long[n] - (0 if n == 0 else luck.between(0, 1.2) * size)
            if n == 0:
                put, _, notes = self.write(one, u, v, words)
            else:
                put = s.put(u, v, words, size)
            boxes[i] = around(boxes[i], put) if i in boxes else put
            below, _ = script.reach(words, s.hand)
            _, above = script.reach(lines[n + 1][0], s.hand) if n + 1 < len(lines) else (0, 0)
            v -= (above - below + luck.between(0.05, 0.25)) * size
        for i, (said, value, kind, rod, count) in enumerate(found):
            s.is_size(" ".join(said), value, kind, boxes[i], {"circle": [*s.shown(x, y), round(rod.d / 2 * self.k, 2)]}, count=count, crossed=notes if i == 0 else None)

    def changes(self):
        """The rows that say what was changed on this view."""
        out = []
        for one in self.asked:
            if one.old:
                value, _ = measured(one, self.part)
                now = wording.number(value, self.part.unit, self.look, self.luck(one, "words"))
                out.append((one.old[1], now, self.before(one)))
        return out
