//! A value as it stands on a sheet at another angle: its page turned against the clock, and what was read put back where it
//! would stand level, so that the same judge can judge it.
//! Provenance: original code.

use super::judge::{Said, Sides};
use drawread::{Page, Point, Reader, Text};

/// Degrees from one angle to the next, and how many angles there are beside level.
const STEP: usize = 5;
const ANGLES: usize = 360 / STEP - 1;

/// The angle of a value, never level. Its number in its pack decides (`own 17`), so a new value changes none of the others, and
/// 71 values in a row stand at all angles. A picture of its own has no number: the letters of its name are added up.
pub fn angle(picture: &str) -> usize {
    let (name, number) = picture.split_once(' ').unwrap_or((picture, ""));
    let letters: usize = name.bytes().map(usize::from).sum();
    STEP * (1 + (letters + number.parse::<usize>().unwrap_or(0)) % ANGLES)
}

pub struct Turn {
    cos: f64,
    sin: f64,
    /// The middle of the page, level and turned.
    from: Point,
    to: Point,
}

impl Turn {
    /// The quarters are exact.
    pub fn of(page: &Page, degrees: usize) -> Self {
        let (sin, cos) = match degrees % 360 {
            0 => (0.0, 1.0),
            90 => (1.0, 0.0),
            180 => (0.0, -1.0),
            270 => (-1.0, 0.0),
            d => (d as f64).to_radians().sin_cos(),
        };
        let (w, h) = (page.width / 2.0, page.height / 2.0);
        let (c, s) = (cos.abs(), sin.abs());
        Self {
            cos,
            sin,
            from: [w, h],
            to: [w * c + h * s, w * s + h * c],
        }
    }

    fn way(&self, x: f64, y: f64) -> Point {
        [x * self.cos + y * self.sin, y * self.cos - x * self.sin]
    }

    /// To thousandths of a point, so that the last digit of a sine changes nothing on another machine.
    fn point(&self, p: Point) -> Point {
        let turned = self.way(p[0] - self.from[0], p[1] - self.from[1]);
        [0, 1].map(|i| ((turned[i] + self.to[i]) * 1000.0).round() / 1000.0)
    }

    fn back(&self, p: Point) -> Point {
        let (x, y) = (p[0] - self.to[0], p[1] - self.to[1]);
        let level = [x * self.cos - y * self.sin, y * self.cos + x * self.sin];
        [level[0] + self.from[0], level[1] + self.from[1]]
    }

    pub fn page(&self, mut page: Page) -> Page {
        [page.width, page.height] = self.to.map(|half| 2.0 * half);
        let strokes = page.strokes.iter_mut().flat_map(|s| &mut s.points);
        let fills = page.fills.iter_mut().flat_map(|f| &mut f.rings).flatten();
        for p in strokes.chain(fills) {
            *p = self.point(*p);
        }
        for picture in &mut page.pictures {
            let [a, b, c, d, e, f] = picture.to_page;
            let ([a, b], [c, d], [e, f]) = (self.way(a, b), self.way(c, d), self.point([e, f]));
            picture.to_page = [a, b, c, d, e, f];
        }
        page
    }

    /// What the reader says about the turned page. Of each text only its middle is kept, and the judge asks for no more: the box
    /// around a slanted text says nothing else about the level one.
    pub fn said(&self, reader: &Reader, page: &Page, room: f64) -> Said {
        let Ok(answer) = reader.read(page) else {
            return Said::default();
        };
        let sure = answer.texts.iter().all(Text::is_sure);
        let one = |t: Text| -> (Sides, String) {
            let a = t.area;
            let middle = self.back([(a.left + a.right) / 2.0, (a.top + a.bottom) / 2.0]);
            let [x, y] = middle.map(|x| ((x - room) * 100.0).round());
            ([x, y, x, y], t.letters.replace(['\t', '\n'], " "))
        };
        let mut texts: Vec<_> = answer.texts.into_iter().map(one).collect();
        texts.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        Said { sure, texts }
    }
}

#[test]
fn a_page_turns_against_the_clock_and_back() {
    let stroke = drawread::Stroke {
        points: vec![[1.0, 5.0], [9.0, 5.0]],
        pen: 1.0,
    };
    let page = Page {
        width: 20.0,
        height: 10.0,
        strokes: vec![stroke],
        ..Page::default()
    };
    let turned = Turn::of(&page, 90).page(page.clone());
    assert_eq!((turned.width, turned.height), (10.0, 20.0));
    // It is read from the right of the sheet: what began at the left begins at the bottom.
    assert_eq!(turned.strokes[0].points, [[5.0, 19.0], [5.0, 11.0]]);
    for degrees in 0..360 {
        let turn = Turn::of(&page, degrees);
        let [x, y] = turn.back(turn.page(page.clone()).strokes[0].points[0]);
        assert!((x - 1.0).abs() < 0.002 && (y - 5.0).abs() < 0.002);
    }
}

#[test]
fn all_angles_come_up() {
    let some = (1..=ANGLES).map(|n| angle(&format!("own {n}")));
    let some: std::collections::BTreeSet<usize> = some.collect();
    assert!(some.len() == ANGLES && !some.contains(&0) && !some.contains(&360));
}
