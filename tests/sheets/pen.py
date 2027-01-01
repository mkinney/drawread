"""Draws a made-up shop drawing as a PDF, as CAD programs write them, and notes each size that it draws with
its place: the truth that a reader is measured against (#6). The PDF is written by hand after the public
specification (ISO 32000-1), without packages. Letter widths: Helvetica's, which every PDF program knows.
Original code. Used by make.py.
"""

import math
import re

MM = 72 / 25.4
INCH = 72.0
WIDTHS = {" ": 278, ".": 278, ",": 278, "/": 278, ":": 278, "-": 333, "(": 333, ")": 333, "[": 278, "]": 278, "'": 191,
          '"': 355, "+": 584, "\u00b1": 584, "\u00b0": 400, "\u00d8": 778, "#": 556, "I": 278, "J": 500, "M": 833, "W": 944, "T": 611,
          "F": 611, "L": 556, "Z": 611, "C": 722, "D": 722, "H": 722, "N": 722, "R": 722, "U": 722, "G": 778, "O": 778, "Q": 778}
DRAWN = {"\u00d8": 1.0, "\u00b1": 0.8, "\u00b0": 0.4, "\u21a7": 0.95, "\u2334": 0.95, "\u2316": 1.1, "\u27c2": 1.0}
SMALL = re.compile(" ?([0-9]+)\u2044([0-9]+)")  # 2 1\u20442: a fraction in small digits with a slanted line, right behind its whole number (#49)


class Sheet:
    def __init__(self, width=842, height=595, unit=MM, scale=1.0, arrows="fill", signs="text", words="above", round_="curve",
                 lines="stroke", rotate=0, printed=1.0, size=10, digits=3):
        self.width, self.height, self.printed, self.rotate = width, height, printed, rotate
        self.unit, self.arrows, self.signs, self.words, self.round, self.lines = unit * scale, arrows, signs, words, round_, lines
        self.size, self.digits = size, digits
        self.x0 = self.y0 = 0
        self.out, self.sizes, self.others = [], [], []
        self.fonts = {}  # more fonts beside F1: name -> (number of its first object -> its objects)

    # Places: the part's own units from the corner of its view -> points of the sheet.
    def view(self, x, y, scale=None):
        self.x0, self.y0 = x, y
        if scale:
            self.unit = scale
        return self

    def at(self, x, y):
        return self.x0 + x * self.unit, self.y0 + y * self.unit

    def shown(self, x, y):
        """A point of the sheet as a reader of the page counts it: from the top left corner, y down."""
        return [round(x * self.printed, 2), round((self.height - y) * self.printed, 2)]

    # Lines
    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        if self.lines == "box" and not dash:
            long = math.hypot(x2 - x1, y2 - y1) or 1
            nx, ny = -(y2 - y1) / long * width / 2, (x2 - x1) / long * width / 2
            corners = [(x1 + nx, y1 + ny), (x2 + nx, y2 + ny), (x2 - nx, y2 - ny), (x1 - nx, y1 - ny)]
            self.out.append(" ".join(f"{x:.3f} {y:.3f} {'l' if i else 'm'}" for i, (x, y) in enumerate(corners)) + " h f")
        else:
            self.out.append(f"{width} w [{dash}] 0 d {x1:.3f} {y1:.3f} m {x2:.3f} {y2:.3f} l S")

    def edge(self, points, close=False, width=1.0, dash=""):
        p = [self.at(*q) for q in points]
        for a, b in zip(p, p[1:] + p[:1] if close else p[1:]):
            self.line(*a, *b, width, dash)

    def arc(self, x, y, r, start=0, end=360, width=1.0, dash="", force=None):
        """An arc around a point of the sheet, r in points."""
        a, b = math.radians(start), math.radians(end)
        if (force or self.round) == "lines":
            n = max(6, math.ceil((end - start) / 6))
            pts = [(x + r * math.cos(a + (b - a) * i / n), y + r * math.sin(a + (b - a) * i / n)) for i in range(n + 1)]
            self.out.append(f"{width} w [{dash}] 0 d " + " ".join(f"{u:.3f} {v:.3f} {'l' if i else 'm'}" for i, (u, v) in enumerate(pts)) + " S")
            return
        n = max(1, math.ceil((end - start) / 90))
        step = (b - a) / n
        k = 4 / 3 * math.tan(step / 4) * r
        path = f"{width} w [{dash}] 0 d {x + r * math.cos(a):.3f} {y + r * math.sin(a):.3f} m"
        for i in range(n):
            s, e = a + i * step, a + (i + 1) * step
            path += (f" {x + r * math.cos(s) - k * math.sin(s):.3f} {y + r * math.sin(s) + k * math.cos(s):.3f}"
                     f" {x + r * math.cos(e) + k * math.sin(e):.3f} {y + r * math.sin(e) - k * math.cos(e):.3f}"
                     f" {x + r * math.cos(e):.3f} {y + r * math.sin(e):.3f} c")
        self.out.append(path + " S")

    def hole(self, x, y, d, centre=True, dash=""):
        cx, cy = self.at(x, y)
        r = d / 2 * self.unit
        self.arc(cx, cy, r, dash=dash)
        if centre:
            self.line(cx - r - 5, cy, cx + r + 5, cy, 0.25, "6 2 1 2")
            self.line(cx, cy - r - 5, cx, cy + r + 5, 0.25, "6 2 1 2")

    # Letters
    def wide(self, words, size=None):
        size = size or self.size
        if found := SMALL.search(words):
            return sum(self.wide(w, size) for w in (words[:found.start()], words[found.end():])) + self.wide(found[1] + found[2], 0.6 * size) + 0.16 * size
        return sum(DRAWN[c] if c in DRAWN and (self.signs != "text" or c in "\u21a7\u2334\u2316\u27c2") else WIDTHS.get(c, 556 if c.isdigit() else 667) / 1000 for c in words) * size

    def text(self, x, y, words, size=None, turn=0):
        """Words from (x, y) on, turned by `turn` degrees; signs as letters or as lines."""
        size = size or self.size
        cos, sin = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        if found := SMALL.search(words):
            on = lambda u, v: (x + u * cos - v * sin, y + u * sin + v * cos)
            before, behind = words[:found.start()], words[found.end():]
            little = round(0.6 * size, 2)
            u = self.wide(before, size) + self.wide(found[1], little)
            self.text(*on(0, 0), before, size, turn)
            self.text(*on(u - self.wide(found[1], little), 0.37 * size), found[1], little, turn)
            (x1, y1), (x2, y2) = on(u - 0.13 * size, -0.05 * size), on(u + 0.32 * size, 0.85 * size)
            self.out.append(f"0.5 w [] 0 d {x1:.3f} {y1:.3f} m {x2:.3f} {y2:.3f} l S")
            self.text(*on(u + 0.16 * size, -0.02 * size), found[2], little, turn)
            self.text(*on(u + 0.16 * size + self.wide(found[2], little), 0), behind, size, turn)
        self.last = (x, y, turn, self.wide(words, size))
        if found:
            return
        u, piece, start = 0, "", 0
        for c in words + "\0":
            drawn = c in DRAWN and (self.signs != "text" or c in "\u21a7\u2334\u2316\u27c2")
            if (drawn or c == "\0") and piece.strip():
                lead = len(piece) - len(piece.lstrip())
                v = start + lead * 0.278 * size
                safe = piece.strip().replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
                self.out.append(f"BT /F1 {size} Tf {cos:.5f} {sin:.5f} {-sin:.5f} {cos:.5f} {x + v * cos:.3f} {y + v * sin:.3f} Tm ({safe}) Tj ET")
            if drawn or c == "\0":
                u += self.wide(piece, size)
            if drawn:
                self.sign(c, lambda a, b, u=u: (x + (u + a * size) * cos - b * size * sin, y + (u + a * size) * sin + b * size * cos), size)
            if drawn or c == "\0":
                u += DRAWN[c] * size if drawn else 0
                piece, start = "", u
            else:
                piece += c

    def sign(self, c, on, size):
        def stroke(*points):
            for a, b in zip(points, points[1:]):
                (x1, y1), (x2, y2) = on(*a), on(*b)
                self.out.append(f"0.5 w [] 0 d {x1:.3f} {y1:.3f} m {x2:.3f} {y2:.3f} l S")

        def ring(a, b, r):
            if self.signs in ("strokes", "twice"):  # each short piece of the round is a path of its own
                turn = [math.radians(9 * i) for i in range(41)]
                for u, v in zip(turn, turn[1:]):
                    stroke((a + r * math.cos(u), b + r * math.sin(u)), (a + r * math.cos(v), b + r * math.sin(v)))
            else:
                self.arc(*on(a, b), r * size, width=0.5, force="lines")
        start = len(self.out)
        if c == "\u00d8":
            ring(0.5, 0.35, 0.31)
            stroke((0.3, -0.13), (0.7, 0.83))
        elif c == "\u00b1":
            stroke((0.15, 0.4), (0.65, 0.4))
            stroke((0.4, 0.15), (0.4, 0.65))
            stroke((0.15, 0.0), (0.65, 0.0))
        elif c == "\u00b0":
            ring(0.2, 0.6, 0.11)
        elif c == "\u21a7":
            stroke((0.12, 0.72), (0.82, 0.72))
            stroke((0.47, 0.72), (0.47, 0.0))
            stroke((0.22, 0.42), (0.47, 0.0), (0.72, 0.42))
        elif c == "\u2334":
            stroke((0.12, 0.6), (0.12, 0.02), (0.82, 0.02), (0.82, 0.6))
        elif c == "\u2316":
            ring(0.55, 0.35, 0.27)
            stroke((0.1, 0.35), (1.0, 0.35))
            stroke((0.55, -0.1), (0.55, 0.8))
        elif c == "\u27c2":
            stroke((0.1, 0.0), (0.9, 0.0))
            stroke((0.5, 0.0), (0.5, 0.75))
        if self.signs == "twice":  # some programs write each stroke of a sign two times
            self.out += self.out[start:]

    def arrow(self, x, y, angle):
        """An arrow whose tip is at (x, y) and points along `angle`."""
        a = math.radians(angle)
        if self.arrows == "slash":
            b = a + math.radians(45)
            self.out.append(f"0.8 w [] 0 d {x - 4 * math.cos(b):.3f} {y - 4 * math.sin(b):.3f} m {x + 4 * math.cos(b):.3f} {y + 4 * math.sin(b):.3f} l S")
            return
        spread, long = {"fill": (0.16, 9), "wide": (math.pi / 4, 3 * math.sqrt(2))}.get(self.arrows, (0.26, 8))
        (u1, v1), (u2, v2) = [(x - long * math.cos(a + s), y - long * math.sin(a + s)) for s in (spread, -spread)]
        if self.arrows != "open":
            self.out.append(f"{x:.3f} {y:.3f} m {u1:.3f} {v1:.3f} l {u2:.3f} {v2:.3f} l h f")
        else:
            self.out.append(f"0.35 w [] 0 d {u1:.3f} {v1:.3f} m {x:.3f} {y:.3f} l {u2:.3f} {v2:.3f} l S")

    # The truth
    def know(self, kind, value, x, y, points=None, tolerance=None, count=1, fits=True, reference=False, circle=None, told=None, asks=None):
        """`told`: what the reader has to tell besides the size, as it stands on the drawing; `asks`: does it have to ask for a look?"""
        self.sizes.append({"kind": kind, "value": value, "at": self.shown(x, y), "tolerance": tolerance, "count": count, "fits": fits, "reference": reference, "words": told,
                           "points": points and [self.shown(*p) for p in points],
                           "circle": circle and [*self.shown(circle[0], circle[1]), round(circle[2] * self.printed, 2)], **({} if asks is None else {"asks": asks})})

    def aside(self, words, right=None, up=0, size=None, told=None, **truth):
        """A text of its own beside the number that was drawn last, `right` points behind its end (0.8 of the letters)."""
        x, y, turn, width = self.last
        co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        u = width + (0.8 * self.size if right is None else right)
        self.text(x + u * co - up * si, y + u * si + up * co, words, size, turn)
        self.last = (x, y, turn, width)
        self.sizes[-1].update({"words": told or self.sizes[-1]["words"], **truth})

    def note(self, x, y, words, about, size=None):
        self.text(x, y, words, size)
        self.sizes.append({"kind": "note", "about": about, "at": self.shown(x + self.wide(words, size) / 2, y + 3)})

    # Dimensions
    def across(self, a, b, off, words, value, kind="length", stack=None, rows=(0.5, -0.42), narrow=False, side=1, **truth):
        """A dimension between two points of the part, its line `off` points away; the words beside or in it.
        `stack`: two texts above each other behind the words, `rows`: how high they stand, in letters. `narrow`: arrows from outside, words beyond."""
        (x1, y1), (x2, y2) = self.at(*a), self.at(*b)
        long = math.hypot(x2 - x1, y2 - y1)
        c, s = (x2 - x1) / long, (y2 - y1) / long
        nx, ny = -s, c
        p, q = (x1 + nx * off, y1 + ny * off), (x2 + nx * off, y2 + ny * off)
        way = 1 if off > 0 else -1
        for (u, v), (x, y) in (((x1, y1), p), ((x2, y2), q)):
            self.line(u + nx * 2 * way, v + ny * 2 * way, x + nx * 4 * way, y + ny * 4 * way, 0.25)
        angle = math.degrees(math.atan2(s, c))
        em = self.size
        width = self.wide(words) + (max(self.wide(t, em * 0.8) for t in stack) if stack else 0)
        level = self.words == "gap"  # the words are always level and the line leaves room for them
        if narrow:
            self.arrow(*p, angle)
            self.arrow(*q, angle + 180)
            self.line(p[0], p[1], p[0] - 22 * c, p[1] - 22 * s, 0.25)
            far = 26 if side > 0 else 22
            end = (q[0] + far * c, q[1] + far * s)
            self.line(*q, *end, 0.25)
            if self.arrows == "slash" or (not level and self.words != "bend"):
                self.line(*p, *q, 0.25)
            if self.words == "bend" and abs(s) > 0.5:
                self.line(*end, end[0] + 14, end[1], 0.25)
                x, y, turn = end[0] + 17, end[1] - 0.35 * em, 0
            else:
                x, y, turn = end[0] + 3 * c - (0.35 * em * nx), end[1] + 3 * s - (0.35 * em * ny), angle
        else:
            self.arrow(*p, angle + 180)
            self.arrow(*q, angle)
            mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
            if level:
                room = (width / 2 + 3) if abs(c) > 0.5 else (em * (1.2 if stack else 0.7))
                self.line(*p, mx - room * c, my - room * s, 0.25)
                self.line(mx + room * c, my + room * s, *q, 0.25)
                x, y, turn = mx - width / 2, my - 0.35 * em, 0
            else:
                self.line(*p, *q, 0.25)
                x, y, turn = mx - width / 2 * c + nx * 3, my - width / 2 * s + ny * 3, angle
        self.text(x, y, words, turn=turn)
        co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        if stack:
            u = self.wide(words) + (1 if words else 0)
            for t, v in zip(stack, (v * em for v in rows)):
                self.text(x + u * co - v * si, y + u * si + v * co, t, em * 0.8, turn)
        self.know(kind, value, x + width / 2 * co - 0.35 * em * si, y + width / 2 * si + 0.35 * em * co, [p, q], **truth)

    def leader(self, x, y, r, angle, dx, words, value, kind="diameter", drop=22, joined=True, **truth):
        """An arrow at the circle (x, y, r) of the part from outside, a line, a level piece, then the words."""
        cx, cy = self.at(x, y)
        r = r * self.unit
        a = math.radians(angle)
        tip = (cx + r * math.cos(a), cy + r * math.sin(a))
        bend = (tip[0] + drop * math.cos(a), tip[1] + drop * math.sin(a))
        end = (bend[0] + dx, bend[1])
        self.arrow(*tip, angle + 180)
        self.line(*tip, *bend, 0.25)
        self.line(*bend, *end, 0.25)
        x = end[0] + 3 if dx > 0 else end[0] - 3 - self.wide(words)
        self.text(x, end[1] - 0.35 * self.size, words)
        self.know(kind, value, x + self.wide(words) / 2, end[1], circle=(cx, cy, r) if joined else None, **truth)
        return x, end[1] - 0.35 * self.size

    def corner(self, x, y, start, end, r, words, value, **truth):
        """An angle at the point (x, y) of the part between two ways; its round line has the radius r in points."""
        cx, cy = self.at(x, y)
        a, b = math.radians(start), math.radians(end)
        for w in (a, b):
            self.line(cx + 4 * math.cos(w), cy + 4 * math.sin(w), cx + (r + 6) * math.cos(w), cy + (r + 6) * math.sin(w), 0.25)
        self.arc(cx, cy, r, start, end, 0.25)
        lean = math.degrees(4.5 / r)
        self.arrow(cx + r * math.cos(a), cy + r * math.sin(a), start - 90 + lean)
        self.arrow(cx + r * math.cos(b), cy + r * math.sin(b), end + 90 - lean)
        m = (a + b) / 2
        far = r + 6 + self.wide(words) / 2 * abs(math.cos(m))
        tx, ty = cx + far * math.cos(m), cy + far * math.sin(m)
        self.text(tx - self.wide(words) / 2, ty - 0.35 * self.size, words)
        ends = [(cx, cy), (cx + r * math.cos(a), cy + r * math.sin(a)), (cx + r * math.cos(b), cy + r * math.sin(b))]
        self.know("angle", value, tx, ty, ends, **truth)

    def box(self, x, y, cells):
        """A tolerance frame, or a box around one number; returns its right end."""
        em = self.size
        u = x
        for words in cells:
            w = self.wide(words) + 0.6 * em
            for a in ((u, y - 0.4 * em, u + w, y - 0.4 * em), (u, y + 1.1 * em, u + w, y + 1.1 * em), (u, y - 0.4 * em, u, y + 1.1 * em), (u + w, y - 0.4 * em, u + w, y + 1.1 * em)):
                self.line(*a, 0.35)
            self.text(u + 0.3 * em, y, words)
            u += w
        return u

    # The sheet around it
    def frame(self, rows, title=True, zones=False, notes=()):
        w, h = self.width, self.height
        for a in ((24, 24, w - 24, 24), (w - 24, 24, w - 24, h - 24), (w - 24, h - 24, 24, h - 24), (24, h - 24, 24, 24)):
            self.line(*a, 0.8)
        if zones:
            for i, c in enumerate("4321"):
                x = 24 + (i + 0.5) * (w - 48) / 4
                self.text(x, 10, c, 9)
                self.text(x, h - 18, c, 9)
            for i, c in enumerate("AB"):
                y = 24 + (i + 0.5) * (h - 48) / 2
                self.text(9, y, c, 9)
                self.text(w - 18, y, c, 9)
        if title:
            x, step = w - 24 - 250, 17
            top = 24 + step * len(rows)
            self.line(x, 24, x, top, 0.5)
            self.line(x + 125, 24, x + 125, top, 0.5)
            for i, (left, right) in enumerate(rows):
                y = top - i * step
                self.line(x, y, w - 24, y, 0.5)
                self.text(x + 4, y - 12, left, 8)
                self.text(x + 129, y - 12, right, 8)
        for i, words in enumerate(notes):
            self.text(40, 40 + 13 * (len(notes) - 1 - i), words, 8)

    def pdf(self):
        w, h = self.width * self.printed, self.height * self.printed
        # Some programs write the places with one digit after the point. The letters of a text stay as they are.
        short = lambda o: re.sub(r"-?\d+\.\d{3}(?!\d)", lambda m: f"{float(m[0]):.{self.digits}f}", o)
        body = "\n".join("(".join([short(o.split("(")[0]), *o.split("(")[1:]]) for o in self.out)
        if self.rotate == 90:  # the page lies on its side in the file, and says so
            place, media, extra = f"0 {self.printed} {-self.printed} 0 {h:.3f} 0 cm", f"0 0 {h:.2f} {w:.2f}", "/Rotate 90"
        else:
            place, media, extra = f"{self.printed} 0 0 {self.printed} 0 0 cm", f"0 0 {w:.2f} {h:.2f}", ""
        content = f"q {place}\n/X1 Do\nQ"
        objects = [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            f"<< /Type /Page /Parent 2 0 R /MediaBox [{media}] {extra} /Contents 4 0 R /Resources << /XObject << /X1 6 0 R >> >> >>",
            f"<< /Length {len(content)} >>\nstream\n{content}\nendstream",
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
            f"<< /Type /XObject /Subtype /Form /BBox [0 0 {self.width} {self.height}] /Resources << /Font << /F1 5 0 R >> >> /Length {len(body.encode('cp1252'))} >>\nstream\n{body}\nendstream",
        ]
        for name, made in self.fonts.items():
            objects[5] = objects[5].replace("/F1 5 0 R", f"/F1 5 0 R /{name} {len(objects) + 1} 0 R")
            objects += made(len(objects) + 1)
        data, places = b"%PDF-1.4\n", []
        for i, o in enumerate(objects, 1):
            places.append(len(data))
            data += f"{i} 0 obj\n".encode() + o.encode("cp1252") + b"\nendobj\n"
        table = "".join(f"{p:010d} 00000 n \n" for p in places)
        return data + f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()
