"""Does the cutter keep together what is one dimension, and apart what is not? A made-up sheet, written here as a program writes one.

    python3 -I tests/cad/test_cut.py

Original code, no packages.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cut  # noqa: E402
import group  # noqa: E402
import pdf  # noqa: E402

LINE = "0.5 w 300 20 m 330 20 l S"
BORDER = "1 w 20 20 560 360 re S"


def text(x, y, says, way="1 0 0 1", size=12):
    return f"BT /F1 {size} Tf {way} {x} {y} Tm ({says}) Tj ET"


def sheet(*words):
    page = "\n".join(words).encode("cp1252")
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 400] >>",
               b"<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
               b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
               b"<< /Length %d >>\nstream\n" % len(page) + page + b"\nendstream"]
    return pdf.Sheet(b"%PDF-1.4\n" + b"".join(b"%d 0 obj\n" % i + o + b"\nendobj\n" for i, o in enumerate(objects, 1)))


def says(*words):
    return {t.says: t.why for t in group.texts(sheet(BORDER, *words))}


def main():
    checks = {
        "a count, a sign and a unit are one text": (says(text(100, 300, "4x \xd80.433 in")), {"4x Ø0.433 in": ""}),
        "a part written behind another one belongs to it": (says(text(100, 300, "1.5"), text(118, 300, "x45\xb0")), {"1.5 x45°": ""}),
        "two sizes that touch have lines painted between them": (
            says(text(100, 300, "180"), LINE, text(120.5, 300, "136")), dict.fromkeys(("180", "136"), "not sure: a text close beside it")),
        "a line between two rows makes two sizes": (says(text(100, 300, "30"), "0.5 w 60 297 m 160 297 l S", text(100, 284, "65")), {"30": "", "65": ""}),
        "two rows without a line between them are left out": (
            says(text(100, 300, "30"), text(100, 286, "65")), dict.fromkeys(("30", "65"), "a row of a text of more rows")),
        "a number in the title block is none": (says(text(400, 60, "SCALE"), text(500, 30, "SHEET"), text(450, 45, "7")), {"SCALE": "title block", "SHEET": "title block", "7": "title block"}),
        "a number in the border is none": (says(text(300, 6, "3")), {"3": "border"}),
        "a word is no dimension": (says(text(100, 300, "STEEL")), {"STEEL": "no dimension"}),
        "a text that is painted white is not there": (says("1 g", text(100, 300, "12"), "0 g"), {}),
    }
    on_its_side = sheet(BORDER, text(100, 300, "14", "0 1 -1 0"))
    (size,) = group.texts(on_its_side)
    checks["a size on its side keeps its direction"] = ((size.says, size.way), ("14", 90.0))
    w, h, grey, _, _ = cut.painted(on_its_side, size, 150, False)
    checks["and is painted so"] = ((h > w, min(grey), grey[0]), (True, 0, 255))
    off = [f"{name}: {got}, and not {wanted}" for name, (got, wanted) in checks.items() if got != wanted]
    try:
        sheet("/Im0 Do")
        off.append("a picture on the page is not refused")
    except pdf.Unread:
        pass
    print("\n".join(off) or f"the cutter: {len(checks) + 1} checks are well")
    sys.exit(1 if off else 0)


if __name__ == "__main__":
    main()
