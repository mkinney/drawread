"""Txt, a blocky font of single strokes as the simplest font of a CAD program has it (#45): few straight strokes on a small grid, and each round is a
box with its corners cut. Thought out on the grid here, from that description alone: no font file of a CAD program was opened, measured or traced.
Original code, no packages.

A sign is its strokes, a stroke is its places, a place is two digits: steps to the right, steps up. The foot of the letters is at 2, the head of a
capital at 8, that of a small letter at 6, and what hangs down ends at 0.
"""

FOOT, HEAD = 2, 8
SPACE, BESIDE = 4, 2  # steps: a blank, and the room between two signs
SIGNS = {
    "0": "12 03 07 18 28 37 33 22 12", "1": "07 18 12, 02 22", "2": "07 18 38 47 46 02 42", "3": "07 18 38 47 46 35 44 43 32 12 03, 15 35",
    "4": "32 38 04 44", "5": "48 08 05 35 44 43 32 12 03", "6": "38 18 06 03 12 32 43 44 35 05", "7": "08 48 12",
    "8": "15 06 07 18 38 47 46 35 15 04 03 12 32 43 44 35", "9": "12 32 44 47 38 18 07 06 15 45",
    "A": "02 06 28 46 42, 04 44", "B": "02 08 38 47 46 35 44 43 32 02, 05 35", "C": "47 38 18 07 03 12 32 43", "D": "02 08 28 46 44 22 02",
    "E": "48 08 02 42, 05 35", "F": "48 08 02, 05 35", "G": "47 38 18 07 03 12 32 43 45 25", "H": "02 08, 42 48, 05 45", "I": "08 28, 18 12, 02 22",
    "J": "48 43 32 12 03", "K": "02 08, 48 04, 15 42", "L": "08 02 42", "M": "02 08 25 48 42", "N": "02 08 42 48", "O": "12 03 07 18 38 47 43 32 12",
    "P": "02 08 38 47 46 35 05", "Q": "12 03 07 18 38 47 43 32 12, 24 42", "R": "02 08 38 47 46 35 05, 25 42", "S": "47 38 18 07 06 15 35 44 43 32 12 03",
    "T": "08 48, 28 22", "U": "08 03 12 32 43 48", "V": "08 04 22 44 48", "W": "08 02 25 42 48", "X": "02 48, 08 42", "Y": "08 25 48, 25 22",
    "Z": "08 48 02 42",
    "a": "15 25 34 32 12 03 14 34", "b": "08 02 22 33 35 26 06", "c": "36 16 05 03 12 32", "d": "38 32 12 03 05 16 36", "e": "04 34 35 26 16 05 03 12 32",
    "f": "38 28 17 12, 05 25", "g": "32 12 03 05 16 36 31 20 00", "h": "08 02, 06 26 35 32", "i": "16 12, 17 18", "j": "26 21 10 00, 27 28",
    "k": "08 02, 36 04, 14 32", "l": "08 18 12, 02 22", "m": "02 06 16 25 22, 25 36 45 42", "n": "02 06 26 35 32", "o": "12 03 05 16 26 35 33 22 12",
    "p": "00 06 26 35 33 22 02", "q": "30 36 16 05 03 12 32", "r": "02 06, 04 26 36", "s": "36 16 05 14 24 33 22 02", "t": "18 13 22 32, 06 26",
    "u": "06 03 12 32, 36 32", "v": "06 04 12 24 26", "w": "06 03 12 23 32 43 46, 23 25", "x": "02 36, 06 32", "y": "06 03 12 32, 36 31 20 00",
    "z": "06 36 02 32",
    "\u00d8": "12 03 07 18 38 47 43 32 12, 02 48", "\u00b1": "15 55, 37 33, 12 52", "\u00b0": "07 18 27 16 07", ".": "02 03", ",": "13 12 01",
    "/": "02 48", "-": "05 35", "(": "28 17 13 22", ")": "08 17 13 02", '"': "08 06, 28 26",
}


def strokes(c):
    """(how far the next sign stands, its strokes as places), in steps; the foot of the letters is at 0."""
    if c == " ":
        return SPACE, []
    lines = [[(int(at[0]), int(at[1]) - FOOT) for at in line.split()] for line in SIGNS[c].split(",")]
    return max(x for line in lines for x, _ in line) + BESIDE, lines
