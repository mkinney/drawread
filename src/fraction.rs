//! Is a fraction one of an inch rule? `3/8` and `1 7/16` are: the number below is 2, 4, 8, 16, 32 or 64, the one above is odd and
//! smaller. `1/18` is none: then a sign was probably read wrong, or it is a special one. What was read stays as it is. It gets a mark,
//! and beside it what one look-alike makes of it when that is a usual one. Threads, scales, dates and names are left alone.
//! Provenance: original code. The fractions are those of the drills in src/tables/drills.tsv, which names its public chart.

use crate::door::Text;
use crate::doubt::Doubt;
use crate::net::NONE;
use crate::seam::Alt;
use crate::usual::{LONGEST, alike};
use crate::words::{Repair, repaired};

/// Digits that are taken for each other, besides the look-alikes of `usual.rs`: tests/answers and tests/pairs.rs have cases of them.
const PAIRS: [(char, &str); 4] = [('8', "3609"), ('6', "59"), ('1', "7"), ('9', "3")];

/// In a text with one of these words a fraction is a scale, a date, the number of a sheet or a wire, or the name of a view.
const NONE_HERE: [&str; 13] = [
    "SCALE", "DATE", "SHEET", "SHT", "PAGE", "ZONE", "REV", "AWG", "HZ", "SECTION", "DETAIL",
    "VIEW", "CLASS",
];

/// How the two numbers of a fraction with a level bar stand, in heights of a digit: the room between them, and how far their
/// middles are apart. One is at most so many times as high as the other.
const ROOM: f64 = 0.9;
const MIDDLE: f64 = 0.3;
const HIGHER: f64 = 1.3;

fn is_usual(above: &str, below: &str) -> bool {
    let above = above.parse::<u32>().unwrap_or(0);
    matches!(below, "2" | "4" | "8" | "16" | "32" | "64")
        && above % 2 == 1
        && below.parse::<u32>().is_ok_and(|b| above < b)
}

/// What else this sign of a fraction can be: a digit.
fn digits_like(c: char) -> impl Iterator<Item = char> {
    let there = PAIRS.iter().filter(move |p| p.0 == c);
    let back = PAIRS.iter().filter(move |p| p.1.contains(c)).map(|p| p.0);
    let both = back.chain(there.flat_map(|p| p.1.chars()));
    both.chain(alike(c).filter(char::is_ascii_digit))
}

/// A digit, or a letter that can be one.
fn digit_like(c: char) -> bool {
    c.is_ascii_digit()
        || c != NONE && alike(c).any(|d| d.is_ascii_digit()) && c.is_ascii_alphabetic()
}

/// Two numbers as they stand in a text: where each begins, and its signs.
struct Pair<'a> {
    above: (usize, &'a [char]),
    below: (usize, &'a [char]),
}

impl Pair<'_> {
    fn is_usual(&self) -> bool {
        let of = |signs: &[char]| signs.iter().collect::<String>();
        is_usual(&of(self.above.1), &of(self.below.1))
    }

    fn only_digits(&self) -> bool {
        let mut all = self.above.1.iter().chain(self.below.1);
        all.all(char::is_ascii_digit)
    }

    /// Each sign that makes a usual fraction of it when it is taken for a look-alike.
    fn repairs(&self, alts: &[Alt]) -> Vec<Repair> {
        let mut out = Vec::new();
        for (is_above, (from, signs)) in [(true, self.above), (false, self.below)] {
            for (i, sign) in signs.iter().enumerate() {
                let at = from + i;
                let own = alts.iter().filter(|a| a.at == at).map(|a| a.letter);
                for other in own.chain(digits_like(*sign)) {
                    let mut new = signs.to_vec();
                    new[i] = other;
                    let pair = match is_above {
                        true => Pair {
                            above: (from, &new),
                            ..*self
                        },
                        false => Pair {
                            below: (from, &new),
                            ..*self
                        },
                    };
                    if pair.is_usual() && !out.contains(&(at, other)) {
                        out.push((at, other));
                    }
                }
            }
        }
        out
    }
}

/// The numbers on both sides of the bar at `bar`. None: no fraction stands there.
fn pair(signs: &[char], bar: usize, with_letters: bool) -> Option<Pair<'_>> {
    let part = |c: &char| c.is_ascii_digit() || with_letters && digit_like(*c);
    let from = bar - signs[..bar].iter().rev().take_while(|c| part(c)).count();
    let to = bar + 1 + signs[bar + 1..].iter().take_while(|c| part(c)).count();
    let (above, below) = (&signs[from..bar], &signs[bar + 1..to]);
    let at = |i: Option<usize>| i.and_then(|i| signs.get(i)).copied();
    let (before, behind) = (at(from.checked_sub(1)), at(Some(to)));
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let code = |n: &[char]| n.len() > 1 && n[0] == '0';
    if !(1..=3).contains(&above.len())
        || !(1..=2).contains(&below.len())
        || code(above)
        || code(below)
        || below == ['1']
    {
        return None;
    }
    let free = match before {
        None => true,
        Some('Ø') => true,
        // `R1/4` and `2X1/4`, and not `OR1/4`.
        Some('R' | 'X' | 'x') => !at(from.checked_sub(2)).is_some_and(char::is_alphabetic),
        // `1-1/2`, and not `A-1/2`.
        Some('-' | '–') => {
            at(from.checked_sub(2)).is_none_or(|c| c.is_ascii_digit() || c.is_whitespace())
        }
        Some(c) => !c.is_alphanumeric() && !"./,_".contains(c) && c != NONE,
    };
    // `G1/8` is a thread, and `B1/2` a name: the letter of a digit stands alone, or behind a digit, or it is a bar.
    let named = above.len() > 1 && above[0].is_alphabetic() && !"Il".contains(above[0]);
    let ends = match behind {
        Some('.' | ',') => !digit(at(Some(to + 1))),
        Some(c) => c != '/' && c != NONE && !(with_letters && c.is_alphanumeric()),
        None => true,
    };
    let whole = Pair {
        above: (from, above),
        below: (bar + 1, below),
    };
    (free && ends && !named && !is_thread(signs, to)).then_some(whole)
}

/// `1/4-20`, `3/8 - 16`: a number behind a dash, which is not the whole number of the next fraction (`1/2-3/4`, `1/4-1 1/2`).
fn is_thread(signs: &[char], to: usize) -> bool {
    let rest: String = signs[to..].iter().collect();
    let Some(rest) = rest.trim_start().strip_prefix(['-', '–']) else {
        return false;
    };
    let rest = rest
        .trim_start()
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ');
    let begins = signs[to..]
        .iter()
        .find(|c| !c.is_whitespace() && !"-–".contains(**c));
    begins.is_some_and(char::is_ascii_digit) && !rest.starts_with('/')
}

/// None: no fraction stands in the text, or each one is usual. Else what the text says when one sign of each unusual one is a
/// look-alike and it is usual then: nothing, one or several.
///
/// ```
/// assert_eq!(drawread::odd_fraction("1 7/16 DRILL"), None);
/// assert_eq!(drawread::odd_fraction("1/18"), Some(vec!["1/16".to_string()]));
/// assert_eq!(drawread::odd_fraction("2/3"), Some(vec![]));
/// assert_eq!(drawread::odd_fraction("SCALE 1/3"), None);
/// ```
pub fn odd_fraction(text: &str) -> Option<Vec<String>> {
    or_fraction(text, &[])
}

/// The same, where the reader has other candidates for single signs.
pub fn or_fraction(text: &str, alts: &[Alt]) -> Option<Vec<String>> {
    if !text.contains('/') {
        return None;
    }
    let mut words = text.split(|c: char| !c.is_ascii_alphabetic());
    if words.any(|w| NONE_HERE.contains(&w.to_ascii_uppercase().as_str())) {
        return None;
    }
    let signs: Vec<char> = text.chars().collect();
    let mut faults = Vec::new();
    for bar in (0..signs.len()).filter(|i| signs[*i] == '/') {
        // With its letters it is a fraction only when one look-alike makes a usual one of it: `3/B`, and not `A/F`.
        let lettered = pair(&signs, bar, true).filter(|p| !p.only_digits());
        let repairs = lettered.map(|p| p.repairs(alts)).filter(|r| !r.is_empty());
        if let Some(repairs) = repairs {
            faults.push(repairs);
        } else if let Some(pair) = pair(&signs, bar, false).filter(|p| !p.is_usual()) {
            faults.push(pair.repairs(alts));
        }
    }
    if faults.is_empty() {
        return None;
    }
    // A proposal with a fault left in it says nothing.
    let whole = signs.len() <= LONGEST && faults.iter().all(|f| !f.is_empty());
    Some(if whole {
        repaired(&signs, &faults)
    } else {
        Vec::new()
    })
}

/// A number alone, and its box seen along its row: how far along and how far down it begins and ends.
struct Number {
    text: usize,
    turned: f64,
    along: [f64; 2],
    down: [f64; 2],
}

impl Number {
    /// The bar of a fraction is ink that nobody read, so its two numbers have the doubt `Beside`. Level and upright texts only.
    fn of(at: usize, text: &Text) -> Option<Self> {
        let digits = text.letters.chars().all(|c| c.is_ascii_digit());
        if text.named
            || !digits
            || !(1..=3).contains(&text.letters.len())
            || !text.doubts.contains(&Doubt::Beside)
        {
            return None;
        }
        let area = text.area;
        let (across, high) = ([area.left, area.right], [area.top, area.bottom]);
        let back = |s: [f64; 2]| [-s[1], -s[0]];
        let turned = text.angle.rem_euclid(360.0).round() % 360.0;
        let (along, down) = match turned as u32 {
            0 => (across, high),
            90 => (back(high), across),
            180 => (back(across), back(high)),
            270 => (high, back(across)),
            _ => return None,
        };
        Some(Self {
            text: at,
            turned,
            along,
            down,
        })
    }

    fn high(&self) -> f64 {
        self.down[1] - self.down[0]
    }

    /// The other number stands right below this one, with room for a bar.
    fn is_above(&self, other: &Self) -> bool {
        let (a, b) = (self.high(), other.high());
        let high = a.max(b);
        let middle = |n: &Self| (n.along[0] + n.along[1]) / 2.0;
        let room = other.down[0] - self.down[1];
        self.turned == other.turned
            && high <= HIGHER * a.min(b)
            && room > 0.0
            && room <= ROOM * high
            && (middle(self) - middle(other)).abs() <= MIDDLE * high
    }
}

/// The same for a fraction with a level bar, whose two numbers come out as texts of their own: each gets the mark, and what one
/// look-alike in it makes of it. Both had a mark before.
pub fn level(texts: &mut [Text]) {
    let numbers: Vec<Number> = texts
        .iter()
        .enumerate()
        .filter_map(|(i, t)| Number::of(i, t))
        .collect();
    for above in &numbers {
        let mut belows = numbers.iter().filter(|b| above.is_above(b));
        let (Some(below), None) = (belows.next(), belows.next()) else {
            continue;
        };
        let of = |n: &Number| texts[n.text].letters.chars().collect::<Vec<char>>();
        let (up, low) = (of(above), of(below));
        let pair = Pair {
            above: (0, &up),
            below: (up.len(), &low),
        };
        if pair.is_usual() || low == ['1'] {
            continue;
        }
        let repairs = pair.repairs(&[]);
        for (number, signs, from) in [(above, &up, 0), (below, &low, up.len())] {
            let own = repairs
                .iter()
                .filter(|(at, _)| (from..from + signs.len()).contains(at));
            let own: Vec<Repair> = own.map(|(at, c)| (at - from, *c)).collect();
            let text = &mut texts[number.text];
            if !text.doubts.contains(&Doubt::Fraction) {
                text.doubted(Doubt::Fraction, repaired(signs, &[own]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seam::{Area, Margin};

    fn number(letters: &str, [left, top]: [f64; 2], doubts: &[Doubt]) -> Text {
        let right = left + 6.0 * letters.len() as f64;
        Text {
            letters: letters.to_string(),
            area: Area {
                left,
                top,
                right,
                bottom: top + 10.0,
            },
            angle: 0.0,
            limit_of: None,
            named: false,
            margin: Margin::Clear,
            alts: Vec::new(),
            others: Vec::new(),
            doubts: doubts.to_vec(),
        }
    }

    fn marked(above: &str, below: &str, doubts: &[Doubt]) -> Vec<(bool, Vec<String>)> {
        let left = |t: &str| 20.0 - 3.0 * t.len() as f64;
        let mut texts = [
            number(above, [left(above), 0.0], doubts),
            number(below, [left(below), 14.0], doubts),
        ];
        level(&mut texts);
        let of = |t: Text| (t.doubts.contains(&Doubt::Fraction), t.others);
        texts.map(of).into()
    }

    #[test]
    fn a_level_bar_has_the_same_rule() {
        let none = (false, vec![]);
        assert_eq!(
            marked("7", "16", &[Doubt::Beside]),
            [none.clone(), none.clone()]
        );
        let near = vec!["16".to_string()];
        assert_eq!(
            marked("1", "18", &[Doubt::Beside]),
            [(true, vec![]), (true, near)]
        );
        // Two numbers above each other without ink between them are no fraction.
        assert_eq!(marked("1", "18", &[]), [none.clone(), none]);
    }
}
