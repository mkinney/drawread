//! What is left of a line of the drawing beside a text: the stub of a leader, the head of an arrow, a tick. In a picture
//! it is ink out of which a line was taken; in a page of strokes a line runs through it. It is no sign.
//! Provenance: original code.

use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::small;

/// One of these alone is no text: ink of a line, and a bar, slim, or a small mark. Ink of a line that is as wide as
/// it is high stays: it can be a number that hangs together with its dimension line. And two bars side by side
/// stay: an 11 with a line through it.
pub fn all_stubs(signs: &[Sign], slim: &[bool], torn: &[bool]) -> bool {
    let stub = |((sign, slim), torn): ((&Sign, &bool), &bool)| {
        *torn && (sign.bare || *slim || small(sign.letter))
    };
    signs.len() == 1 && signs.iter().zip(slim).zip(torn).all(stub)
}

/// How many signs at the head and at the end of a row are ink of a line and not sure.
pub fn at_ends(signs: &[Sign], torn: &[bool]) -> (usize, usize) {
    let stub =
        |(sign, torn): &(&Sign, &bool)| **torn && (sign.bare || !sign.sure || sign.letter == NONE);
    let all = signs.iter().zip(torn);
    let first = all.clone().take_while(stub).count();
    let last = all.rev().take_while(stub).count();
    (first, last)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(letter: char, sure: bool, bare: bool) -> Sign {
        Sign {
            letter,
            alts: Vec::new(),
            sure,
            open: false,
            bare,
            nothing: false,
        }
    }

    #[test]
    fn stubs_at_the_ends_are_counted_and_a_sign_in_the_middle_stays() {
        let row = [
            sign('-', false, true),
            sign('4', true, false),
            sign('1', true, true),
            sign('4', true, false),
            sign(NONE, false, false),
        ];
        assert_eq!(at_ends(&row, &[true; 5]), (1, 1));
        assert_eq!(at_ends(&row, &[false; 5]), (0, 0), "no line, no stub");
        assert_eq!(at_ends(&row[1..4], &[true; 3]), (0, 0), "sure signs stay");
    }

    #[test]
    fn a_row_of_stubs_is_no_text_and_a_number_on_a_line_is_one() {
        let head = [sign(NONE, false, false)];
        assert!(all_stubs(&head, &[true], &[true]), "the head of an arrow");
        assert!(
            !all_stubs(&head, &[false], &[true]),
            "two digits that touch"
        );
        assert!(!all_stubs(&head, &[true], &[false]), "not at a line");
        assert!(all_stubs(&[sign('-', true, true)], &[false], &[true]));
        assert!(!all_stubs(&[], &[], &[]));
        let eleven = [sign('1', true, true), sign('1', true, true)];
        assert!(
            !all_stubs(&eleven, &[true; 2], &[true; 2]),
            "an 11 on a line"
        );
    }
}
