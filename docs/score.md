# Score a private set

    cargo run --release --example score -- FOLDER

It reads each value of FOLDER alone and prints how many of each kind come out right. It never prints a value, a name or a place, writes nothing and has no network. FOLDER has to lie **outside of this repository**; else it refuses. The counts of a private set are private too: they do not belong here ([AGENTS.md](../AGENTS.md)).

All files are tables in UTF-8 with a head, a tab between two cells and no quotes. A line that begins with `#` is left out.

## `cases.tsv`: one line for each value

| column | what it is |
|---|---|
| `cap` | the height of a capital |
| `wide`, `high` | the size of the value |
| `parts` | its parts with their shapes, below |
| `ink` | its lines, below |

All numbers are hundredths of a point (1/72 inch), from the top left corner of the value, y down. Other columns (`sheet`, `place`, `turned`) may be there and are not used. The value has to stand level.

**`ink`**, with blanks between its words: each sign begins with `F` (a filled shape) or `S` and the width of its pen (`S35`). Then come the corners of its outline or stroke as `across,down`, and `/` before the next one. A `7` and a `1` of two strokes: `S80 0,0 600,0 200,1000 S80 900,200 1100,0 1100,1000`.

**`parts`**, with `|` between two: `main` (a size or a row of a note), `small` (a limit beside it) or `sign` (a sign alone); `[]` or `()` right behind it when it stands in a box or a ring; its box `left,top,right,bottom`; then the key of each of its shapes. `_` is a blank and `__` a wide one. `main 0,0,1453,734 k1 k0 k5|small[] 1600,0,1900,300 k0`. A key is any word without blanks: the same shape has the same key everywhere.

## `labels-a*.tsv` and `labels-b*.tsv`: what the shapes say

Two lists, by two readers who did not see each other's: `key<TAB>label`. A reader can have more files (`labels-a.tsv`, `labels-a-2.tsv`); a later one fills what an earlier one leaves open. **Where the two differ there is no answer, and the value is no test.**

A label is the sign itself (`7`, `Ø`, `孔`) or one of these names: `diameter`, `depth`, `counterbore`, `countersink`, `finish`, `finish-raw`, `finish-any`, `position`, `flatness`, `parallel`, `perpendicular`, `concentric`, `symmetry`, `runout`, `straightness`, `cylindricity`, `profile`, `box`, `triangle`; or `none` (no writing), `unsure`, `other` (a sign that the reader cannot name).

**Without labels:** when `cases.tsv` has a column `says`, that is what each value says, as one text. Then `parts` and the lists are not needed.

## What it prints

A line for each kind (plain sizes, radii and chamfers, holes and threads, tolerances, signs, Chinese notes, the rest), by places, with the number of different values. The verdicts are those of [tests/values/README.md](../tests/values/README.md). A piece of a value, or two values in one cut, is counted apart and is no test.
