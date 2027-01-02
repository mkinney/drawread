//! What `ask` has said already in this run of `check.sh`: two judges that ask the same program about the same pages with the same
//! options get the same bytes, and the pages are read once. `check.sh` empties the folder when it begins, so nothing comes from a run
//! before; and the name of a file is a sum of all that the answer follows from, so nothing comes from another program or pack.
//! Provenance: original code.

use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};

/// The folder within the one for the times.
const FOLDER: &str = "asked";

/// Two sums of 64 bits with another beginning each. Each part goes in with its length, so that none runs into the next one.
fn sum(parts: &[&[u8]]) -> String {
    let one = |begin: u8| {
        let mut sum = DefaultHasher::new();
        sum.write_u8(begin);
        for part in parts {
            sum.write_usize(part.len());
            sum.write(part);
        }
        sum.finish()
    };
    format!("{:016x}{:016x}", one(1), one(2))
}

/// Where the answer to this question is, or will be. `program`: its bytes, with the numbers of the reader in them.
pub fn place(
    folder: &Path,
    program: &[u8],
    words: &str,
    pixels: &[u8],
    options: &[String],
) -> PathBuf {
    let options = options.join("\n");
    let parts = [program, words.as_bytes(), pixels, options.as_bytes()];
    folder.join(FOLDER).join(sum(&parts) + ".jsonl")
}

/// Keeps an answer. It gets its name when it is whole: who asks at the same time finds all of it or nothing.
pub fn keep(place: &Path, said: &str) -> Result<(), String> {
    let part = place.with_extension(std::process::id().to_string());
    let put = || {
        std::fs::create_dir_all(place.parent().unwrap_or(Path::new(".")))?;
        std::fs::write(&part, said)?;
        std::fs::rename(&part, place)
    };
    put().map_err(|e| format!("{}: {e}", place.display()))
}
