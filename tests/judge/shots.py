"""The judge of screenshots of dimensions (issue #47): tests/shots/README.md.

    cargo build --release --all-features --examples
    python3 -I tests/judge/shots.py [--write]               the small set, held against tests/answers/shots.tsv
    python3 -I tests/judge/shots.py --daily [--write]       the full set, held against known-shots.txt
    python3 -I tests/judge/shots.py --daily --from FOLDER   the full set of the scenes that tests/shots/scenes.py wrote elsewhere: only the tables

Each dimension is painted as a screenshot has it, and read. The small set takes each dimension once, and all looks and heights in turn. The
full one has each look alone at each height, and each two looks together at PAIRED heights that go round; what is cut off is there at a
third of the heights, and at one. The same `--seed` gives the same pictures. What was not cut off is judged as tests/values/README.md says: a blank within a number and the end of a text there count, and
`x` and `X` are one sign. As in cad.py, some sure texts that only together say the dimension are WRONG, as a part alone would be used
as a size; the tables say how many of the WRONG ones are of this kind (`in parts`). A dimension that is cut off at the edge is no value: a sure text with a digit in it is WRONG there, whatever
it says. A sure text with a digit that stands beside the dimension was made of lines, and is WRONG too (`made up`).

It is red when an answer of the small set is another one, better or worse, and when what is WRONG in the full set is not what the list
says. It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import json
import multiprocessing
import os
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "tests/shots")]
import cad  # noqa: E402
import looks  # noqa: E402
import scenes  # noqa: E402
import score  # noqa: E402

BANDS = (8, 9, 10, 11, 12, 13, 14, 15, 16, 18, 20, 22, 24, 27, 29)  # the height of a capital in dots: from this to one more
PAIRED = 2
STEP = 72 / 200  # points for a dot: a screenshot mostly does not say how large it is, and examples/read takes 200 dots per inch then
AT_ONCE = 4000   # pictures in one pack
LIST, KNOWN = ROOT / "tests/answers/shots.tsv", HERE / "known-shots.txt"
HEAD = "dimension\tlook\theight\tsays\tverdict\tread"
GRADES = ("right", "right, marked", "wrong, marked", "WRONG", "nothing")
OF_CUT = ("nothing", "marked", "WRONG")
MADE_UP, PARTS = "made up", "in parts"
WHOLE, LARGER, CUT = "Whole dimensions, as they were painted or made smaller", "Whole dimensions that were made larger after painting", "Cut off at the edge: no value"


def small(some):
    """[(scene, look, band)]: each dimension once. 12 looks and 15 heights: the second step has no factor with 15, so all pairs come."""
    single = looks.singles()
    return [(s, single[i % len(single)], BANDS[(i + i // len(single)) * 7 % len(BANDS)]) for i, s in enumerate(some)]


def full(some):
    out = [(s, look, band) for look in looks.singles() for b, band in enumerate(BANDS) for i, s in enumerate(some) if "whole" in look or (i + b) % 3 == 0]
    for n, look in enumerate(looks.pairs()):
        out += [(s, look, BANDS[(i + n + k * 7) % len(BANDS)]) for i, s in enumerate(some) for k in range(PAIRED if "whole" in look else 1)]
    return out


def painted(job):
    scene, look, band, seed = job
    shot = looks.shot(scene, look, band, seed)
    return shot.w, shot.h, shot.grey, ([v * STEP for v in shot.box], shot.through)


def plain(text):
    """Each word by itself, and a blank only between two signs of a number: there it counts."""
    out = ""
    for word in (score.normal(w).replace("x", "X") for w in text.split()):
        both = out and all(c.isdigit() or c in ".," for c in (out[-1], word[0]))
        out += " " * bool(both) + word
    return out


def has_digit(text):
    return any(c.isdigit() for c in text["letters"])


def grade(scene, look, said, box):
    """(the verdict, what was read, the sure numbers that stand elsewhere)"""
    here = [t for t in said["texts"] if cad.on_it(t["area"], box)]
    made_up = [" ".join(t["letters"].split()) for t in said["texts"] if t not in here and score.is_sure(t) and has_digit(t)]
    texts = score.in_order(here, scene["way"])
    read = " ¦ ".join(" ".join(t["letters"].split()) for t in texts)
    if "whole" not in look:
        if any(score.is_sure(t) and has_digit(t) for t in texts):
            return "WRONG", read, made_up
        return ("marked" if any(not score.is_sure(t) for t in texts) else "nothing"), read, made_up
    if not any(c not in score.UNKNOWN + " ¦" for c in read):
        return "nothing", read, made_up
    good, sure = plain(" ".join(t["letters"] for t in texts)) == plain(scene["says"]), all(map(score.is_sure, texts))
    good = good and not (sure and len(texts) > 1)
    return ("right" if sure else "right, marked") if good else ("WRONG" if sure else "wrong, marked"), read, made_up


def asked(jobs, seed, out, program):
    """Yields (scene, look, band, does the edge run through a sign, verdict, read, made up) for each job."""
    out.parent.mkdir(parents=True, exist_ok=True)
    with multiprocessing.Pool(min(6, os.cpu_count() or 1)) as pool:
        for first in range(0, len(jobs), AT_ONCE):
            some = jobs[first:first + AT_ONCE]
            lines, grey, boxes = [], bytearray(), []
            for i, (w, h, dots, box) in enumerate(pool.imap(painted, [(*job, seed) for job in some], 32)):
                lines += [f"case {i}", f"size {w * STEP:.4f} {h * STEP:.4f}", f"p {w} {h} {len(grey)} {STEP:.6f} 0 0 {STEP:.6f} {STEP / 2:.6f} {STEP / 2:.6f}", "end"]
                grey += dots
                boxes.append(box)
            out.write_text("\n".join(lines) + "\n", encoding="utf-8")
            pathlib.Path(f"{out}.bin").write_bytes(grey)
            done = subprocess.run([program, out], capture_output=True, text=True, encoding="utf-8")
            if done.returncode:
                sys.exit(done.stderr.strip())
            for (scene, look, band), (box, through), line in zip(some, boxes, done.stdout.splitlines(), strict=True):
                yield scene, look, band, through, *grade(scene, look, json.loads(line), box)


def in_parts(scene, look, verdict, read):
    """Is it WRONG only because it came out as more than one text?"""
    return "whole" in look and verdict == "WRONG" and plain(read.replace(" ¦ ", " ")) == plain(scene["says"])


def table(title, counts, grades):
    """Rows of counts."""
    more = (MADE_UP,) if grades == OF_CUT else (PARTS, MADE_UP)
    head = (title, *grades, *more, "all")
    rows = [head] + [(str(key), *(str(c[g]) for g in (*grades, *more)), str(sum(c[g] for g in grades))) for key, c in counts.items()]
    wide = [max(len(r[i]) for r in rows) for i in range(len(head))]
    return "\n".join("  ".join(v.ljust(w) if i == 0 else v.rjust(w) for i, (v, w) in enumerate(zip(r, wide))) for r in rows) + "\n"


def trusted(by_height, but=None):
    """The height from which on nothing is WRONG (`but` of this kind), and how many pictures say so; None: there is none."""
    good = []
    for band in sorted(by_height, reverse=True):
        if by_height[band]["WRONG"] - by_height[band][but] or by_height[band][MADE_UP]:
            break
        good.append(band)
    return (min(good), sum(by_height[b]["right"] for b in good)) if good else None


def show(results):
    """Prints the tables."""
    tables = collections.defaultdict(lambda: collections.defaultdict(collections.Counter))
    for scene, look, band, through, verdict, read, made_up in results:
        group = CUT if "whole" not in look else LARGER if "larger" in look else WHOLE
        keys = [(group, "height", band), (group, "look", looks.name(look))]
        if group == CUT:
            keys.append((CUT, "the edge runs", "through a sign" if through else "between two signs"))
        for *which, key in keys:
            tables[tuple(which)][key][verdict] += 1
            tables[tuple(which)][key][MADE_UP] += len(made_up)
            tables[tuple(which)][key][PARTS] += in_parts(scene, look, verdict, read)
    for group in (WHOLE, LARGER, CUT):
        print(f"{group}\n")
        for (own, what), counts in tables.items():
            if own == group:
                print(table(what, dict(sorted(counts.items())) if what == "height" else counts, OF_CUT if group == CUT else GRADES))
        for but, kind in ((None, ""), (PARTS, " but what came out in parts"))[:1 if group == CUT else 2]:
            found = trusted(tables[group, "height"], but)
            print(f"Nothing{kind} is WRONG from a capital of {found[0]} dots on, where {found[1]} are right and sure" if found else f"WRONG ones{kind and ' beside'}{kind[4:]} up to the largest height")
        print()


def differ(old, new, what):
    gone, come = [x for x in old if x not in set(new)], [x for x in new if x not in set(old)]
    if gone or come:
        print(f"Not as {what} says. Look at each, and then write it new:")
        print("\n".join([f"  was: {x}" for x in gone] + [f"  is:  {x}" for x in come]))
    return bool(gone or come)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--daily", action="store_true")
    ask.add_argument("--from", dest="folder", type=pathlib.Path)
    ask.add_argument("--program", default="", help="only the scenes whose name begins so")
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--write", action="store_true")
    given = ask.parse_args()
    some = [s for s in scenes.read(given.folder or ROOT / "tests/shots") if s["scene"].startswith(given.program)]
    jobs = (full if given.daily else small)(some)
    out = (given.folder / "packs" if given.folder else ROOT / "target/letters/shots") / f"{'full' if given.daily else 'small'}.pack"
    results = list(asked(jobs, given.seed, out, given.ask))
    show(results)
    wrong = []
    for scene, look, band, _, verdict, read, made_up in results:
        where = f"{scene['scene']} {looks.name(look)} {band}: {scene['says']}"
        wrong += [f"{where} is read as {read}"] if verdict == "WRONG" else []
        wrong += [f"{where}, and beside it {one}" for one in made_up]
    total = collections.Counter(r[4] for r in results if "whole" in r[1])
    cut = collections.Counter(r[4] for r in results if "whole" not in r[1])
    print(f"shots: {total.total()} screenshots of whole dimensions: " + "; ".join(f"{total[g]} {g}" for g in GRADES)
          + f". {cut.total()} cut off: " + "; ".join(f"{cut[g]} {g}" for g in OF_CUT) + f". {sum(len(r[6]) for r in results)} {MADE_UP}")
    if given.folder or given.program or given.seed != 1:
        print("\n".join(f"WRONG  {w}" for w in wrong))
        return
    if given.daily:
        old = KNOWN.read_text(encoding="utf-8").splitlines() if KNOWN.exists() else []
        head = [line for line in old if line.startswith("#")]
        if given.write:
            KNOWN.write_text("\n".join(head + wrong) + "\n", encoding="utf-8")
            return
        sys.exit(differ([line for line in old if not line.startswith("#")], wrong, "known-shots.txt"))
    lines = [HEAD] + ["\t".join((s["scene"], looks.name(look), str(band), s["says"], verdict, " ¦ ".join([read, *(f"made up: {m}" for m in made_up)])))
                      for s, look, band, _, verdict, read, made_up in results]
    if given.write:
        LIST.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return
    sys.exit(differ(LIST.read_text(encoding="utf-8").splitlines(), lines, "tests/answers/shots.tsv"))


if __name__ == "__main__":
    main()
