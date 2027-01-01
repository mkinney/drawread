"""Writes tests/pairs.pack: the cases of the door `letters-strokes` that hold a sign of a pair which is easily taken for the
other one (#309): the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø, ± and +. tests/pairs.rs reads it.

    python3 -I tests/judge/doors.py pack      first: the doors, into target/letters/doors
    python3 -I tests/judge/pairs.py

The pack stands as it was first made: tests/signs has more signs since, and two more cases would come in. Each case gets its number in tests/signs and, as its second word, what is written. The strokes are those that
tests/signs draws: made-up letters by a program, no drawing of a person. Original code, no packages.
"""

import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
DOORS = HERE.parents[1] / "target/letters/doors"
SAYS = {"period": ".", "comma": ",", "diameter": "\u00d8", "plus-minus": "\u00b1", "plus": "+"}
PAIRS = set(".,17680O\u00d8\u00b1+")


def main():
    cases = json.loads((DOORS / "cases.json").read_text(encoding="utf-8"))["cases"]
    parts = (DOORS / "letters-strokes.pack").read_text(encoding="utf-8").split("end\n")
    out = []
    for part in parts:
        found = re.match(r"case (\S+)\n", part)
        if not found:
            continue
        case = cases[found[1]]
        wanted = case.get("text") or SAYS.get(case["sign"], case["sign"])
        if len(wanted) > 8 or " " in wanted or not PAIRS & set(wanted) or (len(wanted) == 1 and wanted not in PAIRS):
            continue
        by = "hand" if case["by"] == "hand" else "font"
        out.append(f"case {found[1]} {wanted} {by}\n" + part[found.end():] + "end\n")
    (HERE.parent / "pairs.pack").write_text("".join(out), encoding="utf-8")
    print(f"{len(out)} cases in tests/pairs.pack", file=sys.stderr)


if __name__ == "__main__":
    main()
