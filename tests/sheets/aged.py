"""An old sheet as a scanner or a copier sees it (#266): the made-up sheet by hand is painted, then its ink runs, thin lines break, the paper gets
yellow and dirty, and it is copied, or it is a blueprint. Each trouble is a switch in styles.py. The picture has 256 colours, one byte for
each dot, and is not packed, so that each computer writes the same bytes. All of it is arithmetic on chance. Original code, no packages.
"""

import functools
import math

import raster
import wear
from paper import apart
from styles import Luck

TILE = 256
TROUBLES = ("yellow", "uneven", "ran", "faint", "dust", "creases", "torn", "stains", "back", "atop", "bent", "hard", "copies", "blue")
INK = 105  # from here on a dot belongs to a line, also to a thin one
KEPT = 0.92  # so much of the ink of a size is there at least
PEPPER = [int((n - 128) * 0.42) for n in range(256)]
LEVELS = 200  # of the 256 colours: from the darkest ink to white; the others are for a stamp or a pencil


@functools.lru_cache(maxsize=16)
def clouds(words, cell):
    """Smooth chance, 0 to 255, that can be laid side by side: TILE rows of TILE; its spots are about `cell` dots wide."""
    n = TILE // cell
    some = raster.chance(f"clouds/{words}/{cell}", n * n)
    ease = [(1 - math.cos(math.pi * i / cell)) / 2 for i in range(cell)]
    across = [[some[j * n + i] + (some[j * n + (i + 1) % n] - some[j * n + i]) * t for i in range(n) for t in ease] for j in range(n)]
    rows = []
    for j in range(n):
        low, high = across[j], across[(j + 1) % n]
        rows += [[a + (b - a) * t for a, b in zip(low, high)] for t in ease]
    return rows


def grain(words, parts):
    """Rows of noise as bytes around 128, from clouds of some sizes: `parts`: (size of the spots, how much of it)."""
    layers = [(clouds(f"{words}/{i}", cell), much) for i, (cell, much) in enumerate(parts)]
    return [bytes(max(0, min(255, int(128 + sum((row[x] - 128) * much for row, much in zip(rows, [m for _, m in layers]))))) for x in range(TILE))
            for rows in zip(*(layer for layer, _ in layers))]


def laid(rows, y, wide, shift):
    """The row of a pattern, as wide as the picture."""
    return ((rows[y % TILE] * (wide // TILE + 2))[shift:])[:wide]


class Place:
    """From a place of the labels to a dot: the sheet curves a little on the glass, then it is turned and as large as the scanner makes it."""

    def __init__(self, s, dots, wide, high, luck):
        look, turn = s.look, math.radians(s.look["tilt"])
        self.page = s.width, s.height
        self.bend = [round(look["bent"] * luck.between(0.5, 1) * luck.pick([1, -1]), 2) for _ in range(2)]
        a, b, c, d = dots * math.cos(turn), dots * math.sin(turn), -dots * math.sin(turn), dots * math.cos(turn)
        self.matrix = [a, b, c, d, wide / 2 - a * s.width / 2 - c * s.height / 2, high / 2 - b * s.width / 2 - d * s.height / 2]

    def __call__(self, p):
        (x, y), (w, h), (a, b, c, d, e, f) = p, self.page, self.matrix
        x, y = x + self.bend[0] * math.sin(math.pi * y / h), y + self.bend[1] * math.sin(math.pi * x / w)
        return a * x + c * y + e, b * x + d * y + f


def paint(picture, out, on, height, dots, fat=0.0, thin=1.0, move=(0, 0)):
    """The commands of a sheet; `fat`: how much wider ink gets, in points; `thin`: how dark a thin line still is."""
    lead = lambda p: on((p[0] + move[0], height - p[1] - move[1]))
    for dark, width, runs in raster.commands(out):
        if width is None:
            picture.fill([[lead(p) for p in run] for run in runs], dark, 3)
            continue
        half, dark = max(0.45, (width + fat) * dots / 2), dark * (thin if width < 0.85 else 1)
        for run in runs:
            for p, q in zip(run, run[1:]):
                n = max(1, int(math.dist(p, q) / 40))  # a long line has to follow the curve of the sheet
                ends = [lead((p[0] + (q[0] - p[0]) * i / n, p[1] + (q[1] - p[1]) * i / n)) for i in range(n + 1)]
                for a, b in zip(ends, ends[1:]):
                    picture.stroke(a, b, half, dark)
    return picture


def specks(picture, much, dots, luck):
    """Dust, crumbs and hairs."""
    wide, high = picture.wide, picture.high
    for _ in range(int(much * wide * high / dots**2 / 2400)):
        x, y, r = luck.between(0, wide), luck.between(0, high), 0.35 + 0.9 * luck.chance.random()**3 * dots
        picture.stroke((x, y), (x + luck.between(-r, r), y + luck.between(-r, r)), r / 2, luck.between(0.45, 1))
    for _ in range(int(much * luck.between(0, 6))):
        x, y, way = luck.between(0, wide), luck.between(0, high), luck.between(0, 6.28)
        for _ in range(int(luck.between(4, 12))):
            u, v = x + 2 * dots * math.cos(way), y + 2 * dots * math.sin(way)
            picture.stroke((x, y), (u, v), 0.4, 0.6)
            x, y, way = u, v, way + luck.between(-0.5, 0.5)


def worn(rows, look, words, wide, holes=True):
    """The ink after it ran and dried: ragged edges, lines that break where it was thin, and small holes in what is black."""
    rough = grain(f"{words}/rough", ((2, 0.55 + 0.3 * look["ran"]), (4, 0.35), (32, 0.5 * look["faint"])))
    limit, steep = 118 + 34 * look["faint"] - 22 * look["ran"], 2.2 if not look["hard"] else 3.4
    # The sum of ink and noise, from 0 to 510, to how dark a dot is. Where there was no ink, noise makes none.
    table = [max(0, min(255, int((n - 128 - limit) * steep + 128))) for n in range(511)]
    pins = grain(f"{words}/pins", ((2, 0.8), (4, 0.4))) if holes else None
    shift = Luck(f"{words}/shift").pick(range(TILE))
    out = []
    for y, row in enumerate(rows):
        if not any(row):
            out.append(row)
            continue
        now = [table[n + m] if n else 0 for n, m in zip(row, laid(rough, y, wide, shift))]
        if pins:
            now = [0 if m > 213 and n else n for n, m in zip(now, laid(pins, y, wide, shift + 50))]
        out.append(bytes(now))
    return out


def copied(rows, words, wide):
    """One more copy: each dot is mixed with those beside it, and is black or not again. Fine gaps close and fine lines go."""
    rough, shift = grain(f"{words}/copy", ((2, 0.45), (4, 0.3))), Luck(f"{words}/shift").pick(range(TILE))
    table = [max(0, min(255, int((n / 6 - 62) * 3))) for n in range(6 * 256 + 6 * 256)]
    empty, out = bytes(wide), []
    for y, row in enumerate(rows):
        up, low = rows[y - 1] if y else empty, rows[y + 1] if y + 1 < len(rows) else empty
        if not (any(row) or any(up) or any(low)):
            out.append(empty)
            continue
        noise = laid(rough, y, wide, shift)
        some = (a + b + 2 * c + d + e for a, b, c, d, e in zip(up, low, row, b"\0" + bytes(row[:-1]), bytes(row[1:]) + b"\0"))
        out.append(bytes(table[max(0, n + 2 * m - 256)] if n else 0 for n, m in zip(some, noise)))
    return out


def colours(look, tint):
    """The 256 colours: LEVELS from dark to light, then 7 strengths of the stamp or pencil on 8 kinds of ground."""
    def ground(t):
        if look["blue"]:
            stops = (0, (0.05, 0.1, 0.27)), (0.3, (0.12, 0.25, 0.52)), (0.6, (0.42, 0.55, 0.76)), (1, (0.93, 0.95, 0.96))
            (p, a), (q, b) = next((u, v) for u, v in zip(stops, stops[1:]) if t <= v[0])
            return tuple(m + (n - m) * (t - p) / (q - p) for m, n in zip(a, b))
        return t**(1 - 0.3 * look["yellow"]), t**(1 + 0.12 * look["yellow"]), t**(1 + 0.95 * look["yellow"])
    out = [ground(i / (LEVELS - 1)) for i in range(LEVELS)]
    for strength in range(1, 8):
        for light in range(8):
            base, much = ground(light / 7), strength / 7 * 0.85
            out.append(tuple(b * (1 - much) + b * c * much * 0.9 + 0.1 * c * much for b, c in zip(base, tint)))
    return "".join(f"{round(255 * max(0, min(1, n))):02x}" for colour in out for n in colour)


def lights(look, page, luck):
    """How light the paper is at each place, as a coarse net: darker to one side, to the edges, and in clouds."""
    columns, rows, much = 14, 11, look["uneven"]
    way, fall, edge, cloud = luck.between(0, 6.28), 15 * much, luck.between(4, 26) * much, (22 if look["blue"] else 11) * much
    net = []
    for j in range(rows + 1):
        for i in range(columns + 1):
            u, v = 2 * i / columns - 1, 2 * j / rows - 1
            net.append(-fall * (u * math.cos(way) + v * math.sin(way)) - edge * max(abs(u), abs(v))**4 + luck.between(-cloud, cloud))
    return columns, rows, net


def light_row(net, y, wide, high):
    columns, rows, values = net
    v = y / high * rows
    j = min(rows - 1, int(v))
    line = [values[j * (columns + 1) + i] + (values[(j + 1) * (columns + 1) + i] - values[j * (columns + 1) + i]) * (v - j) for i in range(columns + 1)]
    step = wide / columns
    return [int(line[i] + (line[i + 1] - line[i]) * (x - i * step) / step) for i in range(columns) for x in range(math.ceil(i * step), math.ceil((i + 1) * step))][:wide]


def around(box, on, wide, high, more=0):
    """The box of dots around a box of the labels."""
    xs, ys = zip(*(on((x, y)) for x in (box[0] - more, box[2] + more) for y in (box[1] - more, box[3] + more)))
    return max(0, int(min(xs))), max(0, int(min(ys))), min(wide, int(max(xs)) + 1), min(high, int(max(ys)) + 1)


def kept(ink, clean, box):
    """Which part of the ink in this box is still there."""
    x1, y1, x2, y2 = box
    pairs = [(a, b) for y in range(y1, y2) for a, b in zip(ink[y][x1:x2], clean[y][x1:x2]) if b > INK]
    return sum(a > 160 for a, _ in pairs) / max(1, len(pairs))


def mend(ink, clean, needed, on):
    """A person has to be able to read each size that the truth needs, and the unit: where too much of one is gone, some of its ink comes back."""
    high, wide = len(ink), len(ink[0])
    for one in needed:
        x1, y1, x2, y2 = box = around(one["box"], on, wide, high)
        if "lost" in one or kept(ink, clean, box) >= KEPT:
            continue
        for y in range(y1, y2):
            row = bytearray(ink[y])
            row[x1:x2] = bytes(max(a, 215) if b > INK else a for a, b in zip(row[x1:x2], clean[y][x1:x2]))
            ink[y] = bytes(row)


def lose(s, how, done, dirt, on, dots, luck):
    """Makes one size unreadable: ink is spilled on it, there is a hole, or it is rubbed away. Gives its label, and the hole."""
    one = luck.pick([n for n in s.labels["sizes"] if n["kind"] != "depth"])
    left, top, right, low = one["box"]
    wider = left - 0.35 * (right - left) - 4, top - 0.4 * (low - top) - 4, right + 0.35 * (right - left) + 4, low + 0.4 * (low - top) + 4
    if not all(n is one or apart(wider, n["box"]) for n in s.labels["sizes"]):
        how = "rubbed"  # a blot or a hole would take the next size with it
    one["lost"] = how
    box = one["box"]
    if how == "blot":
        for x, y, r in wear.blot(luck, box):
            done.stroke(on((x, y)), on((x + 0.1, y)), r * dots, 1)
    if how == "rubbed":
        x1, y1, x2, y2 = around(box, on, done.wide, done.high, 1)
        for y in range(y1, y2):
            done.ink[y][x1:x2] = bytes(x2 - x1)
        wear.smudge(dirt, (x1, y1, x2, y2), 45, luck)
    return one, [on(p) for p in wear.ragged(box, luck)] if how == "hole" else None


def old(s, words, luck):
    """(the bytes of the PDF, its ending, what the labels say of the picture)"""
    look, dots, blue = s.look, s.look["dpi"] / 72, s.look["blue"]
    wide, high = round(s.width * dots), round(s.height * dots)
    chance = Luck(f"{words}/wear")
    on, page = Place(s, dots, wide, high, chance), (s.width, s.height)
    done = paint(raster.Picture(wide, high, on, look["soft"]), s.out, on, s.height, dots, 0.35 * look["ran"], 1 - 0.3 * look["faint"])
    dirt, over, damage, hole = wear.Dirt(wide, high), None, [], None
    if look["lost"]:
        one, hole = lose(s, look["lost"], done, dirt, on, dots, chance)
        damage.append({"kind": one["lost"], "box": one["box"], "size": one["text"]})
    specks(done, look["dust"], dots, chance)
    ink = worn(done.ink, look, words, wide)
    for i in range(look["copies"]):
        ink = copied(ink, f"{words}/{i}", wide)
    mend(ink, done.ink, s.labels["sizes"] + [one for one in s.labels["others"] if one["kind"] == "title block"], on)
    if look["creases"]:
        for run, deep in wear.folds(page, look["creases"], chance):
            wear.crease(dirt, run, deep, look["creases"], on, chance)
            xs, ys = zip(*run)
            damage.append({"kind": "crease", "box": [round(n, 1) for n in (max(0, min(xs)), max(0, min(ys)), min(page[0], max(xs)), min(page[1], max(ys)))]})
    for _ in range(int(chance.between(1, 1.6 + 2.4 * look["stains"])) if look["stains"] else 0):
        x, y, r, ring = chance.between(0, page[0]), chance.between(0, page[1]), chance.between(18, 40 + 60 * look["stains"]), chance.pick([True, False, False])
        r = 34 if ring else r
        wear.stain(dirt, on((x, y)), r * dots, look["stains"] * chance.between(32, 62), ring, chance)
        damage.append({"kind": "cup ring" if ring else "stain", "box": [round(n, 1) for n in (x - r, y - r, x + r, y + r)]})
    if look["hard"]:  # there a stain is black dots, which would hide a number
        for one in s.labels["sizes"]:
            if "lost" not in one:
                dirt.calm(around(one["box"], on, wide, high), 22)
    sheet, corner = wear.outline(s.labels, page, look["torn"], chance)
    if corner:
        damage.append({"kind": "torn corner", "box": [round(n, 1) for n in corner]})
    if look["atop"]:
        over, tint, label = laid_atop(s, on, dots, (wide, high), chance)
        damage.append(label)
    rows = list(shown(look, words, wide, high, ink, over, dirt, [on(p) for p in sheet], hole, chance))
    said = {"kind": "old scan", "dots_per_inch": look["dpi"], "width": wide, "height": high, "matrix": [round(n, 6) for n in on.matrix], "bend": on.bend,
            "troubles": {n: look[n] for n in TROUBLES if look[n]}, "damage": damage}
    data = raster.pdf(s.width, s.height, wide, high, rows, look["hard"] and not blue, None if look["hard"] and not blue else colours(look, tint if over else (0, 0, 0)))
    return data, ".pdf", said


def laid_atop(s, on, dots, size, luck):
    """The stamp or the note as a picture, its colour and its label: at a place where it touches a size and hides none."""
    best = None
    for _ in range(12):
        out, move, tint, label = wear.atop(s, s.look["atop"], luck)
        over = paint(raster.Picture(*size, on, 1.6), out, on, s.height, dots, move=move).ink
        hides = 0
        for one in s.labels["sizes"]:
            x1, y1, x2, y2 = around(one["box"], on, *size)
            hides = max(hides, sum(n > 60 for y in range(y1, y2) for n in over[y][x1:x2]) / ((x2 - x1) * (y2 - y1)))
        if best is None or abs(hides - 0.08) < abs(best[0] - 0.08):
            best = hides, over, tint, label
        if 0.03 < hides < 0.13:
            break
    return best[1:]


def shown(look, words, wide, high, ink, over, dirt, sheet, hole, luck):
    """The rows of the picture, a number of its colours for each dot, or 0 and 255 when it is only black and white."""
    blue, hard = look["blue"], look["hard"] and not look["blue"]
    paper = luck.between(38, 68) - 10 * blue if blue else 240 - 22 * look["yellow"] - luck.between(0, 10)
    pen = luck.between(200, 240) if blue else luck.between(18, 60)
    net, noise = lights(look, (wide, high), luck), grain(f"{words}/paper", ((2, 0.24), (4, 0.12)) if hard else ((2, 0.09), (4, 0.045), (32, 0.015)))
    backing, fade = luck.pick([35, 70, 250]) if not hard else 255, [int(n * 0.12 * look["back"]) for n in range(256)]
    shift, limit, sign = luck.pick(range(TILE)), luck.between(140, 160), 0.9 if blue else -1.25 if hard else -1
    down, aside = int(luck.between(-0.06, 0.06) * high), int(luck.between(0, 0.08) * wide)
    level = [round(max(0, min(255, n)) * (LEVELS - 1) / 255) for n in range(-256, 512)]
    share = [n / 255 for n in range(256)]
    light = None
    for y in range(high):
        if y % 4 == 0:
            light = [paper + n for n in light_row(net, y, wide, high)]
        ground = [a + b - 128 for a, b in zip(light, laid(noise, y, wide, shift))]
        if hard:  # single dots tip over where the paper is dark
            ground = [a + PEPPER[n] for a, n in zip(ground, raster.chance(f"{words}/{y}", wide))]
        if (dirty := dirt.row(y)) is not None:
            ground = [a + sign * (b - 64) for a, b in zip(ground, dirty)]
        back = ink[max(0, min(high - 1, high - 1 - y + down))]
        if look["back"] and any(back):  # what is drawn on the other side, or on the sheet that lay on it for years
            back = back[aside:] + bytes(aside)
            ground = [a - (-fade[b] if blue else fade[b]) for a, b in zip(ground, back)]
        row = ink[y]
        if any(row):
            ground = [a + (pen - a) * share[n] if n else a for a, n in zip(ground, row)]
        if hard:
            if over and any(over[y]):
                ground = [a - 0.42 * n for a, n in zip(ground, over[y])]
            out = bytearray(0 if a < limit else 255 for a in ground)
        else:
            out = bytearray(level[int(a) + 256] for a in ground)
            if over and any(over[y]):
                out = bytearray(LEVELS + 8 * (min(6, n * 7 // 256)) + a * 8 // LEVELS if n > 24 else a for a, n in zip(out, over[y]))
        beyond = [(0, wide)] if not (inside := wear.runs(sheet, y + 0.5)) else [(0, inside[0][0]), (inside[-1][1], wide)]
        beyond += wear.runs(hole, y + 0.5) if hole else []
        behind = backing if hard else level[backing + 256]
        for a, b in beyond:
            a, b = max(0, int(a)), min(wide, math.ceil(b))
            if b > a:
                out[a:b] = bytes([behind]) * (b - a)
        yield bytes(out)
