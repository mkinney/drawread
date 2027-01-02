"""The judge of the dimensions that were cut out of the sheets of CAD programs (issue #47): tests/cad/README.md.

    cargo build --release --all-features --examples
    python3 -I tests/judge/cad.py [--write]                  the cuttings here, held against tests/answers/cad.tsv
    python3 -I tests/judge/cad.py --from FOLDER [NAME ...]   those that tests/cad/cut.py wrote into another folder: only the table

Each cutting is asked for six times: alone and with the lines beside it, at 100, 150 and 300 dots per inch. What it says is the text of
the PDF. The verdicts are those of tests/values/README.md: a blank within a number and the end of a text there count, and `x` and `X`
are one sign. Some sure texts that only together say the dimension are WRONG, as a part alone would be used as a size. A sure text with a
digit that is no run of whole words of the dimension is false, and the answer is WRONG, also when a marked text stands beside it: a sure
`6THRU` out of `2x Ø6.6 THRU`. shots.py judges screenshots with the same `verdict`. Beside the lines
only the texts on the place of the cutting are judged; a sure text that stands elsewhere is made of lines, and is counted apart as
`stray`. It is red when one answer is not that of the list, better or worse. test_cad.py checks the verdicts with answers that are put in
by hand. It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import struct
import subprocess
import sys
import zlib

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import score  # noqa: E402

GRADES = ("right", "right, marked", "wrong, marked", "WRONG", "nothing")
VIEWS = [f"{how}-{dpi}" for how in ("alone", "beside") for dpi in (100, 150, 300)]
LIST = ROOT / "tests/answers/cad.tsv"
HEAD = "cutting\tview\tsays\tverdict\tread\tstray"
ON_IT = 0.3  # so much of a text, or of the place of the cutting, has to lie on the other


def pixels(file):
    """(width, rows) of a grey PNG as tests/signs/paint.py writes it: 8 bit, no filter."""
    data, at, packed, wide = file.read_bytes(), 8, b"", 0
    while at < len(data):
        long, name = struct.unpack(">I4s", data[at:at + 8])
        body = data[at + 8:at + 8 + long]
        if name == b"IHDR":
            wide, _, bits, colour = struct.unpack(">IIBB", body[:10])
            if (bits, colour) != (8, 0):
                sys.exit(f"{file.name}: not 8 bit grey")
        elif name == b"IDAT":
            packed += body
        at += 12 + long
    rows = zlib.decompress(packed)
    if any(rows[i] for i in range(0, len(rows), wide + 1)):
        sys.exit(f"{file.name}: a filter, which is not read here")
    return wide, rows


def table(file):
    head, *rows = (line.split("\t") for line in file.read_text(encoding="utf-8").splitlines())
    return [dict(zip(head, row, strict=True)) for row in rows]


def pack(folder, name, out):
    """Writes the pages of a program, and gives [(its row, the view, the place of the cutting on its page in points)]."""
    wide, rows = pixels(folder / f"{name}.png")
    lines, grey, cases = [], bytearray(), []
    for row in table(folder / f"{name}.tsv"):
        box = [float(v) for v in row["box"].split(",")]
        for view in VIEWS:
            x, y, w, h, left, top = map(int, row[view].split(","))
            step = 72 / int(view.split("-")[1])
            lines += [f"case {row['number']}-{view}", f"size {w * step:.4f} {h * step:.4f}",
                      f"p {w} {h} {len(grey)} {step:.6f} 0 0 {step:.6f} {step / 2:.6f} {step / 2:.6f}", "end"]
            for i in range(y, y + h):
                grey += rows[i * (wide + 1) + 1 + x:i * (wide + 1) + 1 + x + w]
            cases.append((row, view, [v - (left if i % 2 == 0 else top) * step for i, v in enumerate(box)]))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    pathlib.Path(f"{out}.bin").write_bytes(grey)
    return cases


def plain(text):
    """Without blanks, but for one between two signs of a number."""
    out = ""
    # Word by word: normal() of the whole text takes away each blank that is not between two digits, also the one in `2. 362`.
    for word in (score.normal(w).replace("x", "X") for w in text.split()):
        both = out and all(c.isdigit() or c in ".," for c in (out[-1], word[0]))
        out += " " * bool(both) + word
    return out


def on_it(area, box):
    """Does a text stand on the place of the cutting?"""
    wide, high = min(area[2], box[2]) - max(area[0], box[0]), min(area[3], box[3]) - max(area[1], box[1])
    size = lambda a: max((a[2] - a[0]) * (a[3] - a[1]), 1e-9)
    return wide > 0 and high > 0 and wide * high > ON_IT * min(size(area), size(box))


def has_digit(text):
    return any(c.isdigit() for c in text["letters"])


def false_ones(says, texts):
    """The sure texts with a digit that are no run of whole words of `says`. A number with a blank in it (`1 1/2`) is one word."""
    words = []
    for word in says.split():
        both = words and all(c.isdigit() or c in ".," for c in (words[-1][-1], word[0]))
        words[-1:] = [f"{words[-1]} {word}"] if both else [*words[-1:], word]
    runs = {plain(" ".join(words[i:j])) for i in range(len(words)) for j in range(i + 1, len(words) + 1)}
    return [t for t in texts if score.is_sure(t) and has_digit(t) and plain(t["letters"]) not in runs]


def verdict(says, texts):
    """(one of GRADES, what was read) of the texts on the place of a dimension, in their order."""
    read = " ¦ ".join(" ".join(t["letters"].split()) for t in texts)
    if not any(c not in score.UNKNOWN + " ¦" for c in read):
        return "nothing", read
    good, sure = plain(" ".join(t["letters"] for t in texts)) == plain(says), all(map(score.is_sure, texts))
    # Some sure texts that only together say the truth: each alone looks like the whole answer, and nothing says that there is more.
    # A mark on one text says nothing of the text beside it: that one is used as a size, and may not be false.
    if false_ones(says, texts) or sure and (not good or len(texts) > 1):
        return "WRONG", read
    return ("right" if sure else "right, marked") if good else "wrong, marked", read


def grade(says, way, view, said, box):
    """(the verdict, what was read, how many sure texts stand elsewhere)"""
    texts, stray = said["texts"], []
    if view.startswith("beside"):
        stray = [t for t in texts if not on_it(t["area"], box) and score.is_sure(t)]
        texts = [t for t in texts if on_it(t["area"], box)]
    what, read = verdict(says, score.in_order(texts, way))
    return what, "" if what == "nothing" else read, len(stray)


def turn(way):
    way = round(float(way)) % 360
    return "level" if way == 0 else "on its side" if way % 90 == 0 else "aslant"


def show(counts, strays):
    head = ("program", "view", "dpi or direction", *GRADES, "all", "stray")
    rows = [head] + [(*key, *(str(c[g]) for g in GRADES), str(sum(c.values())), str(strays[key])) for key, c in counts.items()]
    wide = [max(len(r[i]) for r in rows) for i in range(len(head))]
    return "\n".join("  ".join(v.ljust(w) if i < 3 else v.rjust(w) for i, (v, w) in enumerate(zip(r, wide))) for r in rows)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("names", nargs="*")
    ask.add_argument("--from", dest="folder", type=pathlib.Path)
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--write", action="store_true")
    given = ask.parse_args()
    folder = given.folder or ROOT / "tests/cad"
    out = given.folder / "packs" if given.folder else ROOT / "target/letters/cad"
    names = given.names or sorted(f.stem for f in folder.glob("*.tsv"))
    counts, strays = collections.defaultdict(collections.Counter), collections.Counter()
    lines, wrong = [HEAD], []
    for name in names:
        file = out / f"{name}.pack"
        cases = pack(folder, name, file)
        done = subprocess.run([given.ask, file], capture_output=True, text=True, encoding="utf-8")
        if done.returncode:
            sys.exit(done.stderr.strip())
        answers = {}
        for (row, view, box), line in zip(cases, done.stdout.splitlines(), strict=True):
            what, read, stray = grade(row["says"], float(row["way"]), view, json.loads(line), box)
            answers[row["number"], view] = what
            how, dpi = view.split("-")
            for key in ((name, how, dpi), (name, how, turn(row["way"]))):
                counts[key][what] += 1
                strays[key] += stray
            lines.append("\t".join([f"{name} {row['number']}", view, row["says"], what, read, str(stray)]))
            if what == "WRONG":
                wrong.append(f"{name} {row['number']}, {view}, {turn(row['way'])}: {row['says']} is read as {read}")
    print(show(dict(sorted(counts.items())), strays))
    print("\n".join(f"WRONG  {w}" for w in wrong))
    total = collections.Counter()
    for (_, _, last), c in counts.items():
        if last.isdigit():
            total.update(c)
    print(f"cad: {sum(total.values())} pictures of dimensions of CAD programs: " + "; ".join(f"{total[g]} {g}" for g in GRADES))
    if given.folder:
        (out / "answers.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
        return
    if given.write:
        LIST.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return
    old = LIST.read_text(encoding="utf-8").splitlines()
    gone, come = [x for x in old if x not in set(lines)], [x for x in lines if x not in set(old)]
    if gone or come:
        print("Not as tests/answers/cad.tsv says. Look at each, and then ./check.sh --write:")
        print("\n".join([f"  was: {x}" for x in gone] + [f"  is:  {x}" for x in come]))
        sys.exit(1)


if __name__ == "__main__":
    main()
