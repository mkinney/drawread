//! The sets of the board: what each is called, and where its counts stand. docs/score.md says what is in them.
//! Provenance: original code.

use crate::counted::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    /// `./check.sh`, for each push to main.
    Check,
    /// `./check.sh --daily`.
    Daily,
}

impl Run {
    pub fn name(self) -> &'static str {
        match self {
            Run::Check => "check",
            Run::Daily => "daily",
        }
    }
}

pub struct Set {
    pub name: &'static str,
    /// What the table calls it: at most 24 letters have room.
    pub title: &'static str,
    pub run: Run,
    /// NAME.log in target/check.
    pub log: &'static str,
    pub read: fn(&str) -> Option<Counts>,
}

pub const GOLDENS: &str = "goldens";
/// The Rust tests are no set of texts: `right` has those that passed, `silent` those that failed.
pub const TESTS: &str = "tests";

const fn set(
    name: &'static str,
    title: &'static str,
    run: Run,
    log: &'static str,
    read: fn(&str) -> Option<Counts>,
) -> Set {
    Set {
        name,
        title,
        run,
        log,
        read,
    }
}

use Run::{Check, Daily};
pub const SETS: [Set; 22] = [
    set(GOLDENS, "Five whole sheets", Check, "whole", goldens),
    set("values", "Values, one by one", Check, "tests", |t| {
        summed(t, " values: ")
    }),
    set("turned", "Values at one angle", Check, "tests", |t| {
        summed(t, " values turned: ")
    }),
    set("hand", "Lettering by hand", Check, "tests", by_hand),
    set("cad", "Sizes of CAD programs", Check, "cad", |t| {
        summed(t, " pictures of dimensions of CAD programs: ")
    }),
    set(
        "cadfonts",
        "Fonts of CAD drawings",
        Check,
        "cadfonts",
        |t| summed(t, " fonts of CAD drawings: "),
    ),
    set("sheets", "Made-up sheets", Check, "sheets", sheets),
    set("rows", "Several texts on a page", Check, "gaps", |t| {
        each(t, "rows: ", "text by text: ")
    }),
    set("on-head", "Head down, beside text", Check, "signs", |t| {
        each(t, "", " beside 25, on its head: ").and_then(|a| {
            let more = each(t, "", " SECTION, on its head: ")?;
            Some(both(a, more))
        })
    }),
    set("level", "Level, beside text", Check, "signs", |t| {
        each(t, "", " beside 25, level: ").and_then(|a| {
            let more = each(t, "", " SECTION, level: ")?;
            Some(both(a, more))
        })
    }),
    set("traps", "6, 9 and their like", Check, "signs", |t| {
        by_angle(t, "traps: ")
    }),
    set("limits", "Degree sign or limit", Check, "limits", |t| {
        each(t, "limits: ", ": ")
    }),
    set("before", "Blank before a point", Check, "gaps", |t| {
        summed(t, " pages with a blank before the point: ")
    }),
    set("gaps", "Room at a point", Check, "gaps", gaps),
    set("alike", "Signs that look alike", Check, "signs", |t| {
        summed(t, " words: ")
    }),
    set("weak", "One weak stroke", Check, "weak", weak),
    set("sure", "Examples of the issues", Check, "signs", examples),
    set("signs", "Single signs", Check, "signs", signs),
    set(
        "signs-large",
        "Single signs, large set",
        Daily,
        "signs-large",
        signs,
    ),
    set("chance", "Values at each angle", Daily, "chance", |t| {
        by_angle(t, "chance: ")
    }),
    set("sizes", "Sizes with two limits", Daily, "sizes", sizes),
    set("damaged", "Damaged sheets", Daily, "damaged", sheets),
];
