//! The board, tried with the logs of logs.rs, which also tries what is read in them. Provenance: original code.

use crate::counted::Counts;
use crate::data::{Board, From, Row, Steps};
use crate::logs::{log, today, whole};
use crate::picture::{self, BLUE, GREEN, GREY, RED};
use crate::sets::{COMING, FRAMES, GOLDENS, Run, SETS, TESTS};
use std::path::{Path, PathBuf};

const DAILY: [&str; 4] = ["damaged", "chance", "sizes", "signs-large"];
const CHECK: [&str; 8] = [
    "tests", "sheets", "limits", "gaps", "signs", "cad", "weak", "cadfonts",
];

fn steps(some: &[&str]) -> Steps {
    let all: Vec<String> = some.iter().map(|s| s.to_string()).collect();
    let ran = all.clone();
    Steps { all, ran }
}

fn from(commit: &str, day: &str) -> From {
    From {
        commit: commit.into(),
        day: day.into(),
        red: false,
    }
}

fn red(commit: &str, day: &str) -> From {
    From {
        red: true,
        ..from(commit, day)
    }
}

/// The board after a check of main, with one log as it is given here.
pub fn checked(name: &str, text: &str) -> Board {
    let mut board = Board::default();
    let first = from("0123456789ab", "2027-01-02");
    let off = board.take(Run::Check, &first, &steps(&CHECK), |n| {
        let other = (n == name).then(|| text.to_string());
        other.or_else(|| today(n))
    });
    assert_eq!(off, Vec::<String>::new());
    board
}

fn daily(board: &mut Board, commit: &str, day: &str) {
    let off = board.take(Run::Daily, &from(commit, day), &steps(&DAILY), today);
    assert_eq!(off, Vec::<String>::new());
}

fn five(c: [u64; 5]) -> Counts {
    Counts {
        right: Some(c[0]),
        right_marked: Some(c[1]),
        wrong_marked: Some(c[2]),
        nothing: Some(c[3]),
        unsure: None,
        silent: c[4],
    }
}

#[test]
fn each_judge_is_understood_also_those_that_are_to_come() {
    let mut board = Board::default();
    let day = from("0123456789ab", "2027-01-02");
    let now = steps(&[&CHECK[..], &COMING[..4]].concat());
    assert!(board.take(Run::Check, &day, &now, log).is_empty());
    let now = steps(&[&DAILY[..], &COMING[4..]].concat());
    assert!(board.take(Run::Daily, &day, &now, log).is_empty());
    for set in &SETS {
        assert!(board.row(set.name).is_some(), "{}", set.name);
        assert!(set.title.chars().count() <= 24, "{} has no room", set.title);
        assert!(picture::table(&board).contains(set.title));
    }
    let of = |set: &str| board.row(set).expect("a row").counts;
    assert_eq!(of("values"), five([170, 195, 166, 0, 0]));
    assert_eq!(of("hand"), five([442, 1216, 1417, 502, 0]));
    assert_eq!(of("on-head"), five([2, 220, 199, 11, 0]));
    assert_eq!(of("level"), five([285, 84, 59, 4, 0]));
    assert_eq!(of("traps"), five([64, 259, 199, 54, 0]));
    assert_eq!(of("limits"), five([291, 1211, 1568, 2, 0]));
    assert_eq!(of("weak"), five([4, 3, 2, 1, 0]));
    assert_eq!(of("damaged"), five([57, 4, 2, 3, 1]), "what is invented");
    assert_eq!(of(GOLDENS), five([267, 43, 0, 0, 0]), "in pieces is marked");
    assert_eq!(of(FRAMES), five([67, 35, 25, 0, 0]));
    assert_eq!(of("shots"), five([171, 70, 81, 2, 13]));
    assert_eq!(
        (of("shots-cut").unsure, of("shots-cut").nothing),
        (Some(94), Some(12))
    );
    assert_eq!(of("usual").right, Some(591));
    let signs = of("signs-large");
    assert_eq!((signs.unsure, signs.right_marked), (Some(1122), None));
    assert_eq!((of("sizes").right, of("sizes").silent), (Some(1941), 128));
    assert_eq!((of(TESTS).right, of(TESTS).silent), (Some(142), 0));
    assert_eq!(board.silent(), (13, 0));
}

#[test]
fn no_goldens_yet_is_said_and_is_neither_green_nor_red() {
    let board = checked("none", "");
    let badge = picture::badge_of_goldens(&board);
    assert!(badge.contains("goldens: not measured yet") && badge.contains(GREY));
    assert!(!badge.contains(GREEN) && !badge.contains(RED));
    let table = picture::table(&board);
    assert!(table.contains("Five whole sheets") && table.contains("not measured yet"));
    assert!(!table.contains("class=\"bad\"") && !table.contains("m bad"));
    // They come by themselves as soon as their log is there.
    let badge = picture::badge_of_goldens(&checked("whole", &whole([257, 39, 4], 0)));
    assert!(badge.contains("goldens: 267 of 310 texts right and sure") && badge.contains(BLUE));
}

#[test]
fn all_right_is_green() {
    let board = checked("whole", &whole([300, 0, 0], 0));
    assert!(picture::badge_of_goldens(&board).contains(GREEN));
    assert!(picture::badge_of_tests(&board).contains("tests: 142 passed"));
    assert!(picture::badge_of_tests(&board).contains(GREEN));
    let wrong = picture::badge_of_wrong(&board);
    assert!(wrong.contains("wrong without a mark: 0\"") && wrong.contains(GREEN));
    let table = picture::table(&board);
    assert!(table.contains("Commit 0123456 of 2027-01-02") && table.contains("its check is green"));
    assert!(!table.contains("bad\""));
}

#[test]
fn one_wrong_without_a_mark_is_red_everywhere() {
    let cad = "cad: 24 pictures of dimensions of CAD programs: 14 right; 7 right, marked; 2 wrong, marked; 1 WRONG; 0 nothing\n";
    let board = checked("cad", cad);
    let badge = picture::badge_of_wrong(&board);
    assert!(badge.contains("wrong without a mark: 1\"") && badge.contains(RED));
    assert!(!badge.contains(GREEN));
    let table = picture::table(&board);
    let rows = table.matches("class=\"m bad\">1<").count();
    assert_eq!(rows, 2, "its row, and the sum");
    // One that stands in a title block too: it is none of the 310, and has a row of its own.
    let board = checked("whole", &whole([300, 0, 0], 1));
    let badge = picture::badge_of_goldens(&board);
    assert!(badge.contains(RED) && badge.contains("310 of 310 texts right and sure, 1 WRONG"));
    assert!(picture::table(&board).contains("Their title blocks"));
    assert_eq!(board.silent(), (1, 0));
}

#[test]
fn a_daily_set_says_of_which_day_it_is_and_no_run_touches_the_other() {
    let mut board = checked("none", "");
    assert!(picture::table(&board).contains("Single signs, large set"));
    daily(&mut board, "fedcba9876", "2027-01-01");
    let table = picture::table(&board);
    assert_eq!(table.matches("of 2027-01-01, commit fedcba9").count(), 4);
    assert!(table.contains("Commit 0123456 of 2027-01-02"));
    assert_eq!(board.silent(), (0, 0), "only the sets of the check count");

    let old = board.clone();
    let next = from("1111111", "2027-01-03");
    board.take(Run::Check, &next, &steps(&CHECK), today);
    for set in SETS.iter().filter(|set| set.run == Run::Daily) {
        assert_eq!(board.row(set.name), old.row(set.name));
    }
    let new = board.clone();
    daily(&mut board, "1111111", "2027-01-04");
    for set in SETS.iter().filter(|set| set.run == Run::Check) {
        assert_eq!(board.row(set.name), new.row(set.name));
    }
    let tests = (&board.check, board.row(TESTS));
    assert_eq!(tests, (&new.check, new.row(TESTS)));
}

#[test]
fn a_new_run_takes_the_place_of_the_old_numbers() {
    let mut board = checked("none", "");
    let cad = "cad: 9 pictures of dimensions of CAD programs: 1 right; 2 right, marked; 3 wrong, marked; 3 WRONG; 0 nothing\n";
    board.take(
        Run::Check,
        &from("2222222", "2027-01-03"),
        &steps(&CHECK),
        |n| {
            if n == "cad" {
                Some(cad.to_string())
            } else {
                today(n)
            }
        },
    );
    let rows: Vec<&Row> = board.rows.iter().filter(|row| row.set == "cad").collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].counts, five([1, 2, 3, 0, 3]));
    assert_eq!(board.silent(), (3, 0));
}

/// One of the two computers is red and leaves no logs, or both, or the run was cut off: no number without its day, and no sum of a part.
#[test]
fn a_red_run_keeps_the_old_numbers_of_what_it_did_not_count() {
    let wrong = "cad: 9 pictures of dimensions of CAD programs: 1 right; 2 right, marked; 3 wrong, marked; 3 WRONG; 0 nothing\n";
    let all = whole([257, 39, 4], 0);
    for (here, sum) in [
        (vec!["cad", "weak"], RED),
        (vec!["limits"], GREY),
        (vec![], GREY),
    ] {
        let mut board = checked("whole", &all);
        let old = board.clone();
        let again = red("2222222", "2027-01-03");
        board.take(Run::Check, &again, &steps(&CHECK), |n| match n {
            "cad" if here.contains(&n) => Some(wrong.to_string()),
            _ => today(n).filter(|_| here.contains(&n)),
        });
        for set in SETS.iter().filter(|set| !here.contains(&set.log)) {
            assert_eq!(board.row(set.name), old.row(set.name));
        }
        let table = picture::table(&board);
        let counted =
            |set: &&crate::sets::Set| set.run == Run::Check && board.row(set.name).is_some();
        let older = SETS
            .iter()
            .filter(counted)
            .filter(|set| !here.contains(&set.log));
        let dated = table.matches("of 2027-01-02, commit 0123456").count();
        assert_eq!(
            dated,
            older.count() + 1,
            "each older set, and the Rust tests"
        );
        assert!(table.contains("its check is RED") && table.contains("Sets without numbers"));
        assert!(table.contains("not all is counted"));
        let badge = picture::badge_of_wrong(&board);
        assert!(
            badge.contains("wrong without a mark: not all is counted\"") && badge.contains(sum)
        );
        assert!(picture::badge_of_tests(&board).contains("tests: the check is red\""));
        assert!(picture::badge_of_goldens(&board).contains("goldens: not counted\""));
    }
}

#[test]
fn a_step_that_is_new_or_gone_and_a_log_that_is_missing_are_named() {
    let take = |all: &[&str], ran: &[&str], here: &[&str]| {
        let steps = Steps {
            ran: steps(ran).ran,
            ..steps(all)
        };
        let given = |n: &str| log(n).filter(|_| here.contains(&n));
        Board::default().take(Run::Check, &From::default(), &steps, given)
    };
    assert!(take(&CHECK, &CHECK, &CHECK).is_empty());
    assert!(take(&CHECK, &["cad"], &["cad"]).is_empty(), "one of two");
    let more = [&CHECK[..], &["threads"]].concat();
    let said = take(&more, &more, &more);
    assert!(said.len() == 1 && said[0].contains("the step threads has no row"));
    let said = take(&CHECK[1..], &CHECK[1..], &CHECK[1..]).join("\n");
    assert!(said.contains("values: there is no step tests any more"));
    let said = take(&CHECK, &CHECK, &CHECK[..7]);
    assert_eq!(said, ["cadfonts: cadfonts.log is not there"]);
    // A judge that was to come, and now has its step: from then on its log has to be there.
    let more = [&CHECK[..], &["whole"]].concat();
    assert!(take(&more, &more, &more).is_empty());
    assert_eq!(take(&more, &more, &CHECK).len(), 2);
}

#[test]
fn a_judge_that_says_it_in_another_way_is_named_and_gives_no_number() {
    for (name, text, set) in [
        (
            "cad",
            "cad: 24 pictures of dimensions of CAD programs: 14 right; 7 doubtful; 3 WRONG\n",
            "cad",
        ),
        ("whole", "whole: 310 sizes: 310 right\n", GOLDENS),
        ("sheets", "", "sheets"),
        ("tests", "test result: ok. 124 passed; 0 failed\n", TESTS),
    ] {
        let mut board = Board::default();
        let given = |n: &str| {
            let other = (n == name).then(|| text.to_string());
            other.or_else(|| today(n))
        };
        let off = board.take(Run::Check, &From::default(), &steps(&CHECK), given);
        assert!(off.contains(&format!("{set}: its counts are not found in {name}.log")));
        assert_eq!(board.row(set), None);
    }
}

/// The whole program, with the logs of two computers in two folders.
#[test]
fn the_logs_of_two_computers_are_one_run() {
    let home = std::env::temp_dir().join(format!("board-{}", std::process::id()));
    let put = |folder: &str, names: &[&str], more: &str| -> PathBuf {
        let folder = home.join(folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        for name in names {
            let text = today(name).expect("a log") + more;
            std::fs::write(folder.join(format!("{name}.log")), text).expect("a log");
        }
        folder
    };
    let (one, two) = (put("one", &CHECK[..4], ""), put("two", &CHECK[4..], ""));
    let day = from("0123456", "2027-01-02");
    let out = home.join("out");
    let made = |out: &Path, folders: &[PathBuf], from: &From| {
        crate::made(Run::Check, out, folders, from, &steps(&CHECK))
    };
    let said = made(&out, &[one.clone(), two.clone()], &day).expect("a board");
    assert!(
        said.contains("board: 0 WRONG without a mark over all sets")
            && said.contains("board of: tests sheets")
    );
    let board = || std::fs::read_to_string(out.join("board.tsv")).expect("the data");
    let good = board();
    // Half of it in green, or two that say it in two ways: red, and nothing is written.
    assert!(
        made(&out, std::slice::from_ref(&one), &day)
            .is_err_and(|why| why.contains("signs.log is not there"))
    );
    let other = put("three", &["cad"], "one more line\n");
    let folders = [one.clone(), two, other];
    assert!(
        made(&out, &folders, &day)
            .is_err_and(|why| why.contains("cad.log is there more than once"))
    );
    assert_eq!(board(), good);
    made(&out, &[one], &red("1111111", "2027-01-03")).expect("a board of a red run");
    assert!(board().contains("cad\tcheck\t0123456\t2027-01-02\tgreen\t14\t7\t3"));
    std::fs::remove_dir_all(&home).expect("the folder goes away");
}

#[test]
fn what_is_written_is_read_back_and_a_broken_file_is_refused() {
    let mut board = checked("whole", &whole([257, 39, 4], 0));
    daily(&mut board, "fedcba9876", "2027-01-01");
    let text = board.written();
    let again = Board::of(&text).expect("our own file");
    assert_eq!(again.written(), text);
    assert_eq!(picture::all(&again), picture::all(&board));
    assert!(Board::of("").is_err() && Board::of("set\trun\n").is_err());
    assert!(Board::of(&text.replace("\t267\t", "\tmany\t")).is_err());
    // A set that is no more goes out.
    let more = format!("{text}gone\tcheck\ta\tb\tgreen\t1\t1\t1\t\t1\t1\n");
    assert_eq!(Board::of(&more).expect("a board").written(), text);
}

#[test]
fn no_text_can_break_out_of_the_picture() {
    let mut board = checked("none", "");
    board.check = Some(from("<&\"'>", "<b>"));
    board.rows.push(Row {
        set: "signs-large".into(),
        from: from("<script", "\u{1}<"),
        counts: Counts::default(),
    });
    let table = picture::table(&board);
    assert!(table.contains("Commit &lt;&amp;&quot;&#39;&gt; of &lt;b&gt;"));
    assert!(!table.contains("<script") && !table.contains('\u{1}') && !table.contains("<b>"));
    assert!(picture::badge("a<b", "c&\"d", GREY).contains("aria-label=\"a&lt;b: c&amp;&quot;d\""));
}
