"""Letters whose only difference from another one is one weak stroke, by chance (issue #38): an E with a pale middle bar is a C.

    python3 -I tests/judge/weak.py [--seed 1] [--rounds 12] [--ask <the example ask>] [--than <another ask>] [--worst 40] [--write]

Each page is a picture of one word at 100, 150 or 200 pixels to the inch, written by a light pen in narrow or usual letters. One letter of
it has a stroke that is pale, thin, broken or short; the ink of that stroke is always there, and darker than the grain of the paper.
`whole`: the same word with all strokes as they should be. `other`: the word with the letter that it could be taken for, where nothing
is missing: it shows what the rule costs.

What is WRONG without a mark has to be what known-weak.txt says, with the seed 1 and the usual rounds; else there is no list. `--than`
asks another build about the same pages and prints its counts too, with what only one of the two is sure of. It shares no code with the
reader. Original code, no packages.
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
sys.path[:0] = [str(HERE), str(ROOT / "tests/signs")]
import cases as signs_cases  # noqa: E402
import doors  # noqa: E402
import paint  # noqa: E402
import signs  # noqa: E402

ROUNDS = 12
O = signs.bow(0.3, 0.5, 0.3, 0.5, 90, 450)
# The letter, what it can be taken for, its strokes, its weak stroke, words in which it stands at the place of the star, and how much they
# lean, where they do.
FORMS = (
    ("E", "C", [[(0.5, 1), (0, 1), (0, 0), (0.5, 0)]], [(0, 0.52), (0.42, 0.52)], "*-* HOL* R*F D*PTH"),
    ("E", "C", [signs.bow(0.32, 0.5, 0.32, 0.5, 50, 310)], [(0, 0.5), (0.42, 0.5)], "*-* HOL* R*F D*PTH"),
    ("E", "F", [[(0.5, 1), (0, 1), (0, 0)], [(0, 0.52), (0.42, 0.52)]], [(0, 0), (0.5, 0)], "*-* HOL* D*PTH"),
    ("G", "C", [signs.bow(0.34, 0.5, 0.34, 0.5, 45, 340)], [(0.68, 0.42), (0.36, 0.42)], "*-* GA*E"),
    ("P", "F", [[(0.45, 1), (0, 1), (0, 0)], [(0, 0.5), (0.45, 0.5)]], signs.bow(0.35, 0.75, 0.2, 0.25, 80, -80), "*-* TA* DEE*"),
    ("R", "P", [[(0, 0), (0, 1), (0.3, 1), *signs.bow(0.3, 0.75, 0.22, 0.25, 90, -90), (0, 0.5)]], [(0.25, 0.5), (0.52, 0)], "*5 *12 TH*U"),
    # The same with a steep leg, as in Arimo and Routed Gothic. Its words are its own, so that a fault says which R it is.
    ("R", "P", [[(0, 0), (0, 1), (0.3, 1), *signs.bow(0.3, 0.75, 0.22, 0.25, 90, -90), (0, 0.5)]], [(0.34, 0.5), (0.52, 0)], "*8 *25 *EF"),
    # In slanted lettering, as in Routed Gothic Italic: the whole word leans, and the leg of the R stands upright.
    ("R", "P", [[(0, 0), (0, 1), (0.3, 1), *signs.bow(0.3, 0.75, 0.22, 0.25, 90, -90), (0, 0.5)]], [(0.33, 0.5), (0.53, 0)], "*3 *32 *AD", 0.4),
    ("Q", "O", [O], [(0.34, 0.25), (0.64, -0.06)], "*-* S*"),
    ("B", "3", [[(0.04, 1), (0.3, 1), *signs.bow(0.3, 0.76, 0.22, 0.24, 90, -90), (0.1, 0.52)], [(0.3, 0.52), *signs.bow(0.3, 0.26, 0.26, 0.26, 90, -90), (0.04, 0)]], [(0, 0), (0, 1)], "*-* *5"),
    ("8", "3", [signs.bow(0.28, 0.76, 0.24, 0.24, 140, -90), signs.bow(0.28, 0.26, 0.27, 0.26, 90, -140)],
     [*signs.bow(0.28, 0.76, 0.24, 0.24, 140, 270), *signs.bow(0.28, 0.26, 0.27, 0.26, 90, 220)], "2* *5 *.25"),
    ("8", "0", [[*signs.bow(0.28, 0.74, 0.24, 0.26, -35, 215), *signs.bow(0.28, 0.28, 0.28, 0.28, 145, 395)]], [(0.06, 0.52), (0.5, 0.52)], "2* 1*5 *.25"),
    ("7", "1", [[(0.5, 1), (0.2, 0)]], [(0, 1), (0.5, 1)], "2* *5 *.25"),
    ("Ø", "0", [O], [(0.02, -0.08), (0.58, 1.08)], "*12 *25 *6.5"),
    ("±", "+", [[(0, 0.6), (0.56, 0.6)], [(0.28, 0.32), (0.28, 0.88)]], [(0, 0.1), (0.56, 0.1)], "25*2 12*3"),
    ("I", "L", [[(0.2, 1), (0.2, 0)], [(0.2, 0), (0.42, 0)]], [(0.0, 1), (0.42, 1)], "D*A P*N SL*T"),
    ("Z", "%", [[(0.02, 1), (0.52, 1)], [(0, 0), (0.55, 0)]], [(0.52, 1), (0, 0)], "*-* SI*E"),
)
NAMES = signs_cases.NAMES | {"+": "plus"}
KINDS = ("pale", "thin", "broken", "short")
GAP = 0.26


def cut(points, a, b):
    """The part of a stroke from `a` to `b`, in parts of its length."""
    long = [((q[0] - p[0]) ** 2 + (q[1] - p[1]) ** 2) ** 0.5 for p, q in zip(points, points[1:])]
    whole, at, out = sum(long), 0.0, []
    for p, q, n in zip(points, points[1:], long):
        lo, hi = max(at, a * whole), min(at + n, b * whole)
        if lo < hi:
            on = lambda t: (p[0] + (q[0] - p[0]) * (t - at) / n, p[1] + (q[1] - p[1]) * (t - at) / n)
            out += [on(lo), on(hi)] if not out else [on(hi)]
        at += n
    return out


def weakened(stroke, kind, luck):
    """[(points, how wide, how dark)]: what is left of a stroke."""
    if kind == "pale":
        return [(stroke, 1.0, luck.uniform(0.2, 0.6))]
    if kind == "thin":
        return [(stroke, luck.uniform(0.3, 0.5), 1.0)]
    if kind == "short":
        return [(cut(stroke, 0, luck.uniform(0.35, 0.7)), 1.0, 1.0)]
    room = luck.uniform(0.25, 0.5)
    at = luck.uniform(0.0, 1 - room)
    return [(part, 1.0, 1.0) for part in (cut(stroke, 0, at), cut(stroke, at + room, 1)) if len(part) > 1]


class Case:
    def __init__(self, number, seed, form, word, kind):
        luck = random.Random(f"{seed}/{form[0]}{form[1]}/{word}/{kind}/{number}")
        self.letter, self.taken, strong, weak, _, *lean = form
        lean = lean[0] if lean else 0.0
        self.kind, self.dpi = kind, luck.choice((100, 150, 200))
        self.says = word.replace("*", self.taken if kind == "other" else self.letter)
        narrow, self.mm = luck.choice((0.6, 0.75, 1.0)), luck.uniform(2.5, 4.0)
        cap, half = self.mm / 25.4 * self.dpi, luck.uniform(0.035, 0.06)
        star = luck.choice([i for i, c in enumerate(word) if c == "*"])
        shapes, at = [], 0.0
        for i, c in enumerate(word):
            own = [(s, 1.0, 1.0) for s in strong]
            if c == "*" and kind == "other":
                own = [(list(s), 1.0, 1.0) for _, s in self.plain(self.taken)]
            elif c == "*":
                own += weakened(weak, kind, luck) if i == star and kind != "whole" else [(weak, 1.0, 1.0)]
            else:
                own = [(list(s), 1.0, 1.0) for _, s in self.plain(c)]
            own = [([(x + lean * y, y) for x, y in s], wide, dark) for s, wide, dark in own]
            xs = [x for s, _, _ in own for x, _ in s]
            shapes += [([((x - min(xs)) * narrow + at, y) for x, y in s], wide, dark) for s, wide, dark in own]
            at += (max(xs) - min(xs)) * narrow + GAP
        room = 1.0
        self.w, self.h = int((at - GAP + 2 * room) * cap) + 1, int((1.2 + 2 * room) * cap) + 1
        paper = paint.Paper(self.w, self.h)
        for points, wide, dark in shapes:
            points = [((x + room) * cap, (1.1 - y + room) * cap) for x, y in points]
            for p, q in zip(points, points[1:]):
                paper.segment(p, q, half * wide * cap, dark)
        if luck.random() < 0.6:
            paper.soft()
        self.grey = paper.grey(luck, luck.uniform(228, 252), luck.uniform(20, 110), luck.uniform(2, 9), luck.uniform(0, 0.15))

    @staticmethod
    def plain(c):
        return signs.strokes(NAMES.get(c, c), 1 if c == "1" else 0)

    def __str__(self):
        return f"{self.says}, {self.letter} or {self.taken}, {self.kind}, {self.mm:.1f} mm at {self.dpi}"

    def page(self, number, pixels):
        k = 72 / self.dpi
        out = [f"case {number}", f"size {self.w * k:.3f} {self.h * k:.3f}", f"p {self.w} {self.h} {len(pixels)} {k:.6f} 0 0 {k:.6f} {k / 2:.6f} {k / 2:.6f}", "end"]
        pixels += self.grey
        return out


def cases(seed, rounds):
    every = [(form, word) for form in FORMS for word in form[4].split()]
    for form, word in every:
        for kind in (*KINDS, "whole", *["other"] * (form[1] != "%")):  # tests/signs has no %
            yield from (Case(n, seed, form, word, kind) for n in range(rounds))


def grade(says, said):
    """(the grade, what was read). Blanks and the size of a letter are not judged, and a 0 and an O are the same ink here."""
    texts = doors.in_order(said["texts"])
    same = lambda t: "".join(t.split()).upper().replace("O", "0").replace("I", "1")
    got = "".join("".join(t["letters"].split()) for t in texts)
    marked = not all(map(doors.sure, texts)) or "\ufffd" in got
    if not texts:
        return "nothing", got
    if same(got) == same(says):
        return "right, marked" if marked else "right", got
    return "wrong, marked" if marked else "WRONG", got


def asked(ask, pack, every):
    done = subprocess.run([ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    return [grade(c.says, json.loads(line)) for c, line in zip(every, done.stdout.splitlines(), strict=True)]


def table(every, graded):
    grades = ("right", "right, marked", "wrong, marked", "WRONG", "nothing")
    counts = collections.Counter()
    for c, (what, _) in zip(every, graded):
        group = c.kind if c.kind in ("whole", "other") else "weak"
        counts[group, what] += 1
        counts[f"  {c.letter} or {c.taken}, {group}", what] += 1
    groups = sorted({g for g, _ in counts}, key=lambda g: (g.startswith(" "), g))
    for g in groups:
        print(f"{g}: " + ", ".join(f"{counts[g, what]} {what}" for what in grades))
    return " / ".join(str(sum(counts[g, what] for g in ("weak", "whole", "other"))) for what in grades)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--rounds", type=int, default=ROUNDS)
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--than", help="another build of ask, for the same pages")
    ask.add_argument("--worst", type=int, default=40)
    ask.add_argument("--write", action="store_true", help="make the list of what is WRONG without a mark today new")
    given = ask.parse_args()
    every, pixels = list(cases(given.seed, given.rounds)), bytearray()
    pages = [c.page(i, pixels) for i, c in enumerate(every)]
    pack = ROOT / "target/letters/weak/weak.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(line for page in pages for line in page) + "\n", encoding="utf-8")
    pathlib.Path(f"{pack}.bin").write_bytes(pixels)
    now = asked(given.ask, pack, every)
    if given.than:
        was = asked(given.than, pack, every)
        print(f"the other build: {table(every, was)}\n")
        for what, one, two in (("right and sure only there", was, now), ("WRONG without a mark only here", now, was)):
            good = "right" if what.startswith("right") else "WRONG"
            only = [(c, a, b) for c, a, b in zip(every, one, two) if a[0] == good and b[0] != good]
            print(f"{what}: {len(only)}")
            print("\n".join(f"  {c}: {a[1]}, {b[0]}" for c, a, b in only[:given.worst]))
    sums = table(every, now)
    print(f"weak: {len(every)} pages, seed {given.seed}, right / right, marked / wrong, marked / WRONG / nothing: {sums}")
    faults = [f"{c}: {got}" for c, (what, got) in zip(every, now) if what == "WRONG"]
    if (given.seed, given.rounds) != (1, ROUNDS):
        print("\n".join(faults[:given.worst]))
        return
    off = doors.against(HERE / "known-weak.txt", faults, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off[:given.worst]))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
