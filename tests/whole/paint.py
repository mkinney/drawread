"""Paints whole sheets as pictures, and writes what stands on them and where (issue #54): tests/whole/README.md.

    python3 -I tests/whole/paint.py SHEETS OUT

SHEETS is a folder of PDFs, one sheet each. It writes OUT/NAME-DPI.png for 100, 150, 200 and 300 dots per inch, OUT/NAME-200-jpeg.png,
which is the one of 200 after a JPEG (jpeg.py), and OUT/truth.tsv: each text of the PDF with its direction and its box in points from
the top left corner. `part` is `frame` for what stands in the border or in the title block, else `size`: a size or a note.
The same sheets give the same files, byte for byte, with the same zlib.

Provenance: original code, no packages. The PDF is read by tests/cad/pdf.py, and the painter is tests/signs/paint.py.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "cad")]
import cut  # noqa: E402
import group  # noqa: E402
import jpeg  # noqa: E402
import pdf  # noqa: E402

DPIS = (100, 150, 200, 300)
WORN = 200  # the dots per inch of the one that was a JPEG
HEAD = ("sheet", "width", "height", "part", "says", "way", "box")


def painted(sheet, dpi):
    """(width, height, greys) of the whole sheet."""
    dots = dpi / 72
    paper = cut.paint.Paper(round(sheet.width * dots), round(sheet.height * dots))
    place = lambda p: (p[0] * dots, (sheet.height - p[1]) * dots)
    for line in sheet.lines:
        if line.dark < 0.98:
            raise pdf.Unread("paint that is not black")
        cut.shape(paper, [[place(p) for p in run] for run in (line.points, *line.more)], line.pen, dots, 1.0)
    for letter in sheet.letters:
        if letter.rings:
            paper.fill([[place(p) for p in ring] for ring in letter.rings])
    return paper.w, paper.h, bytes(map(cut.LEVELS.__getitem__, paper.grey()))


def parts(sheet):
    """[(part, text)]: the title block begins at the word PART in its left upper corner."""
    found = group.texts(sheet)
    first = next(t.box for t in found if t.says == "PART")
    block = lambda t: t.box[0] > first[0] - t.size and t.box[3] < first[3] + 1
    return [("frame" if t.why == "border" or block(t) else "size", t) for t in found]


def main():
    sheets, out = map(pathlib.Path, sys.argv[1:])
    out.mkdir(parents=True, exist_ok=True)
    rows = ["\t".join(HEAD)]
    for path in sorted(sheets.glob("*.pdf")):
        sheet = pdf.Sheet(path.read_bytes())
        for part, t in parts(sheet):
            left, low, right, top = t.box
            box = ",".join(f"{v:.2f}" for v in (left, sheet.height - top, right, sheet.height - low))
            rows.append("\t".join([path.stem, f"{sheet.width:g}", f"{sheet.height:g}", part, t.says, f"{t.way:.0f}", box]))
        for dpi in DPIS:
            w, h, grey = painted(sheet, dpi)
            (out / f"{path.stem}-{dpi}.png").write_bytes(cut.paint.png(w, h, grey))
            if dpi == WORN:
                (out / f"{path.stem}-{dpi}-jpeg.png").write_bytes(cut.paint.png(w, h, jpeg.worn(w, h, grey)))
    (out / "truth.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
