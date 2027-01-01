"""Lines as ink leaves them that a person draws with a ruling pen, a ruler and a compass, for the made-up sheets that look old (#266): they stop
short of a corner or run over it, their width changes, a circle does not close quite, dashes are not alike, arrows are a few quick strokes.
Each function gives strokes as (x, y, width) on the page. The faults are those that anybody makes who tries it. Original code, no packages.
"""

import math

PIECE = 14  # points: a long line is drawn in pieces of about this length, each with its own width


def ends(luck, much):
    """How far a line goes over its end; below 0 it stops short."""
    kind = luck.chance.random()
    return much * (luck.between(-0.35, 0.35) if kind < 0.5 else luck.between(0.5, 2.3) if kind < 0.8 else -luck.between(0.4, 1.3))


def flowing(points, width, luck):
    """The width of a ruling pen along a line: it runs full or dry slowly, and sometimes leaves a drop where it begins."""
    base, swing, turn, long = width * luck.between(0.8, 1.22), luck.between(0.04, 0.2), luck.between(0, 6.28), luck.between(60, 170)
    out, far = [], 0.0
    for i, (x, y) in enumerate(points):
        far += math.dist(points[i - 1], (x, y)) if i else 0
        out.append((x, y, base * (1 + swing * math.sin(turn + far / long * 6.28))))
    if luck.chance.random() < 0.14:
        x, y, w = out[0]
        out.insert(0, (x, y, w * luck.between(1.3, 1.9)))
    return out


def line(p, q, width, much, luck, free=False):
    """One line along the ruler. `free`: without one, it bends a little."""
    long = math.dist(p, q)
    if long < 1e-6:
        return []
    u, v = (q[0] - p[0]) / long, (q[1] - p[1]) / long
    first, last = (min(ends(luck, much), long / 3) if long > 12 else 0.0 for _ in range(2))
    first, last = max(first, -long / 8), max(last, -long / 8)
    a, b = luck.between(-0.28, 0.28) * much, luck.between(-0.28, 0.28) * much
    bow = luck.between(-0.012, 0.012) * long if free else luck.between(-0.12, 0.12)
    n, out = max(2, math.ceil(long / PIECE)), []
    for i in range(n + 1):
        t = i / n
        along, off = -first + (long + first + last) * t, a + (b - a) * t + bow * 4 * t * (1 - t)
        out.append((p[0] + u * along - v * off, p[1] + v * along + u * off))
    strokes = [flowing(out, width, luck)]
    if long > 40 and not free and luck.chance.random() < 0.07 * much:  # drawn twice, and not quite on the same place
        off = luck.between(0.4, 0.9) * luck.pick([1, -1])
        strokes.append(flowing([(x - v * off, y + u * off) for x, y in out[:max(2, int(len(out) * luck.between(0.4, 1)))]], width * 0.8, luck))
    return strokes


def dashes(points, marks, width, much, luck):
    """A dashed line or a centre line along `points`: no dash is as long as the next one. `marks`: ink and gap in turn, in points."""
    way, long = [0.0], 0.0
    for p, q in zip(points, points[1:]):
        long += math.dist(p, q)
        way.append(long)

    def at(s):
        i = next((i for i in range(1, len(way)) if way[i] >= s), len(way) - 1)
        t = (s - way[i - 1]) / ((way[i] - way[i - 1]) or 1)
        return tuple(a + (b - a) * t for a, b in zip(points[i - 1], points[i]))

    out, s, i = [], luck.between(-0.4, 0.8) * much, 0
    while s < long - 0.4:
        step = marks[i % len(marks)] * (luck.between(0.62, 1.5) if i % 2 == 0 else luck.between(0.6, 1.5))
        if i % 2 == 0:
            end = min(long + luck.between(-0.4, 1.2) * much, s + step)
            n = max(1, math.ceil((end - s) / (4 if len(points) > 2 else PIECE)))
            off = luck.between(-0.18, 0.18) * much
            run = [at(min(long, max(0, s + (end - s) * k / n))) for k in range(n + 1)]
            out.append(flowing([(x + off, y + off) for x, y in run], width, luck))
        s, i = s + step, i + 1
    return out


def ring(x, y, r, width, much, luck, start=0, end=360, dash=None):
    """A circle or an arc by compass: its needle stood a little beside the middle, and its end does not meet its beginning."""
    whole = end - start >= 360
    x, y, r = x + luck.between(-0.3, 0.3) * much, y + luck.between(-0.3, 0.3) * much, r * (1 + luck.between(-0.006, 0.006) * much)
    if whole:
        start = luck.between(0, 360)
        end = start + 360 + luck.between(-2.5, 7) * much * min(1, 14 / max(r, 1))
    else:
        start, end = start - math.degrees(ends(luck, much) / max(r, 1)), end + math.degrees(ends(luck, much) / max(r, 1))
    grows = luck.between(-0.55, 0.55) * much
    n = max(16, math.ceil((end - start) / 360 * 6.28 * r / 5))
    points = []
    for i in range(n + 1):
        a, now = math.radians(start + (end - start) * i / n), r + grows * (i / n - 0.5)
        points.append((x + now * math.cos(a), y + now * math.sin(a)))
    if dash:
        return dashes(points, dash, width, much, luck)
    out = [flowing(points, width, luck)]
    if whole and luck.chance.random() < 0.6:
        out.append([(x, y, width * 0.9), (x + 0.2, y, width * 0.9)])  # the hole of the needle
    return out


def arrow(x, y, angle, long, spread, filled, luck):
    """An arrow at the end of a line, as somebody writes it who has made a thousand: two quick strokes, open, or run full of ink."""
    a, long = math.radians(angle + luck.between(-5, 5)), long * luck.between(0.65, 1.4)
    x, y = x + luck.between(-0.5, 0.5), y + luck.between(-0.5, 0.5)
    sides = [(spread * luck.between(0.6, 1.35), long * luck.between(0.8, 1.15)) for _ in range(2)]
    out, corners = [], []
    for sign, (s, far) in zip((1, -1), sides):
        s *= sign
        end = x - far * math.cos(a + s), y - far * math.sin(a + s)
        bow = luck.between(-0.01, 0.05) * far * sign  # a little hollow
        middle = (x + end[0]) / 2 - bow * math.sin(a), (y + end[1]) / 2 + bow * math.cos(a)
        corners += [middle, end] if sign > 0 else [end, middle]
        out.append([(x, y, luck.between(0.7, 1.2)), (*middle, luck.between(0.5, 0.95)), (*end, luck.between(0.25, 0.6))])
    if not filled:
        return out, None
    notch = far * luck.between(0.6, 0.95)  # the ink does not end in a straight line
    return out, [(x, y), corners[0], corners[1], (x - notch * math.cos(a), y - notch * math.sin(a)), corners[2], corners[3]]
