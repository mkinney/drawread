"""Checks the judge of the dimensions of CAD programs (cad.py) with answers that are put in by hand: each verdict has to come out for the
answer that deserves it, level and on its side.

    python3 -I tests/judge/test_cad.py

Original code, no packages.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import cad  # noqa: E402

# What the PDF says, the texts that were read (one with a `?` at its end has a doubt), the verdict.
CASES = [
    ("2.362", ["2.362"], "right"),
    ("2.362", ["2.362?"], "right, marked"),
    ("2.362", ["2.363"], "WRONG"),
    ("2.362", ["2.363?"], "wrong, marked"),
    ("2.362", [], "nothing"),
    # A number that was cut, in two texts or by a blank in one.
    ("2.362", ["2.", "362"], "WRONG"),
    ("2.362", ["2", ".362"], "WRONG"),
    ("2.362", ["2. 362"], "WRONG"),
    ("2.362", ["2 .362"], "WRONG"),
    ("12.5", ["12", ".5"], "WRONG"),
    ("12,8", ["12,", "8"], "WRONG"),
    ("Ø6.6", ["Ø6", ".6"], "WRONG"),
    ("180", ["18", "0"], "WRONG"),
    # A sure text that is false is WRONG, also beside one with a mark; a true one is not.
    ("2.362", ["2.", "362?"], "WRONG"),
    ("2.362", ["2.?", "362"], "WRONG"),
    ("2.362", ["2.?", "362?"], "wrong, marked"),
    ("2x Ø6.6 THRU", ["4?", "G6?", "6THRU"], "WRONG"),
    ("2x Ø6.6 THRU", ["4?", "G6?", "6THRU?"], "wrong, marked"),
    ("2x Ø6.6 THRU", ["4?", "Ø6.6THRU"], "wrong, marked"),
    ("2x Ø6.6 THRU", ["2X?", "Ø6.6", "THRU"], "right, marked"),
    ("2x .787", ["2?", "x", ".787"], "right, marked"),
    ("2x .787", ["2", "x?", ".787"], "WRONG"),
    ("Ø6.6", ["Ø", "6.G?"], "wrong, marked"),
    ("1 1/2", ["1?", "1/2"], "WRONG"),
    ("1 1/2", ["1 1/2"], "right"),
    ("2.362", ["2. 362?"], "wrong, marked"),
    # Sure texts that only together say the truth: each alone looks like an answer.
    ("2x .787", ["2X", ".787"], "WRONG"),
    ("4x .787 x45°", ["4x", ".787x45°"], "WRONG"),
    ("2x Ø13.5 THRU", ["2x", "Ø13.5", "THRU"], "WRONG"),
    ("R5", ["R", "5"], "WRONG"),
    ("2x .787", ["2X", ".787?"], "right, marked"),
    # A blank that is not within a number says nothing, and `x` and `X` are one sign.
    ("2x .787", ["2X.787"], "right"),
    ("2x .787", ["2 x .787"], "right"),
    ("4x .787 x45°", ["4X .787X45°"], "right"),
]


def texts(read, way):
    """The texts one behind the other along their direction, as the reader hands them on."""
    out = []
    for i, letters in enumerate(read):
        from_, to = 30 * i, 30 * i + 28
        area = [from_, 0, to, 10] if way == 0 else [0, -to, 10, -from_]
        out.append({"letters": letters.rstrip("?"), "area": area, "margin": "only", "doubts": ["Turned"] * letters.endswith("?")})
    return {"texts": out}


def main():
    off = []
    for says, read, wanted in CASES:
        for way in (0, 90):
            got = cad.grade(says, way, "alone-100", texts(read, way), [0, 0, 1, 1])[0]
            if got != wanted:
                off.append(f"{says} read as {' ¦ '.join(read)} at {way} degrees: {got}, and not {wanted}")
    # Beside the lines a sure text that stands elsewhere is counted apart, and is no part of the answer.
    got = cad.grade("180", 0, "beside-100", texts(["180", "7"], 0), [0, 0, 28, 10])
    if got != ("right", "180", 1):
        off.append(f"a text elsewhere: {got}")
    print("\n".join(off) or f"the judge of the cuttings: {2 * len(CASES) + 1} checks are right")
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
