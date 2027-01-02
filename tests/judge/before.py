"""A blank before a point, over many pages (pull request #16): `21 .8` is an item or a count beside a size without its zero, and never `21.8`.

    python3 -I tests/judge/before.py [--seed 2] [--ask <the example ask>] [--worst 40] [--write]
    python3 -I tests/judge/before.py --rows [--seed 1] [--many 16 12] [--than <the example ask of another build>]

Nine pairs of numbers, in each open font that gaps.py takes, with the blank of the font and with blanks of 0.4 to 1 digit, each page read
level and turned by a quarter: 3,600 pages. Nothing else stands on them. With a seed the nine pairs are drawn by chance, others in each
font; without one they are the PAIRS below.

Each page says two numbers. Sure and not these two is a fault. With a mark it is none, whatever is read: that is counted. What is at fault
has to be what known-before.txt says, so the count may only fall. With a seed there is no list, and each one is a fault.

`--rows`: pages with more than one row, where a point that is given to one number is taken from another text. By chance from the seed, in
each font: a size with two limits, the upper one with a point (640 such pages are all that there are), and small drawings of four kinds
at four angles: a table, two to four texts in a line, a size with its limits, texts of two heights. They are judged text by text, as a
caller gets them: one that is sure and is not what was drawn at its place, a part of a number among them, is a fault. With the seed 1 and
the usual counts the faults have to be what known-rows.txt says. `--than` asks another build about the same pages, and each text that is
sure and wrong here and not there is a fault, as it says of main.

It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import itertools
import json
import pathlib
import random
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE)]
import doors  # noqa: E402
import gaps  # noqa: E402
import score  # noqa: E402
import turned  # noqa: E402

PAIRS = (("1", ".5"), ("2", ".5"), ("7", ".5"), ("11", ".250"), ("21", ".8"), ("31", ".5"), ("41", ".375"), ("3", ".75"), ("10", ".125"))
# In digits of the number; None is the blank of the font.
BLANKS = (None, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0)
TURNS = (0, 90)

MANY = (16, 12)  # pages with limits, and small drawings, in each font
UPPER, LOWER = ("0.5", "+0.5", "1.6", "0.2"), ("-.25", "-.01", ".02", "-0.5", "-1.5")
# How high the limits are and how far apart, and how far away from the size, in heights of a capital.
PLACES, AWAY = ((0.55, 0.15), (0.7, 0.15), (0.7, 0.3), (1.0, 0.3)), (0.15, 0.25, 0.4, 0.6)
ANGLES = (0, 90, 20, 65)


def by_chance(seed, name):
    luck = random.Random(f"{seed}/{name}")
    some = lambda most: "".join(luck.choice(gaps.DIGITS) for _ in range(luck.randint(1, most)))
    return [(some(2), "." + some(3)) for _ in PAIRS]


def drawn(face, pair, blank):
    """(the outlines of each letter, a 0 as high as a capital; how wide the blank is, in digits)"""
    digit = max(gaps.wide(face, letter) for letter in "".join(pair) if letter != ".")
    blank = gaps.wide(face, " ") / digit if blank is None else blank
    high = max(y for ring in face.outline("0") for _, y in ring)
    out, at = [], 0.0
    for text in pair:
        for letter in text:
            out.append([[((x + at) / high, y / high) for x, y in ring] for ring in face.outline(letter)])
            at += gaps.wide(face, letter)
        at += blank * digit
    return out, blank


def grade(pair, texts):
    right = " ".join(t["letters"] for t in texts) == " ".join(pair)
    if not texts:
        return "nothing"
    if all(map(score.is_sure, texts)):
        return "right" if right else "WRONG without a mark"
    return "right, marked" if right else "wrong, marked"


def text(face, letters, at, foot=0.0, high=1.0):
    """(the letters, their shapes from `at` on with their feet at `foot`, a 0 so high)"""
    scale, shapes = high / max(y for ring in face.outline("0") for _, y in ring), []
    for letter in letters:
        shapes.append([[(at + x * scale, foot + y * scale) for x, y in ring] for ring in face.outline(letter)])
        at += gaps.wide(face, letter) * scale
    return letters, shapes


def box(shapes):
    places = [p for shape in shapes for ring in shape for p in ring]
    return min(x for x, _ in places), min(y for _, y in places), max(x for x, _ in places), max(y for _, y in places)


def limits(face, size, upper, lower, place, away):
    """Three texts, each a row of its own: the two limits lie at the middle of the size."""
    high, apart = place
    size = text(face, size, 0.0)
    at = box(size[1])[2] + away
    return [[size], [text(face, upper, at, 0.5 + apart / 2, high)], [text(face, lower, at, 0.5 - apart / 2 - high, high)]]


def number(luck):
    return luck.choice(("{n}", "{n}.{p}", "{n}.{p}", "0.{p}", ".{p}")).format(n=luck.randint(1, 199), p=luck.randint(1, 99))


def small_drawing(face, kind, luck):
    """The rows of a page, each with its texts from the left."""
    words = [w for w in gaps.WORDS if all(map(face.has, w))]
    some = lambda: number(luck) if luck.random() < 0.8 else luck.choice(words)
    if kind == "table":
        wide, high = luck.uniform(4, 7), luck.uniform(1.6, 2.6)
        return [[text(face, number(luck), i * wide, -k * high) for i in range(3)] for k in range(3)]
    if kind == "limits":
        place = (luck.uniform(0.5, 1.0), luck.uniform(0.1, 0.4))
        return limits(face, number(luck), number(luck), luck.choice("+-") + number(luck), place, luck.uniform(0.15, 1.0))
    row, at, high = [], 0.0, 1.0
    for _ in range(luck.randint(2, 4)):
        row.append(text(face, some(), at, 0.0, high))
        at = box(row[-1][1])[2] + luck.uniform(0.5, 3)
        high = luck.uniform(0.5, 0.9) if kind == "two heights" and high == 1.0 else 1.0
    return [row]


def with_rows(seed, name, face, many):
    """(what it is, its rows, its angle): the pages of one font."""
    luck = random.Random(f"{seed}/rows/{name}")
    for *what, degrees in luck.sample(list(itertools.product(UPPER, LOWER, PLACES, AWAY, TURNS)), many[0]):
        upper, lower, place, away = what
        kind = f"195 with {upper} over {lower}, {place[0]:g} high, {place[1]:g} apart, {away:g} away"
        yield kind, limits(face, "195", upper, lower, place, away), degrees
    for i in range(many[1]):
        kind = ("table", "line", "limits", "two heights")[i % 4]
        yield f"{kind} {i}", small_drawing(face, kind, luck), ANGLES[i // 4 % 4]


def placed(number_, rows, degrees):
    """The lines of a page, and each run of texts of one row as (its letters, its box on the page)."""
    rows = [[(letters, [[turned.turned(ring, degrees) for ring in shape] for shape in shapes]) for letters, shapes in row] for row in rows]
    left, _, _, top = box([shape for row in rows for _, shapes in row for shape in shapes])
    runs = []
    for row in rows:
        for i, k in itertools.combinations(range(len(row) + 1), 2):
            x0, y0, x1, y1 = box([shape for _, shapes in row[i:k] for shape in shapes])
            at = [(x0 - left) * doors.CAP, (top - y1) * doors.CAP, (x1 - left) * doors.CAP, (top - y0) * doors.CAP]
            runs.append(([letters for letters, _ in row[i:k]], [side + doors.ROOM for side in at]))
    return doors.drawn(number_, shapes=[shape for row in rows for _, shapes in row for shape in shapes]), runs


def is_drawn(one, runs):
    """These words stand there. A blank counts."""
    x, y = (one["area"][0] + one["area"][2]) / 2, (one["area"][1] + one["area"][3]) / 2
    return any(one["letters"].upper().split() == letters and a <= x <= c and b <= y <= d for letters, (a, b, c, d) in runs)


def asked_about(ask, pack):
    done = subprocess.run([ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    return [json.loads(line)["texts"] for line in done.stdout.splitlines()]


def compared(names, pages, here, there):
    """Text by text against another build: what is sure, and what of it is not so there."""
    counts, faults = collections.Counter(), []
    for name, (_, runs), new, old in zip(names, pages, here, there, strict=True):
        key = lambda t: (t["letters"], *t["area"], t["turn"])
        sure, was = ({key(t): is_drawn(t, runs) for t in texts if score.is_sure(t)} for texts in (new, old))
        for what, some in (("here", sure), ("there", was)):
            for good in some.values():
                counts[f"{'right' if good else 'WRONG'} and sure {what}"] += 1
        counts["sure here and not there"] += len(sure.keys() - was.keys())
        counts["right and sure there, not sure here"] += sum(was[k] for k in was.keys() - sure.keys())
        more = [k[0] for k in sure.keys() - was.keys() if not sure[k]]
        counts["WRONG and sure here, not there"] += len(more)
        counts["pages with such a text"] += bool(more)
        faults += [f"{name}: {k}" for k in more]
    print("\n".join(f"rows: {n} {what}" for what, n in sorted(counts.items())))
    return faults


def main_rows(given):
    seed = given.seed or 1
    names, pages = [], []
    for name, face in gaps.faces().items():
        for kind, rows, degrees in with_rows(seed, name, face, given.many):
            pages.append(placed(len(pages), rows, degrees))
            drawn_ = " / ".join(" ".join(letters for letters, _ in row) for row in rows)
            names.append(f"{kind} in {name}, at {degrees} degrees" + ("" if kind.startswith("195") else f", {drawn_}"))
    pack = ROOT / "target/letters/gaps/rows.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(line for lines, _ in pages for line in lines) + "\n", encoding="utf-8")
    here = asked_about(given.ask, pack)
    if given.than:
        faults = compared(names, pages, here, asked_about(given.than, pack))
        print("\n".join(faults[:given.worst]))
        sys.exit(1 if faults else 0)
    counts, faults = collections.Counter(), []
    for name, (_, runs), texts in zip(names, pages, here, strict=True):
        for one in texts:
            good, sure = is_drawn(one, runs), score.is_sure(one)
            counts[good, sure] += 1
            if sure and not good:
                faults.append(f"{name}: {one['letters']}")
    said = f"{counts[True, True]} right, {counts[True, False]} right with a mark, {counts[False, False]} other ones with a mark, {counts[False, True]} WRONG without a mark"
    print(f"rows: {sum(map(len, here))} texts on {len(pages)} pages with more than one text: {said}")
    if (seed, tuple(given.many)) != (1, MANY):
        print("\n".join(faults[:given.worst]))
        sys.exit(1 if faults else 0)
    told(doors.against(HERE / "known-rows.txt", faults, given.write), given.worst)


def told(off, worst):
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off[:worst]))
    sys.exit(1 if off else 0)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--seed", type=int)
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--worst", type=int, default=40)
    ask.add_argument("--write", action="store_true", help="make the list of what is at fault today new")
    ask.add_argument("--rows", action="store_true", help="pages with more than one row")
    ask.add_argument("--many", type=int, nargs=2, default=MANY, help="with --rows: pages with limits, and small drawings, in each font")
    ask.add_argument("--than", help="with --rows: another build of `ask`, text by text")
    given = ask.parse_args()
    if given.rows:
        main_rows(given)
    asked, lines = [], []
    for name, face in gaps.faces().items():
        for pair in PAIRS if given.seed is None else by_chance(given.seed, name):
            for blank in BLANKS:
                shapes, wide = drawn(face, pair, blank)
                own = ", its own" if blank is None else ""
                for degrees in TURNS:
                    turned = [[[gaps.quarter(p, degrees) for p in ring] for ring in shape] for shape in shapes]
                    lines += doors.drawn(len(asked), shapes=turned)
                    asked.append((pair, degrees, f"{' '.join(pair)} in {name}, blank {wide:.2f}{own}, at {degrees} degrees"))
    pack = ROOT / "target/letters/gaps/before.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
    done = subprocess.run([given.ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    counts, faults = collections.Counter(), []
    for (pair, degrees, name), line in zip(asked, done.stdout.splitlines(), strict=True):
        texts = score.in_order(json.loads(line)["texts"], degrees)
        what = grade(pair, texts)
        counts[what] += 1
        if what.startswith("WRONG"):
            faults.append(f"{name}: {' | '.join(t['letters'] for t in texts)}")
    by_kind = ", ".join(f"{counts[what]} {what}" for what in ("right", "right, marked", "wrong, marked", "nothing", "WRONG without a mark"))
    print(f"before: {len(asked)} pages with a blank before the point: {by_kind}")
    if given.seed is not None:
        print("\n".join(faults[:given.worst]))
        sys.exit(1 if faults else 0)
    told(doors.against(HERE / "known-before.txt", faults, given.write), given.worst)


if __name__ == "__main__":
    main()
