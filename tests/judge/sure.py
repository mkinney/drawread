"""Is any text sure and wrong? Each example that a review left in an open issue, drawn again (issue #2 has the table).

    python3 -I tests/judge/sure.py [--ask <the example ask>] [--than <the example ask of another build>] [--all] [--write]

An example is a page: what stands there, in which font, at which angle, and which issue has it. Four verdicts, for the page as a whole:

- WRONG: a sure text that does not stand there. A part of a number is none that stands there.
- GONE: all that was read is sure and right, and something that stands there was not read.
- marked: not right, and each text that is wrong has a mark.
- right: all that stands there was read, sure or not.

known-sure.txt names those that are WRONG or GONE today; the judge is red when one is new, and when one went. It shares no code with
the reader. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE)]
import before  # noqa: E402
import beside  # noqa: E402
import doors  # noqa: E402
import gaps  # noqa: E402
import score  # noqa: E402
import turned  # noqa: E402

GRADES = ("WRONG", "GONE", "marked", "right, marked", "right")
OWN = None  # the blank of the font

# (issue, the value, {font: angles}): one value alone, its signs 0.24 of a capital apart, as turned.py draws it.
ALONE = [
    (12, "130.2", {"typewriter": (25, 30, 60, 65, 115, 120, 330, 335)}),
    (12, "132.467", {"narrow": (25, 30, 35, 60, 65, 115, 120, 125, 330, 335)}),
    (12, "138.140", {"signs-2": (25, 30, 115, 120)}),
    (12, "R133.470", {"serif": (25, 30, 65, 70, 115, 120, 335, 340)}),
    (12, "M42X1.3", {"plain": (25, 30, 115, 120)}),
    (12, "74.098", {"signs-2": (65, 335)}),
    (12, "5XØ7.54", {"cad": (35,)}),
    (13, "196", {"typewriter": (160, 165, 170, 175, 180, 185, 190, 195, 200)}),
    (13, "51", {"signs": (170, 175, 260)}),
    (13, "68°", {"cad-narrow": (155, 160, 245)}),
    (13, "98°", {"stencil-slanted": (185, 275)}),
    (13, "Ø53", {"mono": (185, 190, 195, 200, 205, 210, 215, 220)}),
    (13, "M165", {"cad": (185, 275)}),
    (13, "M88", {"hand-2": (175, 265)}),
    (25, "5°", {"serif": (70, 150, 340), "signs-3": (145, 345)}),  # S°, °S, S°; °s, s°
    (27, "140.04", {"signs-2": (30, 60, 120, 330)}),
    (27, "3XØ94.2", {"stencil-narrow": (30, 35, 60, 120, 125, 330)}),
    (27, "3XØ169.2", {"cad": (35, 40, 125)}),
    (27, "Ø138.844", {"cad": (40, 50, 130, 320)}),
]
# The same ink as another number that stands level: no reader can tell the two apart on a page with nothing else.
TRAPS = [(13, value, 180) for value in ("6", "9", "66", "99", "1")]

# (issue, the value, its angle, the angle of the 47 beside it, fonts). Where the issue says so, the value is drawn alone too.
CAD, SLANTED, NARROW = "cad", "cad-slanted", "cad-narrow"
HEADS = [
    (32, "77", 180, (None, 0), (CAD, "stencil-narrow", "mono", "serif", "typewriter", "stencil-cut", "signs", "signs-2")),
    (32, "37", 180, (None, 0), ("mono", "serif", "typewriter", "stencil-cut", "signs", "signs-2")),
    (32, "57", 180, (None, 0), (CAD, "serif", "signs", "signs-2")),
    (32, "61", 176, (180,), (CAD, NARROW)),
    (32, "81", 176, (180,), (CAD,)),
    (32, "06", 176, (180,), ("mono",)),
    (32, "S1", 180, (180,), ("typewriter",)),
    (32, "S1", 176, (180,), ("signs", "signs-2")),
    (35, "(93)", 180, (None, 0), (SLANTED, "signs", "signs-2")),
    (35, "[93]", 180, (None, 0), ("signs", "signs-2")),
    (35, "3/8", 180, (None, 0), ("signs-2",)),
    (35, "93/96", 180, (None, 0), ("mono", "signs-2")),
    (35, "1,6", 180, (None, 0), (CAD, NARROW, "stencil-narrow")),
    (35, "Ø1,6", 180, (None, 0), (CAD, NARROW, "stencil-narrow")),
    (35, "9,3", 180, (None, 0), (SLANTED, NARROW, "signs", "signs-2")),
    (35, "93,5", 180, (None, 0), ("signs", "signs-2")),
    (35, "93-96", 180, (None, 0), (SLANTED, NARROW, "signs")),
    (35, "□93", 180, (None, 0), ("signs-2",)),
    (35, "5", 180, (None, 0), (CAD, "serif")),
    (36, "3X3", 180, (None, 0), (NARROW, SLANTED, "hand-2", "mono", "signs", "signs-2", "typewriter")),
    (36, "3", 180, (None, 0), (NARROW, SLANTED, "mono", "signs", "signs-2", "stencil-cut", "typewriter")),
    (36, "55", 180, (None, 0), (CAD, "hand-2", "serif", "signs", "signs-2", "signs-3")),
    (36, "35", 180, (None, 0), ("hand-2", "signs", "signs-2")),
    (36, "53", 180, (None, 0), ("hand-2", "signs", "signs-2")),
    (36, "25", 180, (None, 0), ("signs-3",)),
    (36, "52", 180, (None, 0), ("signs-3",)),
    (36, "3°", 180, (None, 0), ("mono",)),
    (36, "5", 180, (None, 0), ("stencil-narrow",)),
    (36, "Ø3", 180, (None, 0, 180), ("mono",)),
    (36, "SØ3", 180, (None, 0), ("hand-2",)),
    (36, "Ø53°", 180, (None, 0), ("hand-2",)),
]

# (issue, the texts of one line, the blanks between them in digits, the extra room at a point, angles, fonts). `7.|5` is one number
# with that much extra room at the bar.
BOTH = (0, 90)
LINES = [
    (19, "7.|5 M6", (OWN,), 0.5, (0,), ("Cousine",)),
    (19, "7.|5 THRU", (OWN,), 0.5, (0,), ("Cousine",)),
    (19, "7.|5", (OWN,), 0.6, (0,), ("Cousine",)),
    (19, "7.|5", (OWN,), 1.0, (0,), ("plain",)),
    (19, "7|.5", (OWN,), 0.5, (0,), ("Cousine",)),
    (19, "3, 4", (OWN,), 0, BOTH, ("plain",)),
    (19, "7. 2", (0.38, 0.5, 0.7, 0.9), 0, BOTH, ("hand-3",)),
    (24, "1 .5", (OWN,), 0, (0,), ("stencil-narrow", "narrow-2", "slanted", "PathwayGothicOne")),
    (24, "11 .250", (OWN,), 0, BOTH, ("stencil-narrow", "slanted", "PathwayGothicOne")),
    (24, "2 .5", (OWN,), 0, BOTH, ("stencil-slanted",)),
    (24, "7 .5", (OWN,), 0, BOTH, ("stencil-slanted",)),
    (24, "1.5 2.5", (OWN,), 0, (0, 90, 20, 65), ("hand-2", "narrow-2", "PathwayGothicOne")),
    (27, "11 21", (OWN,), 0, BOTH, ("stencil-narrow", "narrow-2")),
    (27, "1 6", (OWN,), 0, BOTH, ("narrow", "narrow-2")),
    (27, "12 3.5 R1", (OWN,), 0, BOTH, ("hand-2", "narrow-2")),
    (27, "12 3.5 R1", (OWN,), 0, (0,), ("slanted",)),
    (27, "1,5", (OWN,), 0, (90,), ("hand-1", "PathwayGothicOne")),
    (27, "12 3.5 R1", (1.5, 3), 0, (90,), ("PathwayGothicOne",)),
    (27, "12 3.5 R1", (1.5,), 0, (90,), ("Questrial",)),
    (27, "12 3.5 R1", (0.8, 1.5, 3), 0, (90,), ("stencil-round",)),
    (27, "21.1 M6", (0.8, 1.5, 3), 0, BOTH, ("stencil-cut",)),
    (27, "2. 8", (0.6, 0.8, 1.1), 0, (0,), ("stencil-cut",)),
    (27, "16 .125", (0.45, 0.65, 0.85), 0, (90,), ("Questrial",)),
    (30, ".02", (OWN,), 0, BOTH, ("typewriter-2",)),
    (30, ".03", (OWN,), 0, BOTH, ("typewriter-2",)),
    (30, ".8", (OWN,), 0, (0,), ("typewriter-2",)),
    (30, "78 .02", (3,), 0, (0,), ("typewriter-2",)),
    (30, "8.8 8. 8.3 28.402", (1, 2), 0, (90,), ("hand-3",)),
]
# (issue, size, upper and lower limit, how high and how far apart, how far away, fonts), level and read from the right.
SMALL = (0.55, 0.15)
LIMITS = [(30, "195", upper, lower, SMALL, 0.25, ("plain",)) for upper, lower in (("5", "-.25"), ("5", "-.01"), ("+0.5", "-.25"))]
# The cases that #2 asks for: plus and minus, two above zero, two below, 0 above, 0 below, a fit with its limits; and `4` with a 0 below.
KINDS = (("25", "+0.2", "-0.1"), ("25", "+0.3", "+0.1"), ("25", "-0.1", "-0.3"), ("25", "0", "-0.2"), ("25", "+0.2", "0"), ("25H7", "+0.021", "0"), ("4", "+0.1", "0"))
LIMITS += [(2, *kind, (high, 0.15), away, ("plain", "narrow", "stencil-round", "serif")) for kind in KINDS for high in (0.55, 0.7) for away in (0.25, 0.4)]


class Page:
    """An example with its lines for `ask`, and all that a sure text on it may say."""

    def __init__(self, issue, name, degrees, lines, rows):
        self.issue, self.name, self.degrees, self.lines = issue, f"{name}, at {degrees} degrees", degrees, lines
        self.all = [turned.joined(row) for row in rows]
        self.may = {turned.joined(row[i:k]) for row in rows for k in range(len(row) + 1) for i in range(k)}


def stacked(s, face, texts):
    """The lines of a page with these texts [(text, degrees)] below each other."""
    parts = [beside.ink(s, face, text, way, 0, -beside.LINE * i) for i, (text, way) in enumerate(texts)]
    strokes, shapes = ([one for part in parts for one in part[kind]] for kind in (0, 1))
    return doors.drawn(0, strokes, shapes, half=s.faces.CAD[face][2] if face in s.faces.CAD else 0.05)


def in_line(face, says, blank, extra, degrees):
    """(the lines of a page with these texts in one line, the texts)"""
    digit = max((gaps.wide(face, c) for c in says if c.isdigit()), default=gaps.wide(face, "0"))
    high = max(y for ring in face.outline("0") for _, y in ring)
    shapes, at = [], 0.0
    for c in says:
        if c == " ":
            at += gaps.wide(face, " ") if blank is OWN else blank * digit
        elif c == "|":
            at += extra * digit
        else:
            shapes.append([[((x + at) / high, y / high) for x, y in ring] for ring in face.outline(c)])
            at += gaps.wide(face, c)
    shapes = [[turned.turned(ring, degrees) for ring in shape] for shape in shapes]
    return doors.drawn(0, shapes=shapes), says.replace("|", "").split()


def examples(s):
    """All pages of the tables above."""
    faces = gaps.faces()
    for issue, value, fonts in ALONE:
        for face, angles in fonts.items():
            for degrees in angles:
                yield Page(issue, f"{value} in {face}", degrees, turned.page(s, 0, face, value, degrees), [[value]])
    for issue, value, degrees in TRAPS:
        for face in s.faces.FACES:
            yield Page(issue, f"{value} in {face}, alone", degrees, turned.page(s, 0, face, value, degrees), [[value]])
    for issue, value, degrees, ways, fonts in HEADS:
        for face in fonts:
            for way in ways:
                texts = [(value, degrees)] + ([] if way is None else [("47", way)])
                near = "alone" if way is None else f"beside a 47 at {way}"
                yield Page(issue, f"{value} in {face}, {near}", degrees, stacked(s, face, texts), [[text] for text, _ in texts])
    for issue, says, blanks, extra, angles, fonts in LINES:
        for face in fonts:
            for blank in blanks:
                for degrees in angles:
                    lines, texts = in_line(faces[face], says, blank, extra, degrees)
                    room = f", {extra:g} extra at the bar" if extra else ", its own blank" if blank is OWN else f", blank {blank:g}"
                    yield Page(issue, f"{says} in {face}{room}", degrees, lines, [texts])
    for issue, size, upper, lower, place, away, fonts in LIMITS:
        for face in fonts:
            for degrees in BOTH:
                rows = before.limits(faces[face], size, upper, lower, place, away)
                lines, _ = before.placed(0, rows, degrees)
                yield Page(issue, f"{size} with {upper} over {lower} in {face}, {place[0]:g} high, {away:g} away", degrees, lines, [[size], [upper], [lower]])


def grade(page, texts):
    """(the verdict, what was read: a `?` behind what is not sure)"""
    said = [(turned.joined([t["letters"]]), score.is_sure(t)) for t in texts]
    got = " ¦ ".join(letters + "?" * (not sure) for letters, sure in said) or "nothing"
    if any(sure and letters not in page.may for letters, sure in said):
        return "WRONG", got
    ordered = turned.joined(t["letters"] for t in score.in_order(texts, page.degrees))
    there = ordered == turned.joined(page.all) or sorted(letters for letters, _ in said) == sorted(page.all)
    if there:
        return "right" if all(sure for _, sure in said) else "right, marked", got
    return "GONE" if said and all(sure for _, sure in said) else "marked", got


def asked(ask, pages, pack):
    pack.parent.mkdir(parents=True, exist_ok=True)
    lines = (line if i else f"case {number}" for number, page in enumerate(pages) for i, line in enumerate(page.lines))
    pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
    done = subprocess.run([ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    return [json.loads(line)["texts"] for line in done.stdout.splitlines()]


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--than", help="another build of `ask`, to hold each example against")
    ask.add_argument("--all", action="store_true", help="print each example, and not only what is at fault")
    ask.add_argument("--write", action="store_true", help="make the list of what is at fault today new")
    given = ask.parse_args()
    s = doors.Signs(ROOT / "tests/signs")
    pages = list(examples(s))
    pack = ROOT / "target/letters/sure/examples.pack"
    here = asked(given.ask, pages, pack)
    there = asked(given.than, pages, pack) if given.than else here
    counts, faults = collections.defaultdict(collections.Counter), []
    for page, new, old in zip(pages, here, there, strict=True):
        (now, got), (was, had) = grade(page, new), grade(page, old)
        counts[page.issue][now] += 1
        if now in GRADES[:2]:
            faults.append(f"issue {page.issue}: {page.name}: {now}: {got}")
        if given.all or now in GRADES[:2] or was != now:
            print(f"#{page.issue}  {now}  {page.name}: {got}" + (f"   [other: {was}: {had}]" if given.than and (was, had) != (now, got) else ""))
    print("issue  " + "  ".join(GRADES))
    for issue, some in sorted(counts.items()):
        print(f"#{issue}  " + "  ".join(f"{some[g]} {g}" for g in GRADES))
    wrong = sum(some[g] for some in counts.values() for g in GRADES[:1])
    print(f"sure: {len(pages)} examples, {wrong} WRONG without a mark, {sum(some['GONE'] for some in counts.values())} with a text gone and no mark")
    off = doors.against(HERE / "known-sure.txt", faults, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
