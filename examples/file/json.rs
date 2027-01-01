//! What was read, as pieces of JSON. Provenance: original code.

use drawread::Text;

pub fn quoted(text: &str) -> String {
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

/// What else one sign can be: [which sign from 0, the sign].
pub fn alts(text: &Text) -> String {
    let one = |a: &drawread::Alt| format!("[{}, {}]", a.at, quoted(&a.letter.to_string()));
    text.alts.iter().map(one).collect::<Vec<_>>().join(", ")
}

/// What else the whole text can be.
pub fn others(text: &Text) -> String {
    let all = text.others.iter().map(|o| quoted(o));
    all.collect::<Vec<_>>().join(", ")
}

pub fn doubts(text: &Text) -> String {
    let all = text.doubts.iter().map(|d| quoted(&format!("{d:?}")));
    all.collect::<Vec<_>>().join(", ")
}
