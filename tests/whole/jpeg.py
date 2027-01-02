"""What a JPEG leaves of a grey picture (issue #54): each block of 8 x 8 dots is turned into waves (A.3.3 of ITU-T T.81), each wave is
rounded to a step of Table K.1, and turned back. All else in a JPEG file loses nothing, so no file has to be written and read again.

The steps are those of Table K.1 divided by 2, as K.1 names it. Common programs call that quality 75, so no other quality is known here.

Provenance: original code after ITU-T T.81 (1992), https://www.w3.org/Graphics/JPEG/itu-t81.pdf, page 27 and page 143, no packages.
"""

import math

LUMINANCE = (
    (16, 11, 10, 16, 24, 40, 51, 61), (12, 12, 14, 19, 26, 58, 60, 55), (14, 13, 16, 24, 40, 57, 69, 56), (14, 17, 22, 29, 51, 87, 80, 62),
    (18, 22, 37, 56, 68, 109, 103, 77), (24, 35, 55, 64, 81, 104, 113, 92), (49, 64, 78, 87, 103, 121, 120, 101), (72, 92, 95, 98, 112, 100, 103, 99))
STEPS = [[(n + 1) // 2 for n in row] for row in LUMINANCE]
WAVES = [[(math.sqrt(0.5) if u == 0 else 1.0) / 2 * math.cos((2 * x + 1) * u * math.pi / 16) for x in range(8)] for u in range(8)]
BACK = list(zip(*WAVES))
EIGHT = range(8)


def times(a, b):
    across = list(zip(*b))
    return [[sum(map(float.__mul__, row, column)) for column in across] for row in a]


def block(grey):
    """64 greys, as they come out of the JPEG."""
    waves = times(times(WAVES, [[v - 128.0 for v in grey[8 * y:8 * y + 8]] for y in EIGHT]), BACK)
    kept = [[float(round(v / step) * step) for v, step in zip(row, steps)] for row, steps in zip(waves, STEPS)]
    return bytes(min(255, max(0, round(v + 128))) for row in times(times(BACK, kept), WAVES) for v in row)


def worn(w, h, grey):
    """The whole picture. At the right and at the foot the last dot is repeated until a block is full."""
    wide, high = -(-w // 8) * 8, -(-h // 8) * 8
    rows = [grey[y * w:(y + 1) * w] + grey[(y + 1) * w - 1:(y + 1) * w] * (wide - w) for y in (min(y, h - 1) for y in range(high))]
    out, seen = [], {}
    for top in range(0, high, 8):
        lines = [[] for _ in EIGHT]
        for left in range(0, wide, 8):
            one = b"".join(row[left:left + 8] for row in rows[top:top + 8])
            if one not in seen:
                seen[one] = block(one)
            for y, line in enumerate(lines):
                line.append(seen[one][8 * y:8 * y + 8])
        out += [b"".join(line)[:w] for line in lines]
    return b"".join(out[:h])
