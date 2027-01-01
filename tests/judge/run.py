"""Asks the reader about the packs that the other tools here made, and hands the answers to their judges (#309).

    cargo build --release --all-features --examples                  builds the example `ask`
    python3 -I tests/judge/run.py doors  [--write] [--large [--part 1]] [--way net] [--numbers DIR] [--signs DIR]
    python3 -I tests/judge/run.py sheets [--write] [--damaged 1] [--worn grain]

`doors`: the single signs of tests/signs, packed by doors.py into target/letters/doors. `sheets`: the made-up sheets, packed by
sheets.py into target/letters/sheets; `--damaged n`: those that damage.py damaged with the seed n; `--worn kind`: the pictures of
the styles `scan` and `screenshot`, worn by the example `wear` (grain, light, faint, broken, thick, blueprint, fax, jpeg, dpi100,
dpi300, dpi600), judged by the same truth. `--way` and `--numbers` go
to `ask`: one witness alone, or the numbers of another teaching. The answers stand beside the packs, with the way in their name.
When nothing but a set was asked for they have to be those of tests/answers; `--write` makes that list new. `--large`: the packs are
in target/letters/doors-large, and what is wrong without a mark has to be what known-large.txt says; `--write` makes that list new. `--part`: one part of
them, whose counts go to target/check/large-<part>.json for parts.py.
Original code, no packages.
"""

import argparse
import pathlib
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import answers  # noqa: E402

ROOT = HERE.parents[1]
ASK = ROOT / "target/release/examples/ask"
WEAR = ROOT / "target/release/examples/wear"



def asked(pack, way, numbers):
    """The file with the answers to one pack."""
    out = pack.with_suffix(f".{way}.jsonl")
    more = ["--numbers", numbers] if numbers else []
    with open(out, "w", encoding="utf-8") as file:
        done = subprocess.run([ASK, pack, *(["--way", way] if way != "both" else []), *more], stdout=file, stderr=subprocess.PIPE, text=True)
    if done.returncode:
        sys.exit(f"{pack.name}: {done.stderr.strip()}")
    return out


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("what", choices=("doors", "sheets"))
    ask.add_argument("--way", default="both", choices=("both", "net", "map", "zones"))
    ask.add_argument("--numbers")
    ask.add_argument("--signs", default=str(ROOT / "tests/signs"))
    ask.add_argument("--damaged")
    ask.add_argument("--worn")
    ask.add_argument("--only", help="doors or styles, with commas between them")
    ask.add_argument("--large", action="store_true")
    ask.add_argument("--part", help="of the large set")
    ask.add_argument("--write", action="store_true")
    given, more = ask.parse_known_args()
    if not ASK.exists():
        sys.exit("build the example first: cargo build --release --all-features --examples")
    folder = ROOT / "target/letters" / (given.what + "-large" * given.large)
    if given.part:
        folder = folder / f"part-{given.part}"
        more += ["--tell", ROOT / f"target/check/large-{given.part}.json"]
    if given.damaged:
        folder = folder / f"damaged-{given.damaged}"
    if given.worn:
        worn = folder / f"worn-{given.worn}"
        worn.mkdir(exist_ok=True)
        for style in ("scan", "screenshot"):
            done = subprocess.run([WEAR, folder / f"{style}.pack", worn / f"{style}.pack", given.worn], stderr=subprocess.PIPE, text=True)
            if done.returncode:
                sys.exit(f"{style}: {done.stderr.strip()}")
        shutil.copy(folder / "truth.json", worn / "truth.json")
        folder = worn
    only = given.only.split(",") if given.only else None
    packs = sorted(p for p in folder.glob("*.pack") if only is None or p.stem in only)
    if not packs:
        sys.exit(f"no packs in {folder.relative_to(ROOT)}: make them first")
    said = [asked(p, given.way, given.numbers) for p in packs]
    python = [sys.executable, "-I"]
    if given.what == "doors":
        pairs = [f"{p.stem}={a}" for p, a in zip(packs, said)]
        call = [*python, HERE / "doors.py", "score", folder, *pairs, "--signs", given.signs, *more]
        if given.large:
            call += ["--known", HERE / "known-large.txt", *(["--write"] if given.write else [])]
    else:
        call = [*python, HERE / "score.py", folder / "truth.json", *said, *(["--damaged"] if given.damaged else []), *more]
    wrong = subprocess.run(call).returncode
    usual = given.way == "both" and given.damaged in (None, "1") and not (given.numbers or given.worn or given.only or given.large)
    same = not usual or answers.check("damaged" if given.damaged else given.what, given.write)
    sys.exit(1 if wrong or not same else 0)


if __name__ == "__main__":
    main()
