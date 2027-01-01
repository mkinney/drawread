//! What was read of a file, for a person as a table and for a program as one line of JSON. Each place is carried back to the
//! page of the file.
//! Provenance: original code.

use crate::Done;
use crate::json::{alts, doubts, others, quoted};
use crate::upright::at;
use drawread::{Margin, Text};
use std::fmt::Write;

/// Degrees against the clock, from -180 (not with it) to 180.
fn level(degrees: f64) -> f64 {
    let a = degrees.rem_euclid(360.0);
    if a > 180.0 { a - 360.0 } else { a }
}

/// A text with its place on the page of the file.
struct Placed<'a> {
    text: &'a Text,
    /// Left, top, right, bottom in points.
    place: [f64; 4],
    height: f64,
    angle: f64,
}

fn placed<'a>(text: &'a Text, done: &Done) -> Placed<'a> {
    let area = text.area;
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
    let upright = text.angle.to_radians().sin().abs() > 0.7;
    Placed {
        text,
        place: [least(0), least(1), most(0), most(1)],
        height: match upright {
            true => area.right - area.left,
            false => area.bottom - area.top,
        },
        angle: level(text.angle + 90.0 * f64::from(done.quarters) - done.askew),
    }
}

fn of_text(one: &Placed) -> String {
    let [left, top, right, bottom] = one.place;
    format!(
        "{{\"letters\": {}, \"place\": [{left:.2}, {top:.2}, {right:.2}, {bottom:.2}], \"height\": {:.2}, \"angle\": {:.1}, \"sure\": {}, \"doubts\": [{}], \"signs\": [{}], \"texts\": [{}]}}",
        quoted(&one.text.letters),
        one.height,
        one.angle,
        one.text.is_sure(),
        doubts(one.text),
        alts(one.text),
        others(one.text)
    )
}

/// `signs` of a text: what else one of its signs can be, as [which sign from 0, the sign]; `texts`: what else the whole text
/// can be.
pub fn line(name: &str, done: &Done) -> String {
    let texts = done.answer.texts.iter().map(|t| of_text(&placed(t, done)));
    format!(
        "{{\"file\": {}, \"refused\": null, \"width\": {:.2}, \"height\": {:.2}, \"dpi\": {:.1}, \"dpi_known\": {}, \"quarters\": {}, \"askew\": {:.2}, \"left\": {}, \"texts\": [{}]}}",
        quoted(name),
        done.size[0],
        done.size[1],
        done.dpi,
        done.dpi_known,
        done.quarters,
        done.askew,
        done.answer.left,
        texts.collect::<Vec<_>>().join(", ")
    )
}

pub fn refused(name: &str, why: &str) -> String {
    format!(
        "{{\"file\": {}, \"refused\": {}, \"texts\": []}}",
        quoted(name),
        quoted(why)
    )
}

/// A line for each text, from the top of the page down.
pub fn table(done: &Done) -> String {
    let mut all: Vec<Placed> = done.answer.texts.iter().map(|t| placed(t, done)).collect();
    all.sort_by(|a, b| a.place[1].total_cmp(&b.place[1]));
    let mut out = String::from("  left     top  angle  text\n");
    for one in &all {
        let text = one.text;
        let _ = write!(
            out,
            "{:6.1}  {:6.1}  {:5.0}  {}",
            one.place[0], one.place[1], one.angle, text.letters
        );
        if !text.is_sure() {
            let narrow = (text.margin == Margin::Narrow).then(|| "Narrow".to_string());
            let doubts = text.doubts.iter().map(|d| format!("{d:?}"));
            let all: Vec<String> = narrow.into_iter().chain(doubts).collect();
            let _ = write!(out, "   ? {}", all.join(", "));
            if !text.others.is_empty() {
                let _ = write!(out, "   or {}", text.others.join(" or "));
            }
        }
        out.push('\n');
    }
    let sure = all.iter().filter(|one| one.text.is_sure()).count();
    let _ = write!(
        out,
        "{} texts, {sure} of them sure. Places are points from the top left corner; ? is a doubt.",
        all.len()
    );
    out
}
