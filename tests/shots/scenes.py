"""The dimensions of CAD sheets as shapes, so that a screenshot of any size can be painted from them (issue #47): tests/shots/README.md.

    python3 -I tests/shots/scenes.py SHEETS OUT NAME [--without FONT]

SHEETS is a folder of PDFs as tests/cad/cut.py takes it, and the same dimensions are chosen in the same way. It adds the program NAME to
OUT/scenes.tsv and the outlines of its letters to OUT/letters.tsv, and takes away what stood there of this program before.

Provenance: original code, no packages.
"""

import argparse
import math
import pathlib
import statistics
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "cad"), str(HERE.parent / "signs")]

ROOM = 1.3      # so much around a dimension is kept, in parts of an em; what lies farther out is cut off
FINE = 100      # places on the sheet are whole numbers of this part of a point
OF_EM = 1000    # and those of an outline of this part of an em
FLAT = "147HETR"  # signs that are as high as a capital, with no round end that reaches over it
HEAD = ("scene", "says", "way", "cap", "size", "wide", "high", "letters", "lines")


def clipped(p, q, area):
    """The piece of a straight line within (left, top, right, bottom), or None."""
    first, last = 0.0, 1.0
    for i in (0, 1):
        step = q[i] - p[i]
        for edge, way in ((area[i], -1), (area[i + 2], 1)):
            far, go = way * (edge - p[i]), way * step
            if go == 0:
                if far < 0:
                    return None
            elif go > 0:
                last = min(last, far / go)
            else:
                first = max(first, far / go)
    if first > last:
        return None
    return [tuple(a + (b - a) * t for a, b in zip(p, q)) for t in (first, last)]


def outline(letter):
    """The outline of a letter for an em of OF_EM, standing at 0 on a level row, y up."""
    a = math.radians(letter.way)
    cos, sin, scale = math.cos(a), math.sin(a), OF_EM / letter.size
    own = lambda p: ((p[0] - letter.at[0]) * scale, (p[1] - letter.at[1]) * scale)
    return [[(round(x * cos + y * sin), round(y * cos - x * sin)) for x, y in map(own, ring)] for ring in letter.rings]


def words(points):
    return " ".join(f"{x},{y}" for x, y in points)


def caps(texts):
    """{font: how high a capital is, in parts of an em}"""
    found = {}
    for t in texts:
        for l in t.letters:
            if l.says in FLAT and l.rings:
                ys = [y for ring in outline(l) for _, y in ring]
                found.setdefault(l.font, []).append((max(ys) - min(ys)) / OF_EM)
    return {font: statistics.median(some) for font, some in found.items()}


class Writer:
    """Turns dimensions into the rows of the two tables."""

    def __init__(self, name, caps):
        self.name, self.caps, self.letters, self.rows = name, caps, {}, []

    def letter(self, l):
        """The name of an outline. The same letter of a font can have more than one."""
        shape = " ; ".join(words(ring) for ring in outline(l))
        n = 1
        while self.letters.setdefault(key := f"{self.name}/{l.font.replace(' ', '')}/{ord(l.says[0]):04x}/{n}", shape) != shape:
            old = [int(v) for v in self.letters[key].replace(",", " ").replace(";", " ").split()]
            new = [int(v) for v in shape.replace(",", " ").replace(";", " ").split()]
            if len(old) == len(new) and all(abs(a - b) <= 3 for a, b in zip(old, new)):
                break  # the same one, rounded in another way
            n += 1
        return key

    def add(self, number, sheet, text):
        left, _, _, top = text.box
        place = lambda p: (round((p[0] - left) * FINE), round((top - p[1]) * FINE))
        wide, low = place((text.box[2], text.box[1]))
        far = round(ROOM * text.size * FINE)
        area = (-far, -far, wide + far, low + far)
        lines = []
        for line in sheet.lines:
            runs = [[place(p) for p in run] for run in (line.points, *line.more)]
            if line.pen is None:
                xs, ys = zip(*(p for run in runs for p in run))
                if max(xs) < area[0] or min(xs) > area[2] or max(ys) < area[1] or min(ys) > area[3]:
                    continue
                lines.append(f"fill {line.dark:.2f} " + " / ".join(map(words, runs)))
                continue
            kept = []
            for p, q in zip(runs[0], runs[0][1:]):
                piece = clipped(p, q, area)
                if piece:
                    a, b = ((round(x), round(y)) for x, y in piece)
                    if kept and kept[-1][-1] == a:
                        kept[-1].append(b)
                    else:
                        kept.append([a, b])
            lines += [f"{line.pen * FINE:.0f} {line.dark:.2f} {words(run)}" for run in kept]
        letters = []
        for l in text.letters:
            if l.rings:
                x, y = place(l.at)
                letters.append(f"{self.letter(l)} {x},{y} {l.size * FINE:.0f}")
        main = next((l.font for l in text.letters if l.says.isdigit()), text.letters[0].font)
        self.rows.append("\t".join((f"{self.name}-{number}", text.says, f"{text.way:.1f}", f"{self.caps[main] * text.size * FINE:.0f}",
                                    f"{text.size * FINE:.0f}", str(wide), str(low), "|".join(letters), "|".join(lines))))


def write(out, name, head, rows):
    """Puts the rows of a program in the place of its old ones; a row begins with the program and `-` or `/`."""
    old = out.read_text(encoding="utf-8").splitlines()[1:] if out.exists() else []
    rows = [r for r in old if not r.startswith((f"{name}-", f"{name}/"))] + rows
    out.write_text("\n".join(["\t".join(head), *rows]) + "\n", encoding="utf-8")


def read(folder):
    """The scenes of a folder: [{scene, says, way, and in points: cap, size, wide, high, letters, lines}], y down from the corner of the ink."""
    shapes = {}
    for line in (folder / "letters.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        key, rings = line.split("\t")
        shapes[key] = [[tuple(int(v) / OF_EM for v in p.split(",")) for p in ring.split()] for ring in rings.split(" ; ")]
    points = lambda some: [tuple(int(v) / FINE for v in p.split(",")) for p in some.split()]
    out = []
    for line in (folder / "scenes.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        row = dict(zip(HEAD, line.split("\t"), strict=True))
        scene = {"scene": row["scene"], "says": row["says"], "way": float(row["way"])}
        scene |= {k: int(row[k]) / FINE for k in ("cap", "size", "wide", "high")}
        a = math.radians(scene["way"])
        cos, sin = math.cos(a), math.sin(a)
        scene["letters"] = []
        for one in row["letters"].split("|"):
            key, at, size = one.split(" ")
            (x, y), size = points(at)[0], int(size) / FINE
            scene["letters"].append([[(x + (u * cos - v * sin) * size, y - (u * sin + v * cos) * size) for u, v in ring] for ring in shapes[key]])
        scene["lines"] = []
        for one in filter(None, row["lines"].split("|")):
            pen, dark, places = one.split(" ", 2)
            scene["lines"].append((None if pen == "fill" else int(pen) / FINE, float(dark), [points(run) for run in places.split(" / ")]))
        out.append(scene)
    return out


def main():
    import cut
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("sheets", type=pathlib.Path)
    ask.add_argument("out", type=pathlib.Path)
    ask.add_argument("name")
    ask.add_argument("--without", action="append", default=[])
    given = ask.parse_args()
    found, left = cut.cut(given.sheets, given.without)
    for why, n in left.most_common():
        print(f"{n:5} {why}")
    writer = Writer(given.name, caps([t for _, _, t in found]))
    of = {id(t): sheet for sheet, _, t in found}
    for i, t in enumerate(cut.chosen([t for _, _, t in found], len(found)), 1):
        writer.add(i, of[id(t)], t)
    given.out.mkdir(parents=True, exist_ok=True)
    write(given.out / "scenes.tsv", given.name, HEAD, writer.rows)
    write(given.out / "letters.tsv", given.name, ("letter", "outline"), [f"{k}\t{v}" for k, v in writer.letters.items()])
    print(f"{len(writer.rows)} dimensions, {len(writer.letters)} letters")


if __name__ == "__main__":
    main()
