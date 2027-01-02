"""Is a small ring at the head of a number its degree sign, or the 0 of a limit? Drawings by chance that ask just this (issue #2).

    python3 -I tests/judge/limits.py [--seed 1] [--write]        the counts, held against tests/answers/limits.tsv
    python3 -I tests/judge/limits.py --ask OTHER --than THIS     two builds of `ask` on the same drawings: what moved between them

Four sets, in eight open fonts of tests/signs, each drawing level and turned by 90 degrees:

- `two limits`: a size, an upper limit of 0 and a lower one below it, which begin or end at the same place;
- `angle, limits`: an angle with plus and minus behind it in letters of its own size, its sign as large as in the font or larger;
- `angle`: the same without the plus and minus;
- `one 0`: a size with one 0 at or near its head, and nothing else.

Each second one does not say how high a capital is. Gaps between the size and the ring go from 0.27 to 1.1 capitals, for angles from 0.1. The same seed gives the same drawings.

A drawing is WRONG when one of its texts is sure and is not a whole part of the value, or parts that follow each other: a `45` where
`45°` stands, a `0.2` where `-0.2` stands. It is WRONG too when all is sure and something is missing. Else a drawing is right when its
texts are the parts of the value, each once, and it is marked when one of them is not sure. The counts of today stand in
tests/answers/limits.tsv, a line for each set and font, and each other count is red. With another seed there is no list: the counts are
only printed. It shares no code with the reader. Original code, no packages.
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
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import doors  # noqa: E402
import score  # noqa: E402
import turned  # noqa: E402

FONTS = ("stencil-round", "stencil-narrow", "mono", "narrow", "plain", "typewriter", "narrow-2", "slanted")
SIZES = ("45", "30", "7.5", "118", "12", "60", "90", "25")
LOWER = ("-0.1", "-0.2", "-1", "-0.05", "-0.3", "-0.02", "-2", "-0.15")
BESIDE = ("±1", "±0.5", "±2", "±0.1")
GAPS = (0.27, 1.1)
MANY = 96  # drawings of one set in one font, each level and turned
LIST = doors.ROOT / "tests/answers/limits.tsv"


def text(s, face, letters, high=1.0):
    """The shapes of these letters as the font sets them, from 0 on, the feet on 0, a capital so high."""
    f = s.faces.font(face)
    out, at = [], 0.0
    for c in letters:
        out.append([[((x + at) / f.cap * high, y / f.cap * high) for x, y in ring] for ring in f.outline(c)])
        at += f.wide(c)
    return moved(out, -sides(out)[0], 0.0)


def sides(shapes):
    places = [p for shape in shapes for ring in shape for p in ring]
    return min(x for x, _ in places), min(y for _, y in places), max(x for x, _ in places), max(y for _, y in places)


def moved(shapes, across, up):
    return [[[(x + across, y + up) for x, y in ring] for ring in shape] for shape in shapes]


def two_limits(s, face, luck):
    size, lower = luck.choice(SIZES), luck.choice(LOWER)
    high, gap, between = luck.uniform(0.5, 0.75), luck.uniform(*GAPS), luck.uniform(0.1, 0.35)
    main = text(s, face, size)
    ring, below = text(s, face, "0", high), text(s, face, lower, high)
    # Both begin at one place, or both end at one, or the 0 stands above the first digit.
    room = sides(below)[2] - sides(ring)[2]
    first = sides(below[1:])[0]
    at = luck.choice((0.0, room, first))
    edge = sides(main)[2] + gap
    middle = 0.5 + between / 2
    return (size, "0", lower), main + moved(ring, edge + at, middle) + moved(below, edge, middle - between - high)


def angle(s, face, luck, more=False):
    size, beside = luck.choice(SIZES), luck.choice(BESIDE)
    large, gap = luck.choice((1.0, 1.0, 1.3, 1.6)), luck.choice((luck.uniform(0.1, 0.27), luck.uniform(0.27, 0.5), luck.uniform(*GAPS)))
    main = text(s, face, size)
    sign = text(s, face, "°", large)
    sign = moved(sign, sides(main)[2] + gap, sides(text(s, face, "°"))[3] - sides(sign)[3])
    parts, out = (size + "°",), main + sign
    if more:
        parts += (beside,)
        out += moved(text(s, face, beside), sides(sign)[2] + luck.uniform(0.15, 0.6), 0.0)
    return parts, out


def one_zero(s, face, luck):
    size = luck.choice(SIZES)
    high, gap = luck.uniform(0.4, 0.75), luck.uniform(*GAPS)
    main = text(s, face, size)
    ring = text(s, face, "0", high)
    return (size, "0"), main + moved(ring, sides(main)[2] + gap, 1.0 - high + luck.uniform(-0.1, 0.25))


SETS = {"two limits": two_limits, "angle, limits": lambda *given: angle(*given, more=True), "angle": angle, "one 0": one_zero}


def drawings(s, seed):
    """(the set, the font, the turn, the parts of the value, its shapes)"""
    for (name, draw), face, i in itertools.product(SETS.items(), FONTS, range(MANY)):
        parts, shapes = draw(s, face, random.Random(f"{seed}/{name}/{face}/{i}"))
        for turn in (0, 90):
            yield name, face, turn, parts, [[turned.turned(ring, turn) for ring in shape] for shape in shapes]


def page(number, shapes):
    lines = doors.drawn(number, shapes=shapes)
    return [row for row in lines if number // 2 % 2 == 0 or not row.startswith("cap ")]


def runs(parts):
    """What one text may say: each run of parts, as {its letters: its parts}. A blank may be missing, but not between two digits."""
    some = [c for n in range(1, len(parts) + 1) for c in itertools.combinations(range(len(parts)), n)]
    return {score.normal(" ".join(parts[i] for i in c)): c for c in some}


def grade(parts, said):
    texts = said["texts"]
    got = [score.normal(t["letters"]) for t in texts]
    if not any(g.replace(score.UNKNOWN, "") for g in got):
        return "nothing"
    may, sure = runs(parts), [score.is_sure(t) for t in texts]
    each = sorted(i for g in got for i in may.get(g, (-1,)))
    good = each == list(range(len(parts)))
    if any(is_sure and g not in may for g, is_sure in zip(got, sure)) or all(sure) and not good:
        return "WRONG"
    return ("right" if all(sure) else "right, marked") if good else "wrong, marked"


def asked(ask, pack):
    done = subprocess.run([ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    return [json.loads(line) for line in done.stdout.splitlines()]


def line(said):
    return " ¦ ".join(t["letters"] + "*" * (not score.is_sure(t)) for t in said["texts"])


def against(cases, old, new):
    """What moved between two builds, by set, with the first of each kind by name."""
    moves = collections.defaultdict(list)
    for (name, face, turn, parts, _), a, b in zip(cases, old, new, strict=True):
        was, is_now = grade(parts, a), grade(parts, b)
        if was != is_now:
            moves[name, was, is_now].append(f"{' ¦ '.join(parts)} in the font {face}, turned by {turn}: {line(a)} -> {line(b)}")
    for (name, was, is_now), some in sorted(moves.items()):
        print(f"{name}: {was} -> {is_now}: {len(some)}", *some[:4], sep="\n    ")


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--ask", default=str(doors.ROOT / "target/release/examples/ask"))
    ask.add_argument("--than", help="another build of `ask`: show what it reads in another way")
    ask.add_argument("--write", action="store_true", help="make the list of the counts new")
    given = ask.parse_args()
    s = doors.Signs(doors.ROOT / "tests/signs")
    cases = list(drawings(s, given.seed))
    pack = doors.ROOT / "target/letters/limits/limits.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(row for i, c in enumerate(cases) for row in page(i, c[4])) + "\n", encoding="utf-8")
    said = asked(given.ask, pack)
    counts = collections.defaultdict(collections.Counter)
    for (name, face, _, parts, _), one in zip(cases, said, strict=True):
        counts[name, face][grade(parts, one)] += 1
    for name in SETS:
        all_fonts = sum((counts[name, face] for face in FONTS), collections.Counter())
        print(f"limits: {name}: " + ", ".join(f"{all_fonts[g]} {g}" for g in turned.GRADES))
    print(f"limits: {len(cases)} values with a small ring, {sum(n['WRONG'] for n in counts.values())} WRONG without a mark")
    if given.than:
        return against(cases, said, asked(given.than, pack))
    if given.seed != 1:
        return
    rows = ["\t".join(("set", "font", *turned.GRADES))]
    rows += ["\t".join((*key, *(str(n[g]) for g in turned.GRADES))) for key, n in counts.items()]
    if given.write:
        worst = lambda some: sum(int(row.split("\t")[5]) for row in some[1:])
        if LIST.exists() and worst(rows) > worst(LIST.read_text(encoding="utf-8").splitlines()):
            sys.exit("More drawings are WRONG without a mark than the list allows: it may only get better")
        LIST.write_text("\n".join(rows) + "\n", encoding="utf-8")
        return
    old = LIST.read_text(encoding="utf-8").splitlines()
    off = [f"was: {row}" for row in old if row not in rows] + [f"is:  {row}" for row in rows if row not in old]
    print("As the list says" if not off else "Not as the list says:\n  " + "\n  ".join(off))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
