//! A teaching that was TRIED AND NOT TAKEN: the numbers in `src/` are not made by this program but by `examples/teach`.
//! It is kept as it was run, so that what it tried is not lost: our own lettering by hand (`pen.rs`), a point or comma that
//! hangs on a digit and a line beside or through a digit (`make.rs`), and wear (`wear.rs`). Taught so with seed 1, its
//! numbers read fewer made-up sheets right; the README has the counts ("The teaching that was tried and not taken").
//!
//!     python3 -I tests/judge/shapes.py --out target/letters/shapes.pack     the shapes: fonts, strokes, hands
//!     cargo run --release --example teach_tried -- target/letters/shapes.pack <folder> [--seed 1] [--steps 30000] [--without-way 1]
//!     cargo run --release --example teach_tried -- - - --show target/letters/pen.pgm  our lettering by hand, to look at
//!
//! It writes `letters.bin` and `examples.bin` into the folder that is named: never name `src`. The same shapes, seed and
//! steps give the same bytes on the same computer and compiler. `--without-way`: this way of writing of tests/signs is left
//! out, to measure a way of writing that was never seen. The steps of the learning are those of `examples/teach`.
//! Provenance: original code.

#[path = "../teach/learn.rs"]
mod learn;
mod make;
#[path = "../pack/mod.rs"]
mod pack;
mod pen;
mod wear;

use drawread::inside::kept;
use drawread::inside::net::{INPUT, Layer, NONE, Net, shape};
use drawread::inside::signs::{SIGNS, twins};
use learn::{Adam, Blame, add, blame, nothing};
use make::{Dice, Shapes, plain, sample};
use std::path::Path;

const PARTS: usize = 4;
const EACH: usize = 16;

fn made_up(seed: u64, step: u64, part: u64) -> Dice {
    let mut dice = Dice(
        seed ^ step.wrapping_mul(0xA24B_AED4_963E_E407) ^ part.wrapping_mul(0x9FB2_1C65_1E98_DF25),
    );
    dice.next();
    dice
}

/// The blame of one part of a step, and how wrong and how often right it was.
fn part(net: &Net, shapes: &Shapes, mut dice: Dice) -> (Blame, f32, usize) {
    let mut sum = nothing(net.signs.len());
    let (mut loss, mut right) = (0.0, 0);
    let mut done = 0;
    while done < EACH {
        let Some((input, sign)) = sample(shapes, &mut dice) else {
            continue;
        };
        let (l, r) = blame(net, &input, sign, &mut sum);
        loss += l;
        right += usize::from(r);
        done += 1;
    }
    (sum, loss, right)
}

fn fresh(signs: Vec<char>, dice: &mut Dice) -> Net {
    let ins = [
        25,
        9 * drawread::inside::net::FIRST,
        drawread::inside::net::FLAT,
        drawread::inside::net::HIDDEN,
    ];
    let mut ins = ins.into_iter();
    let layers = shape(signs.len()).map(|[weights, sums]| {
        let wide = (2.0 / ins.next().unwrap_or(1) as f64).sqrt();
        Layer {
            weights: (0..weights).map(|_| (dice.bell() * wide) as f32).collect(),
            add: vec![0.0; sums],
        }
    });
    Net { signs, layers }
}

/// On letters that the teaching did not see: how many are right, and for each bound how many answers are at least so sure
/// and how many of those are wrong. A twin counts as right: the row chooses between twins.
fn tried(net: &Net, shapes: &Shapes, seed: u64) -> String {
    const BOUNDS: [f32; 8] = [0.0, 0.5, 0.8, 0.9, 0.95, 0.98, 0.99, 0.999];
    let mut dice = made_up(seed, u64::MAX, 0);
    let (mut all, mut taken, mut wrong) = (0, [0; 8], [0; 8]);
    while all < 20_000 {
        let Some((input, sign)) = sample(shapes, &mut dice) else {
            continue;
        };
        let likely = net.likely(&input);
        let best = (0..likely.len())
            .max_by(|a, b| likely[*a].total_cmp(&likely[*b]))
            .unwrap_or(0);
        let same = best == sign || twins(net.signs[sign]).any(|t| t == net.signs[best]);
        // the share of a sign and its twins together
        let share: f32 = likely[best]
            + twins(net.signs[best])
                .filter_map(|t| net.signs.iter().position(|s| *s == t))
                .map(|i| likely[i])
                .sum::<f32>();
        all += 1;
        for (i, bound) in BOUNDS.iter().enumerate() {
            taken[i] += usize::from(share >= *bound);
            wrong[i] += usize::from(share >= *bound && !same);
        }
    }
    let rows = BOUNDS.iter().enumerate().map(|(i, b)| {
        format!(
            "  sure from {b}: {} of {all} taken, {} of them wrong",
            taken[i], wrong[i]
        )
    });
    rows.collect::<Vec<_>>().join("\n")
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [pack, out, ..] = args.as_slice() else {
        return Err(
            "teach <shapes.pack> <folder> [--seed n] [--steps n] [--without-way n]".to_string(),
        );
    };
    let option = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .and_then(|n| n.parse::<u64>().ok())
    };
    let (seed, steps, without) = (
        option("--seed").unwrap_or(1),
        option("--steps").unwrap_or(30_000),
        option("--without-way"),
    );
    // `--show <file.pgm>`: 400 made-up signs of our own lettering by hand as one picture, to look at; nothing is taught.
    if let Some(file) = args
        .iter()
        .position(|a| a == "--show")
        .and_then(|i| args.get(i + 1))
    {
        let signs: Vec<char> = SIGNS.chars().chain([NONE]).collect();
        let shapes = Shapes::new(Vec::new(), &signs, |_| true);
        let (mut dice, side) = (made_up(seed, 0, 7), drawread::inside::net::SIDE);
        let mut grey = vec![255u8; 400 * side * side];
        let mut done = 0;
        while done < 400 {
            let Some((input, sign)) = sample(&shapes, &mut dice) else {
                continue;
            };
            if sign == signs.len() - 1 && done % 8 != 0 {
                continue;
            }
            for (i, ink) in input[..side * side].iter().enumerate() {
                let (x, y) = (done % 20 * side + i % side, done / 20 * side + i / side);
                grey[y * 20 * side + x] = (255.0 * (1.0 - ink)) as u8;
            }
            done += 1;
        }
        let head = format!("P5\n{} {}\n255\n", 20 * side, 20 * side);
        return std::fs::write(file, [head.into_bytes(), grey].concat()).map_err(|e| e.to_string());
    }
    let text = std::fs::read_to_string(pack).map_err(|e| format!("{pack}: {e}"))?;
    let cases =
        crate::pack::read(&text, &[]).map_err(|e| format!("{pack}: line {} is broken", e.0))?;
    let signs: Vec<char> = SIGNS.chars().chain([NONE]).collect();
    let left_out = |c: &crate::pack::Case| {
        let from_signs = c.words.get(1).is_some_and(|s| s.starts_with("signs:"));
        from_signs && c.words.get(2).and_then(|w| w.parse::<u64>().ok()) == without
    };
    let shapes = Shapes::new(cases, &signs, |c| without.is_none() || !left_out(c));
    let counts: Vec<usize> = shapes
        .of
        .iter()
        .map(|g| g.iter().map(Vec::len).sum())
        .collect();
    println!(
        "{} shapes of {} signs; the fewest has {}",
        counts.iter().sum::<usize>(),
        signs.len(),
        counts.iter().min().unwrap_or(&0)
    );
    if counts.contains(&0) {
        return Err("a sign has no shape".to_string());
    }

    let mut net = fresh(signs.clone(), &mut made_up(seed, 0, 99));
    let mut adam = Adam::new(signs.len());
    let (mut loss, mut right) = (0.0, 0);
    for step in 0..steps {
        let parts: Vec<(Blame, f32, usize)> = std::thread::scope(|scope| {
            let net = &net;
            let shapes = &shapes;
            let all: Vec<_> = (0..PARTS)
                .map(|p| scope.spawn(move || part(net, shapes, made_up(seed, step + 1, p as u64))))
                .collect();
            all.into_iter().filter_map(|t| t.join().ok()).collect()
        });
        if parts.len() != PARTS {
            return Err("a part of the work failed".to_string());
        }
        let mut sum = nothing(signs.len());
        for (b, l, r) in &parts {
            add(&mut sum, b);
            loss += l;
            right += r;
        }
        // from 0.002 down to a twentieth of it, along a half wave
        let done = step as f32 / steps as f32;
        let rate = 0.0001 + 0.0019 * 0.5 * (1.0 + (std::f32::consts::PI * done).cos());
        adam.step(&mut net, &sum, PARTS * EACH, rate);
        if (step + 1) % 1000 == 0 {
            let n = (1000 * PARTS * EACH) as f32;
            println!(
                "step {}: wrong by {:.3}, right {:.1} %",
                step + 1,
                loss / n,
                100.0 * right as f32 / n
            );
            (loss, right) = (0.0, 0);
        }
    }

    let bytes = net.to_bytes();
    let written = Net::from_bytes(&bytes).ok_or("the net cannot be read again")?;
    println!(
        "as it is written, on 20000 letters that it did not see:\n{}",
        tried(&written, &shapes, seed)
    );
    let folder = Path::new(out);
    std::fs::write(folder.join("letters.bin"), &bytes).map_err(|e| e.to_string())?;

    let clean = shapes
        .of
        .iter()
        .zip(&signs)
        .flat_map(|(groups, sign)| groups.iter().flatten().map(move |s| (sign, s)));
    let examples: Vec<(char, [f32; INPUT])> = clean
        .filter(|(_, s)| !s.by_hand)
        .filter_map(|(c, s)| Some((*c, plain(s)?)))
        .collect();
    let mut file = kept::head(examples.len());
    examples
        .iter()
        .for_each(|(c, input)| file.extend(kept::to_bytes(*c, input)));
    std::fs::write(folder.join("examples.bin"), &file).map_err(|e| e.to_string())?;
    println!(
        "letters.bin: {} bytes; examples.bin: {} examples, {} bytes",
        bytes.len(),
        examples.len(),
        file.len()
    );
    Ok(())
}
