//! The signs of one page that were judged already. A page is read more than once (without and with rows aslant, with its numbers cut
//! at their points in two ways, a row from its other end), and most of its signs come back as the same small picture, number for
//! number. What the witnesses say of a picture follows from the picture alone, so it is asked for once.
//! Provenance: original code.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::judge::{Judge, Sign};
use crate::net::INPUT;

/// So many pictures of one page are kept, each with 2.3 kB: what comes after them is judged each time.
const MOST: usize = 4_000;

/// The bits of the numbers: nothing that is only nearly the same is taken for the same.
type Key = [u32; INPUT];

#[derive(Default)]
pub struct Once(RefCell<BTreeMap<Box<Key>, Sign>>);

impl Once {
    /// What `judge.sign` says of this picture. One page has one judge.
    pub fn sign(&self, judge: &Judge, input: &[f32; INPUT]) -> Sign {
        let key = input.map(f32::to_bits);
        if let Some(sign) = self.0.borrow().get(&key) {
            return sign.clone();
        }
        let sign = judge.sign(input);
        let mut kept = self.0.borrow_mut();
        if kept.len() < MOST {
            kept.insert(Box::new(key), sign.clone());
        }
        sign
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::SIDE;
    use crate::read::Reader;

    /// A bar of one place in width, at this place.
    fn bar(at: usize, ink: f32) -> [f32; INPUT] {
        let mut input = [0.0; INPUT];
        (4..20).for_each(|y| input[y * SIDE + at] = ink);
        input
    }

    #[test]
    fn a_picture_that_comes_back_gets_the_same_answer_and_another_one_its_own() {
        let judge = Reader::new().unwrap().judge;
        let once = Once::default();
        let all = [bar(12, 1.0), bar(3, 1.0), bar(12, 0.999), bar(12, 1.0)];
        for input in &all {
            assert_eq!(once.sign(&judge, input), judge.sign(input));
        }
        assert_eq!(once.0.borrow().len(), 3);
    }

    #[test]
    fn a_page_with_too_many_pictures_is_judged_all_the_same() {
        let judge = Reader::new().unwrap().judge;
        let once = Once::default();
        let none = judge.sign(&bar(5, 1.0));
        for i in 0..MOST {
            let mut key = [0; INPUT];
            key[0] = i as u32;
            once.0.borrow_mut().insert(Box::new(key), none.clone());
        }
        assert_eq!(once.sign(&judge, &bar(12, 1.0)), judge.sign(&bar(12, 1.0)));
        assert_eq!(once.0.borrow().len(), MOST);
    }
}
