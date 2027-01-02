//! The sets of the board: what each is called, and where its counts stand. docs/score.md says what is in them.
//! Provenance: original code.

use crate::counted::{Counts, summed};
use crate::judges::*;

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

pub type Read = fn(&str) -> Option<Counts>;

pub struct Set {
    pub name: &'static str,
    /// What the table calls it: at most 24 letters have room.
    pub title: &'static str,
    pub run: Run,
    /// NAME.log in target/check: the step that counts it.
    pub log: &'static str,
    pub read: Read,
}

pub const GOLDENS: &str = "goldens";
/// The title blocks and frames of the same sheets.
pub const FRAMES: &str = "frames";
/// The Rust tests are no set of texts: `right` has those that passed, `silent` those that failed.
pub const TESTS: &str = "tests";

/// Steps whose judges are in open pull requests (#54, #57, #58, #68). Until check.sh has such a step, its sets may be missing; from then on
/// they have to be there as all others.
pub const COMING: [&str; 5] = ["whole", "lost", "usual", "shots", "screenshots"];

const fn check(name: &'static str, title: &'static str, log: &'static str, read: Read) -> Set {
    let run = Run::Check;
    Set {
        name,
        title,
        run,
        log,
        read,
    }
}

const fn daily(name: &'static str, title: &'static str, log: &'static str, read: Read) -> Set {
    let run = Run::Daily;
    Set {
        name,
        title,
        run,
        log,
        read,
    }
}

pub const SETS: [Set; 29] = [
    check(GOLDENS, "Five whole sheets", "whole", |t| {
        whole(t).map(|[sizes, _]| sizes)
    }),
    check(FRAMES, "Their title blocks", "whole", |t| {
        whole(t).map(|[_, frames]| frames)
    }),
    check("values", "Values, one by one", "tests", |t| {
        summed(t, " values: ")
    }),
    check("turned", "Values at one angle", "tests", |t| {
        summed(t, " values turned: ")
    }),
    check("hand", "Lettering by hand", "tests", by_hand),
    check("cad", "Sizes of CAD programs", "cad", |t| {
        summed(t, " pictures of dimensions of CAD programs: ")
    }),
    check("shots", "Screenshots", "shots", |t| {
        shots(t).map(|[whole, _]| whole)
    }),
    check("shots-cut", "Screenshots, cut off", "shots", |t| {
        shots(t).map(|[_, cut]| cut)
    }),
    check("cadfonts", "Fonts of CAD drawings", "cadfonts", |t| {
        summed(t, " fonts of CAD drawings: ")
    }),
    check("usual", "Threads and drills", "usual", usual),
    check("sheets", "Made-up sheets", "sheets", sheets),
    check("rows", "Several texts on a page", "gaps", |t| {
        summed(t, " pages with more than one text: ")
    }),
    check("on-head", "Head down, beside text", "signs", |t| {
        beside(t, ", on its head")
    }),
    check("level", "Level, beside text", "signs", |t| {
        beside(t, ", level")
    }),
    check("traps", "6, 9 and their like", "signs", |t| {
        by_angle(t, "traps: ")
    }),
    check("limits", "Degree sign or limit", "limits", limits),
    check("before", "Blank before a point", "gaps", |t| {
        summed(t, " pages with a blank before the point: ")
    }),
    check("gaps", "Room at a point", "gaps", gaps),
    check("alike", "Signs that look alike", "signs", |t| {
        summed(t, " words: ")
    }),
    check("lost", "Signs like lines", "lost", lost),
    check("weak", "One weak stroke", "weak", weak),
    check("sure", "Examples of the issues", "signs", examples),
    check("signs", "Single signs", "signs", signs),
    daily(
        "signs-large",
        "Single signs, large set",
        "signs-large",
        signs,
    ),
    daily("chance", "Values at each angle", "chance", |t| {
        by_angle(t, "chance: ")
    }),
    daily("sizes", "Sizes with two limits", "sizes", sizes),
    daily("damaged", "Damaged sheets", "damaged", sheets),
    daily(
        "screenshots",
        "Screenshots, large set",
        "screenshots",
        |t| shots(t).map(|[whole, _]| whole),
    ),
    daily("screenshots-cut", "The same, cut off", "screenshots", |t| {
        shots(t).map(|[_, cut]| cut)
    }),
];
