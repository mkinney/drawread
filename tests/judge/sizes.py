"""Sizes of few signs with their two limits beside them, by chance: level, on their side and aslant (#12).

    python3 -I tests/judge/sizes.py [--seed 1] [--write] [--other <the example ask of another build>]

Each page has a size (mostly of two signs, some with a low or a hanging one: `4x`, `g6`) and two limits above each other, 0.6 to 1 times
as high, in one of six fonts. LEVEL pages stand level, and once more on their side; SLANTED values stand at each of the twelve ANGLES.
BESIDE pages have a number at one of these angles and a level digit 0.3 to 0.9 capitals away from it. The same seed gives the same pages.

WRONG without a mark is a sure text that has a digit and is none of those that stand there: a size that took a sign of its limit
(`25` with `0` as 250), or that came out in two (`2` and `5`). With seed 1 they have to be what known-sizes.txt says; with another seed
there is no list, and they are counted only. Beside them stands how often the size itself is right and sure.

`--other`: the same pages are read by another build too. Then it ends with 1 when a page is WRONG without a mark here and not there, when
a text of the other one stands where nothing is read here, or when a right text that is sure there is not sure here on a page that stands
level or on its side. It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import functools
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
import turned  # noqa: E402

LEVEL, SLANTED, BESIDE = 4032, 240, 2000
ANGLES = (10, 20, 30, 45, 60, 75, 100, 110, 120, 315, 330, 345)
FACES = ("plain", "serif", "signs", "stencil-round", "typewriter", "cad")
HIGH = (0.6, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 0.98, 1)
SIZES = ("{n}", "{n}", "{n}", "{n}", "{k}", "{n}{k}", "Ø{k}", "R{k}", "{k}x", "g{k}", "p{k}")
LIMITS = (("+0.{k}", "0"), ("0", "-0.{k}"), ("+0.{k}", "-0.{j}"), ("-0.{k}", "-0.{j}"), ("0.0{k}", "0.0{j}"), ("{n}", "{m}"), ("M{k}", "{j}"))


def by_chance(seed, what, i):
    """(font, size, limits, how high they are, and where they stand): it follows from the seed and its own number."""
    luck = random.Random(f"{seed}/{what}/{i}")
    some = {"n": luck.randint(10, 99), "m": luck.randint(10, 99), "k": luck.randint(1, 9), "j": luck.randint(1, 9)}
    size, limits = luck.choice(SIZES).format(**some), tuple(t.format(**some) for t in luck.choice(LIMITS))
    along, apart, down = luck.uniform(0.2, 0.6), luck.uniform(0.15, 0.4), luck.uniform(-0.15, 0.15)
    # Our strokes have no small letters; the fonts do.
    faces = [f for f in FACES if f != "cad"] if size[0] in "gp" or size[-1] == "x" else FACES
    return luck.choice(faces), size, limits, luck.choice(HIGH), (along, apart, down)


@functools.cache
def ink(s, face, text):
    """[(nib, the outlines or strokes)] of a text that begins at 0; a capital is 1 high. Of a stroke the places are one list."""
    if face in s.faces.CAD:
        out = [(nib, [points]) for nib, points in doors.cad_line(s, face, text)]
    else:
        out = [(0, shape) for shape in doors.by_letter(s, face, {"sign": text, "text": text})]
    left = min(x for _, shape in out for ring in shape for x, _ in ring)
    return [(nib, [[(x - left, y) for x, y in ring] for ring in shape]) for nib, shape in out]


def placed(s, value):
    """The ink of a size and its limits, level: a capital of the size is 1 high, and the two limits stand about its middle."""
    face, size, limits, high, (along, apart, down) = value
    out = list(ink(s, face, size))
    right = max(x for _, shape in out for ring in shape for x, _ in ring)
    for text, base in zip(limits, (0.5 + apart / 2 + down, 0.5 - apart / 2 - high + down)):
        put = lambda ring: [(x * high + right + along, y * high + base) for x, y in ring]
        out += [(nib * high, [put(ring) for ring in shape]) for nib, shape in ink(s, face, text)]
    return out


def close(ring):
    """The places along a line, a tenth of a capital apart."""
    for (x, y), (u, v) in zip(ring, ring[1:]):
        many = int(math.hypot(u - x, v - y) * 10) + 1
        yield from ((x + (u - x) * i / many, y + (v - y) * i / many) for i in range(many))


def next_to(s, value, degrees):
    """A number aslant and a level digit: it comes from the side `way` and stops where only `room` is left between the two."""
    face, number, (digit,), high, (way, room) = value
    out = [(nib, [turned.turned(ring, degrees) for ring in shape]) for nib, shape in ink(s, face, number)]
    sign = [(nib * high, [[(x * high, y * high) for x, y in ring] for ring in shape]) for nib, shape in ink(s, face, digit)]
    there, own = ([p for _, shape in some for ring in shape for p in close(ring)] for some in (out, sign))
    x, y = (sum(p[i] for p in there) / len(there) for i in (0, 1))
    far, left = 9.0, 1
    while left > 0.02:
        left = min(math.hypot(u + x + far * math.cos(way) - p, v + y + far * math.sin(way) - q) for u, v in own for p, q in there) - room
        far -= left
    put = lambda ring: [(u + x + far * math.cos(way), v + y + far * math.sin(way)) for u, v in ring]
    return out + [(nib, [put(ring) for ring in shape]) for nib, shape in sign]


def beside_by_chance(seed, i):
    luck = random.Random(f"{seed}/beside/{i}")
    number = luck.choice(("{n}", "{n}", "{n}.{k}", "{n}{k}", "Ø{n}")).format(n=luck.randint(10, 99), k=luck.randint(1, 9))
    where = (luck.uniform(0, 2 * math.pi), luck.uniform(0.3, 0.9))
    return (luck.choice(FACES), number, (str(luck.randint(1, 9)),), luck.choice(HIGH), where), luck.choice(ANGLES)


def drawn(s, number, value, degrees):
    """The lines of a page with this value at this angle."""
    face = value[0]
    if len(value[2]) == 1:
        out = next_to(s, value, degrees)
    else:
        out = [(nib, [turned.turned(ring, degrees) for ring in shape]) for nib, shape in placed(s, value)]
    if face in s.faces.CAD:
        return doors.drawn(number, [(nib, shape[0]) for nib, shape in out], half=s.faces.CAD[face][2])
    return doors.drawn(number, shapes=[shape for _, shape in out])


def asked(programs, pack):
    """What each of these builds says about the pages. They read at the same time."""
    running = [subprocess.Popen([p, pack], stdout=subprocess.PIPE, text=True, encoding="utf-8") for p in programs]
    out = [[json.loads(line) for line in one.stdout] for one in running]
    if any([one.wait() for one in running]):
        sys.exit("the pages were not read")
    return out


def plain(text):
    return "".join(score.normal(text).split()).upper()


def graded(value, said):
    """(is the size right and sure, the sure texts that are none of the three)"""
    sure = [plain(t["letters"]) for t in said["texts"] if score.is_sure(t)]
    there = collections.Counter(map(plain, (value[1], *value[2])))
    wrong = [t for t in sure if t not in there and any(c.isdigit() for c in t)]
    return plain(value[1]) in sure, sorted(wrong)


def lost(value, said, was):
    """(the sure right texts of the other build that are not sure here, its texts where nothing is read here)"""
    there = collections.Counter(map(plain, (value[1], *value[2])))
    sure = lambda all: collections.Counter(plain(t["letters"]) for t in all["texts"] if score.is_sure(t)) & there
    # Of one sign its middle has to be in a text here; of more, as two limits that were joined, some of them.
    meet = lambda a, b: a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]
    middle = lambda a: ((a[0] + a[2]) / 2, (a[1] + a[3]) / 2) * 2
    place = lambda t: t["area"] if len(t["letters"]) > 1 else middle(t["area"])
    gone = [t["letters"] for t in was["texts"] if not any(meet(place(t), here["area"]) for here in said["texts"])]
    return sorted((sure(was) - sure(said)).elements()), gone


def named(value, degrees, got):
    face, size, limits, high, _ = value
    if len(limits) == 1:
        return f"{size} at {degrees} degrees beside a level {limits[0]}, {high:g} as high, in the font {face}: got {' and '.join(got)}"
    return f"{size} with {limits[0]} / {limits[1]}, {high:g} as high, in the font {face} at {degrees} degrees: got {' and '.join(got)}"


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--ask", default=str(doors.ROOT / "target/release/examples/ask"))
    ask.add_argument("--other", help="the example `ask` of another build, to hold each page against")
    ask.add_argument("--write", action="store_true", help="make the list of what is wrong today new")
    given = ask.parse_args()
    s = doors.Signs(doors.ROOT / "tests/signs")
    s.cases.NAMES["+"] = "plus"  # no text of tests/signs has one
    level = [by_chance(given.seed, "level", i) for i in range(LEVEL)]
    slanted = [by_chance(given.seed, "slanted", i) for i in range(SLANTED)]
    cases = [(v, a) for a in (0, 90) for v in level] + [(v, a) for v in slanted for a in ANGLES]
    cases += [beside_by_chance(given.seed, i) for i in range(BESIDE)]
    pack = doors.ROOT / f"target/letters/turned/sizes-{given.seed}.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(line for i, case in enumerate(cases) for line in drawn(s, i, *case)) + "\n", encoding="utf-8")
    here, *other = asked([given.ask, *filter(None, [given.other])], pack)
    there = other[0] if other else here
    counts, wrong, off = collections.defaultdict(collections.Counter), [], []
    for i, ((value, degrees), a, b) in enumerate(zip(cases, here, there, strict=True)):
        kind = {0: "level", 90: "on its side"}.get(degrees, "aslant" if len(value[2]) == 2 else "beside a level digit")
        (right, got), (was_right, was) = graded(value, a), graded(value, b)
        counts[kind].update({"pages": 1, "right": right, "WRONG": bool(got), "other right": was_right, "other WRONG": bool(was)})
        if got:
            wrong.append(named(value, degrees, got))
        (less, gone), new = lost(value, a, b), got and not was
        counts[kind].update({"differ": a != b, "less": bool(less), "gone": bool(gone), "new": bool(new)})
        differs = new or gone or less and kind in ("level", "on its side")
        if differs:
            say = lambda said: " ¦ ".join(t["letters"] + "?" * (not score.is_sure(t)) for t in said["texts"])
            off.append(f"page {i}, {named(value, degrees, [say(a)])}; the other: {say(b)}")
    for kind, n in counts.items():
        print(f"{kind}: {n['pages']} pages, the size is right and sure in {n['right']}, WRONG without a mark {n['WRONG']}")
        if given.other:
            print(f"  the other: {n['other right']}, WRONG {n['other WRONG']}; {n['differ']} pages are not as the other reads them: WRONG here and not there"
                  f" {n['new']}, a right text that was sure there is not sure here {n['less']}, a text of the other is gone {n['gone']}")
    print(f"sizes: {len(cases)} pages, seed {given.seed}, {len(wrong)} WRONG without a mark")
    if given.other:
        print("\n".join(off[:60]))
        sys.exit(1 if off else 0)
    if given.seed != 1:
        return
    off = doors.against(HERE / "known-sizes.txt", wrong, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
