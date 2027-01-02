"""Is a screenshot what its look says, and does the judge say what is right? On a dimension that is made up here.

    python3 -I tests/shots/test_looks.py

Original code, no packages.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "judge")]
import looks  # noqa: E402
import scenes  # noqa: E402
import shots  # noqa: E402

BOX = lambda x: [[(x, 0), (x + 6, 0), (x + 6, 10), (x, 10)]]
# Two filled signs, 10 points high and 4 apart, with a line below them.
SCENE = {"scene": "made-up", "says": "12", "way": 0.0, "cap": 10.0, "size": 14.0, "wide": 16.0, "high": 10.0, "letters": [BOX(0), BOX(10)],
         "lines": [(0.2, 1.0, [[(-50, 15), (50, 15)]])]}


def shot(said, band=20):
    return looks.shot(SCENE, looks.look_of(said), band, 1)


def rows(one):
    return [one.grey[y * one.w:(y + 1) * one.w] for y in range(one.h)]


def text(letters, area=(0, 0, 10, 10), sure=True):
    return {"letters": letters, "area": area, "margin": "clear" if sure else "narrow", "doubts": []}


def verdict(said, *texts, look="plain", says="2.362"):
    scene = {"scene": "", "says": says, "way": 0.0}
    got, parts, _, made_up = shots.grade(scene, looks.look_of(look), {"texts": list(texts)}, [0, 0, 40, 10])
    return (got, shots.PARTS, made_up) if parts else (got, made_up)


def main():
    plain, alone, dark = shot("plain"), shot("alone"), shot("dark")
    small = [(looks.name(look), band) for _, look, band in shots.small([SCENE] * 430)]
    apart = [text(a, (x, 0, x + 10, 10)) for a, x in (("2.", 0), ("362", 15))]
    far = text("7", (100, 100, 110, 110))
    checks = {
        "a sign is as high as the look says": (20 <= plain.cap < 21 and abs(plain.box[3] - plain.box[1] - plain.cap) < 1e-6, True),
        "a thin line is a dot wide and dark": (min(min(row) for row in rows(plain)[-4:]) < 140 or min(map(min, rows(plain)[int(plain.box[3]) + 4:])) < 140, True),
        "alone there is no line": (min(map(min, rows(alone)[int(alone.box[3]) + 2:])), 255),
        "dark is light on dark": ((dark.grey[0], max(dark.grey)), looks.PAPER["dark"]),
        "the same seed gives the same picture": (shot("jpeg+smaller").grey == shot("jpeg+smaller").grey, True),
        "a picture that was scaled has its signs as high as the look says": (
            [20 <= one.cap < 21 and abs(one.box[3] - one.box[1] - one.cap) < 1 for one in (shot("smaller"), shot("larger"))], [True, True]),
        "coloured edges are wider": (sum(0 < g < 255 for g in shot("alone+colour").grey) > sum(0 < g < 255 for g in alone.grey), True),
        "one grey stays as it is when it is scaled": (looks.resized(9, 7, bytes([77]) * 63, 5, 11), bytes([77]) * 55),
        "a step of 16 at quality 50 is 2 greys: a half goes away from the middle": ([looks.jpeg(8, 8, bytes([n]) * 64, 50)[0] for n in (152, 129, 127)], [152, 130, 126]),
        "a step of 27 at quality 30: 1 grey is lost": (looks.jpeg(8, 8, bytes([129]) * 64, 30), bytes([128]) * 64),
        "a worse quality changes more": (
            (lambda off: off(30) > off(75) > 0)(lambda q: sum(abs(a - b) for a, b in zip(plain.grey, looks.jpeg(plain.w, plain.h, plain.grey, q)))), True),
        "what is cut off is gone, and the other side is as it was but for a dot or two": (
            [(one.w < 0.7 * plain.w, one.h < 0.7 * plain.h, max(one.w - plain.w, one.h - plain.h) < 3) for one in map(shot, ("cut-start", "cut-end", "cut-side"))],
            [(True, False, True), (True, False, True), (False, True, True)]),
        "a cut between two signs is none through a sign": (
            [looks.Shot.cuts(SCENE, (0, 0, 1), (0, 0, at, 10), (16, 10)) for at in (8, 12)], [False, True]),
        "each name is that of its look": ([looks.look_of(looks.name(look)) for look in looks.singles() + looks.pairs()], looks.singles() + looks.pairs()),
        "one look for each choice, and one for each two": ((len(looks.singles()), len(looks.pairs())), (12, 49)),
        "the small set has each look at each height": (len(set(small)), 12 * len(shots.BANDS)),
        "right": (verdict("", text("2.362")), ("right", [])),
        "right with a mark": (verdict("", text("2.362", sure=False)), ("right, marked", [])),
        "a number that was parted at its point is wrong": (verdict("", *apart), ("WRONG", [])),
        "a count apart from its size is wrong, and counted as such": (
            verdict("", text("4X"), text("Ø6.6", (15, 0, 25, 10)), says="4x Ø6.6"), ("WRONG", shots.PARTS, [])),
        "a sure text that is false is wrong beside one with a mark, and not only in parts": (
            [verdict("", text("4X Ø6", sure=False), text(one, (15, 0, 25, 10)), says="4x Ø6.6 THRU") for one in ("6THRU", "THRU")], [("WRONG", []), ("wrong, marked", [])]),
        "a sign apart from its number is not only in parts": (verdict("", text("Ø"), text("6.6", (15, 0, 25, 10)), says="Ø6.6"), ("WRONG", [])),
        "with a doubt in one of them it is marked": (verdict("", text("4X"), text("Ø6.6", (15, 0, 25, 10), False), says="4x Ø6.6"), ("right, marked", [])),
        "a blank in a number is wrong": (verdict("", text("2. 362")), ("WRONG", [])),
        "a blank at a sign is none": (verdict("", text("4X Ø 6.6"), says="4x Ø6.6"), ("right", [])),
        "a point that was lost is wrong": (verdict("", text("2362")), ("WRONG", [])),
        "nothing read is nothing": (verdict(""), ("nothing", [])),
        "a sure number beside it is made up": (verdict("", text("2.362"), far), ("right", ["7"])),
        "a sure number of half a dimension is wrong, whatever it says": (verdict("", text("2.3"), look="cut-end"), ("WRONG", [])),
        "one with a mark is not": (verdict("", text("2.3", sure=False), look="cut-end"), ("marked", [])),
        "and a letter alone is no number": (verdict("", text("Ø"), look="cut-end"), ("nothing", [])),
        "a line is clipped at the edge of a scene": (scenes.clipped((-5, 5), (20, 5), (0, 0, 10, 10)), [(0.0, 5.0), (10.0, 5.0)]),
        "and one outside is left out": (scenes.clipped((-5, 15), (20, 15), (0, 0, 10, 10)), None),
    }
    off = [f"{name}: {got}, and not {wanted}" for name, (got, wanted) in checks.items() if got != wanted]
    print("\n".join(off) or f"the screenshots: {len(checks)} checks are well")
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
