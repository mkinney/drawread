//! What one sign is, by two witnesses: the network and the kept examples. Sure is a sign only when the network is sure of
//! it, the examples name it too, and it is not far from all of them. If not, the best candidates are handed on.
//! Provenance: original code. The rule is that of issue #301: two witnesses that agree are sure, two that differ are a mark.

use crate::form::ring;
use crate::kept::{Kept, Measure};
use crate::net::{INPUT, NONE, Net, SIDE};
use crate::signs::twins;

/// The network is sure of a sign and its twins together from this share on.
pub const SURE: f32 = 0.98;
/// From this share on, "no sign" is taken as said.
const NO_SIGN: f32 = 0.9;
/// The examples agree when the sign of the network is at most this much farther than their nearest sign.
const AGREE: f32 = 1.3;
/// Places of the picture: farther than this from every example of its sign, the shape is not known.
const FAR: f32 = 4.5;
/// Among twins the network has chosen when its sign has this part of their share.
const CHOSEN: f32 = 0.85;
/// A candidate is handed on from this share on.
const WORTH: f32 = 0.02;

/// Ink is slim when it is spread less than this part across of what it is spread along.
const SLIM: f32 = 0.15;

/// Which witnesses are asked: both, or one alone for the trial that chose the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "inside"), allow(dead_code))]
pub enum Way {
    Both,
    Net,
    Map,
    Zones,
}

/// One sign as it was read.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub letter: char,
    /// What else it can be, the likeliest first.
    pub alts: Vec<char>,
    /// Nothing else fits as well, and the witnesses agree.
    pub sure: bool,
    /// The witnesses could not choose between the sign and its twins (0 and O, 1 and I): the row has to.
    pub open: bool,
    /// A bar or a ring: ink that a drawing has also where nothing is written.
    pub bare: bool,
    /// The network says with a large share that this is no sign.
    pub nothing: bool,
}

impl Sign {
    /// The row has chosen this one among the twins; what the sign was is a candidate.
    pub fn take(&mut self, letter: char) {
        if letter != self.letter {
            self.alts.retain(|c| *c != letter);
            self.alts.insert(0, self.letter);
            self.letter = letter;
        }
        self.open = false;
    }
}

pub struct Judge {
    pub net: Net,
    pub kept: Kept,
    pub way: Way,
}

/// How the ink of a picture is spread: (along the way in which it reaches farthest, across that way). None: no ink.
fn spread(picture: &[f32]) -> Option<(f32, f32)> {
    let all: f32 = picture.iter().sum();
    if all <= 0.0 {
        return None;
    }
    let at = |i: usize| ((i % SIDE) as f32, (i / SIDE) as f32);
    let (mx, my) = picture.iter().enumerate().fold((0.0, 0.0), |m, (i, v)| {
        (m.0 + at(i).0 * v / all, m.1 + at(i).1 * v / all)
    });
    let part = |f: &dyn Fn(f32, f32) -> f32| {
        picture
            .iter()
            .enumerate()
            .map(|(i, v)| f(at(i).0 - mx, at(i).1 - my) * v / all)
            .sum::<f32>()
    };
    let (xx, yy, xy) = (
        part(&|x, _| x * x),
        part(&|_, y| y * y),
        part(&|x, y| x * y),
    );
    let root = ((xx - yy) * (xx - yy) / 4.0 + xy * xy).sqrt();
    Some(((xx + yy) / 2.0 + root, ((xx + yy) / 2.0 - root).max(0.0)))
}

/// A straight bar, by how its ink is spread: narrow one way, long the other.
fn bar(picture: &[f32]) -> bool {
    spread(picture).is_some_and(|(long, narrow)| narrow.sqrt() < 1.2 && narrow < 0.04 * long)
}

/// Ink that reaches much farther one way than the other: a bar, the head of an arrow, a stroke with a hook. No digit
/// and no capital but I is so slim.
pub fn slim(input: &[f32; INPUT]) -> bool {
    spread(&input[..SIDE * SIDE]).is_some_and(|(long, narrow)| narrow < SLIM * long)
}

impl Judge {
    fn by_examples(&self, input: &[f32; INPUT], measure: Measure) -> Sign {
        let near = self.kept.nearest(input, measure);
        let Some((letter, least)) = near.first().copied() else {
            return Sign {
                letter: NONE,
                alts: Vec::new(),
                sure: false,
                open: false,
                bare: false,
                nothing: false,
            };
        };
        let others = || {
            near.iter()
                .skip(1)
                .filter(|(c, _)| !twins(letter).any(|t| t == *c))
        };
        let next = others().next().map_or(f32::MAX, |(_, d)| *d);
        let alts = near
            .iter()
            .skip(1)
            .take(3)
            .map(|(c, _)| *c)
            .filter(|c| *c != NONE)
            .collect();
        let sure = letter != NONE && least < FAR / 2.0 && next > 1.5 * least + 0.5;
        Sign {
            letter,
            alts,
            sure,
            open: twins(letter).next().is_some(),
            bare: false,
            nothing: letter == NONE && sure,
        }
    }

    pub fn sign(&self, input: &[f32; INPUT]) -> Sign {
        let mut sign = match self.way {
            Way::Map => self.by_examples(input, Measure::Map),
            Way::Zones => self.by_examples(input, Measure::Zones),
            Way::Net | Way::Both => self.by_both(input),
        };
        let wide_as_high = input[SIDE * SIDE + 1] >= 0.9 * input[SIDE * SIDE];
        sign.bare = match sign.letter {
            '0' | 'O' | 'o' | '°' => wide_as_high,
            'I' | 'l' | '1' | '-' | '_' | '/' | '\'' | '.' | ',' => {
                bar(&input[..SIDE * SIDE]) || sign.letter == '.'
            }
            _ => false,
        };
        sign
    }

    /// What a shape says by itself, for the limits of a size. A ring as wide as high is a degree sign and no zero.
    pub fn says(&self, input: &[f32; INPUT]) -> char {
        let sign = self.sign(input);
        match sign.bare && ring(sign.letter) {
            true => NONE,
            false => sign.letter,
        }
    }

    fn by_both(&self, input: &[f32; INPUT]) -> Sign {
        let likely = self.net.likely(input);
        let signs = &self.net.signs;
        let share_of = |c: char| {
            signs
                .iter()
                .position(|s| *s == c)
                .map_or(0.0, |i| likely[i])
        };
        let mut order: Vec<usize> = (0..likely.len()).collect();
        order.sort_by(|a, b| likely[*b].total_cmp(&likely[*a]));
        let letter = signs[order[0]];
        let own = likely[order[0]];
        let share = own + twins(letter).map(share_of).sum::<f32>();
        let mut alts: Vec<char> = order[1..]
            .iter()
            .take(4)
            .filter(|i| likely[**i] >= WORTH)
            .map(|i| signs[*i])
            .collect();
        let mut sure = share >= SURE && letter != NONE;
        if self.way == Way::Both && letter != NONE {
            let near = self.kept.nearest(input, Measure::Map);
            let group = |c: char| c == letter || twins(letter).any(|t| t == c);
            let own_far = near
                .iter()
                .find(|(c, _)| group(*c))
                .map_or(f32::MAX, |(_, d)| *d);
            let least = near.first().map_or(f32::MAX, |(_, d)| *d);
            let agree = own_far <= FAR && own_far <= AGREE * least + 0.3;
            if let Some((c, _)) = near
                .first()
                .filter(|(c, _)| !group(*c) && *c != NONE && !alts.contains(c))
            {
                alts.push(*c);
            }
            sure &= agree;
        }
        alts.retain(|c| *c != NONE && *c != letter);
        let open = twins(letter).next().is_some() && own < CHOSEN * share;
        Sign {
            letter,
            alts,
            sure,
            open,
            bare: false,
            nothing: letter == NONE && own >= NO_SIGN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(ink: impl Fn(usize, usize) -> bool) -> Vec<f32> {
        (0..SIDE * SIDE)
            .map(|i| f32::from(ink(i % SIDE, i / SIDE)))
            .collect()
    }

    #[test]
    fn a_bar_is_bare_whichever_way_it_lies() {
        assert!(bar(&picture(|x, y| x == 12 && (2..22).contains(&y))));
        assert!(bar(&picture(
            |x, y| (11..=13).contains(&x) && (2..22).contains(&y)
        )));
        assert!(bar(&picture(|x, y| x == y && (3..21).contains(&x))));
        // a 1 with its flag, an L, a ring and an empty picture are not
        assert!(!bar(&picture(
            |x, y| (x == 14 && (2..22).contains(&y)) || (x + y == 16 && (8..14).contains(&x))
        )));
        assert!(!bar(&picture(
            |x, y| (x == 6 && (2..22).contains(&y)) || (y == 21 && (6..18).contains(&x))
        )));
        assert!(!bar(&picture(|x, y| (x as i32 - 12).pow(2)
            + (y as i32 - 12).pow(2)
            == 64)));
        assert!(!bar(&picture(|_, _| false)));
    }
}
