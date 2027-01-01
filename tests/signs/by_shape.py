"""What the shape reader in Rust says to one sign (#301): a page of one line, the number as text and the sign beside it as strokes or as a
filled shape, for that is how it meets them (reader/src/sizes/sign_beside.rs). PDF after ISO 32000-1. Original code, no packages.
"""

import json
import pathlib
import subprocess
import tempfile

CAP = 0.718  # height of a capital in Helvetica, of its size
WIDE = {**{c: 0.556 for c in "0123456789"}, ".": 0.278, "Ø": 0.778}
MANY = 400  # files for one start of the program
MM = 72 / 25.4


def number_wide(text):
    return sum(WIDE[c] for c in text) / CAP


def page(sign, text, cap_mm, turned=False, filled=False, after=False, gap=0.25, pen=0.05):
    """The bytes of a PDF with the number and the sign. `sign`: [(pen, points)] as signs.strokes, or contours when `filled`; a capital is 1 high."""
    k = cap_mm * MM
    contours = sign if filled else [points for _, points in sign]
    xs = [x for c in contours for x, _ in c]
    at = number_wide(text) + gap - min(xs) if after else -gap - max(xs)
    x, y = 200, 200
    out = [f"q {'0 1 -1 0' if turned else '1 0 0 1'} {x} {y} cm {2 * pen * k:.3f} w 1 J 1 j"]
    out.append(f"BT /F1 {k / CAP:.3f} Tf 0 0 Td ({text}) Tj ET")
    half, foot, mid = 12.5 * MM, -0.75 * k, number_wide(text) * k / 2  # the dimension line of the number: 25 mm long, with arrows
    out.append(f"q 0.5 w {mid - half} {foot} m {mid + half} {foot} l S " + " ".join(
        f"{e} {foot - 4} m {e} {foot + 2} l S {e} {foot} m {e + d * 7} {foot + 1.2} l {e + d * 7} {foot - 1.2} l h f" for e, d in ((mid - half, 1), (mid + half, -1))) + " Q")
    ways = [" ".join(f"{(u + at) * k:.3f} {v * k:.3f} {'l' if i else 'm'}" for i, (u, v) in enumerate(c)) for c in contours]
    if filled:
        out.append(" h ".join(ways) + " h f")
    else:
        out += [f"{2 * pen * k * nib:.3f} w {way} S" if nib else f"{way} h f" for way, (nib, points) in zip(ways, sign) if len(points) > 1]
    return pdf("\n".join([*out, "Q"]))


def pdf(content, fonts="", more=()):
    """One page of 400 x 400 points as a file. `fonts`: names for the objects `more`, the first of which has the number 6."""
    body = content.encode("latin-1")
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
               b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 400] /Contents 4 0 R /Resources << /Font << /F1 5 0 R%s >> >> >>" % fonts.encode(),
               b"<< /Length %d >>\nstream\n%s\nendstream" % (len(body), body), b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
               *more]
    data, places = b"%PDF-1.4\n", []
    for i, o in enumerate(objects, 1):
        places.append(len(data))
        data += b"%d 0 obj\n%s\nendobj\n" % (i, o)
    table = "".join(f"{p:010d} 00000 n \n" for p in places)
    n = len(objects) + 1
    return data + f"xref\n0 {n}\n0000000000 65535 f \n{table}trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()


def read(program, pages):
    """What the program `sizes` of reader/ says to each page, as {sizes, notes, left} or {refused}."""
    out = []
    with tempfile.TemporaryDirectory() as folder:
        for first in range(0, len(pages), MANY):
            files = []
            for i, data in enumerate(pages[first:first + MANY]):
                files.append(pathlib.Path(folder) / f"{i}.pdf")
                files[-1].write_bytes(data)
            done = subprocess.run([program, *files], capture_output=True, text=True, encoding="utf-8", check=True)
            out += [json.loads(line) for line in done.stdout.splitlines()]
    if len(out) != len(pages):
        raise RuntimeError(f"{len(pages)} pages, {len(out)} answers")
    return out
