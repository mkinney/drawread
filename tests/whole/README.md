# Five whole sheets, read as pictures

The other tests ask for one value, one sign or a made-up sheet. Here a whole drawing of a CAD program is painted and read as a scan would be ([#54](https://github.com/mkinney/drawread/issues/54)): a border, a title block, views with hidden edges and middle lines, dimensions, notes of holes. A PDF names its texts and their places, so the right answer is known without reading a picture.

    python3 -I tests/whole/paint.py SHEETS OUT     paints a folder of PDFs, and writes truth.tsv
    python3 -I tests/judge/whole.py [--write]      the sheets here, held against tests/answers/whole.tsv
    python3 -I tests/judge/whole.py --tell         and each text that is not right, and the junk
    python3 -I tests/judge/test_whole.py           the verdicts of the judge, with answers put in by hand

`./check.sh` runs the last and the second, and is red when one answer gets worse **or better**.

## The files

| file | what it is |
|---|---|
| `NAME-100.png`, `-150`, `-200`, `-300` | the sheet in grey at so many dots per inch |
| `NAME-200-jpeg.png` | the one of 200 after a JPEG of quality 75, kept as PNG. All five sizes of all five sheets are 1.6 MB together |
| `truth.tsv` | a line for each text of the PDF: the sheet, what it says, its direction, its box in points from the top left corner, and its part: `size` for a size or a note, `frame` for what stands in the border or in the title block |
| `paint.py`, `jpeg.py` | paint and write them. `jpeg.py` does to the picture what a JPEG does, after ITU-T T.81, and writes no JPEG file |

**62 and not 59.** The issue counts 59 sizes and notes. Three of the notes have two rows, and each row is a text here.

## The verdicts

- A text of the answer belongs to the one text of the sheet on whose place it stands most. What the neighbour says is no mistake of this one.
- `right`; `right, marked`; `in pieces`: cut only at blanks, never within a number, and in order on one line; `wrong, marked`; `WRONG`: wrong and nothing says so; `nothing`.
- **Junk** is each text that stands on no text of the sheet. It is made of lines and circles. It is counted with a mark and without one.

## What is read

Counted on 2027-01-02, the 62 sizes and notes: right / right, marked / in pieces / wrong, marked. WRONG and nothing are 0 in each.

| dots per inch | before | now | junk before | junk now |
|---|---|---|---|---|
| 100 | 41 / 18 / 0 / 3 | 45 / 16 / 0 / 1 | 75 | 75 |
| 150 | 39 / 21 / 1 / 1 | 44 / 17 / 1 / 0 | 93 | 93 |
| 200 | 39 / 21 / 1 / 1 | 46 / 15 / 1 / 0 | 84 | 84 |
| 300 | 42 / 18 / 1 / 1 | 46 / 15 / 1 / 0 | 83 | 83 |
| 200, JPEG | 41 / 20 / 1 / 0 | 43 / 18 / 1 / 0 | 84 | 84 |
| all | 202 / 98 / 4 / 6 | **224 / 81 / 4 / 1** | 419 | **419** |

All junk has a mark, before and now. [docs/letters.md](../../docs/letters.md#whole-sheets-and-what-is-left-of-their-lines) says which rules did it.

**What is left:**

- **Junk:** about seventeen on a sheet, and the issue asks for a handful. It is the heads of arrows, the dashes of hidden edges and middle lines, corners and crossings of short hidden edges, the two short strokes of a middle mark, the two circles of the sign of the projection, the rings of a thread and parts of a slanted section. Each is ink that could be a sign, so none is dropped without a rule that is right on other drawings too. Rules for heads, dashes and circles were tried, and each took real signs away.
- **Marks on right texts:** `Ø8` and `Ø10` can be `#8` and `#10`; a lone `6` can be a 9; `1/4-20` keeps a mark by the rule for a fraction; a `12` or `15` beside the head of an arrow, and a `Ø0.375 THRU` with other ink beside it, which can hide a sign, also the pale blocks of a JPEG; a `10` beside ink, one of them as a marked `1O`; `118°` behind a word can have a point before it; `2.500` beside ink that crosses it; `SLOT THRU`, where the blank is lost at 100 and 150 dots per inch.
- **The title block,** 129 texts a sheet size: 13 in all five sizes are WRONG without a mark, as before. Two are kinds of large and small letters that look alike: `Slot and pocket plate` as `slot and pocket plate`, `Step block` as `step block`, and `drawing` as `draWing`. The sizes of the part are not among them. `tests/answers/whole.tsv` has each.

These five sheets are few, and one program drew them: the counts say how these are read, and not how well any sheet is.

## Source and licence

The five `drawing.pdf` of the [goldens of drawing-to-part](https://github.com/mkinney/drawing-to-part/tree/68fe44064d0c86a2a138727ffaecde385209d53e/goldens), our own made-up parts, Apache-2.0, drawn with SolidCraft 0.77.0. The PDFs are not here. They draw each letter as an outline and name no font; only pictures of the letters are here, and neither a font nor an outline.
