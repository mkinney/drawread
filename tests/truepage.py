"""The true answer of slice 1 for a sheet that our own generators made (#309): what is drawn on the page, as the lines of a pack
(slices/02-letters/README.md): strokes with their pen, filled shapes, pictures as grey pixels, and the texts that the PDF names.

    python3 -I slices/02-letters/tests/truepage.py <sheet.pdf or .png> [<labels.json>] [--own-font named]   prints the lines

It reads only the few things that tests/sheets/make.py, tests/drawings/pen.py and tests/signs/by_shape.py write: one page, its
content and one form, Helvetica, one font of our own (TrueType, corners only), one picture. PDF after ISO 32000-1, the font
after the OpenType specification, PNG after its specification. It shares no code with a reader. Original code, no packages.

- Places come out in points from the top left corner of the page, y down, as the labels have them.
- A dashed line stays one stroke: slice 1 knows a dashed line as one line with its pattern. `cut_dashes` cuts it into its
  dashes, which is what the paper shows.
- A filled shape that is nearly white (a painted face) is left out: no pen wrote it.
- Letters of our own font come out as the filled outlines of their shapes, one `f` for each letter, also when the PDF names
  them: the slice is asked to read the shapes. `own_font="named"` hands them on as named texts where the file has a table.
- A picture: the place of each pixel follows from the labels when they are given (so that it is where the labels say), else
  from the page.
"""

import json
import math
import pathlib
import re
import struct
import sys
import zlib

# Helvetica from the space to the tilde, in thousandths of its size: Adobe's public metrics of the 14 standard fonts.
WIDE = dict(zip(map(chr, range(32, 127)), (
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, *[556] * 10, 278, 278, 584, 584, 584, 556, 1015,
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611,
    278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278,
    556, 500, 722, 500, 500, 500, 334, 260, 334, 584)))
WIDE |= {"\u00d8": 778, "\u00b1": 584, "\u00b0": 400}
CAP, FOOT = 0.718, 0.0  # a named text gets the box of its capitals
LIGHT = 0.3  # a filled shape that is less dark than this is a painted face
TOKEN = re.compile(rb"\((?:\\.|[^\\()])*\)|<[0-9A-Fa-f\s]*>|\[[^\]]*\]|/[^\s/\[\]()<>]+|[^\s/\[\]()<>]+")


def times(m, n):
    """First m, then n: both as [a, b, c, d, e, f]."""
    return [m[0] * n[0] + m[1] * n[2], m[0] * n[1] + m[1] * n[3], m[2] * n[0] + m[3] * n[2], m[2] * n[1] + m[3] * n[3],
            m[4] * n[0] + m[5] * n[2] + n[4], m[4] * n[1] + m[5] * n[3] + n[5]]


def on(m, p):
    return m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]


def inverse(m):
    a, b, c, d, e, f = m
    det = a * d - b * c
    return [d / det, -b / det, -c / det, a / det, (c * f - d * e) / det, (b * e - a * f) / det]


class File:
    """The objects of a PDF as our generators write them: `n 0 obj ... endobj`, with or without a stream."""

    def __init__(self, data):
        self.objects = {int(m[1]): m[2] for m in re.finditer(rb"(\d+) 0 obj\n(.*?)\nendobj", data, re.S)}

    def head(self, n):
        return self.objects[n].split(b"stream\n")[0].decode("latin-1")

    def stream(self, n):
        head, _, rest = self.objects[n].partition(b"stream\n")
        data = rest[:rest.rindex(b"\nendstream")]
        if b"/ASCIIHexDecode" in head:
            return bytes.fromhex(data.decode().rstrip(">"))
        return zlib.decompress(data) if b"/FlateDecode" in head else data

    def refs(self, n):
        """The names in an object that point at another one: {name: number}."""
        return {m[1]: int(m[2]) for m in re.finditer(r"/(\w+) \[?(\d+) 0 R", self.head(n))}


def truetype(data):
    """([outlines of each shape, in ems], [how far the next one stands, in ems]) of a font with plain shapes; each point is a corner."""
    count = struct.unpack(">H", data[4:6])[0]
    tables = {data[12 + 16 * i:16 + 16 * i].decode(): struct.unpack(">II", data[20 + 16 * i:28 + 16 * i]) for i in range(count)}
    cut = lambda name: data[tables[name][0]:tables[name][0] + tables[name][1]]
    head, glyf, loca = cut("head"), cut("glyf"), cut("loca")
    em, long = struct.unpack(">H", head[18:20])[0], struct.unpack(">h", head[50:52])[0]
    places = struct.unpack(f">{len(loca) // 4}I", loca) if long else [2 * n for n in struct.unpack(f">{len(loca) // 2}H", loca)]
    metrics = struct.unpack(">H", cut("hhea")[34:36])[0]
    wide = [struct.unpack(">H", cut("hmtx")[4 * i:4 * i + 2])[0] / em for i in range(metrics)]
    shapes = []
    for start, end in zip(places, places[1:]):
        g = glyf[start:end]
        if not g or struct.unpack(">h", g[:2])[0] <= 0:
            shapes.append([])
            continue
        n = struct.unpack(">h", g[:2])[0]
        ends = struct.unpack(f">{n}H", g[10:10 + 2 * n])
        at = 12 + 2 * n + struct.unpack(">H", g[10 + 2 * n:12 + 2 * n])[0]
        flags = []
        while len(flags) <= ends[-1]:
            flag = g[at]
            at += 1
            again = 1
            if flag & 8:
                again += g[at]
                at += 1
            flags += [flag] * again
        lines = []
        for short, same in ((2, 16), (4, 32)):
            line, now = [], 0
            for flag in flags:
                if flag & short:
                    now += g[at] if flag & same else -g[at]
                    at += 1
                elif not flag & same:
                    now += struct.unpack(">h", g[at:at + 2])[0]
                    at += 2
                line.append(now / em)
            lines.append(line)
        points = list(zip(*lines))
        shapes.append([points[a:b + 1] for a, b in zip((0, *(e + 1 for e in ends)), ends)])
    return shapes, wide + [wide[-1]] * (len(shapes) - len(wide))


def curve(a, b, c, d, steps=12):
    for i in range(1, steps + 1):
        t = i / steps
        parts = (1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3
        yield tuple(sum(p * q[k] for p, q in zip(parts, (a, b, c, d))) for k in (0, 1))


def dashes(run, pattern):
    """The pieces of a line that a dash pattern leaves."""
    out, i, left, now = [], 0, pattern[0], [run[0]]
    for (x1, y1), (x2, y2) in zip(run, run[1:]):
        long, at = math.hypot(x2 - x1, y2 - y1), 0.0
        while long - at > 1e-9:
            end = min(long, at + left)
            p = (x1 + (x2 - x1) * end / long, y1 + (y2 - y1) * end / long)
            if i % 2 == 0:
                now.append(p)
            left -= end - at
            at = end
            if left < 1e-9:
                if i % 2 == 0:
                    out.append(now)
                i += 1
                left, now = pattern[i % len(pattern)], [p]
    return out + ([now] if i % 2 == 0 and len(now) > 1 else [])


class Page:
    """What is drawn, in points from the top left corner, y down."""

    def __init__(self, width, height, own_font="shapes", cut_dashes=False):
        self.width, self.height, self.own_font, self.cut_dashes = width, height, own_font, cut_dashes
        self.strokes, self.fills, self.named, self.pictures = [], [], [], []
        self.fonts_named = None  # does the file name the letters of its own font? None: it has none

    def down(self, p):
        return p[0], self.height - p[1]

    def run(self, file, stream, names, ctm):
        """Does the operators of one content stream."""
        state = {"ctm": ctm, "w": 1.0, "dash": [], "dark": 1.0}
        stack, args, runs, font, tm = [], [], [], None, None
        for token in TOKEN.findall(stream):
            first = token[:1]
            if first in b"(<[/" or re.fullmatch(rb"[-+]?(\d+\.?\d*|\.\d+)", token):
                args.append(token)
                continue
            op, n = token.decode("latin-1"), lambda: [float(a) for a in args]
            if op == "q":
                stack.append(dict(state))
            elif op == "Q":
                state = stack.pop()
            elif op == "cm":
                state["ctm"] = times(n(), state["ctm"])
            elif op == "w":
                state["w"] = n()[0]
            elif op == "d":
                state["dash"] = [float(x) for x in args[0].strip(b"[]").split()]
            elif op == "rg":
                r, g, b = n()
                state["dark"] = 1 - (0.299 * r + 0.587 * g + 0.114 * b)
            elif op == "m":
                runs.append([tuple(n())])
            elif op == "l":
                runs[-1].append(tuple(n()))
            elif op == "c":
                v = n()
                runs[-1] += curve(runs[-1][-1], v[0:2], v[2:4], v[4:6])
            elif op == "re":
                x, y, w, h = n()
                runs.append([(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)])
            elif op == "h":
                if runs and runs[-1][-1] != runs[-1][0]:
                    runs[-1].append(runs[-1][0])
            elif op in ("S", "s", "f", "f*", "B", "n"):
                place = lambda run: [self.down(on(state["ctm"], p)) for p in run]
                if op == "s":
                    runs = [run + [run[0]] for run in runs]
                if op in ("f", "f*", "B") and state["dark"] >= LIGHT and any(len(r) > 2 for r in runs):
                    self.fills.append([place(r) for r in runs if len(r) > 2])
                if op in ("S", "s", "B"):
                    k = math.sqrt(abs(state["ctm"][0] * state["ctm"][3] - state["ctm"][1] * state["ctm"][2]))
                    for run in runs:
                        pieces = dashes(run, state["dash"]) if self.cut_dashes and any(state["dash"]) else [run]
                        self.strokes += [(state["w"] * k, place(piece)) for piece in pieces if len(piece) > 1]
                runs = []
            elif op == "BT":
                tm = [1, 0, 0, 1, 0, 0]
            elif op == "Tf":
                font = args[0][1:].decode(), float(args[1])
            elif op == "Td":
                tm = times([1, 0, 0, 1, *n()], tm)
            elif op == "Tm":
                tm = n()
            elif op == "Tj":
                self.text(file, names[font[0]], font[1], args[0], times(tm, state["ctm"]))
            elif op == "Do":
                self.shown(file, names[args[0][1:].decode()], state["ctm"])
            args = []

    def shown(self, file, n, ctm):
        """A form with content of its own, or a picture."""
        head = file.head(n)
        if "/Subtype /Form" in head:
            self.run(file, file.stream(n), file.refs(n), ctm)
            return
        w, h = (int(re.search(rf"/{name} (\d+)", head)[1]) for name in ("Width", "Height"))
        data = file.stream(n)
        if "/BitsPerComponent 1" in head:
            row = -(-w // 8)
            data = b"".join(bytes(255 if data[j * row + i // 8] >> (7 - i % 8) & 1 else 0 for i in range(w)) for j in range(h))
        # The picture fills the square from 0 to 1, its first row at the top.
        to_page = times([1 / w, 0, 0, -1 / h, 0, 1], ctm)
        to_page = times(to_page, [1, 0, 0, -1, 0, self.height])
        self.pictures.append((w, h, data, times([1, 0, 0, 1, 0.5, 0.5], to_page)))

    def text(self, file, n, size, shown, m):
        head = file.head(n)
        if "/Subtype /Type1" in head:  # a standard font: the PDF names its letters
            raw = re.sub(rb"\\(.)", rb"\1", shown[1:-1]).decode("cp1252")
            long = sum(WIDE.get(c, 556) for c in raw) / 1000 * size
            self.name(raw, [on(m, p) for p in ((0, FOOT * size), (long, FOOT * size), (long, CAP * size), (0, CAP * size))])
            return
        child = file.refs(file.refs(n)["DescendantFonts"])
        shapes, wide = truetype(file.stream(file.refs(child["FontDescriptor"])["FontFile2"]))
        codes = [int(shown[1:-1][i:i + 4], 16) for i in range(0, len(shown) - 2, 4)]
        table = file.refs(n).get("ToUnicode")
        self.fonts_named = bool(table)
        if table and self.own_font == "named":
            said = dict(re.findall(r"<(\w{4})> <(\w{4})>", file.stream(table).decode()))
            raw = "".join(chr(int(said[f"{c:04X}"], 16)) for c in codes)
            long = sum(wide[c] for c in codes) * size
            self.name(raw, [on(m, p) for p in ((0, 0), (long, 0), (long, 0.72 * size), (0, 0.72 * size))])
            return
        u = 0.0
        for c in codes:
            rings = [[self.down(on(m, (u + x * size, y * size))) for x, y in ring] + [self.down(on(m, (u + ring[0][0] * size, ring[0][1] * size)))] for ring in shapes[c]]
            if rings:
                self.fills.append(rings)
            u += wide[c] * size

    def name(self, raw, corners):
        xs, ys = zip(*map(self.down, corners))
        if raw.strip():
            self.named.append((min(xs), min(ys), max(xs), max(ys), raw.strip()))

    def lines(self, name, pixels, cap=None):
        """The lines of the pack for this page. `pixels`: a bytearray that gets the bytes of its pictures."""
        at = lambda p: f"{p[0]:.3f},{p[1]:.3f}"
        out = [f"case {name}", f"size {self.width:g} {self.height:g}"] + ([f"cap {cap:g}"] if cap else [])
        out += [f"s {pen:.3f} " + " ".join(map(at, points)) for pen, points in self.strokes]
        out += ["f " + " ; ".join(" ".join(map(at, ring)) for ring in rings) for rings in self.fills]
        for w, h, grey, m in self.pictures:
            out.append(f"p {w} {h} {len(pixels)} " + " ".join(f"{n:.9g}" for n in m))
            pixels += grey
        out += [f"n {left:.3f} {top:.3f} {right:.3f} {bottom:.3f} {raw}" for left, top, right, bottom, raw in self.named]
        return out + ["end"]


def png(data):
    """(width, height, grey bytes) of a PNG with 8 bits: grey, colours, a palette, with or without see-through."""
    at, parts = 8, {}
    while at < len(data):
        long, kind = struct.unpack(">I4s", data[at:at + 8])
        parts[kind] = parts.get(kind, b"") + data[at + 8:at + 8 + long]
        at += 12 + long
    w, h, bits, colour = struct.unpack(">IIBB", parts[b"IHDR"][:10])
    if bits != 8 or parts[b"IHDR"][12]:
        raise ValueError("a PNG with 8 bits and without interlace is wanted")
    n = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[colour]
    raw, rows, last = zlib.decompress(parts[b"IDAT"]), [], bytearray(w * n)
    for j in range(h):
        kind, row = raw[j * (w * n + 1)], bytearray(raw[j * (w * n + 1) + 1:(j + 1) * (w * n + 1)])
        if kind == 2:
            row = bytearray((a + b) & 255 for a, b in zip(row, last))
        elif kind:
            for i in range(len(row)):
                a, b, c = row[i - n] if i >= n else 0, last[i], last[i - n] if i >= n else 0
                p = a + b - c
                paeth = a if abs(p - a) <= abs(p - b) and abs(p - a) <= abs(p - c) else b if abs(p - b) <= abs(p - c) else c
                row[i] = (row[i] + {1: a, 3: (a + b) // 2, 4: paeth}[kind]) & 255
        rows.append(row)
        last = row
    if colour == 0:
        return w, h, b"".join(map(bytes, rows))
    if colour == 3:
        tones = [round(0.299 * r + 0.587 * g + 0.114 * b) for r, g, b in zip(*[iter(parts[b"PLTE"])] * 3)]
        return w, h, b"".join(bytes(tones[i] for i in row) for row in rows)
    grey = lambda px: px[0] if colour == 4 else round(0.299 * px[0] + 0.587 * px[1] + 0.114 * px[2])
    seen = lambda px: px[-1] / 255 if colour in (4, 6) else 1.0  # what lets the paper through is as white as it does
    return w, h, b"".join(bytes(round(255 - (255 - grey(px)) * seen(px)) for px in zip(*[iter(row)] * n)) for row in rows)


def read(data, labels=None, own_font="shapes", cut_dashes=False):
    """The page of a PDF or a PNG. `labels`: of the sheet, when it has some; a picture is then placed as they say."""
    if data[:4] == b"\x89PNG":
        w, h, grey = png(data)
        dots = (labels or {}).get("picture", {}).get("dots_per_inch", 72) / 72
        page = Page(w / dots, h / dots)
        page.pictures.append((w, h, grey, [1 / dots, 0, 0, 1 / dots, 0.5 / dots, 0.5 / dots]))
    else:
        file = File(data)
        n = next(k for k in file.objects if "/Type /Page " in file.head(k))
        box = [float(x) for x in re.search(r"/MediaBox \[([^\]]*)\]", file.head(n))[1].split()]
        page = Page(box[2] - box[0], box[3] - box[1], own_font, cut_dashes)
        page.run(file, file.stream(file.refs(n)["Contents"]), file.refs(n), [1, 0, 0, 1, -box[0], -box[1]])
    if labels and "picture" in labels:  # where the labels say that each dot is
        back = inverse(labels["picture"]["matrix"])
        page.pictures = [(w, h, grey, times([1, 0, 0, 1, 0.5, 0.5], back)) for w, h, grey, _ in page.pictures]
        page.width, page.height = labels["page"]["width"], labels["page"]["height"]
    return page


def main():
    words = [w for w in sys.argv[1:] if not w.startswith("--")]
    if not words:
        sys.exit(__doc__)
    path = pathlib.Path(words[0])
    labels = json.loads(pathlib.Path(words[1]).read_text(encoding="utf-8")) if len(words) > 1 else None
    page = read(path.read_bytes(), labels, "named" if "named" in sys.argv else "shapes", "--cut-dashes" in sys.argv)
    pixels = bytearray()
    print("\n".join(page.lines(path.stem, pixels)))
    if pixels:
        pathlib.Path(f"{path.stem}.pack.bin").write_bytes(pixels)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    main()
