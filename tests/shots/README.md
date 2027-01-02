# Screenshots of dimensions

Somebody sends a screenshot of a drawing. It has no text in it, so each number has to be read from the picture ([#47](https://github.com/mkinney/drawread/issues/47)). Here the dimensions of [tests/cad](../cad/README.md) are painted as such a picture has them. The text of the PDF is what they say.

    python3 -I tests/judge/shots.py [--write]               the small set, held against tests/answers/shots.tsv
    python3 -I tests/judge/shots.py --daily [--write]       the full set, held against tests/judge/known-shots.txt
    python3 -I tests/judge/shots.py --daily --seed 2        other pictures of the same: only the tables
    python3 -I tests/shots/scenes.py SHEETS OUT NAME        the dimensions of a folder of PDFs, as shapes
    python3 -I tests/judge/shots.py --daily --from OUT      those of another folder: only the tables
    python3 -I tests/shots/test_looks.py                    the painter and the judge, on a dimension made up for them

`./check.sh` runs the first and the last, `./check.sh --daily screenshots` the second. Both are red when an answer gets worse **or better**. The same seed gives the same pictures.

## From which height on may a value be trusted?

**Height** is that of a capital on the picture, in dots: 16 is 16 to 17. The full set, seed 1. The verdicts are those of [tests/cad](../cad/README.md#what-is-read-today), by the same judge. **WRONG** is an answer with a sure text that is false, also when a marked one stands beside it, and one of some sure texts that only together say the dimension, such as `2x` and `.787`. *In parts*: so many of the WRONG ones are only of this second kind. *Beside*: sure numbers made of the lines beside the dimension; the picture is counted by what was read of the dimension itself.

| height | right | right, marked | wrong, marked | **WRONG** | in parts | nothing | beside | *larger:* right | right, marked | wrong, marked | **WRONG** | in parts | nothing | beside | *cut off:* WRONG |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | 1,103 | 968 | 2,223 | **8** | 0 | 227 | 1 | 18 | 60 | 388 | **0** | 0 | 308 | 0 | 68 of 1,120 |
| 9 | 1,490 | 1,025 | 1,932 | **4** | 0 | 77 | 1 | 52 | 109 | 398 | **1** | 0 | 213 | 0 | 86 of 1,120 |
| 10 | 1,768 | 1,125 | 1,580 | **0** | 0 | 54 | 0 | 102 | 141 | 384 | **0** | 0 | 147 | 1 | 106 of 1,121 |
| 11 | 2,085 | 1,129 | 1,287 | **0** | 0 | 26 | 1 | 159 | 160 | 380 | **0** | 0 | 77 | 0 | 136 of 1,124 |
| 12 | 2,408 | 1,101 | 999 | **0** | 0 | 22 | 0 | 230 | 204 | 300 | **0** | 0 | 41 | 0 | 153 of 1,119 |
| 13 | 2,588 | 1,104 | 821 | **0** | 0 | 18 | 1 | 296 | 206 | 237 | **1** | 0 | 34 | 1 | 136 of 1,118 |
| 14 | 2,705 | 1,121 | 698 | **0** | 0 | 7 | 0 | 335 | 226 | 200 | **0** | 0 | 12 | 0 | 171 of 1,120 |
| 15 | 2,823 | 1,015 | 680 | **0** | 0 | 11 | 0 | 357 | 236 | 174 | **1** | 0 | 6 | 0 | 170 of 1,117 |
| 16 | 2,896 | 950 | 669 | **0** | 0 | 13 | 0 | 403 | 199 | 160 | **1** | 0 | 10 | 1 | 151 of 1,117 |
| 18 | 2,953 | 921 | 643 | **0** | 0 | 11 | 0 | 468 | 155 | 147 | **0** | 0 | 3 | 1 | 162 of 1,120 |
| 20 | 2,930 | 954 | 641 | **0** | 0 | 3 | 0 | 455 | 182 | 136 | **0** | 0 | 1 | 0 | 153 of 1,116 |
| 22 | 2,989 | 895 | 643 | **0** | 0 | 2 | 0 | 478 | 176 | 122 | **0** | 0 | 0 | 0 | 154 of 1,114 |
| 24 | 3,062 | 824 | 644 | **0** | 0 | 2 | 0 | 512 | 140 | 122 | **0** | 0 | 0 | 0 | 140 of 1,116 |
| 27 | 3,155 | 741 | 634 | **0** | 0 | 3 | 0 | 525 | 124 | 124 | **0** | 0 | 0 | 0 | 158 of 1,113 |
| 29 | 3,134 | 754 | 640 | **0** | 0 | 2 | 0 | 511 | 142 | 121 | **0** | 0 | 0 | 0 | 143 of 1,115 |

*larger*: made larger after it was painted, so its edges are soft. *cut off*: the edge of the picture runs through the dimension.

What follows is from three seeds together, so it can be stricter than the table:

- **These heights are for text that stands level or on its side.** For a dimension aslant no safe height is known: a sure number was false at each height that was tried (below).
- **From 22 dots on no sure number was false, if the picture was not made larger and no line crosses the number:** 37,027 are right and sure there. At 13 to 20 dots it is rare (1 of 81,525 pictures, a sure number beside the dimension). At 8 dots there are 23 WRONG beside 3,283 that are right and sure, at 9 10 beside 4,430, at 10 1 beside 5,258. Below 12, where also most of the rest has a mark or is wrong, the answer should be "too small, please send it larger".
- **From 27 dots on, if it may have been made larger:** 3,108 are right and sure there. The size of a picture does not tell whether it was enlarged, so 27 is the safe one where nothing is known. At the same height a picture that was made larger is read worse than one that was painted so: ask for a larger screenshot, and not for the same one enlarged.
- **Both heights were found before the reader got its stricter test of what is sure** ([#42](https://github.com/mkinney/drawread/pull/42)). With it, and with the marks for a line at a slim sign ([#60](https://github.com/mkinney/drawread/issues/60)), the same three seeds have no sure number that is false from 14 dots on, and from 20 if made larger. The heights stay at 22 and 27: other pictures may have one.
- **Aslant, no height is known to be safe.** The 4 of the 430 that stand so have a mark on each picture, or nothing, and 4 are too few to show a height. But in [tests/cad](../cad/README.md#what-is-read-today) `2x Ø10`, at 56 degrees, leaves a sure `2` at 100, 150 and 300 dots per inch, and its em is 55 dots at 300. And 265 level dimensions of this set, turned and painted without their lines at 22, 24, 27 and 29 dots, have a sure number that is false on 13 of 1,060 pictures at 20 degrees, 11 at 30, 2 at 45, 17 at 61.2 and 0 at 75. Each of the four heights has some; level it is 0 of 1,060. `Ø125` leaves a sure `125`, and `0.157 in` a sure `.157`. (Counted once by hand on 2027-01-02, seed 1; no test holds it.) Who asks the reader has to doubt each number aslant.
- **A sure text that is only a part** was WRONG up to 29 dots in two dimensions, `2x .787` and `4x .787 x45°`, whose count stands apart from its size. Since [#60](https://github.com/mkinney/drawread/issues/60) both parts have a mark: from 22 dots on none of the 54,372 pictures that were not made larger is WRONG.
- **A line close behind a number costs its "sure",** as a slim 1 can be hidden in it. In a quarter of the full set that took it from 150 of 11,136 right pictures, all of three dimensions of FreeCAD with an extension line right behind them (`85`, `30` and `120`).
- **That is only about sure values.** Also at 29 dots three of ten whole dimensions have a mark, and half of these are read wrong.
- **No height helps against the edge.** Of what is cut off, about one of eight is WRONG, at 29 dots as at 12: `216` without its 2 is a clean `16`. Where the edge runs between two signs, no reader can see it in the signs. Who asks the reader has to doubt a text that stands at the edge of the picture. The 2,087 of seed 1 are in the list of known faults, whose head has the counts.

**What goes wrong at a small height:** mostly a point at the head of a number is lost, and `.472` is a sure `472`. Then a number falls apart at a sign that is not read, and `Ø2.756` leaves a sure `Ø2` and `56`; `60` and `80` are read as `8`. Of what was made larger, a dimension line beside `3.543` becomes a sure `7`.

**What this does not say:**
- Only 1 of the 430 has a line that runs through its number, so the heights above are not shown for that. For text aslant they do not hold.
- There are two typefaces here, Arimo and DejaVu Sans, and no limits, no `±` and no lettering by hand.
- The looks are made by a program, not by a screen. Nobody has yet held them against a collection of real screenshots.

## The looks

Each is a change of the plain one: with the lines beside it, soft grey edges, black on white, PNG, whole.

| look | what it is |
|---|---|
| `alone` | without the lines |
| `colour` | the edges of the letters in thirds of a dot, as screens with coloured edges have them; then the luma, as `examples/read` takes it |
| `smaller`, `larger` | scaled after painting, to 0.5 to 0.9 or 1.15 to 2 of its size. The height in the tables is that after it |
| `jpeg`, `jpeg-low` | written as a JPEG of quality 75 or 30, and read again |
| `light-grey`, `dark` | dark grey on light grey paper; light on dark |
| `cut-start`, `cut-end`, `cut-side` | 35 to 65 % of it is cut off: at one end, the other end, or along it |

- **Heights:** 8 to 29 dots in 15 steps, each with a part of a dot by chance. The place within a dot is by chance too. A line is never thinner than a dot.
- **The full set:** each look alone at each height, and each two looks together at two heights that go round. What is cut off: a third of that. Not more than two looks together ([#8](https://github.com/mkinney/drawread/issues/8)).
- **The small set:** each of the 430 dimensions once; looks and heights go round, so that each look is there at each height.
- **Cut off is no value:** a sure text with a digit is WRONG there, whatever it says.

## The files

| file | what it is |
|---|---|
| `scenes.tsv` | 430 dimensions, 345 of Mitcad and 85 of FreeCAD: what it says, its direction, the height of a capital and of its em, its width and height, its letters and where they stand, and the lines beside it. Hundredths of a point |
| `letters.tsv` | the outline of each letter, in thousandths of an em |
| `scenes.py` | makes both from PDFs, with the choice of `tests/cad` |
| `looks.py` | paints a dimension in a look |

Shapes and no pictures: so each height is painted anew, and all is small.

**Of FreeCAD only what is in DejaVu Sans.** Most of its sheets have osifont, and its outlines may not be here ([cad/README.md](../cad/README.md#source-and-licence)). For the same reason the letters of its Y14.5 font are not here.

## Source and licence

- The drawings are ours, drawn by FreeCAD and Mitcad: Apache-2.0.
- The outlines in `letters.tsv`: DejaVu Sans (licence of Bitstream Vera, [values/README.md](../values/README.md)) and Arimo (SIL Open Font License 1.1, [fonts/FONTS.md](../fonts/FONTS.md)).
- JPEG: the equations and Table K.1 of [CCITT Rec. T.81](https://www.w3.org/Graphics/JPEG/itu-t81.pdf), printed page 143. Our own code.
