"""The parts of the long check, `./check.sh --daily`, which the CI runs as jobs side by side (.github/workflows/daily.yml).

    python3 -I tests/judge/parts.py names                       all parts
    python3 -I tests/judge/parts.py choose [CHANGED]            those to run, as JSON; CHANGED: a file with the names that a pull request changes
    python3 -I tests/judge/parts.py sum target/check            adds up the parts of the large set, and compares them with known-large.txt
    python3 -I tests/judge/parts.py ended target/parts          the last job: red when a part is red, was cancelled or is missing

Only `taught` is ever left out, and only on a pull request that changes nothing of TAUGHT_OF. Each part that is well leaves its logs in
target/parts/part-<name>; `ended` looks for each of them, and at the results of the jobs, which are in the variable NEEDS.
test_parts.py checks all this with parts that are put in by hand. Original code, no packages.
"""

import fnmatch
import json
import os
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import doors  # noqa: E402

LARGE = [f"large-{i}" for i in range(1, doors.PARTS + 1)]
NAMES = ["damaged", "chance", *LARGE, "taught"]
JOBS = ("what", "oldest", "part")  # of daily.yml, before the last one
# What the network is made of: the program that teaches it with the modules that it reads, the shapes with all that draws them, and what
# says how it is built and run. test_parts.py follows the imports, so that none is forgotten. src/lib.rs only names the modules.
TAUGHT_OF = (
    "src/*.bin", "src/net.rs", "src/kept.rs", "src/signs.rs", "src/look.rs", "src/frame.rs", "src/ink.rs", "src/paint.rs", "src/seam.rs", "src/doubt.rs",
    "examples/teach/**", "examples/pack/**", "Cargo.toml", "Cargo.lock",
    "tests/judge/shapes.py", "tests/charts/**", "tests/signs/**", "tests/sheets/letters.py", "tests/sheets/styles.py", "tests/sheets/font.py",
    "check.sh", ".github/workflows/daily.yml", "tests/judge/parts.py",
)


def choose(changed=None):
    """The parts to run; `changed`: the names of a pull request, or None by the clock and by hand."""
    made_of = changed is None or any(fnmatch.fnmatchcase(name, of) for name in changed for of in TAUGHT_OF)
    return [name for name in NAMES if name != "taught" or made_of]


def add_up(folder, known=doors.HERE / "known-large.txt"):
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
    return doors.report(counts, faces, wrong, known)


def faults(needs, folder, event):
    """What is not well with the jobs and the parts, a line for each. What was left out on purpose is only said."""
    out = [f"the job {job}: {needs.get(job, {}).get('result', 'missing')}" for job in JOBS if needs.get(job, {}).get("result") != "success"]
    try:
        chosen = json.loads(needs["what"]["outputs"]["parts"])
    except (KeyError, TypeError, ValueError):
        return [*out, "nothing says which parts had to run"]
    for name in NAMES:
        if (pathlib.Path(folder) / f"part-{name}" / f"{name}.log").is_file():
            print(f"well      {name}")
        elif name == "taught" and name not in chosen and event == "pull_request":
            print(f"left out  {name}, on purpose: nothing that the network is made of has changed")
        else:
            out.append(f"the part {name} is red, was cancelled or is missing")
    return out


def main():
    what, more = (sys.argv[1:] or [""])[0], sys.argv[2:]
    if what == "names":
        print(*NAMES)
    elif what == "choose":
        print(json.dumps(choose(pathlib.Path(more[0]).read_text(encoding="utf-8").splitlines() if more else None)))
    elif what == "sum" and more:
        sys.exit(add_up(more[0]))
    elif what == "ended" and more:
        off = faults(json.loads(os.environ["NEEDS"]), more[0], os.environ.get("GITHUB_EVENT_NAME"))
        off += ["the large set"] if add_up(more[0]) else []
        print("\n" + "\n".join(f"RED       {one}" for one in off) if off else "\nAll is well")
        sys.exit(1 if off else 0)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
