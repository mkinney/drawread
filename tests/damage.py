"""The packs of the made-up sheets, damaged on purpose (#309): one damage for each sheet, at one of its label texts. The slice has to
ask or mark there, and must never be wrong without a mark.

    python3 -I slices/02-letters/tests/damage.py [--out target/letters/sheets] [--seed 1]

It reads `<out>/<style>.pack` and `<out>/truth.json` of sheets.py and writes `<out>/damaged-<seed>/` with the same files. The
truth stays the ORIGINAL one; the region that was damaged gets `"damaged": true`, and the sheet says what was done. Then
`score.py <out>/damaged-<seed>/truth.json <answers> --damaged` counts these regions alone. The same seed gives the same bytes.

Where letters are strokes or filled shapes, one of:
- `size`: one letter is drawn 0.6 or 1.5 times as large, about its foot;
- `missing`: one stroke or one outline of a letter that has more than one is left out, or half of its only stroke;
- `line`: one stroke too many: a straight line of the drawing through the text.
Where the sheet is a picture: `blot` (a blot over one letter), `line`, or `erased` (the lower half of one letter is paper again).

A damaged text that a person still reads as before may come out right: a line through a number does not change it. A letter
that lost a stroke can be another letter for everybody (an E without its foot is an F): score.py shows these cases, and a
person has to look at them. Original code, no packages.
"""

import argparse
import json
import math
import pathlib
import random
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import sheets  # noqa: E402
import truepage  # noqa: E402


def box_of(points):
    xs, ys = zip(*points)
    return min(xs), min(ys), max(xs), max(ys)


def marks_in(case, box):
    """The strokes and filled shapes whose middle lies in a box: [("s" or "f", its number)]."""
    out = []
    for kind in "sf":
        for i, mark in enumerate(case[kind]):
            points = mark[1] if kind == "s" else [p for ring in mark for p in ring]
            left, top, right, bottom = box_of(points)
            if sheets.inside(box, ((left + right) / 2, (top + bottom) / 2), 1.0):
                out.append((kind, i))
    return out


def points_of(case, mark):
    kind, i = mark
    return case[kind][i][1] if kind == "s" else [p for ring in case[kind][i] for p in ring]


def letters_of(case, marks, turn):
    """The marks of a text as its letters: what lies over each other along the row is one letter."""
    axis = 1 if turn == 90 else 0
    spans = sorted(((box_of(points_of(case, m))[axis], box_of(points_of(case, m))[axis + 2], m) for m in marks), key=lambda s: s[:2])
    out = []
    for low, high, mark in spans:
        if out and low < out[-1][1] - 0.1:
            out[-1] = (out[-1][0], max(out[-1][1], high), out[-1][2] + [mark])
        else:
            out.append((low, high, [mark]))
    return [some for _, _, some in out]


def resized(case, letter, turn, k):
    left, top, right, bottom = box_of([p for m in letter for p in points_of(case, m)])
    foot = (right, (top + bottom) / 2) if turn == 90 else ((left + right) / 2, bottom)
    move = lambda p: (foot[0] + (p[0] - foot[0]) * k, foot[1] + (p[1] - foot[1]) * k)
    for kind, i in letter:
        if kind == "s":
            case["s"][i] = (case["s"][i][0] * k, [move(p) for p in case["s"][i][1]])
        else:
            case["f"][i] = [[move(p) for p in ring] for ring in case["f"][i]]


def one_missing(case, letters, luck):
    """Takes one piece of a letter away so that some of the letter stays. False: no letter of this text has two pieces."""
    for letter in luck.sample(letters, len(letters)):
        strokes = [m for m in letter if m[0] == "s"]
        many = [m for m in letter if m[0] == "f" and len(case["f"][m[1]]) > 1]
        if len(strokes) > 1:
            case["s"][luck.choice(strokes)[1]] = (0.0, [])
        elif many:
            rings = case["f"][luck.choice(many)[1]]
            rings.pop(luck.randrange(len(rings)))
        elif strokes and len(case["s"][strokes[0][1]][1]) > 3:
            pen, points = case["s"][strokes[0][1]]
            case["s"][strokes[0][1]] = (pen, points[:len(points) // 2 + 1])
        else:
            continue
        return True
    return False


def through(box, turn, reach=40.0):
    """The ends of a straight line through the middle of a text, along its row and far beyond it."""
    if turn == 90:
        x = (box[0] + box[2]) / 2
        return (x, box[1] - reach), (x, box[3] + reach)
    y = (box[1] + box[3]) / 2
    return (box[0] - reach, y), (box[2] + reach, y)


def painted(pixels, picture, matrix, what, box, turn, luck):
    """A damage in the pixels of a picture. `matrix`: from a place of the labels to a dot."""
    w, h, at, _ = picture
    dots = math.sqrt(abs(matrix[0] * matrix[3] - matrix[1] * matrix[2]))
    high = (box[2] - box[0]) if turn == 90 else (box[3] - box[1])
    long = (box[3] - box[1]) if turn == 90 else (box[2] - box[0])
    along = luck.uniform(0.15, 0.85) * long
    spot = ((box[0] + box[2]) / 2, box[1] + along) if turn == 90 else (box[0] + along, (box[1] + box[3]) / 2)

    def each(low, high_):
        (x0, y0), (x1, y1) = (truepage.on(matrix, p) for p in (low, high_))
        for j in range(max(0, int(min(y0, y1)) - 2), min(h, int(max(y0, y1)) + 3)):
            for i in range(max(0, int(min(x0, x1)) - 2), min(w, int(max(x0, x1)) + 3)):
                yield i, j

    if what == "blot":
        r = 0.42 * high
        cx, cy = truepage.on(matrix, spot)
        for i, j in each((spot[0] - r, spot[1] - r), (spot[0] + r, spot[1] + r)):
            if math.hypot(i + 0.5 - cx, j + 0.5 - cy) <= r * dots:
                pixels[at + j * w + i] = 20
    elif what == "line":
        (ax, ay), (bx, by) = (truepage.on(matrix, p) for p in through(box, turn))
        steps = int(math.hypot(bx - ax, by - ay) * 2) + 1
        for n in range(steps + 1):
            x, y = ax + (bx - ax) * n / steps, ay + (by - ay) * n / steps
            for i, j in ((int(x), int(y)), (int(x + 0.6), int(y + 0.6))):
                if 0 <= i < w and 0 <= j < h:
                    pixels[at + j * w + i] = 30
    else:  # erased: the lower half of one letter, or its right half in an upright row
        half = 0.3 * high
        low = (spot[0], spot[1] - half) if turn == 90 else (spot[0] - half, spot[1])
        end = (box[2] + 1, spot[1] + half) if turn == 90 else (spot[0] + half, box[3] + 1)
        paper = max(pixels[at:at + w])
        for i, j in each(low, end):
            pixels[at + j * w + i] = paper


def damage(name, case, truth, pixels, seed):
    """Damages one text of a sheet. Says what it did, or None when the sheet has no text that is drawn."""
    luck = random.Random(f"{seed}/{name}")
    regions = [r for r in truth["regions"] if r["turn"] in (0, 90)]
    order = sorted(regions, key=lambda r: (r["kind"] != "size", luck.random()))
    for region in order:
        box, turn = region["box"], region["turn"]
        if case["p"]:
            what = luck.choice(("blot", "line", "erased"))
            painted(pixels, case["p"][0], truth["matrix"], what, box, turn, luck)
        else:
            marks = marks_in(case, box)
            if not marks:
                continue  # the PDF names these letters: there is no ink of them to damage
            letters = letters_of(case, marks, turn)
            what = luck.choice(("size", "missing", "line"))
            if what == "missing" and not one_missing(case, letters, luck):
                what = "size"
            if what == "size":
                resized(case, luck.choice(letters), turn, luck.choice((0.6, 1.5)))
            elif what == "line":
                case["s"].append((0.5, list(through(box, turn))))
        region["damaged"] = True
        return {"kind": what, "text": region["cells"]}
    return None


def lines_of(name, case):
    at = lambda p: f"{p[0]:.3f},{p[1]:.3f}"
    out = [f"case {name}", *case["head"]]
    out += [f"s {pen:.3f} " + " ".join(map(at, points)) for pen, points in case["s"] if len(points) > 1]
    out += ["f " + " ; ".join(" ".join(map(at, ring)) for ring in rings) for rings in case["f"] if rings]
    out += [f"p {w} {h} {where} " + " ".join(f"{n:.9g}" for n in m) for w, h, where, m in case["p"]]
    out += [f"n {box[0]:.3f} {box[1]:.3f} {box[2]:.3f} {box[3]:.3f} {text}" for box, text in case["n"]]
    return out + ["end"]


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--out", default=str(ROOT / "target/letters/sheets"))
    ask.add_argument("--seed", type=int, default=1)
    given = ask.parse_args()
    out = pathlib.Path(given.out)
    to = out / f"damaged-{given.seed}"
    to.mkdir(parents=True, exist_ok=True)
    truth = json.loads((out / "truth.json").read_text(encoding="utf-8"))
    kinds = {}
    for file in sorted(out.glob("*.pack")):
        pixels = bytearray(pathlib.Path(f"{file}.bin").read_bytes())
        lines = []
        for name, case in sheets.cases(file.read_text(encoding="utf-8"), pixels).items():
            truth[name]["damage"] = damage(name, case, truth[name], pixels, given.seed)
            what = (truth[name]["damage"] or {"kind": "nothing to damage"})["kind"]
            kinds.setdefault(file.stem, {}).setdefault(what, 0)
            kinds[file.stem][what] += 1
            lines += lines_of(name, case)
        (to / file.name).write_text("\n".join(lines) + "\n", encoding="utf-8")
        (to / f"{file.name}.bin").write_bytes(pixels)
    (to / "truth.json").write_text(json.dumps(truth, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    for style, some in kinds.items():
        print(f"{style}: " + ", ".join(f"{n} {what}" for what, n in sorted(some.items())))


if __name__ == "__main__":
    main()
