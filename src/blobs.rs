//! The ink of a picture as blobs: pixels that hang together, kept as their runs in each row of pixels. And the small picture
//! of a sign that is made of blobs, taken from the grey of the picture so that a soft edge stays soft.
//! Provenance: original code. Where paper ends and ink begins is chosen so that the two heaps of greys are as far apart as
//! they can be (known as the threshold of Otsu); blobs are found row by row with a
//! union of runs that touch: both are textbook ways. That only a blob's own pixels and their neighbours are taken into the
//! picture of a sign follows `cut` in `web/page/scan-letters.js` of this repository.

use crate::frame::{Frame, Lines, Span, beside, input, window};
use crate::ink::Picture;
use crate::net::{INPUT, SIDE};
use crate::paint::{Grid, Map};

/// Fewer pixels than this are dust.
const DUST: usize = 3;
/// Paper and ink have to be this many greys apart, or the picture shows nothing.
const APART: f64 = 40.0;

/// A row of pixels of a blob: `y`, and from `x0` to `x1`, both counted in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub y: u32,
    pub x0: u32,
    pub x1: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Blob {
    pub runs: Vec<Run>,
}

/// The blobs of one picture that can be letters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Blobs {
    pub list: Vec<Blob>,
    /// How many blobs are too large for a letter: lines of the drawing.
    pub large: usize,
    /// The grey of the paper and of the ink. On a dark sheet the paper is the darker one.
    pub paper: f64,
    pub ink: f64,
}

/// (the bound between the two heaps, the mean grey of each)
fn heaps(grey: &[u8]) -> Option<(u8, f64, f64)> {
    let mut counts = [0usize; 256];
    grey.iter().for_each(|g| counts[usize::from(*g)] += 1);
    let all: f64 = grey.len() as f64;
    let sum: f64 = counts
        .iter()
        .enumerate()
        .map(|(g, n)| g as f64 * *n as f64)
        .sum();
    let (mut best, mut at, mut below, mut low) = (0.0, 0u8, 0.0, 0.0);
    for g in 0..255u8 {
        below += counts[usize::from(g)] as f64;
        low += f64::from(g) * counts[usize::from(g)] as f64;
        if below == 0.0 || below == all {
            continue;
        }
        let apart = low / below - (sum - low) / (all - below);
        let worth = below * (all - below) * apart * apart;
        if worth > best {
            (best, at) = (worth, g);
        }
    }
    let dark: Vec<f64> = grey
        .iter()
        .filter(|g| **g <= at)
        .map(|g| f64::from(*g))
        .collect();
    let (n, s) = (dark.len() as f64, dark.iter().sum::<f64>());
    (n > 0.0 && n < all).then(|| (at, s / n, (sum - s) / (all - n)))
}

impl Blobs {
    /// `largest`: points of the page; a blob that is higher and wider is no letter.
    pub fn of(picture: &Picture, largest: f64) -> Self {
        let Some((bound, dark, light)) = heaps(&picture.grey) else {
            return Self::default();
        };
        if light - dark < APART {
            return Self::default();
        }
        // Ink is what there is less of.
        let darker = picture.grey.iter().filter(|g| **g <= bound).count();
        let on_dark = 2 * darker > picture.grey.len();
        let (paper, ink) = if on_dark {
            (dark, light)
        } else {
            (light, dark)
        };
        let is_ink = |g: u8| (g <= bound) != on_dark;
        let mut runs: Vec<Run> = Vec::new();
        let mut parents: Vec<u32> = Vec::new();
        let mut above = 0..0;
        for y in 0..picture.h {
            let row = &picture.grey[y * picture.w..(y + 1) * picture.w];
            let first = runs.len();
            let mut x = 0;
            while x < picture.w {
                if !is_ink(row[x]) {
                    x += 1;
                    continue;
                }
                let x0 = x;
                while x < picture.w && is_ink(row[x]) {
                    x += 1;
                }
                let run = Run {
                    y: y as u32,
                    x0: x0 as u32,
                    x1: x as u32 - 1,
                };
                let mut own = runs.len() as u32;
                parents.push(own);
                for i in above.clone() {
                    if runs[i].x0 <= run.x1 + 1 && run.x0 <= runs[i].x1 + 1 {
                        let other = root(&mut parents, i as u32);
                        let (low, high) = (own.min(other), own.max(other));
                        parents[high as usize] = low;
                        own = low;
                    }
                }
                let last = parents.len() - 1;
                parents[last] = own;
                runs.push(run);
            }
            above = first..runs.len();
        }
        let mut at = vec![u32::MAX; runs.len()];
        let mut list: Vec<Blob> = Vec::new();
        for (i, run) in runs.iter().enumerate() {
            let r = root(&mut parents, i as u32) as usize;
            if at[r] == u32::MAX {
                at[r] = list.len() as u32;
                list.push(Blob::default());
            }
            list[at[r] as usize].runs.push(*run);
        }
        let most = largest / picture.step();
        let all = list.len();
        list.retain(|b| {
            let [x0, y0, x1, y1] = b.sides();
            f64::from((x1 - x0).max(y1 - y0)) + 1.0 <= most
        });
        let large = all - list.len();
        list.retain(|b| {
            b.runs
                .iter()
                .map(|r| (r.x1 - r.x0 + 1) as usize)
                .sum::<usize>()
                >= DUST
        });
        Self {
            list,
            large,
            paper,
            ink,
        }
    }

    /// The box of a blob in a frame of the page.
    pub fn span(&self, picture: &Picture, blob: usize, frame: &Frame) -> Span {
        let Some(blob) = self.list.get(blob) else {
            return Span::NOTHING;
        };
        let mut all = Span::NOTHING;
        for r in &blob.runs {
            for (x, y) in [
                (f64::from(r.x0) - 0.5, -0.5),
                (f64::from(r.x0) - 0.5, 0.5),
                (f64::from(r.x1) + 0.5, -0.5),
                (f64::from(r.x1) + 0.5, 0.5),
            ] {
                all = all.with(frame.of(picture.at(x, f64::from(r.y) + y)), 0.0);
            }
        }
        all
    }

    /// What the readers get for a sign that is made of these blobs. None: it has no ink.
    pub fn seen(
        &self,
        picture: &Picture,
        blobs: &[usize],
        frame: &Frame,
        lines: &Lines,
    ) -> Option<[f32; INPUT]> {
        let own: Vec<&Blob> = blobs.iter().filter_map(|b| self.list.get(*b)).collect();
        let span = blobs
            .iter()
            .fold(Span::NOTHING, |a, b| a.and(&self.span(picture, *b, frame)));
        let sides = own.iter().map(|b| b.sides()).reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })?;
        // The blobs alone, with one pixel around them: 1 where a pixel is theirs or touches one of theirs.
        let [x0, y0] = [sides[0] as usize, sides[1] as usize];
        let (w, h) = (
            (sides[2] - sides[0]) as usize + 3,
            (sides[3] - sides[1]) as usize + 3,
        );
        let mut mine = vec![false; w * h];
        for r in own.iter().flat_map(|b| &b.runs) {
            for y in r.y as usize - y0..=r.y as usize - y0 + 2 {
                mine[y * w + r.x0 as usize - x0..=y * w + r.x1 as usize - x0 + 2].fill(true);
            }
        }
        let mut local = Grid::new(w, h);
        let depth = (self.paper - self.ink).abs().max(1.0);
        for (i, place) in local.v.iter_mut().enumerate() {
            let (x, y) = ((i % w + x0) as isize - 1, (i / w + y0) as isize - 1);
            let inside = x >= 0 && y >= 0 && (x as usize) < picture.w && (y as usize) < picture.h;
            if mine[i] && inside {
                let grey = f64::from(picture.grey[y as usize * picture.w + x as usize]);
                let dark = (self.paper - grey) * (self.paper - self.ink).signum();
                *place = (dark / depth).clamp(0.0, 1.0) as f32;
            }
        }
        // From the small picture back to the pixels: the frame, the page, the picture, and its corner.
        let to_frame = Map(picture.to_page)
            .then(&frame.map())
            .then(&window(&span, lines));
        let back = to_frame.back()?;
        let fine = (1.0 / to_frame.scale()).ceil().clamp(1.0, 4.0) as usize;
        let mut grid = Grid::new(SIDE, SIDE);
        for (i, place) in grid.v.iter_mut().enumerate() {
            let mut sum = 0.0;
            for k in 0..fine * fine {
                let (dx, dy) = (
                    ((k % fine) as f64 + 0.5) / fine as f64,
                    ((k / fine) as f64 + 0.5) / fine as f64,
                );
                let [px, py] = back.of([(i % SIDE) as f64 + dx, (i / SIDE) as f64 + dy]);
                sum += local.at(px - x0 as f64 + 1.5, py - y0 as f64 + 1.5);
            }
            *place = sum / (fine * fine) as f32;
        }
        Some(input(&grid, beside(&span, lines)))
    }
}

impl Blob {
    /// The first and the last pixel across and down: x0, y0, x1, y1.
    pub fn sides(&self) -> [u32; 4] {
        let none = [u32::MAX, u32::MAX, 0, 0];
        self.runs.iter().fold(none, |s, r| {
            [s[0].min(r.x0), s[1].min(r.y), s[2].max(r.x1), s[3].max(r.y)]
        })
    }
}

fn root(parents: &mut [u32], mut i: u32) -> u32 {
    while parents[i as usize] != i {
        parents[i as usize] = parents[parents[i as usize] as usize];
        i = parents[i as usize];
    }
    i
}
