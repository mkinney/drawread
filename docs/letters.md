# How it reads, and how well

One reader for letters, digits and signs that come as strokes of a pen, as filled shapes or as pixels of a picture. It was made in [pdf2sc](https://github.com/mkinney/pdf2sc) ([#309](https://github.com/mkinney/pdf2sc/issues/309)) and moved here with its history. **Issue numbers on this page are those of pdf2sc.**

## What goes in and what comes out

In: `Page`: the strokes with their pen, the filled outlines, the pictures as grey pixels, the texts that the file names (each with the box of its capitals), and the height of a capital where the one who asks knows it. Points are counted from the top left, y goes down. A page with too much on it or with broken numbers is refused with `Refusal`, never read halfway.

Out: `Reader::read` gives an `Answer` with one `Text` for each text: its letters, its `area`, the `angle` by which it is turned, and how far it is ahead of the second best (`margin`). `alts` says what else single signs can be, `others` what else the whole text can say, and `doubts` what is open about it: `Unknown`, `Bare`, `Turned`, `Coarse`, `Point`, `Framed`, `Crossed`, `Beside`, `Joined`, `Limit`, `Unusual` (`src/doubt.rs` says what each means). A sign that could not be read stands as `�`. A size and its limits are texts of their own, and `limit_of` says which text a limit belongs to. A text that the file names goes through as it came. A text is sure only when its margin is not narrow and it has no doubt.

## How it reads

1. `pieces.rs`, `blobs.rs`, `heads.rs`: ink that hangs together is a piece. What is larger than a letter can be is a line of the drawing. A filled triangle on a line is the head of an arrow.
2. `rows.rs`, `draft.rs`: pieces of like height beside each other are a row, level or on its side. `slope.rs`, `aslant.rs`, `chain.rs`: where they stand like stairs, their heads and feet show the direction of the row, and `both.rs` says what of it goes out ([below](#at-any-angle)). Small marks go to the row at which they stand. Pieces above each other are one sign; a ring or box around a sign is set apart.
   `limits.rs`: digits at most 0.82 as high as those of the number before them, with a gap of a quarter of its height or more, are a limit of that number and a row of their own. Its rings are zeros, and it is read by its own height. One ring alone whose middle lies in the upper 0.4 of the number, with no small sign below it, goes to that number as its degree sign. Without the gap they stay in the number, with a mark and the other reading.
   `settled.rs`: that choice is sure only when exactly one reading fits all that stands at the number ([below](#a-small-ring-at-the-head-of-a-number)).
3. `look.rs`, `paint.rs`, `frame.rs`: each sign becomes a picture of 24 × 24 places and five numbers that say how high and wide it is and where it stands in its row. From here on the three kinds of ink are the same.
4. `judge.rs`, `net.rs`, `kept.rs`: two witnesses. A small network (165,664 bytes) and 3,994 kept examples with a distance map (323,522 bytes). A sign is sure only when both name it.
5. `settle.rs`, `line.rs`: the row decides what a shape cannot: 0/O/o, 1/I/l, a large or a small letter, where a word ends. `gap.rs`, `whole.rs`: whether the gap at a decimal point is a blank, and `twice.rs`: what may be sure on a page where that joined a number ([below](#the-room-at-a-decimal-point)). A zero that stands only among letters which look the same large and small (`0Z`) stays unsure. `decimal.rs`, `rings.rs`, `form.rs`, `alike.rs`: a digit that comes out of a letter, or a letter out of a digit, needs a second witness ([below](#letters-and-digits-that-look-alike)).
6. `read.rs`, `turn.rs`, `alone.rs`, `claim.rs`: a row that does not read is tried from its other end; `stands.rs`: where a row reads both ways round, the page says how it stands; what stands alone is judged by the whole page; `joined.rs`: a sign that is wider than its like can be two, and two texts can be one number; each doubt is put into the claim. `weak.rs`: last of all in a row, a sure letter of a picture that shows a weak stroke of another letter loses its "sure" ([below](#letters-with-one-weak-stroke)).
7. `sure.rs`, `ends.rs`, `torn.rs`: the one test of [what "sure" means](#what-sure-means), at the place where the answer goes out.
8. `table.rs`, `callout.rs`, `usual.rs`: after that test, a thread or a number drill that is not in the list of the usual ones gets a mark ([below](#threads-and-drills-that-are-usual)).

## What "sure" means

**A text is sure only when the page allows no other reading of it that is nearly as good.** The doubts of the steps above are about single signs and rows. At the end, when all texts of the page are known, `sure.rs` asks each text that is still sure for the other readings:

| what else it can be | asked | example |
|---|---|---|
| another turn of the same ink | `ends.rs`: the text is a size only from its other end; or it is one both ways round and nothing on the page says which; or more of the other rows stand the other way ([below](#at-any-angle)) | `LS` and 51, `(E6)` and (93), a 6 alone |
| another split of the same signs | a gap between two digits that is at least 0.45 of a digit, and 0.25 wider than the narrowest one of its number; of two digits alone more than 0.72, or 0.6 without the room of a 1; a number with two points | `1121` and 11 21, `1.52.5` |
| another sign for the same strokes | a letter before a degree sign, or alone behind it | `S°` and 5°, `°S` and 5° from its other end |
| a neighbour that can be a part of it | a small mark beside a number, in no sure text: its point, comma or minus | `02` and .02 |
| ink that was not read, on the same two lines | at most 3 capitals away, head and foot within 0.08 | `21.1` whose `M6` is lost |
| the rest of a text that came apart | `torn.rs`: a sign that binds (±, -, / or a comma) at the one side and a digit at the other, less than a capital apart; or a count with its X, `Ø`, `R`, `M`, `SR`, `CR` or `SØ` as a text of its own, and a number behind it | `135` and `-135`, `38,` and `2`, `2x` and `.787` |
| the rest of a text that a line runs through | `hidden.rs`: ink of a sign in its row that is in no text ([below](#the-rest-of-a-value)) | a `2` of `24` |
| a slim sign that a line hides | `hidden.rs`: ink where a point, a minus or a 1 would stand, before the number, between two signs or behind the last one, and that no sure text explains ([below](#a-line-at-a-slim-sign)) | `315` and .315, `Ø315` and Ø.315, `25` and 251 |

**It only takes sureness away.** It changes no letter, no place and no angle, and a claim has no way to take a doubt away: so nothing can be sure that was not sure before. `stands.rs` still asks which way a row stands while the page is read, because a text that is sure or not changes what is read beside it; what is asked at the end changes nothing else.

`tests/judge/sure.py` draws each example that the reviews left in the open issues, 652 pages. On 277 of them a text was sure and wrong, and on 18 a text was gone without a mark. Now it is 7 and 0, by name in [known-sure.txt](../tests/judge/known-sure.txt). `tests/judge/surer.py` holds two builds against each other on pages by chance: 24,000 of them (seed 20270101) against the build before gave 0 texts that are newly sure and 0 pages with another letter, place or angle. 1,248 texts were sure and wrong, and 299 are; 13,364 were sure and right, and 13,129 are. Two of three that lost it are a number like 6, 9 or 89 with nothing beside it that says how it stands.

**Not solved:** a blank that is hidden by a slanted digit (`2 .5` in a slanted font, [#24](https://github.com/mkinney/drawread/issues/24)); a point with more than 0.8 of a capital of room, where two texts are as likely ([#19](https://github.com/mkinney/drawread/issues/19)); a narrow blank before or behind a sign that is no digit (`62.7 M81` as `62.7M81`); parts of a text that is nearly level, at 5 to 30 degrees, or stands on its side so.

### The rest of a value

An edge of the part through `24` hangs together with the 4, and a 2 stays that looks whole. It was sure, and a wrong size ([drawread #60](https://github.com/mkinney/drawread/issues/60)). A sign on a line is no piece of its own, so `hidden.rs` looks at the picture itself: between the signs of a sure text, and at its two ends. At an end it has to be 0.4 of a capital high, begin within 0.55 of a capital and be 0.3 wide: a plain line across the row is slimmer, and one along it is lower, so a number between its two lines stays sure. Between two signs [the next rule](#a-line-at-a-slim-sign) asks for more. The doubt is `Crossed`.

Measured with one or two straight edges painted by chance through each of the 408 dimensions of [tests/cad](../tests/cad/README.md), at 100, 150 and 300 dots per inch, three times over (3,672 pictures): **61 were WRONG, 12 are.** The price: of 44 that were right and sure with an edge through them, 2 are. In 9 of the 12 the whole number hangs together with its edges and is read as one letter (`#`, `m`, `H`); in the others a sign is hidden in the edge or stands farther off.

In strokes and filled shapes a line takes no ink from a sign, and this is not asked.

### A line at a slim sign

A point, or a 1 that is a plain bar, is no wider than the line that runs through it, so the rule above does not see it: `.315` with an edge through its point was a sure `315`, a thousand times too large, and `251` with one through its last 1 a sure `25`. So one rule (`Place` in `hidden.rs`) asks for the ink at each place of a picture where a text could go on, in the direction of its row. Ink of a text with a doubt counts as well, as what is left of a line is often read as one.

- **Before a number,** less than 0.33 of a capital off, any ink counts that comes down into the lowest 0.3 of the row or is more than 0.25 high: a line across, aslant or along the feet, a corner, a line that ends there. Whether a point is hidden in it cannot be seen where the line is as thick as the point. Before a number that begins with a 1 it is 0.41, as a 1 is slimmer than its room.
- **From there to 0.65,** where the point of a typewriter stands, a plain line counts for nothing. It has to be wider at one height of the row than at another, by 0.05 of a capital and by more than a pixel, or to end or turn.
- **Between two signs,** such as an `Ø`, an `R`, a `±` or a bracket and its number, the same ink counts in the whole gap: no edge beside the number stands there. A prefix that came out as a text of its own, up to 1.6 capitals before the number, is one too.
- **Behind the last sign** of a text that ends in a digit, or in what a number can follow, only a 1 can be lost that changes the value, and a 1 is as high as the row. So ink counts that begins less than 0.41 off and is more than 0.85 of a capital high within the row. A line that ends in the row, one under it and a dimension line cost nothing.

Measured with a line to the middle of one slim sign, in up to nine ways and two widths, at 100, 150 and 300 dots per inch, level and on their side; a number in them is sure and WRONG (the script is not in the repository):

| the sign with the line | pictures | without the rule | with it before a number only | **now** |
|---|---|---|---|---|
| the first one: 14 values with a point, a minus, an Ø or a 1 | 9,072 | 767 | 88 | **72** |
| the one behind an `Ø`, `R`, `±` or `(`: 8 values | 2,880 | 115 | 85 | **0** |
| the last one, a 1: 8 values | 5,184 | 140 | 140 | **0** |
| the same three in eight other fonts, on which no limit was chosen | 12,096 / 3,780 / 6,912 | 1,047 / 149 / 301 | 164 / 103 / 301 | **156 / 2 / 12** |

The first three rows are in Arimo, PT Serif, Routed Gothic, Share Tech Mono, Courier Prime and PT Sans Narrow. No number of the rule was chosen on the other eight, but one of them, slanted, showed that the head of a 1 can stand farther off than its foot; before that was put in, 37 of the 6,912 were WRONG and not 12. With the whole drawing leaning by 3 to 65 degrees a line at the first sign left 448 of 4,536 WRONG, and 15 with the rule before a number; that was counted with other pictures, and not again for the two new places.

**The price:** a right number with an edge so close to it has a mark, as nobody can say that there is no point or 1 in the edge. Of the 1,404 dimensions of [tests/cad](../tests/cad/README.md) that were right and sure 6 have one: the `100` of FreeCAD's number 144, with an edge before it, and the `85` of its number 72, with an extension line right behind it, each at three resolutions. On five whole sheets of a CAD program at five resolutions ([#68](https://github.com/mkinney/drawread/pull/68)) none of the 602 texts that were right and sure lost it. Of a quarter of the [screenshots](../tests/shots/README.md) 150 of 11,136 lost it for an extension line right behind them (`85`, `30` and `120` of FreeCAD), and none for a line between two signs. Of the made-up sheets a `0.500` beside the tick of its dimension line did. On made-up pages an extension line less than 0.4 of a capital behind a right number always takes its "sure", and one 0.6 behind it never does.

**Not solved:**

- **A minus that lies along a dimension line** (14 of the 72). Any ink at half height would be the rule, but dimension lines end there: it took "sure" from 102 of the 1,082 sure texts of the made-up sheets that are pictures, so it was not taken.
- **A point of a typewriter that is hidden whole** (40 of the 72) in a plain line half a capital before its number, or stands still farther off: the same ink as an edge beside a number. A bound of half a pixel instead of a whole one took "sure" from ten more cells of title blocks.
- **A corner that ends in a 1 or an Ø on its side** can look like a 7 (18 of the 72, one of them as an `r`), and one at the last 1 of a size like a `k` (9 of the 12 in the other fonts) ([#72](https://github.com/mkinney/drawread/issues/72)).
- **The 1 of `2.1` in a thin typewriter font,** whose point went with it: a sure `2` in 3 of the 12.

## The numbers of the network: how they are made again

Only made-up letters: ten open fonts of `tests/fonts`, and the strokes of `tests/signs`, `tests/charts` and `tests/sheets`. No drawing of a person. All ten fonts are under the SIL Open Font License 1.1, each with its licence beside it, and [FONTS.md](../tests/fonts/FONTS.md) has their sources: Old Standard, Arimo, Questrial, Pathway Gothic One, Cousine, Courier Prime, Stardos Stencil, Routed Gothic, Architects Daughter and Reenie Beanie (the last two look like lettering by hand).

**The shapes are those of the tests as they were on 2026-12-29.** `tests/signs` got more signs after that; `--taught` leaves them out and looks at the sum of the rest (11,074 shapes, SHA-256 begins 88723f49).

    python3 -I tests/judge/shapes.py --taught
    cargo run --release --all-features --example teach -- target/letters/shapes.pack FOLDER --seed 1 --steps 40000

The second line runs for some minutes and writes two files into FOLDER, which are those of `src/`:

| file | what it is | bytes | SHA-256 begins |
|---|---|---|---|
| `letters.bin` | the network, about 41,000 numbers of four bytes | 165,664 | 0db8bdf2 |
| `examples.bin` | the 3,994 kept examples | 323,522 | 13c77796 |

**On Linux x86-64 both files come out byte for byte:** first recorded in [#309](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8208957998), and checked again on 2026-12-30 with Rust 1.100.1. On an ARM Mac the examples are the same and the network is another one of nearly the same quality (it begins 3cef9a08): the bytes depend on the kind of processor, or on the compiler and the mathematics library that come with it. The daily run of the CI makes the network again and compares it; a pull request does so only when it changes something that the network is made of.

On 20,000 made-up letters that the teaching did not see, the network alone is wrong for 211; of the 18,578 that it calls sure from 0.98 on, 26 are wrong. That is why it is never the only witness.

`examples/teach` is the program of the first round, as it was in commit 3f25a160.

### The teaching that was tried and not taken

`examples/teach_tried` is the teaching of the second round, kept as it was run; it shares the steps of the learning (`teach/learn.rs`) with `examples/teach`. It added our own lettering by hand (`teach_tried/pen.rs`: skeletons of upright and slanted lettering, an open 4, a 1 of one stroke, a 7 with a bar, written by a pen that wobbles and changes its size, lean and width), a point or comma that hangs on a digit, a line beside or through a digit (`teach_tried/make.rs`), and wear (`teach_tried/wear.rs`: uneven light, faint and broken strokes, thick strokes, fax dots, blocks). It was run with seed 1, twice: 30,000 steps, then with milder wear 60,000 steps. Its numbers were **worse on what we can measure and were not taken** (counted on the sheets and signs of 2026-12-29):

| with 60,000 steps | the numbers of `src/` | the teaching that was tried |
|---|---|---|
| made-up sheets: texts right | 3,502 | 3,384 |
| made-up sheets: WRONG without a mark | 2 | 7 |
| texts by hand: right | 1,506 | 1,420 |
| worn sheets, paper grain: right | 985 | 925 |
| worn sheets, uneven light: right | 1,046 | 996 |
| the doors: right | 569 | 581 |

On worn sheets fewer were right for each kind that was run; only the doors gained. Not solved: why more kinds of hand make the hands of `tests/sheets` worse; our guess is that the network is too small for both, and that is not tried. Its `examples.bin` has 326,681 bytes. Never name `src` as its folder.

## The trial that chose the way

The signs of `tests/signs` as they were on 2026-12-29 (1,581 cases with our two doors for strokes and filled letters), with the same pieces and rows:

| Way | right | marked | none | WRONG without a mark |
|---|---|---|---|---|
| ink in zones against kept examples | 109 | 1,463 | 8 | 1 |
| distance map against kept examples | 104 | 1,469 | 8 | 0 |
| the network alone | 592 | 893 | 93 | 3 |
| **the network and the distance map** | **581** | **906** | **94** | **0** |

The examples alone are nearly never sure. The network alone is right most often and wrong in silence three times. Both together lose 11 right answers and no wrong one is left. The zones stay in the code for this trial only (`--way zones`).

**Today `tests/signs` has more signs: 1,916 cases, 703 right, 1,124 unsure, 89 none, 0 WRONG.** (721 were right before [the test at the end](#what-sure-means): most of the 18 are a 6 or a 9 alone on its page.) Right by door (font / by hand): letters 84 of 216 / 268 of 610; words 3 of 18 / 23 of 52; symbol 0 of 20 / 12 of 77; strokes 14 of 81 / 18 of 97; beside 32 of 111 / 29 of 132; filled 9 of 37; our door letters-strokes 9 of 21 / 164 of 341; letters-filled 39 of 103.

One of the new signs showed a fault: `OZ` by hand was read as a sure `0Z`, at two doors. A zero among such letters is not sure now, and an O is a candidate. No other answer changed by it.

**The large set,** each sign at each size, angle and trouble, is counted in the daily run, in four parts whose sum is compared. Of 108,441 cases 35,671 are right, 66,011 unsure, 6,563 none and **196 WRONG** (36,675 and 221 before [the test at the end](#what-sure-means)). For [the rest of a value](#the-rest-of-a-value) 61 of the right ones have a mark that had none: letters beside or in a ring, an arrow or a triangle that was not read. [The list of threads](#threads-and-drills-that-are-usual) took "sure" from two right and two WRONG ones. And twelve right ones have a mark for [a line at a slim sign](#a-line-at-a-slim-sign): a `2`, a `7` and a `2X` beside a speck of two pixels, a `4` in a balloon by hand, and for ink between two of their signs four `SX`, a `CT`, a `CZR`, an `ACS` and a `.250`, all drawn by hand or rough. In return `25±.1`, `SR.25`, `±.005` and `⌴Ø.5` are no longer sure without their point. What is WRONG stands by name in [known-large.txt](../tests/judge/known-large.txt). Most are signs on their side that look like another sign that stands upright: 65 times a C as a counterbore, 14 times an L as the same, 17 times a W as a B. 3 lost their decimal point (`Ø.250` read as `Ø250`).

## The made-up sheets, with the true input

`tests/sheets` with 13 parts and 3 seeds: 39 sheets for each of seven styles, 9,502 label texts. The input is the ink that is drawn on the sheet (`tests/judge/truepage.py`). Counted on 2026-12-30:

| | right | right, marked | asked | wrong, marked | WRONG without a mark | texts |
|---|---|---|---|---|---|---|
| **the reader** | 3,628 read + 3,014 named = **6,642** | 1,182 | 1,498 | 179 | **1** | 9,502 |

By style (right / right, marked / asked / wrong, marked / WRONG): hand, by hand 795 / 293 / 224 / 35 / 1; lines, by hand 218 / 85 / 145 / 28 / 0 and 186 named; lines, plain 370 / 84 / 2 / 5 / 0 and 214 named; no-table, by hand 317 / 78 / 44 / 15 / 0; no-table, plain 735 / 151 / 7 / 12 / 0; scan, by hand 126 / 60 / 177 / 9 / 0; scan, plain 445 / 176 / 343 / 23 / 0; screenshot, by hand 123 / 52 / 174 / 23 / 0; screenshot, plain 382 / 194 / 382 / 29 / 0; strokes 60 / 5 / 0 / 0 / 0 and 1,314 named; tidy 57 / 4 / 0 / 0 / 0 and 1,300 named.

**The one that is left, and is not solved:** `STEPPED PIN` by hand, where I and N touch and are read as one sure N. It is 1.13 times as wide as an N of that hand, and hands vary by as much: a bound of 1.12 takes "sure" from 176 right texts and still does not find it. It needs signs that touch in the teaching; the teaching that has them was tried and not taken (above). It stands by name in [known.txt](../tests/judge/known.txt).

`2.125` in a screenshot, where the point hangs on the 2, has a mark now: that 2 is 1.3 times as wide as the others of its sheet (`Joined`, from 1.25 on; it takes "sure" from 3 right texts). The judge found one more when it began to tell `3 4` from `34` (a blank between two digits counts now): a 34 that came out as two sure texts. Two texts of digits with less room between them than between two words are marked.

How the rounds of the work compare was counted on the 36 sheets for each style that there were on 2026-12-29 (8,741 texts): first round 6,320 right and 18 wrong without a mark, second round 6,298 and 2. A few fewer are right, because a text that a line touches or crosses has a mark now, also where it was read right.

### Lettering by hand, counted apart

Texts of the sheets whose letters are by hand (3,208; the 186 of them that the PDF names are left out of "right"): **1,580** right, 1 wrong without a mark (above). In the doors, signs by a hand: 514 right, 728 unsure, 67 none, 0 wrong of 1,309. The second round did not make lettering by hand better: what it built for it is in the teaching that was not taken. Fractions with a slanted or level bar and degree signs are not in the made-up sheets, so nothing is measured for them.

**Real lettering by hand** is measured since [#477](https://github.com/mkinney/pdf2sc/issues/477), on 2,511 signs and 1,484 pairs, fractions, words, rows, numbers and sizes cut out of the public plates of 16 books, six of them for the test only. Of the signs 406 are right, 1,015 right with a mark, 642 wrong with a mark, **62 WRONG without a mark**, and for 386 nothing is read. Of 285 whole sizes 18 are right. Each sign is a page of its own there, so a 6 or a 9 is never sure; 463 were right before [the test at the end](#what-sure-means). [tests/hand/README.md](../tests/hand/README.md) has the tables, and what they do not say.

### The signs of a size, one by one

A number is worth more than a word. For each text that is a size, the judge counts its signs apart (texts that the PDF names are left out):

| sign | plain: right | right, marked | marked | WRONG | all | by hand: right | right, marked | marked | WRONG | all |
|---|---|---|---|---|---|---|---|---|---|---|
| digits | 2,808 | 1,569 | 122 | 0 | 4,499 | 2,228 | 1,382 | 186 | 0 | 3,796 |
| points | 318 | 204 | 21 | 0 | 543 | 204 | 215 | 41 | 0 | 460 |
| diameter signs | 235 | 75 | 3 | 0 | 313 | 68 | 138 | 5 | 0 | 211 |
| plus-minus signs | 63 | 3 | 4 | 0 | 70 | 33 | 12 | 5 | 0 | 50 |
| fraction bars, degree signs | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

In a number with a point a ring is a zero and a bar is a one, whatever the shape said (`decimal.rs`): no word is written so. Behind a letter that stands before no size (`NO.10`) that holds only behind the point. A dash behind the last digit of a row is never sure, and in a picture a dash before the first digit is not sure either: it can be what is left of a dimension line, and a minus is worth too much to guess it.

### Letters and digits that look alike

O and 0, I or l and 1 are the same ink in many hands; S and 5, B and 8, Z and 2, G and 6 are near to it. A digit that comes out of a letter, or a letter out of a digit, is sure only with a second witness:

- **a ring or a bar:** a plain digit beside it, a letter on both sides (`BOLT`), a short word of drawings (`NO`, `TO`, `IN`), or the form of a size: Ø, R, SR, CR, M or a count with its X before it, or what is written behind a size (`10MM`, `10THRU`). One letter beside it is none: `R10`, `REV0` and `NOTE1` are written so (`rings.rs`, `form.rs`);
- **a ring before a point behind another letter** (`NO.10`, `D0.10`): an O only where the word and the shape say so, else not sure (`decimal.rs`);
- **S, B, Z, G among digits, and 5, 8, 2, 6 among letters:** not sure, with the other one as a candidate. The class of a thread (`2B`) and the number of a drawing (`B1299`) vouch for the letter (`alike.rs`);
- **two equal signs with a dash between them** (`8-8`, `1-1`): the name of a section as likely as a number, not sure;
- **a 1 closer than a tenth of a capital to a 3:** it can be the B of a stencil, not sure (`claim.rs`).

`tests/judge/alike.py` draws 79 such words in each open font, each face of single strokes and four times by a hand:

| 1,728 words | right | right, marked | marked | WRONG without a mark |
|---|---|---|---|---|
| before these rules | 691 | 373 | 533 | **131** |
| with them | 654 | 681 | 393 | **0** |
| and with [the room at a point](#the-room-at-a-decimal-point) | 630 | 705 | 393 | **0** |
| and with [the test at the end](#what-sure-means) | 627 | 708 | 393 | **0** |

### Threads and drills that are usual

`src/tables` has the threads from M1.6 to M36 and from 0 to 1 1/2 inches (UNC, UNF, UNEF, 1-14 UNS, ACME), NPT to 24 inches, the drills by number, letter, fraction and mm, and the clearance holes. Each block of rows names its public sources, and says where two of them differ ([drawread#46](https://github.com/mkinney/drawread/issues/46)).

| what was read | what comes out |
|---|---|
| in the list: `M8x1.25-6H`, `#10-32` | as read. Nothing gets surer by it: `M6` and `M8` are both true |
| not in the list, and one look-alike away from it: `1/4-2O`, `M8X1.2S`, `#1O-32` | as read, with the doubt `Unusual`, and each such entry last among the `others` |
| not in the list: `1/4-23`, `M8X125`, `M42x4.5` | as read, with the doubt. It can be a special thread |

- **How they are written:** `M8`, `M8x1.25`, `M8X1.25`, `M8×1.25-6H`, `M8 X 1.25`, `M8-1.25`, `M8x1,25`, `4-M5`, `4X M5`; `1/4-20 UNC-2B`, `#10-32`, `NO. 10-32`, `.250-20 UNC`, `1-1/8-7`, `4-1/4-20`, `1/4 NPT`; `#7 DRILL`. A class that no standard of the list has (`UNC-28`) gets the mark too.
- **A length is no pitch:** in `DIN 912 M6x20`, `ISO 4762 M6x20`, `M6x20 LG` and `M6 x 12 DEEP`. `M6x20` alone gets the mark, because it can be a pitch that lost its point, as in `M8X125`.
- **Look-alikes** are those that the reader takes for each other itself: 1 I l / (, 0 O o, 5 S, 6 0 O G, 8 B, 2 Z, C [, and the other candidates of the sign (`alts`).
- **A text of more than 200 signs** gets its mark and no proposals, so that a long row costs no time.
- **No mark:** sizes, lengths and hole sizes, whatever they are; `10-30`, which can be anything without a `#` or a series; BSP, NPS and stub Acme threads, which the list does not have; a text that the file names.

**One sign of each row read as its look-alike** (`tests/usual.rs`; the silent ones stand by name in `tests/answers/misread.tsv`):

| | misreadings | marked | the right one proposed | only the right one | in silence, because it is another true entry |
|---|---|---|---|---|---|
| metric | 980 | 964 | 964 | 948 | 16 |
| inch | 1,292 | 1,276 | 1,276 | 1,260 | 16 |

**Each row, written in two fonts** (`tests/judge/usual.py`): of 586 metric texts 391 come out right, 195 right with a mark, and none wrong; of 552 inch texts 200 right, 299 right with a mark, 53 wrong with a mark, and none wrong without one. None of the rows that were read right as one text has the doubt `Unusual`.

**What it costs:** a made-up size that no list has, such as `M67`, `M81` or `M165`, has a mark now where it was right and sure. Among the values beside a level 25 these are 57 of 495 (`tests/judge/known-beside.txt`), and 475 of 3,123 of the values by chance at each 5 degrees. On the made-up sheets, whose threads exist, no text lost its "sure". In the large set two `1/4-20` that were a sure `114-20` have a mark now, with `1/4-20` beside them.

### Letters with one weak stroke

An E whose middle bar is pale is a C to both witnesses, because ink as pale as that is taken for paper before they see the sign. `weak.rs` looks at the picture itself. Where a sure sign of a picture is a letter that one more stroke makes another one, it asks whether the line where that stroke would be is darker than the lines on its two sides, by more than the grain of the paper. Ink of the signs beside it does not count. If it is, the sign is not sure, and the other letter is its first candidate. It does so for `C` (E, G), `F` (E, P), `P` (R), `0` (Ø, 8), `3` (8, B), `9` (8), `L` (I), `+` (±) and `1` (7). A point or a dash that stands inside such a letter can be what is left of its stroke, and is not sure either. This comes last, when the texts and their places are settled: it only takes "sure" away, and changes no letter. Strokes and filled shapes have no pale ink, and are left as they are.

`tests/judge/weak.py` draws words by chance with a light pen, in narrow and usual letters, at 100, 150 and 200 pixels to the inch. In each, one letter has a stroke that is pale, thin, short or broken; the `R` comes with a slanted leg, with a steep one, as in Arimo and Routed Gothic, and in slanted lettering, where the leg stands upright, as in Routed Gothic Italic. Beside them stand the same words with that stroke whole, and with the other letter. Right / right with a mark / wrong with a mark / **WRONG** / nothing, counted on 2027-01-02:

| pages | without this rule | with it |
|---|---|---|
| seed 1, 3,432, on which the places were set | 1,476 / 739 / 856 / **302** / 59 | 1,471 / 744 / 1,134 / **24** / 59 |
| seed 2, 6,864 | 2,943 / 1,440 / 1,755 / **604** / 122 | 2,940 / 1,443 / 2,290 / **69** / 122 |
| seed 3, 6,864 | 2,977 / 1,444 / 1,763 / **585** / 95 | 2,976 / 1,445 / 2,295 / **53** / 95 |

The table is the count of this rule alone. [The test at the end](#what-sure-means) came into the same build later: 1,415 / 800 / 1,134 / **24** / 59 for seed 1, 2,831 / 1,552 / 2,295 / **64** / 122 for seed 2 and 2,869 / 1,552 / 2,298 / **50** / 95 for seed 3. With [the rest of a value](#the-rest-of-a-value) one more of seed 1 has a mark: 1,135 / **23**. Of the 56 right pages of seed 1 that have a mark by it, 55 say `E-E`, which is a 3-3 on its head.

No page is newly wrong; 5, 3 and 1 right ones that were sure have a mark now. On the signs, the words, the sheets and the damaged sheets, none of the 14,933 texts that were sure lost that. On the large set 81 of 37,335 did: 36,738 right ones became 36,675, and 227 WRONG became 221. **Not solved,** by name in [known-weak.txt](../tests/judge/known-weak.txt): a thin or pale slash in a narrow `Ø`, mostly at 100 pixels to the inch, which still comes out as a sure `0`; and a `Z` whose slanted stroke is pale or broken, which can be lost from its word (`SIZE` as `SIE`). In slanted lettering an `E` with a weak foot is still a sure `F` nearly as often as without the rule: of 144 such pages 14 became 12. `weak.py` draws only the `R` slanted, so these do not stand in the list. A sure `%` for a `Z` did not come up on any of these pages, so there is no rule for it.

### The room at a decimal point

Some fonts give the point as much room as a digit. `gap.rs` looks at a point between two digits of one height that stand on one line; `whole.rs` does so where they came out as two rows. What is sure is not decided there, but at one place at the end, for the whole page (`twice.rs`):

**A page on which a number was joined is read a second time the old way, by the gaps alone, and a text stays sure only where the old way gives the same text and is sure of it.** The same is: the same letters from the same signs at the same place, turned the same way, and as a limit of the same size. Any other text has a mark, and what the old way says of its signs is its first other reading: `1. 6` beside a joined `1.6`, `.�25` beside a `.25` that lost a sign to the number above it. What was doubtful the old way stays doubtful. This holds for each text of the page and not for the joined number alone, because a point that is given to one number is taken from another text, and a width or a mark of one text speaks about others. So no text can be sure here that is not sure without the joining, whatever the font and whatever stands on the page: it does not hang on a measure of gaps. A joined number itself is never sure.

A page on which nothing was joined is read once, as before. On the 273 made-up sheets the reader needs 75.2 s of processor time with this and 74.6 s without the joining, which is less than what two rounds differ by. The most that it costs is a page on which each number is joined: 2,116 numbers in a grid took 13.2 s and not 7.2 s.

What is joined, and what gets a mark although both ways agree:

- **The gaps on its two sides are even,** but for a quarter of a digit: one number. They have to be even both with and without the room that a slim 1 brings along before the point: that room can hide a blank behind the point, and it can itself be a blank before it. Where a slanted digit leans over its point, the gap there is none.
- **The wider gap is behind the point, and the point with its gaps takes the room of one digit of this text:** the same ink can be one number or two, `1.6` of a wide point or `1. 6` of a narrow point and a blank. It is read as one number, always with a mark and with `1. 6` as the other reading of its signs, whatever else stands on the line.
- **The wider gap is before the point, the room of a slim 1 counted:** `21 .8` and `21.8` can be the same ink. What was read stays as it is, one text or two, and has a mark.
- **More room than that:** two texts, with a mark where less than 0.8 of a capital lies between them.

`tests/judge/gaps.py` tests this by chance: 25 open fonts, each digit before and behind the point, blanks of 0 to 1 digit, alone and beside a second text, level and read from the right of the sheet. Where the ink can be `1.6` and `1. 6`, but for a tenth of a digit, the answer needs a mark and both readings. Of 500 pages (seed 1, in `./check.sh`) 106 can be both, and none of them is sure; 2 have a mark but lack the one number ([known-gaps.txt](../tests/judge/known-gaps.txt)). Of 8,000 pages with the seeds 2 and 3 1,928 can be both, and 5 are sure: a 1 that is a plain bar is lost before this rule sees it ([#14](https://github.com/mkinney/drawread/issues/14)). On 548 of the 1,928 a sign is not read right, with a mark, and on 7 nothing is read; whether both readings are there is not asked of them.

`tests/judge/before.py` does the same for a blank before the point, as in `21 .8`, a count beside a size without its zero: nine pairs of numbers in the same fonts, with the blank of the font and blanks of 0.4 to 1 digit, level and read from the right, 3,600 pages. 461 are right, 787 right with a mark, 2,324 wrong with a mark and **28 WRONG without a mark**, by name in [known-before.txt](../tests/judge/known-before.txt). They are one number in a slanted font: a slanted digit leans into the blank, and the gaps alone give one text as well. 34 more, on which the number before the blank is lost and the rest was sure, have a mark since [the test at the end](#what-sure-means), which took "sure" from 39 right ones. The 28 are not solved ([#24](https://github.com/mkinney/drawread/issues/24)).

`tests/judge/before.py --rows` draws pages with more than one text and judges each text by itself, as a caller gets it: a size with two limits, the upper one with a point, and small drawings (a table, two to four texts in a line, a size with its limits, texts of two heights) at 0, 90, 20 and 65 degrees. With `--than` it asks another build about the same pages. Sure texts, counted on 2027-01-01:

| pages | without the joining: right | WRONG | with it: right | WRONG | WRONG and not so without it |
|---|---|---|---|---|---|
| a size with two limits, 16,000 | 8,762 | 2,395 | 7,637 | 1,266 | **0** |
| small drawings, 7,500 | 11,577 | 2,977 | 11,044 | 941 | **0** |

Those that are left are wrong without the joining too: a limit that lost its minus to the size, a point that is lost, numbers that lie aslant ([#30](https://github.com/mkinney/drawread/issues/30), [#12](https://github.com/mkinney/drawread/issues/12)). The table was counted before [the test at the end](#what-sure-means). 700 such pages are in `./check.sh`, with 13 texts that are WRONG without a mark (38 before that test; right and sure 692, and 705 before), by name in [known-rows.txt](../tests/judge/known-rows.txt).

**The price:** whatever is joined has a mark, also where it is right, and so has a right text beside it that the old way read in another way. Of the values 21 of 169 that were right without a mark have one, such as `C1.5` in Routed Gothic, and `2. 8`, which comes out as `2.8`; of the 21,600 [at any angle](#at-any-angle) 118 of 3,285; of the sure right texts in the table above 1,658 of 20,339. And a right number with more room on one side of its point than on the other is not sure, and that is nearly each one with a slim 1 before its point. That is 157 texts of the made-up sheets, such as `1.125`, `±0.1`, `1.250` and `1.750`, 24 of the 1,728 words above, such as `R1.5` and `1.01`, and most decimals of a slanted font. A number of a list before a digit (`1. 6 HOLES`) can come out as `1.6 HOLES`, with a mark.

### Fonts that the teaching never saw

The doors (1,916 signs), by where the letters are from:

| letters | right | unsure | none | WRONG | all |
|---|---|---|---|---|---|
| a font that the teaching never saw (9 fonts) | 69 | 123 | 14 | 0 | 206 |
| a font that the teaching has (4 fonts) | 49 | 91 | 7 | 0 | 147 |
| a hand | 513 | 729 | 67 | 0 | 1,309 |
| our own strokes | 72 | 181 | 1 | 0 | 254 |
| all | 703 | 1,124 | 89 | 0 | 1,916 |

A font that was never seen is read as often as one that was taught (33 % each), and never wrong in silence.

### The fonts of CAD drawings

`tests/judge/cadfonts.py` asks for the fonts that CAD programs write with ([#45](https://github.com/mkinney/drawread/issues/45)): three stroke fonts, each as lines of a usual pen (a tenth of a capital) and of a thin one (half of that), and seven as filled shapes ([which ones](../tests/fonts/FONTS.md#the-fonts-of-cad-drawings)). First each of 72 signs alone, then signs that look alike side by side (`0 O D Q`, `1 I l 7`), both with capitals of 3.5 and of 1.8 mm; then ten texts of a drawing (`4X Ø6.6 THRU`, `.500±.005`), level in the two heights, read from the right, and slanted by 30 degrees. Signs that are one shape in a font, as `I` and `l` of a sans, are right alone only with a mark. Counted on 2027-01-02, signs, look-alikes and texts together:

| font | right | right, marked | wrong, marked | nothing | WRONG without a mark | all |
|---|---|---|---|---|---|---|
| `txt`, blocky strokes, as AutoCAD Txt, usual pen | 80 | 60 | 48 | 8 | **2** | 198 |
| `txt`, blocky strokes, as AutoCAD Txt, thin pen | 58 | 59 | 71 | 10 | 0 | 198 |
| `simplex`, one line for each stroke, as Roman Simplex, usual pen | 112 | 64 | 21 | 1 | 0 | 198 |
| `simplex`, one line for each stroke, as Roman Simplex, thin pen | 98 | 59 | 41 | 0 | 0 | 198 |
| `duplex`, two lines side by side, as Roman Duplex, usual pen | 108 | 52 | 30 | 4 | **4** | 198 |
| `duplex`, two lines side by side, as Roman Duplex, thin pen | 110 | 62 | 22 | 4 | 0 | 198 |
| `times`, serif, as Times New Roman | 121 | 61 | 16 | 0 | 0 | 198 |
| `times-italic`, the same, italic | 115 | 69 | 14 | 0 | 0 | 198 |
| `baskerville`, serif, as Baskerville | 111 | 68 | 19 | 0 | 0 | 198 |
| `baskerville-italic`, the same, italic | 73 | 81 | 26 | 18 | 0 | 198 |
| `plain`, sans serif, as Arial | 120 | 64 | 14 | 0 | 0 | 198 |
| `letter-gothic`, thin, equally wide, as Letter Gothic | 94 | 68 | 32 | 2 | **2** | 198 |
| `playbill`, heavy slab, as Playbill | 5 | 19 | 21 | 37 | 0 | 82 |
| all | 1,205 | 786 | 375 | 84 | **8** | 2,458 |

What is wrong without a mark stands by name in [known-cadfonts.txt](../tests/judge/known-cadfonts.txt). Nothing was repaired for it, and none of the new fonts teaches. [The test at the end](#what-sure-means) came after the first count: 1,275 right ones became 1,205 and 13 WRONG became 8, three of them an `R` and a `.25` that came out apart. Most of those that have a mark now are a 6, a 9 or an h alone, which is another sign on its head.

## At any angle

`tests/judge/turned.py chance --seed 1` makes 300 values by chance (sizes, diameters, radii, angles, threads, counts), each in one of 18 fonts and faces, and turns each by every 5 degrees against the clock: 21,600 readings. **2 are wrong without a mark** (15 before [the test at the end](#what-sure-means); right and sure 3,123, and 3,145 before; 2,648 since [the list of threads](#threads-and-drills-that-are-usual)), by name, font and angle in [known-turned.txt](../tests/judge/known-turned.txt). Counted on 2027-01-02, for each angle right + right with a mark, **WRONG without a mark**, of 300:

| turned on by | from level (0) | from 90 | from 180 | from 270 |
|---|---|---|---|---|
| 0° | 136 + 91, **0** | 132 + 93, **0** | 0 + 172, **0** | 0 + 169, **0** |
| 5° | 130 + 103, **0** | 123 + 109, **0** | 2 + 145, **0** | 2 + 143, **0** |
| 10° | 136 + 86, **0** | 132 + 90, **0** | 0 + 171, **0** | 0 + 170, **0** |
| 15° | 126 + 95, **0** | 123 + 97, **0** | 0 + 168, **0** | 0 + 169, **0** |
| 20° | 102 + 118, **0** | 100 + 119, **0** | 0 + 167, **0** | 0 + 167, **0** |
| 25° | 70 + 144, **0** | 69 + 148, **0** | 0 + 167, **0** | 0 + 168, **0** |
| 30° | 40 + 170, **0** | 39 + 174, **0** | 0 + 169, **0** | 0 + 169, **0** |
| 35° | 16 + 199, **0** | 15 + 202, **0** | 0 + 166, **0** | 0 + 170, **0** |
| 40° | 9 + 207, **0** | 7 + 207, **0** | 0 + 168, **0** | 1 + 174, **0** |
| 45° | 4 + 216, **0** | 1 + 197, **0** | 0 + 168, **0** | 3 + 195, **0** |
| 50° | 9 + 210, **0** | 0 + 172, **0** | 0 + 167, **0** | 9 + 206, **0** |
| 55° | 18 + 201, **0** | 0 + 168, **0** | 0 + 167, **0** | 18 + 199, **1** |
| 60° | 32 + 187, **0** | 0 + 166, **0** | 0 + 165, **0** | 32 + 182, **0** |
| 65° | 61 + 155, **0** | 0 + 168, **0** | 0 + 167, **1** | 62 + 154, **0** |
| 70° | 100 + 117, **0** | 0 + 164, **0** | 0 + 164, **0** | 101 + 117, **0** |
| 75° | 113 + 103, **0** | 0 + 167, **0** | 0 + 167, **0** | 115 + 101, **0** |
| 80° | 131 + 89, **0** | 1 + 167, **0** | 1 + 167, **0** | 134 + 86, **0** |
| 85° | 94 + 126, **0** | 0 + 120, **0** | 0 + 117, **0** | 99 + 123, **0** |

- **Aslant** most values are read as they are level, from below and from the right of the sheet: 210 to 220 of 300 between 30 and 60 degrees are right, for 227 level, and nearly all of them have a mark there. The direction of a row comes from its own signs, before they are joined ([#12](https://github.com/mkinney/drawread/issues/12)): the line along the heads of two signs and the line along their feet run the same way (`slope.rs`), and the row is followed from there to both of its ends (`aslant.rs`, `chain.rs`). What is found aslant counts only when it reads as writing, as dashes and crosses of a drawing stand in line too.
- **A text that is read aslant is never sure** (`both.rs`). The page is read twice, and the reading without rows aslant comes first. At the one place where the answer goes out, a text is as that first reading has it, when it has the same letters from the same signs; each other one has the doubt `Aslant`, and what the first reading says of its signs is the first of its `others`. So nothing is sure here that is not sure without rows aslant, whatever stands beside what: that holds by how it is made. `tests/judge/aslant.py` asks it of all pages of the judges, and there is no list of exceptions.
- **Which signs go together:**
  - Three signs or more that agree on one direction, one height and one spacing, more than about 11 degrees from level and from its side, take a sure text into a longer one: with all of its signs, and more. A sure `80.90` does not become a `8090` and a point. The bar of a Ø stands out of its row, so a Ø is not one of the three.
  - Fewer take no sign of a sure text, and do not tear a text apart that could be read with a mark.
  - Level signs that are each sure stay apart, such as the numbers of items along a line aslant.
  - No sign goes out of the answer: what is in no new text stays a text of its own.
  - Each of the two readings is [held against the old way at a point](#the-room-at-a-decimal-point) first.
- **Not solved:** how a text aslant can be sure. What the first reading has as sure pieces of a number aslant stays sure where only two signs, or signs of unlike height, could say otherwise (`2` and `5` of a `25`). `95` as `SS` at 325 degrees is one of the 2. One digit alone shows no direction (`4`). A level digit that stands in line with a number aslant, as high and as near as its signs, is read as one of them, with a mark: `42` at 330 degrees beside a level 5 as `642`. A right text that was sure can have a mark now, where it went into a longer one: on 10 of 17,280 pages with a size and its limits aslant, on 22 of 12,000 with a number aslant beside a level digit, and on 114 of 45,000 that `aslant.py --chance` makes so that signs of two texts look like one row aslant, 71 of them with level digits like stairs. A text that had a mark on a level sheet can be joined with its neighbour and have another reading, with its mark.
- **On its head** a row that reads surely both ways round is settled by `stands.rs`. First by the texts of the page that read one way only, those that the file names too: where most of them stand the other way, it has the mark `Turned` and the other reading beside it. Where they say nothing, a text that stands as drawings are read, from below or from the right, is sure, and one on its head, or on its side the other way, has the mark. A text that reads surely both ways round, and is neither a size nor a word this way but a plain size from its other end, has the mark however the others stand (`96↧` and 196, `ESØ` and Ø53). A plain size is a number (`12`, `.5`, `0.25`, not `086`) with at most one of Ø, R, M, SR, SØ and CR before it and at most one of °, " and ' behind it, or several of these with X or ± between them, as with a count (`4X Ø.281`). The rules of `stands.rs` gave 27 of these values their mark and took "sure" from no right one. In the large set of signs it took "sure" from 13 right ones and in the 1,916 from one, `SØ` and `↧` by hand, and gave no wrong one its mark.
- **And at the end** each text that is still sure is asked again (`ends.rs`), with more forms of a size: also in brackets, with a decimal comma, as a fraction or a range, with □, and when the other end is read nearly and not surely. Letters alone count too (`LL` and 77, `S` and 5), but for words of more than three letters and `G`, `LE`, `EE` and `SCS`: those are asked only where the size is read surely. **A number that is another one on its head** (6, 9, 66, 98, 196) is sure only when something says how it stands: more texts that read one way only and stand as it does, the texts that the file names, or its own limits, which stand behind it.
- The other one of the 2 is `73` in `hand-1`, a sure `⌵W` at 245 degrees.
- **Traps:** `turned.py traps` asks for 6, 9, 0.9, 6.0, 66, 99, 1 and 7 in each font at each quarter. 53 of 576 were wrong without a mark, and none is now. The price is the mark at each 6, 9, 66 and 99 that stands alone on a page, also level: 65 of 129 right ones. A caller that cuts out one value and asks for it alone pays it.
- **Beside texts that stand level** the page speaks for the wrong reading. `beside.py` puts sizes on their head, in each of the 18 fonts and faces, beside one level 25 or beside four level texts, and each value once level, to see what a mark costs ([known-beside.txt](../tests/judge/known-beside.txt)):

  | values on their head, WRONG without a mark | when level neighbours settled it | **today** |
  |---|---|---|
  | 15 sizes (196, 93, Ø53, M165, Ø6 and so on) beside 25, 270 pages | 72 | **32** |
  | 9 of them beside 25, 12.5, R4 and SECTION, 162 pages | 69 | **30** |
  | the 300 values by chance, seed 1, beside 25 | 2 | **0** |
  | the same, seed 2 | 5 | **2** |

  The same 1,032 values standing level get no mark by these rules: 548 right, 280 right with a mark (605 and 223 before [the list of threads](#threads-and-drills-that-are-usual)), 200 wrong with a mark, 4 nothing, 0 WRONG. **What stays wrong:** the 64 are sizes both ways round (6 and 9, 66 and 99, 196 and 961, 166 and 991, 86 and 98), and their neighbours speak for the wrong one. **A wider rule was tried and not taken:** a mark at each such number, whatever stands beside it. It leaves 0 of the 64, and takes "sure" from more than 2 of 100 right texts over the sets of `./check.sh`: 81 of 609 here, and 33 more of 6,834 sure texts on the made-up sheets ([#13](https://github.com/mkinney/drawread/issues/13)).
- The judges do not look at the angle that the reader gives.

The 558 values of [values.tsv](../tests/values.tsv) are read level and once more at an angle that the number of each decides. 134 that are right level, with or without a mark, are not right there; 4 are wrong without a mark, as before rows aslant were read.

**Beside a size with limits** nothing that is sure level may get lost. `tests/judge/sizes.py` makes sizes with two limits by chance, 0.6 to 1 times as high, in six fonts, some with a low or a hanging sign (`4x`, `g6`): 4,032 level, the same on their side, 240 at 12 other angles each, and 2,000 numbers aslant with a level digit beside them. Seed 1, counted on 2027-01-01: the size or number right and sure, and **a sure text with a digit that is none of those that stand there**:

| pages | before rows aslant were read | now |
|---|---|---|
| level, 4,032 | 1,480, **165** | 1,460, **111** |
| on their side, 4,032 | 1,162, **165** | 1,139, **113** |
| aslant, 2,880 | 111, **184** | 87, **125** |
| aslant beside a level digit, 2,000 | 509, **20** | 480, **9** |

Rows aslant alone changed nothing in the first two rows; [the test at the end](#what-sure-means) did. Before that test, with six seeds (1 and 71 to 75), 48,384 pages level and on their side: no right text that was sure lost that, and none is newly wrong without a mark. 578 of them differ at all, in texts that had a mark. The 358 that are left stand by name in [known-sizes.txt](../tests/judge/known-sizes.txt). Most of the level ones are a size joined with a limit that is nearly as high and in line with it; that is so without rows aslant too, and is not solved. With `--other` the judge holds each page against another build of `ask`.

## A small ring at the head of a number

The sign of a degree and the 0 of an upper limit are the same ink at the same place. There is one rule for both, and it looks at the whole group: the number, the ring, and each small sign beside, above or below it, up to four heights of the number away.

- **It is a degree sign** when the ring was read as the sign of its number and no small sign is left over, and when it stands less than a quarter of the number's height behind it or is less than 0.4 as high. A limit has a wider gap and is higher.
- **It is a limit** when it was read as a 0 that belongs to the number, and all the other small signs are one lower limit below it that has its minus.
- **When both fit, or none,** no text of the group is sure. The number keeps its value, and each text has the doubt `Limit`; the number, the ring and a limit without its sign have the other reading beside them too. So `45°` with its sign 0.3 behind is right and has a mark, with `45 0` as the other reading.

`tests/judge/limits.py` draws 6,144 such values by chance, in eight fonts, level and turned by 90 degrees, with gaps of 0.27 to 1.1 capitals (angles from 0.1). Here a drawing is WRONG also when only one of its texts is sure and no whole part of the value: a `45` where `45°` stands. Right / right with a mark / wrong with a mark / **WRONG** / nothing, counted on 2027-01-01:

| set | the reader before limits were read | with this rule | and with [the room at a point](#the-room-at-a-decimal-point) |
|---|---|---|---|
| a size with a limit of 0 and a lower one | 0 / 243 / 1,100 / **193** / 0 | 209 / 602 / 707 / **18** / 0 | 170 / 818 / 548 / **0** / 0 |
| an angle with plus and minus | 254 / 202 / 271 / **809** / 0 | 125 / 331 / 979 / **101** / 0 | 121 / 393 / 998 / **24** / 0 |
| an angle alone | 744 / 312 / 262 / **218** / 0 | 397 / 696 / 409 / **34** / 0 | 395 / 723 / 418 / **0** / 0 |
| a size with one 0 | 0 / 208 / 1,042 / **283** / 3 | 14 / 270 / 1,218 / **31** / 3 | 12 / 290 / 1,231 / **0** / 3 |

None of the 184 that were WRONG with this rule was anything else before. Most of them were numbers that came apart into two sure texts (`7` and `.5`); they have a mark now, and 24 are left. **The price:** 476 of the 998 that were right without a mark have one with this rule, all of them angles whose sign stands about a quarter of the number's height or more behind it, and 47 more with the room at a point. The counts stand in [limits.tsv](../tests/answers/limits.tsv) for each set and font, and WRONG may only get fewer.

## Text that hangs together with a line

In a picture, ink that is much longer than a letter is high goes through three steps before it is cut into pieces (`lines`, `arcs`, `mend`). Straight lines are found as runs of ink along the pixel lines of each slope, with one pixel of play to each side; a stroke that stands at a line and goes on beside it is kept. Arcs are circles through three pixels of the ink that many other pixels lie on, fitted by least squares. What was taken between two pieces of ink that stayed is put back, so that a 4 keeps its bar where a line ran through it. In a vector page a straight stroke that is more than three capitals long is a line of the drawing and is not joined with the signs that it crosses (`through`). What is left of a line at the end of a row is no sign of it (`stubs`). A row with ink that was cut, with ink taken out of its box, or with a line through it gets the mark `Crossed`; a row of three signs or more that was cut and cannot be read is handed on with that mark, not dropped.

## Input that is damaged on purpose

`tests/judge/damage.py` damages one label text of each sheet: a letter of another size, a stroke missing, a line through the text; in pictures a blot, a line, or half a letter erased. Of the 960 damaged texts (703 of them named, where the damage does not reach the letters) 47 are right, 90 right with a mark, 74 asked, 43 wrong with a mark and **3 WRONG without a mark**. On the sheets of 2026-12-29 (860 texts) the first round had 49, the second 10.

**What is left of a sign** that was erased by half is handed on as `�` now, from a quarter of the usual height on, where no line of the drawing touches it and it is no dash (`alone.rs`). That gave 6 texts their mark and took none from a right one. Its price: 410 more scraps of the 273 whole sheets are handed on with a mark where no text stands, 353 of them on the 78 sheets that are pictures, four or five on each. The tables above do not count them.

**The 4 that are left, and are not solved** (by name in [known.txt](../tests/judge/known.txt)): 3 where a stroke is missing and what is left is another text that is whole (`14` without its 1, `1.250` without its 1, a `44` whose first 4 is a clean 1): nothing on the page says that ink is gone. A mark for each number that could have lost a digit would be a mark for nearly all. 1 `2X` with a letter of another size that is read as `2x`: many drawings write the count with a small x beside capitals, and no made-up sheet does, so what a mark would cost is not measured. The number is right.

## Paper that was used

`examples/wear.rs` wears the pictures of a made-up sheet as a real sheet is worn, with the truth of the sheet unchanged; `tests/judge/run.py sheets --worn KIND` judges the reader on it. The styles `scan` and `screenshot`, 2,718 texts for each kind; WRONG without a mark has texts and invented ones together:

| wear | right | right, marked | asked | wrong, marked | WRONG without a mark |
|---|---|---|---|---|---|
| as made | 1,124 | 434 | 1,076 | 84 | **0** |
| paper grain and fibres | 1,082 | 419 | 1,107 | 106 | **4** |
| uneven light and a shadow | 1,132 | 434 | 1,062 | 90 | **0** |
| half of the sheet in faint ink | 910 | 420 | 1,241 | 132 | **15** |
| thin strokes with gaps | 654 | 388 | 1,420 | 236 | **22** |
| thick strokes that run together | 290 | 211 | 2,009 | 168 | **45** |
| blueprint, light on dark | 1,102 | 421 | 1,099 | 91 | **5** |
| fax: black and white, ragged, dots | 627 | 458 | 1,486 | 135 | **12** |
| JPEG blocks | 435 | 267 | 1,852 | 145 | **19** |
| 100 pixels to the inch | 418 | 388 | 1,781 | 116 | **17** |
| 300 pixels to the inch | 1,056 | 312 | 1,239 | 109 | **2** |
| 600 pixels to the inch | 774 | 210 | 1,654 | 78 | **2** |

Grain and blueprint have more than before the rules for signs that look alike (3 and 3). The texts that came in were lost before too: the judge gave them the wrong reading `I OF I` that stood in their field, and that one is right now.

On the sheets of 2026-12-29 the first round had 672 with uneven light, 609 with faint ink and 106 with thick strokes ([the counts of both rounds](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8207990910)).

What does it (`paper.rs`, `blobs.rs`): the level of the paper is measured in fields and the light is evened before ink is told from paper; the bound between ink and paper lies below the grain of the paper (its most common grey less 3.5 times its spread); a sheet with a dark ground and a light tail is a blueprint and is turned; a second, lighter ink is taken where its pixels hang together and lie away from the dark ink; each sign is seen with the depth of its own ink.

**Not solved, and wrong without a mark on worn sheets** (looked at on the sheets of 2026-12-29). Most of them are texts that are lost whole, mostly short numbers, with nothing handed on at their place: in faint ink where the ink comes near the grain of the paper, with broken strokes where the pieces are as small as specks, with thick strokes, JPEG blocks and 100 pixels to the inch where a text runs together into one blot that is taken for a part of the drawing. The others: a number that lost its point (`2.000` read as `2000`, in faint ink, JPEG blocks and at 100 pixels to the inch), a speck read as a point (`16.`, `.15`), a first digit lost (`15` read as `5`), what is left of a line read as a dash before a letter (`-R14`), a list number lost before its note, and with thick strokes five numbers that stand nowhere (`15`, `11`, `17`) made from lines of the drawing. Only two kinds are at 0: **the aim of 0 is not reached.** No CI job counts the worn sheets.

## From a picture

    cargo run --release --example read -- FILE.png [--json] [--seconds 120]

It opens one PNG and prints a line for each text. With `--json` it is one line of JSON: for each text its letters, its `place` on the page (points from the top left corner, `[left, top, right, bottom]`), its `height`, its `angle` (degrees against the clock), whether it is `sure`, its `doubts`, and what else it can be (`signs`: another sign at one place; `texts`: another whole text). The page comes with its size in points, how many pixels go on an inch and whether the file says so (a picture that does not say it is taken as 200), and how the picture was turned before it was read.

- A picture that lies askew by up to 8 degrees is set level first (`file/upright.rs`: the slope at which the ink, summed along rows and columns, has the sharpest peaks). A sheet on its side or on its head is found from what was read: when most letters of the rows that read stand another way, the picture is turned by quarters and read again. The places and angles in the answer are those of the file as it came.
- Limits: a file of at most 64 MB, a picture with sides of at most 20,000 pixels, at most 40 million pixels kept (a larger picture is made smaller), and 120 seconds (`--seconds`), after which the answer is a refusal with its reason.

## What it cannot do

- A text whose ink hangs together with a line is marked, and often not read.
- A limit that is more than 0.82 as high as its size, and less than about half a capital behind it, is read into its number without a mark: digits by one hand differ as much.
- A limit of 0 that stands alone at the head of its size is mostly read as a degree sign, with a mark and the other reading. Without a mark only when it is less than 0.4 as high as its size or less than a quarter of its height behind it: there it stands as the sign of a degree does.
- A text that lost a whole stroke and still reads as a text: see above.
- Letters that touch each other come out as `�`, and once as a sure wrong letter (above).
- **On real scans it is not good yet.** At 100 pixels to the inch it loses decimal points, with a mark nearly each time.
- **A size on its head that is another size this way is sure and wrong where the other texts of the page stand level:** 66 beside a level 25 is a sure 99, and 196 in a font whose 1 is one stroke is a sure 961. A decimal point at half height (`23·4`) is not tested.
- Signs of tolerance frames, welds and surfaces come out as `�` or with `Framed`, not as what they are.
- A fraction with a level bar and a number above another come out as rows of their own.
- Lettering by hand is not better than in the first round, and the teaching with our own pen strokes was not taken (above). Fractions, degree signs, commas as short strokes and a 7 with a bar have shapes in the teaching code and no test that measures them.
- Worn paper: faint ink, broken and thick strokes, fax and JPEG still give wrong answers without a mark (the table above).
- A dash before a number in a picture is never sure, so a true minus always gets a mark.
- How many marked texts stand where the labels have none is not counted by the judge: a mark too many costs a person a look and is not in the tables above.
- **The list of threads has no BSP, G and Rc threads,** no counterbores and no angles of countersinks yet, and a thread that was read as another true one (`M10` as `M16`) has no mark by it.

## The tools

`./check.sh` runs all that has to hold. By hand:

    python3 -I tests/judge/doors.py pack                                    the signs, into target/letters/doors
    python3 -I tests/judge/run.py doors [--way net]
    python3 -I tests/judge/alike.py                                         words with signs that look alike
    python3 -I tests/judge/usual.py                                         each row of the lists of threads and drills, in two fonts
    python3 -I tests/judge/weak.py [--seed 1] [--than ASK]                  letters with one weak stroke, by chance
    python3 -I tests/judge/gaps.py [--seed 1] [--rounds 1]                  the room at a point, by chance
    python3 -I tests/judge/before.py [--seed 2]                             a blank before the point, on 3,600 pages
    python3 -I tests/judge/cadfonts.py [--font FILE]                        the fonts of CAD drawings, or a font file of your own
    python3 -I tests/judge/turned.py traps                                  values that are another value on their head
    python3 -I tests/judge/beside.py                                        values on their head beside texts that stand level
    python3 -I tests/judge/sure.py [--than ASK] [--all]                     the examples of the open issues: is any text sure and wrong?
    python3 -I tests/judge/surer.py --than ASK --seed N [--many 20000]      two builds on pages by chance: nothing newly sure, no other letters
    python3 -I tests/judge/turned.py chance [--seed 1]                      300 values by chance, at each 5 degrees (5 minutes)
    python3 -I tests/judge/limits.py [--seed 1]                             a degree sign or a limit of 0, by chance
    python3 -I tests/judge/sizes.py [--seed 1] [--other ASK]                sizes with two limits, by chance, level and aslant
    python3 -I tests/judge/aslant.py [PACK...] [--chance] [--other ASK]     no text is sure only with the rows aslant
    python3 -I tests/judge/shots.py [--daily] [--seed 1]                    screenshots of dimensions, by the height of a capital (tests/shots/README.md)
    python3 -I tests/judge/sheets.py pack                                   the sheets, into target/letters/sheets
    python3 -I tests/judge/damage.py --seed 1                               the damaged sheets, for `--damaged 1`
    python3 -I tests/judge/run.py sheets [--damaged 1] [--worn faint] [--known tests/judge/known.txt]
    python3 -I tests/judge/test_score.py                                    the judge judges itself
    python3 -I tests/judge/test_cadfonts.py                                 the judge of the fonts judges itself
    python3 -I tests/judge/test_parts.py                                    a worse or missing part of the long check is red
    cargo test --release --test hand -- --nocapture                         real lettering by hand, cut out of old plates
    target/release/examples/check times target/check                        where the time of the last ./check.sh went
    cargo run --release --all-features --example trace -- PACK [OUT.pgm]    the pieces and rows of a page, to see why a sign was lost

`examples/ask` reads a pack and prints one line of JSON for each page: that is what the judges get. They are Python and share no code with the reader. Within one run of `./check.sh` it says again what it has said of the same pages with the same options, without reading them twice (`examples/again`), and leaves what it spent (`examples/spent`). `tests/pairs.rs` holds the pairs that are easily taken for each other (the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø, ± and +).

**The form of a pack:** `case <name> [words]`, `size <w> <h>`, `cap <points>`, `s <pen> x,y ...` a stroke, `f x,y ... ; x,y ...` a filled shape with its outlines, `p <w> <h> <offset> a b c d e f` a picture whose pixels are in `<pack>.bin`, `n <left> <top> <right> <bottom> <text>` a named text, `end`.

## Still to do

1. a way to ask less: in a scan nearly each right number has a mark;
2. a decimal point in a coarse picture;
3. the sign of a surface finish, the frame of a tolerance, and the box or ring around a text;
4. an empty `known.txt`, and the worn sheets counted in the daily run like the others;
5. fractions in the made-up sheets, with a slanted and with a level bar. The judge tells `1 1/2` from `11/2` already.
