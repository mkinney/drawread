"""Does a change of what "sure" means take sureness away, and nothing else? Made-up pages by chance, read by two builds of `ask`.

    python3 -I tests/judge/surer.py --than <the example ask of the build before> --seed 7 [--many 20000] [--ask <the example ask>]

Four kinds of pages, one after the other: a value alone at any angle; a value with one to three others, each at its own quarter; a line
of one to three texts with any blank between them, some with more room at a point; a size with its two limits. Each page follows from
the seed and its own number. Held against the build before, text by text:

- newly sure: a sure text that was not sure there before, with the same letters at the same place;
- newly WRONG: one of them that does not stand there;
- other letters: a page on which a text has other letters, another place or another angle, sure or not.

All three have to be 0. Then it counts the sure texts of both builds, right and WRONG; `right` is a whole text, and a sure part of a
text is counted apart, as before.py does. It shares no code with the reader. Original code, no packages.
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
import before  # noqa: E402
import doors  # noqa: E402
import gaps  # noqa: E402
import score  # noqa: E402
import sure  # noqa: E402
import turned  # noqa: E402

KINDS = ("a value alone", "a value beside others", "a line", "a size with limits")
WAYS = turned.WAYS + ("{n}", "{n}", "{k}", "{k}X{n}", "({p})", "{n},{k}", "{k}/{n}", "{n}-{n}")
WORDS = ("THRU", "REF", "M6", "TYP", "R1", "4X", "NO", "SECTION")


def value(luck):
    places = luck.randint(1, 3)
    point = f"{luck.randint(0, 99)}.{luck.randrange(10 ** places):0{places}}"
    point = point.removeprefix("0") if luck.random() < 0.3 else point
    inch = f".{luck.randint(1, 999):03}"
    return luck.choice(WAYS).format(n=luck.randint(1, 199), p=point, k=luck.randint(1, 9), inch=inch)


def page(s, faces, seed, number):
    luck = random.Random(f"surer/{seed}/{number}")
    kind = number % len(KINDS)
    if kind == 0:
        face, text, way = luck.choice(s.faces.FACES), value(luck), 5 * luck.randrange(72)
        return sure.Page(kind, f"{text} in {face}", way, turned.page(s, 0, face, text, way), [[text]])
    if kind == 1:
        face, ways = luck.choice(s.faces.FACES), (0, 0, 0, 180)
        texts = [(value(luck) if luck.random() < 0.8 else luck.choice(WORDS), luck.choice(ways)) for _ in range(luck.randint(2, 4))]
        lines = sure.stacked(s, face, texts)
        return sure.Page(kind, f"{texts} in {face}", 0, lines, [[text] for text, _ in texts])
    face, way = luck.choice(sorted(faces)), luck.choice((0, 0, 90))
    if kind == 2:
        texts = [value(luck) if luck.random() < 0.8 else luck.choice(WORDS) for _ in range(luck.randint(1, 3))]
        says = " ".join(texts)
        extra = luck.choice((0, 0, luck.uniform(0.1, 0.6)))
        if extra and "." in says:
            at = says.index(".") + luck.randint(0, 1)
            says = says[:at] + "|" + says[at:]
        # Not each font has each sign.
        face = luck.choice([name for name in sorted(faces) if all(ord(c) in faces[name].chars for c in says if c not in " |")])
        blank = sure.OWN if luck.random() < 0.4 else round(luck.uniform(0.35, 1.5), 2)
        lines, texts = sure.in_line(faces[face], says, blank, extra, way)
        return sure.Page(kind, f"{says} in {face}, blank {blank}, extra {extra:.2f}", way, lines, [texts])
    size, upper, lower = str(luck.randint(1, 199)), *(luck.choice(("", "0", "-", "+")) + f"{luck.randint(0, 1)}.{luck.randint(1, 99)}" for _ in range(2))
    place, away = (round(luck.uniform(0.5, 0.8), 2), 0.15), round(luck.uniform(0.25, 0.6), 2)
    lines, _ = before.placed(0, before.limits(faces[face], size, upper, lower, place, away), way)
    return sure.Page(kind, f"{size} with {upper} over {lower} in {face}, {place[0]} high, {away} away", way, lines, [[size], [upper], [lower]])


def key(text):
    return (text["letters"], tuple(text["area"]), text["turn"])


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--than", required=True, help="the build before")
    ask.add_argument("--seed", type=int, required=True)
    ask.add_argument("--many", type=int, default=20000)
    ask.add_argument("--wrong", action="store_true", help="name each text that is still sure and WRONG")
    given = ask.parse_args()
    s, faces = doors.Signs(ROOT / "tests/signs"), gaps.faces()
    counts, bad, lost = collections.Counter(), collections.Counter(), collections.Counter()
    step = 2000
    for start in range(0, given.many, step):
        pages = [page(s, faces, given.seed, i) for i in range(start, min(start + step, given.many))]
        pack = ROOT / f"target/letters/sure/chance-{given.seed}.pack"
        both = [sure.asked(one, pages, pack) for one in (given.than, given.ask)]
        for one, old, new in zip(pages, *both, strict=True):
            was, now = (collections.Counter(key(t) for t in texts if score.is_sure(t)) for texts in (old, new))
            more = now - was
            bad["newly sure"] += more.total()
            bad["newly WRONG"] += sum(turned.joined([k[0]]) not in one.may for k in more.elements())
            moved = collections.Counter(map(key, old)) != collections.Counter(map(key, new))
            bad["pages with other letters"] += moved
            if more or moved:
                print(f"  {one.name}, at {one.degrees} degrees: {sorted(more)} newly sure" + ", other letters" * moved)
            for when, some in (("before", was), ("now", now)):
                for letters, _, _ in some.elements():
                    got = turned.joined([letters])
                    verdict = "right" if got in one.all else "a part" if got in one.may else "WRONG"
                    counts[one.issue, when, verdict] += 1
                    if given.wrong and verdict == "WRONG" and when == "now":
                        print(f"  WRONG: {one.name}, at {one.degrees} degrees: {got}")
            lost.update(turned.joined([k[0]]) for k in (was - now).elements() if turned.joined([k[0]]) in one.all)
        print(f"{start + len(pages)} pages: {dict(bad)}", flush=True)
    for kind, name in enumerate((*KINDS, "all")):
        some = range(len(KINDS)) if kind == len(KINDS) else [kind]
        both = lambda verdict: " -> ".join(str(sum(counts[k, when, verdict] for k in some)) for when in ("before", "now"))  # noqa: E731
        print(f"{name}: sure and right {both('right')}; a sure part {both('a part')}; sure and WRONG {both('WRONG')}")
    print("right and not sure any more, most often: " + ", ".join(f"{n} {text}" for text, n in lost.most_common(30)))
    print(f"surer: {given.many} pages, seed {given.seed}: " + ", ".join(f"{bad[k]} {k}" for k in ("newly sure", "newly WRONG", "pages with other letters")))
    sys.exit(any(bad.values()))


if __name__ == "__main__":
    main()
