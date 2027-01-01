//! The signs that are easily taken for each other, as strokes: the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø,
//! ± and +, alone and in a row. A sure answer is the right one; what is not right is marked. And what comes in named goes
//! out as it came. The cases are those of tests/pairs.pack, which tests/pairs.py writes.
//! Provenance: original code.

use pdf2sc_letters::pack::{Case, read};
use pdf2sc_letters::{Found, Named, Page, Reader};
use pdf2sc_sheet::Area;

const PACK: &str = include_str!("pairs.pack");

fn cases() -> Vec<Case> {
    read(PACK, &[]).expect("the pack of the pairs is well made")
}

/// (what was read, the texts from the left; whether all of it is sure)
fn said(reader: &Reader, page: &Page) -> (String, bool) {
    let mut texts: Vec<Found> = reader.read(page).expect("a small page is read").texts;
    texts.retain(|t| !t.named);
    texts.sort_by(|a, b| {
        a.claim
            .value()
            .area
            .left
            .total_cmp(&b.claim.value().area.left)
    });
    let letters: String = texts
        .iter()
        .map(|t| t.claim.value().letters.replace(' ', ""))
        .collect();
    (
        letters,
        !texts.is_empty() && texts.iter().all(|t| t.claim.is_sure()),
    )
}

/// For the cases whose text is one of `wanted`: (how many, how many came out right and sure, the sure wrong ones).
fn judged(wanted: &[&str]) -> (usize, usize, Vec<String>) {
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let (mut all, mut right, mut wrong) = (0, 0, Vec::new());
    for case in cases()
        .iter()
        .filter(|c| wanted.is_empty() || wanted.contains(&c.words[0].as_str()))
    {
        let (got, sure) = said(&reader, &case.page);
        all += 1;
        right += usize::from(sure && got == case.words[0]);
        if sure && got != case.words[0] {
            wrong.push(format!(
                "{}: wanted {}, got {got}",
                case.name, case.words[0]
            ));
        }
    }
    (all, right, wrong)
}

#[test]
fn no_pair_is_wrong_without_a_mark() {
    let (all, right, wrong) = judged(&[]);
    assert_eq!(wrong, Vec::<String>::new());
    assert_eq!(all, 40);
    assert!(
        right >= RIGHT,
        "{right} of {all} are right and sure, {RIGHT} were"
    );
}

/// So many of the 40 came out right and sure when this test was written. Fewer is a loss that someone has to look at.
const RIGHT: usize = 16;

#[test]
fn one_and_seven() {
    let (all, right, wrong) = judged(&["1", "7"]);
    assert_eq!((all, wrong.len()), (3, 0));
    assert!(
        right >= 2,
        "a 7 has a flag and is sure; a bare stroke alone is a 1 or a line, and is marked"
    );
}

#[test]
fn six_and_eight() {
    let (all, right, wrong) = judged(&["6", "8"]);
    assert_eq!((all, right, wrong.len()), (3, 3, 0));
}

#[test]
fn zero_and_o_and_diameter() {
    let (all, _, wrong) = judged(&["0", "O", "\u{d8}"]);
    assert_eq!(
        (all, wrong.len()),
        (4, 0),
        "a ring alone is a 0 or an O: both are handed on"
    );
    let (rows, right, wrong) = judged(&["\u{d8}12", "\u{d8}.250"]);
    assert_eq!((rows, wrong.len()), (3, 0));
    assert!(
        right >= 1,
        "in a row with digits the sign with the stroke through it is the diameter"
    );
}

#[test]
fn plus_minus_and_plus() {
    let (all, _, wrong) = judged(&["+", "\u{b1}"]);
    assert_eq!((all, wrong.len()), (3, 0));
    let (rows, right, wrong) = judged(&["25\u{b1}.1", "\u{b1}.005"]);
    assert_eq!((rows, wrong.len()), (3, 0));
    assert!(
        right >= 1,
        "in a row the bar below the plus and the point behind it are both kept"
    );
}

#[test]
fn the_point_and_the_comma() {
    let (all, _, wrong) = judged(&[",", "12,5", ".250", "1.375", "R.06", "SR.25"]);
    assert_eq!((all, wrong.len()), (10, 0));
}

#[test]
fn what_the_file_names_goes_out_as_it_came() {
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let mut page = cases().remove(0).page;
    page.named = vec![Named {
        letters: "25".to_string(),
        area: Area::of([300.0, 300.0, 312.0, 308.0]),
    }];
    let texts = reader.read(&page).expect("a small page is read").texts;
    let named: Vec<&Found> = texts.iter().filter(|t| t.named).collect();
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].claim.value().letters, "25");
    assert!(named[0].claim.is_sure() && named[0].claim.doubts().is_empty());
}
