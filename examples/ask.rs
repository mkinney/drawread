//! Reads the pages of a pack and prints what the crate says, one line of JSON for each page: for the tests and judges in Python,
//! which share no code with the reader.
//!
//!     cargo run --release --example ask -- <file.pack> [--way both|net|map|zones] [--numbers <folder>] [--level]
//!
//! The pictures of the pack are in `<file.pack>.bin`. `--way` and `--numbers` need the feature `inside`: one witness alone, or
//! `letters.bin` and `examples.bin` of another teaching. So does `--level`: no row that stands aslant is looked for.
//! `check.sh` sets a folder in which it leaves what it spent (`spent/mod.rs`) and what it said (`again/mod.rs`).
//! Provenance: original code.

#[path = "again/mod.rs"]
mod again;
#[path = "each/mod.rs"]
mod each;
#[path = "file/json.rs"]
mod json;
#[path = "pack/mod.rs"]
mod pack;
#[path = "spent/mod.rs"]
mod spent;

use drawread::{Answer, Margin, Page, Reader, Refusal, Text};
use json::quoted;
use std::io::Write;

fn text(text: &Text) -> String {
    let area = text.area;
    let margin = match text.margin {
        Margin::Only => "only",
        Margin::Clear => "clear",
        Margin::Narrow => "narrow",
    };
    format!(
        "{{\"letters\": {}, \"area\": [{:.2}, {:.2}, {:.2}, {:.2}], \"turn\": {:.0}, \"named\": {}, \"margin\": \"{}\", \"alts\": [{}], \"others\": [{}], \"doubts\": [{}]}}",
        quoted(&text.letters),
        area.left,
        area.top,
        area.right,
        area.bottom,
        text.angle,
        text.named,
        margin,
        json::alts(text),
        json::others(text),
        json::doubts(text)
    )
}

#[cfg(feature = "inside")]
fn answer(reader: &Reader, page: &Page, level: bool) -> Result<Answer, Refusal> {
    match level {
        true => reader.read_level(page),
        false => reader.read(page),
    }
}

#[cfg(not(feature = "inside"))]
fn answer(reader: &Reader, page: &Page, _: bool) -> Result<Answer, Refusal> {
    reader.read(page)
}

fn line(reader: &Reader, case: &pack::Case, level: bool) -> String {
    let name = quoted(&case.name);
    match answer(reader, &case.page, level) {
        Ok(answer) => {
            let texts: Vec<String> = answer.texts.iter().map(text).collect();
            format!(
                "{{\"name\": {name}, \"refused\": null, \"left\": {}, \"texts\": [{}]}}",
                answer.left,
                texts.join(", ")
            )
        }
        Err(why) => {
            format!("{{\"name\": {name}, \"refused\": \"{why:?}\", \"left\": 0, \"texts\": []}}")
        }
    }
}

#[cfg(feature = "inside")]
fn reader(option: impl Fn(&str) -> Option<String>) -> Result<Reader, String> {
    use drawread::inside::{judge::Way, kept::Kept, net::Net};
    let way = match option("--way").as_deref() {
        None | Some("both") => Way::Both,
        Some("net") => Way::Net,
        Some("map") => Way::Map,
        Some("zones") => Way::Zones,
        Some(other) => return Err(format!("no way {other}")),
    };
    let folder = option("--numbers").unwrap_or(format!("{}/src", env!("CARGO_MANIFEST_DIR")));
    let file = |name: &str| {
        let path = std::path::Path::new(&folder).join(name);
        std::fs::read(path).map_err(|e| format!("{name}: {e}"))
    };
    let net = Net::from_bytes(&file("letters.bin")?).ok_or("letters.bin is broken")?;
    let kept = Kept::from_bytes(&file("examples.bin")?).ok_or("examples.bin is broken")?;
    Ok(Reader::with(net, kept, way))
}

#[cfg(not(feature = "inside"))]
fn reader(_: impl Fn(&str) -> Option<String>) -> Result<Reader, String> {
    Err("--way and --numbers need --features inside".to_string())
}

/// The pages of a pack, each as a line.
fn said(args: &[String], pack: &str, words: &str, pixels: &[u8]) -> Result<String, String> {
    let option = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.get(at + 1).cloned()
    };
    let own = option("--numbers").is_none() && option("--way").is_none_or(|w| w == "both");
    let reader = match own {
        true => Reader::new().ok_or("the numbers of this crate are broken")?,
        false => reader(option)?,
    };
    let cases = pack::read(words, pixels).map_err(|e| format!("{pack}: line {} is broken", e.0))?;
    let level = args.iter().any(|a| a == "--level");
    if level && !cfg!(feature = "inside") {
        return Err("--level needs --features inside".to_string());
    }
    let lines = each::each(&cases, |case| line(&reader, case, level) + "\n")?;
    Ok(lines.concat())
}

fn main() -> Result<(), String> {
    let since = std::time::Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pack = args
        .first()
        .ok_or("ask <file.pack> [--way both|net|map|zones] [--numbers <folder>] [--level]")?;
    let words = std::fs::read_to_string(pack).map_err(|e| format!("{pack}: {e}"))?;
    let pixels = std::fs::read(format!("{pack}.bin")).unwrap_or_default();
    // Numbers in a folder can change between two calls, and the sum does not see them.
    let folder = spent::folder().filter(|_| !args.iter().any(|a| a == "--numbers"));
    let place = match folder {
        Some(folder) => {
            let own = std::env::current_exe().and_then(std::fs::read);
            let own = own.map_err(|e| format!("the program itself: {e}"))?;
            Some(again::place(&folder, &own, &words, &pixels, &args[1..]))
        }
        None => None,
    };
    let kept = place.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
    let again = kept.is_some();
    let said = match kept {
        Some(said) => said,
        None => said(&args, pack, &words, &pixels)?,
    };
    if let (Some(place), false) = (&place, again) {
        again::keep(place, &said)?;
    }
    // Not `print!`: it would stop with a panic when nobody listens any more.
    std::io::stdout()
        .write_all(said.as_bytes())
        .map_err(|e| e.to_string())?;
    spent::note(pack, &args[1..], again, said.lines().count(), since)
}
