//! The paper of a picture, before its ink is looked for: a sheet that is light on dark (a blueprint) is turned to dark
//! on light, light that falls off to one side is evened out, and a second ink that is much lighter than the lines of the
//! drawing (grey numbers beside black outlines, a hard pencil beside ink) is found, so that it is not taken for paper.
//! Provenance: original code. The paper of each field of the picture is the grey that three quarters of its pixels are
//! darker than or equal to, the fields are mixed between their middles, and each pixel is set in proportion to its paper
//! (a textbook way to take a slow background away).

/// A field is this many pixels wide and high, and the picture has at least 8 fields along its shorter side.
const FIELD: usize = 48;
/// Greys: paper that differs less than this between its fields is even, and the picture stays as it is.
const EVEN: f64 = 14.0;
/// A field whose paper is darker than this part of the lightest paper around it is ink (a filled face), not shadow.
const SHADOW: f64 = 0.72;
/// Greys: a second ink is at least this much darker than the paper.
const SECOND: f64 = 28.0;
/// Of the pixels of the second ink, at least this part stands away from the dark ink: the soft edge of a dark stroke
/// does not.
const AWAY: f64 = 0.3;
/// Ink lies at least this many spreads of the paper's grain away from the paper.
const FAR: f64 = 3.5;
/// Ink this much as dark as the ink of the page can be a sign, though it is too pale to be read.
const PALE: f64 = 0.1;
/// Greys: the paper of a picture that shows nothing is at least so light; else it can be a piece of ink or of a blueprint.
const LIGHT: f64 = 224.0;

/// The grey that splits `counts` into the two heaps that lie farthest apart, and the mean of each (the threshold known
/// by the name of Otsu). None where there is only one grey.
pub fn heaps(counts: &[usize; 256]) -> Option<(u8, f64, f64)> {
    let all: f64 = counts.iter().sum::<usize>() as f64;
    let sum: f64 = counts
        .iter()
        .enumerate()
        .map(|(g, n)| g as f64 * *n as f64)
        .sum();
    let (mut best, mut found, mut below, mut low) = (0.0, None, 0.0, 0.0);
    for (g, count) in counts.iter().enumerate().take(255) {
        below += *count as f64;
        low += g as f64 * *count as f64;
        if below == 0.0 || below == all {
            continue;
        }
        let apart = low / below - (sum - low) / (all - below);
        let worth = below * (all - below) * apart * apart;
        if worth > best {
            (best, found) = (
                worth,
                Some((g as u8, low / below, (sum - low) / (all - below))),
            );
        }
    }
    found
}

/// The paper: the grey that most pixels have (over five greys), and how far half of all pixels lie from it at most,
/// as the spread of a bell curve.
fn ground(counts: &[usize; 256]) -> (usize, f64) {
    let around = |g: usize| {
        counts[g.saturating_sub(2)..(g + 3).min(256)]
            .iter()
            .sum::<usize>()
    };
    let mode = (0..256).max_by_key(|g| around(*g)).unwrap_or(255);
    let all: usize = counts.iter().sum();
    let mut within = counts[mode];
    let mut far = 0;
    while 2 * within < all && far < 255 {
        far += 1;
        within += counts.get(mode + far).copied().unwrap_or(0);
        within += mode.checked_sub(far).map_or(0, |g| counts[g]);
    }
    (mode, (1.48 * far as f64).max(2.0))
}

/// Ink is what lies far from the paper: where the paper is dark and more lies lighter than it, the sheet is light on
/// dark.
pub fn on_dark(counts: &[usize; 256]) -> bool {
    let (mode, spread) = ground(counts);
    let far = (FAR * spread).ceil() as usize;
    let lighter: usize = counts.iter().skip(mode + far).sum();
    let darker: usize = counts.iter().take((mode + 1).saturating_sub(far)).sum();
    // A sheet with a light ground is no blueprint, whatever lies on it: white specks, a white border around a scan.
    mode < 128 && lighter > 2 * darker
}

/// For dark ink on light paper: (up to which grey a pixel is ink, the mean grey of the ink, of the paper). The two
/// heaps that lie farthest apart; but where that bound would cut into the grain of the paper, because the ink is weak
/// and there is little of it, the bound lies below the grain.
pub fn levels(counts: &[usize; 256]) -> Option<(u8, f64, f64)> {
    let (bound, ..) = heaps(counts)?;
    let (mode, spread) = ground(counts);
    let below_grain = (mode as f64 - FAR * spread).floor().max(0.0) as u8;
    let bound = bound.min(below_grain);
    let mean = |some: &[usize], from: usize| {
        let n: usize = some.iter().sum();
        let sum: f64 = some
            .iter()
            .enumerate()
            .map(|(g, c)| (g + from) as f64 * *c as f64)
            .sum();
        (n > 0).then(|| sum / n as f64)
    };
    let at = usize::from(bound) + 1;
    Some((bound, mean(&counts[..at], 0)?, mean(&counts[at..], at)?))
}

/// Up to which grey a pixel can be ink that is too pale to be read (`company`). `found`: the mean grey of the ink and of the paper;
/// without them the picture shows nothing, and its paper is the grey that most pixels have.
pub fn pale(grey: &[u8], found: Option<(f64, f64)>) -> f64 {
    if let Some((ink, paper)) = found {
        return paper - PALE * (paper - ink);
    }
    let counts = counts(grey);
    let most = (0..256).max_by_key(|g| counts[*g]).unwrap_or(0) as f64;
    match most < LIGHT {
        true => 255.0,
        false => most - PALE * 255.0,
    }
}

pub fn counts(grey: &[u8]) -> [usize; 256] {
    let mut counts = [0usize; 256];
    grey.iter().for_each(|g| counts[usize::from(*g)] += 1);
    counts
}

/// The paper of each field: (how many fields across, down, their greys).
fn fields(grey: &[u8], w: usize, h: usize) -> (usize, usize, Vec<f64>) {
    let side = FIELD.min(w.min(h) / 8).max(8);
    let (across, down) = (w.div_ceil(side), h.div_ceil(side));
    let mut found = Vec::with_capacity(across * down);
    for j in 0..down {
        for i in 0..across {
            let mut counts = [0usize; 256];
            let mut all = 0;
            for y in j * side..((j + 1) * side).min(h) {
                for g in &grey[y * w + i * side..y * w + ((i + 1) * side).min(w)] {
                    counts[usize::from(*g)] += 1;
                    all += 1;
                }
            }
            // three quarters of the pixels are darker or as dark
            let mut seen = 0;
            let quarter = counts.iter().position(|n| {
                seen += n;
                4 * seen >= 3 * all
            });
            found.push(quarter.unwrap_or(255) as f64);
        }
    }
    // A field that is much darker than the lightest one around it is covered by ink: it takes the paper around it.
    let old = found.clone();
    for (k, paper) in found.iter_mut().enumerate() {
        let (i, j) = (k % across, k / across);
        let mut lightest: f64 = 0.0;
        for y in j.saturating_sub(1)..(j + 2).min(down) {
            for x in i.saturating_sub(1)..(i + 2).min(across) {
                lightest = lightest.max(old[y * across + x]);
            }
        }
        if *paper < SHADOW * lightest {
            *paper = lightest;
        }
    }
    (across, down, found)
}

/// The picture as dark ink on even, light paper. None: it is so already.
pub fn evened(grey: &[u8], w: usize, h: usize) -> Option<Vec<u8>> {
    if w < 16 || h < 16 || grey.len() != w * h {
        return None;
    }
    let all = counts(grey);
    heaps(&all)?;
    let on_dark = on_dark(&all);
    let turned: Vec<u8>;
    let grey = match on_dark {
        true => {
            turned = grey.iter().map(|g| 255 - g).collect();
            &turned
        }
        false => grey,
    };
    let (across, down, paper) = fields(grey, w, h);
    let lightest = paper.iter().copied().fold(0.0, f64::max);
    let darkest = paper.iter().copied().fold(255.0, f64::min);
    if lightest - darkest < EVEN {
        return on_dark.then(|| grey.to_vec());
    }
    let side = FIELD.min(w.min(h) / 8).max(8) as f64;
    let at = |i: usize, j: usize| paper[j.min(down - 1) * across + i.min(across - 1)];
    let mut out = Vec::with_capacity(grey.len());
    for y in 0..h {
        let v = ((y as f64 + 0.5) / side - 0.5).max(0.0);
        let (j, t) = (v as usize, v.fract());
        for x in 0..w {
            let u = ((x as f64 + 0.5) / side - 0.5).max(0.0);
            let (i, s) = (u as usize, u.fract());
            let above = at(i, j) * (1.0 - s) + at(i + 1, j) * s;
            let below = at(i, j + 1) * (1.0 - s) + at(i + 1, j + 1) * s;
            let here = (above * (1.0 - t) + below * t).max(1.0);
            let set = f64::from(grey[y * w + x]) * lightest / here;
            out.push(set.round().min(255.0) as u8);
        }
    }
    Some(out)
}

/// A second ink between the paper and the dark ink: the grey up to which a pixel is ink. `bound`: up to there it is
/// the dark ink. None where the greys between are only the soft edges of the dark strokes, or grains that lie alone.
pub fn second(grey: &[u8], w: usize, h: usize, bound: u8) -> Option<u8> {
    let mut light = [0usize; 256];
    for g in grey.iter().filter(|g| **g > bound) {
        light[usize::from(*g)] += 1;
    }
    // What lies between the dark ink and the grain of the paper.
    let (paper, spread) = ground(&light);
    let top = (paper as f64 - FAR * spread).floor();
    if top <= f64::from(bound) {
        return None;
    }
    let top = top as u8;
    // Is this ink of its own, or the edge of the dark one? Count what has no dark pixel within two pixels.
    let (mut all, mut away, mut sum) = (0usize, 0usize, 0.0);
    for y in 0..h {
        for x in 0..w {
            let g = grey[y * w + x];
            if g <= bound || g > top {
                continue;
            }
            all += 1;
            let rows = y.saturating_sub(2)..(y + 3).min(h);
            let near = |j: usize| {
                let row = &grey[j * w + x.saturating_sub(2)..j * w + (x + 3).min(w)];
                row.iter().any(|g| *g <= bound)
            };
            if rows.into_iter().any(near) {
                continue;
            }
            // Ink hangs together; the darkest grains of the paper lie alone.
            let rows = y.saturating_sub(1)..(y + 2).min(h);
            let beside = |j: usize| {
                let row = &grey[j * w + x.saturating_sub(1)..j * w + (x + 2).min(w)];
                row.iter().filter(|g| **g <= top).count()
            };
            if rows.into_iter().map(beside).sum::<usize>() >= 4 {
                away += 1;
                sum += f64::from(g);
            }
        }
    }
    if all < 64 || (away as f64) < AWAY * all as f64 {
        return None;
    }
    // Halfway between this ink and the paper, and below the grain.
    let ink = sum / away as f64;
    (paper as f64 - ink >= SECOND).then(|| (((ink + paper as f64) / 2.0) as u8).min(top))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(ink: impl Fn(usize, usize) -> u8) -> (Vec<u8>, usize, usize) {
        let (w, h) = (480, 320);
        ((0..w * h).map(|i| ink(i % w, i / w)).collect(), w, h)
    }

    #[test]
    fn light_that_falls_off_is_evened_and_a_filled_face_stays_dark() {
        let lines =
            |x: usize, y: usize| y % 40 < 3 || (200..300).contains(&x) && (100..220).contains(&y);
        let (grey, w, h) = sheet(|x, y| {
            let paper = 250.0 - 120.0 * x as f64 / 480.0;
            if lines(x, y) {
                (paper * 0.15) as u8
            } else {
                paper as u8
            }
        });
        let even = evened(&grey, w, h).unwrap_or_default();
        let (left, right) = (even[20 * w + 10], even[20 * w + 470]);
        assert!(
            left.abs_diff(right) < 12 && left > 230,
            "paper {left} {right}"
        );
        assert!(
            even[160 * w + 250] < 70 && even[41 * w + 460] < 70,
            "ink stays ink"
        );
        let (plain, w, h) = sheet(|x, y| if lines(x, y) { 20 } else { 240 });
        assert_eq!(evened(&plain, w, h), None);
    }

    #[test]
    fn weak_ink_on_grainy_paper_is_ink_and_the_grain_is_paper() {
        // paper between 222 and 248, as a bell; one pixel in a hundred is ink of 170
        let mut all = [0usize; 256];
        for (g, n) in [
            (222, 20),
            (226, 300),
            (230, 1500),
            (235, 4000),
            (240, 1500),
            (244, 300),
            (248, 20),
        ] {
            all[g] = n;
        }
        all[170] = 77;
        assert!(!on_dark(&all));
        let (bound, ink, paper) = levels(&all).unwrap_or_default();
        assert!((170..222).contains(&bound), "{bound}");
        assert!((ink - 170.0).abs() < 1.0 && (paper - 235.0).abs() < 2.0);
        // clean paper of one grey with black ink, and the same light on dark
        let mut clean = [0usize; 256];
        (clean[255], clean[0]) = (9000, 500);
        assert!(!on_dark(&clean));
        (clean[255], clean[0]) = (500, 9000);
        assert!(on_dark(&clean));
        // grey paper with white specks and less dark ink is no blueprint
        let mut specks = [0usize; 256];
        (specks[215], specks[255], specks[60]) = (9000, 600, 300);
        assert!(!on_dark(&specks));
    }

    #[test]
    fn a_blueprint_is_turned_and_grey_numbers_are_a_second_ink() {
        let (blue, w, h) = sheet(|_, y| if y % 40 < 3 { 220 } else { 50 });
        let turned = evened(&blue, w, h).unwrap_or_default();
        assert!(turned[w] < 60 && turned[20 * w] > 190);
        // black lines with soft edges, and grey strokes far from them
        let (two, w, h) = sheet(|x, y| match (y % 80, x) {
            (0..=2, _) => 20,
            (3, _) => 130,
            (30..=33, 50..=400) => 165,
            _ => 250,
        });
        let (bound, ..) = heaps(&counts(&two)).unwrap_or_default();
        let next = second(&two, w, h, bound);
        assert!(next.is_some_and(|n| (165..250).contains(&n)), "{next:?}");
        let (one, w, h) = sheet(|_, y| match y % 80 {
            0..=2 => 20,
            3 => 130,
            _ => 250,
        });
        assert_eq!(
            second(&one, w, h, bound),
            None,
            "soft edges are no ink of their own"
        );
    }
}
