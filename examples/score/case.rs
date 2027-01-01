//! A case: the exact ink of one value, as one line of a table, and what the reader says about it alone.
//!
//! The ink: each sign begins with `F` (filled) or `S` and the width of its pen; then the corners of its outlines or strokes as
//! `across,down`, and `/` before the next outline. All numbers are hundredths of a point.
//! Provenance: original code.

use super::judge::Said;
use drawread::{Fill, Page, Reader, Stroke, Text};

/// Points: room around the value.
pub const ROOM: f64 = 20.0;
/// A case is small: one that is longer is no case.
const MOST: usize = 2_000_000;

fn number(s: &str) -> Result<f64, String> {
    // Never the word itself: what is scored can be private.
    let n: f64 = s.parse().map_err(|_| "a number is none")?;
    Ok(n / 100.0)
}

/// The page that a case is, from its cells `cap`, `wide`, `high` and `ink`.
pub fn page(cap: &str, wide: &str, high: &str, ink: &str) -> Result<Page, String> {
    if ink.len() > MOST {
        return Err("the case is too long".into());
    }
    let mut page = Page {
        width: number(wide)? + 2.0 * ROOM,
        height: number(high)? + 2.0 * ROOM,
        cap: Some(number(cap)?),
        ..Page::default()
    };
    let mut lines: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut pen: Option<f64> = None;
    let mut put = |lines: &mut Vec<Vec<[f64; 2]>>, pen: Option<f64>| match pen {
        Some(pen) => page
            .strokes
            .extend(lines.drain(..).map(|points| Stroke { points, pen })),
        None if lines.is_empty() => {}
        None => page.fills.push(Fill {
            rings: std::mem::take(lines),
        }),
    };
    for word in ink.split(' ') {
        if word == "F" || word.starts_with('S') {
            put(&mut lines, pen);
            pen = word.strip_prefix('S').map(number).transpose()?;
            lines.push(Vec::new());
        } else if word == "/" {
            lines.push(Vec::new());
        } else {
            let (x, y) = word.split_once(',').ok_or("the ink is broken")?;
            let last = lines.last_mut().ok_or("the ink is broken")?;
            last.push([number(x)? + ROOM, number(y)? + ROOM]);
        }
    }
    put(&mut lines, pen);
    Ok(page)
}

/// What the reader says about a page: whether all of it is sure, and its texts from the left. Places are hundredths of a point,
/// without the `room` around the value.
pub fn said(reader: &Reader, page: &Page, room: f64) -> Said {
    let Ok(answer) = reader.read(page) else {
        return Said::default();
    };
    let sure = answer.texts.iter().all(Text::is_sure);
    let mut texts = answer.texts;
    texts.sort_by(|a, b| a.area.left.total_cmp(&b.area.left));
    let one = |t: Text| {
        let a = t.area;
        let sides = [a.left, a.top, a.right, a.bottom].map(|x| ((x - room) * 100.0).round());
        (sides, t.letters.replace(['\t', '\n'], " "))
    };
    Said {
        sure,
        texts: texts.into_iter().map(one).collect(),
    }
}
