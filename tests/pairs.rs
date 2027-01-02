//! The signs that are easily taken for each other, as strokes: the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø,
//! ± and +, alone and in a row. A sure answer is the right one; what is not right is marked. And what comes in named goes
//! out as it came. The cases are those of tests/pairs.pack, which tests/pairs.py writes.
//! Provenance: original code.

#[path = "../examples/pack/mod.rs"]
mod pack;

use drawread::{Area, Doubt, Named, Page, Reader, Text};
use pack::{Case, read};

const PACK: &str = include_str!("pairs.pack");

fn cases() -> Vec<Case> {
    read(PACK, &[]).expect("the pack of the pairs is well made")
}

/// (what was read, the texts from the left; whether all of it is sure)
fn said(reader: &Reader, page: &Page) -> (String, bool) {
    let mut texts: Vec<Text> = reader.read(page).expect("a small page is read").texts;
    texts.retain(|t| !t.named);
    texts.sort_by(|a, b| a.area.left.total_cmp(&b.area.left));
    let letters: String = texts.iter().map(|t| t.letters.replace(' ', "")).collect();
    (
        letters,
        !texts.is_empty() && texts.iter().all(|t| t.is_sure()),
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
    assert_eq!((all, right, wrong.len()), (3, 1, 0), "the 8 is sure");
    // A 6 alone on its page is a 9 from its other end, and nothing says which.
    let reader = Reader::new().expect("the numbers of the crate are whole");
    for case in cases().iter().filter(|c| c.words[0] == "6") {
        let texts = reader.read(&case.page).expect("a small page is read").texts;
        assert_eq!(texts[0].letters, "6");
        assert!(texts[0].doubts.contains(&Doubt::Turned));
        assert!(texts[0].others.iter().any(|o| o == "9"));
    }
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
    let named: Vec<&Text> = texts.iter().filter(|t| t.named).collect();
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].letters, "25");
    assert!(named[0].is_sure() && named[0].doubts.is_empty());
}

/// A 6 on a sheet with a size that reads one way only: that one says how the 6 stands.
#[test]
fn a_six_on_a_sheet_that_stands_on_its_head_is_asked() {
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let all = cases();
    let of = |name: &str| all.iter().find(|c| c.name == name).expect("it is there");
    let (size, six) = (&of("1212").page, &of("26").page);
    let (width, height) = (size.width.max(six.width), size.height + six.height);
    let mut strokes = size.strokes.clone();
    strokes.extend(six.strokes.iter().cloned().map(|mut s| {
        s.points.iter_mut().for_each(|p| p[1] += size.height);
        s
    }));
    let mut page = Page {
        width,
        height,
        strokes,
        ..Page::default()
    };
    let level = reader.read(&page).expect("a small page is read").texts;
    let six = level.iter().find(|t| t.letters == "6").expect("a 6");
    assert!(six.is_sure() && level.len() == 2, "{level:?}");
    for p in page.strokes.iter_mut().flat_map(|s| &mut s.points) {
        *p = [width - p[0], height - p[1]];
    }
    let over = reader.read(&page).expect("a small page is read").texts;
    let nine = over.iter().find(|t| t.letters == "9").expect("a 9");
    assert_eq!((over.len(), &nine.doubts[..]), (2, &[Doubt::Turned][..]));
    assert_eq!(nine.others[0], "6");
}

/// 196 and 93 on their head beside a level 25, in the ink and named by the file: what comes out (`96↧`, `E6`) is no size, and that
/// the 25 stands level does not make it one. The pages are those of tests/beside.pack, which tests/judge/beside.py writes.
#[test]
fn a_size_on_its_head_beside_a_level_one_is_asked() {
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let pages = read(include_str!("beside.pack"), &[]).expect("the pack is well made");
    assert_eq!(pages.len(), 4);
    for case in &pages {
        let texts = reader.read(&case.page).expect("a small page is read").texts;
        let (level, over): (Vec<&Text>, Vec<&Text>) = texts.iter().partition(|t| t.letters == "25");
        assert_eq!((level.len(), over.len()), (1, 1), "{}", case.name);
        assert!(level[0].is_sure(), "{}", case.name);
        assert_eq!(over[0].doubts, [Doubt::Turned], "{}", case.name);
        assert_eq!(over[0].others[0], case.words[0], "{}", case.name);
    }
}
