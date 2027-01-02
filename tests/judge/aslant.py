"""The rule of a text aslant, over all pages that the judges made: none is sure that is not sure without the rows aslant (#12).

    python3 -I tests/judge/aslant.py [PACK...]                                          these packs, or else those of all steps of ./check.sh
    python3 -I tests/judge/aslant.py --of STEP... [--since FILE]                        the packs of these steps, and only those newer than FILE
    python3 -I tests/judge/aslant.py --chance [--seed 1] [--ask A] [--other B]          four kinds of pages by chance

Each page is read as the crate reads it, and once more by `ask --level`, which looks for no row aslant. A text that is sure has to be sure
there too, with the same letters at the same place. There is no list of known faults: one is red.
As many packs are read at a time as there are cores, the big ones first. In ./check.sh, `ask` gives the first reading again when another
step has had it in the same run (examples/again).

`--chance`: what stands so that signs of two texts look like one row aslant. A number of 3 or 4 signs with a level digit in line behind it;
a number of 2 to 4 signs with a level text near its end; level digits that climb like stairs, by 10.5 to 15 degrees and by 20 to 70. The
same seed gives the same pages. `--other`: another build of `ask` in the place of `ask --level`, such as one of main; then it says too how
many pages are WRONG without a mark in each, and is red when one is here and not there. It shares no code with the reader. Original code,
no packages.
"""

import argparse
import collections
import concurrent.futures
import json
import math
import os
import pathlib
import random
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import doors  # noqa: E402
import parts  # noqa: E402
import score  # noqa: E402
import sizes  # noqa: E402
import turned  # noqa: E402

FACES = ("plain", "serif", "signs", "narrow", "typewriter", "cad")
MANY = {"a level digit in line behind a number aslant": 2000, "a level text near the end of a number aslant": 2000,
        "level digits like stairs, 10.5 to 15 degrees": 1500, "level digits like stairs, 20 to 70 degrees": 2000}
DIGITS = "0123456789"


def number(luck, many):
    return luck.choice(DIGITS[1:]) + "".join(luck.choice(DIGITS) for _ in range(many - 1))


def by_chance(s, seed, kind, i):
    """(font, [(text, degrees, where its left foot is, how high)]): it follows from the seed, the kind and its own number."""
    luck = random.Random(f"{seed}/{kind}/{i}")
    face, flat = luck.choice(FACES), luck.choice((0, 0, 90))
    if "stairs" in kind:
        low, high = (10.5, 15) if "10.5" in kind else (20, 70)
        way, step = luck.choice((1, -1)) * luck.uniform(low, high), luck.uniform(0.9, 1.5)
        at = lambda k: (k * step * math.cos(math.radians(way)), k * step * math.sin(math.radians(way)))
        return face, [(luck.choice(DIGITS[1:]), flat, *turned.turned([at(k)], flat), 1) for k in range(luck.randint(3, 4))]
    in_line = "in line" in kind
    text = number(luck, luck.randint(3, 4) if in_line else luck.randint(2, 4))
    way = luck.choice((1, -1)) * luck.randint(3, 15) * 5 + luck.choice((0, 180))
    long = max(x for _, shape in sizes.ink(s, face, text) for ring in shape for x, _ in ring)
    # Behind its last sign, with the room of a sign; in line, or up to a capital off it.
    along, off = long + luck.uniform(0.1, 0.5 if in_line else 0.9), luck.uniform(-0.2, 0.2) if in_line else luck.uniform(-1, 1)
    other = luck.choice(DIGITS[1:]) if in_line else luck.choice((number(luck, 1), number(luck, 2), f"R{number(luck, 1)}", f"Ø{number(luck, 1)}"))
    return face, [(text, way, (0, 0), 1), (other, 0, turned.turned([(along, off)], way)[0], luck.choice((0.9, 0.95, 1, 1)))]


def drawn(s, name, face, texts):
    """The lines of a page with these texts."""
    out = []
    for text, degrees, (x, y), high in texts:
        put = lambda ring: [(u * high + x, v * high + y) for u, v in turned.turned(ring, degrees)]
        out += [(nib * high, [put(ring) for ring in shape]) for nib, shape in sizes.ink(s, face, text)]
    if face in s.faces.CAD:
        return doors.drawn(name, [(nib, shape[0]) for nib, shape in out], half=s.faces.CAD[face][2])
    return doors.drawn(name, shapes=[shape for _, shape in out])


def of_steps(names, letters=doors.ROOT / "target/letters", since=None):
    """The packs that these steps made in `letters`. `since`: a file that ./check.sh made when it began. What was there before is of a run
    before, or of the long check, and does not count; and a new pack of none of these steps is red, as nobody would miss it. A step that
    has made no pack of a kind that parts.py names is always red."""
    letters, began = letters.resolve(), since.stat().st_mtime_ns if since else 0
    of_now = lambda some: [p for p in sorted({p.resolve() for p in some}) if not p.is_relative_to(letters) or p.stat().st_mtime_ns >= began]
    own = {(name, kind): of_now(letters.glob(kind)) for name in names for kind in parts.STEPS[name]}
    packs = [p for some in own.values() for p in some]
    strays = [p for p in of_now(letters.glob("**/*.pack")) if p not in packs] if since else []
    off = [f"{p.relative_to(letters)} is new and of no step in parts.py that ran" for p in strays]
    off += [f"{name} has made no pack {kind}" for (name, kind), some in own.items() if not some]
    if off:
        sys.exit("\n".join(off))
    print("aslant of:", *names)
    return packs


def read(call):
    done = subprocess.run(call, capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(f"{call[-1]}: {done.stderr.strip()}")
    return [json.loads(line) for line in done.stdout.splitlines()]


def size(pack):
    """Bytes of its lines, where a page is about as much work as its ink; the pixels of its pictures take less time each."""
    pixels = pathlib.Path(f"{pack}.bin")
    return pack.stat().st_size + (pixels.stat().st_size // 8 if pixels.exists() else 0)


def both(packs, here, there):
    """(pack, its pages as they are read, and the same pages without the rows aslant), in the order of `packs`."""
    calls = sorted(((pack, *call) for pack in packs for call in (here, there)), key=lambda call: -size(call[0]))
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count() or 1) as pool:
        running = {call: pool.submit(read, [call[1], call[0], *call[2:]]) for call in calls}
        return [(pack, running[pack, *here].result(), running[pack, *there].result()) for pack in packs]


def sure(said):
    return collections.Counter((t["letters"], tuple(t["area"])) for t in said["texts"] if score.is_sure(t))


def new(here, there):
    """The texts that are sure here and not there."""
    return [letters for letters, _ in (sure(here) - sure(there)).elements()]


def wrong(said, texts):
    """The sure texts with a digit that are none of those that stand on the page."""
    there = {sizes.plain(text) for text, *_ in texts}
    return [t for t in (sizes.plain(letters) for letters, _ in sure(said)) if t not in there and any(c.isdigit() for c in t)]


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("packs", nargs="*", type=pathlib.Path)
    ask.add_argument("--of", nargs="+", default=[], help="steps of ./check.sh; what has no packs of its own is passed over")
    ask.add_argument("--since", type=pathlib.Path, help="only packs that are newer than this file, and each of them has to be of these steps")
    ask.add_argument("--chance", action="store_true")
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--many", type=float, default=1, help="so many times as many pages")
    ask.add_argument("--ask", default=str(doors.ROOT / "target/release/examples/ask"))
    ask.add_argument("--other", help="the example `ask` of another build")
    given = ask.parse_args()
    packs, pages = given.packs, []
    if given.chance:
        s = doors.Signs(doors.ROOT / "tests/signs")
        pages = [(kind, *by_chance(s, given.seed, kind, i)) for kind, many in MANY.items() for i in range(int(many * given.many))]
        packs = [doors.ROOT / f"target/letters/turned/aslant-{given.seed}.pack"]
        packs[0].parent.mkdir(parents=True, exist_ok=True)
        lines = (line for i, (_, face, texts) in enumerate(pages) for line in drawn(s, i, face, texts))
        packs[0].write_text("\n".join(lines) + "\n", encoding="utf-8")
    packs = packs or of_steps([name for name, some in parts.STEPS.items() if some and name in (given.of or parts.STEPS)], since=given.since)
    off, counts, many = [], collections.defaultdict(collections.Counter), 0
    for pack, here, there in both(packs, (given.ask,), (given.other,) if given.other else (given.ask, "--level")):
        for i, (a, b) in enumerate(zip(here, there, strict=True)):
            many += 1
            more = new(a, b)
            if more:
                off.append(f"{pack.name}, page {a['name']}: {' and '.join(more)} sure here and not there")
            if pages:
                kind, face, texts = pages[i]
                mine, its = wrong(a, texts), wrong(b, texts)
                right = {sizes.plain(text) for text, *_ in texts}
                lost = [letters for letters, _ in (sure(b) - sure(a)).elements() if sizes.plain(letters) in right]
                counts[kind].update({"pages": 1, "there": bool(its), "here": bool(mine), "new": bool(set(mine) - set(its)), "lost": bool(lost)})
    for kind, n in counts.items():
        print(f"{kind}: {n['pages']} pages, WRONG without a mark {n['here']}, without the rows aslant {n['there']}, here and not there {n['new']};"
              f" a right text that was sure there is not sure here {n['lost']}")
    print("\n".join(off[:60]))
    print(f"aslant: {many} pages in {len(packs)} packs, {len(off)} with a text that is sure only with the rows aslant")
    sys.exit(1 if off or not many else 0)


if __name__ == "__main__":
    main()
