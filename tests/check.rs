//! The tools of `check.sh` (examples/check): a test that did not run is never well, and the seconds stand where they belong.
//! Provenance: original code.

#[path = "../examples/again/mod.rs"]
mod again;
#[allow(dead_code)]
#[path = "../examples/each/mod.rs"]
mod each;
#[path = "../examples/spent/mod.rs"]
mod spent;
#[allow(dead_code)]
#[path = "../examples/check/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "../examples/check/times.rs"]
mod times;

use spent::Asked;

const BUILT: &str = r#"{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"drawread","doctest":true,"test":true},"profile":{"opt_level":"3","test":false},"filenames":["/a/lib.rlib"],"executable":null}
{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"drawread","doctest":true,"test":true},"profile":{"opt_level":"3","test":true},"filenames":["/a/drawread-1"],"executable":"/a/drawread-1"}
{"reason":"compiler-artifact","target":{"kind":["example"],"name":"ask","doctest":false,"test":false},"profile":{"opt_level":"3","test":false},"filenames":["/a/ask"],"executable":"/a/ask"}
{"reason":"compiler-artifact","target":{"kind":["test"],"name":"values","doctest":false,"test":true},"profile":{"opt_level":"3","test":true},"filenames":["/a/values-2"],"executable":"/a/values-2"}
{"reason":"build-finished","success":true}"#;

#[test]
fn each_program_with_tests_is_found_and_no_other() {
    let found = tests::programs(BUILT);
    let found: Vec<(&str, &str)> = found
        .iter()
        .map(|p| (p.name.as_str(), p.file.as_str()))
        .collect();
    assert_eq!(
        found,
        [("values", "/a/values-2"), ("drawread", "/a/drawread-1")]
    );
    assert_eq!(
        tests::names("a::b: test\nc: test\nd: benchmark\n\n2 tests\n"),
        ["a::b", "c"]
    );
}

#[test]
fn a_test_that_did_not_run_is_not_well() {
    let end = |words: &str| {
        format!("running 1 test\ntest result: ok. {words}; 0 measured; 9 filtered out\n")
    };
    assert!(tests::is_well(true, &end("1 passed; 0 failed; 0 ignored")));
    assert!(!tests::is_well(
        false,
        &end("1 passed; 0 failed; 0 ignored")
    ));
    assert!(!tests::is_well(true, &end("0 passed; 0 failed; 0 ignored")));
    assert!(!tests::is_well(true, &end("0 passed; 0 failed; 1 ignored")));
    assert!(!tests::is_well(true, ""));
}

#[test]
fn a_call_comes_out_of_its_line_as_it_went_in() {
    let one = Asked {
        step: "signs".to_string(),
        pack: "doors/font.pack".to_string(),
        how: "--level".to_string(),
        pages: 12,
        clock: 1.5,
        processor: 5.25,
    };
    assert_eq!(Asked::of(one.line().trim_end()), Some(one));
    assert_eq!(Asked::of("signs\tfont.pack"), None);
    let own = format!("{}/target/letters/a/b.pack", env!("CARGO_MANIFEST_DIR"));
    assert_eq!(spent::named(&own), "a/b.pack");
    assert_eq!(spent::named("/else/b.pack"), "/else/b.pack");
}

#[test]
fn an_answer_is_given_again_only_for_the_same_program_pages_and_options() {
    let folder = std::env::temp_dir().join(format!("drawread-again-{}", std::process::id()));
    let level = ["--level".to_string()];
    let all = [
        again::place(&folder, b"ask", "case a", b"", &[]),
        again::place(&folder, b"ask2", "case a", b"", &[]),
        again::place(&folder, b"ask", "case b", b"", &[]),
        again::place(&folder, b"ask", "case a", b"1", &[]),
        again::place(&folder, b"ask", "case a", b"", &level),
        // The same bytes, parted in another way.
        again::place(&folder, b"askcase", " a", b"", &[]),
    ];
    for (i, one) in all.iter().enumerate() {
        assert!(!all[..i].contains(one), "{i}");
    }
    assert_eq!(all[0], again::place(&folder, b"ask", "case a", b"", &[]));
    again::keep(&all[0], "said\n").expect("a folder for what was said");
    let said = std::fs::read_to_string(&all[0]);
    let files = std::fs::read_dir(all[0].parent().expect("its folder"));
    let files = files.expect("its folder").count();
    std::fs::remove_dir_all(&folder).expect("the folder goes");
    assert_eq!((said.ok().as_deref(), files), (Some("said\n"), 1));
}

#[test]
fn the_reader_and_the_judge_share_the_seconds_of_their_step() {
    // Decimal commas are what `time` writes under some languages.
    let signs = times::step("signs", "10 20,0 50,0 4,0\n").expect("a whole line");
    let lint = times::step("lint", "0 3.0 2.0 1.0").expect("a whole line");
    assert_eq!(times::step("broken", "10 20"), None);
    let call = |pack: &str, processor: f64| Asked {
        step: "signs".to_string(),
        pack: pack.to_string(),
        how: "read".to_string(),
        pages: 1,
        clock: 1.0,
        processor,
    };
    let said = times::tables(
        &[lint, signs],
        &[call("small", 10.0), call("big", 30.0)],
        &[("quick".to_string(), 0.1), ("slow".to_string(), 7.0)],
        4,
    );
    let rows: Vec<Vec<&str>> = said
        .lines()
        .map(|l| l.split('|').map(str::trim).collect())
        .collect();
    let at = |row: &[&str]| {
        let found = rows
            .iter()
            .position(|r| r.len() > 2 && r[1..r.len() - 1] == *row);
        found.unwrap_or_else(|| panic!("{row:?} is not in\n{said}"))
    };
    assert!(at(&["signs", "10", "20", "54", "40", "14"]) < at(&["lint", "0", "3", "3", "", ""]));
    assert!(
        at(&["big, read", "signs", "1", "1", "30"]) < at(&["small, read", "signs", "1", "1", "10"])
    );
    assert!(at(&["slow", "7.0"]) < at(&["quick", "0.1"]));
    assert!(
        said.contains(
            "30 s on the clock with 4 cores: they could have worked 120 s and did work 57 s, 48 %."
        ),
        "{said}"
    );
}
