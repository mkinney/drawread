"""The judge of whole sheets that are read as pictures (issue #54): tests/whole/README.md.

    cargo build --release --all-features --examples
    python3 -I tests/judge/whole.py [--write]        held against tests/answers/whole.tsv
    python3 -I tests/judge/whole.py --tell           and each text that is not right, and the junk

Five sheets, each at 100, 150, 200 and 300 dots per inch and at 200 after a JPEG. What a sheet says, and where, is the text of its PDF.
Each text of the answer belongs to the one text of the sheet on whose place it stands most; what a neighbour says is no mistake of this
one. What stands on no text of the sheet is made of lines and circles, and is JUNK, with a mark or without one. The verdicts are
those of tests/values/README.md, with one of their own: a text that comes in pieces, cut only at its blanks and never within a number,
and in their order. It is red when one answer is not that of the list, better or worse. test_whole.py checks the verdicts with answers
that are put in by hand. It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import struct
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import cad  # noqa: E402
import score  # noqa: E402

VIEWS = ("100", "150", "200", "300", "200-jpeg")
GRADES = ("right", "right, marked", "in pieces", "wrong, marked", "WRONG", "nothing")
RIGHT, MARKED, PIECES, WRONG_MARKED, WRONG, NOTHING = GRADES
JUNK, SURE_JUNK = "junk, marked", "JUNK"
FOLDER = ROOT / "tests/whole"
LIST = ROOT / "tests/answers/whole.tsv"
HEAD = "sheet\tview\tpart\tsays\tverdict\tread"


def share(area, box):
    """How much of the smaller one of the two lies on the other."""
    wide, high = min(area[2], box[2]) - max(area[0], box[0]), min(area[3], box[3]) - max(area[1], box[1])
    size = lambda a: max((a[2] - a[0]) * (a[3] - a[1]), 1e-9)
    return wide * high / min(size(area), size(box)) if wide > 0 and high > 0 else 0.0


def homes(texts, rows):
    """([the texts of the answer on the place of each text of the sheet], [those on none])"""
    own, none = [[] for _ in rows], []
    for t in texts:
        on, i = max((share(t["area"], row["box"]), -i) for i, row in enumerate(rows))
        (own[-i] if on > cad.ON_IT else none).append(t)
    return own, none


def whole(says, pieces):
    """Are these the words of the text, cut at its blanks only, and never between two signs of a number?"""
    bare = lambda text: len("".join(text.split()))
    fine = {bare(says[:i]) for i, c in enumerate(says) if c == " " and not (says[i - 1].isdigit() and says[i + 1].isdigit())}
    return all(bare("".join(pieces[:i])) in fine for i in range(1, len(pieces)))


def grade(row, texts):
    """(the verdict, what was read)"""
    texts = score.in_order(texts, float(row["way"]))
    pieces = [" ".join(t["letters"].split()) for t in texts]
    read = " ¦ ".join(pieces)
    if not read.replace(score.UNKNOWN, "").replace("¦", "").strip():
        return NOTHING, read
    sure = all(map(score.is_sure, texts))
    if cad.plain(" ".join(pieces)) != cad.plain(row["says"]):
        return WRONG if sure else WRONG_MARKED, read
    if len(pieces) > 1:
        return PIECES if whole(row["says"], pieces) else WRONG if sure else WRONG_MARKED, read
    return RIGHT if sure else MARKED, read


def judged(rows, said):
    """[(part, what the sheet says, the verdict, what was read)] of one picture, with its junk at the end."""
    own, none = homes(said["texts"], rows)
    out = [(row["part"], row["says"], *grade(row, some)) for row, some in zip(rows, own)]
    junk = lambda t: ("-", "{:.0f},{:.0f}".format(*t["area"]), SURE_JUNK if score.is_sure(t) else JUNK, " ".join(t["letters"].split()))
    return out + sorted(map(junk, none), key=lambda j: [int(v) for v in j[1].split(",")])


def sheets():
    """{sheet: its rows of truth.tsv}"""
    out = collections.defaultdict(list)
    for row in cad.table(FOLDER / "truth.tsv"):
        out[row["sheet"]].append(row | {"box": [float(v) for v in row["box"].split(",")]})
    return out


def pack(truth, out):
    lines, grey = [], bytearray()
    for name, rows in truth.items():
        for view in VIEWS:
            file = FOLDER / f"{name}-{view}.png"
            wide, data = cad.pixels(file)
            high, step = struct.unpack(">I", file.read_bytes()[20:24])[0], 72 / int(view.split("-")[0])
            lines += [f"case {name}/{view}", f"size {rows[0]['width']} {rows[0]['height']}",
                      f"p {wide} {high} {len(grey)} {step:.6f} 0 0 {step:.6f} {step / 2:.6f} {step / 2:.6f}", "end"]
            grey += b"".join(data[y * (wide + 1) + 1:(y + 1) * (wide + 1)] for y in range(high))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    pathlib.Path(f"{out}.bin").write_bytes(grey)


def show(found):
    """The table for a person: sizes and notes, then the frame, by view."""
    counts = collections.defaultdict(collections.Counter)
    for _, view, part, _, what, _ in found:
        counts[part, view][what] += 1
    out = [f"{'':6}{'view':10}" + "".join(g.rjust(15) for g in GRADES) + "all".rjust(6)]
    for part in ("size", "frame"):
        for view in VIEWS:
            c = counts[part, view]
            out.append(f"{part:6}{view:10}" + "".join(str(c[g]).rjust(15) for g in GRADES) + str(sum(c.values())).rjust(6))
    out += [f"junk  {view:10}{counts['-', view][JUNK]:15} with a mark, {counts['-', view][SURE_JUNK]} without one" for view in VIEWS]
    return "\n".join(out)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(ROOT / "target/release/examples/ask"))
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--tell", action="store_true")
    given = ask.parse_args()
    truth, file = sheets(), ROOT / "target/letters/whole/whole.pack"
    pack(truth, file)
    done = subprocess.run([given.ask, file], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    found = []
    for line in done.stdout.splitlines():
        said = json.loads(line)
        name, view = said["name"].split("/")
        if said["refused"]:
            sys.exit(f"{said['name']} is refused: {said['refused']}")
        found += [(name, view, *one) for one in judged(truth[name], said)]
    print(show(found))
    if given.tell:
        print("\n".join("\t".join(one) for one in found if one[4] != RIGHT))
    print("\n".join(f"WRONG WITHOUT A MARK: {' '.join(one)}" for one in found if one[4] in (WRONG, SURE_JUNK)))
    total = collections.Counter((one[2], one[4]) for one in found)
    print(f"whole: {sum(n for (part, _), n in total.items() if part == 'size')} sizes and notes on whole sheets: "
          + "; ".join(f"{total['size', g]} {g}" for g in GRADES) + f"; junk: {total['-', JUNK]} with a mark, {total['-', SURE_JUNK]} without one")
    lines = [HEAD] + ["\t".join(one) for one in found]
    if given.write:
        LIST.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return
    old = collections.Counter(LIST.read_text(encoding="utf-8").splitlines())
    now = collections.Counter(lines)
    gone, come = list((old - now).elements()), list((now - old).elements())
    if gone or come:
        print("Not as tests/answers/whole.tsv says. Look at each, and then ./check.sh --write:")
        print("\n".join([f"  was: {x}" for x in gone] + [f"  is:  {x}" for x in come]))
        sys.exit(1)


if __name__ == "__main__":
    main()
