"""The fonts of the sign tests (#301): where each one comes from, its sum, and the outlines of its letters (FONTS.md says why these).

The files are not kept here. A run downloads each one once from one commit of its public repository into target/, and takes it only with
the right SHA-256. The outlines are read after the OpenType specification (https://learn.microsoft.com/typography/opentype/spec/): the
tables cmap (formats 4 and 12), glyf, loca, hmtx, head. Original code, no packages.
"""

import functools
import hashlib
import pathlib
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from download import download  # noqa: E402

GOOGLE = "https://raw.githubusercontent.com/google/fonts/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/"
ROUTED = "https://raw.githubusercontent.com/dse/routed-gothic/365e340d64c55cb7c57940744773e6c833e3efd9/dist/ttf/"
MOST = 4 * 1024 * 1024
# The short name of a font: (what kind it is, its address, its SHA-256).
FONTS = {
    "stencil-round": ("rounded letters of a lettering stencil, one stroke wide", ROUTED + "routed-gothic.ttf", 
     "11f90db97172043a955522b83a96ca7e459f490623da39e102f03ba0142a098e"),
    "stencil-slanted": ("the same, slanted", ROUTED + "routed-gothic-italic.ttf", 
     "3fa6c2a2565db099a452dbf4fb7de50318131b0d1255c2a7290f4dfcd86d8be8"),
    "stencil-narrow": ("the same, narrow", ROUTED + "routed-gothic-narrow.ttf", 
     "0d44ecba5e4d238626f2f936f73e2cfd0c99444c3ac1ae633c936ae754349493"),
    "mono": ("monospace", GOOGLE + "sharetechmono/ShareTechMono-Regular.ttf", 
     "9ceab1f87414829af259c0f537573ae03ef7dd3147c0b27a36a1a0beb6732677"),
    "geometric": ("geometric sans", GOOGLE + "poiretone/PoiretOne-Regular.ttf", 
     "457f2d03263f58e5a6dbcc1b607b10dff6581e7cf9c4ebdf330ec3e6772a3558"),
    "narrow": ("narrow sans", GOOGLE + "ptsansnarrow/PT_Sans-Narrow-Web-Regular.ttf", 
     "4102edda03059163771869d258df54ac8563c408fa6e9ef75b2ddc85eabea6f4"),
    "serif": ("serif", GOOGLE + "ptserif/PT_Serif-Web-Regular.ttf", 
     "a4951fade06ff8f09b7673aa81ffb65a8cd409e24d3289a6dc670bc4dda2557a"),
    "typewriter": ("typewriter", GOOGLE + "courierprime/CourierPrime-Regular.ttf", 
     "72f793376f8e2841656bf21d77a5de010f2929bd6956a22ee848ad0c7eb978af"),
    "stencil-cut": ("a stencil with bridges", GOOGLE + "allertastencil/AllertaStencil-Regular.ttf", 
     "8c504d1be20768941ab04251a389ad82d5782d647fa1c4029c811dc5bc2abd59"),
    "hand-1": ("looks like lettering by hand", GOOGLE + "architectsdaughter/ArchitectsDaughter-Regular.ttf", 
     "6159718a08898e34bc1cb7354086141a5f9a70b73e54dbec27ead0d59a697359"),
    "hand-2": ("looks like lettering by hand", GOOGLE + "patrickhand/PatrickHand-Regular.ttf", 
     "0f173b3e6cb6d1af25babf7f0057c5ac4ee11f9992b0469bb817e967ef4ad0fc"),
    "signs": ("has signs of GD&T", GOOGLE + "notosanssymbols/NotoSansSymbols%5Bwght%5D.ttf", 
     "f7e7e04b4a24b6c78893d50cbfd2b2f6cae49617ab047bfef668d252adb128f7"),
    "signs-2": ("has signs of GD&T", GOOGLE + "notosansmath/NotoSansMath-Regular.ttf", 
     "3f495fe933c06786e4d5f6d86b8ee70b6753a68ee3b9d87528726de0f6e2c47d"),
    "signs-3": ("has signs of GD&T", GOOGLE + "notosanssymbols2/NotoSansSymbols2-Regular.ttf", 
     "7d5fb73b7ca67a6798101741f5d280a3d016a56a197afcd4199dbb57b4b82a21"),
    "plain": ("plain sans", "https://raw.githubusercontent.com/googlefonts/Arimo/22e482e2ce0ebb2e6f88ba49d029d60f558d5d67/fonts/ttf/Arimo-Regular.ttf", 
     "41b22bc8f0b51f932825d37bc55b5eb6ba67dfe599a626e4aff2b43b624f9f8c"),
}
# Only for whole dimension texts (text_fuzz.py): they differ much from those above. The tests of signs have no cases for them.
MORE = {
    "narrow-2": ("very narrow sans", GOOGLE + "sairaextracondensed/SairaExtraCondensed-Regular.ttf",
     "5e9260f29b5ebaa3230df0937783a1b980d8f285fb4e982bd72e559ce990ec61"),
    "typewriter-2": ("typewriter with thin strokes", GOOGLE + "cutivemono/CutiveMono-Regular.ttf",
     "96a36a00079058684982f61ee334323f8b501d7b68dcecd6049a4f9177e3a62c"),
    "stencil-cut-2": ("a stencil with bridges and serifs", GOOGLE + "stardosstencil/StardosStencil-Regular.ttf",
     "208b13d15387c282a1c0c439a8e4c38809243d15c361b31da440b25a7e4f39ae"),
    "slanted": ("slanted sans", GOOGLE + "barlow/Barlow-Italic.ttf",
     "70cf45c354af39e55082fd506e748cc6a0a1812949875f99ded3f76bf691e4ca"),
    "hand-3": ("lettering by hand with a thick pen", GOOGLE + "gochihand/GochiHand-Regular.ttf",
     "c46b029ab4846b2935e301af0b2cf85a1d74d2858e6a33636a3e64cf3cc4696b"),
    "mono-dot": ("monospace, its 0 has a dot inside", GOOGLE + "ibmplexmono/IBMPlexMono-Regular.ttf",
     "6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46"),
}


def fetched(name, folder=ROOT / "target/sign-fonts"):
    """The bytes of a font, from the folder or once from the net, only with the right sum."""
    _, url, expected = (FONTS | MORE)[name]
    file = folder / f"{name}.ttf"
    if not file.exists():
        folder.mkdir(parents=True, exist_ok=True)
        data = download(url, MOST)
        if expected and hashlib.sha256(data).hexdigest() != expected:
            sys.exit(f"{url}: not the file that this test expects (SHA-256)")
        file.write_bytes(data)
    data = file.read_bytes()
    if expected and hashlib.sha256(data).hexdigest() != expected:
        sys.exit(f"{file.name} is not the file that this test expects (SHA-256); delete it")
    return data


class Font:
    def __init__(self, name):
        self.name, self.data = name, fetched(name)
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


def fetch():
    """Each font into its folder, for the CI before the tests begin. A download that fails says which one and ends the job: no test runs without its font."""
    for name, (_, url, _) in (FONTS | MORE).items():
        try:
            fetched(name)
        except Exception as fault:  # the net, the server, or a file that is too long
            sys.exit(f"::error::the font {name} was not fetched: {url}: {fault}")
    print(f"{len(FONTS | MORE)} fonts are there, each with the sum that the tests expect")


if __name__ == "__main__" and sys.argv[1:] == ["--fetch"]:
    fetch()
elif __name__ == "__main__":  # the sums, and which signs each font has
    for name in FONTS | MORE:
        data = fetched(name)
        one = font(name)
        there = "".join(c for c in "Ø⌀°±×⌴⌵↧□⏤⏥○⌭⌒⌓∠⟂⊥∥⌖◎⌯↗⌰⌱⌲⌳⌮ⓂⓁⓈⒺⒻⓅⓉⓊ′″℄▽∅" if one.has(c))
        print(name, hashlib.sha256(data).hexdigest(), there)
