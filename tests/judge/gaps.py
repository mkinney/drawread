"""The room at a point by chance (issue #1): `1. 6` with a narrow point and a blank can be the same ink as `1.6` with a wide point.

    python3 -I tests/judge/gaps.py [--seed 1] [--rounds 1] [--ask <the example ask>] [--worst 40] [--write]

In each open font of tests/signs and tests/charts that has the digits, each digit stands once before the point and once behind it in a
round, with more digits around them, a blank of 0 to 1 digit behind the point, and mostly a second text beside them, all by chance from
the seed. Each page is read level and turned by a quarter, as it is read from the right of the sheet.

The truth is known from the numbers of the font alone. The ink can be `1. 6` when the blank is as wide as the blank of the font, or
wider. It can be `1.6` when the point and the blank take the room of one digit of this number at most, as some fonts give it to their
point. Both hold but for a tenth of a digit (NEAR). Where it can be both, the answer needs a mark, and where its signs are read, both
readings have to be there. Other signs with a mark, and what is read where the ink can be one of the two only, are counted and not
judged here.

What is at fault has to be what known-gaps.txt says, with the seed 1 and one round; else there is no list, and each one is a fault. It
shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import random
import re
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "tests/signs"), str(ROOT / "tests/charts")]
import doors  # noqa: E402
import fonts  # noqa: E402
import score  # noqa: E402
from typeface import Typeface  # noqa: E402

NEAR = 0.1
DIGITS = "0123456789"
WORDS = ("M6", "R5", "HOLES", "PLACES", "THRU", "25")
# The point of a number with a digit close behind it, or with a blank. No text beside them has a point.
ONE, TWO = re.compile(r"[.,]\S"), re.compile(r"[.,] \S")
# The same fonts as in tests/signs, under their other names.
TWICE = ("Arimo", "ArchitectsDaughter", "CourierPrime", "RoutedGothic", "StardosStencil")


def faces():
    """{name: typeface}, each font once, where it has all letters that are needed. Noto Sans Symbols 2 has digits of a display only."""
    out = {name: Typeface(fonts.fetched(name, ROOT / "target/sign-fonts")) for name in fonts.FONTS | fonts.MORE if name != "signs-3"}
    kept = sorted((ROOT / "tests/charts/fonts").glob("*.ttf"))
    out |= {file.stem: Typeface(file.read_bytes()) for file in kept if file.stem not in TWICE}
    return {name: face for name, face in out.items() if all(map(face.has, DIGITS + ". "))}


def wide(face, letter):
    return face.wide(face.chars[ord(letter)]) / face.em


def pairs(seed, rounds):
    """The digits before and behind the point: 10 rounds have all pairs."""
    luck = random.Random(seed)
    before, behind = luck.sample(DIGITS, 10), luck.sample(DIGITS, 10)
    return [(a, behind[(i + k) % 10]) for k in range(min(rounds, 10)) for i, a in enumerate(before)]


class Case:
    """A number, or the number of a list and another one, with what stands beside them."""

    def __init__(self, seed, name, face, before, after):
        luck = random.Random(f"{seed}/{name}/{before}{after}")
        more = lambda: "".join(luck.choice(DIGITS) for _ in range(luck.choice((0, 0, 1, 2))))
        self.name, self.face = name, face
        self.head, self.tail = more() + before + ".", after + more()
        self.digit = max(wide(face, letter) for letter in self.head + self.tail)
        self.blank = luck.random()
        own, point = wide(face, " ") / self.digit, wide(face, ".") / self.digit
        self.both = self.blank >= own - NEAR and point + self.blank <= 1 + NEAR
        # The second text stands as far away as a word, or farther.
        self.side = luck.choice(("", "before", "behind", "behind"))
        self.word = luck.choice([w for w in WORDS if all(map(face.has, w))]) if self.side else ""
        self.far = luck.choice((max(own, 0.5), luck.uniform(1, 8)))
        self.turn = 90

    def __str__(self):
        word = f", {self.word} {self.far:.2f} {self.side}" if self.word else ""
        return f"{self.head} {self.tail} in {self.name}, blank {self.blank:.2f}{word}"

    def shapes(self):
        """The ink, a capital 1 high, and the middles of the two digits beside the point."""
        out, at, middles = [], 0.0, []
        texts = [(self.head, self.blank), (self.tail, 0.0)]
        if self.side == "before":
            texts.insert(0, (self.word, self.far))
        elif self.side == "behind":
            texts[1:] = [(self.tail, self.far), (self.word, 0.0)]
        high = max(y for ring in self.face.outline("0") for _, y in ring)
        for text, room in texts:
            for i, letter in enumerate(text):
                rings = [[((x + at) / high, y / high) for x, y in ring] for ring in self.face.outline(letter)]
                out.append(rings)
                if (text is self.head and i == len(text) - 2) or (text is self.tail and i == 0):
                    places = [p for ring in rings for p in ring]
                    middles.append([(min(p[i] for p in places) + max(p[i] for p in places)) / 2 for i in (0, 1)])
                at += wide(self.face, letter)
            at += room * self.digit
        return out, middles


def quarter(p, degrees):
    """Against the clock; y goes up."""
    x, y = p
    return {0: (x, y), 90: (-y, x), 270: (y, -x)}[degrees]


def page(number, case, degrees):
    """The lines of a page, and where the two digits stand on it."""
    shapes, middles = case.shapes()
    shapes = [[[quarter(p, degrees) for p in ring] for ring in shape] for shape in shapes]
    xs, ys = zip(*(p for shape in shapes for ring in shape for p in ring))
    spots = [((x - min(xs)) * doors.CAP + doors.ROOM, (max(ys) - y) * doors.CAP + doors.ROOM) for x, y in (quarter(p, degrees) for p in middles)]
    return doors.drawn(number, shapes=shapes), spots


def at_point(said, spots, degrees):
    """The texts that hold one of the two digits, as a person reads them."""
    holds = lambda t, p: t["area"][0] <= p[0] <= t["area"][2] and t["area"][1] <= p[1] <= t["area"][3]
    return score.in_order([t for t in said["texts"] if any(holds(t, p) for p in spots)], degrees)


def readings(texts):
    """All that the texts can be together: each as it was read, or one of them as one of its other readings."""
    first = [t["letters"] for t in texts]
    out = [" ".join(first)]
    for i, t in enumerate(texts):
        out += [" ".join([*first[:i], other, *first[i + 1:]]) for other in t["others"]]
    return out


def grade(case, texts):
    """(what the answer is, is it a fault where the ink can be both). One mark on any of the texts is a mark, as for the values."""
    if texts and all(map(score.is_sure, texts)):
        return "sure", True
    all_of_them = readings(texts)
    if case.head + case.tail not in "".join(all_of_them[0].split()):
        return "other signs, with a mark" if texts else "nothing", False
    missing = [what for what, form in (("one number", ONE), ("two", TWO)) if not any(map(form.search, all_of_them))]
    return (f"not {' nor '.join(missing)}, with a mark", True) if missing else ("both readings, with a mark", False)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--rounds", type=int, default=1)
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--worst", type=int, default=40)
    ask.add_argument("--write", action="store_true", help="make the list of what is at fault today new")
    given = ask.parse_args()
    cases = [Case(given.seed, name, face, *two) for name, face in faces().items() for two in pairs(f"{given.seed}/{name}", given.rounds)]
    asked = [(case, degrees) for case in cases for degrees in (0, case.turn)]
    pages = [page(i, *one) for i, one in enumerate(asked)]
    pack = ROOT / "target/letters/gaps/gaps.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(line for lines, _ in pages for line in lines) + "\n", encoding="utf-8")
    done = subprocess.run([given.ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    counts, faults = collections.Counter(), []
    for (case, degrees), (_, spots), line in zip(asked, pages, done.stdout.splitlines(), strict=True):
        texts = at_point(json.loads(line), spots, degrees)
        what, fault = grade(case, texts)
        counts[case.both, what] += 1
        if case.both and fault:
            faults.append(f"{case}, at {degrees} degrees: {what}: {' | '.join(t['letters'] for t in texts)}")
    for (both, what), n in sorted(counts.items()):
        print(f"{'one or two' if both else 'only one of them'}: {n} {what}")
    many = sum(n for (both, _), n in counts.items() if both)
    print(f"gaps: {len(asked)} pages, seed {given.seed}; {many} can be one number or two, {len(faults)} of them without a mark or a reading")
    if (given.seed, given.rounds) != (1, 1):
        print("\n".join(faults[:given.worst]))
        sys.exit(1 if faults else 0)
    off = doors.against(HERE / "known-gaps.txt", faults, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off[:given.worst]))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
