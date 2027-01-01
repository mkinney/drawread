"""The signs of a size, counted one by one (#309): a number is worth more than a word, so the judge of the sheets says apart how
many digits, points, fraction bars, diameter signs, plus-minus signs and degree signs came out right, and how many are wrong or
lost without a mark. Used by score.py; it shares no code with a reader. Original code, no packages.

A sign of the wanted text is held against the sign that stands at its place in what was read: the two texts are laid side by
side with as few changes as can be (the same count that score.py uses for the nearest reading). Then for each wanted sign:

- right: the same sign stands there, and the text is sure; `right, marked` where the text is not sure;
- marked: another sign or none stands there, and the text is not sure, or something beside it is marked;
- WRONG: another sign or none stands there, and nothing says so.
A text that the PDF named is left out: nothing was read there.
"""

import collections

KINDS = (("digits", "0123456789"), ("points", ".,"), ("fraction bars", "/"), ("diameter signs", "\u00d8"), ("plus-minus signs", "\u00b1"),
         ("degree signs", "\u00b0"))
UNKNOWN = "\ufffd"


def kind_of(sign):
    return next((name for name, signs in KINDS if sign in signs), None)


def same_places(wanted, got):
    """For each sign of `wanted`: the sign of `got` at its place, or None where none stands. With as few changes as can be."""
    rows = [[(i + j if i == 0 or j == 0 else 0) for j in range(len(got) + 1)] for i in range(len(wanted) + 1)]
    for i in range(1, len(wanted) + 1):
        for j in range(1, len(got) + 1):
            rows[i][j] = min(rows[i - 1][j] + 1, rows[i][j - 1] + 1, rows[i - 1][j - 1] + (wanted[i - 1] != got[j - 1]))
    out, i, j = [None] * len(wanted), len(wanted), len(got)
    while i > 0 and j > 0:
        if rows[i][j] == rows[i - 1][j - 1] + (wanted[i - 1] != got[j - 1]):
            out[i - 1] = got[j - 1]
            i, j = i - 1, j - 1
        elif rows[i][j] == rows[i - 1][j] + 1:
            i -= 1
        else:
            j -= 1
    return out


def count(counts, cell, grade, got):
    """Adds the signs of one cell of the labels. `cell`, `got`: without blanks; `got` is "" where nothing came out."""
    if grade == "named":
        return
    sure = grade in ("right", "WRONG")
    for sign, found in zip(cell, same_places(cell, got)):
        kind = kind_of(sign)
        if kind is None:
            continue
        if found == sign:
            counts[kind]["right" if sure else "right, marked"] += 1
        else:
            counts[kind]["WRONG" if sure else "marked"] += 1


def table(counts):
    """The lines of the table of signs."""
    rows = [("sign", "right", "right, marked", "marked", "WRONG", "all")]
    for name, _ in KINDS:
        c = counts[name]
        rows.append((name, c["right"], c["right, marked"], c["marked"], c["WRONG"], sum(c.values())))
    wide = [max(len(str(row[i])) for row in rows) for i in range(len(rows[0]))]
    return ["  ".join(str(cell).ljust(w) for cell, w in zip(row, wide)).rstrip() for row in rows]


def new():
    return collections.defaultdict(collections.Counter)
