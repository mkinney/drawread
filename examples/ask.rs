//! Reads the pages of a pack and prints what the slice hands on, one line of JSON for each page: for the tests and judges
//! in Python, which share no code with the reader.
//!
//!     cargo run --release --example ask -- <file.pack> [--way both|net|map|zones] [--numbers <folder>]
//!
//! The pictures of the pack are in `<file.pack>.bin`. `--numbers`: `letters.bin` and `examples.bin` of another teaching.
//! Provenance: original code.

use pdf2sc_letters::judge::Way;
use pdf2sc_letters::kept::Kept;
use pdf2sc_letters::net::Net;
use pdf2sc_letters::read::{Found, Reader};
use pdf2sc_sheet::Margin;
use std::io::Write;
use std::path::Path;

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 32 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out + "\""
}

fn text(found: &Found) -> String {
    let value = found.claim.value();
    let area = value.area;
    let margin = match found.claim.margin() {
        Margin::Only => "only",
        Margin::Clear => "clear",
        Margin::Narrow => "narrow",
    };
    let alts: Vec<String> = value
        .alts
        .iter()
        .map(|a| format!("[{}, {}]", a.at, quoted(&a.letter.to_string())))
        .collect();
    let others: Vec<String> = found
        .claim
        .others()
        .iter()
        .map(|o| quoted(&o.letters))
        .collect();
    let doubts: Vec<String> = found
        .claim
        .doubts()
        .iter()
        .map(|d| quoted(&format!("{:?}", d.what)))
        .collect();
    format!(
        "{{\"letters\": {}, \"area\": [{:.2}, {:.2}, {:.2}, {:.2}], \"turn\": {:.0}, \"named\": {}, \"margin\": \"{}\", \"alts\": [{}], \"others\": [{}], \"doubts\": [{}]}}",
        quoted(&value.letters),
        area.left,
        area.top,
        area.right,
        area.bottom,
        found.turned,
        found.named,
        margin,
        alts.join(", "),
        others.join(", "),
        doubts.join(", ")
    )
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pack = args
        .first()
        .ok_or("ask <file.pack> [--way both|net|map|zones] [--numbers <folder>]")?;
    let option = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
    };
    let way = match option("--way").map(String::as_str) {
        None | Some("both") => Way::Both,
        Some("net") => Way::Net,
        Some("map") => Way::Map,
        Some("zones") => Way::Zones,
        Some(other) => return Err(format!("no way {other}")),
    };
    let reader = match option("--numbers") {
        Some(folder) => {
            let file = |name: &str| {
                std::fs::read(Path::new(folder).join(name)).map_err(|e| format!("{name}: {e}"))
            };
            let net = Net::from_bytes(&file("letters.bin")?).ok_or("letters.bin is broken")?;
            let kept = Kept::from_bytes(&file("examples.bin")?).ok_or("examples.bin is broken")?;
            Reader::with(net, kept, way)
        }
        None => {
            let own = Reader::new().ok_or("the numbers of this crate are broken")?;
            own.on(way)
        }
    };
    let words = std::fs::read_to_string(pack).map_err(|e| format!("{pack}: {e}"))?;
    let pixels = std::fs::read(format!("{pack}.bin")).unwrap_or_default();
    let cases = pdf2sc_letters::pack::read(&words, &pixels)
        .map_err(|e| format!("{pack}: line {} is broken", e.0))?;
    let mut out = std::io::stdout().lock();
    for case in cases {
        let line = match reader.read(&case.page) {
            Ok(read) => {
                let texts: Vec<String> = read.texts.iter().map(text).collect();
                format!(
                    "{{\"name\": {}, \"refused\": null, \"left\": {}, \"texts\": [{}]}}",
                    quoted(&case.name),
                    read.left,
                    texts.join(", ")
                )
            }
            Err(why) => format!(
                "{{\"name\": {}, \"refused\": \"{why:?}\", \"left\": 0, \"texts\": []}}",
                quoted(&case.name)
            ),
        };
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    Ok(())
}
