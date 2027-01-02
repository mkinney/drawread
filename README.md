# drawread

Reads the letters, digits and signs of technical drawings where the file does not name them: from strokes of a pen, filled shapes, or pixels. Rust, no dependencies, runs in the browser as WebAssembly.

**What it is not sure of, it says.** Each text comes with its place, its angle, what else it can be, and what is doubtful about it.

[![How many texts of the five whole sheets are read right and sure](https://raw.githubusercontent.com/mkinney/drawread/board/badge-goldens.svg)](https://github.com/mkinney/drawread/actions/workflows/ci.yml?query=branch%3Amain)
[![How many Rust tests passed](https://raw.githubusercontent.com/mkinney/drawread/board/badge-tests.svg)](https://github.com/mkinney/drawread/actions/workflows/ci.yml?query=branch%3Amain)
[![How many answers are wrong without a mark, over all sets of the check](https://raw.githubusercontent.com/mkinney/drawread/board/badge-wrong.svg)](https://github.com/mkinney/drawread/actions/workflows/ci.yml?query=branch%3Amain)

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

![A table of today: for each set how many are right, right with a mark, wrong with a mark, not read, and WRONG without a mark](https://raw.githubusercontent.com/mkinney/drawread/board/table.svg)

CI counts these numbers after each merge and once a day, and nobody types them in: [the runs of main](https://github.com/mkinney/drawread/actions/workflows/ci.yml?query=branch%3Amain), [the daily runs](https://github.com/mkinney/drawread/actions/workflows/daily.yml?query=branch%3Amain), [the data](https://github.com/mkinney/drawread/blob/board/board.tsv). [docs/score.md](docs/score.md#the-public-sets) says what each set is.

The last column is the one that must become 0. Most of the single values in it are signs of a surface finish; nearly half of the large set of signs are single letters on their side, such as a C that looks like the sign of a counterbore. A 9 on its head, alone on its sheet, is the same ink as a level 6, so neither is sure. Those on their head beside level texts are another size that way (6, 66, 196), and their neighbours speak for the wrong one ([#13](https://github.com/mkinney/drawread/issues/13)). It reads no Chinese, no frames of tolerances and no fractions as one text. [docs/letters.md](docs/letters.md) says how it reads and what it cannot do.

## Add a case

One value, one test. A value that is read wrong is the best help:

1. Cut it out as a small PNG, from a drawing that **everybody may copy**, and put it into `tests/values/`.
2. Add a line to [tests/values.tsv](tests/values.tsv): a name, what it says, the picture, where it is from, its licence. [tests/values/README.md](tests/values/README.md) says what each column is.
3. `./check.sh --write` fills in what is read today.

For drawings that must stay private there is `cargo run --release --example score -- FOLDER`. It counts, and shows nothing: [docs/score.md](docs/score.md#score-a-private-set).

## Work on it

`./check.sh` runs format, clippy, tests and judges; `./check.sh --daily` runs what is slow, or parts of it by name (`--write` makes the lists of either new). [AGENTS.md](AGENTS.md) has the rules, [CHANGELOG.md](CHANGELOG.md) what has changed.

Apache-2.0. What is in the tests and not ours has its source and licence in [tests/README.md](tests/README.md) and [NOTICE](NOTICE), and each font in [tests/fonts/FONTS.md](tests/fonts/FONTS.md).
