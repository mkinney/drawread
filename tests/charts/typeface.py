"""Reads a real typeface (a TrueType file) and puts the letters that a chart needs into a PDF, as a drawing program does: only those letters, with a
table that names them or without it (#301). Written after the OpenType specification (https://learn.microsoft.com/typography/opentype/spec/) and
ISO 32000-1, 9.7 and 9.10. Original code, no packages.
"""

import functools
import struct

CMAP = "begincmap /CMapName /Adobe-Identity-UCS def /CMapType 2 def 1 begincodespacerange <0000> <FFFF> endcodespacerange"


def total(data):
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) % 2**32


class Typeface:
    def __init__(self, data):
        count = struct.unpack(">H", data[4:6])[0]
        rows = [struct.unpack(">4sIII", data[12 + 16 * i:28 + 16 * i]) for i in range(count)]
        self.tables = {name.decode("latin1").strip(): data[at:at + long] for name, _, at, long in rows}
        if "glyf" not in self.tables:
            raise ValueError("a typeface without the table glyf is not read here")
        head, hhea = self.tables["head"], self.tables["hhea"]
        self.em, self.box = struct.unpack(">H", head[18:20])[0], struct.unpack(">4h", head[36:44])
        self.high, self.low = struct.unpack(">2h", hhea[4:8])
        self.count, self.wides = struct.unpack(">H", self.tables["maxp"][4:6])[0], struct.unpack(">H", hhea[34:36])[0]
        long = struct.unpack(">h", head[50:52])[0]
        some = self.tables["loca"]
        self.places = struct.unpack(f">{self.count + 1}I", some[:4 * self.count + 4]) if long else [2 * n for n in struct.unpack(f">{self.count + 1}H", some[:2 * self.count + 2])]
        self.chars = self.letters()

    def name(self, number):
        """What the table `name` says: 1 is the family, 5 the version."""
        table = self.tables["name"]
        count, start = struct.unpack(">HH", table[2:6])
        for i in range(count):
            platform, _, _, what, long, at = struct.unpack(">6H", table[6 + 12 * i:18 + 12 * i])
            if what == number:
                return table[start + at:start + at + long].decode("utf-16-be" if platform in (0, 3) else "latin1")
        return ""

    def letters(self):
        """The table `cmap`: which letter has which shape."""
        table, out = self.tables["cmap"], {}
        for i in range(struct.unpack(">H", table[2:4])[0]):
            platform, kind, at = struct.unpack(">HHI", table[4 + 8 * i:12 + 8 * i])
            form = struct.unpack(">H", table[at:at + 2])[0]
            if (platform, kind) == (3, 0) or form not in (4, 12):  # a font of signs, or an old form
                continue
            if form == 12:
                for k in range(struct.unpack(">I", table[at + 12:at + 16])[0]):
                    first, last, shape = struct.unpack(">3I", table[at + 16 + 12 * k:at + 28 + 12 * k])
                    out.update({c: shape + c - first for c in range(first, last + 1)})
                continue
            n = struct.unpack(">H", table[at + 6:at + 8])[0] // 2
            read = lambda skip, sign="H": struct.unpack(f">{n}{sign}", table[at + 14 + skip:at + 14 + skip + 2 * n])
            ends, starts, steps, jumps = read(0), read(2 * n + 2), read(4 * n + 2, "h"), read(6 * n + 2)
            for k, (last, first, step, jump) in enumerate(zip(ends, starts, steps, jumps)):
                for c in range(first, min(last, 0xFFFE) + 1):
                    shape = c + step
                    if jump:
                        spot = at + 14 + 6 * n + 2 + 2 * k + jump + 2 * (c - first)
                        shape = struct.unpack(">H", table[spot:spot + 2])[0]
                        shape = shape + step if shape else 0
                    if shape % 65536:
                        out.setdefault(c, shape % 65536)
        return out

    def has(self, c):
        return ord(c) in self.chars

    def wide(self, shape):
        at = min(shape, self.wides - 1)
        return struct.unpack(">H", self.tables["hmtx"][4 * at:4 * at + 2])[0]

    def side(self, shape):
        """The room at the left of a shape."""
        table = self.tables["hmtx"]
        at = 4 * shape + 2 if shape < self.wides else 4 * self.wides + 2 * (shape - self.wides)
        return struct.unpack(">h", table[at:at + 2])[0]

    def raw(self, shape):
        return self.tables["glyf"][self.places[shape]:self.places[shape + 1]]

    def parts(self, shape):
        """[(place of the number, shape, moves and turns)] of a shape that is put together from others."""
        data, out, at = self.raw(shape), [], 10
        if not data or struct.unpack(">h", data[:2])[0] >= 0:
            return out
        while True:
            flags, part = struct.unpack(">HH", data[at:at + 4])
            spot, at = at + 2, at + 4
            dx, dy = struct.unpack(">hh" if flags & 1 else ">bb", data[at:at + (4 if flags & 1 else 2)])
            at += 4 if flags & 1 else 2
            a, b, c, d = 1.0, 0.0, 0.0, 1.0
            if flags & 8:
                a = d = struct.unpack(">h", data[at:at + 2])[0] / 16384
                at += 2
            elif flags & 0x40:
                a, d = (n / 16384 for n in struct.unpack(">2h", data[at:at + 4]))
                at += 4
            elif flags & 0x80:
                a, b, c, d = (n / 16384 for n in struct.unpack(">4h", data[at:at + 8]))
                at += 8
            out.append((spot, part, (a, b, c, d, dx, dy) if flags & 2 else (a, b, c, d, 0, 0)))
            if not flags & 0x20:
                return out

    def points(self, shape):
        """The contours of a shape: lists of (x, y, does the line pass through it)."""
        data = self.raw(shape)
        if not data:
            return []
        out = []
        for _, part, (a, b, c, d, dx, dy) in self.parts(shape):
            out += [[(a * x + c * y + dx, b * x + d * y + dy, on) for x, y, on in contour] for contour in self.points(part)]
        count = struct.unpack(">h", data[:2])[0]
        if count <= 0:
            return out
        ends = struct.unpack(f">{count}H", data[10:10 + 2 * count])
        at = 10 + 2 * count
        at += 2 + struct.unpack(">H", data[at:at + 2])[0]
        flags = []
        while len(flags) <= ends[-1]:
            flag = data[at]
            again = data[at + 1] + 1 if flag & 8 else 1
            flags += [flag] * again
            at += 2 if flag & 8 else 1
        lines = []
        for small, same in ((2, 16), (4, 32)):
            now, line = 0, []
            for flag in flags:
                if flag & small:
                    now += data[at] if flag & same else -data[at]
                    at += 1
                elif not flag & same:
                    now += struct.unpack(">h", data[at:at + 2])[0]
                    at += 2
                line.append(now)
            lines.append(line)
        first = 0
        for end in ends:
            out.append([(lines[0][i], lines[1][i], flags[i] & 1) for i in range(first, end + 1)])
            first = end + 1
        return out

    @functools.lru_cache(maxsize=4096)
    def outline(self, c, steps=5):
        """The letter as closed lines, in parts of its size: each bend as `steps` short lines."""
        out = []
        for contour in self.points(self.chars[ord(c)]):
            whole = []  # with the points that the format leaves out: the middle between two that the line does not pass
            for i, (x, y, on) in enumerate(contour):
                p, q, was = contour[i - 1]
                if not on and not was:
                    whole.append(((p + x) / 2, (q + y) / 2, 1))
                whole.append((x, y, on))
            start = next((i for i, p in enumerate(whole) if p[2]), None)
            if start is None:
                continue
            whole = whole[start:] + whole[:start + 1]
            line = [whole[0][:2]]
            for i, (x, y, on) in enumerate(whole[1:], 1):
                if on:
                    if not whole[i - 1][2]:
                        (a, b), (u, v, _) = line[-1], whole[i - 1]
                        line += [((1 - t)**2 * a + 2 * t * (1 - t) * u + t * t * x, (1 - t)**2 * b + 2 * t * (1 - t) * v + t * t * y) for t in (k / steps for k in range(1, steps))]
                    line.append((x, y))
            out.append(tuple((x / self.em, y / self.em) for x, y in line[:-1]))
        return tuple(out)


def cut(face, letters, own_table):
    """(a typeface with only these letters, their widths in thousandths). The number of a shape is the place of its letter in `letters` and 1 more."""
    shapes = [0, *(face.chars[ord(c)] for c in letters)]
    for shape in shapes:  # grows while it runs: the parts of a shape, and their parts
        shapes += [part for part in dict.fromkeys(p for _, p, _ in face.parts(shape)) if part not in shapes]
    new = {}
    for i, shape in enumerate(shapes):
        new.setdefault(shape, i)
    glyf, places = b"", [0]
    for shape in shapes:
        data = bytearray(face.raw(shape))
        for spot, part, _ in face.parts(shape):
            data[spot:spot + 2] = struct.pack(">H", new[part])
        glyf += bytes(data) + b"\0" * (-len(data) % 4)
        places.append(len(glyf))
    n = len(shapes)
    head = bytearray(face.tables["head"])
    head[8:12], head[50:52] = b"\0\0\0\0", struct.pack(">h", 1)
    hhea, maxp = face.tables["hhea"][:34] + struct.pack(">H", n), face.tables["maxp"][:4] + struct.pack(">H", n) + face.tables["maxp"][6:]
    tables = {"glyf": glyf, "head": bytes(head), "hhea": hhea, "maxp": maxp, "loca": struct.pack(f">{n + 1}I", *places),
              "hmtx": b"".join(struct.pack(">Hh", face.wide(s), face.side(s)) for s in shapes)}
    tables |= {name: face.tables[name] for name in ("cvt", "fpgm", "prep") if name in face.tables}
    if own_table:
        pairs = sorted((ord(c), i) for i, c in enumerate(letters, 1)) + [(0xFFFF, 0)]
        power = 1 << (len(pairs).bit_length() - 1)
        lists = [[c for c, _ in pairs], [0], [c for c, _ in pairs], [(g - c) % 65536 if g else 1 for c, g in pairs], [0] * len(pairs)]
        body = struct.pack(">4H", 2 * len(pairs), 2 * power, len(pairs).bit_length() - 1, 2 * (len(pairs) - power)) + b"".join(struct.pack(f">{len(some)}H", *some) for some in lists)
        tables["cmap"] = struct.pack(">HHHHI", 0, 1, 3, 1, 12) + struct.pack(">HHH", 4, len(body) + 6, 0) + body
    count = len(tables)
    power = 1 << (count.bit_length() - 1)
    out, rows, at = b"", b"", 12 + 16 * count
    for name in sorted(tables, key=lambda t: t.ljust(4)):
        data = tables[name]
        rows += name.ljust(4).encode() + struct.pack(">III", total(data), at + len(out), len(data))
        out += data + b"\0" * (-len(data) % 4)
        if name == "head":
            here = at + len(out) - len(data) - -len(data) % 4 + 8
    whole = struct.pack(">IHHHH", 0x10000, count, 16 * power, count.bit_length() - 1, 16 * (count - power)) + rows + out
    whole = whole[:here] + struct.pack(">I", (0xB1B0AFBA - total(whole)) % 2**32) + whole[here + 4:]
    return whole, [round(1000 * face.wide(s) / face.em) for s in shapes[:len(letters) + 1]]


def objects(first, face, letters, name, named):
    """[(what stands in the object, its stream or none)] for a font of a PDF, whose first object gets the number `first`. `named`: with the table
    that says which letter each shape is, in the PDF and in the font; without it a person reads the sheet, and a copy of its text is nonsense."""
    data, wide = cut(face, letters, named)
    k = 1000 / face.em
    box = " ".join(f"{n * k:.0f}" for n in face.box)
    out = [
        (f"<< /Type /Font /Subtype /Type0 /BaseFont /{name} /Encoding /Identity-H /DescendantFonts [{first + 1} 0 R]" + (f" /ToUnicode {first + 4} 0 R" if named else "") + " >>", None),
        (f"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >>"
         f" /FontDescriptor {first + 2} 0 R /DW 500 /W [0 [{' '.join(map(str, wide))}]] /CIDToGIDMap /Identity >>", None),
        (f"<< /Type /FontDescriptor /FontName /{name} /Flags 4 /FontBBox [{box}] /ItalicAngle 0 /Ascent {face.high * k:.0f} /Descent {face.low * k:.0f} /CapHeight 700 /StemV 80"
         f" /FontFile2 {first + 3} 0 R >>", None),
        (f" /Length1 {len(data)}", data)]
    if named:
        pairs = [f"<{i:04X}> <{ord(c):04X}>" for i, c in enumerate(letters, 1)]
        rows = " ".join(f"{len(some)} beginbfchar {' '.join(some)} endbfchar" for some in (pairs[i:i + 100] for i in range(0, len(pairs), 100)))
        out.append(("", f"/CIDInit /ProcSet findresource begin 12 dict begin {CMAP} {rows} endcmap end end".encode()))
    return out
