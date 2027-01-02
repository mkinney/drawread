//! Two signs that hang together and read as one: `2.` as a 2, `IN` as an N. The shape is that of the one sign, but it is wider than
//! the same sign elsewhere on the page. One hand and one typeface write a letter equally wide, in heights of its capital.
//! And one number that was read as two texts: `3` and `4` for 34. Provenance: original code.

use crate::doubt::Doubt;
use crate::read::Found;
use std::collections::BTreeMap;

/// A sign is too wide from this many times the usual width on.
const WIDER: f64 = 1.25;
/// So often a sign has to stand on the page, before its usual width is known.
const OFTEN: usize = 3;
/// Two texts are in one line when they share this part of a capital across it; less than the second number lies between
/// two digits of one number.
const SHARED: f64 = 0.5;
const APART: f64 = 0.62;
/// And less than this, where a point stands at one of the two ends: some fonts give it the room of a digit.
const AT_POINT: f64 = 0.8;

/// Marks each text with a sign that is wider than its like. `Found::wide` has the widths.
pub fn joined(texts: &mut [Found]) {
    let mut all: BTreeMap<char, Vec<f64>> = BTreeMap::new();
    for (letter, wide) in texts.iter().flat_map(|t| &t.wide) {
        all.entry(*letter).or_default().push(*wide);
    }
    let usual: BTreeMap<char, f64> = all
        .into_iter()
        .filter(|(_, some)| some.len() >= OFTEN)
        .map(|(letter, mut some)| {
            some.sort_by(f64::total_cmp);
            (letter, some[(some.len() - 1) / 2])
        })
        .collect();
    let too_wide =
        |(letter, wide): &(char, f64)| usual.get(letter).is_some_and(|u| *wide > WIDER * u);
    for text in texts.iter_mut().filter(|t| !t.named) {
        if text.wide.iter().any(too_wide) {
            text.claim.doubt(Doubt::Joined);
        }
    }
}

/// Two texts of one line, with a digit at the ends that face each other, or a digit and its point at one of them, and
/// less room between them than between two words: one number can have come apart. `caps`: how high a capital of each text is.
/// `by_rule`: points count, as in `gap.rs`; the old way knows digits alone.
pub fn cut(texts: &mut [Found], caps: &[f64], by_rule: bool) {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let point = |c: char| by_rule && ".,".contains(c);
    let letters = |i: usize| texts[i].claim.value().letters.as_str();
    let mut both: Vec<usize> = Vec::new();
    // Along the row, and across it from head to foot.
    let sides = |t: &Found| {
        let a = t.claim.value().area;
        match t.turned.abs() < 45.0 {
            true => ([a.left, a.right], [a.top, a.bottom]),
            false => ([-a.bottom, -a.top], [a.left, a.right]),
        }
    };
    let read: Vec<usize> = (0..texts.len().min(caps.len()))
        .filter(|i| !texts[*i].named && caps[*i] > 0.0)
        .collect();
    let ends: Vec<usize> = read
        .iter()
        .copied()
        .filter(|i| digit(letters(*i).trim_end_matches(point).chars().last()))
        .collect();
    let mut begins: Vec<usize> = read
        .into_iter()
        .filter(|i| digit(letters(*i).trim_start_matches(point).chars().next()))
        .collect();
    // In the order in which they begin, so that only those near the end of a text are looked at.
    let head = |i: usize| sides(&texts[i]).0[0];
    begins.sort_by(|a, b| head(*a).total_cmp(&head(*b)));
    for a in &ends {
        let end = sides(&texts[*a]).0[1];
        let from = begins.partition_point(|b| head(*b) < end - SHARED * caps[*a]);
        let near = begins[from..].iter();
        let near = near.take_while(|b| head(**b) < end + AT_POINT * caps[*a]);
        for b in near.filter(|b| *b != a) {
            if (texts[*a].turned - texts[*b].turned).abs() > 10.0 {
                continue;
            }
            let ((along, across), (next, beside)) = (sides(&texts[*a]), sides(&texts[*b]));
            let cap = caps[*a].min(caps[*b]);
            let shared = across[1].min(beside[1]) - across[0].max(beside[0]);
            let room = next[0] - along[1];
            let pointed = [letters(*a).ends_with(point), letters(*b).starts_with(point)];
            // `1.` and `.5` are no number.
            let apart = match pointed {
                [false, false] => APART,
                [true, true] => continue,
                _ => AT_POINT,
            };
            if shared > SHARED * cap && (-SHARED * cap..apart * cap).contains(&room) {
                both.extend([*a, *b]);
            }
        }
    }
    both.sort_unstable();
    both.dedup();
    for i in both {
        texts[i].claim.doubt(Doubt::Beside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seam::{Area, Claim, Written};

    fn found(letters: &str, wide: &[f64]) -> Found {
        Found {
            claim: Claim::only(Written {
                letters: letters.to_string(),
                area: Area::of([0.0, 0.0, 1.0, 1.0]),
                alts: Vec::new(),
            }),
            turned: 0.0,
            named: false,
            unread: Vec::new(),
            wide: letters.chars().zip(wide.iter().copied()).collect(),
            row: None,
            pieces: Vec::new(),
            limit: None,
            aslant: false,
            agree: false,
        }
    }

    #[test]
    fn a_number_that_came_apart_is_marked() {
        let at = |letters: &str, sides: [f64; 4]| {
            let mut one = found(letters, &[]);
            one.claim = Claim::only(Written {
                letters: letters.to_string(),
                area: Area::of(sides),
                alts: Vec::new(),
            });
            one
        };
        let mut texts = vec![
            at("4", [16.0, 10.0, 22.0, 20.0]),
            at("3", [10.0, 10.0, 15.5, 20.0]),
            at("8", [40.0, 10.0, 46.0, 20.0]),
            at("7", [10.0, 21.0, 16.0, 31.0]),
            at("THRU", [47.0, 10.0, 80.0, 20.0]),
        ];
        cut(&mut texts, &[10.0; 5], true);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [1, 1, 0, 0, 0]);
        let mut texts = vec![
            at("1.", [10.0, 10.0, 15.0, 20.0]),
            at("6", [22.0, 10.0, 28.0, 20.0]),
            at(".5", [35.0, 10.0, 41.0, 20.0]),
            at("2.", [60.0, 10.0, 66.0, 20.0]),
            at("3", [75.0, 10.0, 81.0, 20.0]),
        ];
        cut(&mut texts, &[10.0; 5], true);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [1, 1, 1, 0, 0], "a point has the room of a digit");
    }

    #[test]
    fn a_sign_that_is_wider_than_its_like_can_be_two() {
        let mut texts = vec![
            found("2125", &[0.84, 0.3, 0.64, 0.62]),
            found("22", &[0.63, 0.65]),
            found("7", &[0.9]),
        ];
        joined(&mut texts);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [1, 0, 0], "a 7 that stands alone has no like");
    }
}
