//! What was read of a file as one line of JSON, with each place carried back to the page of the file.
//! Provenance: original code.

use crate::Done;
use crate::upright::at;
use pdf2sc_letters::doubt::named;
use pdf2sc_letters::read::Found;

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

/// Degrees against the clock, from -180 (not with it) to 180.
fn angle(degrees: f64) -> f64 {
    let a = degrees.rem_euclid(360.0);
    if a > 180.0 { a - 360.0 } else { a }
}

fn text(found: &Found, done: &Done) -> String {
    let value = found.claim.value();
    let area = value.area;
    // From points of the page that was read to its pixels, back to the pixels of the file, and to its points.
    let pixel = done.dpi / 72.0;
    let home = |x: f64, y: f64| -> [f64; 2] {
        let [i, j] = at(&done.back, [x * pixel - 0.5, y * pixel - 0.5]);
        [(i + 0.5) / pixel, (j + 0.5) / pixel]
    };
    let corners = [
        home(area.left, area.top),
        home(area.right, area.top),
        home(area.left, area.bottom),
        home(area.right, area.bottom),
    ];
    let least = |k: usize| corners.iter().map(|c| c[k]).fold(f64::MAX, f64::min);
    let most = |k: usize| corners.iter().map(|c| c[k]).fold(f64::MIN, f64::max);
    let upright = found.turned.to_radians().sin().abs() > 0.7;
    let height = match upright {
        true => area.right - area.left,
        false => area.bottom - area.top,
    };
    let turned = angle(found.turned + 90.0 * f64::from(done.quarters) - done.askew);
    let doubts = named(&found.claim);
    let doubts: Vec<String> = doubts.map(|d| quoted(&format!("{d:?}"))).collect();
    let alts = value.alts.iter();
    let alts: Vec<String> = alts
        .map(|a| format!("[{}, {}]", a.at, quoted(&a.letter.to_string())))
        .collect();
    let others = found.claim.others().iter();
    let others: Vec<String> = others.map(|o| quoted(&o.letters)).collect();
    format!(
        "{{\"letters\": {}, \"place\": [{:.2}, {:.2}, {:.2}, {:.2}], \"height\": {:.2}, \"angle\": {:.1}, \"sure\": {}, \"doubts\": [{}], \"signs\": [{}], \"texts\": [{}]}}",
        quoted(&value.letters),
        least(0),
        least(1),
        most(0),
        most(1),
        height,
        turned,
        found.claim.is_sure(),
        doubts.join(", "),
        alts.join(", "),
        others.join(", ")
    )
}

/// `number`: the page, from 1. `signs` of a text: what else one of its signs can be, as [which sign from 0, the sign];
/// `texts`: what else the whole text can be.
pub fn line(name: &str, number: usize, seconds: f64, done: &Done) -> String {
    let texts: Vec<String> = done.read.texts.iter().map(|t| text(t, done)).collect();
    format!(
        "{{\"file\": {}, \"page\": {}, \"refused\": null, \"width\": {:.2}, \"height\": {:.2}, \"dpi\": {:.1}, \"dpi_known\": {}, \"quarters\": {}, \"askew\": {:.2}, \"seconds\": {:.2}, \"left\": {}, \"texts\": [{}]}}",
        quoted(name),
        number,
        done.size[0],
        done.size[1],
        done.dpi,
        done.dpi_known,
        done.quarters,
        done.askew,
        seconds,
        done.read.left,
        texts.join(", ")
    )
}

pub fn refused(name: &str, number: usize, why: &str) -> String {
    format!(
        "{{\"file\": {}, \"page\": {}, \"refused\": {}, \"texts\": []}}",
        quoted(name),
        number,
        quoted(why)
    )
}
