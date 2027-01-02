//! The data of the board, `board.tsv`: a row for each set with its counts, and the run that they are from. A run puts in the rows of its
//! own sets and leaves all others as they are, so the daily run never touches what the check of main has counted, and the other way round.
//! Provenance: original code; the idea is the board.json of mkinney/drawing-to-part (tools/score/src/board.rs, Apache-2.0, ours).

use crate::counted::{Counts, tests};
use crate::sets::{GOLDENS, Run, SETS, Set, TESTS};

const HEAD: &str = "set\trun\tcommit\tday\tred\tright\tright_marked\twrong_marked\tunsure\tnothing\twrong_without_a_mark";
const ABOUT: &str = "# Written by examples/board from the logs of a run, and by nobody else. An empty cell: the judge does not count that.\n\
                     # `tests` are the Rust tests: those that passed, and in the last cell those that failed.";

/// The run that a row is from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct From {
    /// Empty for a run by hand.
    pub commit: String,
    /// As 2027-01-02, in UTC.
    pub day: String,
    pub red: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub set: String,
    pub from: From,
    pub counts: Counts,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Board {
    /// The last run of each kind, whatever it has counted.
    pub check: Option<From>,
    pub daily: Option<From>,
    pub rows: Vec<Row>,
}

/// Which run a set belongs to.
fn run_of(set: &str) -> Option<Run> {
    if set == TESTS {
        return Some(Run::Check);
    }
    SETS.iter().find(|s| s.name == set).map(|s| s.run)
}

impl Board {
    pub fn row(&self, set: &str) -> Option<&Row> {
        self.rows.iter().find(|row| row.set == set)
    }

    pub fn last(&self, run: Run) -> Option<&From> {
        match run {
            Run::Check => self.check.as_ref(),
            Run::Daily => self.daily.as_ref(),
        }
    }

    /// WRONG without a mark over all sets of the check that are counted, and how many sets have no counts of its last run.
    /// Nobody judges the five whole sheets yet (#54): that they are missing is no gap until they have been there.
    pub fn silent(&self) -> (u64, usize) {
        let (mut wrong, mut missing) = (0, 0);
        for set in SETS.iter().filter(|set| set.run == Run::Check) {
            let row = self.row(set.name);
            wrong += row.map_or(0, |row| row.counts.silent);
            let old = row.is_some_and(|row| Some(&row.from) != self.check.as_ref());
            missing += usize::from(old || (row.is_none() && set.name != GOLDENS));
        }
        (wrong, missing)
    }

    pub fn of(text: &str) -> Result<Self, String> {
        let mut lines = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty());
        if lines.next() != Some(HEAD) {
            return Err("the head is another one".into());
        }
        let mut out = Self::default();
        for line in lines {
            let fault = || format!("this row cannot be read: {line}");
            let cells: Vec<&str> = line.split('\t').collect();
            let [set, run, commit, day, red, counts @ ..] = cells.as_slice() else {
                return Err(fault());
            };
            let from = From {
                commit: commit.to_string(),
                day: day.to_string(),
                red: *red == "red",
            };
            match *set {
                "last-check" => out.check = Some(from),
                "last-daily" => out.daily = Some(from),
                // A set that is no more.
                _ if run_of(set).is_none_or(|own| own.name() != *run) => {}
                _ => {
                    let cells = counts.iter().map(|cell| match *cell {
                        "" => Some(None),
                        n => n.parse::<u64>().ok().map(Some),
                    });
                    let cells: Vec<Option<u64>> = cells.collect::<Option<_>>().ok_or_else(fault)?;
                    let [
                        right,
                        right_marked,
                        wrong_marked,
                        unsure,
                        nothing,
                        Some(silent),
                    ] = cells[..]
                    else {
                        return Err(fault());
                    };
                    let counts = Counts {
                        right,
                        right_marked,
                        wrong_marked,
                        unsure,
                        nothing,
                        silent,
                    };
                    let set = set.to_string();
                    out.rows.push(Row { set, from, counts });
                }
            }
        }
        Ok(out)
    }

    pub fn written(&self) -> String {
        let line = |set: &str, run: Run, from: &From, counts: [Option<u64>; 6]| {
            let red = if from.red { "red" } else { "green" };
            let cells = counts.map(|n| n.map_or(String::new(), |n| n.to_string()));
            format!(
                "{set}\t{}\t{}\t{}\t{red}\t{}\n",
                run.name(),
                from.commit,
                from.day,
                cells.join("\t")
            )
        };
        let mut out = format!("{ABOUT}\n{HEAD}\n");
        for run in [Run::Check, Run::Daily] {
            if let Some(from) = self.last(run) {
                out += &line(&format!("last-{}", run.name()), run, from, [None; 6]);
            }
        }
        // Always in the same order, so that the same numbers are the same bytes.
        for name in SETS.iter().map(|set| set.name).chain([TESTS]) {
            if let (Some(row), Some(run)) = (self.row(name), run_of(name)) {
                let c = &row.counts;
                let counts = [
                    c.right,
                    c.right_marked,
                    c.wrong_marked,
                    c.unsure,
                    c.nothing,
                    Some(c.silent),
                ];
                out += &line(name, run, &row.from, counts);
            }
        }
        out
    }

    /// Puts in what a run has counted. `log` gives the text of a log, None where that step did not run: then the set keeps its old
    /// numbers, with the commit and the day that they are from. Says which sets have a log in which their counts are not found.
    pub fn take(
        &mut self,
        run: Run,
        from: &From,
        log: impl Fn(&str) -> Option<String>,
    ) -> Vec<&'static str> {
        match run {
            Run::Check => self.check = Some(from.clone()),
            Run::Daily => self.daily = Some(from.clone()),
        }
        let mut lost = Vec::new();
        let mut put = |name: &'static str, file: &str, read: fn(&str) -> Option<Counts>| {
            let Some(text) = log(file) else {
                return;
            };
            let Some(counts) = read(&text) else {
                lost.push(name);
                return;
            };
            self.rows.retain(|row| row.set != name);
            self.rows.push(Row {
                set: name.to_string(),
                from: from.clone(),
                counts,
            });
        };
        for Set {
            name, log, read, ..
        } in SETS.iter().filter(|set| set.run == run)
        {
            put(name, log, *read);
        }
        if run == Run::Check {
            put(TESTS, "tests", tests);
        }
        lost
    }
}
