"""Each row of the lists of threads, drills and words (src/tables), and each fraction of an inch rule, written in two fonts: it comes out
as itself, or with a mark, and none has the mark `Unusual`, `Word` or `Fraction` when it was read right.

    python3 -I tests/judge/usual.py [--write] [--ask <the example ask>]

One of the fonts the teaching had (Arimo), and one it never saw (PT Sans Narrow). It draws the words as doors.py does, asks the example `ask`, and
compares the letters; the size of a letter is not judged (`x` and `X`). What is wrong without a mark today stands in
known-usual.txt, which may only get shorter. It also asks that each two signs which the reader took for each other in
tests/answers/alike.tsv are look-alikes for the proposals (PAIRS of src/usual.rs). It shares no code with the reader.
Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import re
import subprocess
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import alike  # noqa: E402
import answers  # noqa: E402
import doors  # noqa: E402

FACES = ("plain", "narrow")
OF_LISTS = ("Unusual", "Word", "Fraction")  # the doubts that the lists give
BLANK = 0.6  # between two words, in heights of a capital
KNOWN = doors.HERE / "known-usual.txt"


def rows(name):
    lines = (doors.ROOT / "src/tables" / name).read_text(encoding="utf-8").splitlines()
    return [line.split("\t") for line in lines if line != "#" and not line.startswith("# ")][1:]


def words():
    """(metric, inch, word or fraction; what a drawing writes)"""
    for series, size, pitch, *_ in rows("threads.tsv"):
        if series in ("coarse", "fine"):
            yield "metric", f"{size}x{pitch}-6H"
            if series == "coarse":
                yield "metric", size
        elif series in ("NPT", "ACME"):
            yield "inch", f"{size}-{pitch} {series}"
        else:
            number = "#" if size.isdigit() and not (size == "1" and int(pitch) < 64) else ""
            yield "inch", f"{number}{size}-{pitch} {series}-2B"
    for name, unit, _ in rows("drills.tsv"):
        yield "metric" if unit == "mm" else "inch", f"{name} DRILL"
    for word, *_ in rows("words.tsv"):
        yield "word", word
    for below in (2, 4, 8, 16, 32, 64):
        yield from (("fraction", f"{above}/{below}") for above in range(1, below, 2))


def line_of(s, face, text):
    """The shapes of a text with its blanks."""
    out, at = [], 0.0
    for word in text.split():
        shapes = doors.by_letter(s, face, {"text": word, "sign": word})
        out += [[[(x + at, y) for x, y in k] for k in shape] for shape in shapes]
        at = max(x for shape in out for k in shape for x, _ in k) + BLANK
    return out


def not_alike(s):
    """Pairs that the reader took for each other in the words of alike.py, one sign of a word, and that src/usual.rs does not have."""
    source = (doors.ROOT / "src/usual.rs").read_text(encoding="utf-8")
    pairs = {frozenset((a, b)) for a, more in re.findall(r"^    \('(.)', \"([^\"]+)\"\),$", source, re.M) for b in more}
    taken = set()
    lines = (answers.LISTS / "alike.tsv").read_text(encoding="utf-8").splitlines()
    for (_, word, _), line in zip(alike.cases(s), lines, strict=True):
        got = "".join(line.split("\t")[2].split(" ¦ ")[0].rstrip("?").split())
        other = [(a, b) for a, b in zip(word, got) if a.upper() != b.upper()]
        if len(got) == len(word) and len(other) == 1 and "\ufffd" not in other[0]:
            taken.add(frozenset(other[0]))
    # Both stand for a 1, and no thread has an I.
    return sorted("".join(sorted(p)) for p in taken - pairs if not p <= set("1Il/("))


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(doors.ROOT / "target/release/examples/ask"))
    ask.add_argument("--write", action="store_true", help="what is wrong today is the new known-usual.txt")
    given = ask.parse_args()
    s = doors.Signs(str(doors.ROOT / "tests/signs"))
    cases = [(face, *word) for word in words() for face in FACES]
    pack = doors.ROOT / "target/letters/usual/usual.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    lines = (line for i, (face, _, text) in enumerate(cases) for line in doors.drawn(i, shapes=line_of(s, face, text)))
    pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
    done = subprocess.run([given.ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    counts, wrong, marked = collections.Counter(), [], []
    for (face, kind, text), line in zip(cases, done.stdout.splitlines(), strict=True):
        said = json.loads(line)
        grade, got = alike.grade("".join(text.split()), said)
        counts[kind, grade] += 1
        if grade == "WRONG":
            wrong.append(f"{face}: {text} is read as a sure {got}")
        # A row that was read in pieces has pieces that are in no list.
        if grade.startswith("right") and len(said["texts"]) == 1 and any(set(OF_LISTS) & set(t["doubts"]) for t in said["texts"]):
            marked.append(f"{face}: {text} is in the list and has the mark of one that is not")
    pack.with_suffix(".both.jsonl").write_text(done.stdout, encoding="utf-8")
    for kind in ("metric", "inch", "word", "fraction"):
        of = ", ".join(f"{counts[kind, g]} {g}" for g in ("right", "right, marked", "marked", "WRONG"))
        print(f"usual: {sum(n for (k, _), n in counts.items() if k == kind)} {kind} rows in two fonts: {of}")
    off = doors.against(KNOWN, wrong, given.write)
    pairs = not_alike(s)
    print("\n".join([*off, *marked, *(f"{p}: taken for each other, and no look-alikes in src/usual.rs" for p in pairs)]))
    sys.exit(1 if off or marked or pairs else 0)


if __name__ == "__main__":
    main()
