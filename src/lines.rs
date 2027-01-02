//! Long straight lines of the drawing in a picture, taken out before anything is read: a number that hangs together with its
//! dimension line, a word that touches the frame of its field. Ink that runs on straight for longer than a sign can is a line.
//! Provenance: original code. How long the ink runs through each pixel is counted along the pixel lines of each direction,
//! forward and back (run lengths, a textbook way); one pixel of play to each side, because a thin line of a scan is ragged.

/// Ink of a blob that is too long for a sign.
pub const INK: u8 = 1;
/// Taken out with a line that runs more across the picture than down it.
pub const ACROSS: u8 = 2;
/// Taken out with a line that runs more down than across.
pub const DOWN: u8 = 4;
/// Put back: it belongs to a sign that the line crossed.
pub const BACK: u8 = 8;
pub const TAKEN: u8 = ACROSS | DOWN;
/// Ink is here, or one pixel above or below: the play for lines that run across. And the same for lines that run down.
const NEAR_ACROSS: u8 = 16;
const NEAR_DOWN: u8 = 32;

/// So many steps are spent on one picture; with more ink, fewer directions are tried and only thicker lines are found.
const MOST_WORK: usize = 400_000_000;
/// A pixel line may leave the middle of a line of ink by this much over the length that makes a line.
const PLAY: f64 = 0.8;

/// One byte for each pixel of a picture: what was found out about its ink.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plane {
    pub w: usize,
    pub h: usize,
    pub v: Vec<u8>,
}

impl Plane {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            v: vec![0; w * h],
        }
    }

    fn at(&self, x: isize, y: isize) -> u8 {
        let inside = x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h;
        if inside {
            self.v[y as usize * self.w + x as usize]
        } else {
            0
        }
    }

    /// Ink that no line took.
    pub fn stayed(&self, x: isize, y: isize) -> bool {
        let v = self.at(x, y);
        v & INK != 0 && v & TAKEN == 0
    }

    /// Ink that is there for the readers: no line took it, or it was put back.
    pub fn is_ink(&self, i: usize) -> bool {
        let v = self.v[i];
        v & INK != 0 && (v & TAKEN == 0 || v & BACK != 0)
    }

    /// Ink of something too long for a sign, whether a line took it or not.
    pub fn was_ink(&self, x: isize, y: isize) -> bool {
        self.at(x, y) & INK != 0
    }

    /// Taken out with a line, put back or not.
    pub fn taken(&self, x: isize, y: isize) -> bool {
        self.at(x, y) & TAKEN != 0
    }

    /// Taken out and not put back.
    pub fn gone(&self, x: isize, y: isize) -> bool {
        let v = self.at(x, y);
        v & TAKEN != 0 && v & BACK == 0
    }
}

/// The same list in the order of its first number: each pixel behind all that lie before it on its line.
fn in_order(list: Vec<[u32; 2]>, size: usize) -> Vec<[u32; 2]> {
    let mut starts = vec![0_usize; size + 1];
    for p in &list {
        starts[p[0] as usize + 1] += 1;
    }
    for i in 0..size {
        starts[i + 1] += starts[i];
    }
    let mut out = vec![[0_u32; 2]; list.len()];
    for p in list {
        let at = &mut starts[p[0] as usize];
        out[*at] = p;
        *at += 1;
    }
    out
}

struct Way {
    across: bool,
    slope: f64,
}

/// The run of ink through each pixel of `list` along the pixel lines of one direction; where it is long, the ink is marked.
/// `list`: the place along the direction first, then the place beside it.
fn sweep(plane: &mut Plane, list: &[[u32; 2]], way: &Way, long: u16, runs: &mut [u16]) {
    let (major, minor, w) = match way.across {
        true => (plane.w, plane.h, plane.w),
        false => (plane.h, plane.w, plane.w),
    };
    let off: Vec<i32> = (0..=major)
        .map(|a| (way.slope * a as f64).round() as i32)
        .collect();
    let across = way.across;
    let at = |a: usize, b: usize| if across { b * w + a } else { a * w + b };
    let (near, flag) = match across {
        true => (NEAR_ACROSS, ACROSS),
        false => (NEAR_DOWN, DOWN),
    };
    let beside = |b: usize, step: i32| {
        let b = b as i64 + i64::from(step);
        (b >= 0 && (b as usize) < minor).then_some(b as usize)
    };
    let along = (usize::from(long) / 8).max(3) as i64;
    for [a, b] in list {
        let (a, b) = (*a as usize, *b as usize);
        let mut run = 1_u16;
        if a > 0
            && let Some(before) = beside(b, off[a - 1] - off[a])
        {
            let p = at(a - 1, before);
            if plane.v[p] & near != 0 {
                run = runs[p].saturating_add(1);
            }
        }
        runs[at(a, b)] = run;
    }
    for [a, b] in list.iter().rev() {
        let (a, b) = (*a as usize, *b as usize);
        let i = at(a, b);
        if a + 1 < major
            && let Some(behind) = beside(b, off[a + 1] - off[a])
        {
            let s = at(a + 1, behind);
            if plane.v[s] & near != 0 {
                runs[i] = runs[s];
            }
        }
        if runs[i] < long || plane.v[i] & INK == 0 {
            continue;
        }
        // The play lets a run pass through ink that only stands at the line: a stroke of a sign. The ink of the line
        // itself goes on along the pixel line, a little farther on or back.
        let goes_on = |steps: i64| {
            let to = a as i64 + steps;
            if to < 0 || to as usize >= major {
                return false;
            }
            let on = beside(b, off[to as usize] - off[a]);
            on.is_some_and(|b| plane.v[at(to as usize, b)] & INK != 0)
        };
        if [along, -along, 2 * along, -2 * along]
            .into_iter()
            .any(goes_on)
        {
            plane.v[i] |= flag;
        }
    }
}

/// Marks the ink of long straight lines. `pixels`: the ink that is looked at, as x and y. `long`: pixels; ink that runs on
/// straight for at least so long is a line. False: there is nothing to look at.
pub fn take_out(plane: &mut Plane, pixels: &[[u32; 2]], long: usize) -> bool {
    if pixels.is_empty() || long < 2 {
        return false;
    }
    let (w, h) = (plane.w, plane.h);
    let (mut across, mut down) = (Vec::new(), Vec::new());
    for [x, y] in pixels {
        let (x, y) = (*x as usize, *y as usize);
        plane.v[y * w + x] |= INK;
        for yy in y.saturating_sub(1)..(y + 2).min(h) {
            let place = &mut plane.v[yy * w + x];
            if *place & NEAR_ACROSS == 0 {
                *place |= NEAR_ACROSS;
                across.push([x as u32, yy as u32]);
            }
        }
        for xx in x.saturating_sub(1)..(x + 2).min(w) {
            let place = &mut plane.v[y * w + xx];
            if *place & NEAR_DOWN == 0 {
                *place |= NEAR_DOWN;
                down.push([y as u32, xx as u32]);
            }
        }
    }
    let (across, down) = (in_order(across, w), in_order(down, h));
    // So many directions in each quarter that a line of three pixels (one of ink and the play) holds a pixel line.
    let apart = 2.0 * (PLAY / long as f64).atan();
    let wanted = (std::f64::consts::FRAC_PI_2 / apart).ceil() as usize;
    let can = MOST_WORK / (2 * (across.len() + down.len()).max(1));
    let count = wanted.min(can).max(2);
    let mut runs = vec![0_u16; w * h];
    let long = long.min(usize::from(u16::MAX)) as u16;
    for k in 0..count {
        let angle = (k as f64 + 0.5) / count as f64 - 0.5;
        let slope = (angle * std::f64::consts::FRAC_PI_2).tan();
        let mut way = Way {
            across: true,
            slope,
        };
        sweep(plane, &across, &way, long, &mut runs);
        way.across = false;
        sweep(plane, &down, &way, long, &mut runs);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(w: usize, h: usize, ink: impl Fn(usize, usize) -> bool) -> (Plane, Vec<[u32; 2]>) {
        let pixels = (0..w * h)
            .filter(|i| ink(i % w, i / w))
            .map(|i| [(i % w) as u32, (i / w) as u32])
            .collect();
        (Plane::new(w, h), pixels)
    }

    #[test]
    fn a_long_line_is_taken_and_a_short_stroke_on_it_stays() {
        // a level line of two pixels, and the stem of a letter that stands on it
        let ink = |x: usize, y: usize| {
            ((10..190).contains(&x) && (50..52).contains(&y))
                || ((100..103).contains(&x) && (30..50).contains(&y))
        };
        let (mut plane, pixels) = drawn(200, 80, ink);
        assert!(take_out(&mut plane, &pixels, 60));
        assert!(plane.gone(20, 50) && plane.gone(180, 51) && plane.gone(101, 51));
        assert!(plane.stayed(101, 35) && plane.stayed(101, 45));
        assert!(!plane.stayed(101, 51) && !plane.gone(5, 50));
    }

    #[test]
    fn a_line_aslant_and_ragged_is_taken_too() {
        // one pixel wide, eleven degrees, each fifth pixel one off its place
        let ink = |x: usize, y: usize| {
            let on = 20.0 + 0.2 * x as f64;
            (10..190).contains(&x) && y == (on.round() as usize) + usize::from(x.is_multiple_of(5))
        };
        let (mut plane, pixels) = drawn(200, 80, ink);
        take_out(&mut plane, &pixels, 60);
        let gone = pixels
            .iter()
            .filter(|p| plane.gone(p[0] as isize, p[1] as isize))
            .count();
        assert!(
            gone * 100 >= pixels.len() * 85,
            "{gone} of {}",
            pixels.len()
        );
    }

    #[test]
    fn letters_alone_lose_nothing() {
        // an E of 30 pixels and a ring of radius 14
        let ink = |x: usize, y: usize| {
            let e = (40..44).contains(&x) && (20..50).contains(&y)
                || (40..60).contains(&x) && [20, 21, 34, 35, 48, 49].contains(&y);
            let far = ((x as f64 - 100.0).powi(2) + (y as f64 - 35.0).powi(2)).sqrt();
            e || (13.0..15.5).contains(&far)
        };
        let (mut plane, pixels) = drawn(160, 70, ink);
        take_out(&mut plane, &pixels, 60);
        assert!(
            pixels
                .iter()
                .all(|p| plane.stayed(p[0] as isize, p[1] as isize))
        );
    }
}
