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

It runs on the processor and writes `letters.bin` and `examples.bin`, which are copied into `src/`. On 20,000 made-up letters that the teaching did not see, the network alone is wrong for 200; of the 18,646 that it calls sure from 0.98 on, 26 are wrong. That is why it is never the only witness.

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

By style, this slice (right / right, marked / asked / wrong, marked / WRONG): hand, by hand 771 / 195 / 240 / 29 / 1; lines, by hand 196 / 54 / 136 / 28 / 0; lines, plain 369 / 48 / 10 / 3 / 0; no-table, by hand 306 / 42 / 52 / 13 / 0; no-table, plain 702 / 92 / 31 / 8 / 0; scan, by hand 121 / 34 / 150 / 26 / 0; scan, plain 426 / 123 / 303 / 65 / 0; screenshot, by hand 111 / 32 / 156 / 31 / 1; screenshot, plain 367 / 148 / 372 / 29 / 1; strokes 60 / 5 / 0 / 0 / 0 and 1,202 named; tidy 54 / 4 / 0 / 0 / 0 and 1,214 named. Main reads the style `hand` from the names in the file (1,236 right); here its letters are read by their shape.

Fewer texts are right without a mark than in the first round (3,483 after 3,524): a text that a line of the drawing touches or crosses now gets the mark `Crossed`, also where it was read right.

**The 3 that are left, and are not solved:** `STEPPED PIN` by hand, where two letters touch and are read as one sure letter; `2.125` in a screenshot, where the point hangs on the 2 and the two are read as a sure 2; `PROJECTION` in a screenshot, where the judge finds no answer at the place of the word. The first two need examples of signs that touch in the teaching.

## Text that hangs together with a line

In a picture, ink that is much longer than a letter is high goes through three steps before it is cut into pieces (`lines`, `arcs`, `mend`). Straight lines are found as runs of ink along the pixel lines of each slope, with one pixel of play to each side; a stroke that stands at a line and goes on beside it is kept. Arcs are circles through three pixels of the ink that many other pixels lie on, fitted by least squares. What was taken between two pieces of ink that stayed is put back, so that a 4 keeps its bar where a line ran through it. In a vector page a straight stroke that is more than three capitals long is a line of the drawing and is not joined with the signs that it crosses (`through`). What is left of a line at the end of a row is no sign of it (`stubs`). A row with ink that was cut, with ink taken out of its box, or with a line through it gets the mark `Crossed`; a row of three signs or more that was cut and cannot be read is handed on with that mark, not dropped.

## Input that is damaged on purpose

`tests/damage.py` damages one label text of each sheet: a letter of another size, a stroke missing, a line through the text; in pictures a blot, a line, or half a letter erased. Of the 860 damaged texts (621 of them named, where the damage does not reach the letters):

| | right | right, marked | asked | wrong, marked | WRONG without a mark |
|---|---|---|---|---|---|
| first round | 96 | 23 | 46 | 27 | **49** (47 texts, 2 invented) |
| lines taken out | 50 | 75 | 62 | 43 | **9** |

**The 9 that are left, and are not solved:** 5 digits that stand alone and were erased by half: what is left is smaller than a sign and is dropped with the specks of the page. 3 where a stroke is missing and what is left is another text that is whole (`14` without its 1, `1.250` without its 1, a `44` whose first 4 is a clean 1): nothing on the page says that ink is gone. 1 `2X` with a letter of another size that is read as `2x`.

## From a real file

`examples/read_file.rs FILE [PAGE]` opens one PDF, PNG or JPEG and prints one line of JSON: for each text its letters, its `place` on the page of the file (points from the top left corner, `[left, top, right, bottom]`), its `height`, its `angle` (degrees against the clock), whether it is `sure`, its `doubts`, and what else it can be (`signs`: another sign at one place; `texts`: another whole text). The page comes with its size in points, how many pixels go on an inch and whether the file says so (a picture that does not say it is taken as 200), and how the picture was turned before it was read.

- A page of a PDF is painted at 300 pixels to the inch (fewer when the page is very large) and read as a picture. The letters that the PDF names are not used here: that is what slice 1 hands on, and the adapter from `reader::Page` is still to be written.
- A picture that lies askew by up to 8 degrees is set level first (`file/upright.rs`: the slope at which the ink, summed along rows and columns, has the sharpest peaks). A sheet on its side or on its head is found from what was read: when most letters of the rows that read stand another way, the picture is turned by quarters and read again. The places and angles in the answer are those of the file as it came.
- Limits: a file of at most 64 MB, a picture with sides of at most 20,000 pixels, at most 40 million pixels kept (a larger picture is made smaller), and 120 seconds (`--seconds`), after which the answer is a refusal with its reason.
- An A3 page at 300 pixels to the inch (17 million pixels) takes 0.9 to 1.5 seconds on one core of a desktop processor with the painting of the PDF, and 115 MB at its peak; 2 to 3 seconds when it has to be turned and read again.
- The three crates that open the files (hayro, png, zune-jpeg) are dependencies of this example only (`[dev-dependencies]`): the library keeps `sheet` as its one dependency.

Tried with made-up sheets turned by one, two and three quarters and askew by 1.3, 2.5 and 4 degrees (`--try QUARTERS DEGREES` turns the picture first): each was set upright, and the places agree with those of the sheet that stands upright.

## What it cannot do

- A text whose ink hangs together with a line is marked, and often not read: of the 47 damaged texts that were wrong in silence, 8 are now right with a mark, 16 are asked and 15 are wrong with a mark.
- A digit alone of which half is gone, and a text that lost a whole stroke and still reads as a text: see above.
- Letters that touch each other come out as `�`.
- Signs of tolerance frames, welds and surfaces come out as `�` or with `Framed`, not as what they are.
- A fraction with a level bar and a number above another come out as rows of their own.
- The private real drawings were not measured: the tools here read only the PDFs that our generators write, and no picture format. So how many marks real sheets get is not known.
- How many marked texts stand where the labels have none is not counted by the judge: a mark too many costs a person a look and is not in the tables above.

## The tools

    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test        in slices/02-letters
    cargo build --release --examples
    python3 -I slices/02-letters/tests/doors.py pack --signs <tests/signs>              the doors, into target/letters/doors
    python3 -I slices/02-letters/tests/run.py doors --signs <tests/signs> [--way net]
    python3 -I slices/02-letters/tests/sheets.py pack ...                               the sheets, into target/letters/sheets
    python3 -I slices/02-letters/tests/run.py sheets [--damaged 1]
    python3 -I slices/02-letters/tests/test_score.py                                    the judge judges itself

`examples/read_file` reads a real file (above). `examples/ask` reads a pack and prints one line of JSON for each page; `examples/trace` shows the pieces and rows of a page. The judges are Python and share no code with the reader. `tests/pairs.rs` holds the pairs that are easily taken for each other (the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø, ± and +) on `tests/pairs.pack`.

The form of a pack: `case <name> [words]`, `size <w> <h>`, `cap <points>`, `s <pen> x,y ...` a stroke, `f x,y ... ; x,y ...` a filled shape with its outlines, `p <w> <h> <offset> a b c d e f` a picture whose pixels are in `<pack>.bin`, `n <left> <top> <right> <bottom> <text>` a named text, `end`.

## For the slice that follows

Slice 3 gets `Vec<Found>`: the claims with their doubts, and `turned`. It may close `Framed` (a balloon, a datum in its box), `Bare` and `Beside` when it knows what the text is, and it chooses among `alts` and `others` when a number has to be a number. Connected is it by an adapter from `reader::Page` to `Page` of this crate, which has to bring the filled outlines with all their corners and the pictures; the list `Doubt` then moves into `sheet`.
