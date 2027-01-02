"""Checks whole.py with answers that are put in by hand, and the JPEG of tests/whole. `python3 -I tests/judge/test_whole.py`.
Original code, no packages.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "whole")]
import jpeg  # noqa: E402
import whole  # noqa: E402
from whole import JUNK, MARKED, NOTHING, PIECES, RIGHT, SURE_JUNK, WRONG, WRONG_MARKED  # noqa: E402


def text(letters, left, marked=False, wide=40, top=0):
    return {"letters": letters, "area": [left, top, left + wide, top + 10], "margin": "narrow" if marked else "clear", "doubts": []}


def row(says, left, wide=40, top=0):
    return {"part": "size", "says": says, "way": "0", "box": [left, top, left + wide, top + 10]}


def verdicts(rows, *texts):
    return [one[2] for one in whole.judged(rows, {"texts": list(texts)})]


def main():
    one, two = row("Ø0.281 THRU", 0), row("1 1/2", 100)
    flat = bytes([200]) * (20 * 12)
    edge = bytes(0 if 7 <= x < 9 else 255 for y in range(16) for x in range(16))
    after = jpeg.worn(16, 16, edge)
    checks = {
        "right, with a mark and without": (verdicts([one], text("Ø0.281 THRU", 0)), verdicts([one], text("Ø0.281THRU", 0, True))) == ([RIGHT], [MARKED]),
        "wrong, with a mark and without": (verdicts([one], text("Ø0.231 THRU", 0)), verdicts([one], text("Ø0.231 THRU", 0, True))) == ([WRONG], [WRONG_MARKED]),
        "nothing is read": verdicts([one]) == [NOTHING] == verdicts([one], text("\ufffd", 0, True)),
        "cut at its blank": verdicts([one], text("Ø0.281", 0, wide=20), text("THRU", 22, wide=18)) == [PIECES],
        "cut within a word": verdicts([one], text("Ø0.2", 0, wide=15), text("81 THRU", 16, wide=24)) == [WRONG],
        "cut within a number": verdicts([two], text("1", 100, wide=5), text("1/2", 110, wide=30)) == [WRONG],
        "a part alone is wrong": verdicts([one], text("Ø0.281", 0, wide=20)) == [WRONG],
        "what a neighbour says is no mistake of this one": verdicts([one, two], text("Ø0.281 THRU", 0), text("7", 100)) == [RIGHT, WRONG],
        "each text has one home": verdicts([row("12", 0), row("34", 30)], text("12", 0, wide=35), text("34", 31, wide=39)) == [RIGHT, RIGHT],
        "what stands on no text is junk": verdicts([one], text("Ø0.281 THRU", 0), text("l", 300, True), text("1", 400)) == [RIGHT, JUNK, SURE_JUNK],
        "a text that only touches another one is junk": verdicts([one], text("Ø0.281 THRU", 0), text("-", 38, True, wide=40, top=8))[1:] == [JUNK],
        "each picture has its truth": {f.stem for f in whole.FOLDER.glob("*.png")} == {f"{name}-{view}" for name in whole.sheets() for view in whole.VIEWS},
        "a flat picture goes through a JPEG unchanged, also where a block is not full": jpeg.worn(20, 12, flat) == flat,
        "a JPEG wears an edge, but a line stays a line": after != edge and all(after[7] < 90 and v > 150 for v in (after[0], after[15])),
    }
    off = [name for name, good in checks.items() if not good]
    print("\n".join(f"not so: {name}" for name in off) or f"{len(checks)} checks of the whole sheets are right")
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
