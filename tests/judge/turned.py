"""Values that stand at any angle (issue #3), in each open font of tests/signs and each face of single strokes.

    python3 -I tests/judge/turned.py traps [--write]                     values that are another value on their head, at each quarter
    python3 -I tests/judge/turned.py chance [--seed 1] [--write]         300 values by chance, each at every 5 degrees

It draws the values as alike.py draws its words, turns the ink against the clock, asks the example `ask`, and compares. The same seed
gives the same values in the same fonts, and a value that is read wrong is named with its font and its angle. 0 is level, 90 is read
from the right of the sheet. What is wrong without a mark has to be what known-traps.txt and known-turned.txt say, the second with the
seed 1; with another seed there is no list, and each one is a fault. The verdicts are those of tests/values/README.md; a blank or the
end of a text within a number counts, and large and small letters are one. What the reader says about the angle is not judged. It
shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import json
import math
import pathlib
import random
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import doors  # noqa: E402
import score  # noqa: E402

TRAPS = ("6", "9", "0.9", "6.0", "66", "99", "1", "7")
GRADES = ("right", "right, marked", "wrong, marked", "WRONG", "nothing")
LISTS = {"traps": "known-traps.txt", "chance": "known-turned.txt"}
MANY = 300
# How a value by chance is written, from a number with a point `p`, a whole one `n` and a small one `k`.
WAYS = ("{n}", "{p}", "{p}", "{inch}", "Ø{p}", "Ø{n}", "R{p}", "{n}°", "{p}±0.{k}", "M{n}", "M{n}X1.{k}", "{k}XØ{p}")


def by_chance(seed, faces):
    """[(font, value)]: each follows from the seed and its own number."""
    out = []
    for i in range(MANY):
        luck = random.Random(f"{seed}/{i}")
        places = luck.randint(1, 3)
        point = f"{luck.randint(0, 199)}.{luck.randrange(10 ** places):0{places}}"
        way = luck.choice(WAYS)
        value = way.format(n=luck.randint(1, 199), p=point, k=luck.randint(1, 9), inch=f".{luck.randint(1, 999):03}")
        out.append((luck.choice(faces), value))
    return out


def turned(points, degrees):
    """Against the clock; y goes up. The quarters are exact."""
    exact = {0: (1, 0), 90: (0, 1), 180: (-1, 0), 270: (0, -1)}
    cos, sin = exact.get(degrees) or (math.cos(math.radians(degrees)), math.sin(math.radians(degrees)))
    return [(x * cos - y * sin, x * sin + y * cos) for x, y in points]


def page(s, number, face, value, degrees):
    """The lines of a page with the value at this angle."""
    if face in s.faces.CAD:
        strokes = [(nib, turned(points, degrees)) for nib, points in doors.cad_line(s, face, value)]
        return doors.drawn(number, strokes, half=s.faces.CAD[face][2])
    shapes = doors.by_letter(s, face, {"sign": value, "text": value})
    return doors.drawn(number, shapes=[[turned(ring, degrees) for ring in shape] for shape in shapes])


def joined(texts):
    """What was read as one text. Only between two signs of a number a blank stays."""
    out = ""
    for word in " ".join(texts).replace("×", "X").upper().split():
        both = out and all(c.isdigit() or c == "." for c in (out[-1], word[0]))
        out += " " * bool(both) + word
    return out


def grade(value, degrees, said):
    texts = score.in_order(said["texts"], degrees)
    got = joined(t["letters"] for t in texts)
    if not got.replace(score.UNKNOWN, "").strip():
        return "nothing", "nothing"
    good, sure = got == value, all(map(score.is_sure, texts))
    return ("right" if sure else "right, marked") if good else ("WRONG" if sure else "wrong, marked"), got


def table(counts):
    rows = [("angle", *GRADES)] + [(str(a), *(counts[a][g] for g in GRADES)) for a in sorted(counts)]
    rows.append(("all", *(sum(c[g] for c in counts.values()) for g in GRADES)))
    wide = [max(len(str(r[i])) for r in rows) for i in range(len(rows[0]))]
    return "\n".join("  ".join(str(v).rjust(w) for v, w in zip(r, wide)) for r in rows)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("what", choices=LISTS)
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--ask", default=str(doors.ROOT / "target/release/examples/ask"))
    ask.add_argument("--write", action="store_true", help="make the list of what is wrong today new")
    given = ask.parse_args()
    s = doors.Signs(doors.ROOT / "tests/signs")
    if given.what == "traps":
        values, angles = [(face, value) for value in TRAPS for face in s.faces.FACES], range(0, 360, 90)
    else:
        values, angles = by_chance(given.seed, s.faces.FACES), range(0, 360, 5)
    cases = [(face, value, angle) for face, value in values for angle in angles]
    pack = doors.ROOT / f"target/letters/turned/{given.what}.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    lines = (line for i, case in enumerate(cases) for line in page(s, i, *case))
    pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
    done = subprocess.run([given.ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    pack.with_suffix(".jsonl").write_text(done.stdout, encoding="utf-8")
    counts, wrong, level = collections.defaultdict(collections.Counter), [], None
    for (face, value, angle), line in zip(cases, done.stdout.splitlines(), strict=True):
        what, got = grade(value, angle, json.loads(line))
        counts[angle][what] += 1
        level = what if angle == 0 else level  # the first of each value
        if what == "WRONG":
            beside = f", level it is {level}" if angle else ""
            wrong.append(f"{value} in the font {face} at {angle} degrees: got {got}{beside}")
    print(table(counts))
    of = f", seed {given.seed}" if given.what == "chance" else ""
    print(f"{given.what}: {len(cases)} values at an angle{of}, {len(wrong)} WRONG without a mark")
    if given.what == "chance" and given.seed != 1:
        print("\n".join(wrong))
        sys.exit(1 if wrong else 0)
    off = doors.against(HERE / LISTS[given.what], wrong, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
