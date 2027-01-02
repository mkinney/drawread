//! The board, tried with logs that are put in by hand, in the words of the judges. The numbers are made up.
//! Provenance: original code.

use crate::counted::Counts;
use crate::data::{Board, From, Row};
use crate::picture::{self, BLUE, GREEN, GREY, RED};
use crate::sets::{GOLDENS, Run, SETS, TESTS};

const DOORS: &str = "door             by    right  unsure  none  WRONG   all\n\
    letters          font     85     117    14      0   216\n\
    letters          hand    620    1005    75      0  1700\n\
    all                      705    1122    89      0  1916\n\n\
    By where the letters are from\n\
    door       by                right  unsure  none  WRONG   all\n\
    all doors  hand                514     728    67      0  1309\n\
    all                            705    1122    89      0  1916\n";
const ANGLES: &str = "angle  right  right, marked  wrong, marked  WRONG  nothing\n    0     40             74             23      0        7\n  all     64            259            199      0       54\n";
const SHEETS: &str = "style       letters  right  right, marked  asked  wrong, marked  WRONG  named  INVENTED  texts\n\
    tidy        plain    57     4              0      0              0      1300   0         1361\n\
    all                  57     4              3      2              0      1300   1         1366\n";

fn log(name: &str) -> Option<String> {
    let text = match name {
        "tests" => "running 2 tests\ntest result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.27s\n\
            open: | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |\n|---|---|---|---|---|---|---|\n\
            | sign | 280 | 812 | 522 | 0 | 323 | 1937 |\n| size | 5 | 10 | 222 | 0 | 9 | 246 |\n\n\
            open, single signs by book: | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |\n| fox | 1 | 0 | 0 | 0 | 0 | 1 |\n\n\
            test only: | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |\n|---|---|---|---|---|---|---|\n\
            | sign | 115 | 214 | 120 | 0 | 63 | 512 |\n\n\
            531 values: 170 right; 195 right, marked; 166 wrong, marked; 0 WRONG; 0 nothing\n\
            531 values turned: 46 right; 168 right, marked; 298 wrong, marked; 0 WRONG; 19 nothing\n\
            test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.37s\n"
            .to_string(),
        "signs" => format!(
            "{DOORS}1728 words: 627 right, 708 right, marked, 393 marked, 0 WRONG\n\nalike: 1728 answers, 0 are not those of tests/answers/alike.tsv\n\
             {ANGLES}traps: 576 values at an angle, 0 WRONG without a mark\n\
             15 sizes beside 25, on its head: 1 right, 145 right, marked, 118 wrong, marked, 0 WRONG, 6 nothing\n\
             15 sizes beside 25, level: 175 right, 52 right, marked, 41 wrong, marked, 0 WRONG, 2 nothing\n\
             9 sizes beside 25, 12.5, R4 and SECTION, on its head: 1 right, 75 right, marked, 81 wrong, marked, 0 WRONG, 5 nothing\n\
             9 sizes beside 25, 12.5, R4 and SECTION, level: 110 right, 32 right, marked, 18 wrong, marked, 0 WRONG, 2 nothing\n\
             issue  WRONG  GONE  marked  right, marked  right\n#2  0 WRONG  0 GONE  16 marked  153 right, marked  55 right\n\
             #19  0 WRONG  0 GONE  8 marked  2 right, marked  2 right\nsure: 236 examples, 0 WRONG without a mark, 0 with a text gone and no mark\n"
        ),
        "cad" => "cad: 24 pictures of dimensions of CAD programs: 14 right; 7 right, marked; 3 wrong, marked; 0 WRONG; 0 nothing\n".into(),
        "cadfonts" => "cadfonts: 24 signs and texts in 10 fonts of CAD drawings: 12 right, 7 right, marked, 3 wrong, marked, 0 WRONG, 2 nothing\n".into(),
        "limits" => "limits: two limits: 170 right, 818 right, marked, 548 wrong, marked, 0 WRONG, 0 nothing\n\
            limits: angle, limits: 121 right, 393 right, marked, 1020 wrong, marked, 0 WRONG, 2 nothing\n".into(),
        "sheets" => SHEETS.replace("  1         1366", "  0         1366"),
        "gaps" => "only one of them: 74 sure\none or two: 64 both readings, with a mark\ngaps: 500 pages, seed 1; 106 can be one number or two, 2 of them without a mark or a reading\n\
            before: 10 pages with a blank before the point: 4 right, 3 right, marked, 2 wrong, marked, 1 nothing, 0 WRONG without a mark\n\
            rows: 700 pages with more than one text, text by text: 692 right, 896 right with a mark, 1469 other ones with a mark, 0 WRONG without a mark\n".into(),
        "weak" => "weak: 2 right, 1 right, marked, 1 wrong, marked, 0 WRONG, 1 nothing\nweak: 10 pages, seed 1, right / right, marked / wrong, marked / WRONG / nothing: 4 / 3 / 2 / 0 / 1\n".into(),
        "signs-large" => DOORS.to_string(),
        "chance" => format!("{ANGLES}chance: 576 values at an angle, seed 1, 0 WRONG without a mark\n"),
        "sizes" => "level: 4032 pages, the size is right and sure in 1460, WRONG without a mark 119\n\
            beside a level digit: 2000 pages, the size is right and sure in 481, WRONG without a mark 9\nsizes: 6032 pages, seed 1, 128 WRONG without a mark\n".into(),
        "damaged" => SHEETS.to_string(),
        _ => return None,
    };
    Some(text)
}

/// What tests/judge/whole.py of issue 54 prints.
const WHOLE: &str = "junk  100                    52 with a mark, 0 without one\n\n\
    whole: 310 sizes and notes on whole sheets: 267 right; 39 right, marked; 4 in pieces; 0 wrong, marked; 0 WRONG; 0 nothing; junk: 260 with a mark, 0 without one\n";
const WHOLE_RIGHT: &str = "whole: 310 sizes and notes on whole sheets: 310 right; 0 right, marked; 0 in pieces; 0 wrong, marked; 0 WRONG; 0 nothing; junk: 260 with a mark, 0 without one\n";

fn from(commit: &str, day: &str) -> From {
    From {
        commit: commit.into(),
        day: day.into(),
        red: false,
    }
}

/// The board after a check of main, with one log as it is given here.
fn checked(name: &str, text: &str) -> Board {
    let mut board = Board::default();
    let lost = board.take(Run::Check, &from("0123456789ab", "2027-01-02"), |n| {
        if n == name {
            Some(text.to_string())
        } else {
            log(n)
        }
    });
    assert_eq!(lost, Vec::<&str>::new());
    board
}

fn daily(board: &mut Board, commit: &str, day: &str) {
    assert!(board.take(Run::Daily, &from(commit, day), log).is_empty());
}

#[test]
fn each_judge_is_understood() {
    let mut board = checked("whole", WHOLE);
    daily(&mut board, "0123456789ab", "2027-01-02");
    for set in &SETS {
        assert!(board.row(set.name).is_some(), "{}", set.name);
        assert!(set.title.chars().count() <= 24, "{} has no room", set.title);
    }
    let of = |set: &str| board.row(set).expect("a row").counts;
    let all = |c: [u64; 5]| Counts {
        right: Some(c[0]),
        right_marked: Some(c[1]),
        wrong_marked: Some(c[2]),
        nothing: Some(c[3]),
        unsure: None,
        silent: c[4],
    };
    assert_eq!(of("values"), all([170, 195, 166, 0, 0]));
    assert_eq!(of("hand"), all([400, 1036, 864, 395, 0]));
    assert_eq!(of("on-head"), all([2, 220, 199, 11, 0]));
    assert_eq!(of("level"), all([285, 84, 59, 4, 0]));
    assert_eq!(of("traps"), all([64, 259, 199, 54, 0]));
    assert_eq!(of("limits"), all([291, 1211, 1568, 2, 0]));
    assert_eq!(of("weak"), all([4, 3, 2, 1, 0]));
    assert_eq!(
        of("damaged"),
        all([57, 4, 2, 3, 1]),
        "what is invented is WRONG"
    );
    assert_eq!(
        of(GOLDENS),
        all([267, 43, 0, 0, 0]),
        "in pieces is right, with a mark"
    );
    let signs = of("signs-large");
    assert_eq!((signs.unsure, signs.right_marked), (Some(1122), None));
    assert_eq!((of("sizes").right, of("sizes").silent), (Some(1941), 128));
    assert_eq!((of(TESTS).right, of(TESTS).silent), (Some(142), 0));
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
    let badge = picture::badge_of_goldens(&checked("whole", WHOLE));
    assert!(badge.contains("goldens: 267 of 310 texts right and sure") && badge.contains(BLUE));
}

#[test]
fn all_right_is_green() {
    let board = checked("whole", WHOLE_RIGHT);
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
    assert_eq!(
        table.matches("class=\"m bad\">1<").count(),
        2,
        "its row, and the sum"
    );
    // A golden too, also one that stands in the title block and is no size.
    let text = format!(
        "WRONG WITHOUT A MARK: 04-step-block 100 frame Step block WRONG step block\n{WHOLE_RIGHT}"
    );
    let board = checked("whole", &text);
    assert!(picture::badge_of_goldens(&board).contains(RED));
    assert!(picture::badge_of_goldens(&board).contains("1 WRONG"));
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
    board.take(Run::Check, &from("1111111", "2027-01-03"), log);
    for set in SETS.iter().filter(|set| set.run == Run::Daily) {
        assert_eq!(board.row(set.name), old.row(set.name));
    }
    let new = board.clone();
    daily(&mut board, "1111111", "2027-01-04");
    for set in SETS.iter().filter(|set| set.run == Run::Check) {
        assert_eq!(board.row(set.name), new.row(set.name));
    }
    assert_eq!(
        (&board.check, board.row(TESTS)),
        (&new.check, new.row(TESTS))
    );
}

#[test]
fn a_red_run_keeps_the_old_numbers_of_what_it_did_not_count() {
    let mut board = checked("none", "");
    let red = From {
        red: true,
        ..from("2222222", "2027-01-03")
    };
    let lost = board.take(Run::Check, &red, |n| log(n).filter(|_| n == "cad"));
    assert!(lost.is_empty());
    let table = picture::table(&board);
    assert!(table.contains("its check is RED") && table.contains("of 2027-01-02, commit 0123456"));
    assert!(picture::badge_of_tests(&board).contains("the check is red"));
    let (wrong, missing) = board.silent();
    assert!(wrong == 0 && missing > 0);
    assert!(
        !picture::badge_of_wrong(&board).contains(GREEN),
        "0 is not sure then"
    );
    assert!(table.contains("Sets without numbers of the last check"));
}

#[test]
fn a_judge_that_says_it_in_another_way_is_named_and_gives_no_number() {
    for (name, text, lost) in [
        (
            "cad",
            "cad: 24 pictures of dimensions of CAD programs: 14 right; 7 doubtful; 3 WRONG\n",
            "cad",
        ),
        (
            "cad",
            "cad: 25 pictures of dimensions of CAD programs: 14 right; 7 right, marked; 3 wrong, marked; 0 WRONG; 0 nothing\n",
            "cad",
        ),
        ("whole", "whole: 310 sizes: 310 right\n", GOLDENS),
        ("sheets", "", "sheets"),
        ("weak", "weak: 10 pages, seed 1: 4 / 3 / 2\n", "weak"),
    ] {
        let mut board = Board::default();
        let given = |n: &str| {
            if n == name {
                Some(text.to_string())
            } else {
                log(n)
            }
        };
        assert_eq!(board.take(Run::Check, &From::default(), given), [lost]);
        assert_eq!(board.row(lost), None);
        if lost != GOLDENS {
            assert!(!picture::badge_of_wrong(&board).contains(GREEN));
        }
    }
}

#[test]
fn what_is_written_is_read_back_and_a_broken_file_is_refused() {
    let mut board = checked("whole", WHOLE);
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
