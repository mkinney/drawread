//! Wears the pictures of a pack as paper, light, a copier, a fax, a blueprint and a JPEG file wear a real sheet, so that
//! the tests can ask the reader about made-up sheets that look used. What stands on a sheet stays where it is: the
//! truth of the pack holds for the worn pack too.
//!
//!     cargo run --release --example wear -- <in.pack> <out.pack> <kind> [--seed 1]
//!
//! Kinds: `grain` (paper grain and fibres), `light` (light that falls off to one side, and a shadow), `faint` (half of
//! the sheet in ink that is a third as dark), `broken` (thin strokes with gaps), `thick` (strokes that run together),
//! `blueprint` (light on dark), `fax` (black and white with ragged edges and dots), `jpeg` (blocks of eight pixels with
//! few waves), `dpi100`, `dpi300`, `dpi600` (the same sheet with so many pixels to the inch, where it had 150).
//! The same pack, kind and seed give the same bytes.
//! Provenance: original code. The blocks follow the cosine transform of the JPEG standard, written from its definition.

use std::fmt::Write as _;

/// Numbers that look random and are the same in each run: SplitMix64, a public domain generator.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    fn bell(&mut self) -> f64 {
        let (a, b) = (self.unit().max(1e-12), self.unit());
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}

struct Grey {
    w: usize,
    h: usize,
    v: Vec<u8>,
}

fn byte(g: f64) -> u8 {
    g.round().clamp(0.0, 255.0) as u8
}

/// Noise that changes slowly: random values on a coarse grid, mixed between its corners.
fn clouds(w: usize, h: usize, cell: usize, dice: &mut Dice) -> Vec<f32> {
    let (cw, ch) = (w / cell + 2, h / cell + 2);
    let coarse: Vec<f32> = (0..cw * ch).map(|_| dice.bell() as f32).collect();
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (gx, gy) = (x / cell, y / cell);
            let (u, v) = (
                (x % cell) as f32 / cell as f32,
                (y % cell) as f32 / cell as f32,
            );
            let at = |i: usize, j: usize| coarse[j * cw + i];
            let above = at(gx, gy) * (1.0 - u) + at(gx + 1, gy) * u;
            let below = at(gx, gy + 1) * (1.0 - u) + at(gx + 1, gy + 1) * u;
            out.push(above * (1.0 - v) + below * v);
        }
    }
    out
}

fn grain(p: &mut Grey, strong: f64, dice: &mut Dice) {
    let fibres = clouds(p.w, p.h, 6, dice);
    for (g, f) in p.v.iter_mut().zip(&fibres) {
        *g = byte(f64::from(*g) + dice.bell() * strong + f64::from(*f) * strong * 0.6);
    }
}

fn light(p: &mut Grey, dice: &mut Dice) {
    let (turn, fall) = (dice.range(0.0, 6.3), dice.range(0.25, 0.45));
    let shadow = clouds(p.w, p.h, p.w.max(p.h) / 5 + 1, dice);
    let (w, h) = (p.w as f64, p.h as f64);
    for (i, g) in p.v.iter_mut().enumerate() {
        let (x, y) = ((i % p.w) as f64 / w - 0.5, (i / p.w) as f64 / h - 0.5);
        let side = (x * turn.cos() + y * turn.sin() + 0.5).clamp(0.0, 1.0);
        let factor = 1.0 - fall * side - 0.08 * f64::from(shadow[i]).abs();
        *g = byte(f64::from(*g) * factor);
    }
}

/// The ink of one half of the sheet, left or right of a slanted border, is a third to a half as dark.
fn faint(p: &mut Grey, dice: &mut Dice) {
    let (keep, lean, left) = (
        dice.range(0.3, 0.5),
        dice.range(-0.3, 0.3),
        dice.unit() < 0.5,
    );
    for (i, g) in p.v.iter_mut().enumerate() {
        let (x, y) = ((i % p.w) as f64 / p.w as f64, (i / p.w) as f64 / p.h as f64);
        if (x + lean * (y - 0.5) < 0.5) == left {
            *g = byte(255.0 - keep * (255.0 - f64::from(*g)));
        }
    }
}

/// Each pixel takes the lightest (true) or the darkest of itself and its four neighbours.
fn spread(p: &mut Grey, lighter: bool) {
    let old = p.v.clone();
    let (w, h) = (p.w, p.h);
    for (i, g) in p.v.iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        let mut pick = old[i];
        let mut take = |j: usize| {
            pick = if lighter {
                pick.max(old[j])
            } else {
                pick.min(old[j])
            };
        };
        if x > 0 {
            take(i - 1);
        }
        if x + 1 < w {
            take(i + 1);
        }
        if y > 0 {
            take(i - w);
        }
        if y + 1 < h {
            take(i + w);
        }
        *g = pick;
    }
}

fn broken(p: &mut Grey, dice: &mut Dice) {
    // Half of the way to the lightest neighbour: thin strokes get thinner and lighter, and in places the stroke is gone.
    let old = p.v.clone();
    spread(p, true);
    let gaps = clouds(p.w, p.h, 3, dice);
    for (i, g) in p.v.iter_mut().enumerate() {
        let mixed = (f64::from(*g) + f64::from(old[i])) / 2.0;
        // where the pen did not hold, the paper beside the stroke shows
        *g = byte(if gaps[i] > 1.1 { f64::from(*g) } else { mixed });
    }
}

fn blueprint(p: &mut Grey, dice: &mut Dice) {
    let uneven = clouds(p.w, p.h, p.w.max(p.h) / 4 + 1, dice);
    for (i, g) in p.v.iter_mut().enumerate() {
        let ink = (255.0 - f64::from(*g)) / 255.0;
        let ground = 55.0 + 10.0 * f64::from(uneven[i]);
        *g = byte(ground + ink * (215.0 - ground) + dice.bell() * 5.0);
    }
}

fn fax(p: &mut Grey, dice: &mut Dice) {
    for g in p.v.iter_mut() {
        let edge = 150.0 + dice.bell() * 30.0;
        let mut black = f64::from(*g) < edge;
        if dice.unit() < 0.0015 {
            black = !black;
        }
        *g = if black { 0 } else { 255 };
    }
}

/// Of each block of eight by eight pixels the 4 by 4 coarsest waves stay, rounded to coarse steps.
fn jpeg(p: &mut Grey) {
    const B: usize = 8;
    const KEPT: usize = 4;
    let wave = |k: usize, n: usize| {
        let scale = if k == 0 {
            (1.0 / B as f32).sqrt()
        } else {
            (2.0 / B as f32).sqrt()
        };
        scale * (std::f32::consts::PI * (n as f32 + 0.5) * k as f32 / B as f32).cos()
    };
    let table: Vec<f32> = (0..B * B).map(|i| wave(i / B, i % B)).collect();
    let (w, h) = (p.w, p.h);
    for by in (0..h).step_by(B) {
        for bx in (0..w).step_by(B) {
            let (bw, bh) = (B.min(w - bx), B.min(h - by));
            let mut found = [0.0f32; KEPT * KEPT];
            for (i, f) in found.iter_mut().enumerate() {
                let (ky, kx) = (i / KEPT, i % KEPT);
                let mut sum = 0.0;
                for y in 0..bh {
                    for x in 0..bw {
                        sum += f32::from(p.v[(by + y) * w + bx + x])
                            * table[ky * B + y]
                            * table[kx * B + x];
                    }
                }
                let step = 10.0 + 12.0 * (kx + ky) as f32;
                *f = (sum / step).round() * step;
            }
            for y in 0..bh {
                for x in 0..bw {
                    let waves = found.iter().enumerate();
                    let sum: f32 = waves
                        .map(|(i, f)| f * table[i / KEPT * B + y] * table[i % KEPT * B + x])
                        .sum();
                    p.v[(by + y) * w + bx + x] = byte(f64::from(sum));
                }
            }
        }
    }
}

/// The picture with `by` times as many pixels each way: the mean of what a new pixel covers, or mixed between four.
fn sized(p: &Grey, by: f64) -> Grey {
    let (w, h) = (
        ((p.w as f64 * by).round() as usize).max(1),
        ((p.h as f64 * by).round() as usize).max(1),
    );
    let old = |x: isize, y: isize| -> f64 {
        let (x, y) = (
            x.clamp(0, p.w as isize - 1) as usize,
            y.clamp(0, p.h as isize - 1) as usize,
        );
        f64::from(p.v[y * p.w + x])
    };
    let mut v = Vec::with_capacity(w * h);
    for j in 0..h {
        for i in 0..w {
            let (x, y) = ((i as f64 + 0.5) / by - 0.5, (j as f64 + 0.5) / by - 0.5);
            if by < 1.0 {
                let (reach, mut sum, mut count) = ((0.5 / by).ceil() as isize, 0.0, 0.0);
                for dy in -reach..=reach {
                    for dx in -reach..=reach {
                        let near = (dx as f64).abs() <= 0.5 / by && (dy as f64).abs() <= 0.5 / by;
                        if near {
                            sum += old(x.round() as isize + dx, y.round() as isize + dy);
                            count += 1.0;
                        }
                    }
                }
                v.push(byte(sum / count));
            } else {
                let (left, top) = (x.floor(), y.floor());
                let (u, t) = (x - left, y - top);
                let (l, o) = (left as isize, top as isize);
                let above = old(l, o) * (1.0 - u) + old(l + 1, o) * u;
                let below = old(l, o + 1) * (1.0 - u) + old(l + 1, o + 1) * u;
                v.push(byte(above * (1.0 - t) + below * t));
            }
        }
    }
    Grey { w, h, v }
}

/// The worn picture, and by how much it has more pixels each way.
fn worn(mut p: Grey, kind: &str, dice: &mut Dice) -> Option<(Grey, f64)> {
    let mut by = 1.0;
    match kind {
        "grain" => grain(&mut p, dice.range(7.0, 13.0), dice),
        "light" => light(&mut p, dice),
        "faint" => {
            faint(&mut p, dice);
            grain(&mut p, 2.5, dice);
        }
        "broken" => broken(&mut p, dice),
        "thick" => spread(&mut p, false),
        "blueprint" => blueprint(&mut p, dice),
        "fax" => fax(&mut p, dice),
        "jpeg" => jpeg(&mut p),
        "dpi100" | "dpi300" | "dpi600" => {
            by = match kind {
                "dpi100" => 100.0 / 150.0,
                "dpi300" => 2.0,
                _ => 4.0,
            };
            p = sized(&p, by);
        }
        _ => return None,
    }
    Some((p, by))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, kind, ..] = args.as_slice() else {
        return Err("wear <in.pack> <out.pack> <kind> [--seed 1]".to_string());
    };
    let seed = args
        .iter()
        .position(|a| a == "--seed")
        .and_then(|i| args.get(i + 1));
    let seed: u64 = seed.and_then(|s| s.parse().ok()).unwrap_or(1);
    let words = std::fs::read_to_string(from).map_err(|e| format!("{from}: {e}"))?;
    let pixels = std::fs::read(format!("{from}.bin")).map_err(|e| format!("{from}.bin: {e}"))?;
    let (mut text, mut bin) = (String::new(), Vec::<u8>::new());
    for (number, line) in words.lines().enumerate() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.first() != Some(&"p") {
            let _ = writeln!(text, "{line}");
            continue;
        }
        let bad = || format!("{from}: line {} is broken", number + 1);
        let whole: Option<Vec<usize>> = parts
            .get(1..4)
            .map(|n| n.iter().filter_map(|n| n.parse().ok()).collect());
        let matrix: Option<Vec<f64>> = parts
            .get(4..10)
            .map(|n| n.iter().filter_map(|n| n.parse().ok()).collect());
        let (Some(&[w, h, at]), Some(&[a, b, c, d, e, f])) = (whole.as_deref(), matrix.as_deref())
        else {
            return Err(bad());
        };
        let grey = pixels.get(at..at + w * h).ok_or_else(bad)?.to_vec();
        let mut dice = Dice(seed ^ (number as u64).wrapping_mul(0xA24B_AED4_963E_E407));
        dice.next();
        let (p, by) =
            worn(Grey { w, h, v: grey }, kind, &mut dice).ok_or(format!("no kind {kind}"))?;
        // The middle of the new pixel i, j lies where the old pixel (i + 0.5) / by - 0.5 lay.
        let shift = 0.5 / by - 0.5;
        let (e, f) = (e + shift * (a + c), f + shift * (b + d));
        let _ = writeln!(
            text,
            "p {} {} {} {} {} {} {} {e} {f}",
            p.w,
            p.h,
            bin.len(),
            a / by,
            b / by,
            c / by,
            d / by
        );
        bin.extend(p.v);
    }
    std::fs::write(to, text).map_err(|e| format!("{to}: {e}"))?;
    std::fs::write(format!("{to}.bin"), bin).map_err(|e| format!("{to}.bin: {e}"))
}
