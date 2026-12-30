"""The judge of slice 2 on the made-up sheets (#309): the texts that a reader hands on, held against the labels of the sheets.

    python3 -I slices/02-letters/tests/score.py <truth.json> <answers.jsonl> [more.jsonl ...] [--damaged] [--known known.txt] [--worst 20] [--json out.json]

`truth.json` is written by sheets.py (or damage.py), the answers by the example `ask` of the slice, one line of JSON for each
sheet, or by `sheets.py before`. It shares no code with a reader. How signs that programs write in two ways are made one
follows tests/signs/answers.py of this repository. Original code, no packages.

For each text of the labels (a cell of a region: sheets.py says what that is) the answer texts in its region are put in the order
in which they are read and cut at their blanks. Then:

- RIGHT: the same letters, and each text that they come from is sure: its margin is not narrow, it has no doubt, and no sign
  in it stands for one that could not be read (U+FFFD).
- RIGHT AND MARKED: the same letters, something is not sure.
- NAMED: the same letters, and the PDF named them: they went through, the slice did not read them. Counted apart.
- ASKED: not the same letters, not sure, and either a sign that could not be read (U+FFFD) stands in them, or the right letters
  can be reached: each letter that differs is among the `alts` of its place, or one of the `others` of the text is right. Also
  each text of a sheet that was refused.
- WRONG AND MARKED: not the same, not sure, and the right letters are not among the candidates. Also a text for which nothing
  came out while something in its region is marked that belongs to no text.
- WRONG WITHOUT A MARK: not the same and sure; or nothing came out for it and nothing in its region says so (`lost`).
- INVENTED: a sure text that the PDF did not name, that holds a digit or one of Ø R ± °, and that stands in no region or is no
  text of its region. It is WRONG WITHOUT A MARK too, and counted in a line of its own.

`--damaged`: only the regions that damage.py damaged are counted. Below the table of the texts stands a table of the signs of
a size (digits, points, fraction bars, Ø, ±, °), one by one: bysign.py.

`--known`: the list of what is wrong without a mark today. Then the judge ends with 1 when one is wrong that the list does not have,
and when one of the list is not wrong any more. Without it, it ends with 1 when one is wrong.
"""

import argparse
import collections
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bysign  # noqa: E402

GRADES = ("right", "right, marked", "asked", "wrong, marked", "WRONG", "named")
UNKNOWN = "\ufffd"
OF_A_SIZE = set("0123456789\u00d8R\u00b1\u00b0")


def joined_up(words):
    """These words without the blanks between them. Only between two digits a blank stays: `1 1/2` is not `11/2`."""
    out = ""
    for word in words:
        out += (" " if out[-1:].isdigit() and word[:1].isdigit() else "") + word
    return out


def normal(text):
    """One letter for each sign that programs write in different ways; no blanks but between two digits. Capitals stay capitals."""
    for olds, new in (("\u00d7", "X"), ("\u2212\u2013\u2014", "-"), ("\u2019\u2018\u2032", "'"), ("\u201d\u201c\u2033", '"'), ("\u2300\u2205", "\u00d8")):
        for old in olds:
            text = text.replace(old, new)
    return joined_up(text.split())


def is_sure(text):
    return text["margin"] != "narrow" and not text["doubts"] and UNKNOWN not in text["letters"]


def words_of(texts):
    """The words of these texts in their order: [{word, text (its number), at (the place of its first letter in `letters`)}]."""
    out = []
    for n, t in enumerate(texts):
        at = None
        for i, c in enumerate(t["letters"] + " "):
            if c.isspace():
                if at is not None:
                    out.append({"word": normal(t["letters"][at:i]), "text": n, "at": at})
                at = None
            elif at is None:
                at = i
    return [w for w in out if w["word"]]


def in_order(texts, turn):
    """As a person reads them: row after row, each along the way of the letters. Places are y down."""
    a = math.radians(turn)
    along, down = (math.cos(a), -math.sin(a)), (math.sin(a), math.cos(a))
    spot = lambda t, way: ((t["area"][0] + t["area"][2]) / 2 * way[0] + (t["area"][1] + t["area"][3]) / 2 * way[1])
    high = lambda t: abs((t["area"][2] - t["area"][0]) * down[0]) + abs((t["area"][3] - t["area"][1]) * down[1])
    rows = []
    for t in sorted(texts, key=lambda t: spot(t, down)):
        if rows and spot(t, down) - spot(rows[-1][-1], down) < 0.6 * max(high(t), 1.0):
            rows[-1].append(t)
        else:
            rows.append([t])
    return [t for row in rows for t in sorted(row, key=lambda t: spot(t, along))]


def distance(wanted, got):
    """How many letters have to change; a sign that could not be read stands for any letter at a quarter of the cost."""
    last = list(range(len(got) + 1))
    for i, a in enumerate(wanted, 1):
        now = [i]
        for j, b in enumerate(got, 1):
            now.append(min(last[j] + 1, now[-1] + 1, last[j - 1] + (0 if a == b else 0.25 if b == UNKNOWN else 1)))
        last = now
    return last[-1]


def reachable(wanted, run, texts):
    """Can the right letters be reached from what was handed on?"""
    if any(UNKNOWN in w["word"] for w in run):
        return True
    one = texts[run[0]["text"]]
    if all(w["text"] == run[0]["text"] for w in run) and any(normal(o) == wanted for o in one.get("others", ())):
        return True
    places = []
    for w in run:
        text, at = texts[w["text"]], w["at"]
        shown = [(i, c) for i, c in enumerate(text["letters"][at:].split()[0], at)]
        alts = collections.defaultdict(set)
        for i, c in text.get("alts", ()):
            alts[i].add(normal(c))
        places += [{" "}] if places and any(c.isdigit() for c in places[-1]) and w["word"][0].isdigit() else []
        places += [{normal(c)} | alts[i] for i, c in shown if normal(c)]
    return len(places) == len(wanted) and all(c in some for c, some in zip(wanted, places))


def judge_region(region, texts):
    """[(cell, grade, what was read)] for the cells of a region, and the words of the answer that are no text of it."""
    texts = in_order(texts, region["turn"])
    words = words_of(texts)
    cells = [normal(c) for c in region["cells"]]
    used, found, shared = [False] * len(words), [None] * len(cells), set()

    def beside(a, b):
        """Two words can be one text: of one text of the answer, or not farther apart than three times as thick as they are."""
        if a["text"] == b["text"]:
            return True
        (l1, t1, r1, b1), (l2, t2, r2, b2) = texts[a["text"]]["area"], texts[b["text"]]["area"]
        gap = max(l2 - r1, l1 - r2, t2 - b1, t1 - b2, 0)
        return gap <= 3 * max(min(r1 - l1, b1 - t1), min(r2 - l2, b2 - t2))

    def runs(most):
        for i in range(len(words)):
            for j in range(i + 1, min(len(words), i + most) + 1):
                if j - i > 1 and not beside(words[j - 2], words[j - 1]):
                    break
                if not any(used[i:j]):
                    yield i, j, joined_up(w["word"] for w in words[i:j])

    def take(n, i, j):
        used[i:j] = [True] * (j - i)
        found[n] = words[i:j]

    for n, cell in enumerate(cells):  # the same letters, in one word or in some
        hit = next(((i, j) for i, j, joined in runs(8) if joined == cell), None)
        if hit:
            take(n, *hit)
    for i, w in enumerate(words):  # one word that holds some cells, where a reader left the blank out
        for n in range(len(cells)):
            for m in range(n + 2, min(len(cells), n + 6) + 1):
                if not used[i] and all(f is None for f in found[n:m]) and joined_up(cells[n:m]) == w["word"]:
                    used[i] = True
                    for k in range(n, m):
                        found[k] = [w]
                        shared.add(k)
    while True:  # the nearest other reading: the nearest pair of all first, so that no cell takes what fits another one better
        open_cells = [n for n in range(len(cells)) if found[n] is None]
        pairs = ((distance(cells[n], joined) / max(len(cells[n]), len(joined)), j - i, n, i, j) for n in open_cells for i, j, joined in runs(4))
        near = min(pairs, default=None)  # of two that are as near, the one of fewer words: it leaves the others to their own cells
        if near is None or near[0] > 0.6:
            break
        take(near[2], near[3], near[4])
    rest = [w for w, u in zip(words, used) if not u]
    out = []
    for n, cell in enumerate(cells):
        run = found[n]
        if run is None:
            marked = [w for w in rest if not is_sure(texts[w["text"]])]
            grade = "WRONG" if not marked else "asked" if any(UNKNOWN in w["word"] for w in marked) else "wrong, marked"
            out.append((region["cells"][n], grade, "nothing" + (", and beside it: " + " ".join(w["word"] for w in marked) if marked else "")))
            continue
        got, own = joined_up(w["word"] for w in run), [texts[w["text"]] for w in run]
        sure = all(map(is_sure, own))
        if got == cell or n in shared:
            grade = "named" if all(t.get("named") for t in own) else "right" if sure else "right, marked"
        else:
            grade = "WRONG" if sure else "asked" if reachable(cell, run, texts) else "wrong, marked"
            # A marked reading that stands beside a sure one and was left out of it marks the place: a person looks there.
            marks = [w for w in rest if not is_sure(texts[w["text"]]) and any(beside(w, r) for r in run)]
            if sure and marks:
                grade = "asked" if any(UNKNOWN in w["word"] for w in marks) else "wrong, marked"
        out.append((region["cells"][n], grade, cell if n in shared else got))
    extra = [w["word"] for w in rest if is_sure(texts[w["text"]]) and not texts[w["text"]].get("named") and OF_A_SIZE & set(w["word"])]
    return out, extra


def region_of(text, regions, pad=2.0):
    """The region in which a text of the answer lies: the smallest one that holds its middle, else the one that holds most of it."""
    left, top, right, bottom = text["area"]
    middle = (left + right) / 2, (top + bottom) / 2
    holds = [i for i, r in enumerate(regions) if r["box"][0] - pad <= middle[0] <= r["box"][2] + pad and r["box"][1] - pad <= middle[1] <= r["box"][3] + pad]
    if holds:
        return min(holds, key=lambda i: (regions[i]["box"][2] - regions[i]["box"][0]) * (regions[i]["box"][3] - regions[i]["box"][1]))
    own = max((right - left) * (bottom - top), 1e-9)
    best = None
    for i, r in enumerate(regions):
        share = max(0, min(right, r["box"][2] + pad) - max(left, r["box"][0] - pad)) * max(0, min(bottom, r["box"][3] + pad) - max(top, r["box"][1] - pad)) / own
        if share > 0.5 and (best is None or share > best[0]):
            best = share, i
    return best and best[1]


def judge_sheet(truth, answer, only_damaged=False):
    """([(cell, grade, got)], [invented texts]) of one sheet."""
    regions = truth["regions"]
    if answer.get("refused"):
        some = [r for r in regions if r.get("damaged") or not only_damaged]
        return [(cell, "asked", f"refused: {answer['refused']}") for r in some for cell in r["cells"]], []
    inside, invented = collections.defaultdict(list), []
    for t in answer["texts"]:
        i = region_of(t, regions)
        if i is not None:
            inside[i].append(t)
        elif is_sure(t) and not t.get("named") and OF_A_SIZE & set(normal(t["letters"])):
            invented.append(t["letters"])
    rows = []
    for i, region in enumerate(regions):
        got, extra = judge_region(region, inside[i])
        if region.get("damaged") or not only_damaged:
            rows += got
            invented += extra
    return rows, invented


def against(file, damaged, silent):
    """What the list of known faults and the answers do not agree on. A line of it: `whole` or `damaged`, the sheet, a colon, the text."""
    kind = "damaged " if damaged else "whole "
    lines = [line.strip() for line in pathlib.Path(file).read_text(encoding="utf-8").splitlines()]
    known = collections.Counter(line.removeprefix(kind) for line in lines if line.startswith(kind))
    now = collections.Counter(silent)
    return [f"new: {one}" for one in (now - known).elements()] + [f"not wrong any more, take it out of the list: {one}" for one in (known - now).elements()]


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("truth")
    ask.add_argument("answers", nargs="+")
    ask.add_argument("--damaged", action="store_true")
    ask.add_argument("--before", action="store_true", help="the answers are those of main: only the title of the table changes")
    ask.add_argument("--worst", type=int, default=20)
    ask.add_argument("--json")
    ask.add_argument("--known")
    given = ask.parse_args()
    truth = json.loads(pathlib.Path(given.truth).read_text(encoding="utf-8"))
    answers = {}
    for file in given.answers:
        for line in pathlib.Path(file).read_text(encoding="utf-8").splitlines():
            if line.strip():
                answers[json.loads(line)["name"]] = json.loads(line)
    counts, invented, shown, missing = collections.defaultdict(collections.Counter), collections.Counter(), [], collections.Counter()
    signs = {"plain": bysign.new(), "by hand": bysign.new()}
    for name, t in truth.items():
        key = t["style"], "by hand" if t["hand"] else "plain"
        if name not in answers:
            missing[key] += 1
            continue
        rows, made_up = judge_sheet(t, answers[name], given.damaged)
        invented[key] += len(made_up)
        shown += [(-1, name, "INVENTED", "", word) for word in made_up]
        for cell, grade, got in rows:
            counts[key][grade] += 1
            bysign.count(signs[key[1]], normal(cell), grade, "" if got.startswith(("nothing", "refused:")) else got)
            if grade not in ("right", "named"):
                shown.append((GRADES.index(grade) if grade != "WRONG" else -1, name, grade, cell, got))
    print(("What main hands on today" if given.before else "What the slice hands on") + (", damaged texts only" if given.damaged else ""))
    head = ("style", "letters", *GRADES, "INVENTED", "texts")
    table = [head]
    total = collections.Counter()
    for key in sorted(set(counts) | set(missing)):
        if key not in counts:
            table.append((*key, *["not measured"] + [""] * 6, f"{missing[key]} sheets"))
            continue
        c = counts[key]
        table.append((*key, *(c[g] for g in GRADES), invented[key], sum(c.values())))
        total.update(c)
        total["INVENTED"] += invented[key]
    table.append(("all", "", *(total[g] for g in GRADES), total["INVENTED"], sum(total[g] for g in GRADES)))
    wide = [max(len(str(row[i])) for row in table) for i in range(len(head))]
    for row in table:
        print("  ".join(str(cell).ljust(w) for cell, w in zip(row, wide)).rstrip())
    for letters, some in signs.items():
        print(f"The signs of a size, one by one, {letters} (texts that the PDF named are left out)")
        print("\n".join("  " + line for line in bysign.table(some)))
    silent = total["WRONG"] + total["INVENTED"]
    print(f"WRONG WITHOUT A MARK: {silent} ({total['WRONG']} texts and {total['INVENTED']} invented)")
    for _, name, grade, cell, got in sorted(shown, key=lambda s: s[:2])[:given.worst]:
        print(f"  {grade}: {name}: wanted {cell!r}, got {got!r}")
    if given.json:
        said = {"by_style": {" ".join(k): {**{g: c[g] for g in GRADES}, "INVENTED": invented[k]} for k, c in counts.items()},
                "all": {**{g: total[g] for g in GRADES}, "INVENTED": total["INVENTED"]}, "silent_wrong": silent,
                "not_measured": {" ".join(k): n for k, n in missing.items()}}
        pathlib.Path(given.json).write_text(json.dumps(said, indent=1) + "\n", encoding="utf-8")
    if given.known:
        off = against(given.known, given.damaged, [f"{name}: {cell or got}" for rank, name, _, cell, got in shown if rank == -1])
        print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
        sys.exit(1 if off else 0)
    sys.exit(1 if silent else 0)


if __name__ == "__main__":
    main()
