"""The made-up sheets as input for the reader alone (#309): each sheet becomes the ink that is drawn on it (truepage.py), and its labels
become the texts that have to come out.

    python3 -I tests/judge/sheets.py pack [--out target/letters/sheets] [--seeds 3] [--styles lines,no-table,...]
    python3 -I tests/judge/sheets.py check [--out ...]                 is there ink where the labels say a text is?

`pack` writes for each style `<out>/<style>.pack` with `<style>.pack.bin`, the sheets themselves into `<out>/made`, and one
`<out>/truth.json`. `--sheets DIR` is the folder of tests/sheets. The same call gives the same bytes: a pack is made again only when
a generator has changed (`<out>/made-by`). Original code, no packages.
"""

import argparse
import concurrent.futures
import hashlib
import json
import os
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import truepage  # noqa: E402

STYLES = ("lines", "no-table", "hand", "screenshot", "scan", "tidy", "strokes")
PROCESSES = 4


def generator(folder):
    """The modules make and styles of tests/sheets."""
    sys.path.insert(0, str(pathlib.Path(folder).resolve()))
    import make
    import styles
    return make, styles


def flat(text):
    """The cells of a label: one text, lines of a note, or rows of cells."""
    if isinstance(text, str):
        return [text]
    return [cell for row in text for cell in flat(row)]


def beside(a, b):
    """Do two texts stand in one row, so near that a reader takes them for one?"""
    if a["turn"] != b["turn"] or a["turn"] not in (0, 90):
        return False
    along, across = (0, 1) if a["turn"] == 0 else (1, 0)
    (a0, a1), (b0, b1) = ((r["box"][across], r["box"][across + 2]) for r in (a, b))
    high = min(a1 - a0, b1 - b0)
    gap = max(a["box"][along], b["box"][along]) - min(a["box"][along + 2], b["box"][along + 2])
    return min(a1, b1) - max(a0, b0) > 0.5 * high and gap < 1.5 * high


def regions(labels):
    """Where texts stand: [{box, turn, kind, cells}]. Texts of one row that stand close are one region with a cell for each, in the
    order in which they are read: the reader hands on rows, and whoever uses them cuts them into texts."""
    out = [{"box": s["box"], "turn": s.get("turn", 0), "kind": "size", "cells": [s["text"]]} for s in labels["sizes"] if s.get("text")]
    for o in labels["others"]:
        if o.get("text"):
            out.append({"box": o["box"], "turn": 0, "kind": o["kind"], "cells": flat(o["text"])})
    merged = True
    while merged:
        merged = False
        for i, a in enumerate(out):
            for b in out[i + 1:]:
                if len(a["cells"]) == 1 or a.get("row"):
                    if (len(b["cells"]) == 1 or b.get("row")) and beside(a, b):
                        first, second = sorted((a, b), key=lambda r: r["box"][0] if a["turn"] == 0 else -r["box"][3])
                        box = [min(a["box"][0], b["box"][0]), min(a["box"][1], b["box"][1]), max(a["box"][2], b["box"][2]), max(a["box"][3], b["box"][3])]
                        a.update(box=box, cells=first["cells"] + second["cells"], row=True, kind=first["kind"])
                        out.remove(b)
                        merged = True
                        break
            if merged:
                break
    for r in out:
        r.pop("row", None)
    return out


def one_style(job):
    """Writes the pack of one style. Gives its truth."""
    folder, out, style, seeds = job
    make, styles = generator(folder)
    truth, lines, pixels = {}, [], bytearray()
    for part in make.PARTS:
        for seed in range(seeds) if make.fits(part, style) else ():
            name, path = f"{part}-{style}-{seed}", make.write(out / "made", part, style, seed)
            labels = json.loads(path.with_suffix(".labels.json").read_text(encoding="utf-8"))
            look = styles.looks(style, styles.Luck(styles.sheet_name(part, style, seed)))
            page = truepage.read(path.read_bytes(), labels)
            lines += page.lines(name, pixels)
            truth[name] = {
                "style": style, "part": part, "seed": seed, "file": path.name, "letters": look["letters"], "hand": look["hand"] is not None,
                "picture": bool(page.pictures), "named_in_file": page.fonts_named, "matrix": labels.get("picture", {}).get("matrix"),
                "regions": regions(labels)}
    (out / f"{style}.pack").write_text("\n".join(lines) + "\n", encoding="utf-8")
    (out / f"{style}.pack.bin").write_bytes(pixels)
    return truth


def made_by(given):
    """The sum of all that the packs come from."""
    folder = pathlib.Path(given.sheets).resolve()
    files = [*folder.glob("*.py"), *HERE.glob("sheets.py"), *HERE.glob("truepage.py"), *(folder.parent / "charts").rglob("*.*")]
    sums = [hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(files) if "__pycache__" not in f.parts]
    return hashlib.sha256(" ".join([*sums, given.styles, str(given.seeds)]).encode()).hexdigest()


def pack(given):
    out, sum_ = pathlib.Path(given.out), made_by(given)
    mark = out / "made-by"
    packs = [out / f"{style}.pack" for style in given.styles.split(",")]
    if mark.exists() and mark.read_text(encoding="utf-8") == sum_ and all(file.exists() for file in packs):
        for file in packs:
            file.touch()  # they are as good as new, and aslant.py goes by their time
        print("sheets: the packs are there")
        return
    (out / "made").mkdir(parents=True, exist_ok=True)
    mark.unlink(missing_ok=True)
    names = given.styles.split(",")
    with concurrent.futures.ProcessPoolExecutor(min(PROCESSES, os.cpu_count() or 1)) as pool:
        # The styles with pictures take the longest and go first.
        first = sorted(names, key=lambda s: s not in ("scan", "screenshot"))
        done = dict(zip(first, pool.map(one_style, [(given.sheets, out, style, given.seeds) for style in first])))
    truth = {name: t for style in names for name, t in done[style].items()}
    for style in names:
        some = done[style].values()
        print(f"{style}: {len(some)} sheets, {sum(len(r['cells']) for t in some for r in t['regions'])} label texts, by hand {sum(t['hand'] for t in some)}")
    (out / "truth.json").write_text(json.dumps(truth, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    mark.write_text(sum_, encoding="utf-8")


def cases(text, pixels):
    """The cases of a pack: {name: {s: [(pen, points)], f: [rings], n: [(box, text)], p: [(w, h, at, matrix)]}}. For check and damage."""
    out, now = {}, None
    for row in text.splitlines():
        kind, _, rest = row.partition(" ")
        if kind == "case":
            now = out[rest.split()[0]] = {"head": [], "s": [], "f": [], "n": [], "p": []}
        elif kind in ("size", "cap"):
            now["head"].append(row)
        elif kind == "s":
            pen, *points = rest.split()
            now["s"].append((float(pen), [tuple(map(float, p.split(","))) for p in points]))
        elif kind == "f":
            now["f"].append([[tuple(map(float, p.split(","))) for p in ring.split()] for ring in rest.split(" ; ")])
        elif kind == "n":
            words = rest.split(" ", 4)
            now["n"].append(([float(n) for n in words[:4]], words[4]))
        elif kind == "p":
            words = rest.split()
            now["p"].append((int(words[0]), int(words[1]), int(words[2]), [float(n) for n in words[3:9]]))
    return out


def inside(box, p, pad=1.5):
    return box[0] - pad <= p[0] <= box[2] + pad and box[1] - pad <= p[1] <= box[3] + pad


def check(given):
    """Each label text has ink in its box; and where the PDF names the letters, they are those of the label."""
    out = pathlib.Path(given.out)
    truth = json.loads((out / "truth.json").read_text(encoding="utf-8"))
    faults = 0
    for file in sorted(out.glob("*.pack")):
        pixels = pathlib.Path(f"{file}.bin").read_bytes()
        for name, case in cases(file.read_text(encoding="utf-8"), pixels).items():
            points = [p for _, some in case["s"] for p in some if len(some) < 200] + [p for rings in case["f"] for ring in rings for p in ring]
            for region in truth[name]["regions"]:
                box = region["box"]
                names = [text for where, text in case["n"] if inside(box, ((where[0] + where[2]) / 2, (where[1] + where[3]) / 2))]
                dark = 0
                for w, h, at, m in case["p"]:
                    back = truepage.inverse(m)
                    corners = [truepage.on(back, (x, y)) for x in (box[0], box[2]) for y in (box[1], box[3])]
                    for j in range(max(0, int(min(c[1] for c in corners))), min(h, int(max(c[1] for c in corners)) + 1)):
                        row = pixels[at + j * w + max(0, int(min(c[0] for c in corners))):at + j * w + min(w, int(max(c[0] for c in corners)) + 1)]
                        dark += sum(1 for n in row if n < 128)
                drawn = sum(1 for p in points if inside(box, p, 0.0))
                wanted, got = (sorted("".join(some).replace(" ", "")) for some in (region["cells"], names))  # the order is the judge's work
                if not names and not drawn and dark < 8:
                    faults += 1
                    print(f"{name}: no ink where the labels have {region['cells']} at {box}")
                elif names and not drawn and got != wanted:
                    faults += 1
                    print(f"{name}: the labels have {region['cells']}, the PDF names {names}")
    print(f"{faults} places where the labels and the true page differ")


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("what", choices=("pack", "check"))
    ask.add_argument("--out", default=str(ROOT / "target/letters/sheets"))
    ask.add_argument("--sheets", default=str(ROOT / "tests/sheets"))
    ask.add_argument("--seeds", type=int, default=3)
    ask.add_argument("--styles", default=",".join(STYLES))
    given = ask.parse_args()
    {"pack": pack, "check": check}[given.what](given)


if __name__ == "__main__":
    main()
