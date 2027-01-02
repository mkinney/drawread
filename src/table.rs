//! The lists of the threads, drills and clearance holes that are usual on drawings, and the words, for `usual.rs`, `words.rs` and for programs that use this
//! crate. Each block of rows names its sources in its file: src/tables.
//! Provenance: original code. The numbers are facts of public standards and charts, in our own form.

const THREADS: &str = include_str!("tables/threads.tsv");
const DRILLS: &str = include_str!("tables/drills.tsv");
const CLEARANCES: &str = include_str!("tables/clearance.tsv");
const WORDS: &str = include_str!("tables/words.tsv");

/// A usual thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    /// `coarse` or `fine` for a metric thread, else `UNC`, `UNF`, `UNEF`, `UNS`, `NPT` or `ACME`.
    pub series: &'static str,
    /// As a drawing writes it: `M8`, `1/4`, `1-1/8`, and `10` for the number of a size.
    pub size: &'static str,
    /// The pitch in mm of a metric thread, and how many threads go on an inch for the others.
    pub pitch: f64,
    /// The outside, in mm or inches. None for a pipe thread: its size is that of the pipe.
    pub major: Option<f64>,
    /// The name of the tap drill and how wide it is, in mm or inches. None where no source of the list has one.
    pub drill: Option<(&'static str, f64)>,
    /// The other threads of the list that it becomes when one sign is taken for a look-alike: `M10` and `M16`.
    pub near: &'static str,
}

impl Thread {
    pub fn is_metric(&self) -> bool {
        matches!(self.series, "coarse" | "fine")
    }
}

/// A twist drill by its name: `#7`, `F`, `17/64` or `6.80`, which is in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drill {
    pub name: &'static str,
    /// `mm` or `in`.
    pub unit: &'static str,
    pub wide: f64,
}

/// How wide the hole is through which a screw goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clearance {
    /// As in `Thread`.
    pub size: &'static str,
    /// `mm` or `in`.
    pub unit: &'static str,
    /// The fine row of the metric standard, and the close fit of the inch chart.
    pub close: f64,
    /// Only the metric standard has one.
    pub medium: Option<f64>,
    /// The coarse row of the metric standard, and the free fit of the inch chart.
    pub free: f64,
}

/// A word or a short form that stands on drawings, in capitals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Word {
    pub word: &'static str,
    /// Other true words that one look-alike makes of it, with a blank between two: `PIT` of `FIT`. They are no misreadings.
    pub near: &'static str,
}

impl Word {
    pub fn others(&self) -> impl Iterator<Item = &'static str> {
        self.near.split(' ').filter(|w| !w.is_empty())
    }
}

/// Above and between the rows stand remarks: a `#` alone or with a blank behind it. `#7` is a drill.
fn is_row(line: &&str) -> bool {
    *line != "#" && !line.starts_with("# ")
}

/// The rows of a table with `N` columns. A test holds that no row is broken, so none is left out here.
fn rows<const N: usize>(table: &'static str) -> impl Iterator<Item = [&'static str; N]> {
    let lines = table.lines().filter(is_row).skip(1);
    lines.filter_map(|l| l.split('\t').collect::<Vec<_>>().try_into().ok())
}

pub fn threads() -> impl Iterator<Item = Thread> {
    rows(THREADS).filter_map(|[series, size, pitch, major, drill, wide, near]| {
        Some(Thread {
            series,
            size,
            pitch: pitch.parse().ok()?,
            major: major.parse().ok(),
            drill: wide.parse().ok().map(|wide| (drill, wide)),
            near: if near == "-" { "" } else { near },
        })
    })
}

pub fn drills() -> impl Iterator<Item = Drill> {
    rows(DRILLS).filter_map(|[name, unit, wide]| {
        let wide = wide.parse().ok()?;
        Some(Drill { name, unit, wide })
    })
}

pub fn clearances() -> impl Iterator<Item = Clearance> {
    rows(CLEARANCES).filter_map(|[size, unit, close, medium, free]| {
        Some(Clearance {
            size,
            unit,
            close: close.parse().ok()?,
            medium: medium.parse().ok(),
            free: free.parse().ok()?,
        })
    })
}

pub fn words() -> impl Iterator<Item = Word> {
    rows(WORDS).map(|[word, _, near]| Word {
        word,
        near: if near == "-" { "" } else { near },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(table: &str) -> usize {
        table.lines().filter(is_row).count() - 1
    }

    #[test]
    fn no_row_is_broken() {
        assert_eq!(threads().count(), written(THREADS));
        assert_eq!(drills().count(), written(DRILLS));
        assert_eq!(clearances().count(), written(CLEARANCES));
        assert_eq!(words().count(), written(WORDS));
        assert_eq!(threads().filter(Thread::is_metric).count(), 96);
        let numbers = drills().filter(|d| d.name.starts_with('#'));
        assert_eq!(numbers.count(), 80);
    }

    /// A drill is wider than the core of a full thread and narrower than its outside, whatever list it came from.
    #[test]
    fn each_drill_fits_its_thread() {
        for t in threads() {
            let (Some(major), Some((name, wide))) = (t.major, t.drill) else {
                continue;
            };
            let pitch = if t.is_metric() {
                t.pitch
            } else {
                1.0 / t.pitch
            };
            // The depth of the basic thread of CS24-43, on both sides.
            let core = major - 1.299_038 * pitch;
            assert!(core < wide && wide < major, "{t:?}");
            let known = drills().find(|d| d.name == name);
            assert!(known.is_none_or(|d| (d.wide - wide).abs() < 1e-4), "{t:?}");
        }
    }

    #[test]
    fn a_looser_hole_is_wider() {
        for c in clearances() {
            let medium = c.medium.unwrap_or((c.close + c.free) / 2.0);
            assert!(c.close < medium && medium < c.free, "{c:?}");
            let thread = threads().find(|t| t.size == c.size);
            let major = thread.and_then(|t| t.major);
            assert!(major.is_none_or(|m| m < c.close), "{c:?}");
        }
    }
}
