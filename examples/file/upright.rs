//! A picture that lies a little askew or on its side is set upright before it is read, and each place is carried back
//! to the file. How askew it lies is found from its ink: summed along the rows and the columns of the right slope, the
//! long lines of a drawing and its rows of letters give the sharpest peaks.
//! Provenance: original code. The measure is the sum of the squares of what each row and each column holds, tried
//! for each slope (known as a projection profile, a textbook way).

use crate::load::Grey;

/// The picture in which the slope is looked for has at most this many pixels on its longer side.
const LOOKED_AT: usize = 1400;
/// Degrees: a sheet lies at most this far askew; farther, it is read as it is.
const FARTHEST: f64 = 8.0;
const COARSE: f64 = 0.5;
const FINE: f64 = 0.05;
/// Degrees: less askew than this, the picture stays as it is: each turn blurs it a little.
const LEAST: f64 = 0.1;
/// At most this many pixels of ink are summed.
const MOST_INK: usize = 300_000;

/// From a pixel of a turned picture to the pixel of the picture before: `x = a i + c j + e`, `y = b i + d j + f`.
pub type Back = [f64; 6];
pub const SAME: Back = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

pub fn at(m: &Back, [i, j]: [f64; 2]) -> [f64; 2] {
    [m[0] * i + m[2] * j + m[4], m[1] * i + m[3] * j + m[5]]
}

/// First `second`, then `first`.
pub fn after(first: &Back, second: &Back) -> Back {
    let [e, f] = at(first, [second[4], second[5]]);
    let x = at(first, [second[0], second[1]]);
    let y = at(first, [second[2], second[3]]);
    [
        x[0] - first[4],
        x[1] - first[5],
        y[0] - first[4],
        y[1] - first[5],
        e,
        f,
    ]
}

/// The grey between paper and ink, by the two classes that lie farthest apart (known as the threshold of Otsu, as in `blobs`).
pub fn between(grey: &[u8]) -> u8 {
    let mut counts = [0f64; 256];
    for g in grey {
        counts[usize::from(*g)] += 1.0;
    }
    let all: f64 = counts.iter().sum();
    let total: f64 = counts.iter().enumerate().map(|(i, c)| i as f64 * c).sum();
    let (mut below, mut sum, mut best, mut cut) = (0.0, 0.0, -1.0, 127u8);
    for (i, count) in counts.iter().enumerate() {
        below += count;
        sum += i as f64 * count;
        let above = all - below;
        if below > 0.0 && above > 0.0 {
            let apart = sum / below - (total - sum) / above;
            let spread = below * above * apart * apart;
            if spread > best {
                (best, cut) = (spread, i as u8);
            }
        }
    }
    cut
}

fn sharpness(ink: &[[f32; 2]], degrees: f64, w: usize, h: usize) -> f64 {
    let slope = degrees.to_radians().tan() as f32;
    let (mut rows, mut columns) = (vec![0u32; 2 * (w + h) + 2], vec![0u32; 2 * (w + h) + 2]);
    let (row0, column0) = ((w + h / 2) as f32, (h + w / 2) as f32);
    for [x, y] in ink {
        let row = (y - x * slope + row0).round() as usize;
        let column = (x + y * slope + column0).round() as usize;
        if let Some(n) = rows.get_mut(row) {
            *n += 1;
        }
        if let Some(n) = columns.get_mut(column) {
            *n += 1;
        }
    }
    let square = |all: &[u32]| {
        all.iter()
            .map(|n| f64::from(*n) * f64::from(*n))
            .sum::<f64>()
    };
    square(&rows) + square(&columns)
}

/// By how many degrees the rows of the picture fall to the right (with the clock). 0 where nothing says so.
pub fn askew(grey: &Grey) -> f64 {
    let by = grey.w.max(grey.h).div_ceil(LOOKED_AT).max(1);
    let (w, h) = (grey.w / by, grey.h / by);
    if w < 16 || h < 16 {
        return 0.0;
    }
    // The darkest pixel of each cell: a thin line stays a line.
    let mut small = vec![255u8; w * h];
    for y in 0..h * by {
        let row = &grey.v[y * grey.w..y * grey.w + w * by];
        for (x, g) in row.iter().enumerate() {
            let cell = &mut small[y / by * w + x / by];
            *cell = (*cell).min(*g);
        }
    }
    let cut = between(&small);
    let dark = small.iter().enumerate().filter(|(_, g)| **g <= cut);
    let all: Vec<[f32; 2]> = dark
        .map(|(i, _)| [(i % w) as f32, (i / w) as f32])
        .collect();
    let step = all.len().div_ceil(MOST_INK).max(1);
    let ink: Vec<[f32; 2]> = all.into_iter().step_by(step).collect();
    if ink.len() < 50 {
        return 0.0;
    }
    let best = |angles: &mut dyn Iterator<Item = f64>| {
        let scored = angles.map(|a| (sharpness(&ink, a, w, h), a));
        scored.fold(
            (f64::MIN, 0.0),
            |best, now| if now.0 > best.0 { now } else { best },
        )
    };
    let steps = (FARTHEST / COARSE) as i32;
    let (_, coarse) = best(&mut (-steps..=steps).map(|k| f64::from(k) * COARSE));
    let fine = (COARSE / FINE) as i32;
    let (_, found) = best(&mut (-fine..=fine).map(|k| coarse + f64::from(k) * FINE));
    // At the end of what was tried nothing was found: a hatching, or a sheet that lies farther askew.
    if found.abs() > FARTHEST {
        return 0.0;
    }
    found
}

/// The paper of the picture: its most frequent grey.
fn paper(grey: &Grey) -> u8 {
    let mut counts = [0usize; 256];
    for g in grey.v.iter().step_by(7) {
        counts[usize::from(*g)] += 1;
    }
    let most = counts.iter().enumerate().max_by_key(|(_, c)| **c);
    most.map_or(255, |(i, _)| i as u8)
}

/// The picture turned about its middle so that rows which fell by `degrees` lie level. Each pixel is mixed from the
/// four around its place before the turn; outside of the picture it is paper.
pub fn level(grey: &Grey, degrees: f64) -> (Grey, Back) {
    if degrees.abs() < LEAST {
        return (same(grey), SAME);
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (cx, cy) = ((grey.w as f64 - 1.0) / 2.0, (grey.h as f64 - 1.0) / 2.0);
    let back: Back = [
        cos,
        sin,
        -sin,
        cos,
        cx - cos * cx + sin * cy,
        cy - sin * cx - cos * cy,
    ];
    let blank = f64::from(paper(grey));
    let old = |x: f64, y: f64| -> f64 {
        let inside = x >= 0.0 && y >= 0.0 && x < grey.w as f64 && y < grey.h as f64;
        match inside {
            true => f64::from(grey.v[y as usize * grey.w + x as usize]),
            false => blank,
        }
    };
    let mut v = Vec::with_capacity(grey.w * grey.h);
    for j in 0..grey.h {
        for i in 0..grey.w {
            let [x, y] = at(&back, [i as f64, j as f64]);
            let (left, top) = (x.floor(), y.floor());
            let (u, t) = (x - left, y - top);
            let above = old(left, top) * (1.0 - u) + old(left + 1.0, top) * u;
            let below = old(left, top + 1.0) * (1.0 - u) + old(left + 1.0, top + 1.0) * u;
            v.push((above * (1.0 - t) + below * t).round() as u8);
        }
    }
    (Grey { v, ..same(grey) }, back)
}

fn same(grey: &Grey) -> Grey {
    Grey {
        w: grey.w,
        h: grey.h,
        v: grey.v.clone(),
        dpi: grey.dpi,
        dpi_known: grey.dpi_known,
    }
}

/// The picture turned by `quarters` quarter turns with the clock: no pixel changes.
pub fn quarters(grey: &Grey, quarters: i32) -> (Grey, Back) {
    let (w, h) = (grey.w, grey.h);
    let (wf, hf) = (w as f64 - 1.0, h as f64 - 1.0);
    let (nw, nh, back): (usize, usize, Back) = match quarters.rem_euclid(4) {
        1 => (h, w, [0.0, -1.0, 1.0, 0.0, 0.0, hf]),
        2 => (w, h, [-1.0, 0.0, 0.0, -1.0, wf, hf]),
        3 => (h, w, [0.0, 1.0, -1.0, 0.0, wf, 0.0]),
        _ => return (same(grey), SAME),
    };
    let mut v = Vec::with_capacity(nw * nh);
    for j in 0..nh {
        for i in 0..nw {
            let [x, y] = at(&back, [i as f64, j as f64]);
            v.push(grey.v[y.round() as usize * w + x.round() as usize]);
        }
    }
    let turned = Grey {
        w: nw,
        h: nh,
        v,
        ..same(grey)
    };
    (turned, back)
}

/// How the rows of a page stand that was read: (degrees against the clock, how many letters say so). The quarter turn
/// that the most letters of sure texts have; 0 where none is sure.
pub fn most_turned(rows: &[(f64, usize)]) -> i32 {
    let mut letters = [0usize; 4];
    for (turned, count) in rows {
        let quarter = (turned / 90.0).round() as i32;
        letters[quarter.rem_euclid(4) as usize] += count;
    }
    let all: usize = letters.iter().sum();
    let best = (0..4).max_by_key(|q| letters[*q]).unwrap_or(0);
    match 2 * letters[best] > all {
        true => best as i32,
        false => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(degrees: f64) -> Grey {
        // Rows of short dashes and two long lines, turned about the middle.
        let (w, h) = (600usize, 400usize);
        let (sin, cos) = degrees.to_radians().sin_cos();
        let mut v = vec![255u8; w * h];
        for (i, out) in v.iter_mut().enumerate() {
            let (dx, dy) = ((i % w) as f64 - 300.0, (i / w) as f64 - 200.0);
            let (x, y) = (dx * cos + dy * sin + 300.0, -dx * sin + dy * cos + 200.0);
            let row = (60.0..340.0).contains(&y) && (y as usize % 40) < 3;
            let dash = (80.0..520.0).contains(&x) && (x as usize % 23) < 15;
            let frame = (y - 30.0).abs() < 1.0 || (x - 40.0).abs() < 1.0;
            if (row && dash) || frame {
                *out = 0;
            }
        }
        Grey {
            w,
            h,
            v,
            dpi: 200.0,
            dpi_known: true,
        }
    }

    #[test]
    fn a_sheet_that_lies_askew_is_found_and_set_level() {
        for by in [0.0, 1.5, -3.0, 0.4] {
            let found = askew(&sheet(by));
            assert!((found - by).abs() <= 0.11, "{by}: found {found}");
        }
        let (set, back) = level(&sheet(2.0), askew(&sheet(2.0)));
        assert!(askew(&set).abs() <= 0.11);
        let middle = at(&back, [299.5, 199.5]);
        assert!((middle[0] - 299.5).abs() < 1e-9 && (middle[1] - 199.5).abs() < 1e-9);
    }

    #[test]
    fn a_quarter_turn_moves_no_pixel_and_the_way_back_is_known() {
        let mut grey = sheet(0.0);
        grey.v[5 * 600 + 30] = 77;
        for q in 1..4 {
            let (turned, back) = quarters(&grey, q);
            let place = turned.v.iter().position(|g| *g == 77);
            let [i, j] = place.map_or([0.0; 2], |p| [(p % turned.w) as f64, (p / turned.w) as f64]);
            assert_eq!(at(&back, [i, j]), [30.0, 5.0], "{q} quarters");
            let (again, home) = quarters(&turned, 4 - q);
            assert_eq!(again.v, grey.v);
            assert_eq!(at(&after(&back, &home), [30.0, 5.0]), [30.0, 5.0]);
        }
        // With the clock: what was at the top left is at the top right.
        let (turned, _) = quarters(&grey, 1);
        assert_eq!((turned.w, turned.h), (400, 600));
        assert_eq!(turned.v[30 * 400 + 394], 77);
        assert_eq!(most_turned(&[(90.0, 20), (0.0, 5), (88.0, 3)]), 1);
        assert_eq!(most_turned(&[(90.0, 5), (0.0, 5)]), 0);
    }
}
