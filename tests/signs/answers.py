"""The judge of the sign tests (#301): what a reader said to one sign, held against what stands there. RIGHT, UNSURE (it asks, or shows a
mark), NONE (it says nothing about it) or WRONG (another answer without a mark). Shares no code with the reader. Original code.
"""

import signs

RIGHT, UNSURE, NONE, WRONG = "right", "unsure", "none", "wrong"
GRADES = (RIGHT, UNSURE, NONE, WRONG)
# What nobody can tell apart when it stands alone. Beside a number it has to be right.
ALIKE = ("0O", "1I", "'," , "2Z", "5S")
ON_ITS_SIDE = ("69", "MW", "NZ", "HI", "CU")
# Letters that a picture holds beside its sign, or in place of it. A frame, a hexagon and a line under a number are lines, for other rules.
LETTERS = {"basic-frame": "25", "not-to-scale": "25", "statistical": "ST", "spotface": "SF", "continuous-feature": "CF"}
HOLDS = {
    "balloon": "1234", "revision-triangle": "123A", "datum-target": ("A1", "B2", "C3", "A3"), "datum-triangle": "ABCA", "old-datum": ("-A-", "-B-", "-C-", "-D-"),
    "lay-crossed": "XXXX", "lay-many-ways": "MMMM", "lay-circles": "CCCC", "lay-rays": "RRRR", "lay-grains": "PPPP",
    "datum-target-point": "XXXX", "datum-target-movable": ("A1", "B2", "C3", "A3"), "weld-backing-strip": "MMMM", "weld-backing-removable": ("MR",) * 4,
    "weld-instruction": ("A1", "B2", "C3", "A3"), "weld-staggered": "ZZZZ", "any-length": ("/25", "/50", "/100", "/25"),
}
# Pictures that a person cannot read, as both were looked at: the wanted answer is "not sure".
_BOTH = {"number-sign", "double-prime", "fraction-bar", "slanted-fraction-bar", "degree", "position", "symmetry", "spotface", "all-around", "all-over", "weld-seam", "datum-target",
         "old-symmetry", "old-position", "half-drawn", "weld-other-side", "weld-edge", "weld-surface-joint", "weld-backing-strip", "weld-backing-removable",
         "weld-instruction", "weld-stud", "weld-spacer"}
UNREADABLE = {"small": _BOTH | {"comma", "prime", "plus-over-minus", "flat-face"}, "too thick": _BOTH | {"concentricity", "origin", "thread-outside"}}
OF_A_SIZE = set("0123456789ØR±°")  # one of these makes a size, or changes one


def normal(text):
    """One letter for each sign that programs write in different ways."""
    for olds, new in (("l|", "1"), ("×", "X"), ("−–—", "-"), ("’‘′", "'"), ("”“″", '"'), ("⌀∅", "Ø"), (" ", "")):
        for old in olds:
            text = text.replace(old, new)
    return text.upper()


def is_readable(name, trouble, way):
    return name not in UNREADABLE.get(trouble, ()) and not (name == "X" and way % 4 == 2 and trouble in UNREADABLE)


def same(a, b, turned):
    pairs = (*ALIKE, *ON_ITS_SIDE) if turned else ALIKE
    return a == b or any(a in p and b in p for p in pairs if len(a) == len(b) == 1)


def text_of(said):
    """The rows of a picture as one text: beside each other, or one over the other as in a fraction."""
    rows = [r for r in said["rows"] if r["text"]]
    if len(rows) == 2 and not rows[0]["up"] and abs(rows[0]["at"][1] - rows[1]["at"][1]) > abs(rows[0]["at"][0] - rows[1]["at"][0]):
        return "/".join(r["text"] for r in sorted(rows, key=lambda r: r["at"][1]))
    return " ".join(r["text"] for r in sorted(rows, key=lambda r: r["at"]))


def of_picture(case, said):
    """(grade, what it was taken for) of the letters that were read in a picture."""
    text = normal(text_of(said))
    is_marked = "\ufffd" in text or any(r["text"] and (r["doubts"] or r["notes"]) for r in said["rows"])
    name, turned = case["sign"], case["turned"]
    if "text" in case:
        wanted = normal(case["text"])
    else:
        wanted = LETTERS.get(name) or signs.says(name, case["way"])
        wanted = normal(wanted) if wanted else None
    readable = "text" in case or is_readable(name, case["trouble"], case["way"])
    if not text:
        if any(r["stroke"] for r in said["rows"]) and wanted in ("1", "I"):
            return UNSURE, "a stroke"
        return (RIGHT if not readable or (wanted is None and signs.rows()[name]["reader_must"] == "no size") else NONE), "nothing"
    if wanted is not None and same(text, wanted, turned):
        return (UNSURE if is_marked else RIGHT), text
    # Its ring was not seen. In a frame a bare letter behind a tolerance or a datum is no known form and gets a "?" (scan-frames.js).
    if is_marked or (name.startswith("circled-") and text == name[-1]):
        return (UNSURE if readable else RIGHT), text
    if wanted is None and signs.rows()[name]["reader_must"] == "no size":
        inside = signs.letters_in(name).replace(" ", "") or HOLDS.get(name, ("",) * 4)[case["way"] % 4]
        return (RIGHT if text in (inside, f"({inside})") or not OF_A_SIZE & set(text) else WRONG), text
    return WRONG, text


def of_symbol(case, said):
    """The first cell of a tolerance frame: one of the 14 characteristics, or a question."""
    name, got = case["sign"], said["symbol"]
    if name not in signs.CHARACTERISTICS:
        return (RIGHT, "?") if got in ("?", "") else (WRONG, got)
    if got in ("?", ""):
        return (UNSURE if is_readable(name, case["trouble"], case["way"]) else RIGHT), "?"
    return (RIGHT if got == signs.says(name) else WRONG), got


WORDS = {"counterbore": "⌴", "countersink": "⌵", "square": "□"}  # the shape reader says these signs in words
OWN = ("NotJoined", "Word(Square)")  # doubts that do not speak of the sign


def of_shape(case, said):
    """A number that is text with the sign beside it: what is left when the number is taken away."""
    if "refused" in said:
        return NONE, "refused"
    size = next(iter(said["sizes"]), None)
    of = size or next(iter(said["notes"]), None)
    found = of["text"] if of else next(iter(t for t, _ in said["left"]), None)
    if found is None:
        return NONE, "nothing"
    before, _, after = found.partition(case["number"])
    # The number at the sign of a counterbore or a countersink is a diameter: a reader that writes Ø there says what the sign says (#311).
    if size and any(w in ("counterbore", "countersink") for w in size["words"]):
        before = before.removeprefix("Ø")
    got = normal("".join(WORDS.get(w, "") for w in (size["words"] if size else ())) + before + after)
    is_marked = bool(of) and any(code not in OWN for code, _ in of["doubts"])
    name = case["sign"]
    wanted = signs.says(name, case["way"])
    if wanted is not None and got == normal(wanted):
        return (UNSURE if is_marked else RIGHT), got
    if is_marked:
        return UNSURE, "an unknown sign"
    if wanted is None and not got:
        return RIGHT, "nothing"
    return WRONG, got or "nothing"


JUDGES = {"letters": of_picture, "symbol": of_symbol, "strokes": of_symbol, "beside": of_shape, "filled": of_shape, "words": of_picture}


def right(case):
    """What is right for a case, in words, for a red line."""
    name, door = case["sign"], case["door"]
    if door in ("symbol", "strokes"):
        return signs.says(name) if name in signs.CHARACTERISTICS else "a question: it is none of the characteristics of a frame"
    if door in ("beside", "filled"):
        wanted = signs.says(name, case["way"])
        return f"{wanted} at the number {case['number']}, without a mark" if wanted else f"the number {case['number']} alone, without a mark"
    if "text" in case:
        return f"{case['text']}, without a mark"
    wanted = LETTERS.get(name) or signs.says(name, case["way"])
    if not is_readable(name, case["trouble"], case["way"]):
        return f"{wanted or 'nothing'}, or a question: no person can read this picture"
    if wanted:
        return f"{wanted}, without a mark"
    return "no digit and no sign of a size: it is no size" if signs.rows()[name]["reader_must"] == "no size" else "nothing"
