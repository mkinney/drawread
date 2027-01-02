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
| 8 | 1,150 | 921 | 2,194 | **37** | 0 | 227 | 1 | 20 | 58 | 385 | **3** | 0 | 308 | 0 | 90 of 1,120 |
| 9 | 1,544 | 970 | 1,906 | **31** | 1 | 77 | 1 | 54 | 107 | 395 | **4** | 0 | 213 | 0 | 98 of 1,120 |
| 10 | 1,835 | 1,058 | 1,563 | **17** | 0 | 54 | 0 | 107 | 136 | 383 | **1** | 0 | 147 | 1 | 126 of 1,121 |
| 11 | 2,151 | 1,060 | 1,278 | **12** | 3 | 26 | 1 | 171 | 148 | 380 | **0** | 0 | 77 | 0 | 154 of 1,124 |
| 12 | 2,481 | 1,023 | 996 | **8** | 5 | 22 | 0 | 236 | 198 | 295 | **5** | 0 | 41 | 0 | 168 of 1,119 |
| 13 | 2,667 | 1,023 | 821 | **2** | 2 | 18 | 1 | 309 | 193 | 236 | **2** | 0 | 34 | 1 | 154 of 1,118 |
| 14 | 2,779 | 1,046 | 698 | **1** | 1 | 7 | 1 | 345 | 216 | 198 | **2** | 0 | 12 | 0 | 188 of 1,120 |
| 15 | 2,892 | 944 | 680 | **2** | 2 | 11 | 0 | 369 | 224 | 174 | **1** | 0 | 6 | 0 | 185 of 1,117 |
| 16 | 2,963 | 883 | 668 | **1** | 0 | 13 | 0 | 412 | 190 | 160 | **1** | 0 | 10 | 1 | 164 of 1,117 |
| 18 | 3,031 | 841 | 643 | **2** | 2 | 11 | 0 | 481 | 142 | 147 | **0** | 0 | 3 | 1 | 186 of 1,120 |
| 20 | 3,015 | 865 | 641 | **4** | 4 | 3 | 0 | 471 | 166 | 136 | **0** | 0 | 1 | 1 | 170 of 1,116 |
| 22 | 3,086 | 795 | 643 | **3** | 3 | 2 | 0 | 491 | 163 | 122 | **0** | 0 | 0 | 0 | 182 of 1,114 |
| 24 | 3,166 | 718 | 644 | **2** | 2 | 2 | 0 | 523 | 129 | 121 | **1** | 0 | 0 | 0 | 157 of 1,116 |
| 27 | 3,257 | 637 | 634 | **2** | 2 | 3 | 0 | 538 | 111 | 124 | **0** | 0 | 0 | 0 | 172 of 1,113 |
| 29 | 3,232 | 656 | 640 | **0** | 0 | 2 | 0 | 526 | 127 | 121 | **0** | 0 | 0 | 0 | 157 of 1,115 |

*larger*: made larger after it was painted, so its edges are soft. *cut off*: the edge of the picture runs through the dimension.

What follows is from three seeds together, so it can be stricter than the table:

- **From 22 dots on no sure number was false, if the picture was not made larger and no line crosses the number:** 38,225 are right and sure there. At 13 to 20 dots it is rare (9 of 81,525 pictures, those with a sure number beside the dimension included). At 16, 18 and 20 dots it is one dimension: `2x Ø6.6 THRU` comes out as some marked pieces and a sure `6THRU`. Of the answers without a mark at 8 dots one of 32 is WRONG, at 9 one of 51, at 10 one of 109 (seed 1). Below 12, where also most of the rest has a mark or is wrong, the answer should be "too small, please send it larger".
- **From 27 dots on, if it may have been made larger:** 3,195 are right and sure there. At 24 the same `6THRU` is there in two of the three seeds. The size of a picture does not tell whether it was enlarged, so 27 is the safe one where nothing is known. At the same height a picture that was made larger is read worse than one that was painted so: ask for a larger screenshot, and not for the same one enlarged.
- **No height is free of WRONG, because a sure text may be only a part:** from 22 dots on, 19 of 54,372 pictures that were not made larger, up to 29 dots. All are of two dimensions, `2x .787` and `4x .787 x45°`, whose count stands apart from its size. Each part is true, but `.787` does not say that there are two. Who asks the reader has to take sure texts that stand in one row together.
- **That is only about sure values.** Also at 29 dots three of ten whole dimensions have a mark, and half of these are read wrong.
- **No height helps against the edge.** Of what is cut off, about one of seven is WRONG, at 29 dots as at 12: `165` without its 1 is a clean `65`. Where the edge runs between two signs, no reader can see it in the signs. Who asks the reader has to doubt a text that stands at the edge of the picture. The 2,351 of seed 1 are in the list of known faults, whose head has the counts.

**What goes wrong at a small height:** mostly a point at the head of a number is lost, and `.472` is a sure `472`. Then a number falls apart at a sign that is not read, and `1.181` leaves a sure `81`; `60` and `80` are read as `8`, and `Ø16` as `16`. Of what was made larger, a dimension line beside `3.543` becomes a sure `7`.

**What this does not say:**
- Only 1 of the 430 has a line that runs through its number, and only 4 stand aslant. For those the heights above are not shown.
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
