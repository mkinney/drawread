"""A value on its head beside texts that stand level (issue #13), in each open font of tests/signs and each face of single strokes.

    python3 -I tests/judge/beside.py [--write] [--ask <the example ask>]
    python3 -I tests/judge/beside.py --case          writes tests/beside.pack, the pages of the case in tests/pairs.rs

The judge turned.py has one value on each page, so nothing there says how the page stands. Here the neighbours do: most of a real sheet
stands level, and a text in it that is on its head is the odd one. Four rows of pages: chosen sizes that are another text on their
head beside one level 25, some of them beside four level texts, and the 300 values by chance of turned.py beside one level 25, with the
seeds 1 and 2. Each value is there once on its head and once level, which shows what a doubt costs. Chance, from a seed, says in which
line of the page the value stands and how far each line is moved to the right.

Only the value is judged, as turned.py does it: what was read in its box. known-beside.txt has the counts of each row and the name of
each value that is wrong without a mark; the judge is red when one of them changes. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import random
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import doors  # noqa: E402
import turned  # noqa: E402

SIZES = ("196", "93", "Ø53", "M165", "Ø6", "6", "66", "80", "87", "Ø161", "166", "M67", "Ø21", "68°", "98°")
FEWER = SIZES[:3] + SIZES[4:10]
LINE = 3.0  # from one line of the page to the next, in heights of a capital
AWAY = 6.0  # a line begins at most so far to the right
ON_ITS_HEAD, LEVEL = 180, 0


def rows(faces):
    """{the name of a row: ([(font, value)], the level texts beside each)}"""
    return {
        "15 sizes beside 25": ([(face, value) for value in SIZES for face in faces], ("25",)),
        "9 sizes beside 25, 12.5, R4 and SECTION": ([(face, value) for value in FEWER for face in faces], ("25", "12.5", "R4", "SECTION")),
        "chance, seed 1, beside 25": (turned.by_chance(1, faces), ("25",)),
        "chance, seed 2, beside 25": (turned.by_chance(2, faces), ("25",)),
    }


def ink(s, face, text, degrees, right, up):
    """(strokes, shapes) of a text, turned, with the lower left corner of its ink at this place."""
    if face in s.faces.CAD:
        strokes, shapes = doors.cad_line(s, face, text), []
    else:
        strokes, shapes = [], doors.by_letter(s, face, {"sign": text, "text": text})
    strokes = [(nib, turned.turned(points, degrees)) for nib, points in strokes]
    shapes = [[turned.turned(ring, degrees) for ring in shape] for shape in shapes]
    xs, ys = zip(*places(strokes, shapes))
    move = lambda points: [(x - min(xs) + right, y - min(ys) + up) for x, y in points]
    return [(nib, move(points)) for nib, points in strokes], [[move(ring) for ring in shape] for shape in shapes]


def places(strokes, shapes):
    return [p for _, points in strokes for p in points] + [p for shape in shapes for ring in shape for p in ring]


def page(s, number, face, value, degrees, beside, luck, named=False):
    """(the lines of a page, the box of the value on it). `named`: the file names the texts beside it, and has no ink of them."""
    texts = [(text, LEVEL) for text in beside]
    at = luck.randint(0, len(texts))
    texts.insert(at, (value, degrees))
    parts = [ink(s, face, text, way, luck.uniform(0, AWAY), -LINE * line) for line, (text, way) in enumerate(texts)]
    strokes, shapes = ([one for part in parts for one in part[kind]] for kind in (0, 1))
    xs, ys = zip(*places(strokes, shapes))

    def box(part):
        """In points, as doors.drawn lays the page."""
        x, y = zip(*places(*part))
        flat = [(v - min(xs)) * doors.CAP + doors.ROOM for v in (min(x), max(x))]
        down = [(max(ys) - v) * doors.CAP + doors.ROOM for v in (max(y), min(y))]
        return flat[0], down[0], flat[1], down[1]

    lines = doors.drawn(number, strokes, shapes, half=s.faces.CAD[face][2] if face in s.faces.CAD else 0.05)
    if named:
        # The same page with the ink of the value alone: what is drawn has the order of the texts.
        kind = 0 if strokes else 1
        first = sum(len(part[kind]) for part in parts[:at])
        own = range(first, first + len(parts[at][kind]))
        head, body = lines[:3], lines[3:-1]
        if len(body) != len(strokes) + len(shapes):
            sys.exit(f"{value} in the font {face}: a stroke of one point")
        boxes = [(text, box(part)) for (text, _), part in zip(texts, parts)]
        names = [f"n {' '.join(f'{v:.3f}' for v in where)} {text}" for i, (text, where) in enumerate(boxes) if i != at]
        lines = [*head, *(line for i, line in enumerate(body) if i in own), *names, "end"]
    return lines, box(parts[at])


def within(said, box):
    """The answer with only those texts whose middle is in the box of the value."""
    left, top, right, bottom = box
    middle = lambda t: ((t["area"][0] + t["area"][2]) / 2, (t["area"][1] + t["area"][3]) / 2)
    inside = lambda p: left <= p[0] <= right and top <= p[1] <= bottom
    return {"texts": [t for t in said["texts"] if inside(middle(t)) and not t["named"]]}


def case(s):
    """196 and 93 on their head beside a level 25, in the ink and named by the file."""
    lines = []
    for value, face in (("196", "typewriter"), ("93", "typewriter")):
        for how in ("ink", "named"):
            own, _ = page(s, f"{value}-{how} {value}", face, value, ON_ITS_HEAD, ("25",), random.Random(value), how == "named")
            lines += own
    (HERE.parent / "beside.pack").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(doors.ROOT / "target/release/examples/ask"))
    ask.add_argument("--write", action="store_true", help="make the list of what is wrong today new")
    ask.add_argument("--case", action="store_true", help="write tests/beside.pack, and judge nothing")
    given = ask.parse_args()
    s = doors.Signs(doors.ROOT / "tests/signs")
    if given.case:
        case(s)
        return
    asked, lines = [], []
    for row, (values, beside) in rows(s.faces.FACES).items():
        for number, (face, value) in enumerate(values):
            for degrees in (ON_ITS_HEAD, LEVEL):
                # The same page but for the way in which the value stands.
                own, box = page(s, len(asked), face, value, degrees, beside, random.Random(f"{row}/{number}"))
                asked.append((row, face, value, degrees, box))
                lines += own
    pack = doors.ROOT / "target/letters/beside/beside.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
    done = subprocess.run([given.ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    pack.with_suffix(".jsonl").write_text(done.stdout, encoding="utf-8")
    counts, wrong = collections.defaultdict(collections.Counter), []
    for (row, face, value, degrees, box), line in zip(asked, done.stdout.splitlines(), strict=True):
        said = json.loads(line)
        if said["refused"]:
            sys.exit(f"{row}: {value} in the font {face}: refused")
        what, got = turned.grade(value, degrees, within(said, box))
        way = "on its head" if degrees else "level"
        counts[row, way][what] += 1
        if what == "WRONG":
            wrong.append(f"{row}: {value} in the font {face}, {way}: got {got}")
    table = [f"{row}, {way}: " + ", ".join(f"{count[g]} {g}" for g in turned.GRADES) for (row, way), count in counts.items()]
    print("\n".join(table))
    print(f"beside: {len(asked)} values beside level texts, {len(wrong)} WRONG without a mark")
    off = doors.against(HERE / "known-beside.txt", [*(f"count: {line}" for line in table), *wrong], given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
