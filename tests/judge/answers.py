"""Holds each answer of the reader byte for byte: a change that nobody looked at is red.

    python3 -I tests/judge/answers.py doors|alike|cadfonts|sheets|damaged [--write] [--from target/letters]

tests/answers/SET.tsv has a line for each page: its pack and name, the first 16 digits of the SHA-256 of the line that the example
`ask` prints for it, and for a person the texts of that line, with `?` behind a text that has a doubt or a second reading as good. The
first lists were made with the crate in pdf2sc, before it moved here. Original code, no packages.
"""

import argparse
import hashlib
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LISTS = ROOT / "tests" / "answers"
SETS = {"doors": "doors", "alike": "alike", "cadfonts": "cadfonts", "sheets": "sheets", "damaged": "sheets/damaged-1"}  # the folder of each under target/letters
SHOWN = 12


def short(line):
    said = json.loads(line)
    if said["refused"]:
        return "refused: " + said["refused"]
    texts = (t["letters"] + "?" * bool(t["doubts"] or t["margin"] == "narrow") for t in said["texts"] if not t["named"])
    return " ¦ ".join(" ".join(t.split()) for t in texts)


def now(what, folder, packs=None):
    """{pack/page: (sum, texts)}, from the answers that `ask` has just given: to these packs, or to all in the folder."""
    out = {}
    for file in sorted((folder / SETS[what]).glob("*.both.jsonl")):
        pack = file.name.removesuffix(".both.jsonl")
        if packs is not None and pack not in packs:
            continue
        for line in file.read_text(encoding="utf-8").splitlines():
            name = json.loads(line)["name"]
            out[f"{pack}/{name}"] = (hashlib.sha256(line.encode()).hexdigest()[:16], short(line))
    return out


def differ(old, new):
    """The texts that went and those that came, for a person."""
    if old is None or new is None:
        return "this page is new" if old is None else "this page is gone"
    a, b = old[1].split(" ¦ "), new[1].split(" ¦ ")
    gone, come = [t for t in a if t not in b], [t for t in b if t not in a]
    if not gone and not come:
        return "the same texts, but other places or other readings beside them"
    return (" ¦ ".join(gone) or "nothing") + " => " + (" ¦ ".join(come) or "nothing")


def check(what, write=False, folder=ROOT / "target" / "letters", packs=None):
    """True when the answers are those of the list. `write` makes the list new. `packs`: the names of those that were asked about."""
    file, is_ = LISTS / f"{what}.tsv", now(what, folder, packs)
    if not is_:
        sys.exit(f"{what}: no answers, ask first")
    if write:
        file.parent.mkdir(exist_ok=True)
        file.write_text("".join(f"{name}\t{sum_}\t{texts}\n" for name, (sum_, texts) in is_.items()), encoding="utf-8")
        print(f"{what}: {len(is_)} answers written")
        return True
    was = {}
    for line in file.read_text(encoding="utf-8").splitlines():
        name, sum_, texts = line.split("\t")
        was[name] = (sum_, texts)
    other = [name for name in dict.fromkeys([*was, *is_]) if was.get(name) != is_.get(name)]
    print(f"{what}: {len(is_)} answers, {len(other)} are not those of tests/answers/{what}.tsv")
    for name in other[:SHOWN]:
        print(f"  {name}: {differ(was.get(name), is_.get(name))}")
    if other:
        how = "./check.sh --daily --write damaged" if what == "damaged" else "./check.sh --write"
        print(f"  Look at each of them. When all are better or as good: {how}")
    return not other


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("what", choices=SETS)
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--from", dest="folder", type=pathlib.Path, default=ROOT / "target" / "letters")
    given = ask.parse_args()
    sys.exit(0 if check(given.what, given.write, given.folder) else 1)


if __name__ == "__main__":
    main()
