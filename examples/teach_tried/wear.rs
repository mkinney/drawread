//! What paper, a scanner, a copier, a fax and a JPEG file do to the picture of one sign, made up: soft edges, grain,
//! uneven light, faint and broken strokes, thick strokes that run together, the ragged dots of a fax, the blocks of a
//! JPEG file, and specks. The teaching sees its letters so; the same troubles on a whole sheet are in `examples/wear.rs`.
//! Provenance: original code. A JPEG file keeps of each block of eight by eight pixels the coarse waves and rounds the
//! fine ones away (the cosine transform of the JPEG standard, written here from its definition).

use crate::make::Dice;

/// A picture of `side` times `side` values; 1 is ink.
fn soft(v: &mut [f32], side: usize) {
    let old = v.to_vec();
    let at = |x: isize, y: isize| {
        let inside = x >= 0 && y >= 0 && x < side as isize && y < side as isize;
        if inside {
            old[y as usize * side + x as usize]
        } else {
            0.0
        }
    };
    for (i, place) in v.iter_mut().enumerate() {
        let (x, y) = ((i % side) as isize, (i / side) as isize);
        let around = at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1);
        *place = (2.0 * at(x, y) + around) / 6.0;
    }
}

/// Each pixel takes the most (thicker) or the least (thinner) ink of itself and its four neighbours.
fn spread(v: &mut [f32], side: usize, thicker: bool) {
    let old = v.to_vec();
    for (i, place) in v.iter_mut().enumerate() {
        let (x, y) = (i % side, i / side);
        let mut all = [old[i]; 5];
        if x > 0 {
            all[1] = old[i - 1];
        }
        if x + 1 < side {
            all[2] = old[i + 1];
        }
        if y > 0 {
            all[3] = old[i - side];
        }
        if y + 1 < side {
            all[4] = old[i + side];
        }
        let pick = |a: f32, b: &f32| if thicker { a.max(*b) } else { a.min(*b) };
        *place = all.iter().fold(old[i], pick);
    }
}

/// The blocks of a JPEG file: of each block of `block` pixels only the waves stay that are coarser than `kept`, and
/// those are rounded to steps of `step`.
fn blocks(v: &mut [f32], side: usize, block: usize, kept: usize, step: f32) {
    let wave = |k: usize, n: usize| {
        let scale = if k == 0 {
            (1.0 / block as f32).sqrt()
        } else {
            (2.0 / block as f32).sqrt()
        };
        scale * (std::f32::consts::PI * (n as f32 + 0.5) * k as f32 / block as f32).cos()
    };
    let table: Vec<f32> = (0..block * block)
        .map(|i| wave(i / block, i % block))
        .collect();
    for by in (0..side).step_by(block) {
        for bx in (0..side).step_by(block) {
            let (w, h) = (block.min(side - bx), block.min(side - by));
            let mut found = vec![0.0f32; kept * kept];
            for (i, f) in found.iter_mut().enumerate() {
                let (ky, kx) = (i / kept, i % kept);
                let mut sum = 0.0;
                for y in 0..h {
                    for x in 0..w {
                        sum += v[(by + y) * side + bx + x]
                            * table[ky * block + y]
                            * table[kx * block + x];
                    }
                }
                *f = (sum / step).round() * step;
            }
            for y in 0..h {
                for x in 0..w {
                    let waves = found.iter().enumerate();
                    let sum: f32 = waves
                        .map(|(i, f)| f * table[i / kept * block + y] * table[i % kept * block + x])
                        .sum();
                    v[(by + y) * side + bx + x] = sum.clamp(0.0, 1.0);
                }
            }
        }
    }
}

/// What a scanner or a copy does to the picture of one sign of `side` times `side` values.
pub fn scanned(v: &mut [f32], side: usize, dice: &mut Dice) {
    // how many pixels high the letter was: few pixels are a soft picture
    let high = dice.range(6.0, 40.0);
    // Thick strokes that run together, as a copy of a copy; thin ones that break, as a hard pencil.
    match dice.below(15) {
        0 => spread(v, side, true),
        1 => {
            spread(v, side, false);
            // gaps: a stroke that the pen did not hold
            for _ in 0..dice.below(3) {
                let (x, y) = (dice.below(side), dice.below(side));
                let level = dice.chance(0.5);
                for k in 0..side {
                    let i = if level { y * side + k } else { k * side + x };
                    if dice.chance(0.7) {
                        v[i] = 0.0;
                    }
                }
            }
        }
        _ => {}
    }
    for _ in 0..(18.0 / high).round() as usize {
        soft(v, side);
    }
    // Faint ink, and light that falls off to one side.
    let (low, top) = (dice.range(0.0, 0.2) as f32, dice.range(0.55, 1.0) as f32);
    let (grain, bow) = (dice.range(0.0, 0.1), dice.range(0.6, 1.7) as f32);
    let (fall_x, fall_y) = match dice.chance(0.25) {
        true => (dice.range(-0.5, 0.5) as f32, dice.range(-0.5, 0.5) as f32),
        false => (0.0, 0.0),
    };
    for (i, place) in v.iter_mut().enumerate() {
        let (x, y) = (
            (i % side) as f32 / side as f32 - 0.5,
            (i / side) as f32 / side as f32 - 0.5,
        );
        let light = 1.0 + fall_x * x + fall_y * y;
        let grey = ((*place * light - low) / (top - low))
            .clamp(0.0, 1.0)
            .powf(bow);
        *place = (grey + (dice.bell() * grain) as f32).clamp(0.0, 1.0);
    }
    match dice.below(20) {
        // black and white, as a copier gives it
        0..=5 => {
            let edge = dice.range(0.3, 0.6) as f32;
            v.iter_mut()
                .for_each(|place| *place = if *place > edge { 1.0 } else { 0.0 });
            if dice.chance(0.6) {
                soft(v, side);
            }
        }
        // a fax: black and white with ragged edges, and dots that fell out or in
        6 => {
            for place in v.iter_mut() {
                let edge = 0.45 + (dice.bell() * 0.18) as f32;
                *place = if *place > edge { 1.0 } else { 0.0 };
                if dice.chance(0.012) {
                    *place = 1.0 - *place;
                }
            }
        }
        // a JPEG file: blocks as large as a third or more of the letter, few waves, coarse steps
        7 => {
            let block = (8.0 * side as f64 / high).round().clamp(4.0, 16.0) as usize;
            let kept = (2 + dice.below(3)).min(block);
            blocks(v, side, block, kept, dice.range(0.05, 0.3) as f32);
        }
        _ => {}
    }
    if dice.chance(0.15) {
        for _ in 0..1 + dice.below(3) {
            v[dice.below(side * side)] = 1.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_with_all_its_waves_stays_as_it_was_and_wear_keeps_the_values_in_their_range() {
        let side = 8;
        let old: Vec<f32> = (0..64).map(|i| ((i * 7) % 11) as f32 / 10.0).collect();
        let mut v = old.clone();
        blocks(&mut v, side, 8, 8, 1e-6);
        assert!(old.iter().zip(&v).all(|(a, b)| (a - b).abs() < 1e-3));
        let mut dice = Dice(5);
        for _ in 0..200 {
            let mut v: Vec<f32> = (0..24 * 24)
                .map(|i| f32::from(u8::from(i % 24 > 8 && i % 24 < 12)))
                .collect();
            scanned(&mut v, 24, &mut dice);
            assert!(v.iter().all(|g| (0.0..=1.0).contains(g)));
        }
    }
}
