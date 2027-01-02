//! Letters whose only difference from another one is one weak stroke: an E with a pale middle bar is a C. Where a sign is sure, this
//! looks at the picture itself at each place where the one more stroke of such another letter would be. Ink too pale to be taken
//! for ink, and ink of a piece that was not put to the sign, counts there too. When a stroke shows, the sign is not sure and
//! the other letter is its first candidate. What is left of a broken stroke can stand as a point or a dash inside the letter:
//! then neither is sure. Nothing is made sure here.
//! Provenance: original code. A stroke shows where the line along it is darker than the two lines beside it, which is the textbook way
//! to find a ridge. Where the strokes would be was measured on the made-up letters of `tests/judge/weak.py`.

use crate::alike::doubtful;
use crate::frame::Span;
use crate::judge::Sign;
use crate::rows::Row;
use crate::seam::Point;
use crate::sheet::Sheet;

/// Parts of full ink: a stroke is so much darker than both of its sides, on the average of its length.
const SHOWS: f64 = 0.1;
/// The same for the head of a 7: the flag of a 1 and the sign before it come near to where it would be.
const FIRM: f64 = 0.2;
/// As dark as this it is no weak stroke, and the readers saw it: the slash in which many write a zero, the serif of an F, the arm of
/// an X before a 1.
const SEEN: f64 = 0.6;
/// So many times the spread of the mean of a line can be the grain of the paper.
const GRAIN: f64 = 2.0;
/// The lines beside a stroke are so far from its middle: this part of the height of the sign, and so many pixels.
const ASIDE: f64 = 0.06;
const PIXELS: f64 = 1.25;
/// A stroke is looked for at so many places between the two ends of its play.
const TRIES: usize = 7;
/// Letters that no point stands in, also where a font puts its point close: below a 7 or a T there is room for one.
const CLOSED: &str = "BCEFGLPR±+";

/// Where a stroke would be: from `a` to `b`, and the same moved by up to `play`. Across in widths of the box of the sign, down in
/// its heights.
struct Place {
    other: char,
    a: Point,
    b: Point,
    play: Point,
    /// Across in heights too: the box of a 1 has no width.
    slim: bool,
    /// The lines beside it are farther away, by this part of the height.
    steep: f64,
}

const fn place(other: char, a: Point, b: Point, play: Point) -> Place {
    Place {
        other,
        a,
        b,
        play,
        slim: false,
        steep: 0.0,
    }
}

const IN_C: [Place; 1] = [place('E', [0.4, 0.38], [0.85, 0.38], [0.0, 0.24])];
const IN_F: [Place; 2] = [
    place('E', [0.6, 0.9], [0.95, 0.9], [0.0, 0.1]),
    place('P', [0.85, 0.27], [0.85, 0.32], [0.2, 0.0]),
];
const IN_P: [Place; 4] = [
    place('R', [0.42, 0.6], [0.88, 0.97], [0.2, 0.0]),
    // The steep leg of Arimo and Routed Gothic, beside which the line above has the leg itself on one side.
    place('R', [0.6, 0.6], [0.8, 0.97], [0.2, 0.0]),
    // The leg of slanted lettering, as in Routed Gothic Italic, which stands upright.
    place('R', [0.55, 0.62], [0.55, 0.97], [0.2, 0.0]),
    place('R', [0.7, 0.85], [1.0, 0.85], [0.0, 0.1]),
];
const IN_RING: [Place; 2] = [
    // A narrow ring has no room beside a slash. It has room above and below its middle, through which the slash runs.
    Place {
        steep: 0.18,
        ..place('Ø', [0.4, 0.44], [0.6, 0.44], [0.0, 0.12])
    },
    place('8', [0.3, 0.42], [0.7, 0.42], [0.0, 0.16]),
];
const IN_THREE: [Place; 2] = [
    place('8', [-0.05, 0.3], [-0.05, 0.44], [0.2, 0.0]),
    place('8', [-0.05, 0.57], [-0.05, 0.7], [0.2, 0.0]),
];
const IN_NINE: [Place; 1] = [place('8', [-0.05, 0.57], [-0.05, 0.7], [0.2, 0.0])];
/// The two halves of the head of an I, which have to show both: where an L leans, its own stem stands in the right one.
const IN_L: [Place; 2] = [
    Place {
        slim: true,
        ..place('I', [-0.15, 0.0], [-0.03, 0.0], [0.0, 0.08])
    },
    place('I', [0.5, 0.0], [0.95, 0.0], [0.0, 0.08]),
];
const IN_PLUS: [Place; 1] = [place('±', [0.05, 1.1], [0.95, 1.1], [0.0, 0.5])];
const IN_BAR: [Place; 1] = [Place {
    slim: true,
    ..place('7', [-0.07, 0.0], [-0.01, 0.0], [0.0, 0.08])
}];

fn places(letter: char) -> &'static [Place] {
    match letter {
        'C' | 'c' => &IN_C,
        'F' => &IN_F,
        'P' | 'p' => &IN_P,
        '0' | 'O' | 'o' => &IN_RING,
        '3' => &IN_THREE,
        '9' => &IN_NINE,
        'L' => &IN_L,
        '+' => &IN_PLUS,
        '1' => &IN_BAR,
        _ => &[],
    }
}

/// What is seen around a sign.
struct Seen<'a> {
    /// The ink at a place of the row, from 0 to 1.
    dark: &'a dyn Fn(Point) -> f64,
    /// The place stands in another sign.
    foreign: &'a dyn Fn(Point) -> bool,
    /// How far two pixels are apart.
    step: f64,
}

/// How much darker the line from `a` to `b` is than the darker one of the two lines `aside` of it, less what the grain of the paper
/// can do.
fn ridge(seen: &Seen, a: Point, b: Point, aside: f64) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = dx.hypot(dy).max(f64::MIN_POSITIVE);
    let count = (long / seen.step).ceil().clamp(3.0, 60.0);
    // The mean of a line, and how far that can be off by the grain.
    let line = |off: f64| {
        let at = |i: usize| {
            let t = (i as f64 + 0.5) / count;
            let p = [
                a[0] + t * dx - off * dy / long,
                a[1] + t * dy + off * dx / long,
            ];
            // Beside the line the ink of another sign counts: without it the edge of that sign would be a stroke.
            let counts = off != 0.0 || !(seen.foreign)(p);
            if counts { (seen.dark)(p) } else { 0.0 }
        };
        let all = (0..count as usize).map(at);
        let (sum, squares) = all.fold((0.0, 0.0), |s, d| (s.0 + d, s.1 + d * d));
        let mean = sum / count;
        (
            mean,
            ((squares / count - mean * mean).max(0.0) / count).sqrt(),
        )
    };
    let (own, left, right) = (line(0.0).0, line(aside), line(-aside));
    own - left.0.max(right.0) - GRAIN * left.1.min(right.1)
}

/// The letter whose one more stroke shows best, where one shows.
fn other(letter: char, span: &Span, seen: &Seen) -> Option<char> {
    let (wide, high) = (span.wide(), span.high());
    let shows = |p: &Place| {
        let unit = if p.slim { high } else { wide };
        let aside = (ASIDE + p.steep) * high + PIXELS * seen.step;
        let at = |q: Point, t: f64| {
            [
                span.u0 + (q[0] + t * p.play[0]) * unit,
                span.v0 + (q[1] + t * p.play[1]) * high,
            ]
        };
        let tries = (0..TRIES).map(|i| i as f64 / (TRIES - 1) as f64);
        let much = tries.map(|t| ridge(seen, at(p.a, t), at(p.b, t), aside));
        (p.other, much.fold(0.0, f64::max))
    };
    let all = places(letter).iter().map(shows);
    let best = match letter {
        'L' => all.min_by(|a, b| a.1.total_cmp(&b.1)),
        _ => all.max_by(|a, b| a.1.total_cmp(&b.1)),
    };
    best.filter(|(c, much)| match c {
        '7' => (FIRM..SEEN).contains(much),
        'Ø' | 'P' => (SHOWS..SEEN).contains(much),
        _ => *much > SHOWS,
    })
    .map(|(c, _)| c)
}

/// Takes "sure" from each sign of the row at which the stroke of another letter shows.
pub fn weak(sheet: &Sheet, row: &Row, signs: &mut [Sign]) {
    let spans: Vec<Span> = row
        .signs
        .iter()
        .map(|which| sheet.span(which, &row.frame))
        .collect();
    // The box of each sign that is no small mark: what stands in it is no stroke of another sign, also where slanted letters reach
    // over each other.
    let taken: Vec<bool> = signs.iter().map(|s| !".,-'".contains(s.letter)).collect();
    for (i, ((sign, which), span)) in signs.iter_mut().zip(&row.signs).zip(&spans).enumerate() {
        if !sign.sure || places(sign.letter).is_empty() {
            continue;
        }
        let near = i.saturating_sub(1)..(i + 2).min(spans.len());
        let near: Vec<&Span> = near
            .filter(|j| *j != i && taken[*j])
            .map(|j| &spans[j])
            .collect();
        let foreign = |p: Point| {
            let holds = |s: &&&Span| (s.u0..s.u1).contains(&p[0]) && (s.v0..s.v1).contains(&p[1]);
            near.iter().any(|s| holds(&s))
        };
        // Strokes and filled shapes have no pale ink: the readers saw all there is.
        let raw = sheet.raw(which, &row.frame);
        let found = raw.and_then(|(dark, step)| {
            let seen = Seen {
                dark: &dark,
                foreign: &foreign,
                step,
            };
            other(sign.letter, span, &seen)
        });
        if let Some(letter) = found {
            doubtful(sign, letter);
        }
    }
    for i in 0..signs.len() {
        let middle = spans.get(i).map_or(0.0, |s| (s.u0 + s.u1) / 2.0);
        let holds = |j: usize| {
            let (Some(sign), Some(span)) = (signs.get(j), spans.get(j)) else {
                return false;
            };
            CLOSED.contains(sign.letter) && (span.u0..span.u1).contains(&middle)
        };
        if ".,-".contains(signs[i].letter) && (holds(i + 1) || i.checked_sub(1).is_some_and(holds))
        {
            signs[i].sure = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Span = Span {
        u0: 0.0,
        u1: 10.0,
        v0: 0.0,
        v1: 20.0,
    };

    fn shows(letter: char, dark: &dyn Fn(Point) -> f64) -> Option<char> {
        let (foreign, step) = (&|_: Point| false, 1.0);
        other(
            letter,
            &BOX,
            &Seen {
                dark,
                foreign,
                step,
            },
        )
    }

    /// What shows in a letter that is 10 wide and 20 high, with a line of this darkness from `a` to `b`, 2 wide.
    fn shown(letter: char, a: Point, b: Point, much: f64) -> Option<char> {
        let dark = |p: Point| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy);
            let t = t.clamp(0.0, 1.0);
            let away = (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy);
            if away <= 1.0 { much } else { 0.0 }
        };
        shows(letter, &dark)
    }

    #[test]
    fn a_pale_stroke_shows_which_letter_it_makes() {
        assert_eq!(shown('C', [1.0, 10.0], [8.0, 10.0], 0.3), Some('E'));
        assert_eq!(shown('F', [0.0, 19.0], [10.0, 19.0], 0.3), Some('E'));
        assert_eq!(shown('P', [5.0, 11.0], [10.0, 20.0], 0.3), Some('R'));
        // The same with a steep leg.
        assert_eq!(shown('P', [8.0, 11.0], [9.0, 20.0], 0.3), Some('R'));
        assert_eq!(shown('0', [0.0, 20.0], [10.0, 0.0], 0.3), Some('Ø'));
        assert_eq!(shown('3', [0.0, 0.0], [0.0, 20.0], 0.3), Some('8'));
        assert_eq!(shown('+', [0.0, 26.0], [10.0, 26.0], 0.3), Some('±'));
        assert_eq!(shown('1', [-6.0, 1.0], [0.0, 1.0], 0.3), Some('7'));
    }

    /// The box of a slanted P is as wide as it is high, and the leg stands upright in it.
    #[test]
    fn the_upright_leg_of_slanted_lettering_shows() {
        let dark = |p: Point| match (p[0] - 13.0).abs() <= 1.0 && (11.0..20.0).contains(&p[1]) {
            true => 0.3,
            false => 0.0,
        };
        let (foreign, step) = (&|_: Point| false, 1.0);
        let seen = Seen {
            dark: &dark,
            foreign,
            step,
        };
        assert_eq!(other('P', &Span { u1: 20.0, ..BOX }, &seen), Some('R'));
    }

    #[test]
    fn the_grain_of_the_paper_and_even_shade_are_no_stroke() {
        assert_eq!(shown('C', [1.0, 10.0], [8.0, 10.0], 0.05), None);
        assert_eq!(shows('C', &|_| 0.5), None);
        let falls_off = |p: Point| p[1] / 40.0;
        assert_eq!(shows('C', &falls_off), None);
        assert_eq!(shown('A', [1.0, 10.0], [8.0, 10.0], 1.0), None);
    }
}
