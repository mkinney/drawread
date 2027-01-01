"""The shapes that the reader is taught with (#309), as one pack: the text form that examples/pack reads.

    python3 -I tests/judge/shapes.py [--signs DIR] [--charts DIR] [--sheets DIR] [--out target/letters/shapes.pack]
    python3 -I tests/judge/shapes.py --taught

All of it is made up or comes from open fonts: ten typefaces of tests/fonts (FONTS.md there has their licences), our
own strokes of tests/signs (plain and by its hand), of tests/sheets/letters.py and of tests/charts/alphabet.py. Nothing of a real
drawing has a part in it. The same folders give the same bytes. `--taught`: without
the signs that came into tests/signs after the network of `src` was taught, and only with the sum that its shapes had. The three folders are read only; their own modules read the fonts and
make the hands, so that there is one reader of a font and one hand in this repository.

A shape: `case <number> <sign> <source> <way>`, `cap 10`, then its strokes (`s <pen> x,y ...`) and filled outlines (`f x,y ...`), `end`.
y goes down, the head of a capital is at 0 and its foot line at 10. `<sign>` is one sign of CLASSES, or `none` for a sign of drawings
that is no letter and no sign of a size. Original code, no packages.
"""

import argparse
import collections
import hashlib
import importlib
import pathlib
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
CLASSES = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.,-+±/()°'\"#=:;Ø□⌴⌵↧[]&%"
# Signs that programs write in more than one way: each is taught as the one that the reader says.
SAME = {"\u2300": "Ø", "\u2205": "Ø", "\u2212": "-", "\u2032": "'", "\u2033": '"', "\u00d7": "X"}
# The letters of a font for each sign, all of them: a second one is a second way.
IN_FONT = {c: [c] for c in CLASSES} | {"Ø": ["\u00d8", "\u2300"], "-": ["-", "\u2212"], "'": ["'", "\u2032"], '"': ['"', "\u2033"]}
# The typefaces that the network was taught with, in this order. The other files of tests/fonts are for tests only, and never teach.
TAUGHT_FONTS = ("ArchitectsDaughter", "Arimo", "CourierPrime", "Cousine", "OldStandard", "PathwayGothicOne", "Questrial", "ReenieBeanie", "RoutedGothic",
                "StardosStencil")
CAP = 10.0
HANDS = (100, 101, 102, 103)  # the hands of tests/sheets that the shapes are written by
TAUGHT = "88723f49cca9d77aee9eaf14567c7064fd3afe08bb8a115d98af9c9e73d701b3"  # the shapes of 2026-12-29: SHA-256
# The signs that tests/signs did not have then.
LATER = """any-length circled-A circled-C circled-G circled-N circled-R circled-X counterdrill criterion-CA criterion-CC criterion-CV criterion-GC
criterion-GG criterion-GN criterion-GX criterion-LP criterion-LS criterion-SA criterion-SD criterion-SM criterion-SN criterion-SQ criterion-SR criterion-SX
datum-freedom datum-orientation-only end-arrow end-box end-dot end-open-arrow end-slash indicator-collection indicator-direction indicator-intersection
indicator-orientation thickness word-ACS word-ALS word-CT word-CZR word-DV word-EE word-ERE word-LD word-LE word-MD word-NC word-OZ word-PD word-PL word-PT
word-SCS word-SEP-REQT word-SL word-STK word-SZ word-UF word-VA""".split()
SHEET_PEN = 0.09  # sizes: the middle of what a sheet takes (styles.py)


def load(folder, *names):
    """Modules of one test folder. What they bring along is forgotten again, because the folders have modules of the same name."""
    before = set(sys.modules)
    sys.path.insert(0, str(folder))
    try:
        return [importlib.import_module(name) for name in names]
    finally:
        sys.path.remove(str(folder))
        for name in set(sys.modules) - before:
            del sys.modules[name]


def number(v):
    text = f"{v:.3f}".rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


def points(some):
    return " ".join(f"{number(x)},{number(y)}" for x, y in some)


class Pack:
    def __init__(self):
        self.lines, self.count, self.by_source, self.by_sign = [], 0, collections.Counter(), collections.Counter()

    def add(self, sign, source, way, marks):
        """`marks`: [(pen, points)] in the frame of the pack; a pen of 0 is a filled outline, and no pen at all (None) is one filled
        shape of several outlines, as a letter of a font with its holes."""
        marks = [(pen, some) for pen, some in marks if len(some) > (1 if pen else 2 if pen == 0 else 0)]
        if not marks:
            return
        self.count += 1
        self.by_source[source] += 1
        self.by_sign[sign] += 1
        self.lines += [f"case {self.count} {sign} {source} {way}", "cap 10"]
        for pen, some in marks:
            rings = " ; ".join(points(ring) for ring in some) if pen is None else points(some)
            self.lines.append(f"s {number(pen)} {rings}" if pen else f"f {rings}")
        self.lines.append("end")


def of_fonts(pack, charts):
    """Source 1: the typefaces of TAUGHT_FONTS as filled outlines."""
    (typeface,) = load(charts, "typeface")
    skipped = 0
    for name in TAUGHT_FONTS:
        face = typeface.Typeface((ROOT / f"tests/fonts/{name}.ttf").read_bytes())
        if not face.has("H"):
            continue
        k = CAP / max(y for line in face.outline("H") for _, y in line)
        for sign in CLASSES:
            for way, c in enumerate(IN_FONT[sign]):
                if not face.has(c):
                    continue
                try:
                    lines = face.outline(c)
                except Exception:  # a shape that this reader of fonts cannot take
                    skipped += 1
                    continue
                rings = [[(x * k, CAP - y * k) for x, y in line] for line in lines if len(line) > 2]
                pack.add(sign, f"font:{name}", way, [(None, rings)])
    return skipped


def sign_of(signs, answers, name, way):
    """The class of one way of a sign of tests/signs: a sign of CLASSES, `none`, or None for what is a text or holds letters."""
    if name in answers.LETTERS or name in answers.HOLDS:
        return None
    said = signs.says(name, way)
    if said is None:
        return "none"
    said = "".join(SAME.get(c, c) for c in said)
    if len(said) == 1:
        return said if said in CLASSES else "none"
    return None


def of_signs(pack, folder, without=()):
    """Sources 2 and 3: our own strokes of tests/signs, plain and by its hand, and the signs that are no letter as `none`."""
    signs, hand, answers, cases = load(folder, "signs", "hand", "answers", "cases")
    flip = lambda shapes: [(2 * 0.05 * nib * CAP, [(x * CAP, CAP * (1 - y)) for x, y in some]) for nib, some in shapes]
    for name, ways in signs.ways().items():
        if name in without:
            continue
        for way in range(len(ways)):
            sign = sign_of(signs, answers, name, way)
            if sign is None:
                continue
            strokes = signs.strokes(name, way)
            pack.add(sign, "signs:plain", way, flip(strokes))
            for trouble in cases.OF_STROKES:
                for i in range(3 if sign != "none" else 2):
                    by = hand.by_hand(strokes, f"teach/{name}/{way}/{trouble}/{i}", trouble)
                    pack.add(sign, "signs:" + trouble.replace(" ", "_"), way, flip(by))


def of_sheets(pack, folder):
    """Source 4: the letters of the made-up sheets, as a plotter writes them and by four hands."""
    (letters,) = load(folder, "letters")
    k = CAP / (6 * letters.UP)
    for c in sorted(letters.GRID):
        sign = SAME.get(c, c)
        if sign not in CLASSES:
            continue
        for way, who in enumerate((None, *HANDS)):
            marks = [(SHEET_PEN * k, [(x * k, CAP - y * k) for x, y in stroke]) for stroke in letters.strokes(c, who)[1]]
            pack.add(sign, "sheets:grid" if who is None else "sheets:hand", way, marks)


def of_charts(pack, folder):
    """Source 5: the ten kinds of strokes of tests/charts, with its small letters and signs. A kind whose level strokes are thinner is
    written as the filled pieces that its pen leaves."""
    (alphabet,) = load(folder, "alphabet")
    k = CAP / (6 * alphabet.UP)
    for kind, font in alphabet.FONTS.items():
        source = "charts:" + kind.replace("strokes, ", "").replace(" ", "_")
        for c in alphabet.ALL:
            sign = SAME.get(c, c)
            if sign not in CLASSES:
                continue
            way = 1 if c != sign else 0
            if "flat" in font:
                marks = [(0, [(x * k, CAP - y * k) for x, y in piece]) for piece in alphabet.shapes(c, kind)]
            else:
                marks = [(font["pen"] * k, [(x * k, CAP - y * k) for x, y in stroke]) for stroke in alphabet.strokes(c, kind)[1]]
            pack.add(sign, source, way, marks)


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--signs", type=pathlib.Path, default=ROOT / "tests/signs")
    ask.add_argument("--charts", type=pathlib.Path, default=ROOT / "tests/charts")
    ask.add_argument("--sheets", type=pathlib.Path, default=ROOT / "tests/sheets")
    ask.add_argument("--out", type=pathlib.Path, default=ROOT / "target/letters/shapes.pack")
    ask.add_argument("--taught", action="store_true")
    given = ask.parse_args()
    given.out.parent.mkdir(parents=True, exist_ok=True)
    for folder in (given.signs, given.charts, given.sheets):
        if not folder.is_dir():
            sys.exit(f"{folder.name}: this folder of tests is not there; give it by name")
    pack = Pack()
    skipped = of_fonts(pack, given.charts.resolve())
    of_signs(pack, given.signs.resolve(), LATER if given.taught else ())
    of_sheets(pack, given.sheets.resolve())
    of_charts(pack, given.charts.resolve())
    data = ("\n".join(pack.lines) + "\n").encode("utf-8")
    if given.taught and hashlib.sha256(data).hexdigest() != TAUGHT:
        sys.exit("these are not the shapes that the network was taught with")
    given.out.write_bytes(data)
    say = lambda *words: print(*words, file=sys.stderr)
    say(f"{pack.count} shapes in {given.out.name}")
    for source, n in sorted(pack.by_source.items()):
        say(f"  {source}: {n}")
    say(f"  none: {pack.by_sign['none']}; shapes of fonts that could not be read: {skipped}")
    few = [f"{c} ({pack.by_sign[c]})" for c in CLASSES if pack.by_sign[c] < 3]
    say("  fewer than 3 shapes: " + (" ".join(few) or "no sign"))


if __name__ == "__main__":
    main()
