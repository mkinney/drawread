# The score

Two things: [the public sets](#the-public-sets), whose numbers the front page shows, and how to [score a private set](#score-a-private-set), whose numbers never come here.

## The public sets

The numbers are not on this page. `examples/board` takes them out of the logs of a run, and CI puts them on the branch [`board`](https://github.com/mkinney/drawread/tree/board), which holds nothing else: `board.tsv` has the data, `table.svg` and three badges are drawn from it. `./check.sh` leaves the same in `target/board`, so each pull request can name its count before and after.

| set | what it is | its judge |
|---|---|---|
| **The check of main** | | after each merge |
| Five whole sheets | the sizes and notes on the five goldens of drawing-to-part, read as pictures ([#54](https://github.com/mkinney/drawread/issues/54)). Until its judge is here: "not measured yet" | `judge/whole.py` * |
| Their title blocks | the texts in the title blocks and frames of these sheets. A sure text that was made of lines is WRONG here too | `judge/whole.py` * |
| Values, one by one | each value of [values.tsv](../tests/values.tsv), read alone | `values.rs` |
| Values at one angle | the same, each at one other angle | `values.rs` |
| Lettering by hand | signs, words, numbers and sizes cut out of public old books ([hand](../tests/hand/README.md)) | `hand.rs` |
| Sizes of CAD programs | dimensions from sheets of FreeCAD, Mitcad and Onshape, as pictures ([cad](../tests/cad/README.md)) | `judge/cad.py` |
| Screenshots | dimensions painted as a screenshot has them. A sure number that was made of the lines beside one is WRONG too | `judge/shots.py` * |
| Screenshots, cut off | dimensions that the edge cuts, which are no value: each sure number is WRONG | `judge/shots.py` * |
| Fonts of CAD drawings | signs and texts in the fonts that CAD programs write with | `judge/cadfonts.py` |
| Threads and drills | the rows of the lists of threads and drills, in two fonts | `judge/usual.py` * |
| Made-up sheets | the texts on whole sheets of our own; what the PDF names itself is left out | `judge/score.py` |
| Several texts on a page | small drawings, judged text by text | `judge/before.py --rows` |
| Head down, beside text | sizes on their head beside texts that stand level | `judge/beside.py` |
| Level, beside text | the same sizes, level | `judge/beside.py` |
| 6, 9 and their like | values that are another one on their head, at each quarter | `judge/turned.py traps` |
| Degree sign or limit | a small ring at the head of a number | `judge/limits.py` |
| Blank before a point | `21 .8`, which is not 21.8 | `judge/before.py` |
| Room at a point | `1.6` or `1. 6`. WRONG is a sure answer where the ink can be both; its judge does not count the rest | `judge/gaps.py` |
| Signs that look alike | words with 0 and O, 1 and I, and so on | `judge/alike.py` |
| Signs like lines | signs that look like lines: 1, I, a dash, a ring | `judge/lost.py` * |
| One weak stroke | words in which a letter has a pale, thin or broken stroke | `judge/weak.py` |
| Examples of the issues | what the reviews found. A text that is gone without a mark is WRONG too | `judge/sure.py` |
| Single signs | the signs of [tests/signs](../tests/signs) | `judge/doors.py` |
| **Once a day** | | each with its day and commit |
| Single signs, large set | the same at each size, angle and trouble | `judge/doors.py --large` |
| Values at each angle | values by chance, each at every 5 degrees | `judge/turned.py chance` |
| Sizes with two limits | by chance, level and aslant. Its judge counts only what is right and sure, and what is WRONG | `judge/sizes.py` |
| Damaged sheets | the texts of the made-up sheets that were damaged on purpose | `judge/damage.py` |
| Screenshots, large set | each look at each height | `judge/shots.py --daily` * |
| The same, cut off | | `judge/shots.py --daily` * |

`*`: the judge is in an open pull request ([#57](https://github.com/mkinney/drawread/pull/57), [#58](https://github.com/mkinney/drawread/pull/58), [#68](https://github.com/mkinney/drawread/pull/68)). Its row comes by itself with its step in `tests/judge/parts.py`; then its name goes out of `COMING` in `examples/board/sets.rs`.

The columns are the verdicts of [tests/values/README.md](../tests/values/README.md): **right**; **right ?**, with a mark; **wrong ?**, with a mark; **nothing**, also "I do not know"; **WRONG**, without a mark. A number with a `*` stands for both with a mark: its judge does not say which are right. [letters.md](letters.md) has what was found out with these sets, with the numbers of that day.

- **wrong without a mark** is the sum of the column WRONG over all sets of the check. The daily sets are not in it. It is green only at 0, and when the check is green. Some texts are in two sets and count twice. When one set was not counted in the last run there is no sum, and it says "not all is counted".
- **goldens** counts only what is right without a mark. It is green when that is all of them, and red when one is WRONG without a mark, also in the title block.
- **tests** are the Rust tests. The examples in the documentation count as one.
- A badge has no number of an older run. A run puts in only its own sets. A set that it did not count, as when one of the two computers is red, keeps its old numbers in the table, and says of which day and commit they are. A run that is started again never takes the place of newer numbers, and one that was cancelled puts in nothing.
- **A new set** gets a line in `examples/board/sets.rs`, how its judge is read in `examples/board/judges.rs`, and a row here. `./check.sh` is red when a step that reads pages (`STEPS` and `NAMES` in `tests/judge/parts.py`) has no row, when a row has no step any more, when a step that ran left no log, and when a judge says its counts in a way that is not understood. Where a judge prints its rows and a sum, the two have to fit.

The rule of a text aslant (`judge/aslant.py`) has no row: it compares two readings and knows no right answer.

## Score a private set

    cargo run --release --example score -- FOLDER

It reads each value of FOLDER alone and prints how many of each kind come out right. It never prints a value, a name or a place, writes nothing and has no network. FOLDER has to lie **outside of this repository**; else it refuses. The counts of a private set are private too: they do not belong here ([AGENTS.md](../AGENTS.md)).

All files are tables in UTF-8 with a head, a tab between two cells and no quotes. A line that begins with `#` is left out.

### `cases.tsv`: one line for each value

| column | what it is |
|---|---|
| `cap` | the height of a capital |
| `wide`, `high` | the size of the value |
| `parts` | its parts with their shapes, below |
| `ink` | its lines, below |

All numbers are hundredths of a point (1/72 inch), from the top left corner of the value, y down. Other columns (`sheet`, `place`, `turned`) may be there and are not used. The value has to stand level.

**`ink`**, with blanks between its words: each sign begins with `F` (a filled shape) or `S` and the width of its pen (`S35`). Then come the corners of its outline or stroke as `across,down`, and `/` before the next one. A `7` and a `1` of two strokes: `S80 0,0 600,0 200,1000 S80 900,200 1100,0 1100,1000`.

**`parts`**, with `|` between two: `main` (a size or a row of a note), `small` (a limit beside it) or `sign` (a sign alone); `[]` or `()` right behind it when it stands in a box or a ring; its box `left,top,right,bottom`; then the key of each of its shapes. `_` is a blank and `__` a wide one. `main 0,0,1453,734 k1 k0 k5|small[] 1600,0,1900,300 k0`. A key is any word without blanks: the same shape has the same key everywhere.

### `labels-a*.tsv` and `labels-b*.tsv`: what the shapes say

Two lists, by two readers who did not see each other's: `key<TAB>label`. A reader can have more files (`labels-a.tsv`, `labels-a-2.tsv`); a later one fills what an earlier one leaves open. **Where the two differ there is no answer, and the value is no test.**

A label is the sign itself (`7`, `Ø`, `孔`) or one of these names: `diameter`, `depth`, `counterbore`, `countersink`, `finish`, `finish-raw`, `finish-any`, `position`, `flatness`, `parallel`, `perpendicular`, `concentric`, `symmetry`, `runout`, `straightness`, `cylindricity`, `profile`, `box`, `triangle`; or `none` (no writing), `unsure`, `other` (a sign that the reader cannot name).

**Without labels:** when `cases.tsv` has a column `says`, that is what each value says, as one text. Then `parts` and the lists are not needed.

### What it prints

A line for each kind (plain sizes, radii and chamfers, holes and threads, tolerances, signs, Chinese notes, the rest), by places, with the number of different values. The verdicts are those of [tests/values/README.md](../tests/values/README.md). A piece of a value, or two values in one cut, is counted apart and is no test.
