"""The single signs of tests/signs through the doors of the reader (#309), judged by the judge of tests/signs.

    python3 -I tests/judge/doors.py pack [--large [--part 1]] [--signs DIR] --out target/letters/doors
    python3 -I tests/judge/doors.py score target/letters/doors letters=<answers.jsonl> words=... [--signs DIR] [--tell FILE]

`pack` writes one pack for each door (docs/letters.md has the form) and `cases.json`, which has each case of
tests/signs/cases.py under its number. A case has the same number at each door. The doors of tests/signs: `letters`, `words` and
`symbol` are pictures, `strokes` are strokes, `beside` and `filled` are a PDF with a number as text and the sign beside it, read
through truepage.py. Two doors are our own, because the crate reads strokes and filled shapes of letters itself:
`letters-strokes` (the hand with the troubles that strokes can have, and the three faces of single strokes) and `letters-filled`
(the fonts, clean). A capital is 20 points high there.

`score` judges what the example `ask` printed with tests/signs/answers.py, which shares no code with the reader. For `beside`
and `filled` the judge here follows `answers.of_shape` line by line, with the letters that the reader found beside the number.
`--part`: one of the PARTS of the large set, by `part_of`; `--tell` writes its counts for parts.py, which adds the parts up and
compares them with the list.
The fonts are downloaded once by tests/signs/fonts.py, into
target/sign-fonts of this repository. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import sys
import zlib

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import truepage  # noqa: E402

CAP, ROOM = 20.0, 14.0  # points of a capital at our own doors, and the paper around the ink
OWN = ("letters-strokes", "letters-filled")
DOORS = ("letters", "words", "symbol", "strokes", "beside", "filled", *OWN)
GRADES = ("right", "unsure", "none", "wrong")
PARTS = 4  # of the large set


class Signs:
    """The modules of tests/signs, from the folder that is named."""

    def __init__(self, folder):
        folder = pathlib.Path(folder).resolve()
        if not (folder / "cases.py").exists():
            sys.exit(f"{folder}: tests/signs is not there; name it with --signs")
        sys.path.insert(0, str(folder))
        import answers, cases, faces, fonts, hand, signs  # noqa: E401
        fonts.fetched.__defaults__ = (ROOT / "target/sign-fonts",)  # never into the folder of the tests
        self.folder, self.answers, self.cases, self.faces, self.hand, self.signs = folder, answers, cases, faces, hand, signs


def inside(p, ring):
    """Is the place in the outline? A ray to the right, even and odd."""
    x, y = p
    return sum(1 for a, b in zip(ring, (*ring[1:], ring[0])) if (a[1] <= y) != (b[1] <= y) and a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) > x) % 2 == 1


def groups(contours):
    """Each outline that lies in no other, with those that lie in it: the shapes of a letter whose pieces are not known."""
    outer = [i for i, c in enumerate(contours) if not any(j != i and inside(c[0], o) for j, o in enumerate(contours))]
    out = {i: [contours[i]] for i in outer}
    for i, c in enumerate(contours):
        if i not in out:
            home = next((j for j in outer if inside(c[0], contours[j])), None)
            out.setdefault(home if home is not None else i, []).append(c)
    return list(out.values())


def by_letter(s, face, c):
    """[shapes]: the filled outlines of a case in a font, each letter of the font as one shape; the places are those of cases.in_font
    and faces.shape."""
    def letters(text, at=0.0):
        f, out = s.faces.font(face), []
        for ch in text:
            if ch != " ":
                out.append([[((x + at) / f.cap, y / f.cap) for x, y in k] for k in f.outline(ch)])
            at += f.wide(ch)
        return out

    def sign(name):
        text = s.faces.text_in(face, name)
        return letters(text) if text else groups(s.faces.shape(face, name)[0])

    if "text" not in c:
        return sign(c["sign"])
    out, at = [], 0.0
    for ch in c["text"]:
        if ch in "()/":
            own = s.faces.font(face).has(ch)
            shapes = letters(ch) if own else groups(s.faces.widened(s.cases.line_of(ch, 0), s.faces.pen(face)))
        else:
            shapes = sign(s.cases.NAMES.get(ch, ch))
        xs = [x for shape in shapes for k in shape for x, _ in k]
        out += [[[(x - min(xs) + at, y) for x, y in k] for k in shape] for shape in shapes]
        at += max(xs) - min(xs) + 0.24
    return out


def cad_line(s, face, text):
    """A text in a face of single strokes, side by side as cases.line_of does it."""
    lean, wide, _ = s.faces.CAD[face]
    out, at = [], 0.0
    for ch in text:
        shapes = s.cases.line_of(ch, 0) if ch in "()/" else s.signs.strokes(s.cases.NAMES.get(ch, ch), 0)
        shapes = [(nib, [(x * wide + y * lean, y) for x, y in points]) for nib, points in shapes]
        xs = [x for _, points in shapes for x, _ in points]
        out += [(nib, [(x - min(xs) + at, y) for x, y in points]) for nib, points in shapes]
        at += max(xs) - min(xs) + 0.24
    return out


def own_strokes(s, c):
    """[(nib, points)] of a case for the door `letters-strokes`, or none when the case is no strokes."""
    text = c.get("text")
    if c["by"] == "hand" and c["trouble"] in s.cases.OF_STROKES:
        if text:
            return s.hand.by_hand(s.cases.line_of(text, c["way"]), s.cases.title(c), c["trouble"])
        return s.hand.written(c["sign"], c["way"], c["trouble"], 1)
    if c["by"] in s.faces.CAD and c["trouble"] == "clean":
        return cad_line(s, c["by"], text) if text else s.faces.strokes_in(c["by"], c["sign"])
    return None


def drawn(number, strokes=(), shapes=(), turned=False, half=0.05):
    """The lines of a case whose ink is strokes [(nib, points)] and filled shapes [[outlines]]: a capital is 1 high and y goes up."""
    places = [p for _, points in strokes for p in points] + [p for shape in shapes for k in shape for p in k]
    if not places:
        return [f"case {number}", "size 1 1", f"cap {CAP:g}", "end"]
    xs, ys = zip(*places)
    left, top = min(xs), max(ys)
    w, h = (max(xs) - left) * CAP + 2 * ROOM, (top - min(ys)) * CAP + 2 * ROOM
    level = lambda p: ((p[0] - left) * CAP + ROOM, (top - p[1]) * CAP + ROOM)
    # on its left side, as paint.quarter lays a picture: what was at x, y is at y, w - x, and the row is read from below
    at = (lambda p: (level(p)[1], w - level(p)[0])) if turned else level
    say = lambda points: " ".join(f"{x:.3f},{y:.3f}" for x, y in map(at, points))
    out = [f"case {number}", f"size {h:.3f} {w:.3f}" if turned else f"size {w:.3f} {h:.3f}", f"cap {CAP:g}"]
    out += [f"s {2 * half * nib * CAP:.3f} {say(points)}" if nib else f"f {say(points)}" for nib, points in strokes if len(points) > 1 or not nib]
    out += ["f " + " ; ".join(say(k) for k in shape) for shape in shapes]
    return out + ["end"]


def pictured(number, p, pixels):
    """A picture of tests/signs as a page: one pixel is one point."""
    out = [f"case {number}", f"size {p['w']} {p['h']}", f"cap {p['cap']:g}", f"p {p['w']} {p['h']} {len(pixels)} 1 0 0 1 0.5 0.5", "end"]
    pixels += p["grey"]
    return out


def part_of(number):
    """The part of the large set that a case is in, from 1: by its number alone, and mixed, because those that take long stand in a beat."""
    return zlib.crc32(str(number).encode()) % PARTS + 1


def pack(s, out, large, part=None):
    out.mkdir(parents=True, exist_ok=True)
    every = list(s.cases.large() if large else s.cases.small())
    chosen = {i: c for i, c in enumerate(every) if part in (None, part_of(i))}
    lines, pixels = {d: [] for d in DOORS}, {d: bytearray() for d in DOORS}
    for number, c in chosen.items():
        door = c["door"]
        if door in ("letters", "words", "symbol"):
            lines[door] += pictured(number, s.cases.picture(c), pixels[door])
        elif door == "strokes":
            lines[door] += drawn(number, s.cases.strokes(c))
        else:
            lines[door] += truepage.read(s.cases.page(c)).lines(str(number), pixels[door])
        if door in ("letters", "words"):
            strokes = own_strokes(s, c)
            if strokes is not None:
                half = s.faces.CAD[c["by"]][2] if c["by"] in s.faces.CAD else 0.05
                lines[OWN[0]] += drawn(number, strokes, turned=c["turned"], half=half)
            elif c["by"] in s.faces.FONTS and c["trouble"] == "clean":
                lines[OWN[1]] += drawn(number, shapes=by_letter(s, c["by"], c), turned=c["turned"])
    for door in DOORS:
        (out / f"{door}.pack").write_text("\n".join(lines[door]) + "\n", encoding="utf-8")
        (out / f"{door}.pack.bin").write_bytes(pixels[door])
        print(f"{door}: {sum(1 for row in lines[door] if row.startswith('case '))} cases")
    kept = {"large": large, "all": len(every), "part": part, "cases": {str(i): c for i, c in chosen.items()}}
    (out / "cases.json").write_text(json.dumps(kept, ensure_ascii=False, sort_keys=True), encoding="utf-8")


# The judge

def sure(t):
    return t["margin"] != "narrow" and not t["doubts"]


def in_order(texts):
    """As a person reads them: from the left, and a row on its side from below."""
    return sorted(texts, key=lambda t: (-t["area"][3], t["area"][0]) if round(t.get("turn", 0)) % 180 == 90 else (t["area"][0], t["area"][1]))


def beside(s, case, said):
    """A number that is text with the sign beside it: answers.of_shape, with the letters that the reader found there."""
    a = s.answers
    if said.get("refused"):
        return a.NONE, "refused"
    own = in_order([t for t in said["texts"] if not t.get("named")])
    got = a.normal("".join(t["letters"] for t in own))
    is_marked = "\ufffd" in got or any(not sure(t) for t in own)
    wanted = s.signs.says(case["sign"], case["way"])
    if wanted is not None and got == a.normal(wanted):
        return (a.UNSURE if is_marked else a.RIGHT), got
    if is_marked:
        return a.UNSURE, got or "an unknown sign"
    if wanted is None and (not got or not a.OF_A_SIZE & set(got)):
        return a.RIGHT, got or "nothing"
    return a.WRONG, got or "nothing"


def judged(s, door, case, said):
    own = [t for t in said["texts"] if not t.get("named")]
    if door in ("beside", "filled"):
        return beside(s, case, said)
    if door in ("symbol", "strokes"):
        clear = [t for t in own if sure(t) and "\ufffd" not in t["letters"]]
        symbol = "".join(t["letters"] for t in in_order(clear)) if clear and len(clear) == len(own) else "?"
        if case["sign"] in s.signs.CHARACTERISTICS:
            return s.answers.of_symbol(case, {"symbol": symbol})
        # No characteristic: the door of pdf2sc wants a question there; the reader is asked which sign it is, and may say it.
        wanted = wanted_of(s, case)
        if symbol == "?":
            return (s.answers.RIGHT if wanted == "no size" else s.answers.UNSURE), "?"
        return (s.answers.RIGHT if s.answers.normal(symbol) == s.answers.normal(wanted) else s.answers.WRONG), symbol
    rows = [{"text": t["letters"], "up": round(t.get("turn", 0)) % 180 == 90, "at": t["area"][:2], "notes": [], "stroke": False,
             "doubts": t["doubts"] + (["narrow"] if t["margin"] == "narrow" else [])} for t in own]
    return s.answers.of_picture(case, {"rows": rows})


def table(counts):
    """`counts`: {(door, who): [right, unsure, none, wrong]}"""
    rows = [("door", "by", *GRADES[:3], "WRONG", "all")]
    rows += [(door, who, *n, sum(n)) for (door, who), n in sorted(counts.items(), key=lambda kv: (DOORS.index(kv[0][0]) if kv[0][0] in DOORS else -1, kv[0][1]))]
    total = [sum(n[i] for n in counts.values()) for i in range(4)]
    rows.append(("all", "", *total, sum(total)))
    wide = [max(len(str(r[i])) for r in rows) for i in range(len(rows[0]))]
    return "\n".join("  ".join(str(v).ljust(w) if i < 2 else str(v).rjust(w) for i, (v, w) in enumerate(zip(r, wide))) for r in rows)


def wanted_of(s, case):
    if "text" in case:
        return case["text"]
    return s.answers.LETTERS.get(case["sign"]) or s.signs.says(case["sign"], case["way"]) or "no size"


# The faces of tests/signs whose font the teaching has among its shapes (tests/charts/fonts): Routed Gothic, Arimo, Courier Prime,
# Architects Daughter. The other fonts (Share Tech Mono, Poiret One, PT Sans Narrow, PT Serif, Allerta Stencil, Patrick Hand and
# the three Noto fonts of signs) it never saw.
TAUGHT = ("stencil-round", "stencil-slanted", "stencil-narrow", "plain", "typewriter", "hand-1")


def seen(by):
    if by == "hand":
        return "hand"
    if by.startswith("cad"):
        return "own strokes"
    return "font, taught" if by in TAUGHT else "font, never seen"


def against(known, wrong, write):
    """What the list of known faults and the answers do not agree on; `write` makes the list new, under its head."""
    lines = known.read_text(encoding="utf-8").splitlines()
    if write:
        head = [line for line in lines if line.startswith("#")]
        known.write_text("\n".join([*head, *sorted(wrong)]) + "\n", encoding="utf-8")
        return []
    old, now = collections.Counter(line for line in lines if line and not line.startswith("#")), collections.Counter(wrong)
    return [f"new: {one}" for one in (now - old).elements()] + [f"not wrong any more, take it out of the list: {one}" for one in (old - now).elements()]


def score(s, folder, given, known=None, write=False, tell=None):
    made = json.loads((folder / "cases.json").read_text(encoding="utf-8"))
    kept = made["cases"]
    counts, faces, wrong = {}, {}, []
    for door, path in given:
        rows = []
        for line in pathlib.Path(path).read_text(encoding="utf-8").splitlines():
            said = json.loads(line)
            case = kept[said["name"]]
            grade, taken = judged(s, door, case, said)
            who = "hand" if case["by"] == "hand" else "font"
            counts.setdefault((door, who), [0] * 4)[GRADES.index(grade)] += 1
            faces.setdefault(("all doors", seen(case["by"])), [0] * 4)[GRADES.index(grade)] += 1
            rows.append([said["name"], s.cases.title(case), grade, taken])
            if grade == "wrong":
                wrong.append(f"{door}: {s.cases.title(case)}: wanted {wanted_of(s, case)}, got {taken}")
        (folder / f"{door}.judged.json").write_text(json.dumps(rows, ensure_ascii=False, indent=0), encoding="utf-8")
    if tell:
        told = {"all": made["all"], "part": made["part"], "cases": len(kept), "wrong": wrong,
                "counts": [[*key, n] for key, n in counts.items()], "faces": [[*key, n] for key, n in faces.items()]}
        tell.write_text(json.dumps(told, ensure_ascii=False), encoding="utf-8")
        print(f"part {made['part']}: {len(kept)} of {made['all']} cases, {len(wrong)} WRONG without a mark; the sum is compared with the list")
        return 0
    return report(counts, faces, wrong, known, write)


def report(counts, faces, wrong, known=None, write=False):
    """Prints the tables. 1 when what is wrong is not what the list says."""
    print(table(counts))
    print("\nBy where the letters are from: a typeface that the teaching had, one that it never saw, strokes of our own, a hand")
    print(table(faces))
    print(f"\nWRONG without a mark: {len(wrong)}" + (", the first 60:" if len(wrong) > 60 else ""))
    print("\n".join(f"  {one}" for one in wrong[:60]))
    if known is None:
        return 1 if wrong else 0
    off = against(known, wrong, write)
    print("As the list of known faults says" if not off else "Not as the list of known faults says:\n  " + "\n  ".join(off))
    return 1 if off else 0


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("what", choices=("pack", "score"))
    ask.add_argument("more", nargs="*")
    ask.add_argument("--signs", default=str(ROOT / "tests/signs"))
    ask.add_argument("--out", default=str(ROOT / "target/letters/doors"))
    ask.add_argument("--large", action="store_true")
    ask.add_argument("--part", type=int, choices=range(1, PARTS + 1), help="only this part of the cases")
    ask.add_argument("--tell", type=pathlib.Path, help="write the counts there, and compare them with no list")
    ask.add_argument("--known", type=pathlib.Path, help="the list of what is wrong without a mark today")
    ask.add_argument("--write", action="store_true", help="make the list of --known new")
    given = ask.parse_args()
    s = Signs(given.signs)
    if given.what == "pack":
        pack(s, pathlib.Path(given.out), given.large, given.part)
        return
    if not given.more:
        sys.exit("score <folder> [<door>=<answers.jsonl> ...]")
    folder = pathlib.Path(given.more[0])
    pairs = [m.split("=", 1) for m in given.more[1:]]
    if any(len(p) != 2 or p[0] not in DOORS for p in pairs):
        sys.exit(f"a door is one of {', '.join(DOORS)}, as <door>=<answers.jsonl>")
    if pairs:
        sys.exit(score(s, folder, pairs, given.known, given.write, given.tell))


if __name__ == "__main__":
    main()
