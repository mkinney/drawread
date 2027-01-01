//! What is a value, what is a piece of one, and of which kind it is. Provenance: original code.

use super::judge::{Around, Kind, Part, Sides};
use super::value::{KINDS, is_piece, kind_of, named, rows, whole};
use super::{Case, judged, scored};
use std::collections::HashMap;

const WIDE: Sides = [0.0, 0.0, 800.0, 800.0];

fn part(says: &str, kind: Kind, around: Around) -> Part {
    Part {
        kind,
        around,
        ..Part::whole(says, WIDE)
    }
}

fn main_(says: &str) -> Part {
    part(says, Kind::Main, Around::Nothing)
}

#[test]
fn a_piece_is_no_value() {
    for text in [
        "4 x",
        "2-",
        "Ø",
        "↧ 14 ⏎ ↧ 10",
        "205.",
        "( 90.0",
        "M4 - ↧ 8",
        "- ..-",
        "2-R",
        "[0.02][A]",
        "surface finish, machined, M6",
    ] {
        assert!(is_piece(text), "{text}");
    }
    for text in [
        "4 x Ø9 ↧ 20",
        "0.5",
        "A",
        "(3)",
        "C",
        "M6-6H ↧ 12",
        "Ø10 ¦ +0.02 ¦ 0",
        "[⟂][0.02][A]",
        "surface finish, machined",
        "45°",
        "1.",
    ] {
        assert!(!is_piece(text), "{text}");
    }
}

#[test]
fn a_value_is_written_for_a_person() {
    let limited = [main_("2xØ4"), part("0", Kind::Small, Around::Nothing)];
    assert_eq!(whole(&limited), "2xØ4 ¦ 0");
    let above = [main_("+0.05"), main_("Ø12 +0.03")];
    assert_eq!(whole(&above), "Ø12 ¦ +0.05 ¦ +0.03");
    let finish = [main_("3.2"), part("finish", Kind::Sign, Around::Nothing)];
    assert_eq!(whole(&finish), "surface finish, machined, 3.2");
    let frame = ["⟂", "0.02"].map(|s| part(s, Kind::Main, Around::Box));
    assert_eq!(whole(&frame), "[⟂][0.02]");
}

#[test]
fn pieces_of_one_row_are_one_row() {
    let at = |says: &str, sides: Sides| Part::whole(says, sides);
    let note = rows(vec![
        at("4 x", [0.0, 0.0, 300.0, 100.0]),
        at("Ø9 ↧ 20", [500.0, 0.0, 1500.0, 100.0]),
        at("Ø15 ↧ 9", [300.0, 160.0, 1400.0, 260.0]),
        at("⌴", [0.0, 165.0, 200.0, 260.0]),
    ]);
    assert_eq!(whole(&note), "4 x Ø9 ↧ 20 ⏎ ⌴ Ø15 ↧ 9");
}

#[test]
fn each_kind_is_known() {
    for (text, kind) in [
        ("12.5", "plain sizes"),
        ("45°", "plain sizes"),
        ("SR9", "radii and chamfers"),
        ("1 x 45°", "radii and chamfers"),
        ("4-M5", "holes and threads"),
        ("Ø8", "holes and threads"),
        ("35.5±0.1", "tolerances"),
        ("Ø4 ¦ 0", "tolerances"),
        ("⟂ 0.1", "signs"),
        ("Ø6 贯穿", "Chinese notes"),
        ("A-A", "the rest"),
    ] {
        assert_eq!(KINDS[kind_of(&[main_(text)], text)], kind, "{text}");
    }
}

#[test]
fn a_gap_is_a_blank_a_limit_or_nothing() {
    let labels = HashMap::from([
        ("a", Some("2")),
        ("b", Some(".")),
        ("c", Some("0")),
        ("d", Some("diameter")),
        ("e", None),
        ("f", Some("none")),
    ]);
    let says = |keys: &str| named(main_(""), keys, &labels);
    let one = |keys: &str| says(keys).map(|p| (p.says, p.loose, p.two));
    assert_eq!(one("d a b _ a"), Some(("Ø2.2".into(), true, false)));
    assert_eq!(one("a __ c b c"), Some(("2 ¦ 0.0".into(), false, false)));
    assert_eq!(one("a __ a f"), Some(("2 2".into(), false, true)));
    assert_eq!((one("a e"), one("a z")), (None, None));
}

/// The whole way, from a folder to the verdicts: one size with two strokes for a 7, and a shape without a label.
#[test]
fn a_folder_is_scored() {
    let folder = std::env::temp_dir().join(format!("drawread-score-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let put = |name: &str, text: &str| std::fs::write(folder.join(name), text).expect("a file");
    let ink = "S80 0,0 600,0 200,1000";
    let case =
        |key: &str| format!("0\t0,0,1,1\t0\t1000\t600\t1000\tmain 0,0,600,1000 {key}\t{ink}");
    let head = "sheet\tplace\tturned\tcap\twide\thigh\tparts\tink";
    put(
        "cases.tsv",
        &[head, &case("k1"), &case("k2"), ""].join("\n"),
    );
    put("labels-a.tsv", "key\tlabel\nk1\tunsure\nk2\t7\n");
    put("labels-a-2.tsv", "key\tlabel\nk1\t7\n");
    put("labels-b.tsv", "key\tlabel\nk1\t7\nk2\t1\n");
    let cases = scored(&folder).expect("a score");
    std::fs::remove_dir_all(&folder).expect("the folder goes");
    let read: Vec<&str> = cases
        .iter()
        .map(|c| match c {
            Case::Judged((_, (_, read, _))) => read,
            Case::Open => "open",
            Case::Piece => "piece",
        })
        .collect();
    assert_eq!(read, ["7", "open"]);
    let count = judged(Some(vec![main_("4 x")]), &Default::default());
    assert!(matches!(count, Case::Piece));
}
