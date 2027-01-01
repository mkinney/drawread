"""A blank before a point, over many pages (pull request #16): `21 .8` is an item or a count beside a size without its zero, and never `21.8`.

    python3 -I tests/judge/before.py [--seed 2] [--ask <the example ask>] [--worst 40] [--write]

Nine pairs of numbers, in each open font that gaps.py takes, with the blank of the font and with blanks of 0.4 to 1 digit, each page read
level and turned by a quarter: 3,600 pages. Nothing else stands on them. With a seed the nine pairs are drawn by chance, others in each
font; without one they are the PAIRS below.

Each page says two numbers. Sure and not these two is a fault. With a mark it is none, whatever is read: that is counted. What is at fault
has to be what known-before.txt says, so the count may only fall. With a seed there is no list, and each one is a fault. It shares no code
with the reader. Original code, no packages.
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
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE)]
import doors  # noqa: E402
import gaps  # noqa: E402
import score  # noqa: E402

PAIRS = (("1", ".5"), ("2", ".5"), ("7", ".5"), ("11", ".250"), ("21", ".8"), ("31", ".5"), ("41", ".375"), ("3", ".75"), ("10", ".125"))
# In digits of the number; None is the blank of the font.
BLANKS = (None, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0)
TURNS = (0, 90)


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


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--seed", type=int)
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--worst", type=int, default=40)
    ask.add_argument("--write", action="store_true", help="make the list of what is at fault today new")
    given = ask.parse_args()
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
    off = doors.against(HERE / "known-before.txt", faults, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off[:given.worst]))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
