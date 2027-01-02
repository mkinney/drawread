"""The fonts of the sign tests (#301): the file of each one, its sum, and the outlines of its letters.

The files are in tests/fonts, each with its licence; FONTS.md there says where each one comes from and why these. A run takes a file only with
the right SHA-256. The outlines are read after the OpenType specification (https://learn.microsoft.com/typography/opentype/spec/): the
tables cmap (formats 4 and 12), glyf, loca, hmtx, head. Original code, no packages.
"""

import functools
import hashlib
import pathlib
import struct
import sys

FOLDER = pathlib.Path(__file__).resolve().parents[1] / "fonts"
# The short name of a font: (what kind it is, its file in tests/fonts, its SHA-256).
FONTS = {
    "stencil-round": ("rounded letters of a lettering stencil, one stroke wide", "RoutedGothic.ttf",
     "11f90db97172043a955522b83a96ca7e459f490623da39e102f03ba0142a098e"),
    "stencil-slanted": ("the same, slanted", "RoutedGothic-Italic.ttf",
     "3fa6c2a2565db099a452dbf4fb7de50318131b0d1255c2a7290f4dfcd86d8be8"),
    "stencil-narrow": ("the same, narrow", "RoutedGothic-Narrow.ttf",
     "0d44ecba5e4d238626f2f936f73e2cfd0c99444c3ac1ae633c936ae754349493"),
    "mono": ("monospace", "ShareTechMono.ttf",
     "9ceab1f87414829af259c0f537573ae03ef7dd3147c0b27a36a1a0beb6732677"),
    "geometric": ("geometric sans", "PoiretOne.ttf",
     "457f2d03263f58e5a6dbcc1b607b10dff6581e7cf9c4ebdf330ec3e6772a3558"),
    "narrow": ("narrow sans", "PTSansNarrow.ttf",
     "4102edda03059163771869d258df54ac8563c408fa6e9ef75b2ddc85eabea6f4"),
    "serif": ("serif", "PTSerif.ttf",
     "a4951fade06ff8f09b7673aa81ffb65a8cd409e24d3289a6dc670bc4dda2557a"),
    "typewriter": ("typewriter", "CourierPrime.ttf",
     "72f793376f8e2841656bf21d77a5de010f2929bd6956a22ee848ad0c7eb978af"),
    "stencil-cut": ("a stencil with bridges", "AllertaStencil.ttf",
     "8c504d1be20768941ab04251a389ad82d5782d647fa1c4029c811dc5bc2abd59"),
    "hand-1": ("looks like lettering by hand", "ArchitectsDaughter.ttf",
     "6159718a08898e34bc1cb7354086141a5f9a70b73e54dbec27ead0d59a697359"),
    "hand-2": ("looks like lettering by hand", "PatrickHand.ttf",
     "0f173b3e6cb6d1af25babf7f0057c5ac4ee11f9992b0469bb817e967ef4ad0fc"),
    "signs": ("has signs of GD&T", "NotoSansSymbols.ttf",
     "f7e7e04b4a24b6c78893d50cbfd2b2f6cae49617ab047bfef668d252adb128f7"),
    "signs-2": ("has signs of GD&T", "NotoSansMath.ttf",
     "3f495fe933c06786e4d5f6d86b8ee70b6753a68ee3b9d87528726de0f6e2c47d"),
    "signs-3": ("has signs of GD&T", "NotoSansSymbols2.ttf",
     "7d5fb73b7ca67a6798101741f5d280a3d016a56a197afcd4199dbb57b4b82a21"),
    "plain": ("plain sans", "Arimo-Regular.ttf",
     "41b22bc8f0b51f932825d37bc55b5eb6ba67dfe599a626e4aff2b43b624f9f8c"),
}
# Only for whole dimension texts (text_fuzz.py): they differ much from those above. The tests of signs have no cases for them.
MORE = {
    "narrow-2": ("very narrow sans", "SairaExtraCondensed.ttf",
     "5e9260f29b5ebaa3230df0937783a1b980d8f285fb4e982bd72e559ce990ec61"),
    "typewriter-2": ("typewriter with thin strokes", "CutiveMono.ttf",
     "96a36a00079058684982f61ee334323f8b501d7b68dcecd6049a4f9177e3a62c"),
    "stencil-cut-2": ("a stencil with bridges and serifs", "StardosStencil.ttf",
     "208b13d15387c282a1c0c439a8e4c38809243d15c361b31da440b25a7e4f39ae"),
    "slanted": ("slanted sans", "Barlow-Italic.ttf",
     "70cf45c354af39e55082fd506e748cc6a0a1812949875f99ded3f76bf691e4ca"),
    "hand-3": ("lettering by hand with a thick pen", "GochiHand.ttf",
     "c46b029ab4846b2935e301af0b2cf85a1d74d2858e6a33636a3e64cf3cc4696b"),
    "mono-dot": ("monospace, its 0 has a dot inside", "IBMPlexMono.ttf",
     "6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46"),
}
# Only for the fonts of CAD drawings (tests/cad, tests/judge/cadfonts.py): no other test draws with them, and none of them teaches.
DRAWINGS = {
    "simplex": ("one line for each stroke", "HersheySimplex.jhf",
     "8718fb129c0f6bce89c84fe41bc467e39534d215a6f7c3220cc5789a8a7d8618"),
    "duplex": ("two lines side by side", "HersheyDuplex.jhf",
     "c56497b162a3831f0da2e189ada4a7335ce81b1c3c1cf380b2ced04287313d2e"),
    "times": ("serif", "Tinos.ttf",
     "efd3b0925c942f37d9a1415aebce703f70d96704113db4d0bdf3b964ab4ed1d0"),
    "times-italic": ("the same, italic", "Tinos-Italic.ttf",
     "1d1639f954a554e24d9026f171c47192c9ddfc9cb4ac04423080a7f50da226eb"),
    "baskerville": ("wide serif", "LibreBaskerville.ttf",
     "05a95421961341c5b2556285e8415df9db27dab4f4abe22b446b3c6a8b916c5d"),
    "baskerville-italic": ("the same, italic", "LibreBaskerville-Italic.ttf",
     "223959683dc73ec4437bd61fabaa4b3f22209e22855ffd3aee36ba61a5116e97"),
    "letter-gothic": ("thin, all letters equally wide", "Lekton.ttf",
     "ccbb465d255a4bd0242af595d5f5410e635bd0dbf2f4b612b390e508a93d7a3a"),
    "playbill": ("heavy slab for titles", "Smokum.ttf",
     "dfb06e95e7b99724e2e508979bdd679c2a1a9c8413c7f6961656097fd38c9a63"),
}


def kept(name):
    """The bytes of a font, only with the right sum."""
    _, file, expected = (FONTS | MORE | DRAWINGS)[name]
    try:
        data = (FOLDER / file).read_bytes()
    except OSError as fault:
        sys.exit(f"tests/fonts/{file}: the font {name} cannot be read: {fault.strerror}")
    if hashlib.sha256(data).hexdigest() != expected:
        sys.exit(f"tests/fonts/{file} is not the file that this test expects (SHA-256)")
    return data


class Font:
    def __init__(self, name, data=None):
        """`data`: the bytes of a font that is not one of tests/fonts."""
        self.name, self.data = name, kept(name) if data is None else data
        n = struct.unpack_from(">H", self.data, 4)[0]
        self.tables = {}
        for i in range(n):
            tag, _, at, long = struct.unpack_from(">4sIII", self.data, 12 + 16 * i)
            self.tables[tag.decode("latin-1")] = at, long
        head, hhea = self.tables["head"][0], self.tables["hhea"][0]
        self.em = struct.unpack_from(">H", self.data, head + 18)[0]
        self.long_places = struct.unpack_from(">h", self.data, head + 50)[0]
        self.wides = struct.unpack_from(">H", self.data, hhea + 34)[0]
        self.shapes = self.letters()

    def letters(self):
        """Which letter has which shape."""
        base = self.tables["cmap"][0]
        out = {}
        for i in range(struct.unpack_from(">H", self.data, base + 2)[0]):
            at = base + struct.unpack_from(">HHI", self.data, base + 4 + 8 * i)[2]
            form = struct.unpack_from(">H", self.data, at)[0]
            if form == 4:
                n = struct.unpack_from(">H", self.data, at + 6)[0] // 2
                ends, starts, steps, places = (struct.unpack_from(f">{n}H", self.data, at + 14 + k * 2 * n + (2 if k else 0)) for k in range(4))
                for k in range(n):
                    for c in range(starts[k], min(ends[k], 0xFFFE) + 1):
                        if places[k]:
                            here = at + 16 + 6 * n + 2 * k + places[k] + 2 * (c - starts[k])
                            g = struct.unpack_from(">H", self.data, here)[0]
                            g = (g + steps[k]) % 65536 if g else 0
                        else:
                            g = (c + steps[k]) % 65536
                        if g:
                            out.setdefault(c, g)
            elif form == 12:
                for k in range(struct.unpack_from(">I", self.data, at + 12)[0]):
                    a, b, g = struct.unpack_from(">III", self.data, at + 16 + 12 * k)
                    out.update({c: g + c - a for c in range(a, b + 1)})
        return out

    def has(self, letter):
        return ord(letter) in self.shapes

    def wide(self, letter):
        """How far the next letter stands, in em."""
        g = min(self.shapes[ord(letter)], self.wides - 1)
        return struct.unpack_from(">H", self.data, self.tables["hmtx"][0] + 4 * g)[0] / self.em

    def glyph(self, g, deep=0):
        """The contours of a shape: lists of (x, y, is it on the line)."""
        loca, glyf = self.tables["loca"][0], self.tables["glyf"][0]
        a, b = struct.unpack_from(">II", self.data, loca + 4 * g) if self.long_places else (2 * v for v in struct.unpack_from(">HH", self.data, loca + 2 * g))
        if a == b or deep > 5:
            return []
        at = glyf + a
        n = struct.unpack_from(">h", self.data, at)[0]
        return self.simple(at + 10, n) if n >= 0 else self.joined(at + 10, deep)

    def simple(self, at, n):
        ends = struct.unpack_from(f">{n}H", self.data, at)
        at += 2 * n
        at += 2 + struct.unpack_from(">H", self.data, at)[0]
        count, flags = (ends[-1] + 1 if n else 0), []
        while len(flags) < count:
            f = self.data[at]
            at += 1
            flags.append(f)
            if f & 8:
                flags += [f] * self.data[at]
                at += 1
        lines = []
        for short, same in ((2, 16), (4, 32)):
            v, line = 0, []
            for f in flags:
                if f & short:
                    v += self.data[at] if f & same else -self.data[at]
                    at += 1
                elif not f & same:
                    v += struct.unpack_from(">h", self.data, at)[0]
                    at += 2
                line.append(v)
            lines.append(line)
        points = [(x, y, bool(f & 1)) for x, y, f in zip(*lines, flags)]
        return [points[a:b + 1] for a, b in zip([0, *(e + 1 for e in ends)], ends)]

    def joined(self, at, deep):
        out, more = [], True
        while more:
            flags, g = struct.unpack_from(">HH", self.data, at)
            at += 4
            dx, dy = struct.unpack_from(">hh" if flags & 1 else ">bb", self.data, at)
            at += 4 if flags & 1 else 2
            a, b, c, d = 1.0, 0.0, 0.0, 1.0
            many = 1 if flags & 8 else 2 if flags & 0x40 else 4 if flags & 0x80 else 0
            some = [v / 16384 for v in struct.unpack_from(f">{many}h", self.data, at)]
            at += 2 * many
            if many == 1:
                a = d = some[0]
            elif many == 2:
                a, d = some
            elif many == 4:
                a, b, c, d = some
            out += [[(a * x + c * y + dx, b * x + d * y + dy, on) for x, y, on in line] for line in self.glyph(g, deep + 1)]
            more = flags & 0x20
        return out

    @functools.lru_cache(maxsize=2048)
    def outline(self, letter):
        """The filled outline of a letter as polygons, in em, y up."""
        return tuple(tuple((x / self.em, y / self.em) for x, y in polygon(c)) for c in self.glyph(self.shapes[ord(letter)]) if len(c) > 2)

    @functools.cached_property
    def cap(self):
        """How high a capital H is, in em; a font of signs without one: 0.72."""
        return max(y for c in self.outline("H") for _, y in c) if self.has("H") else 0.72


def polygon(line, steps=6):
    """The curves of a contour as short straight lines. Between two points beside the line there is one on it."""
    full = []
    for i, (x, y, on) in enumerate(line):
        px, py, before = line[i - 1]
        if not on and not before:
            full.append(((x + px) / 2, (y + py) / 2, True))
        full.append((x, y, on))
    first = next(i for i, p in enumerate(full) if p[2])
    full = full[first:] + full[:first + 1]
    out = [full[0][:2]]
    for i in range(1, len(full)):
        x, y, on = full[i]
        if on:
            if full[i - 1][2]:
                out.append((x, y))
            continue
        (a, b), (u, v) = out[-1], full[i + 1][:2]
        out += [((1 - t) ** 2 * a + 2 * t * (1 - t) * x + t * t * u, (1 - t) ** 2 * b + 2 * t * (1 - t) * y + t * t * v) for t in (k / steps for k in range(1, steps + 1))]
    return out


@functools.lru_cache(maxsize=32)
def font(name):
    return Font(name)


def check():
    """Looks at each font before the tests begin: no test runs without its font."""
    for name in FONTS | MORE | DRAWINGS:
        kept(name)
    print(f"{len(FONTS | MORE | DRAWINGS)} fonts are there, each with the sum that the tests expect")


if __name__ == "__main__" and sys.argv[1:] == ["--check"]:
    check()
elif __name__ == "__main__":  # the sums, and which signs each font has
    for name in FONTS | MORE:
        data = kept(name)
        one = font(name)
        there = "".join(c for c in "Ø⌀°±×⌴⌵↧□⏤⏥○⌭⌒⌓∠⟂⊥∥⌖◎⌯↗⌰⌱⌲⌳⌮ⓂⓁⓈⒺⒻⓅⓉⓊ′″℄▽∅" if one.has(c))
        print(name, hashlib.sha256(data).hexdigest(), there)
