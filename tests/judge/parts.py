"""The parts of the long check, `./check.sh --daily`, and the steps of the short one, which the CI runs as jobs side by side
(.github/workflows/daily.yml and ci.yml).

    python3 -I tests/judge/parts.py names                                  all parts
    python3 -I tests/judge/parts.py large NAME...                          all, some or none of the large parts in NAME...
    python3 -I tests/judge/parts.py made_of CHANGED                        which of the changed files the network is made of; CHANGED: a file with their names
    python3 -I tests/judge/parts.py sum target/check [--write] [--known F] adds up the parts of the large set, and compares them with known-large.txt
    python3 -I tests/judge/parts.py ended target/parts                     the last job: red when a part is red, was cancelled or is missing
    python3 -I tests/judge/parts.py only NAME...                           all that `./check.sh --only NAME...` has to run
    python3 -I tests/judge/parts.py ran target/parts                       the job of the short check that is called `test`: the same for its steps
    python3 -I tests/judge/parts.py counted check|daily [NAME...]          the logs that have counts for the front page (examples/board), of all steps or of NAME...

Only `taught` is ever left out, and only on a pull request that changes nothing of TAUGHT_OF; then its job leaves LEFT_OUT. A job whose
parts are well leaves their logs in a folder of target/parts; `ended` looks for each of them, and at the result of the jobs in NEEDS.
test_parts.py checks all this with parts that are put in by hand. Original code, no packages.
"""

import argparse
import fnmatch
import json
import os
import pathlib
import re
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import doors  # noqa: E402

LARGE = [f"large-{i}" for i in range(1, doors.PARTS + 1)]
NAMES = ["damaged", "chance", "sizes", *LARGE, "taught"]
LEFT_OUT = "taught.left-out"  # daily.yml writes it
# The steps of ./check.sh that can run alone, and the packs in target/letters that each one makes: aslant.py reads them once more.
STEPS = {
    "lint": (), "page": (), "tests": ("../../tests/*.pack",), "sheets": ("sheets/*.pack",), "limits": ("limits/*.pack",), "gaps": ("gaps/*.pack",),
    "signs": ("doors/*.pack", "alike/*.pack", "turned/traps.pack", "beside/*.pack", "sure/*.pack"),
    "cad": ("cad/*.pack",), "weak": ("weak/*.pack",), "cadfonts": ("cadfonts/*.pack",),
}
BEFORE = {"signs": "packs-of-signs", "sheets": "packs-of-sheets"}
# What the network is made of: the program that teaches it with the modules that it reads, the shapes with all that draws them, and what
# says how it is built and run. test_parts.py follows the imports, so that none is forgotten. src/lib.rs only names the modules.
TAUGHT_OF = (
    "src/*.bin", "src/net.rs", "src/kept.rs", "src/signs.rs", "src/look.rs", "src/frame.rs", "src/ink.rs", "src/paint.rs", "src/seam.rs", "src/doubt.rs",
    "examples/teach/**", "examples/pack/**", "Cargo.toml", "Cargo.lock",
    "tests/judge/shapes.py", "tests/charts/**", "tests/fonts/**", "tests/signs/**", "tests/sheets/letters.py", "tests/sheets/styles.py", "tests/sheets/font.py",
    "check.sh", ".github/workflows/daily.yml", "tests/judge/parts.py",
)


def large_status(chosen):
    """Whether `chosen` holds all, some or none of the parts of the large set."""
    got = set(chosen) & set(LARGE)
    return "all" if len(got) == len(LARGE) else "some" if got else "none"


def made_of(changed):
    """Those of the changed files that the network is made of."""
    return [name for name in changed if any(fnmatch.fnmatchcase(name, of) for of in TAUGHT_OF)]


def add_up(folder, known=doors.HERE / "known-large.txt", write=False):
    """The parts of the large set as one: the same tables and the same comparison as in one piece. 1 when it is red."""
    counts, faces, wrong, cases, every = {}, {}, [], 0, set()
    for i, name in enumerate(LARGE, 1):
        files = sorted(pathlib.Path(folder).glob(f"**/{name}.json"))
        if len(files) != 1:
            print(f"{name}: its counts are there {len(files)} times, and not once")
            return 1
        told = json.loads(files[0].read_text(encoding="utf-8"))
        if told["part"] != i:
            print(f"{name}: these are the counts of part {told['part']}")
            return 1
        for total, some in ((counts, told["counts"]), (faces, told["faces"])):
            for *key, n in some:
                total[tuple(key)] = [a + b for a, b in zip(total.get(tuple(key), [0] * 4), n, strict=True)]
        wrong += told["wrong"]
        cases += told["cases"]
        every.add(told["all"])
    if every != {cases}:
        print(f"the parts have {cases} cases together, and the large set has {sorted(every)}")
        return 1
    return doors.report(counts, faces, wrong, known, write)


def faults(needs, folder, event):
    """What is not well with the jobs and the parts, a line for each. What was left out on purpose is only said."""
    result = needs.get("parts", {}).get("result", "missing")
    out = [] if result == "success" else [f"the jobs of the parts: {result}"]
    for name in NAMES:
        if list(pathlib.Path(folder).glob(f"*/{name}.log")):
            print(f"well      {name}")
        elif name == "taught" and event == "pull_request" and list(pathlib.Path(folder).glob(f"*/{LEFT_OUT}")):
            print(f"left out  {name}, on purpose: nothing that the network is made of has changed")
        else:
            out.append(f"the part {name} is red, was cancelled or is missing")
    return out


def only(chosen):
    """These steps, and what has to run before and after them. None: there is no such step."""
    if not chosen or not set(chosen) <= set(STEPS):
        return None
    before = [BEFORE[name] for name in chosen if name in BEFORE]
    return [*dict.fromkeys(["build", *before, *chosen, *(["aslant", "board"] if any(STEPS[name] for name in chosen) else [])])]


def counted(run, chosen=()):
    """The logs in which examples/board has to find counts, of these steps or parts or of all: what reads pages counts what it read."""
    if run == "check":
        return [name for name in chosen or STEPS if STEPS[name]]
    some = chosen or NAMES
    return [name for name in some if name not in (*LARGE, "taught")] + ["signs-large"] * (large_status(some) == "all")


def not_run(needs, folder):
    """What is not well with the jobs and the steps of the short check, a line for each."""
    result = needs.get("parts", {}).get("result", "missing")
    out = [] if result == "success" else [f"the jobs of the steps: {result}"]
    home = pathlib.Path(folder)
    out += [f"the step {file.stem} is red" for file in sorted(home.glob("*/*.failed"))]
    out += [f"the step {name} did not run" for name in STEPS if not list(home.glob(f"*/{name}.log"))]
    said = "\n".join(file.read_text(encoding="utf-8") for file in sorted(home.glob("*/aslant.log")))
    asked = {name for names in re.findall(r"^aslant of: (.*)$", said, re.M) for name in names.split()}
    out += [f"the rule of a text aslant was not asked for the pages of {name}" for name, packs in STEPS.items() if packs and name not in asked]
    said_of = "\n".join(file.read_text(encoding="utf-8") for file in sorted(home.glob("*/board.log")))
    drawn = {name for names in re.findall(r"^board of: (.*)$", said_of, re.M) for name in names.split()}
    out += [f"the counts of {name} were not looked at for the front page" for name in counted("check") if name not in drawn]
    counts = [[int(n) for n in found] for found in re.findall(r"^aslant: (\d+) pages in (\d+) packs", said, re.M)]
    print(f"{len(STEPS)} steps; aslant: {sum(n for n, _ in counts)} pages in {sum(n for _, n in counts)} packs")
    return out


def main():
    what, more = (sys.argv[1:] or [""])[0], sys.argv[2:]
    if what == "names":
        print(*NAMES)
    elif what == "large":
        print(large_status(more))
    elif what == "made_of" and more:
        print("\n".join(made_of(pathlib.Path(more[0]).read_text(encoding="utf-8").splitlines())))
    elif what == "sum":
        ask = argparse.ArgumentParser(prog="parts.py sum")
        ask.add_argument("folder")
        ask.add_argument("--write", action="store_true")
        ask.add_argument("--known", type=pathlib.Path, default=doors.HERE / "known-large.txt")
        given = ask.parse_args(more)
        sys.exit(add_up(given.folder, given.known, given.write))
    elif what == "only":
        steps = only(more)
        print(*(steps or ["the steps are:", *STEPS]))
        sys.exit(0 if steps else 1)
    elif what == "counted" and more and more[0] in ("check", "daily"):
        print(*counted(more[0], more[1:]))
    elif what == "ran" and more:
        off = not_run(json.loads(os.environ["NEEDS"]), more[0])
        print("\n".join(f"RED       {one}" for one in off) or "All is well")
        sys.exit(1 if off else 0)
    elif what == "ended" and more:
        off = faults(json.loads(os.environ["NEEDS"]), more[0], os.environ.get("GITHUB_EVENT_NAME"))
        off += ["the large set"] if add_up(more[0]) else []
        print("\n" + "\n".join(f"RED       {one}" for one in off) if off else "\nAll is well")
        sys.exit(1 if off else 0)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
