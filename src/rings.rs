//! A ring or a bar of a word without a point: a digit, or a letter. One letter beside it is no witness for a letter: `R10`, `10MM`,
//! `REV0` and `NOTE1` are written so. A second witness is a letter on both sides (`BOLT`), a short word that a drawing has
//! (`NO`), or the form of a size (`form`). Where there is none, the sign is not sure, and the other reading is its candidate.
//! Provenance: original code.

use crate::alike::doubtful;
use crate::form::{
    after, before, digit_like, group, is_number, known, letter, note_begins, plain_digit, ring,
    size_begins,
};
use crate::judge::Sign;
use crate::settle::{Seen, large, small};
use crate::signs::digit_for;

fn is_letter(c: Option<char>) -> bool {
    c.is_some_and(letter)
}

/// The end of the letters, rings and bars from the sign `i` on.
fn end_of_letters(word: &[Sign], i: usize) -> usize {
    let own = |s: &&Sign| letter(s.letter) || digit_like(s.letter) && !plain_digit(s.letter);
    i + word[i..].iter().take_while(own).count()
}

/// Between letters. `seen`: whether they are large or small ones.
fn as_letter(word: &mut [Sign], i: usize, digit: char, seen: Seen) {
    let (c, open) = (word[i].letter, word[i].open);
    let (from, to) = group(word, i);
    let wanted = match seen.capitals >= seen.smalls {
        true => large(c),
        false => small(c),
    };
    let (left, right) = (
        is_letter(before(word, from)),
        is_letter(after(word, to - 1)),
    );
    let inner = left && right;
    let one = to - from == 1;
    let letters = word.iter().filter(|s| letter(s.letter)).count();
    let front = one && !left && right && letters > 1 && !note_begins(word, to);
    let clear_digit = |s: &Sign| s.letter.is_ascii_digit() && !s.open && s.sure;
    let digits_beside = (from..to).any(|j| j != i && clear_digit(&word[j]));
    let word_of_drawings = known(word, end_of_letters(word, i));
    let size = one && ring(c) && !right && size_begins(word, from) && !word_of_drawings;
    let overruled = c.is_ascii_digit() && !open;
    let sure = match (overruled, open) {
        (true, _) => inner && one,
        (_, true) => (inner || front || word_of_drawings) && !digits_beside,
        _ => !size && !digits_beside,
    };
    // What the shape says stands where nothing but the letters before it speaks for a letter.
    let stays = overruled && !(inner || one && (right || ring(c)));
    let sign = &mut word[i];
    if !stays {
        sign.take(wanted);
    }
    if !sure {
        let other = if stays { large(c) } else { digit };
        doubtful(sign, other);
    }
}

/// `beside`: the signs without a twin that the word has, or the row where the word has none. `strong`: they are two or more.
pub fn ring_or_bar(word: &mut [Sign], i: usize, beside: Seen, strong: bool) {
    let (c, open) = (word[i].letter, word[i].open);
    let digit = if c.is_ascii_digit() {
        c
    } else {
        digit_for(c).unwrap_or(c)
    };
    let (from, to) = group(word, i);
    let own = |s: &Sign| plain_digit(s.letter);
    let plain = word[from..to].iter().any(own);
    // The ring that can end a word before a number: `NO2`. The number of a drawing (`A0512`) is written with one letter.
    let named = known(word, i + 1);
    let of_drawing = from == 1 && to == word.len() && to - from > 2 && !named;
    let ends_word =
        i == from && ring(c) && is_letter(before(word, i)) && !size_begins(word, i) && !of_drawing;
    if !plain && is_number(word, (from, to)) {
        let vouched = before(word, from) == Some('Ø') && open;
        word[i].take(digit);
        if (c != digit || open) && !vouched {
            doubtful(&mut word[i], large(c));
        }
    } else if beside.digits > 0 && beside.letters() == 0 {
        // A clear shape that one witness overrules is not sure.
        let sign = &mut word[i];
        sign.take(digit);
        if c != digit && !open && !strong || ends_word {
            doubtful(sign, large(c));
        }
    } else if beside.letters() > 0 && beside.digits == 0 {
        as_letter(word, i, digit, beside);
    } else if !open {
        // Both stand beside it, or neither: what the shape says, sure only where its neighbours do not speak against it.
        let clear_digit = |s: &Sign| s.letter.is_ascii_digit() && !s.open && s.sure;
        let digits = plain || (from..to).any(|j| j != i && clear_digit(&word[j]));
        let right = is_letter(after(word, i)) && !note_begins(word, to);
        let in_letters = to - from == 1 && ring(c) && (is_letter(before(word, i)) || right);
        if c != digit && digits && !(named && ends_word) {
            doubtful(&mut word[i], digit);
        } else if c == digit && (ends_word || in_letters) {
            doubtful(&mut word[i], large(c));
        }
    }
}
