"""Paints strokes and filled shapes into a small grey picture (#301): how dark a pixel is follows from how much of it the ink covers. Also the
paper: its grain, specks, and how light the ink is. PNG after its specification (https://www.w3.org/TR/png-3/). Original code, no packages.
"""

import math
import struct
import zlib


class Paper:
    """A white picture; y goes down, as in all pictures. Ink is kept from 0 (none) to 1."""

    def __init__(self, w, h):
        self.w, self.h = w, h
        self.ink = [0.0] * (w * h)

    def segment(self, p, q, half, dark=1.0):
        """A straight piece of a stroke with round ends."""
        (x1, y1), (x2, y2) = p, q
        dx, dy = x2 - x1, y2 - y1
        long = dx * dx + dy * dy
        if half < 0.5:  # thinner than a pixel is paler, not narrower
            dark, half = dark * 2 * half, 0.5
        reach = half + 0.5
        w, ink = self.w, self.ink
        for y in range(max(0, int(min(y1, y2) - reach)), min(self.h, int(max(y1, y2) + reach) + 2)):
            v = y + 0.5 - y1
            for x in range(max(0, int(min(x1, x2) - reach)), min(w, int(max(x1, x2) + reach) + 2)):
                u = x + 0.5 - x1
                t = (u * dx + v * dy) / long if long else 0.0
                t = 0.0 if t < 0 else 1.0 if t > 1 else t
                n = reach - math.hypot(u - t * dx, v - t * dy)
                if n > 0:
                    n = dark * (n if n < 1 else 1.0)
                    if n > ink[y * w + x]:
                        ink[y * w + x] = n

    def fill(self, contours, dark=1.0, steps=4):
        """What the contours go around, as a font has its letters: a hole runs the other way round."""
        sides = [(a, b) for c in contours for a, b in zip(c, [*c[1:], c[0]]) if a[1] != b[1]]
        if not sides:
            return
        ys = [p[1] for side in sides for p in side]
        for y in range(max(0, math.floor(min(ys))), min(self.h, math.ceil(max(ys)))):
            for i in range(steps):
                at = y + (i + 0.5) / steps
                hits = sorted((a[0] + (at - a[1]) / (b[1] - a[1]) * (b[0] - a[0]), 1 if b[1] > a[1] else -1) for a, b in sides if min(a[1], b[1]) <= at < max(a[1], b[1]))
                turns = 0
                for (x, way), (end, _) in zip(hits, hits[1:]):
                    turns += way
                    if turns:
                        for k in range(max(0, math.floor(x)), min(self.w, math.ceil(end))):
                            j = y * self.w + k
                            self.ink[j] = min(1.0, self.ink[j] + dark * (min(k + 1, end) - max(k, x)) / steps)

    def soft(self):
        """As through a lens that is not quite sharp."""
        w, h, a = self.w, self.h, self.ink
        out = a[:]
        for y in range(1, h - 1):
            for i in range(y * w + 1, y * w + w - 1):
                if a[i] or a[i - 1] or a[i + 1] or a[i - w] or a[i + w]:
                    out[i] = (4 * a[i] + 2 * (a[i - 1] + a[i + 1] + a[i - w] + a[i + w]) + a[i - w - 1] + a[i - w + 1] + a[i + w - 1] + a[i + w + 1]) / 16
        self.ink = out

    def grey(self, luck=None, paper=255.0, ink=0.0, grain=0.0, tooth=0.0):
        """The bytes of the picture, 0 black. `grain`: how uneven the paper is, in greys; `tooth`: how much of the ink its grain keeps off."""
        if not grain and not tooth:
            return bytes(int(paper - (paper - ink) * n + 0.5) for n in self.ink)
        noise = luck.randbytes(len(self.ink))
        a, b = grain / 127.5, tooth / 255
        return bytes(max(0, min(255, int(paper - (paper - ink) * n * (1 - b * m) + a * (m - 127.5)))) for n, m in zip(self.ink, noise))


def quarter(w, h, grey):
    """The picture lying on its left side: it is read from below, as sizes beside a part are."""
    return h, w, bytes(grey[y * w + (w - 1 - x)] for x in range(w) for y in range(h))


def png(w, h, grey):
    def part(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = b"".join(b"\0" + grey[y * w:(y + 1) * w] for y in range(h))
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows, 9)) + part(b"IEND", b"")
