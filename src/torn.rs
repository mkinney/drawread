//! A text that came apart into two: `38,2` as `38,` and `2`, `135-135` as `135` and `-135`, `6.11±0.3` as three, `2x .787` as `2x` and
//! `.787`. What is sure on its own is a wrong size there, so none of the parts is sure (`sure.rs`). It is seen at the seam: a sign
//! that binds, such as ± or a comma, or all that stands before a number, such as a count, at the one side, a digit at the other, both
//! on the same two lines, and no more room than within a text.
//! `joined.rs` does this for two digits and for a point, while the page is read: behind a point a blank is as likely. Provenance: original code.

use crate::frame::LEVEL;
use crate::read::{Found, Reader};
use crate::sheet::Sheet;

/// So much room can stand at a sign within a text, in heights of a capital.
const ROOM: f64 = 1.0;
/// The heads of the two parts are on one line, but for so much, and they are as high as each other, but for the second number, as a
/// comma hangs below its digits. A limit is smaller than its size.
const LIKE: [f64; 2] = [0.15, 0.35];
/// Nothing that stands further away on the page is asked.
const FAR: f64 = 3.0;

/// What a drawing writes before a number, and what is no value without it: a count with its X, or the sign or letter of a size.
fn leads(text: &str) -> bool {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let text = text.to_uppercase();
    let count = text.trim_start_matches('(').trim_end_matches(')');
    let count = count.strip_suffix(['X', '×']);
    let count = count.is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()));
    count || ["Ø", "R", "M", "SR", "CR", "SØ"].contains(&text.as_str())
}

/// Between these two texts, from left to right, a sign binds a digit.
fn bound(left: &str, right: &str) -> bool {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let (last, next) = (left.chars().last(), right.chars().next());
    let ends = last.is_some_and(|c| "±-/,".contains(c)) && digit(next);
    let begins = next.is_some_and(|c| "±-/,".contains(c)) && digit(last);
    // A ± has its two numbers, whatever was read there.
    let number = right.contains(|c: char| c.is_ascii_digit());
    ends || begins || left == "±" || right == "±" || leads(left) && number
}

impl Reader {
    /// Which of these texts are a part of a longer one.
    pub(crate) fn torn(&self, sheet: &Sheet, texts: &[Found]) -> Vec<usize> {
        let letters = |i: usize| texts[i].claim.value().letters.trim();
        let here = |i: usize| (sheet.span(&texts[i].pieces, &LEVEL), i);
        let some = (0..texts.len()).filter(|i| !texts[*i].pieces.is_empty());
        let mut all: Vec<_> = some.map(here).collect();
        all.sort_by(|a, b| a.0.u0.total_cmp(&b.0.u0));
        let wide = all.iter().map(|(span, _)| span.wide()).fold(0.0, f64::max);
        let mut torn = Vec::new();
        for (place, own) in &all {
            let Some(row) = texts[*own].row.as_ref().filter(|r| !r.paired) else {
                continue;
            };
            let digits = |i: usize| letters(i).contains(|c: char| c.is_ascii_digit());
            if !digits(*own) && letters(*own) != "±" {
                continue;
            }
            let cap = row.lines.cap();
            let side = |i: usize| sheet.span(&texts[i].pieces, &row.frame);
            let from = all.partition_point(|(o, _)| o.u0 < place.u0 - wide - FAR * cap);
            let near = all[from..].iter();
            for (o, other) in near.take_while(|(o, _)| o.u0 < place.u1 + FAR * cap) {
                let sure = [*own, *other].iter().any(|i| texts[*i].claim.is_sure());
                if own == other || !sure || -o.shared(place)[1] > FAR * cap {
                    continue;
                }
                let (a, b) = (side(*own), side(*other));
                let [first, second] = match a.u0 < b.u0 {
                    true => [*own, *other],
                    false => [*other, *own],
                };
                let middle = (b.v0 + b.v1) / 2.0;
                let inside = (row.lines.top..row.lines.base).contains(&middle);
                let like = (b.v0 - a.v0).abs() < LIKE[0] * cap
                    && (b.high() - a.high()).abs() < LIKE[1] * cap;
                let like = like || !digits(*own) || !digits(*other);
                let room = -a.shared(&b)[0];
                if inside && like && room < ROOM * cap && bound(letters(first), letters(second)) {
                    torn.extend([*own, *other]);
                }
            }
        }
        torn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_binds_the_digit_beside_it() {
        for (left, right) in [
            ("38,", "2"),
            ("135", "-135"),
            ("135-", "135"),
            ("6.11", "±"),
            ("±", "0.3"),
            ("71.O", "±"),
            ("3", "/8"),
            ("2x", ".787"),
            ("(3X)", "Ø5"),
            ("R", ".25"),
        ] {
            assert!(bound(left, right), "{left} {right}");
        }
        for (left, right) in [
            ("25", "12"),
            ("R4", "THRU"),
            ("7.", "5"),
            ("NO.", "A"),
            ("A", "-1"),
            ("2x", "THRU"),
            (".787", "2x"),
            ("MAX", "5"),
        ] {
            assert!(!bound(left, right), "{left} {right}");
        }
    }
}
