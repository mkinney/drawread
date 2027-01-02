"""The fonts that CAD drawings use (issue #45): each sign alone, signs that look alike side by side, and the texts of a drawing.

    python3 -I tests/judge/cadfonts.py [--write] [--ask <the example ask>]
    python3 -I tests/judge/cadfonts.py --font FILE       the same with a font of your own (.ttf, or .jhf for strokes): nothing of it is kept

tests/cad/lettering.py has the fonts and draws them: the stroke fonts as lines of one pen, a usual and a thin one, the others as filled
shapes. A text stands level in two heights, upright (read from the right of the sheet) and slanted by 30 degrees. The page says how high
a capital is, as with the other judges.

The verdicts are those of tests/values/README.md, by the letters that are written: a capital for a small letter is wrong too. A text may
come out in pieces at its blanks, but not within a number (`1 1/2`). In a row of look-alikes neither blanks nor pieces count. Signs that
are one shape in a font (`I` and `l` of a sans) cannot be known alone or in such a row: there only an answer with a mark is right, and a
sure one is WRONG. lettering.alike finds them by their shapes.

What is WRONG without a mark has to be what known-cadfonts.txt says, and each answer that of tests/answers/cadfonts.tsv. It shares no code
with the reader. Original code, no packages.
"""

import argparse
import collections
import difflib
import json
import pathlib
import struct
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "tests/cad")]
import answers  # noqa: E402
import doors  # noqa: E402
import lettering  # noqa: E402
import score  # noqa: E402
from turned import GRADES, turned  # noqa: E402

TEXTS = ("Ø12.5", "4X Ø6.6 THRU", "R.25", "1 1/2", ".500±.005", "1/4-20 UNC", "M8X1.25", "DIA", "DEEP", "TYP")
ROWS = ("0 O D Q", "1 I l 7", "5 S", "8 B 3", "2 Z", "6 G", "U V")
POINTS = 72 / 25.4
WAYS = {"level": (3.5, 0), "small": (1.8, 0), "upright": (3.5, 90), "slanted": (3.5, 30)}  # a capital in mm, and the angle against the clock
PENS = {"usual pen": 0.1, "thin pen": 0.05}  # in heights of a capital
WHERE = {"sign": ("level", "small"), "row": ("level", "small"), "text": tuple(WAYS)}
FEW = {"playbill": {"sign": ("level",), "row": (), "text": ("level",)}}  # a font for titles
RIGHT, MARKED, WRONG_MARKED, WRONG, NOTHING = GRADES
Case = collections.namedtuple("Case", "style kind words way pen")


def title(c):
    return f"{c.kind} {c.words} in {c.style}, {c.pen + ', ' if c.pen else ''}{c.way}"


def cases(style, face):
    """The cases of a font, without those that need a sign which it does not have."""
    where = FEW.get(style, WHERE)
    for pen in PENS if face.of_strokes else ("",):
        for kind, all_words in (("sign", lettering.NEEDED), ("row", ROWS), ("text", TEXTS)):
            for way in where[kind]:
                yield from (Case(style, kind, words, way, pen) for words in all_words if all(map(face.has, words)))


def page(face, c):
    """The lines of a page. Its name says what is on it, so that the list of the answers can be read."""
    (high, degrees), half = WAYS[c.way], PENS.get(c.pen, 0) / 2
    strokes, shapes = lettering.written(face, c.words)
    strokes = [(1, turned(line, degrees)) for line in strokes]
    shapes = [[turned(ring, degrees) for ring in shape] for shape in shapes]
    return doors.drawn(title(c).replace(" ", "_"), strokes, shapes, half=half, cap=high * POINTS)


def whole(wanted, pieces):
    """Are these the words of the text, cut at its blanks only, and never between two digits?"""
    if score.normal(" ".join(pieces)) != score.normal(wanted):
        return False
    bare = lambda text: len("".join(text.split()))
    fine = {bare(wanted[:i]) for i, c in enumerate(wanted) if c == " " and not (wanted[i - 1].isdigit() and wanted[i + 1].isdigit())}
    return all(bare("".join(pieces[:i])) in fine for i in range(1, len(pieces)))


def grade(c, said, alike=()):
    """(one of GRADES, what was read). `alike`: the signs that are one shape in this font."""
    texts = score.in_order(said["texts"], WAYS[c.way][1])
    pieces = [" ".join(t["letters"].split()) for t in texts]
    got = " ¦ ".join(pieces)
    if not got.replace(score.UNKNOWN, "").replace("¦", "").strip():
        return NOTHING, got or "nothing"
    sure = all(map(score.is_sure, texts))
    if c.kind == "text":
        good, open_ = whole(c.words, pieces), False
    else:
        one = lambda words: "".join(next((g[0] for g in alike if s in g), s) for s in "".join(score.normal(words).split()))
        good, open_ = one("".join(pieces)) == one(c.words), any(s in g for g in alike for s in c.words)
    return (RIGHT if sure and not open_ else WRONG if sure else MARKED) if good else (WRONG if sure else WRONG_MARKED), got


def asked(program, pack):
    done = subprocess.run([program, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    return done.stdout


def judged(faces, program, folder):
    """[(case, grade, what was read)] of these fonts: {style: face}. The pages and the answers go into `folder`."""
    drawn = [(c, page(face, c)) for style, face in faces.items() for c in cases(style, face)]
    alike = {style: lettering.alike(face) for style, face in faces.items()}
    pack = folder / "cadfonts.pack"
    pack.write_text("\n".join(line for _, lines in drawn for line in lines) + "\n", encoding="utf-8")
    said = asked(program, pack)
    pack.with_suffix(".both.jsonl").write_text(said, encoding="utf-8")
    return [(c, *grade(c, json.loads(line), alike[c.style])) for (c, _), line in zip(drawn, said.splitlines(), strict=True)]


def taken(rows):
    """{two signs: Counter of `7 read as 1`, and of those without a mark}: which signs are taken for each other, large and small apart."""
    out = collections.defaultdict(collections.Counter)
    for c, what, got in rows:
        if what not in (WRONG, WRONG_MARKED):
            continue
        a, b = ("".join(score.normal(words.replace("¦", "")).split()) for words in (c.words, got))
        for how, i, j, k, m in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
            if how == "replace" and j - i == m - k:
                for x, y in zip(a[i:j], b[k:m]):
                    if y != score.UNKNOWN:
                        out[frozenset((x, y))].update({f"{x} read as {y}": 1, "all": 1, "WRONG": what == WRONG})
    return out


def tables(rows):
    """For a person: each style, by what stands on its pages; then the signs that are taken for each other most."""
    counts = collections.defaultdict(collections.Counter)
    for c, what, _ in rows:
        for key in ((c.style + (", " + c.pen if c.pen else ""), c.kind), ("all", c.kind), ("all", "")):
            counts[key][what] += 1
    order = [key for key in counts if key[0] != "all"] + [key for key in counts if key[0] == "all" and key[1]] + [("all", "")]
    out = [f"| style | what | {' | '.join(GRADES)} | of |", "|" + "---|" * 8]
    for key in order:
        name = {"sign": "signs alone", "row": "look-alikes", "text": "texts", "": "all"}[key[1]]
        out.append(f"| {key[0]} | {name} | {' | '.join(str(counts[key][g]) for g in GRADES)} | {sum(counts[key].values())} |")
    best = sorted(taken(rows).values(), key=lambda p: (-p["all"], -p["WRONG"], sorted(p)))[:10]
    out += ["", "| signs | how often | of them WRONG without a mark |", "|---|---|---|"]
    return out + [f"| {', '.join(f'{k} {n}' for k, n in sorted(p.items()) if ' read as ' in k)} | {p['all']} | {p['WRONG']} |" for p in best]


def own_font(path, program):
    """A font that may not come here: the tables, and what is WRONG. It writes only into a folder that goes at the end."""
    try:
        face = lettering.from_file(path)
        lost = [c for c in lettering.NEEDED if not face.has(c)]
        with tempfile.TemporaryDirectory() as folder:
            rows = judged({"yours": face}, program, pathlib.Path(folder))
    except (OSError, ValueError, KeyError, IndexError, StopIteration, struct.error):
        sys.exit("This file cannot be read as a font: it has to be TrueType with its outlines in the table glyf (.ttf), or .jhf with 96 records.")
    if lost:
        print("The font does not have these signs, and what needs them is left out:", *lost)
    print("\n".join(tables(rows)))
    print("\n".join(f"WRONG: {title(c)}: got {got}" for c, what, got in rows if what == WRONG))


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--write", action="store_true", help="make the lists of what is read today new")
    ask.add_argument("--font", help="a font file of your own; nothing of it is written anywhere")
    given = ask.parse_args()
    if given.font:
        own_font(given.font, given.ask)
        return
    folder = ROOT / "target/letters/cadfonts"
    folder.mkdir(parents=True, exist_ok=True)
    rows = judged({style: lettering.face(style) for style in lettering.STYLES}, given.ask, folder)
    print("\n".join(tables(rows)))
    wrong = [f"{title(c)}: got {got}" for c, what, got in rows if what == WRONG]
    print(f"cadfonts: {len(rows)} signs and texts in {len(lettering.STYLES)} fonts of CAD drawings: " + ", ".join(
        f"{sum(what == g for _, what, _ in rows)} {g}" for g in GRADES))
    off = doors.against(HERE / "known-cadfonts.txt", wrong, given.write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    same = answers.check("cadfonts", given.write)
    sys.exit(1 if off or not same else 0)


if __name__ == "__main__":
    main()
