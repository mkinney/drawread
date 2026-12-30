# Slice 2: which letter or sign is it, where the file does not name it?

Board: [#309](https://github.com/mkinney/pdf2sc/issues/309). Decision (proposed): [309-letters-slice.md](../../docs/decisions/309-letters-slice.md). The split into slices: [301-slices.md](../../docs/decisions/301-slices.md).

One reader in Rust for letters, digits and signs that come as strokes of a pen, as filled shapes or as pixels of a picture. No dependency but the crate `sheet`, no network, no system library. Nothing uses it yet: it is to be connected by the pull request that follows (see the end).

## What goes in and what comes out

In: `Page` (`src/ink.rs`): the strokes with their pen, the filled outlines, the pictures as grey pixels, the texts that the file names (each with the box of its capitals), and the height of a capital where the one who asks knows it. Points are counted from the top left, y goes down. A page with too much on it or with broken numbers is refused with `Refusal`, never read halfway.

Out: `Reader::read` gives one `Claim<Text, Doubt>` for each text, with the degrees by which it is turned. A text that the file names goes through as it came. A text that was read has its letters, for each sign what else it can be (`alts`), the other readings of the whole text (`others`), a margin, and its doubts (`src/doubt.rs`): `Unknown`, `Bare`, `Turned`, `Coarse`, `Point`, `Framed`, `Crossed`, `Beside`. A sign that could not be read stands as `�`. A text is sure only when its margin is not narrow and it has no doubt.

## How it reads

1. `pieces.rs`, `blobs.rs`, `heads.rs`: ink that hangs together is a piece. What is larger than a letter can be is a line of the drawing. A filled triangle on a line is the head of an arrow.
2. `rows.rs`, `draft.rs`: pieces of like height beside each other are a row, level, on its side or aslant. Small marks go to the row at which they stand. Pieces above each other are one sign; a ring or box around a sign is set apart.
3. `look.rs`, `paint.rs`, `frame.rs`: each sign becomes a picture of 24 × 24 places and five numbers that say how high and wide it is and where it stands in its row. From here on the three kinds of ink are the same.
4. `judge.rs`, `net.rs`, `kept.rs`: two witnesses. A small network (165,664 bytes) and 3,994 kept examples with a distance map (323,522 bytes). A sign is sure only when both name it.
5. `settle.rs`, `line.rs`: the row decides what a shape cannot: 0/O/o, 1/I/l, a large or a small letter, where a word ends.
6. `read.rs`, `turn.rs`, `alone.rs`, `claim.rs`: a row that does not read is tried from its other end; what stands alone is judged by the whole page; each doubt is put into the claim.

## The numbers of the network: how they are made again

Only made-up letters: the ten open fonts of `tests/charts`, the strokes of `tests/signs` and of `tests/sheets`. No drawing of a person.

    python3 -I slices/02-letters/tests/shapes.py              the shapes, into target/letters/shapes.pack (SHA-256 begins 88723f49)
    cd slices/02-letters && cargo run --release --example teach -- ../../target/letters/shapes.pack <folder> --seed 1 --steps 40000

It runs on the processor, about four minutes for 40,000 steps on a laptop, and writes `letters.bin` (165,664 bytes: the network, about 41,000 numbers of four bytes) and `examples.bin` (323,522 bytes: the 3,994 kept examples), which are copied into `src/`. The same shapes, seed and steps give the same bytes on the same computer and compiler: twice on one computer they did, compared byte by byte at 400 steps. On 20,000 made-up letters that the teaching did not see, the network of `src/` alone is wrong for 200; of the 18,646 that it calls sure from 0.98 on, 26 are wrong. That is why it is never the only witness.

`examples/teach` is the program of the first round, as it was in commit 3f25a160, file for file: the one that the numbers in `src/` are said to come from.

**Not solved: the network in `src/` could not be made again.** Checked on 2026-12-29 on one Mac with Rust 1.99.1, with the shapes above (their SHA-256 came out the same, from `tests/charts`, `tests/signs` and `tests/sheets` as they are in `main`), seed 1 and 40,000 steps:

| file | made again | in `src/` | |
|---|---|---|---|
| `examples.bin` | 323,522 bytes, SHA-256 begins 13c77796 | 323,522 bytes, begins 13c77796 | **the same bytes** |
| `letters.bin` | 165,664 bytes, begins 3cef9a08 | 165,664 bytes, begins 0db8bdf2 | **not the same**: 133,120 bytes differ |

What was tried to find the cause: the whole tree of commit 3f25a160, built and run for itself, gives the same network as the program here (begins 3cef9a08), so no change since then is the cause. With 30,000 steps, which the program takes when none are named, the network is yet another one (begins b4e4b256). The network that was made again is near the one in `src/` and not the same: wrong for 232 of 20,000 made-up letters, and 28 wrong of the 18,539 that it calls sure from 0.98 on. The file in `src/` came with the first commit of the crate and was never changed. So it was made with other settings, by a state of the program that was never committed, or on another computer or compiler; which of these is not known. Two ways out, and neither is taken here: find what made it, or put the network that the program makes in its place and measure every table of this page again with it. Until then a reader of this page cannot check that the published numbers come from made-up letters alone.

### The teaching that was tried and not taken

`examples/teach_tried` is the teaching of the second round, kept as it was run; it shares the steps of the learning (`teach/learn.rs`) with `examples/teach`. It added our own lettering by hand (`teach_tried/pen.rs`: skeletons of upright and slanted lettering, an open 4, a 1 of one stroke, a 7 with a bar, written by a pen that wobbles and changes its size, lean and width), a point or comma that hangs on a digit, a line beside or through a digit (`teach_tried/make.rs`), and wear (`teach_tried/wear.rs`: uneven light, faint and broken strokes, thick strokes, fax dots, blocks). It was run with seed 1, twice: 30,000 steps, then with milder wear 60,000 steps. Its numbers were **worse on what we can measure and were not taken**:

| with 60,000 steps | the numbers of `src/` | the teaching that was tried |
|---|---|---|
| made-up sheets: texts right | 3,502 | 3,384 |
| made-up sheets: WRONG without a mark | 2 | 7 |
| texts by hand: right | 1,506 | 1,420 |
| worn sheets, paper grain: right | 985 | 925 |
| worn sheets, uneven light: right | 1,046 | 996 |
| the doors: right | 569 | 581 |

On worn sheets fewer were right for each kind that was run; only the doors gained. Not solved: why more kinds of hand make the hands of `tests/sheets` worse; our guess is that the network is too small for both, and that is not tried. Its `examples.bin` has 326,681 bytes. Never name `src` as its folder.

The fonts of hand lettering in the shapes are Architects Daughter and Reenie Beanie, both under the SIL Open Font License 1.1 (`tests/charts/FONTS.md` names each of the ten fonts with its source and licence); they were in the first round already.

## The trial that chose the way

The signs of `tests/signs` (branch `issue-301-signs`, 1,581 cases with our two doors for strokes and filled letters), with the same pieces and rows:

| Way | right | marked | none | WRONG without a mark |
|---|---|---|---|---|
| ink in zones against kept examples | 109 | 1,463 | 8 | 1 |
| distance map against kept examples | 104 | 1,469 | 8 | 0 |
| the network alone | 592 | 893 | 93 | 3 |
| **the network and the distance map** | **581** | **906** | **94** | **0** |

The examples alone are nearly never sure. The network alone is right most often and wrong in silence three times. Both together lose 11 right answers and no wrong one is left. The zones stay in the code for this trial only (`--way zones`).

By door, with both (font / by hand, counted apart): letters 63 of 158 / 206 of 448 right; words 3 of 18 / 21 of 52; symbol 0 of 20 / 12 of 77; strokes 14 of 81 / 18 of 97; beside 30 of 111 / 36 of 132; filled 8 of 37; our door letters-strokes 5 of 13 / 132 of 257; letters-filled 33 of 80. What main does today on the six doors that it has (1,231 cases, from `known.json` of that branch): 584 right, 297 unsure, 139 none, **211 WRONG**. The doors `symbol` and `strokes` ask main only whether a sign is one of the 14 characteristics; here a sign that is none of them is judged as a sign.

## The made-up sheets, with the true input

`tests/sheets` of the branches `issue-266-steps`, `issue-266-charts` and `issue-301-standard-cases`: 12 parts, 36 sheets for each style, 8,741 label texts. The input is what the labels say that slice 1 hands on (`tests/truepage.py`).

| | right | right, marked | asked | wrong, marked | WRONG without a mark | texts |
|---|---|---|---|---|---|---|
| main today (screenshots not measured) | 4,539 | 0 | 1,987 | 0 | **967** | 7,493 |
| this slice, first round | 3,524 read + 2,796 named = 6,320 | 729 | 1,450 | 223 | **21** (19 texts, 2 invented) | 8,741 |
| this slice, lines taken out | 3,483 read + 2,796 named = 6,279 | 777 | 1,450 | 232 | **3** | 8,741 |
| first round, judged by the judge of now | 3,524 read + 2,796 named = 6,320 | 729 | 1,507 | 169 | **18** (16 texts, 2 invented) | 8,741 |
| **this slice, second round** | 3,502 read + 2,796 named = **6,298** | 774 | 1,506 | 161 | **2** | 8,741 |

The judge changed in the second round (`tests/score.py`): an answer and a label are paired best first, words are joined only when they stand beside each other, and a sure answer that differs from its label and has a marked leftover beside it counts as marked. That is why the first round is given twice. The two rows above the last two are those of the judge as it was.

By style, second round (right / right, marked / asked / wrong, marked / WRONG): hand, by hand 772 / 194 / 240 / 29 / 1; lines, by hand 196 / 54 / 135 / 29 / 0; lines, plain 370 / 47 / 10 / 3 / 0; no-table, by hand 307 / 41 / 52 / 13 / 0; no-table, plain 704 / 90 / 31 / 8 / 0; scan, by hand 120 / 36 / 166 / 9 / 0; scan, plain 439 / 125 / 332 / 21 / 0; screenshot, by hand 111 / 32 / 165 / 22 / 1; screenshot, plain 369 / 146 / 375 / 27 / 0; strokes 60 / 5 / 0 / 0 / 0 and 1,202 named; tidy 54 / 4 / 0 / 0 / 0 and 1,214 named. Main reads the style `hand` from the names in the file (1,236 right); here its letters are read by their shape.

Fewer texts are right without a mark than in the first round (3,483 after 3,524): a text that a line of the drawing touches or crosses now gets the mark `Crossed`, also where it was read right.

**The 2 that are left, and are not solved:** `STEPPED PIN` by hand, where two letters touch and are read as one sure letter; `2.125` by hand in a screenshot, where the point hangs on the 2 and the two are read as a sure 2. Both need signs that touch in the teaching; the teaching that has them was tried and not taken (above).

### Lettering by hand, counted apart

Texts of the sheets whose letters are by hand (2,891; the 166 that the PDF names are left out of "right"): first round 1,500 right, second round **1,506**, 2 wrong without a mark (the two above). In the doors, signs by a hand: 413 right, 588 unsure, 62 none, 0 wrong of 1,063. The second round did not make lettering by hand better: what it built for it is in the teaching that was not taken. Fractions with a slanted or level bar and degree signs are not in the made-up sheets, so nothing is measured for them.

### The signs of a size, one by one

A number is worth more than a word. For each text that is a size, the judge counts its signs apart (texts that the PDF names are left out):

| sign | plain: right | right, marked | marked | WRONG | all | by hand: right | right, marked | marked | WRONG | all |
|---|---|---|---|---|---|---|---|---|---|---|
| digits | 3,000 | 980 | 264 | 0 | 4,244 | 2,361 | 846 | 301 | 0 | 3,508 |
| points | 395 | 122 | 20 | 0 | 537 | 277 | 134 | 40 | **1** | 452 |
| diameter signs | 246 | 56 | 2 | 0 | 304 | 88 | 111 | 4 | 0 | 203 |
| plus-minus signs | 60 | 3 | 3 | 0 | 66 | 37 | 4 | 5 | 0 | 46 |
| fraction bars, degree signs | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

In a number with a point a ring is a zero and a bar is a one, whatever the shape said (`decimal.rs`): no word is written so. A dash behind the last digit of a row is never sure, and in a picture a dash before the first digit is not sure either: it can be what is left of a dimension line, and a minus is worth too much to guess it.

### Fonts that the teaching never saw

The doors (1,581 signs), by where the letters are from:

| letters | right | unsure | none | WRONG | all |
|---|---|---|---|---|---|
| a font that the teaching never saw (9 fonts) | 57 | 96 | 13 | 0 | 166 |
| a font that the teaching has (4 fonts) | 40 | 72 | 7 | 0 | 119 |
| a hand | 413 | 588 | 62 | 0 | 1,063 |
| our own strokes | 59 | 173 | 1 | 0 | 233 |
| all (first round: 581 right, 0 wrong) | 569 | 929 | 83 | 0 | 1,581 |

A font that was never seen is read as often as one that was taught (34 % each), and never wrong in silence. 12 answers fewer are right than in the first round; they are marked now, none is wrong.

## Text that hangs together with a line

In a picture, ink that is much longer than a letter is high goes through three steps before it is cut into pieces (`lines`, `arcs`, `mend`). Straight lines are found as runs of ink along the pixel lines of each slope, with one pixel of play to each side; a stroke that stands at a line and goes on beside it is kept. Arcs are circles through three pixels of the ink that many other pixels lie on, fitted by least squares. What was taken between two pieces of ink that stayed is put back, so that a 4 keeps its bar where a line ran through it. In a vector page a straight stroke that is more than three capitals long is a line of the drawing and is not joined with the signs that it crosses (`through`). What is left of a line at the end of a row is no sign of it (`stubs`). A row with ink that was cut, with ink taken out of its box, or with a line through it gets the mark `Crossed`; a row of three signs or more that was cut and cannot be read is handed on with that mark, not dropped.

## Input that is damaged on purpose

`tests/damage.py` damages one label text of each sheet: a letter of another size, a stroke missing, a line through the text; in pictures a blot, a line, or half a letter erased. Of the 860 damaged texts (621 of them named, where the damage does not reach the letters):

| | right | right, marked | asked | wrong, marked | WRONG without a mark |
|---|---|---|---|---|---|
| first round | 96 | 23 | 46 | 27 | **49** (47 texts, 2 invented) |
| lines taken out | 50 | 75 | 62 | 43 | **9** |
| first round, judged by the judge of now | 96 | 23 | 46 | 27 | **49** |
| **second round** | 51 | 75 | 60 | 43 | **10** |

**The 10 that are left, and are not solved:** 6 texts in pictures that were erased by half (five digits that stand alone and a `30`): what is left is smaller than a sign and is dropped with the specks of the page. 3 where a stroke is missing and what is left is another text that is whole (`14` without its 1, `1.250` without its 1, a `44` whose first 4 is a clean 1): nothing on the page says that ink is gone. 1 `2X` with a letter of another size that is read as `2x`.

## Paper that was used

`examples/wear.rs` wears the pictures of a made-up sheet as a real sheet is worn, with the truth of the sheet unchanged; `tests/run.py sheets --worn KIND` judges the reader on it. The styles `scan` and `screenshot` (2,496 texts) for each kind, right without a mark and WRONG without a mark (texts and invented ones together), both rounds by the judge of now:

| wear | first round: right | WRONG | second round: right | WRONG |
|---|---|---|---|---|
| as made | 1,067 | 9 | 1,039 | **1** |
| paper grain and fibres | 1,017 | 11 | 1,004 | **3** |
| uneven light and a shadow | 582 | 672 | 1,046 | **1** |
| half of the sheet in faint ink | 713 | 609 | 834 | **21** |
| thin strokes with gaps | 659 | 62 | 612 | **23** |
| thick strokes that run together | 279 | 106 | 244 | **46** |
| blueprint, light on dark | 1,042 | 11 | 1,019 | **3** |
| fax: black and white, ragged, dots | 626 | 26 | 577 | **12** |
| JPEG blocks | 410 | 55 | 393 | **20** |
| 100 pixels to the inch | 400 | 49 | 387 | **19** |
| 300 pixels to the inch | 1,007 | 19 | 974 | **3** |
| 600 pixels to the inch | 744 | 16 | 734 | **4** |

What does it (`paper.rs`, `blobs.rs`): the level of the paper is measured in fields and the light is evened before ink is told from paper; the bound between ink and paper lies below the grain of the paper (its most common grey less 3.5 times its spread); a sheet with a dark ground and a light tail is a blueprint and is turned; a second, lighter ink is taken where its pixels hang together and lie away from the dark ink; each sign is seen with the depth of its own ink.

**Not solved, and wrong without a mark on worn sheets.** Most of them are texts that are lost whole, mostly short numbers, with nothing handed on at their place: in faint ink where the ink comes near the grain of the paper, with broken strokes where the pieces are as small as specks, with thick strokes, JPEG blocks and 100 pixels to the inch where a text runs together into one blot that is taken for a part of the drawing. The others: a number that lost its point (`2.000` read as `2000`, in faint ink, JPEG blocks and at 100 pixels to the inch), a speck read as a point (`16.`, `.15`), a first digit lost (`15` read as `5`), what is left of a line read as a dash before a letter (`-R14`), a list number lost before its note, and with thick strokes five numbers that stand nowhere (`15`, `11`, `17`) made from lines of the drawing. Silent wrong answers fell to between a half and a hundredth of the first round, and no kind is at 0: **the aim of 0 is not reached.** Right answers are a little fewer than in the first round for most kinds, because more texts get a mark.

## From a real file

`examples/read_file.rs FILE [PAGE]` opens one PDF, PNG or JPEG and prints one line of JSON: for each text its letters, its `place` on the page of the file (points from the top left corner, `[left, top, right, bottom]`), its `height`, its `angle` (degrees against the clock), whether it is `sure`, its `doubts`, and what else it can be (`signs`: another sign at one place; `texts`: another whole text). The page comes with its size in points, how many pixels go on an inch and whether the file says so (a picture that does not say it is taken as 200), and how the picture was turned before it was read.

- A page of a PDF is painted at 300 pixels to the inch (fewer when the page is very large) and read as a picture. The letters that the PDF names are not used here: that is what slice 1 hands on, and the adapter from `reader::Page` is still to be written.
- A picture that lies askew by up to 8 degrees is set level first (`file/upright.rs`: the slope at which the ink, summed along rows and columns, has the sharpest peaks). A sheet on its side or on its head is found from what was read: when most letters of the rows that read stand another way, the picture is turned by quarters and read again. The places and angles in the answer are those of the file as it came.
- Limits: a file of at most 64 MB, a picture with sides of at most 20,000 pixels, at most 40 million pixels kept (a larger picture is made smaller), and 120 seconds (`--seconds`), after which the answer is a refusal with its reason.
- An A3 page at 300 pixels to the inch (17 million pixels) takes 0.9 to 1.5 seconds on one core of a desktop processor with the painting of the PDF, and 115 MB at its peak; 2 to 3 seconds when it has to be turned and read again.
- The three crates that open the files (hayro, png, zune-jpeg) are dependencies of this example only (`[dev-dependencies]`): the library keeps `sheet` as its one dependency.

**The private real files, counts only** (181 files, none refused; what is right is not known, as nobody wrote down what stands on them, and they were never used for the teaching):

| kind of file | files | texts | sure | marked |
|---|---|---|---|---|
| PDF, drawn with lines and letters | 102 | 8,235 | 1,987 | 6,248 |
| PDF with a large picture and letters | 58 | 4,816 | 1,133 | 3,683 |
| pictures (PNG, JPEG) | 21 | 568 | 74 | 494 |

About one text in four is sure in a PDF and one in eight in a picture; the rest goes on with its mark and what it can be. In the pictures of one folder the sure texts rose from 32 to 60 with the paper rules of this round. No page was found by our rough rule to be a scan without letters in the file. Lettering by hand on real sheets cannot be counted apart without labels, and is not.

Tried with made-up sheets turned by one, two and three quarters and askew by 1.3, 2.5 and 4 degrees (`--try QUARTERS DEGREES` turns the picture first): each was set upright, and the places agree with those of the sheet that stands upright.

## What it cannot do

- A text whose ink hangs together with a line is marked, and often not read: of the 47 damaged texts that were wrong in silence, 8 are now right with a mark, 16 are asked and 15 are wrong with a mark.
- A digit alone of which half is gone, and a text that lost a whole stroke and still reads as a text: see above.
- Letters that touch each other come out as `�`.
- Signs of tolerance frames, welds and surfaces come out as `�` or with `Framed`, not as what they are.
- A fraction with a level bar and a number above another come out as rows of their own.
- Real sheets: three texts of four get a mark (above), and how many of the sure ones are right is not known. Private files have no labels; a set of real scans with labels that may be published is what is missing most.
- Lettering by hand is not better than in the first round, and the teaching with our own pen strokes was not taken (above). Fractions, degree signs, commas as short strokes and a 7 with a bar have shapes in the teaching code and no test that measures them.
- Worn paper: faint ink, broken and thick strokes, fax and JPEG still give wrong answers without a mark (the table above).
- `read_file` paints a PDF and reads the picture: the letters that the file names are not used, the checks of `reader` for a hostile PDF are not applied (only the limits above), and the turn that a JPEG names in its EXIF data is not read.
- A dash before a number in a picture is never sure, so a true minus always gets a mark.
- How many marked texts stand where the labels have none is not counted by the judge: a mark too many costs a person a look and is not in the tables above.

## The tools

    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test        in slices/02-letters
    cargo build --release --examples
    python3 -I slices/02-letters/tests/doors.py pack --signs <tests/signs>              the doors, into target/letters/doors
    python3 -I slices/02-letters/tests/run.py doors --signs <tests/signs> [--way net]
    python3 -I slices/02-letters/tests/sheets.py pack ...                               the sheets, into target/letters/sheets
    python3 -I slices/02-letters/tests/run.py sheets [--damaged 1] [--worn faint]
    cargo run --release --example read_file -- FILE [PAGE]                              a real PDF, PNG or JPEG
    python3 -I slices/02-letters/tests/test_score.py                                    the judge judges itself

`examples/read_file` reads a real file (above). `examples/ask` reads a pack and prints one line of JSON for each page; `examples/trace` shows the pieces and rows of a page. The judges are Python and share no code with the reader. `tests/pairs.rs` holds the pairs that are easily taken for each other (the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø, ± and +) on `tests/pairs.pack`.

The form of a pack: `case <name> [words]`, `size <w> <h>`, `cap <points>`, `s <pen> x,y ...` a stroke, `f x,y ... ; x,y ...` a filled shape with its outlines, `p <w> <h> <offset> a b c d e f` a picture whose pixels are in `<pack>.bin`, `n <left> <top> <right> <bottom> <text>` a named text, `end`.

## For the slice that follows

Slice 3 gets `Vec<Found>`: the claims with their doubts, and `turned`. It may close `Framed` (a balloon, a datum in its box), `Bare` and `Beside` when it knows what the text is, and it chooses among `alts` and `others` when a number has to be a number. Connected is it by an adapter from `reader::Page` to `Page` of this crate, which has to bring the filled outlines with all their corners and the pictures; the list `Doubt` then moves into `sheet`.
