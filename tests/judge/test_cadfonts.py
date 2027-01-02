"""Checks cadfonts.py with answers that are put in by hand, and that the fonts of CAD drawings are whole and teach nothing.
`python3 -I tests/judge/test_cadfonts.py`. Original code, no packages.
"""

import pathlib
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import cadfonts  # noqa: E402
import lettering  # noqa: E402
import shapes  # noqa: E402
from cadfonts import MARKED, NOTHING, RIGHT, WRONG, WRONG_MARKED  # noqa: E402

fonts = lettering.fonts
TINOS = fonts.FOLDER / "Tinos.ttf"


def graded(kind, words, *read, marked=False, alike=()):
    """The grade of level texts that stand side by side."""
    texts = [{"letters": t, "area": [100 * i, 0, 100 * i + 90, 10], "margin": "narrow" if marked else "clear", "doubts": []} for i, t in enumerate(read)]
    return cadfonts.grade(cadfonts.Case("made-up", kind, words, "level", ""), {"texts": texts}, alike)[0]


def refused(name, data):
    """Does a file that is no font end with one line, and not with a traceback?"""
    with tempfile.TemporaryDirectory() as folder:
        file = pathlib.Path(folder) / name
        file.write_bytes(data)
        done = subprocess.run([sys.executable, "-I", cadfonts.__file__, "--font", file], capture_output=True, text=True, encoding="utf-8")
    return done.returncode == 1 and done.stderr.startswith("This file cannot be read as a font")


def cut_again():
    """A cut of the cut is the same file: nothing is lost on the way."""
    with tempfile.TemporaryDirectory() as folder:
        file = pathlib.Path(folder) / "again.ttf"
        lettering.cut(TINOS, file)
        return file.read_bytes() == TINOS.read_bytes()


def main():
    faces = {style: lettering.face(style) for style in lettering.STYLES}
    of_a_font = {style: list(cadfonts.cases(style, face)) for style, face in faces.items()}
    new = {pathlib.Path(file).stem for _, file, _ in fonts.DRAWINGS.values()}
    half = lettering.Strokes({c: faces["simplex"].signs[c] for c in " 0123456789."}, 21)
    checks = {
        "no font that came with the set teaches": not new & set(shapes.TAUGHT_FONTS),
        "each font has each sign, and no case is left out": all(
            len(some) == (len(cadfonts.PENS) if faces[style].of_strokes else 1) * 198 for style, some in of_a_font.items() if style != "playbill"),
        "the font for titles has few cases": len(of_a_font["playbill"]) == 82,
        "a font without a sign leaves out what needs it": {c.words for c in cadfonts.cases("half", half) if c.kind != "sign"} == set(),
        "signs of one shape are found": [lettering.alike(faces[s]) for s in ("plain", "simplex", "times", "txt")] == [["Il"], ["Il"], [], []],
        "a stroke font is drawn with its pen alone": any(row.startswith("s ") for row in cadfonts.page(faces["duplex"], of_a_font["duplex"][0]))
                                                     and not any(row.startswith("f ") for row in cadfonts.page(faces["duplex"], of_a_font["duplex"][0])),
        "right, with a mark and without": (graded("text", "R.25", "R.25"), graded("text", "R.25", "R.25", marked=True)) == (RIGHT, MARKED),
        "wrong, with a mark and without": (graded("text", "R.25", "R25"), graded("text", "R.25", "R25", marked=True)) == (WRONG, WRONG_MARKED),
        "nothing": graded("sign", "7") == NOTHING == graded("sign", "7", "\ufffd"),
        "a text in pieces at a blank is right": graded("text", "4X Ø6.6 THRU", "4X", "Ø6.6", "THRU") == RIGHT == graded("text", "4X Ø6.6 THRU", "4X Ø6.6THRU"),
        "a number in two pieces is wrong": graded("text", "1 1/2", "1", "1/2") == WRONG == graded("text", "R.25", "R", ".25"),
        "a lost blank between two digits is wrong": graded("text", "1 1/2", "11/2") == WRONG and graded("text", "1 1/2", "1 1/2") == RIGHT,
        "a capital for a small letter is wrong": graded("sign", "p", "P") == WRONG,
        "in a row neither blanks nor pieces count": graded("row", "8 B 3", "8B", "3") == RIGHT and graded("row", "8 B 3", "8 8 3") == WRONG,
        "signs of one shape alone need a mark": (graded("sign", "I", "I", alike=["Il"]), graded("sign", "I", "l", marked=True, alike=["Il"]),
                                                  graded("sign", "I", "1", alike=["Il"])) == (WRONG, MARKED, WRONG),
        "in a text they are known by their neighbours": graded("text", "DIA", "DIA", alike=["Il"]) == RIGHT and graded("text", "DIA", "DlA", alike=["Il"]) == WRONG,
        "a file that is no font is refused": refused("a.ttf", b"no font at all") and refused("a.ttf", b"") and refused("a.jhf", b"no font\n"),
        "Tinos is cut as lettering.py cuts": cut_again(),
    }
    off = [name for name, good in checks.items() if not good]
    print("\n".join(f"not so: {name}" for name in off) or f"{len(checks)} checks of the fonts of CAD drawings are right")
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
