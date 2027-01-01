"""Checks parts.py with parts that are put in by hand: a worse count in one part of the large set has to be red, and so has a part that is
red, cancelled or missing; and the list of what the network is made of has to have all that the teaching reads.
`python3 -I tests/judge/test_parts.py`. Original code, no packages.
"""

import contextlib
import io
import json
import pathlib
import re
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import doors  # noqa: E402
import parts  # noqa: E402

ROOT = doors.ROOT
LIST = doors.HERE / "known-large.txt"


def sums(change=lambda told: None):
    """What add_up says of parts that have the faults of known-large.txt between them, after `change`."""
    wrong = [line for line in LIST.read_text(encoding="utf-8").splitlines() if line and not line.startswith("#")]
    told = {}
    for i, name in enumerate(parts.LARGE, 1):
        own = wrong[i - 1::doors.PARTS]
        counts = [["letters", "font", [10, 5, 1, len(own)]]]
        told[name] = {"all": 1000 * doors.PARTS, "part": i, "cases": 1000, "wrong": own, "counts": counts, "faces": counts}
    change(told)
    with tempfile.TemporaryDirectory() as folder:
        for name, one in told.items():
            (pathlib.Path(folder) / f"{name}.json").write_text(json.dumps(one), encoding="utf-8")
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            red = parts.add_up(folder)
    return red, said.getvalue()


def ended(event="pull_request", without=(), chosen=None, **results):
    """How many faults the last job finds: all is well but for the parts `without` and the `results` of the jobs."""
    chosen = parts.NAMES if chosen is None else chosen
    needs = {job: {"result": results.get(job, "success"), "outputs": {}} for job in parts.JOBS if results.get(job) != "missing"}
    if "what" in needs:
        needs["what"]["outputs"]["parts"] = json.dumps(chosen)
    with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
        for name in parts.NAMES:
            if name not in without:
                (pathlib.Path(folder) / f"part-{name}").mkdir()
                (pathlib.Path(folder) / f"part-{name}" / f"{name}.log").touch()
        return len(parts.faults(needs, folder, event))


def read_by(start, pattern, file):
    """All files that `start` leads to by what it names."""
    seen, left = set(), list(start)
    while left:
        path = left.pop()
        if path not in seen and (ROOT / path).is_file():
            seen.add(path)
            left += [file.format(name) for name in re.findall(pattern, (ROOT / path).read_text(encoding="utf-8"), re.M)]
    return seen


def main():
    last = parts.LARGE[-1]
    one_more = lambda told: told[last]["wrong"].append("letters: made up: wanted 1, got 7")
    one_less = lambda told: told[last]["wrong"].pop()
    no_taught = [name for name in parts.NAMES if name != "taught"]
    rust = read_by([str(p.relative_to(ROOT)) for p in (ROOT / "examples/teach").glob("*.rs")], r"\b(?:crate|inside)::(\w+)", "src/{}.rs")
    python = read_by(["tests/sheets/letters.py"], r"^ *(?:from|import) (\w+)", "tests/sheets/{}.py")
    started = re.search(r"^    paths: \[(.*)\]$", (ROOT / ".github/workflows/daily.yml").read_text(encoding="utf-8"), re.M)
    started = re.findall(r'"([^"]+)"', started[1]) if started else []
    checks = {
        "the sum is as the list says": sums()[0] == 0,
        "one more wrong in one part is red, and named": sums(one_more)[0] == 1 and "new: letters: made up: wanted 1, got 7" in sums(one_more)[1],
        "one less wrong in one part is red": sums(one_less)[0] == 1 and "not wrong any more" in sums(one_less)[1],
        "a part of the large set is not there": sums(lambda told: told.pop(last))[0] == 1,
        "a part of the large set is there twice": sums(lambda told: told.update({last: told[parts.LARGE[0]]}))[0] == 1,
        "a part of the large set lost a case": sums(lambda told: told[last].update(cases=999))[0] == 1,
        "the counts are added up": "WRONG without a mark: " in sums()[1] and re.search(r"^letters +font +40 +20 +4 ", sums()[1], re.M) is not None,
        "each case is in one part, and the parts are alike": all(6000 < [doors.part_of(i) for i in range(27000)].count(p) < 7500 for p in range(1, 5)),
        "all is well": ended() == 0,
        "taught is left out on purpose": ended(without=["taught"], chosen=no_taught) == 0,
        "taught was to run and is missing": ended(without=["taught"]) == 1,
        "by the clock and by hand nothing is left out": ended("schedule", ["taught"], no_taught) == 1 == ended("workflow_dispatch", ["taught"], no_taught),
        "no other part is left out": all(ended(without=[name], chosen=[n for n in parts.NAMES if n != name]) == 1 for name in no_taught),
        "a part is red": ended(without=["chance"], part="failure") == 2,
        "a part was cancelled": ended(without=["chance"], part="cancelled") == 2,
        "a job is red, cancelled, skipped or missing": all(ended(oldest=how) == 1 for how in ("failure", "cancelled", "skipped", "missing")),
        "nothing was chosen": ended(what="failure", part="skipped") == 2 and ended(what="missing") == 2,
        "by the clock all parts run": parts.choose() == parts.NAMES,
        "a change of the reader alone does not teach": parts.choose(["src/rows.rs", "src/lib.rs", "tests/judge/known-large.txt"]) == no_taught,
        "a change of what it is made of teaches": all(parts.choose(["README.md", name]) == parts.NAMES for name in
                                                      ("src/letters.bin", "src/net.rs", "examples/teach/learn.rs", "tests/charts/fonts/Arimo.ttf", "check.sh")),
        "all that the teaching reads is in the list": len(rust) > 8 and len(python) > 1 and all("taught" in parts.choose([name]) for name in rust | python),
        "the workflow starts for all that is in the list": set(parts.TAUGHT_OF) <= set(started),
    }
    off = [name for name, good in checks.items() if not good]
    print("\n".join(f"not so: {name}" for name in off) or f"{len(checks)} checks of the parts are right")
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
