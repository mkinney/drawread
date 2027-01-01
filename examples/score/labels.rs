//! What the shapes of the cases say: two lists of labels, each made by somebody who did not see the other. Where they differ
//! there is no answer, and so no test.
//! Provenance: original code.

use super::judge::same_sign;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Labels that say that there is none.
const OPEN: [&str; 2] = ["unsure", "other"];

/// A table with a head, its columns between tabs. Lines that begin with `#` are no part of it.
pub struct Table {
    head: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    pub fn of(text: &str) -> Self {
        let cells = |line: &str| line.split('\t').map(str::to_string).collect::<Vec<_>>();
        let mut lines = text.lines().filter(|l| !l.starts_with('#')).map(cells);
        Self {
            head: lines.next().unwrap_or_default(),
            rows: lines.collect(),
        }
    }

    pub fn has(&self, column: &str) -> bool {
        self.head.iter().any(|h| h == column)
    }

    /// The cells of these columns, row by row.
    pub fn columns<const N: usize>(&self, names: [&str; N]) -> Result<Vec<[&str; N]>, String> {
        let mut at = [0; N];
        for (at, name) in at.iter_mut().zip(names) {
            let found = self.head.iter().position(|h| h == name);
            *at = found.ok_or(format!("there is no column {name}"))?;
        }
        if let Some(bad) = self.rows.iter().position(|r| r.len() != self.head.len()) {
            return Err(format!("row {} has not as many cells as the head", bad + 1));
        }
        Ok(self
            .rows
            .iter()
            .map(|r| at.map(|i| r[i].as_str()))
            .collect())
    }
}

pub fn table(file: &Path) -> Result<Table, String> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let text = std::fs::read_to_string(file).map_err(|e| format!("{name}: {e}"))?;
    Ok(Table::of(&text))
}

/// The files of one reader: `labels-a.tsv`, `labels-a-2.tsv` and so on.
pub fn files(folder: &Path, reader: &str) -> Result<Vec<PathBuf>, String> {
    let all = std::fs::read_dir(folder).map_err(|e| format!("the folder: {e}"))?;
    let mut names: Vec<String> = all
        .filter_map(|f| f.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".tsv").map(str::to_string))
        .filter(|n| n.starts_with(reader))
        .collect();
    names.sort();
    let files = names.iter().map(|n| folder.join(format!("{n}.tsv")));
    Ok(files.collect())
}

/// {key: label} of one reader. A later file fills what an earlier one leaves open.
pub fn list(files: &[PathBuf]) -> Result<HashMap<String, String>, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    for file in files {
        let table = table(file)?;
        let rows = table.columns(["key", "label"]);
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        for [key, label] in rows.map_err(|e| format!("{name}: {e}"))? {
            let open = out.get(key).is_none_or(|l| OPEN.contains(&l.as_str()));
            if open {
                out.insert(key.to_string(), label.trim().to_string());
            }
        }
    }
    Ok(out)
}

/// The label of each shape that both readers gave; None where they differ, or one of them has none.
pub fn agreed<'a>(
    a: &'a HashMap<String, String>,
    b: &HashMap<String, String>,
) -> HashMap<&'a str, Option<&'a str>> {
    let plain = |label: &str| label.chars().map(same_sign).collect::<String>();
    let one = |(key, label): (&'a String, &'a String)| {
        let other = b.get(key).filter(|o| !OPEN.contains(&o.as_str()));
        let same = other.is_some_and(|o| plain(o) == plain(label));
        let label = Some(label.as_str()).filter(|l| same && !OPEN.contains(l));
        (key.as_str(), label)
    };
    a.iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_both_say_is_a_label() {
        let list = |pairs: &[(&str, &str)]| -> HashMap<String, String> {
            let own = pairs.iter().map(|(k, l)| (k.to_string(), l.to_string()));
            own.collect()
        };
        let a = list(&[
            ("1", "Ø"),
            ("2", "0"),
            ("3", "unsure"),
            ("4", "x"),
            ("5", "7"),
        ]);
        let b = list(&[("1", "φ"), ("2", "O"), ("3", "4"), ("4", "other")]);
        let both = agreed(&a, &b);
        assert_eq!(both["1"], Some("Ø"));
        assert!(["2", "3", "4", "5"].iter().all(|k| both[k].is_none()));
    }

    #[test]
    fn a_table_names_what_is_missing() {
        let table = Table::of("# a note\nkey\tlabel\n1\tØ\n");
        assert_eq!(table.columns(["label", "key"]), Ok(vec![["Ø", "1"]]));
        assert!(table.columns(["ink"]).is_err() && table.has("key"));
        assert!(Table::of("key\tlabel\n1\n").columns(["key"]).is_err());
    }
}
