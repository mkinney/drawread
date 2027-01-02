"""Signs that look like a line of the drawing: does a rule that takes lines out of a picture take one of them, or its mark?

    python3 -I tests/judge/lost.py [--ask <the example ask>] [--than <the example ask of another build>] [--many 1] [--chance SEED [--pages 1000]] [--tell] [--write]

Small pages (lostpages.py), painted in grey at 200 dots per inch, of ten kinds:

- rows: three texts under each other that begin with a plain 1, close together;
- lists: a column of plain 1, and words far behind them;
- dashes: a dashed line that runs to a text from before it or from above its first sign, and text with three hyphens;
- rings: a text with a round O or 0, larger than the notes beside it, level, on its side and aslant;
- codes: letters with a true 0 among them, small;
- words: words of drawings with an O, small: here only what is wrong counts, and how many have no mark;
- ends: values by chance that begin or end with a point, a minus, 1, l, I, 0 or Ø, at any angle, and at that sign the end of a line of the
  drawing, with the head of an arrow or without one, on it or up to a few pixels beside it;
- cut: a diameter cut out of a sheet of tests/whole, whose Ø looks like a #, a 1, a point or a minus behind it, and at that sign the end of
  a line;
- bands: pages of the two kinds before as two pictures, as a scan is stored in bands; they meet between the text and the sign at the line;
- pale: values and diameters without a line, whose first or last sign has 12 to 45 % of the ink of the rest; one of three as two pictures.

Four verdicts for each text that stands there, by what was read on its place: `right`; `right, marked`; `marked`: not right, and something on
its place says so; `WRONG`: not right, and nothing says so, or nothing was read there. And a sure text where none stands is `WRONG`. In a code a
sure O for a 0 is WRONG. `known-lost.txt` names what is WRONG today; the judge is red when one is new, and when one went.
`--than` asks another build too, and names each text that is WRONG here and not there. `--many 3` takes more pages than the list has.
`--chance SEED` takes only pages of the last four kinds, others for each seed: with `--than`, to ask whether anything is newly WRONG.
It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import itertools
import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import doors  # noqa: E402
import lostpages  # noqa: E402
import score  # noqa: E402
import turned  # noqa: E402

CHANCE_SEED, CHANCE_MANY, MORE = 1, 120, 60  # of the pages in the list
GRADES = ("right", "right, marked", "marked", "WRONG")


def same(says, got):
    """A blank counts only between two signs of a number. The circularity sign is an O for the reader."""
    return turned.joined([got]) == turned.joined([says]) or "○" in says and turned.joined([got]) in {turned.joined([says.replace("○", o)]) for o in "0O"}


def grades(page, texts):
    """[(the verdict, the text that stands there, what was read)], and the sure texts that stand on none."""
    boxes, out = [box for _, _, box in page.texts], []
    homes = [[] for _ in boxes]
    for t in texts:
        on, i = max((shared(t["area"], box), -i) for i, box in enumerate(boxes))
        if on > 0.3:
            homes[-i].append(t)
        elif score.is_sure(t):
            out.append(("WRONG", "nothing", t["letters"]))
    for (says, way, _), own in zip(page.texts, homes):
        own = score.in_order(own, way)
        sure, got = bool(own) and all(map(score.is_sure, own)), " ".join(t["letters"] for t in own)
        good = same(says, got)
        out.append(((("right" if sure else "right, marked") if good else "WRONG" if sure or not own else "marked"), says,
                    " ¦ ".join(t["letters"] + "?" * (not score.is_sure(t)) for t in own) or "nothing"))
    return out


def shared(a, b):
    """How much of the smaller one of two boxes lies on the other."""
    wide, high = min(a[2], b[2]) - max(a[0], b[0]), min(a[3], b[3]) - max(a[1], b[1])
    size = lambda c: max((c[2] - c[0]) * (c[3] - c[1]), 1e-9)
    return wide * high / min(size(a), size(b)) if wide > 0 and high > 0 else 0.0


def asked(ask, pack):
    done = subprocess.run([ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    return [json.loads(line)["texts"] for line in done.stdout.splitlines()]


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--than", help="another build of `ask`, to hold each text against")
    ask.add_argument("--many", type=int, default=1, choices=(1, 2, 3), help="heights of a capital; there is a list only for 1")
    ask.add_argument("--chance", type=int, metavar="SEED", help="only the pages by chance, without the list")
    ask.add_argument("--pages", type=int, default=1000, help="how many of them of each kind, and a third of them of the kind `cut`")
    ask.add_argument("--tell", action="store_true", help="print each text that is not right")
    ask.add_argument("--write", action="store_true", help="make the list of what is WRONG today new")
    given = ask.parse_args()
    s = doors.Signs(ROOT / "tests/signs")
    listed = given.chance is None
    seed, many, more = (CHANCE_SEED, CHANCE_MANY, MORE) if listed else (given.chance, given.pages, given.pages)
    drawn = itertools.chain(lostpages.pages(s, given.many) if listed else (), lostpages.ends(s, seed, many), lostpages.cuts(s, seed, many // 3),
                            lostpages.bands(s, seed, more), lostpages.pale(s, seed, more))
    some, lines, pixels = list(drawn), [], bytearray()
    for number, page in enumerate(some):
        lines += page.painted(number, pixels)
    pack = ROOT / f"target/letters/lost/lost{'' if listed else given.chance}.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
    pathlib.Path(f"{pack}.bin").write_bytes(pixels)
    here = asked(given.ask, pack)
    there = asked(given.than, pack) if given.than else here
    counts, other, faults, new = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter), [], []
    for page, texts, old in zip(some, here, there, strict=True):
        now, was = grades(page, texts), grades(page, old)
        kind = page.name.split(":")[0]
        for what, says, got in was:
            other[kind][what] += 1
        for (what, says, got), times in collections.Counter(now).items():
            counts[kind][what] += times
            if what == "WRONG":
                faults.append(f"{page.name}: {says}: {got}" + f" ({times} times)" * (times > 1))
                if (what, says, got) not in was:
                    new.append(faults[-1] + "   [other: " + "; ".join(f"{g}: {r}" for g, t, r in was if t == says) + "]")
            elif given.tell and what != "right":
                print(f"{what}: {page.name}: {says}: {got}")
    for kind in counts:
        print(f"{kind:8}" + "".join(f"{counts[kind][g]:6} {g}" for g in GRADES) + (f"   [other: {', '.join(str(other[kind][g]) for g in GRADES)}]" if given.than else ""))
    total = sum(counts.values(), collections.Counter())
    print(f"lost: {len(some)} pages with signs that look like lines: " + ", ".join(f"{total[g]} {g}" for g in GRADES) + " without a mark")
    if given.than or given.many != 1 or not listed:
        shown = new if given.than else faults
        print("\n".join(shown))
        sys.exit(1 if shown else 0)
    off = doors.against(HERE / "known-lost.txt", faults, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
