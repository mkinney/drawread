//! The data of the board, `board.tsv`: a row for each set with its counts, and the run that they are from. A run puts in the rows of its
//! own sets and leaves all others as they are, so the daily run never touches what the check of main has counted, and the other way round.
//! Provenance: original code; the idea is the board.json of mkinney/drawing-to-part (tools/score/src/board.rs, Apache-2.0, ours).

use crate::counted::Counts;
use crate::judges::tests;
use crate::sets::{COMING, Read, Run, SETS, TESTS};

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

/// The steps whose logs have counts, as tests/judge/parts.py knows them (`parts.py counted`).
#[derive(Clone, Debug, Default)]
pub struct Steps {
    /// All that a whole run has: with a new one among them, or one that is gone, the table would be wrong without a word.
    pub all: Vec<String>,
    /// Those of this run: each has to have left its log.
    pub ran: Vec<String>,
}

impl Steps {
    /// Where the steps and the rows of the table do not fit together.
    fn off(&self, run: Run) -> Vec<String> {
        let sets = || SETS.iter().filter(move |set| set.run == run);
        let new = self
            .all
            .iter()
            .filter(|step| !sets().any(|s| s.log == **step));
        let new = new.map(|step| format!("the step {step} has no row in examples/board/sets.rs"));
        let gone =
            sets().filter(|s| !COMING.contains(&s.log) && !self.all.iter().any(|a| a == s.log));
        let gone = gone.map(|s| format!("{}: there is no step {} any more", s.name, s.log));
        new.chain(gone).collect()
    }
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

    /// Is this row of the last run of its kind?
    pub fn is_new(&self, row: &Row) -> bool {
        run_of(&row.set).is_some_and(|run| self.last(run) == Some(&row.from))
    }

    /// WRONG without a mark over the sets that the last run of the check has counted, and how many it has not. Only when that is none is it
    /// the sum of the check. That a set is missing whose judge is still to come is no gap, until it has been there.
    pub fn silent(&self) -> (u64, usize) {
        let (mut wrong, mut missing) = (0, 0);
        for set in SETS.iter().filter(|set| set.run == Run::Check) {
            match self.row(set.name) {
                Some(row) if self.is_new(row) => wrong += row.counts.silent,
                None if COMING.contains(&set.log) => {}
                _ => missing += 1,
            }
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

    /// Puts in what a run has counted. `log` gives the text of a log, None where that step left none: then the set keeps its old numbers,
    /// with the commit and the day that they are from. Says all that is not as it should be: a step without a row, a row without a step, a
    /// step that ran and left no log, and a log in which the counts of a set are not found.
    pub fn take(
        &mut self,
        run: Run,
        from: &From,
        steps: &Steps,
        log: impl Fn(&str) -> Option<String>,
    ) -> Vec<String> {
        match run {
            Run::Check => self.check = Some(from.clone()),
            Run::Daily => self.daily = Some(from.clone()),
        }
        let mut off = steps.off(run);
        let mut put = |name: &str, file: &str, read: Read| {
            let Some(text) = log(file) else {
                if steps.ran.iter().any(|step| step == file) {
                    off.push(format!("{name}: {file}.log is not there"));
                }
                return;
            };
            let Some(counts) = read(&text) else {
                off.push(format!("{name}: its counts are not found in {file}.log"));
                return;
            };
            self.rows.retain(|row| row.set != name);
            self.rows.push(Row {
                set: name.to_string(),
                from: from.clone(),
                counts,
            });
        };
        for set in SETS.iter().filter(|set| set.run == run) {
            put(set.name, set.log, set.read);
        }
        if run == Run::Check {
            put(TESTS, "tests", tests);
        }
        off
    }
}
