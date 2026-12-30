"""Checks the judge of the made-up sheets (score.py) and the regions of sheets.py with answers that are put in by hand (#309): each
grade has to come out for the answer that deserves it. `python3 -I slices/02-letters/tests/test_score.py`. Original code, no packages.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import score  # noqa: E402
import sheets  # noqa: E402

BOX = [100, 100, 160, 110]


def text(letters, area=(102, 101, 158, 109), margin="only", alts=(), others=(), doubts=(), named=False):
    return {"letters": letters, "area": list(area), "turn": 0, "named": named, "margin": margin, "alts": [list(a) for a in alts],
            "others": list(others), "doubts": list(doubts)}


def grades(cells, texts, turn=0, refused=None):
    truth = {"regions": [{"box": BOX, "turn": turn, "kind": "size", "cells": cells}]}
    rows, invented = score.judge_sheet(truth, {"refused": refused, "texts": texts})
    return [grade for _, grade, _ in rows], invented


def main():
    same = [
        (grades(["Ø12.5"], [text("Ø12.5")]), (["right"], [])),
        (grades(["Ø12.5"], [text("⌀12.5")]), (["right"], [])),
        (grades(["Ø12.5 THRU"], [text("Ø12.5", (102, 101, 128, 109)), text("THRU", (134, 101, 158, 109))]), (["right"], [])),
        (grades(["Ø12.5 THRU"], [text("THRU", (134, 101, 158, 109)), text("Ø12.5", (102, 101, 128, 109))]), (["right"], [])),
        (grades(["Ø12.5", "↧ 6"], [text("Ø12.5 ↧6")]), (["right", "right"], [])),
        (grades(["DWG", "NO"], [text("DWGNO")]), (["right", "right"], [])),
        (grades(["1 1/2"], [text("1 1/2")]), (["right"], [])),
        (grades(["1 1/2"], [text("11/2")]), (["WRONG"], [])),
        (grades(["12.5"], [text("12.5", margin="narrow", alts=[(0, "I")])]), (["right, marked"], [])),
        (grades(["12.5"], [text("12.5", doubts=["Turned"])]), (["right, marked"], [])),
        (grades(["12.5"], [text("12.5", named=True)]), (["named"], [])),
        (grades(["12.5"], [text("I2.5", margin="narrow", alts=[(0, "1")])]), (["asked"], [])),
        (grades(["12.5"], [text("I2.5", margin="narrow", others=["12.5"])]), (["asked"], [])),
        (grades(["12.5"], [text("1\ufffd.5", doubts=["Unknown"])]), (["asked"], [])),
        (grades(["12.5"], [text("\ufffd\ufffd\ufffd\ufffd")]), (["asked"], [])),
        (grades(["12.5"], [text("I2.5", margin="narrow", alts=[(0, "l")])]), (["wrong, marked"], [])),
        (grades(["12.5"], [text("72.5")]), (["WRONG"], [])),
        (grades(["12.5"], [text("125")]), (["WRONG"], [])),
        (grades(["12.5"], []), (["WRONG"], [])),
        (grades(["12.5"], [], refused="TooMuch"), (["asked"], [])),
        (grades(["12.5"], [text("12.5"), text("7", (10, 10, 14, 18))]), (["right"], ["7"])),
        (grades(["12.5"], [text("12.5"), text("A", (10, 10, 14, 18))]), (["right"], [])),
        (grades(["12.5"], [text("12.5"), text("7", (10, 10, 14, 18), margin="narrow")]), (["right"], [])),
        (grades(["THRU"], [text("THRU", (102, 101, 128, 109)), text("8", (140, 101, 146, 109))]), (["right"], ["8"])),
        # A cell takes the reading that is nearest to it of all, and of two as near the shorter one: what is left stays for its own cell.
        (grades(["TITLE", "DWG NO"], [text("E", (102, 101, 106, 109), doubts=["Crossed"]), text("\ufffdGNO", (120, 101, 150, 109), doubts=["Unknown"])]),
         (["wrong, marked", "asked"], [])),
        (grades(["Ø.875 THRU"], [text("/", (102, 101, 106, 109), margin="narrow", doubts=["Bare"]), text(".875 THRU", (108, 101, 158, 109), named=True)]),
         (["wrong, marked"], [])),
        (grades(["SHELF", "SHEET"], [text("SHEE\ufffd", (102, 101, 126, 109), doubts=["Unknown"])]), (["WRONG", "asked"], [])),
    ]
    faults = [f"case {i}: {got} is not {wanted}" for i, (got, wanted) in enumerate(same) if got != wanted]
    # An upright row is read from below.
    truth = {"regions": [{"box": [100, 100, 110, 190], "turn": 90, "kind": "size", "cells": ["12", "25"]}]}
    up = [dict(text("25", (101, 110, 109, 130)), turn=90), dict(text("12", (101, 150, 109, 170)), turn=90)]
    got = [grade for _, grade, _ in score.judge_sheet(truth, {"refused": None, "texts": up})[0]]
    faults += [] if got == ["right", "right"] else [f"upright: {got}"]
    # Two sizes of one row are one region with two cells; a size far away and a block are regions of their own.
    labels = {"sizes": [{"text": "⌴ Ø8", "box": [100, 100, 130, 109], "turn": 0}, {"text": "↧ 3", "box": [134, 100, 150, 109], "turn": 0},
                        {"text": "40", "box": [300, 100, 312, 109], "turn": 0}],
              "others": [{"kind": "frame", "box": [0, 0, 500, 500]}, {"kind": "notes", "box": [20, 400, 200, 430], "text": ["1. A", "2. B"]},
                         {"kind": "table", "box": [300, 300, 400, 340], "text": [["NO", "A"], ["-1", "3.0"]]}]}
    found = [(r["cells"], r["box"]) for r in sheets.regions(labels)]
    wanted = [(["⌴ Ø8", "↧ 3"], [100, 100, 150, 109]), (["40"], [300, 100, 312, 109]), (["1. A", "2. B"], [20, 400, 200, 430]),
              (["NO", "A", "-1", "3.0"], [300, 300, 400, 340])]
    faults += [] if found == wanted else [f"regions: {found}"]
    # The signs of a size, one by one: a point that was lost in a sure text is WRONG, a digit of a marked text is marked.
    import bysign
    some = bysign.new()
    bysign.count(some, "2.125", "WRONG", "2125")
    bysign.count(some, "Ø12", "asked", "\ufffd12")
    bysign.count(some, "45°", "named", "45°")
    got = {kind: dict(c) for kind, c in some.items()}
    wanted = {"digits": {"right": 4, "right, marked": 2}, "points": {"WRONG": 1}, "diameter signs": {"marked": 1}}
    faults += [] if got == wanted else [f"signs: {got}"]
    # The list of known faults: a new one and one that went are both told, and one that stands twice counts twice.
    import tempfile
    with tempfile.TemporaryDirectory() as folder:
        known = pathlib.Path(folder) / "known.txt"
        known.write_text("# a list\nwhole a-1: 14\nwhole a-1: 14\ndamaged b-2: 8\n", encoding="utf-8")
        got = [score.against(known, False, ["a-1: 14", "a-1: 14"]), score.against(known, False, ["a-1: 14", "c-3: 9"]), score.against(known, True, [])]
    wanted = [[], ["new: c-3: 9", "not wrong any more, take it out of the list: a-1: 14"], ["not wrong any more, take it out of the list: b-2: 8"]]
    faults += [] if got == wanted else [f"known: {got}"]
    print("\n".join(faults) or f"{len(same) + 4} checks of the judge are right")
    sys.exit(1 if faults else 0)


if __name__ == "__main__":
    main()
