"""Reads the sheet that a CAD program wrote as a PDF (issue #47): its letters with their place, direction and outline, and its lines.

Only what such programs write: one page, objects that stand open in the file, streams that are plain or Flate, TrueType fonts inside the
file with a table of their letters (ToUnicode), fonts whose letters are filled outlines in the PDF itself (Type 3), or Helvetica without a
file. For Helvetica Arimo is painted, which is as wide (a viewer puts a font of its own there too). Anything else ends with a word about it, so that no sheet is read half in silence.

Provenance: original code after ISO 32000-1 (8.4, 8.5, 9.4, 9.7, 9.10), no packages. The letters come through tests/charts/typeface.py.
"""

import dataclasses
import math
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "charts")]
import typeface  # noqa: E402
from objects import File, Tokens, Unread, Word  # noqa: E402


@dataclasses.dataclass
class Letter:
    says: str       # what the PDF says that it is
    font: str
    size: float     # the height of an em on the page, in points
    way: float      # where its row runs to, in degrees against the clock
    at: tuple       # where it stands on its row
    end: tuple      # where the next one would stand
    rings: list     # its outline
    drawn: int      # how many dark lines were painted before it


@dataclasses.dataclass
class Line:
    points: list    # a run of a path
    pen: float      # None: a filled shape, whose further runs are in `more`
    dark: float
    more: list = dataclasses.field(default_factory=list)


class Shapes(typeface.Typeface):
    """A font inside a PDF: its shapes go by their number, and it may have no table of letters."""

    def letters(self):
        return {n: n for n in range(self.count)}


def table_of(data):
    """A table ToUnicode: {the code of a letter: what it says}."""
    words, out, stack = Tokens(data), {}, []
    number = lambda b: int.from_bytes(b, "big")
    says = lambda b: b.decode("utf-16-be", "replace")
    while (word := words.next()) is not None:
        if word == "endbfchar":
            out |= {number(a): says(b) for a, b in zip(stack[::2], stack[1::2])}
        elif word == "endbfrange":
            for first, last, to in zip(stack[::3], stack[1::3], stack[2::3]):
                codes = range(number(first), number(last) + 1)
                if isinstance(to, list):
                    out |= {c: says(t) for c, t in zip(codes, to)}
                else:
                    out |= {c: says((number(to) + i).to_bytes(len(to), "big")) for i, c in enumerate(codes)}
        elif isinstance(word, (bytes, list)):
            stack.append(word)
            continue
        stack = []
    return out


class Drawn:
    """A font whose letters are little pages of their own (Type 3, 9.6.5): only filled outlines, each letter in one colour."""

    def __init__(self, file, font, name):
        self.name, self.double, self.signs = name, False, {}
        says, code, to = table_of(file.stream(font["ToUnicode"])), 0, file.get(font["FontMatrix"])
        shapes, wides, first = file.get(font["CharProcs"]), file.get(font["Widths"]), int(font["FirstChar"])
        for one in file.get(font["Encoding"])["Differences"]:
            if isinstance(one, float):
                code = int(one)
                continue
            wide = wides[code - first] * to[0]
            self.signs[code] = says[code], wide, [[over(to, p) for p in ring] for ring in self.rings(Tokens(file.stream(shapes[one])))]
            code += 1

    def rings(self, words):
        out, a = [], []
        while (word := words.next()) is not None:
            if not isinstance(word, Word):
                a.append(word)
                continue
            if word == "m":
                out.append([tuple(a)])
            elif word == "l":
                out[-1].append(tuple(a))
            elif word == "c":
                out[-1] += curve(out[-1][-1], a[:2], a[2:4], a[4:])
            elif word not in ("h", "f", "d1"):
                raise Unread(f"the word {word} in a letter of the font {self.name}")
            a = []
        return out

    def letters(self, text):
        return [self.signs[c] for c in text]


class Font:
    def __init__(self, file, font):
        font = file.get(font)
        self.name = re.sub(r"^[A-Z]{6}\+", "", font["BaseFont"])
        self.double = font["Subtype"] == "Type0"
        if self.double:
            under = file.get(file.get(font["DescendantFonts"])[0])
            self.face = Shapes(file.stream(file.get(under["FontDescriptor"])["FontFile2"]))
            if font["Encoding"] != "Identity-H":
                raise Unread(f"the codes of the font {self.name}")
            to = under.get("CIDToGIDMap", "Identity")
            self.shapes = None if to == "Identity" else file.stream(to)
            # A program may say with a name that the codes are those of Unicode.
            self.says = None if font["ToUnicode"] == "Identity-H" else table_of(file.stream(font["ToUnicode"]))
            self.wides, self.other = {}, file.get(under.get("DW", 1000.0))
            rest = list(file.get(under.get("W", [])))
            while rest:
                first, some = int(rest.pop(0)), file.get(rest.pop(0))
                if isinstance(some, list):
                    self.wides |= {first + i: w for i, w in enumerate(some)}
                else:
                    self.wides |= dict.fromkeys(range(first, int(some) + 1), rest.pop(0))
        elif self.name == "Helvetica" and font.get("Encoding") == "WinAnsiEncoding":
            self.face = typeface.Typeface((HERE.parent / "fonts/Arimo-Regular.ttf").read_bytes())
        else:
            raise Unread(f"a font {font['Subtype']} {self.name}")

    def letters(self, text):
        """[(what it says, its width in parts of an em, its outline)]"""
        if self.double:
            codes = [int.from_bytes(text[i:i + 2], "big") for i in range(0, len(text), 2)]
            says = chr if self.says is None else lambda c: self.says.get(c, "\0")
            shape = lambda c: c if self.shapes is None else int.from_bytes(self.shapes[2 * c:2 * c + 2], "big")
            return [(says(c), self.wides.get(c, self.other) / 1000, self.face.outline(chr(shape(c)))) for c in codes]
        out = []
        for c in text.decode("cp1252"):
            if not self.face.has(c):
                raise Unread(f"{c!r} is not in Arimo")
            out.append((c, self.face.wide(self.face.chars[ord(c)]) / self.face.em, self.face.outline(c)))
        return out


def times(a, b):
    """First a, then b."""
    return (a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3],
            a[4] * b[0] + a[5] * b[2] + b[4], a[4] * b[1] + a[5] * b[3] + b[5])


def over(m, p):
    return m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]


def dark_of(colour):
    """0 white, 1 black."""
    n = [v for v in colour if isinstance(v, float)]
    if len(n) == 1:
        return 1 - n[0]
    if len(n) == 3:
        return 1 - (0.299 * n[0] + 0.587 * n[1] + 0.114 * n[2])
    if len(n) == 4:
        return 1 - (1 - n[3]) * (1 - 0.299 * n[0] - 0.587 * n[1] - 0.114 * n[2])
    raise Unread("a colour that is none")


def curve(p, a, b, q, steps=12):
    for i in range(1, steps + 1):
        t = i / steps
        k = (1 - t)**3, 3 * t * (1 - t)**2, 3 * t * t * (1 - t), t**3
        yield tuple(sum(n * v[j] for n, v in zip(k, (p, a, b, q))) for j in (0, 1))


def dashed(points, lengths, start):
    """The pieces that a dashed pen leaves."""
    if not lengths or sum(lengths) <= 0:
        return [points]
    lengths = lengths * (1 + len(lengths) % 2)
    i, left = 0, start % sum(lengths)
    while left >= lengths[i]:
        left, i = left - lengths[i], (i + 1) % len(lengths)
    left, out, now = lengths[i] - left, [], [points[0]] if i % 2 == 0 else []
    for p, q in zip(points, points[1:]):
        long, done = math.dist(p, q), 0.0
        while long - done > left:
            done += left
            at = tuple(a + (b - a) * done / long for a, b in zip(p, q))
            if i % 2 == 0:
                out.append([*now, at])
            i, now = (i + 1) % len(lengths), [at]
            left = lengths[i]
        left -= long - done
        if i % 2 == 0:
            now.append(q)
    return out + ([now] if i % 2 == 0 and len(now) > 1 else [])


START = {"cm": (1, 0, 0, 1, 0, 0), "pen": 1.0, "fill": 1.0, "line": 1.0, "dash": ([], 0.0), "font": None, "size": 0.0, "Tc": 0.0, "Tw": 0.0, "Tz": 100.0, "TL": 0.0,
         "Ts": 0.0, "Tr": 0.0}


class Sheet:
    """`letters` and `lines` of the page, in points, y up, in the order in which they are painted."""

    def __init__(self, data):
        self.file = File(data)
        page = self.file.page()
        if self.file.get(page.get("Rotate", 0.0)):
            raise Unread("a page that is turned")
        left, low, self.width, self.height = self.file.get(page["MediaBox"])
        if left or low:
            raise Unread("a page that begins elsewhere")
        self.letters, self.lines, self.drawn = [], [], 0
        self.fonts = {name: self.font(name, font) for name, font in self.file.get(self.file.get(page["Resources"]).get("Font", {})).items()}
        parts = page["Contents"]
        whole = self.file.get(parts)
        parts = whole if isinstance(whole, list) else [parts]
        self.run(Tokens(b"\n".join(self.file.stream(p) for p in parts)))

    def font(self, name, ref):
        font = self.file.get(ref)
        return Drawn(self.file, font, name) if font["Subtype"] == "Type3" else Font(self.file, font)

    def run(self, words):
        now, kept, stack, path, text, row = dict(START), [], [], [], None, None
        while (word := words.next()) is not None:
            if not isinstance(word, Word):
                stack.append(word)
                continue
            a, stack = stack, []
            if word == "q":
                kept.append(dict(now))
            elif word == "Q":
                now = kept.pop() if kept else now
            elif word == "cm":
                now["cm"] = times(a, now["cm"])
            elif word == "w":
                now["pen"] = a[0]
            elif word == "d":
                now["dash"] = a[0], a[1]
            elif word in ("g", "rg", "k", "sc", "scn"):
                now["fill"] = dark_of(a)
            elif word in ("G", "RG", "K", "SC", "SCN"):
                now["line"] = dark_of(a)
            elif word == "m":
                path.append([tuple(a)])
            elif word == "l":
                path[-1].append(tuple(a))
            elif word in ("c", "v", "y"):
                p = path[-1][-1]
                two = {"c": a, "v": [*p, *a], "y": [*a, *a[2:]]}[word]
                path[-1] += curve(p, two[:2], two[2:4], two[4:])
            elif word == "h":
                if path:
                    path[-1].append(path[-1][0])
            elif word == "re":
                x, y, w, h = a
                path.append([(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)])
            elif word in ("S", "s", "f", "F", "f*", "B", "B*", "b", "b*", "n"):
                if word in ("s", "b", "b*"):
                    path[-1].append(path[-1][0])
                self.painted(now, path, word)
                path = []
            elif word == "BT":
                text = row = (1, 0, 0, 1, 0, 0)
            elif word == "Tf":
                now["font"], now["size"] = a
            elif word == "Tm":
                text = row = tuple(a)
            elif word in ("Td", "TD"):
                if word == "TD":
                    now["TL"] = -a[1]
                text = row = times((1, 0, 0, 1, a[0], a[1]), row)
            elif word == "T*":
                text = row = times((1, 0, 0, 1, 0, -now["TL"]), row)
            elif word in ("Tc", "Tw", "Tz", "TL", "Ts", "Tr"):
                now[word] = a[0]
            elif word in ("Tj", "TJ"):
                text = self.said(now, text, a[0] if word == "TJ" else [a[0]])
            elif word == "Do" or word == "sh" or word == "BI":
                raise Unread(f"{word}: a picture or a page within the page")
            elif word not in ("W", "W*", "J", "j", "M", "i", "ri", "gs", "cs", "CS", "ET", "BMC", "BDC", "EMC", "MP", "DP", "BX", "EX"):
                raise Unread(f"the word {word}")

    def painted(self, now, path, word):
        scale = math.sqrt(abs(now["cm"][0] * now["cm"][3] - now["cm"][1] * now["cm"][2]))
        runs = [[over(now["cm"], p) for p in run] for run in path]
        self.drawn += word != "n" and now["line" if word in ("S", "s") else "fill"] > 0.5
        if word in ("f", "F", "f*", "B", "B*", "b", "b*") and runs:
            self.lines.append(Line(runs[0], None, now["fill"], runs[1:]))
        if word in ("S", "s", "B", "B*", "b", "b*"):
            lengths, start = now["dash"]
            for run in runs:
                for piece in dashed(run, [n * scale for n in lengths], start * scale):
                    self.lines.append(Line(piece, now["pen"] * scale, now["line"]))

    def said(self, now, text, parts):
        font, size, wide = self.fonts[now["font"]], now["size"], now["Tz"] / 100
        for part in parts:
            if isinstance(part, float):
                text = times((1, 0, 0, 1, -part / 1000 * size * wide, 0), text)
                continue
            for says, step, rings in font.letters(part):
                whole = times((size * wide, 0, 0, size, 0, now["Ts"]), times(text, now["cm"]))
                step = step * size * wide + (now["Tc"] + now["Tw"] * (says == " " and not font.double)) * wide
                after = times((1, 0, 0, 1, step, 0), text)
                way = math.degrees(math.atan2(whole[1], whole[0])) % 360
                if now["Tr"] != 3 and now["fill"] > 0.02:
                    self.letters.append(Letter(says, font.name, math.hypot(whole[2], whole[3]), way, over(whole, (0, 0)), over(times(after, now["cm"]), (0, now["Ts"])),
                                               [[over(whole, p) for p in ring] for ring in rings], self.drawn))
                text = after
        return text
