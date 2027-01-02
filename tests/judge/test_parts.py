"""Checks parts.py with parts that are put in by hand: a worse count in one part of the large set has to be red, and so has a part that is
red, cancelled or missing, also a step of the short check; the list of what the network is made of has to have all that the teaching
reads; what a run before left behind is not read, and a pack that nobody reads is red; and daily.yml, ci.yml and check.sh must stay in step
with parts.py. `python3 -I tests/judge/test_parts.py`. Original code, no packages.
"""

import contextlib
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import answers  # noqa: E402
import aslant  # noqa: E402
import doors  # noqa: E402
import parts  # noqa: E402
import run  # noqa: E402
import shapes  # noqa: E402

ROOT = doors.ROOT
LIST = doors.HERE / "known-large.txt"
# Packs that lie in target/letters after the long check, after a try by hand, and after a run of an older ./check.sh.
LEFT = ("shapes.pack", "turned/chance.pack", "turned/sizes-1.pack", "turned/aslant-1.pack", "sheets/damaged-1/scan.pack", "sheets/worn-fax/scan.pack",
        "doors-large/part-1/words.pack", "sure/chance-2.pack", "cad/older.pack", "older/older.pack")
OWN = ("sure/", "cad/")  # folders where all that is new is of a step


def fake_parts(change=lambda told: None):
    """Fake part counts that have the faults of known-large.txt between them, after `change`."""
    wrong = [line for line in LIST.read_text(encoding="utf-8").splitlines() if line and not line.startswith("#")]
    told = {}
    for i, name in enumerate(parts.LARGE, 1):
        own = wrong[i - 1::doors.PARTS]
        counts = [["letters", "font", [10, 5, 1, len(own)]]]
        told[name] = {"all": 1000 * doors.PARTS, "part": i, "cases": 1000, "wrong": own, "counts": counts, "faces": counts}
    change(told)
    return told


def sums(change=lambda told: None):
    """What add_up says of fake parts after `change`."""
    told = fake_parts(change)
    with tempfile.TemporaryDirectory() as folder:
        for name, one in told.items():
            (pathlib.Path(folder) / f"{name}.json").write_text(json.dumps(one), encoding="utf-8")
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            red = parts.add_up(folder)
    return red, said.getvalue()


def sum_writes(change, expect_red=False):
    """Calls `parts.py sum --write --known COPY` on fake parts; says whether the exit and COPY are as wanted."""
    told = fake_parts(change)
    original = LIST.read_text(encoding="utf-8")
    head = [line for line in original.splitlines() if line.startswith("#")]
    with tempfile.TemporaryDirectory() as folder:
        home = pathlib.Path(folder)
        for name, one in told.items():
            (home / f"{name}.json").write_text(json.dumps(one), encoding="utf-8")
        copy = home / "known-large.txt"
        copy.write_text(original, encoding="utf-8")
        done = subprocess.run([sys.executable, "-I", str(doors.HERE / "parts.py"), "sum", str(home), "--known", str(copy), "--write"],
                              capture_output=True, text=True, encoding="utf-8")
        if expect_red:
            return done.returncode == 1 and copy.read_text(encoding="utf-8") == original
        after = copy.read_text(encoding="utf-8").splitlines()
        wanted = sorted(line for one in told.values() for line in one["wrong"])
        with contextlib.redirect_stdout(io.StringIO()):
            green = parts.add_up(home, copy) == 0
        return done.returncode == 0 and after == [*head, *wanted] and green


def ended(event="pull_request", without=(), left_out=False, result="success"):
    """How many faults the last job finds: all is well but for the parts `without` and the `result` of the jobs."""
    with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
        for file in [f"{name}.log" for name in parts.NAMES if name not in without] + [parts.LEFT_OUT] * left_out:
            home = pathlib.Path(folder) / f"of-{file}"
            home.mkdir()
            (home / file).touch()
        return len(parts.faults({"parts": {"result": result}} if result else {}, folder, event))


def ran(jobs, without=(), red=(), result="success", aslant=True, board=True):
    """How many faults the last job of the short check finds, when each of `jobs` ran its steps but for those `without`."""
    with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
        for i, names in enumerate(jobs):
            home = pathlib.Path(folder) / f"steps-{i}"
            home.mkdir()
            for name in set(names) - set(without):
                (home / f"{name}.log").touch()
            for name in set(names) & set(red):
                (home / f"{name}.failed").touch()
            if board:
                (home / "board.log").write_text(f"board of: {' '.join(parts.counted('check', names))}\nboard: 5 WRONG\n", encoding="utf-8")
            if aslant:
                (home / "aslant.log").write_text(f"aslant of: {' '.join(n for n in names if parts.STEPS[n])}\naslant: 5 pages in 1 packs, 0\n", encoding="utf-8")
        return len(parts.not_run({"parts": {"result": result}} if result else {}, folder))


def packs_read(names=tuple(parts.STEPS), old=(), new=(), without=()):
    """Does aslant.py read just the packs of the steps `names`, one of each kind but for those `without`, when the packs `old` were there
    before the run and `new` came in it? Or what it says when it is red."""
    with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
        letters, began = pathlib.Path(folder).resolve() / "target/letters", pathlib.Path(folder) / "began"
        letters.mkdir(parents=True)
        made = [kind.replace("*", "made") for name in names for kind in parts.STEPS[name]]
        began.touch()
        now = began.stat().st_mtime_ns
        for some, when in ((old, now - 10**9), ([pack for pack in made if pack not in without] + list(new), now)):
            for pack in some:
                (letters / pack).parent.mkdir(parents=True, exist_ok=True)
                (letters / pack).touch()
                os.utime(letters / pack, ns=(when, when))
        try:
            read = aslant.of_steps([name for name in names if parts.STEPS[name]], letters, began)
        except SystemExit as red:
            return str(red)
        return sorted(os.path.relpath(pack, letters) for pack in read) == sorted(made)


def set_read(what, more=(), without=()):
    """Does run.py read just the packs of the set `what`, with the packs `more` in the folder too? Or what it says when it is red."""
    with tempfile.TemporaryDirectory() as folder:
        home = pathlib.Path(folder)
        names = doors.DOORS if what == "doors" else ("lines", "scan")
        (home / "truth.json").write_text(json.dumps({f"a-{style}-0": {"style": style} for style in ("lines", "scan")}), encoding="utf-8")
        for name in {*names, *more} - set(without):
            (home / f"{name}.pack").touch()
        try:
            return [pack.stem for pack in run.packs_of(what, home)] == sorted(names)
        except SystemExit as red:
            return str(red)


def answers_of(packs):
    """The pages that answers.py holds against the list, when an older run left the answers to the pack `old` beside those to `own`."""
    with tempfile.TemporaryDirectory() as folder:
        home = pathlib.Path(folder) / answers.SETS["doors"]
        home.mkdir(parents=True)
        for name in ("own", "old"):
            (home / f"{name}.both.jsonl").write_text('{"name":"1","refused":null,"texts":[]}\n', encoding="utf-8")
        return list(answers.now("doors", pathlib.Path(folder), packs))


def read_rust(start):
    """All Rust files reached from `start` through `#[path = "..."]`, `mod ...;`, `crate::` and `inside::`."""
    seen, left = set(), list(start)
    while left:
        path = left.pop()
        full = ROOT / path
        if path in seen or not full.is_file():
            continue
        seen.add(path)
        text = full.read_text(encoding="utf-8")
        for rel in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', text):
            target = (full.parent / rel).resolve()
            if target.is_file() and target.is_relative_to(ROOT):
                left.append(str(target.relative_to(ROOT)))
        for name in re.findall(r"^ *mod (\w+);", text, re.M):
            if (full.parent / f"{name}.rs").is_file():
                left.append(str((full.parent / f"{name}.rs").relative_to(ROOT)))
        left += [f"src/{name}.rs" for name in re.findall(r"\b(?:crate|inside)::(\w+)", text)]
    return seen


def read_python(start):
    """All Python files reached from `start` through imports, `load(...)` and `own_copy(...)`."""
    dirs = [ROOT / "tests/charts", ROOT / "tests/signs", ROOT / "tests/sheets"]
    seen, left = set(), list(start)
    while left:
        path = left.pop()
        full = ROOT / path
        if path in seen or not full.is_file():
            continue
        seen.add(path)
        text = full.read_text(encoding="utf-8")
        for name in re.findall(r"^ *(?:from|import) (\w+)", text, re.M):
            if (full.parent / f"{name}.py").is_file():
                left.append(str((full.parent / f"{name}.py").relative_to(ROOT)))
        for call in re.findall(r"\bload\(([^)]+)\)", text):
            for name in re.findall(r'"(\w+)"', call):
                for folder in dirs:
                    if (folder / f"{name}.py").is_file():
                        left.append(str((folder / f"{name}.py").relative_to(ROOT)))
        for name in re.findall(r'\bown_copy\("(\w+)"\)', text):
            if (ROOT / "tests/sheets" / f"{name}.py").is_file():
                left.append(f"tests/sheets/{name}.py")
    return seen


def covered(pattern, started):
    """Does one of the paths in daily.yml start the workflow for every file that `pattern` matches?"""
    return pattern in started or any(s.endswith("/**") and pattern.startswith(s[:-2]) for s in started)


def non_ascii_diff():
    """In a real git repo, `git -c core.quotePath=false diff` passes a non-ASCII font name to made_of unquoted."""
    name = "tests/fonts/Stra\u00dfe.ttf"
    env = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
    with tempfile.TemporaryDirectory() as folder:
        home = pathlib.Path(folder)
        git = lambda *args: subprocess.run(["git", "-C", str(home), *args], check=True, capture_output=True, text=True, encoding="utf-8", env=env)
        git("init", "-q")
        git("config", "user.name", "test")
        git("config", "user.email", "test@example.com")
        (home / "README.md").write_text("a\n", encoding="utf-8")
        git("add", "README.md")
        git("commit", "-q", "-m", "first")
        (home / name).parent.mkdir(parents=True)
        (home / name).write_bytes(b"font")
        git("add", name)
        git("commit", "-q", "-m", "second")
        unquoted = git("-c", "core.quotePath=false", "diff", "--name-only", "--no-renames", "HEAD^1", "HEAD").stdout.splitlines()
        quoted = git("-c", "core.quotePath=true", "diff", "--name-only", "--no-renames", "HEAD^1", "HEAD").stdout.splitlines()
        return parts.made_of(unquoted) == [name] and parts.made_of(quoted) == []


def remedy_for(what):
    """What answers.check prints when one answer of `what` differs from its list."""
    with tempfile.TemporaryDirectory() as folder:
        home = pathlib.Path(folder) / answers.SETS[what]
        home.mkdir(parents=True)
        (home / "fake.both.jsonl").write_text('{"name":"made-up","refused":null,"texts":[]}\n', encoding="utf-8")
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            ok = answers.check(what, write=False, folder=pathlib.Path(folder))
    return ok, said.getvalue()


def check_sh_rejects(expect, *args):
    """check.sh refuses bad option combinations with status 2 and prints `expect` before doing work."""
    done = subprocess.run(["bash", str(ROOT / "check.sh"), *args], capture_output=True, text=True, encoding="utf-8")
    return done.returncode == 2 and expect in done.stdout


def main():
    last = parts.LARGE[-1]
    one_more = lambda told: told[last]["wrong"].append("letters: made up: wanted 1, got 7")
    one_less = lambda told: told[last]["wrong"].pop()
    rust = read_rust([str(p.relative_to(ROOT)) for p in (ROOT / "examples/teach").glob("*.rs")])
    python = read_python(["tests/judge/shapes.py"])
    fonts = {f"tests/fonts/{name}.ttf" for name in shapes.TAUGHT_FONTS}
    fixed = {"src/letters.bin", "src/examples.bin", "Cargo.toml", "Cargo.lock",
             "tests/signs/SIGNS.tsv", "check.sh", ".github/workflows/daily.yml", "tests/judge/parts.py"}
    taught_files = rust | python | fonts | fixed
    daily = (ROOT / ".github/workflows/daily.yml").read_text(encoding="utf-8")
    script = (ROOT / "check.sh").read_text(encoding="utf-8")
    short = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
    two = re.search(r"^ +steps: \[(.*)\]$", short, re.M)
    two = [names.split() for names in two[1].split(",")] if two else []
    at_once = re.findall(r"^step ([\w-]+) .*&$", script[script.index("VALUES_WRITE=1"):], re.M) + re.findall(r"^  step (lint) lint &$", script, re.M)
    jobs = re.search(r"^ +parts: \[(.*)\]$", daily, re.M)
    started = re.search(r"^ +paths: \[(.*)\]$", daily, re.M)
    started = re.findall(r'"([^"]+)"', started[1]) if started else []
    src_files = [str(p.relative_to(ROOT)) for p in (ROOT / "src").rglob("*") if p.is_file()]
    dmg_ok, dmg_out = remedy_for("damaged")
    doors_ok, doors_out = remedy_for("doors")
    checks = {
        "the sum is as the list says": sums()[0] == 0,
        "one more wrong in one part is red, and named": sums(one_more)[0] == 1 and "new: letters: made up: wanted 1, got 7" in sums(one_more)[1],
        "one less wrong in one part is red": sums(one_less)[0] == 1 and "not wrong any more" in sums(one_less)[1],
        "a part of the large set is not there": sums(lambda told: told.pop(last))[0] == 1,
        "a part of the large set is there twice": sums(lambda told: told.update({last: told[parts.LARGE[0]]}))[0] == 1,
        "a part of the large set lost a case": sums(lambda told: told[last].update(cases=999))[0] == 1,
        "the counts are added up": "WRONG without a mark: " in sums()[1] and re.search(r"^letters +font +40 +20 +4 ", sums()[1], re.M) is not None,
        "sum --write makes a new list and keeps its head": sum_writes(one_more) and sum_writes(one_less),
        "sum --write does not touch the list when a part is missing or short": sum_writes(lambda told: told.pop(last), True) and sum_writes(lambda told: told[last].update(cases=999), True),
        "each case is in one part, and the parts are alike": all(6000 < [doors.part_of(i) for i in range(27000)].count(p) < 7500 for p in range(1, 5)),
        "large_status knows all, some and none in any order": (
            parts.large_status(parts.NAMES) == "all"
            and parts.large_status(parts.LARGE) == "all"
            and parts.large_status(list(reversed(parts.LARGE))) == "all"
            and parts.large_status(["damaged", *reversed(parts.LARGE)]) == "all"
            and parts.large_status(parts.LARGE[:2]) == "some"
            and parts.large_status([last]) == "some"
            and parts.large_status(["damaged", "chance", "sizes", "taught"]) == "none"
            and parts.large_status([]) == "none"
        ),
        "check.sh sums whenever all large parts run, passes --write and refuses partial --write": (
            'step signs-large judge parts sum "$logs" $write' in script
            and '[ "$large_mode" != all ] || step signs-large' in script
            and '[ "$large_mode" != some ] || echo' in script
            and 'known-large.txt was not compared' in script
            and 'judge turned chance --seed 1 $write' in script
            and 'judge sizes --seed 1 $write' in script
            and 'judge run sheets --damaged 1 --known tests/judge/known.txt $write' in script
            and check_sh_rejects("known-large.txt", "--daily", "--write", *parts.LARGE[:2])
            and check_sh_rejects("known-large.txt", "--write", "--daily", last)
            and check_sh_rejects("the parts are:", "--daily", "no-such-part")
            and check_sh_rejects("./check.sh", "--write", "damaged")
            and check_sh_rejects("./check.sh", "")
        ),
        "all is well": ended() == 0,
        "taught is left out on purpose": ended(without=["taught"], left_out=True) == 0,
        "by the clock and by hand nothing is left out": ended("schedule", ["taught"], True) == 1 == ended("workflow_dispatch", ["taught"], True),
        "a part is missing": all(ended(without=[name]) == 1 for name in parts.NAMES),
        "no other part is left out": all(ended(without=[name], left_out=True) == 1 for name in parts.NAMES if name != "taught"),
        "a job is red, cancelled, skipped or missing": all(ended(result=how) == 1 for how in ("failure", "cancelled", "skipped", None)),
        "a job is red and left nothing": ended(without=["chance", "damaged"], result="failure") == 3,
        "a change of the reader alone does not teach": parts.made_of(["src/rows.rs", "src/lib.rs", "tests/judge/known-large.txt"]) == [],
        "a change of what it is made of teaches": all(parts.made_of(["README.md", name]) == [name] for name in
                                                      ("src/letters.bin", "src/net.rs", "examples/teach/learn.rs", "examples/pack/mod.rs",
                                                       "tests/judge/shapes.py", "tests/signs/signs.py", "Cargo.lock", "tests/fonts/Arimo.ttf", "check.sh")),
        "all that the teaching reads is in the list": (
            "examples/pack/mod.rs" in rust and len(rust) >= 13
            and "tests/judge/shapes.py" in python and "tests/signs/signs.py" in python and "tests/sheets/font.py" in python and len(python) >= 14
            and all((ROOT / f).is_file() for f in taught_files)
            and set(parts.made_of(taught_files)) == taught_files
        ),
        "non-ASCII file names are matched, and daily.yml turns off git quoting": (
            "git -c core.quotePath=false diff --name-only" in daily and non_ascii_diff()
        ),
        "the jobs of the short check have each step once": sorted(name for names in two for name in names) == sorted(parts.STEPS),
        "check.sh starts each step that parts.py knows, and no other": sorted(at_once) == sorted(parts.STEPS),
        "the short check is well": ran(two) == 0,
        "a step did not run": all(ran(two, without=[name]) == 1 for name in parts.STEPS),
        "a step is red": all(ran(two, red=[name]) == 1 for name in parts.STEPS),
        "a job of the short check is red, cancelled, skipped or missing": all(ran(two, result=how) == 1 for how in ("failure", "cancelled", "skipped", None)),
        "a whole job of the short check is missing": all(ran(two[:i] + two[i + 1:]) > 1 for i in range(len(two))),
        "the rule of a text aslant was not asked": ran(two, aslant=False) == sum(map(bool, parts.STEPS.values())),
        "the counts of a step were not looked at for the front page": ran(two, board=False) == len(parts.counted("check")) > 5,
        "the board knows the steps and parts that count something": (
            parts.counted("check") == [name for name in parts.STEPS if name not in ("lint", "page")] and parts.counted("check", ["lint", "cad"]) == ["cad"]
            and set(parts.counted("daily")) == {"signs-large", *parts.NAMES} - {"taught", *parts.LARGE}
            and parts.counted("daily", ["taught", *parts.LARGE[:2]]) == [] and parts.counted("daily", ["chance", *parts.LARGE]) == ["chance", "signs-large"]
        ),
        "check.sh looks at the counts of what ran, of the short check and of the long one": (
            "\nstep board board check $chosen\nall_well\n" in script and "\n  step board board daily $daily\n  all_well\n" in script
        ),
        "only a run of main comes on the front page, red or green, with the logs of all its jobs": all(
            f"  board:\n    needs: {last}\n" in text and f"red: ${{{{ needs.{last}.result != 'success' }}}}" in text and f"      logs: {logs}-*\n" in text
            and f'name: "{logs}-${{{{ strategy.job-index }}}}"' in text
            and "github.ref == 'refs/heads/main'" in text[text.index("  board:\n"):] and which in text[text.index("  board:\n"):]
            for text, last, logs, which in ((short, "test", "steps", "github.event_name == 'push'"), (daily, "daily", "parts", "github.event_name != 'pull_request'"))
        ),
        "what the long check or an older run left behind is not read": all(packs_read(names, old=LEFT) is True for names in (tuple(parts.STEPS), *([n] for n in parts.STEPS))),
        "a new pack of no step is red, wherever it lies": all(f"{pack} is new and of no step" in str(packs_read(new=[pack])) for pack in LEFT if not pack.startswith(OWN)),
        "a new pack of a step that did not run is red": "gaps/made.pack is new" in str(packs_read(["cad"], new=["gaps/made.pack"])),
        "a pack that a step should have made is red, also when an old one lies there": all(
            f"{name} has made no pack {kind}" in str(packs_read(without=[pack], old=old))
            for name, kinds in parts.STEPS.items() for kind in kinds for pack in [kind.replace("*", "made")] for old in ([], [] if kind.startswith("..") else [pack])
        ),
        "run.py reads the packs of its set, and no other": all(set_read(what, more) is True for what in ("doors", "sheets") for more in ([], ["old"])),
        "a pack of the set that is not there is red": "scan.pack" in str(set_read("sheets", without=["scan"])) and "words.pack" in str(set_read("doors", without=["words"])),
        "the answers to an older pack do not count": answers_of(["own"]) == ["own/1"] and len(answers_of(None)) == 2,
        "check.sh says when it began, before it makes a pack": (
            0 < script.index(': >"$logs/began"') < script.index("step packs-of-signs packs_of_signs") and 'judge aslant --since "$logs/began"' in script
        ),
        "the check that the protection of main asks for is called test, and waits for all steps": (
            re.search(r"^  test:\n    needs: parts\n    if: always\(\)\n", short, re.M) is not None and "parts.py ran target/parts" in short
        ),
        "--only takes steps and nothing else": (
            parts.only(["lint"]) == ["build", "lint"] and parts.only(["signs"]) == ["build", "packs-of-signs", "signs", "aslant", "board"]
            and check_sh_rejects("the steps are:", "--only") and check_sh_rejects("the steps are:", "--only", "no-such-step")
            and check_sh_rejects("nothing but the names", "--only", "--write", "cad") and check_sh_rejects("nothing but the names", "--only", "--daily", "cad")
        ),
        "the jobs have each part once": jobs is not None and sorted(re.findall(r"[\w-]+", jobs[1])) == sorted(parts.NAMES),
        "the workflow starts for all that is in the list": all(covered(of, started) for of in parts.TAUGHT_OF),
        "the workflow starts for every file of src": len(src_files) > 10 and all(covered(f, started) for f in src_files) and covered("src/any.rs", started),
        "answers.py names the daily command for damaged sheets": (
            not dmg_ok and "./check.sh --daily --write damaged" in dmg_out
            and not doors_ok and "./check.sh --write\n" in doors_out
        ),
    }
    off = [name for name, good in checks.items() if not good]
    print("\n".join(f"not so: {name}" for name in off) or f"{len(checks)} checks of the parts are right")
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
