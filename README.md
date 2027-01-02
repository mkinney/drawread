# drawread

Reads the letters, digits and signs of technical drawings where the file does not name them: from strokes of a pen, filled shapes, or pixels. Rust, no dependencies, runs in the browser as WebAssembly.

**What it is not sure of, it says.** Each text comes with its place, its angle, what else it can be, and what is doubtful about it. A thread that is not in its list of the usual ones, metric and inch, has a mark too, and the usual one beside it when one look-alike makes it: `1/4-2O`, or 1/4-20? So has a word that is one look-alike away from one that drawings use (`THRV`, or THRU?), and an inch fraction that is on no rule (`1/18`, or 1/16?).

## An example

![A base plate with its sizes](docs/example.png)

A made-up drawing of our own, and what comes out of `cargo run --release --example read -- docs/example.png`:

      left     top  angle  text
     411.8     8.2      0  4X Ø.281 THRU
      62.9     8.2      0  Ø.875 THRU
     416.1   131.5      0  1.750   ? Narrow   or 1 .750 or 1.7SO
       7.7   131.5      0  2.750
      36.0   185.3      0  1.250
     417.6   212.6      0  .500
     225.6   258.2      0  3.500
      35.5   258.2      0  .500
     127.2   280.3      0  1.750   ? Narrow   or 1 .750 or 1.7bO
     225.1   301.9      0  4.500

It also prints twelve scraps, left out here: pieces of circles and center lines, each with a `?` and its doubt, such as `� ? Unknown, Crossed`. All ten texts are right; the two `1.750` have a doubt, with what else they could be.

In a program:

```rust
use drawread::{Page, Picture, Reader};

fn read(w: usize, h: usize, grey: Vec<u8>, dpi: f64) {
    let step = 72.0 / dpi; // all places are points of 1/72 inch, from the top left corner
    let page = Page {
        width: w as f64 * step,
        height: h as f64 * step,
        pictures: vec![Picture { w, h, grey, to_page: [step, 0.0, 0.0, step, step / 2.0, step / 2.0] }],
        ..Page::default()
    };
    let reader = Reader::new().expect("the numbers that the crate was built with");
    for text in reader.read(&page).expect("no more ink than a drawing has").texts {
        println!("{} at {:?}, sure: {}", text.letters, text.area, text.is_sure());
    }
}
```

A page can also have `strokes` and `fills`, and the texts that the file names itself (`named`): they help to read what stands beside them. To use it: `drawread = { git = "https://github.com/mkinney/drawread", tag = "v0.1.0" }`, or the packed crate of a [release](https://github.com/mkinney/drawread/releases).

## How good it is today

| what is read | right | right, with a mark | wrong, with a mark | nothing, or "I do not know" | **WRONG without a mark** |
|---|---|---|---|---|---|
| 644 values alone, one by one | 198 | 226 | 197 | 0 | **23** |
| the same 644 values, each at one other angle | 61 | 210 | 350 | 19 | **4** |
| 300 values by chance, each at every 5 degrees: 21,600 | 2,648 | 11,149 | 7,748 | 53 | **2** |
| 8 values that are another one on their head, in 18 fonts at each quarter: 576 | 64 | 259 | 199 | 54 | **0** |
| 1,032 values on their head beside texts that stand level | 2 | 489 | 466 | 11 | **64** |
| 6,144 values with a small ring at the head of a number: a degree sign, or a limit of 0 | 696 | 2,226 | 3,217 | 3 | **2** |
| 700 made-up pages with more than one text, text by text | 692 | 896 | 1,469 | not counted | **14** |
| 6,488 texts on 273 made-up sheets | 3,629 | 1,181 | 179 | 1,498 | **1** |
| 79,550 screenshots of 430 dimensions, a capital 8 to 29 dots high: [from 22 dots on](tests/shots/README.md) no sure number was false, from 27 if the picture may have been made larger. **That is for text level or on its side: for dimensions aslant no safe height is known.** Also at 29 dots a count can stand apart from its size, as a sure `2x` and a sure `.787`, which is 21 of the last column. Beside 8 more a line was read as a sure number | 43,621 | 16,435 | 18,060 | 1,330 | **104** |
| 16,770 screenshots that cut a dimension off, which is no value then | – | 12,141, right or wrong | | 2,483 | **2,146** |
| 1,728 words with signs that look alike (0 and O, 1 and I) | 627 | 708 | 393 | – | **0** |
| 1,138 rows of the lists of threads and drills, metric and inch | 591 | 494 | 53 | – | **0** |
| 2,458 signs and texts in 10 fonts that CAD drawings use | 1,205 | 786 | 372 | 84 | **11** |
| 1,916 single signs | 705 | 1,122, right or wrong | | 89 | **0** |
| 108,441 signs, the same at each size, angle and trouble | 35,744 | 65,919, right or wrong | | 6,563 | **215** |
| 2,511 signs by hand, from books printed before 1931 and one of the US Navy | 406 | 1,015 | 642 | 386 | **62** |

The last column is the one that must become 0. The 23 are signs of a surface finish; nearly half of the 215 are single letters on their side, such as a C that looks like the sign of a counterbore. A 9 on its head, alone on its sheet, is the same ink as a level 6, so neither is sure. The 64 beside level texts are another size on their head (6, 66, 196) whose neighbours speak for the wrong one ([#13](https://github.com/mkinney/drawread/issues/13)). Of the 21,600, 475 right ones have a mark because no thread has their size (`M67`, `M165`). It reads no Chinese, no frames of tolerances and no fractions as one text. [docs/letters.md](docs/letters.md) says how it reads and what it cannot do.

## Add a case

One value, one test. A value that is read wrong is the best help:

1. Cut it out as a small PNG, from a drawing that **everybody may copy**, and put it into `tests/values/`.
2. Add a line to [tests/values.tsv](tests/values.tsv): a name, what it says, the picture, where it is from, its licence. [tests/values/README.md](tests/values/README.md) says what each column is.
3. `./check.sh --write` fills in what is read today.

For drawings that must stay private there is `cargo run --release --example score -- FOLDER`. It counts, and shows nothing: [docs/score.md](docs/score.md).

## Work on it

`./check.sh` runs format, clippy, tests and judges; `./check.sh --daily` runs what is slow, or parts of it by name (`--write` makes the lists of either new). [AGENTS.md](AGENTS.md) has the rules, [CHANGELOG.md](CHANGELOG.md) what has changed.

Apache-2.0. What is in the tests and not ours has its source and licence in [tests/README.md](tests/README.md) and [NOTICE](NOTICE), and each font in [tests/fonts/FONTS.md](tests/fonts/FONTS.md).
