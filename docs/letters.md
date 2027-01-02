# How it reads, and how well

One reader for letters, digits and signs that come as strokes of a pen, as filled shapes or as pixels of a picture. It was made in [pdf2sc](https://github.com/mkinney/pdf2sc) ([#309](https://github.com/mkinney/pdf2sc/issues/309)) and moved here with its history. **Issue numbers on this page are those of pdf2sc.**

## What goes in and what comes out

In: `Page`: the strokes with their pen, the filled outlines, the pictures as grey pixels, the texts that the file names (each with the box of its capitals), and the height of a capital where the one who asks knows it. Points are counted from the top left, y goes down. A page with too much on it or with broken numbers is refused with `Refusal`, never read halfway.

Out: `Reader::read` gives an `Answer` with one `Text` for each text: its letters, its `area`, the `angle` by which it is turned, and how far it is ahead of the second best (`margin`). `alts` says what else single signs can be, `others` what else the whole text can say, and `doubts` what is open about it: `Unknown`, `Bare`, `Turned`, `Coarse`, `Point`, `Framed`, `Crossed`, `Beside`, `Joined`, `Limit` (`src/doubt.rs` says what each means). A sign that could not be read stands as `�`. A size and its limits are texts of their own, and `limit_of` says which text a limit belongs to. A text that the file names goes through as it came. A text is sure only when its margin is not narrow and it has no doubt.

## How it reads

1. `pieces.rs`, `blobs.rs`, `heads.rs`: ink that hangs together is a piece. What is larger than a letter can be is a line of the drawing. A filled triangle on a line is the head of an arrow.
2. `rows.rs`, `draft.rs`: pieces of like height beside each other are a row, level or on its side. `slope.rs`, `aslant.rs`, `chain.rs`: where they stand like stairs, their heads and feet show the direction of the row, and `torn.rs` marks what can belong to it or to the row beside it ([below](#at-any-angle)). Small marks go to the row at which they stand. Pieces above each other are one sign; a ring or box around a sign is set apart.
   `limits.rs`: digits at most 0.82 as high as those of the number before them, with a gap of a quarter of its height or more, are a limit of that number and a row of their own. Its rings are zeros, and it is read by its own height. One ring alone whose middle lies in the upper 0.4 of the number, with no small sign below it, goes to that number as its degree sign. Without the gap they stay in the number, with a mark and the other reading.
   `settled.rs`: that choice is sure only when exactly one reading fits all that stands at the number ([below](#a-small-ring-at-the-head-of-a-number)).
3. `look.rs`, `paint.rs`, `frame.rs`: each sign becomes a picture of 24 × 24 places and five numbers that say how high and wide it is and where it stands in its row. From here on the three kinds of ink are the same.
4. `judge.rs`, `net.rs`, `kept.rs`: two witnesses. A small network (165,664 bytes) and 3,994 kept examples with a distance map (323,522 bytes). A sign is sure only when both name it.
5. `settle.rs`, `line.rs`: the row decides what a shape cannot: 0/O/o, 1/I/l, a large or a small letter, where a word ends. A zero that stands only among letters which look the same large and small (`0Z`) stays unsure. `decimal.rs`, `rings.rs`, `form.rs`, `alike.rs`: a digit that comes out of a letter, or a letter out of a digit, needs a second witness ([below](#letters-and-digits-that-look-alike)).
6. `read.rs`, `turn.rs`, `alone.rs`, `claim.rs`: a row that does not read is tried from its other end; `stands.rs`: where a row reads both ways round, the page says how it stands; what stands alone is judged by the whole page; `joined.rs`: a sign that is wider than its like can be two, and two texts can be one number; each doubt is put into the claim.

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

**Today `tests/signs` has more signs: 1,916 cases, 723 right, 1,104 unsure, 89 none, 0 WRONG.** Right by door (font / by hand): letters 87 of 216 / 275 of 610; words 3 of 18 / 24 of 52; symbol 0 of 20 / 12 of 77; strokes 14 of 81 / 18 of 97; beside 32 of 111 / 29 of 132; filled 9 of 37; our door letters-strokes 9 of 21 / 171 of 341; letters-filled 40 of 103.

One of the new signs showed a fault: `OZ` by hand was read as a sure `0Z`, at two doors. A zero among such letters is not sure now, and an O is a candidate. No other answer changed by it.

**The large set,** each sign at each size, angle and trouble, is counted in the daily run, in four parts whose sum is compared. Of 108,441 cases 36,882 are right, 64,769 unsure, 6,563 none and **227 WRONG**. They stand by name in [known-large.txt](../tests/judge/known-large.txt). Most are signs on their side that look like another sign that stands upright: 65 times a C as a counterbore, 14 times an L as the same, 17 times a W as a B. 14 lost their decimal point (`.250` read as `250`).

## The made-up sheets, with the true input

`tests/sheets` with 13 parts and 3 seeds: 39 sheets for each of seven styles, 9,502 label texts. The input is the ink that is drawn on the sheet (`tests/judge/truepage.py`). Counted on 2026-12-30:

| | right | right, marked | asked | wrong, marked | WRONG without a mark | texts |
|---|---|---|---|---|---|---|
| **the reader** | 3,790 read + 3,014 named = **6,804** | 1,020 | 1,498 | 179 | **1** | 9,502 |

By style (right / right, marked / asked / wrong, marked / WRONG): hand, by hand 836 / 252 / 224 / 35 / 1; lines, by hand 225 / 78 / 145 / 28 / 0 and 186 named; lines, plain 392 / 62 / 2 / 5 / 0 and 214 named; no-table, by hand 334 / 61 / 44 / 15 / 0; no-table, plain 762 / 124 / 7 / 12 / 0; scan, by hand 136 / 50 / 177 / 9 / 0; scan, plain 464 / 157 / 343 / 23 / 0; screenshot, by hand 128 / 47 / 174 / 23 / 0; screenshot, plain 396 / 180 / 382 / 29 / 0; strokes 60 / 5 / 0 / 0 / 0 and 1,314 named; tidy 57 / 4 / 0 / 0 / 0 and 1,300 named.

**The one that is left, and is not solved:** `STEPPED PIN` by hand, where I and N touch and are read as one sure N. It is 1.13 times as wide as an N of that hand, and hands vary by as much: a bound of 1.12 takes "sure" from 176 right texts and still does not find it. It needs signs that touch in the teaching; the teaching that has them was tried and not taken (above). It stands by name in [known.txt](../tests/judge/known.txt).

`2.125` in a screenshot, where the point hangs on the 2, has a mark now: that 2 is 1.3 times as wide as the others of its sheet (`Joined`, from 1.25 on; it takes "sure" from 3 right texts). The judge found one more when it began to tell `3 4` from `34` (a blank between two digits counts now): a 34 that came out as two sure texts. Two texts of digits with less room between them than between two words are marked.

How the rounds of the work compare was counted on the 36 sheets for each style that there were on 2026-12-29 (8,741 texts): first round 6,320 right and 18 wrong without a mark, second round 6,298 and 2. A few fewer are right, because a text that a line touches or crosses has a mark now, also where it was read right.

### Lettering by hand, counted apart

Texts of the sheets whose letters are by hand (3,208; the 186 of them that the PDF names are left out of "right"): **1,659** right, 1 wrong without a mark (above). In the doors, signs by a hand: 529 right, 713 unsure, 67 none, 0 wrong of 1,309. The second round did not make lettering by hand better: what it built for it is in the teaching that was not taken. Fractions with a slanted or level bar and degree signs are not in the made-up sheets, so nothing is measured for them.

**Real lettering by hand** is measured since [#477](https://github.com/mkinney/pdf2sc/issues/477), on 2,511 signs and 1,484 pairs, fractions, words, rows, numbers and sizes cut out of the public plates of 16 books, six of them for the test only. Of the signs 463 are right, 958 right with a mark, 640 wrong with a mark, **64 WRONG without a mark**, and for 386 nothing is read. Of 285 whole sizes 17 are right. [tests/hand/README.md](../tests/hand/README.md) has the tables, and what they do not say.

### The signs of a size, one by one

A number is worth more than a word. For each text that is a size, the judge counts its signs apart (texts that the PDF names are left out):

| sign | plain: right | right, marked | marked | WRONG | all | by hand: right | right, marked | marked | WRONG | all |
|---|---|---|---|---|---|---|---|---|---|---|
| digits | 3,133 | 1,244 | 122 | 0 | 4,499 | 2,527 | 1,083 | 186 | 0 | 3,796 |
| points | 398 | 124 | 21 | 0 | 543 | 281 | 138 | 41 | 0 | 460 |
| diameter signs | 252 | 58 | 3 | 0 | 313 | 90 | 116 | 5 | 0 | 211 |
| plus-minus signs | 63 | 3 | 4 | 0 | 70 | 41 | 4 | 5 | 0 | 50 |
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

### Fonts that the teaching never saw

The doors (1,916 signs), by where the letters are from:

| letters | right | unsure | none | WRONG | all |
|---|---|---|---|---|---|
| a font that the teaching never saw (9 fonts) | 71 | 121 | 14 | 0 | 206 |
| a font that the teaching has (4 fonts) | 51 | 89 | 7 | 0 | 147 |
| a hand | 529 | 713 | 67 | 0 | 1,309 |
| our own strokes | 72 | 181 | 1 | 0 | 254 |
| all | 723 | 1,104 | 89 | 0 | 1,916 |

A font that was never seen is read as often as one that was taught (34 % and 35 %), and never wrong in silence.

## At any angle

`tests/judge/turned.py chance --seed 1` makes 300 values by chance (sizes, diameters, radii, angles, threads, counts), each in one of 18 fonts and faces, and turns each by every 5 degrees against the clock: 21,600 readings. **32 are wrong without a mark**, by name, font and angle in [known-turned.txt](../tests/judge/known-turned.txt). Counted on 2027-01-01, for each angle right + right with a mark, **WRONG without a mark**, of 300:

| turned on by | from level (0) | from 90 | from 180 | from 270 |
|---|---|---|---|---|
| 0° | 161 + 66, **0** | 157 + 68, **0** | 0 + 172, **0** | 0 + 169, **0** |
| 5° | 153 + 80, **0** | 143 + 89, **0** | 2 + 145, **3** | 2 + 143, **2** |
| 10° | 162 + 60, **0** | 158 + 64, **0** | 0 + 171, **0** | 0 + 170, **0** |
| 15° | 154 + 66, **1** | 151 + 68, **1** | 0 + 168, **0** | 0 + 169, **0** |
| 20° | 137 + 79, **1** | 135 + 80, **1** | 0 + 167, **0** | 0 + 167, **0** |
| 25° | 104 + 101, **1** | 103 + 107, **1** | 0 + 167, **0** | 0 + 168, **0** |
| 30° | 93 + 113, **0** | 93 + 116, **0** | 0 + 169, **0** | 0 + 169, **0** |
| 35° | 105 + 108, **0** | 104 + 111, **0** | 0 + 166, **0** | 3 + 167, **0** |
| 40° | 116 + 100, **0** | 91 + 123, **0** | 0 + 168, **0** | 21 + 154, **0** |
| 45° | 120 + 100, **0** | 51 + 147, **0** | 0 + 168, **0** | 59 + 139, **0** |
| 50° | 121 + 98, **0** | 20 + 152, **0** | 0 + 167, **0** | 103 + 112, **0** |
| 55° | 109 + 108, **0** | 4 + 164, **0** | 0 + 167, **0** | 106 + 110, **1** |
| 60° | 101 + 112, **0** | 0 + 166, **0** | 0 + 165, **0** | 102 + 107, **0** |
| 65° | 96 + 113, **2** | 0 + 168, **1** | 0 + 167, **2** | 99 + 110, **3** |
| 70° | 128 + 83, **2** | 0 + 164, **0** | 0 + 164, **0** | 129 + 83, **2** |
| 75° | 138 + 76, **1** | 0 + 167, **0** | 0 + 167, **0** | 140 + 74, **1** |
| 80° | 156 + 64, **0** | 1 + 167, **1** | 1 + 167, **1** | 159 + 61, **0** |
| 85° | 119 + 101, **0** | 0 + 120, **3** | 0 + 117, **1** | 126 + 96, **0** |

- **Aslant** most values are read as they are level, from below and from the right of the sheet: 206 to 220 of 300 between 30 and 60 degrees are right, for 227 level. About half of them have a mark: 93 to 121 are right without one, for 161 level. The direction of a row comes from its own signs, before they are joined ([#12](https://github.com/mkinney/drawread/issues/12)): the line along the heads of two signs and the line along their feet run the same way (`slope.rs`), and the row is followed from there to both of its ends (`aslant.rs`, `chain.rs`). What is found aslant counts only when it reads as writing, as dashes and crosses of a drawing stand in line too.
- **The page is read twice, and the reading without rows aslant comes first** (`both.rs`). What it says stays, but for this:
  - Three signs or more that agree on one direction, one height and one spacing, more than about 11 degrees from level and from its side, take a sign of a sure text. The longer text has a doubt then, and the sure one is its other reading. The bar of a Ø stands out of its row, so a Ø is not one of the three.
  - Fewer take no sign of a sure text, and do not tear a text apart that could be read with a mark. What they join has a doubt, always: a number of two signs is never newly sure. So `25` at 45 degrees has a mark.
  - A new text is sure only when three of its own signs agree and none of them was in a sure text. The same letters from the same signs keep the doubt that they had.
  - No sign goes out of the answer: what is in no new text stays a text of its own, with a doubt.
- **What can belong to two rows is not sure** (`torn.rs`, the doubt `Aslant`): a sign or a mark that is left beside a row aslant. A size and the limits that `limits.rs` found for it are known to be apart.
- **Not solved:** what the first reading has as sure pieces of a number aslant stays sure where only two signs, or signs of unlike height, could say otherwise (`2` and `5` of a `25`). Of the 32, 17 are numbers in two sure pieces (`192` and `. 3`, mostly of a hand or behind a count with its X) and one is `95` as `SS`; each of them was wrong without a mark before too. One digit alone shows no direction (`4`, or `5°`, which can come out as `S°`). A level digit that stands in line with a number aslant, as high and as near as its signs, is read as one of them, and that can look sure: `42` at 330 degrees beside a level 5 as `642`, 3 of 12,000 such pages with six seeds are newly wrong without a mark, 55 no more. A text that had a mark on a level sheet can be joined with its neighbour and have another reading, with its mark.
- **On its head** a row that reads surely both ways round is settled by `stands.rs`. First by the texts of the page that read one way only, those that the file names too: where most of them stand the other way, it has the mark `Turned` and the other reading beside it. Where they say nothing, a text that stands as drawings are read, from below or from the right, is sure, and one on its head, or on its side the other way, has the mark. A text that reads surely both ways round, and is neither a size nor a word this way but a plain size from its other end, has the mark however the others stand (`96↧` and 196, `ESØ` and Ø53). A plain size is a number (`12`, `.5`, `0.25`, not `086`) with at most one of Ø, R, M, SR, SØ and CR before it and at most one of °, " and ' behind it, or several of these with X or ± between them, as with a count (`4X Ø.281`). A size written in another way, such as in brackets, with a decimal comma or as a fraction, gets no mark by its form: `(93)` on its head can come out as a sure `(E6)` ([#35](https://github.com/mkinney/drawread/issues/35)). The rules of `stands.rs` gave 27 of these values their mark and took "sure" from no right one. In the large set of signs it took "sure" from 13 right ones and in the 1,916 from one, `SØ` and `↧` by hand, and gave no wrong one its mark.
- **The other 14 on their head** ([#13](https://github.com/mkinney/drawread/issues/13)): 5 are words that way (`LS` is 51, `SW` is M5), 9 are not sure from their other end (`S91W` is M165, `086` is 98°). `turned.py traps` asks for 6, 9, 0.9, 6.0, 66, 99, 1 and 7 in each font at each quarter: 53 of 576 are wrong without a mark, all at 180 degrees: 6, 9, 66 and 99. Alone on a page such a value is the same ink as the other one level, and no reader can tell them apart; a mark there would be a mark at each level 6 ([known-traps.txt](../tests/judge/known-traps.txt)).
- **Beside texts that stand level** the page speaks for the wrong reading. `beside.py` puts sizes on their head, in each of the 18 fonts and faces, beside one level 25 or beside four level texts, and each value once level, to see what a mark costs ([known-beside.txt](../tests/judge/known-beside.txt)):

  | values on their head, WRONG without a mark | when level neighbours settled it | **today** |
  |---|---|---|
  | 15 sizes (196, 93, Ø53, M165, Ø6 and so on) beside 25, 270 pages | 72 | **36** |
  | 9 of them beside 25, 12.5, R4 and SECTION, 162 pages | 69 | **32** |
  | the 300 values by chance, seed 1, beside 25 | 2 | **0** |
  | the same, seed 2 | 5 | **2** |

  The same 1,032 values standing level keep their counts: 614 right, 214 right with a mark, 200 wrong with a mark, 4 nothing, 0 WRONG. **What stays wrong:** 66 of the 70 are sizes both ways round (6 and 9, 66 and 99, 196 and 961, 166 and 991, 86 and 98), and their neighbours speak for the wrong one. The other 4 are Ø53 and Ø6 in the font `hand-2`, which are not sure from their other end.
- The judges do not look at the angle that the reader gives.

The 448 values of [values.tsv](../tests/values.tsv) are read level and once more at an angle that the number of each decides. 81 that are right level, with or without a mark, are not right there; 4 are wrong without a mark: two signs of a surface finish that are read as their number alone, `Ø8H8` on its head, and a 6 that is read as one number with its limit of 0.94 times its height (`60`), as it was before.

**Beside a size with limits** nothing that is sure level may get lost. `tests/judge/sizes.py` makes sizes with two limits by chance, 0.6 to 1 times as high, in six fonts, some with a low or a hanging sign (`4x`, `g6`): 4,032 level, the same on their side, 240 at 12 other angles each, and 2,000 numbers aslant with a level digit beside them. Seed 1, counted on 2027-01-01: the size or number right and sure, and **a sure text with a digit that is none of those that stand there**:

| pages | before rows aslant were read | now |
|---|---|---|
| level, 4,032 | 1,483, **339** | the same |
| on their side, 4,032 | 1,163, **337** | the same |
| aslant, 2,880 | 111, **218** | 115, **210** |
| aslant beside a level digit, 2,000 | 514, **21** | 608, **17** |

With six seeds (1, 51, 52, 53, 54, 61), 48,384 pages level and on their side: no right text that was sure lost that, and none is newly wrong without a mark. 601 of them differ at all, in texts that had a mark. The 903 that are left stand by name in [known-sizes.txt](../tests/judge/known-sizes.txt). Most of the level ones are a size joined with a limit that is nearly as high and in line with it; that is so without rows aslant too, and is not solved. With `--other` the judge holds each page against another build of `ask`.

## A small ring at the head of a number

The sign of a degree and the 0 of an upper limit are the same ink at the same place. There is one rule for both, and it looks at the whole group: the number, the ring, and each small sign beside, above or below it, up to four heights of the number away.

- **It is a degree sign** when the ring was read as the sign of its number and no small sign is left over, and when it stands less than a quarter of the number's height behind it or is less than 0.4 as high. A limit has a wider gap and is higher.
- **It is a limit** when it was read as a 0 that belongs to the number, and all the other small signs are one lower limit below it that has its minus.
- **When both fit, or none,** no text of the group is sure. The number keeps its value, and each text has the doubt `Limit`; the number, the ring and a limit without its sign have the other reading beside them too. So `45°` with its sign 0.3 behind is right and has a mark, with `45 0` as the other reading.

`tests/judge/limits.py` draws 6,144 such values by chance, in eight fonts, level and turned by 90 degrees, with gaps of 0.27 to 1.1 capitals (angles from 0.1). Here a drawing is WRONG also when only one of its texts is sure and no whole part of the value: a `45` where `45°` stands. Right / right with a mark / wrong with a mark / **WRONG** / nothing, counted on 2027-01-01:

| set | the reader before limits were read | now |
|---|---|---|
| a size with a limit of 0 and a lower one | 0 / 243 / 1,100 / **193** / 0 | 209 / 602 / 707 / **18** / 0 |
| an angle with plus and minus | 254 / 202 / 271 / **809** / 0 | 125 / 331 / 979 / **101** / 0 |
| an angle alone | 744 / 312 / 262 / **218** / 0 | 397 / 696 / 409 / **34** / 0 |
| a size with one 0 | 0 / 208 / 1,042 / **283** / 3 | 14 / 270 / 1,218 / **31** / 3 |

None of the 184 that are WRONG now was anything else before. **The price:** 476 of the 998 that were right without a mark have one now, all of them angles whose sign stands about a quarter of the number's height or more behind it. Most of the 184 are numbers that came apart into two sure texts (`7` and `.5`), which is another fault. The counts stand in [limits.tsv](../tests/answers/limits.tsv) for each set and font, and WRONG may only get fewer.

## Text that hangs together with a line

In a picture, ink that is much longer than a letter is high goes through three steps before it is cut into pieces (`lines`, `arcs`, `mend`). Straight lines are found as runs of ink along the pixel lines of each slope, with one pixel of play to each side; a stroke that stands at a line and goes on beside it is kept. Arcs are circles through three pixels of the ink that many other pixels lie on, fitted by least squares. What was taken between two pieces of ink that stayed is put back, so that a 4 keeps its bar where a line ran through it. In a vector page a straight stroke that is more than three capitals long is a line of the drawing and is not joined with the signs that it crosses (`through`). What is left of a line at the end of a row is no sign of it (`stubs`). A row with ink that was cut, with ink taken out of its box, or with a line through it gets the mark `Crossed`; a row of three signs or more that was cut and cannot be read is handed on with that mark, not dropped.

## Input that is damaged on purpose

`tests/judge/damage.py` damages one label text of each sheet: a letter of another size, a stroke missing, a line through the text; in pictures a blot, a line, or half a letter erased. Of the 960 damaged texts (703 of them named, where the damage does not reach the letters) 52 are right, 85 right with a mark, 73 asked, 43 wrong with a mark and **4 WRONG without a mark**. On the sheets of 2026-12-29 (860 texts) the first round had 49, the second 10.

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
- A level row that reads as well from its other end (66 and 99, 68 and 89) is taken level, without a mark, where no other text of the page says that it stands on its head ([#13](https://github.com/mkinney/drawread/issues/13)). **A size on its head that is another size this way is sure and wrong where the other texts of the page stand level:** 66 beside a level 25 is a sure 99, and 196 in a font whose 1 is one stroke is a sure 961. A decimal point at half height (`23·4`) is not tested.
- Signs of tolerance frames, welds and surfaces come out as `�` or with `Framed`, not as what they are.
- A fraction with a level bar and a number above another come out as rows of their own.
- Lettering by hand is not better than in the first round, and the teaching with our own pen strokes was not taken (above). Fractions, degree signs, commas as short strokes and a 7 with a bar have shapes in the teaching code and no test that measures them.
- Worn paper: faint ink, broken and thick strokes, fax and JPEG still give wrong answers without a mark (the table above).
- A dash before a number in a picture is never sure, so a true minus always gets a mark.
- How many marked texts stand where the labels have none is not counted by the judge: a mark too many costs a person a look and is not in the tables above.

## The tools

`./check.sh` runs all that has to hold. By hand:

    python3 -I tests/judge/doors.py pack                                    the signs, into target/letters/doors
    python3 -I tests/judge/run.py doors [--way net]
    python3 -I tests/judge/alike.py                                         words with signs that look alike
    python3 -I tests/judge/turned.py traps                                  values that are another value on their head
    python3 -I tests/judge/beside.py                                        values on their head beside texts that stand level
    python3 -I tests/judge/turned.py chance [--seed 1]                      300 values by chance, at each 5 degrees (5 minutes)
    python3 -I tests/judge/limits.py [--seed 1]                             a degree sign or a limit of 0, by chance
    python3 -I tests/judge/sizes.py [--seed 1] [--other ASK]                sizes with two limits, by chance, level and aslant
    python3 -I tests/judge/sheets.py pack                                   the sheets, into target/letters/sheets
    python3 -I tests/judge/damage.py --seed 1                               the damaged sheets, for `--damaged 1`
    python3 -I tests/judge/run.py sheets [--damaged 1] [--worn faint] [--known tests/judge/known.txt]
    python3 -I tests/judge/test_score.py                                    the judge judges itself
    python3 -I tests/judge/test_parts.py                                    a worse or missing part of the long check is red
    cargo test --release --test hand -- --nocapture                         real lettering by hand, cut out of old plates
    cargo run --release --all-features --example trace -- PACK [OUT.pgm]    the pieces and rows of a page, to see why a sign was lost

`examples/ask` reads a pack and prints one line of JSON for each page: that is what the judges get. They are Python and share no code with the reader. `tests/pairs.rs` holds the pairs that are easily taken for each other (the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø, ± and +).

**The form of a pack:** `case <name> [words]`, `size <w> <h>`, `cap <points>`, `s <pen> x,y ...` a stroke, `f x,y ... ; x,y ...` a filled shape with its outlines, `p <w> <h> <offset> a b c d e f` a picture whose pixels are in `<pack>.bin`, `n <left> <top> <right> <bottom> <text>` a named text, `end`.

## Still to do

1. a way to ask less: in a scan nearly each right number has a mark;
2. a decimal point in a coarse picture, and one with a wide gap behind it;
3. the sign of a surface finish, the frame of a tolerance, and the box or ring around a text;
4. an empty `known.txt`, and the worn sheets counted in the daily run like the others;
5. fractions in the made-up sheets, with a slanted and with a level bar. The judge tells `1 1/2` from `11/2` already.
