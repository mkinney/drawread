"""A TrueType font of the letters in letters.py, and its objects in a PDF (#266): with the table that says which letter each shape is, or
without it, as programs leave it out that cut a font down to what a sheet needs. Then a person reads the sheet, and a copy of its text is
nonsense. Written after the OpenType specification (https://learn.microsoft.com/typography/opentype/spec/) and ISO 32000-1, 9.7 and 9.10.
Original code, no packages.
"""

import struct

from letters import ALL, shapes, strokes

EM = 1000
FIRST = 3  # the shapes before the first letter: none, and two empty ones
HIGH, LOW = 900, -200


def code(c):
    """The number of the shape of a letter."""
    return 2 if c == " " else FIRST + ALL.index(c)


def outline(contours):
    """One shape of the table `glyf`: each corner is a point on the line, and each step has two bytes."""
    if not contours:
        return b"", (0, 0, 0, 0)
    contours = [[(round(x * EM), round(y * EM)) for x, y in c] for c in contours]
    points = [p for c in contours for p in c]
    xs, ys = zip(*points)
    box = min(xs), min(ys), max(xs), max(ys)
    ends, n = [], -1
    for c in contours:
        n += len(c)
        ends.append(n)
    steps = [struct.pack(f">{len(points)}h", *(b - a for a, b in zip((0, *line), line))) for line in (xs, ys)]
    data = struct.pack(">h4h", len(contours), *box) + struct.pack(f">{len(ends)}HH", *ends, 0) + b"\1" * len(points) + b"".join(steps)
    return data + b"\0" * (-len(data) % 4), box


def letters_of(chars):
    """The table `cmap`: which letter has which shape, format 4 for Windows, each letter a piece of its own."""
    pairs = sorted((ord(c), code(c)) for c in chars) + [(0xFFFF, 0)]
    n = len(pairs)
    power = 1 << (n.bit_length() - 1)
    lists = [[c for c, _ in pairs], [0], [c for c, _ in pairs], [(g - c) % 65536 if g else 1 for c, g in pairs], [0] * n]
    body = struct.pack(">4H", 2 * n, 2 * power, n.bit_length() - 1, 2 * (n - power)) + b"".join(struct.pack(f">{len(some)}H", *some) for some in lists)
    return struct.pack(">HHHHI", 0, 1, 3, 1, 12) + struct.pack(">HHH", 4, len(body) + 6, 0) + body


def total(data):
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) % 2**32


def font(hand, pen, own_table):
    """(the bytes of the font, how wide each shape is). `own_table`: does the font itself say which letter each shape is?"""
    drawn = [((), 0.5), ((), 0.5), ((), strokes(" ", hand)[0]), *((shapes(c, hand, pen), strokes(c, hand)[0]) for c in ALL)]
    wide = [round(w * EM) for _, w in drawn]
    glyphs = [outline(c) for c, _ in drawn]
    places = [0]
    for data, _ in glyphs:
        places.append(places[-1] + len(data))
    boxes = [box for data, box in glyphs if data]
    box = min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes)
    corners = max(sum(map(len, c)) for c, _ in drawn if c)
    tables = {
        "glyf": b"".join(data for data, _ in glyphs),
        # Version, revision, no sum yet, the magic number, flags, the em, two dates of 0, the box, style, smallest size, direction, long places.
        "head": struct.pack(">IIIIHHqq4hHHhhh", 0x10000, 0x10000, 0, 0x5F0F3CF5, 3, EM, 0, 0, *box, 0, 6, 2, 1, 0),
        "hhea": struct.pack(">I3hH11hH", 0x10000, HIGH, LOW, 0, max(wide), box[0], 0, box[2], 1, 0, 0, 0, 0, 0, 0, 0, len(wide)),
        "hmtx": b"".join(struct.pack(">Hh", w, b[0]) for w, (_, b) in zip(wide, glyphs)),
        "loca": struct.pack(f">{len(places)}I", *places),
        "maxp": struct.pack(">I14H", 0x10000, len(wide), corners, max(len(c) for c, _ in drawn), 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0),
    }
    if own_table:
        tables["cmap"] = letters_of(" " + "".join(ALL))
    n = len(tables)
    power = 1 << (n.bit_length() - 1)
    head = struct.pack(">IHHHH", 0x10000, n, 16 * power, n.bit_length() - 1, 16 * (n - power))
    rows, body, at = b"", b"", 12 + 16 * n
    for name in sorted(tables):
        data = tables[name]
        rows += name.encode() + struct.pack(">III", total(data), at + len(body), len(data))
        body += data + b"\0" * (-len(data) % 4)
    whole = head + rows + body
    here = at + sum(len(tables[t]) + -len(tables[t]) % 4 for t in sorted(tables) if t < "head") + 8
    return whole[:here] + struct.pack(">I", (0xB1B0AFBA - total(whole)) % 2**32) + whole[here + 4:], wide


def table_of(chars):
    """The table of the PDF that says which letter each shape is."""
    rows = "\n".join(f"<{code(c):04X}> <{ord(c):04X}>" for c in chars)
    return ("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n"
            "/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n"
            f"{len(chars)} beginbfchar\n{rows}\nendbfchar\nendcmap\nCMapName currentdict /CMap defineresource pop\nend\nend")


def objects(first, hand, pen, named, own_table):
    """The objects of the PDF for this font, the first of which gets the number `first`. `named`: has the PDF a table of the letters?"""
    data, wide = font(hand, pen, own_table)
    hexed = data.hex().upper() + ">"
    name = "/MADEUP+MadeUpLetters"
    out = [
        f"<< /Type /Font /Subtype /Type0 /BaseFont {name} /Encoding /Identity-H /DescendantFonts [{first + 1} 0 R]" + (f" /ToUnicode {first + 4} 0 R" if named else "") + " >>",
        f"<< /Type /Font /Subtype /CIDFontType2 /BaseFont {name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >>"
        f" /FontDescriptor {first + 2} 0 R /DW 500 /W [0 [{' '.join(map(str, wide))}]] /CIDToGIDMap /Identity >>",
        f"<< /Type /FontDescriptor /FontName {name} /Flags 4 /FontBBox [-200 {LOW} {EM} {HIGH}] /ItalicAngle 0 /Ascent {HIGH} /Descent {LOW} /CapHeight 720 /StemV 80 /FontFile2 {first + 3} 0 R >>",
        f"<< /Length {len(hexed)} /Length1 {len(data)} /Filter /ASCIIHexDecode >>\nstream\n{hexed}\nendstream",
    ]
    if named:
        said = table_of(" " + "".join(ALL))
        out.append(f"<< /Length {len(said)} >>\nstream\n{said}\nendstream")
    return out
