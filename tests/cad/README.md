# Dimensions of real CAD programs

A CAD program writes each number of a sheet into its PDF as text, with its place, its direction and its font. So the right answer is known without reading a picture ([#47](https://github.com/mkinney/drawread/issues/47)). Here each dimension is cut out of such sheets and painted, and the text of the PDF is what it says.

    python3 -I tests/cad/cut.py SHEETS OUT NAME [--most 170] [--without Y14.5]   cuts a folder of PDFs
    python3 -I tests/judge/cad.py [--write]                                      the cuttings here, held against tests/answers/cad.tsv
    python3 -I tests/judge/cad.py --from OUT                                     those of another folder: the table, and OUT/packs/answers.tsv
    python3 -I tests/cad/test_cut.py                                             the rules below, on a sheet made up for them
    python3 -I tests/judge/test_cad.py                                           the verdicts of the judge, with answers put in by hand

`./check.sh` runs all but the first and the third, and is red when one answer gets worse **or better**.

## The files

| file | what it is |
|---|---|
| `freecad.png`, `mitcad.png`, `onshape.png` | the cuttings, grey, as pictures beside each other: 170 of FreeCAD, 170 of Mitcad, and all 68 different ones of 11 sheets of Onshape |
| `freecad.tsv`, `mitcad.tsv`, `onshape.tsv` | a line for each: what it says, its direction (degrees against the clock), the height of its em and its box on the sheet (points, from the top left corner), its fonts, its sheet, and for each of its six pictures the place, width and height on the PNG and its left upper corner on the painted sheet, in dots |
| `cut.py` | chooses, paints and writes them |
| `group.py` | which letters are one dimension |
| `pdf.py`, `objects.py` | read the PDF |

**Six pictures of each:** alone and with the lines beside it (dimension line, arrow, edge; no other text), each at 100, 150 and 300 dots per inch. What is turned stays turned. Equal ones are there once: same program, text, font, height and direction. Of the rest `--most` takes all kinds in turn, so rare kinds are all here and plain sizes only in part. **The counts are therefore no measure of a whole sheet.**

## What is one dimension

- Letters in one direction, on one line and about as high, with no line painted between them. A program writes a text in one go, and paints arrows between two sizes that touch each other: `180` and `136` side by side are not `180136`.
- **Left out by place:** the title block (where its words stand) and the border.
- **Left out by what it says:** all that is no size and no note of a hole.
- **Left out because it is not sure:** a text with another one close beside it, or above it without a line between the two. So a note of two rows and limits above each other are left out too; these sheets have none in their dimensions. In two sheets of Onshape five sizes stand so close above each other that they are left out by this rule.
- `cut.py` prints how many were left out, and why.

**Is the text what is painted?** Each sign of each font in the dimensions was looked at once in a picture. All are what the PDF says, and one is written in another way:

| program | the PDF says | painted is | in the tables |
|---|---|---|---|
| FreeCAD | `⌀` (U+2300) | a circle with a stroke | `Ø` |
| FreeCAD | a tab | a blank | a blank |

After that more than 150 cuttings of FreeCAD and Mitcad were looked at beside their text, most of them with their lines. No text was wrong, and none held a part of a title block. The 68 of Onshape were all looked at, alone and beside their lines, with the same result. An agent looked, both times.

## What is read today

| 170 of FreeCAD and of Mitcad, 68 of Onshape | dots per inch | right | right, marked | wrong, marked | WRONG | nothing |
|---|---|---|---|---|---|---|
| FreeCAD alone | 100 | 72 | 63 | 33 | 1 | 1 |
| | 150 | 75 | 77 | 17 | 1 | 0 |
| | 300 | 78 | 76 | 15 | 1 | 0 |
| FreeCAD beside its lines | 100 | 48 | 70 | 51 | 1 | 0 |
| | 150 | 53 | 82 | 33 | 1 | 1 |
| | 300 | 59 | 71 | 38 | 1 | 1 |
| Mitcad alone | 100 | 138 | 27 | 5 | 0 | 0 |
| | 150 | 153 | 17 | 0 | 0 | 0 |
| | 300 | 163 | 7 | 0 | 0 | 0 |
| Mitcad beside its lines | 100 | 102 | 33 | 35 | 0 | 0 |
| | 150 | 115 | 25 | 30 | 0 | 0 |
| | 300 | 124 | 20 | 26 | 0 | 0 |
| Onshape alone | 100 | 37 | 31 | 0 | 0 | 0 |
| | 150 | 39 | 29 | 0 | 0 | 0 |
| | 300 | 46 | 22 | 0 | 0 | 0 |
| Onshape beside its lines | 100 | 27 | 16 | 21 | 0 | 4 |
| | 150 | 33 | 18 | 15 | 0 | 2 |
| | 300 | 36 | 20 | 11 | 0 | 1 |

**A dimension is one text.** Some sure texts that only together say it are WRONG, as a part alone would be used as a size: `2.` and `362` for `2.362`, and also a count beside its size. When one of the texts has a doubt, the answer is marked. `2x .787` comes out as `2X` and `.787` at 100 and 150 dots per inch, and `4x .787 x45°` as `4x` and `.787x45°` at 150 and 300: these four were WRONG, and have a mark since [#60](https://github.com/mkinney/drawread/issues/60).

**A mark on one text says nothing of the text beside it.** A sure text with a digit that is no run of whole words of the dimension is false, and the answer is WRONG, whatever stands beside it. The 6 WRONG of FreeCAD are of this kind, one dimension aslant in its 6 views: the count of `2x Ø10` is cut from its `x`, as a sure `2`, also at 300 dots per inch.

**An edge through a number** can leave a rest that looks whole: two edges of the part run through `Ø.315`, and at 100 dots per inch only a `5` is left of it (number 23 of Onshape). It was sure, and has a mark now ([docs/letters.md](../../docs/letters.md#the-rest-of-a-value)).

`tests/judge/cad.py` prints the same by direction too. Beside the lines only what stands on the place of the cutting is judged; a sure text elsewhere on the picture would be made of lines, and is counted as `stray`.

## Source and licence

- **The drawings are ours:** made-up parts, drawn by FreeCAD, by Mitcad and by Onshape. Apache-2.0. Nothing of the three programs is here, only what they drew. The PDFs are not here.
- **osifont** (most sheets of FreeCAD), copyright 2015-2023 Zefram Cochrane, under the GPL 3, the GPL 2 or the LGPL 3, each with the font exception ([its page](https://github.com/hikikomori82/osifont), [its licence as Debian has it](https://metadata.ftp-master.debian.org/changelogs/main/f/fonts-osifont/stable_copyright)): "if you create a document which uses this font, and embed this font or unaltered portions of this font into the document, this font does not by itself cause the resulting document to be covered by the GNU General Public License". A picture of a drawing holds less than that. So **pictures** of its letters are here, and neither the font nor its outlines: that is why these values are dots, and not `ink` in `tests/values`.
- **DejaVu Sans** (the other sheets of FreeCAD, and some Ø): the licence of Bitstream Vera, [values/README.md](../values/README.md).
- **Arimo** (Mitcad): SIL Open Font License 1.1, [fonts/FONTS.md](../fonts/FONTS.md). A PDF of Mitcad names Helvetica and does not hold it, so each viewer paints a font of its own. Arimo is as wide.
- **Noto Sans** (Onshape), by the list of fonts in the PDFs: copyright 2022 The Noto Project Authors, SIL Open Font License 1.1 ([its licence](https://github.com/google/fonts/blob/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosans/OFL.txt)). Only pictures of its letters are here, and no font file.
- **Not here: FreeCAD's Y14.5 font.** Debian leaves it out of its FreeCAD as "[non-free, lacks modification rights](https://metadata.ftp-master.debian.org/changelogs/main/f/freecad/stable_copyright)". `--without Y14.5` leaves out each cutting with a letter of it.
