//! Made-up letters for the teaching: a shape of the pack, written anew each time: leaning, wider or narrower, with another pen,
//! a little off its line, often by a hand that wobbles (`pen`), and often as a scanner would give it (`wear`).
//! Provenance: original code. The troubles are those that `tests/signs/hand.py` names, done here to the picture of one sign.

use pdf2sc_letters::frame::{LEVEL, Lines};
use pdf2sc_letters::ink::{Fill, Stroke};
use pdf2sc_letters::look::Ink;
use pdf2sc_letters::net::{INPUT, SIDE};
use pdf2sc_letters::pack::Case;

use crate::pen;
use crate::wear::scanned;

/// Numbers that look random and are the same in each run: SplitMix64, a public domain generator.
pub struct Dice(pub u64);

impl Dice {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From 0 up to 1, without 1.
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }

    /// Around 0, mostly between -1 and 1 (Box and Muller).
    pub fn bell(&mut self) -> f64 {
        let (a, b) = (self.unit().max(1e-12), self.unit());
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}

pub struct Shape {
    pub strokes: Vec<Stroke>,
    pub fills: Vec<Fill>,
    /// By hand, with one of the troubles: not what a kept example is made of.
    pub by_hand: bool,
}

/// The shapes of each sign, in groups by where they are from, so that ten fonts do not count more than one hand.
pub struct Shapes {
    pub of: Vec<Vec<Vec<Shape>>>,
    pub signs: Vec<char>,
}

const GROUPS: [&str; 5] = ["font:", "signs:plain", "signs:", "sheets:", "charts:"];

impl Shapes {
    /// `signs`: what is taught; a shape of the pack that says `none` belongs to the last one.
    pub fn new(cases: Vec<Case>, signs: &[char], keep: impl Fn(&Case) -> bool) -> Self {
        let mut of: Vec<Vec<Vec<Shape>>> = signs
            .iter()
            .map(|_| GROUPS.iter().map(|_| Vec::new()).collect())
            .collect();
        for case in cases.into_iter().filter(|c| keep(c)) {
            let [sign, source, ..] = case.words.as_slice() else {
                continue;
            };
            let mut letter = sign.chars();
            let at = match (letter.next(), letter.next()) {
                (Some(c), None) => signs.iter().position(|s| *s == c),
                _ => (sign == "none").then_some(signs.len() - 1),
            };
            let group = GROUPS.iter().position(|g| source.starts_with(g));
            if let (Some(at), Some(group)) = (at, group) {
                of[at][group].push(Shape {
                    strokes: case.page.strokes,
                    fills: case.page.fills,
                    by_hand: group == 2,
                });
            }
        }
        // Our own lettering by hand, as a group of its own.
        for (sign, ways) in pen::ways() {
            if let Some(at) = signs.iter().position(|s| *s == sign) {
                of[at].push(ways.iter().map(|way| pen::shape(way)).collect());
            }
        }
        of.iter_mut()
            .for_each(|groups| groups.retain(|g| !g.is_empty()));
        Self {
            of,
            signs: signs.to_vec(),
        }
    }

    fn any(&self, sign: usize, dice: &mut Dice) -> Option<&Shape> {
        let groups = self.of.get(sign)?;
        let group = groups.get(dice.below(groups.len()))?;
        group.get(dice.below(group.len()))
    }
}

/// The same shape moved and bent: `[a, b, c, d, e, f]` as a map of the page.
fn bent(shape: &Shape, m: [f64; 6], pen: f64) -> Shape {
    let on = |p: &[f64; 2]| {
        [
            m[0] * p[0] + m[2] * p[1] + m[4],
            m[1] * p[0] + m[3] * p[1] + m[5],
        ]
    };
    let strokes = shape.strokes.iter().map(|s| Stroke {
        points: s.points.iter().map(on).collect(),
        pen: s.pen * pen,
    });
    let fills = shape.fills.iter().map(|f| Fill {
        rings: f.rings.iter().map(|r| r.iter().map(on).collect()).collect(),
    });
    Shape {
        strokes: strokes.collect(),
        fills: fills.collect(),
        by_hand: shape.by_hand,
    }
}

fn ink(shape: &Shape) -> Ink<'_> {
    let shapes = shape
        .fills
        .iter()
        .map(|f| f.rings.iter().map(Vec::as_slice).collect());
    Ink {
        strokes: shape.strokes.iter().collect(),
        shapes: shapes.collect(),
    }
}

/// As a hand or a program writes it another time.
fn written(shape: &Shape, dice: &mut Dice) -> Shape {
    let span = ink(shape).span(&LEVEL);
    let (cx, cy) = ((span.u0 + span.u1) / 2.0, (span.v0 + span.v1) / 2.0);
    let lean = (dice.bell() * 0.13).clamp(-0.5, 0.5);
    let (sin, cos) = (dice.bell() * 3.0).clamp(-9.0, 9.0).to_radians().sin_cos();
    let (wide, high) = (
        (dice.bell() * 0.12).clamp(-0.36, 0.36).exp(),
        (dice.bell() * 0.04).clamp(-0.12, 0.12).exp(),
    );
    // lean, then widen, then turn, all around the middle of the shape
    let (a, c) = (wide, -wide * lean);
    let (m0, m1, m2, m3) = (cos * a, sin * a, cos * c - sin * high, sin * c + cos * high);
    let m = [
        m0,
        m1,
        m2,
        m3,
        cx - m0 * cx - m2 * cy,
        cy - m1 * cx - m3 * cy,
    ];
    let pen = if dice.chance(0.04) {
        dice.range(2.4, 3.0)
    } else {
        dice.range(0.45_f64.ln(), 2.4_f64.ln()).exp()
    };
    bent(shape, m, pen)
}

/// Two signs so close that they are one piece of ink: no sign.
fn pair(shapes: &Shapes, dice: &mut Dice) -> Option<Shape> {
    let signs = shapes.of.len() - 1;
    // In one of four the second one is a point or a comma: a point that hangs on its digit is no digit.
    let small = shapes
        .signs
        .iter()
        .position(|s| *s == if dice.chance(0.7) { '.' } else { ',' });
    let second = match (dice.chance(0.25), small) {
        (true, Some(point)) => point,
        _ => dice.below(signs),
    };
    let (a, b) = (
        written(shapes.any(dice.below(signs), dice)?, dice),
        written(shapes.any(second, dice)?, dice),
    );
    let (left, right) = (ink(&a).span(&LEVEL), ink(&b).span(&LEVEL));
    if left.wide() < 2.5 && right.wide() < 2.5 {
        return None;
    }
    let b = bent(
        &b,
        [
            1.0,
            0.0,
            0.0,
            1.0,
            left.u1 - right.u0 - dice.range(-0.3, 1.5),
            0.0,
        ],
        1.0,
    );
    Some(Shape {
        strokes: [a.strokes, b.strokes].concat(),
        fills: [a.fills, b.fills].concat(),
        by_hand: true,
    })
}

/// The head of an arrow, or lines that say nothing.
fn no_sign(dice: &mut Dice) -> Shape {
    let at = |dice: &mut Dice| [dice.range(0.0, 7.0), dice.range(0.0, 10.0)];
    if dice.chance(0.5) {
        let (tip, turn, long, open) = (
            at(dice),
            dice.range(0.0, 6.3),
            dice.range(2.0, 7.0),
            dice.range(0.12, 0.3),
        );
        let end = |side: f64| {
            [
                tip[0] + long * (turn + side * open).cos(),
                tip[1] + long * (turn + side * open).sin(),
            ]
        };
        return Shape {
            strokes: Vec::new(),
            fills: vec![Fill {
                rings: vec![vec![tip, end(1.0), end(-1.0)]],
            }],
            by_hand: true,
        };
    }
    let points = (0..5 + dice.below(4)).map(|_| at(dice)).collect();
    Shape {
        strokes: vec![Stroke { points, pen: 1.0 }],
        fills: Vec::new(),
        by_hand: true,
    }
}

/// A shape as a program draws it, without any trouble: the kept examples of the second witness are made so.
pub fn plain(shape: &Shape) -> Option<[f32; INPUT]> {
    ink(shape).seen(
        &LEVEL,
        &Lines {
            top: 0.0,
            base: 10.0,
            placed: true,
        },
    )
}

/// One made-up sign as the readers get it, and which one it is.
pub fn sample(shapes: &Shapes, dice: &mut Dice) -> Option<([f32; INPUT], usize)> {
    let none = shapes.of.len() - 1;
    let sign = if dice.chance(0.14) {
        none
    } else {
        dice.below(none)
    };
    let made;
    let shape = match dice.below(10) {
        0..=3 if sign == none => {
            made = pair(shapes, dice).unwrap_or_else(|| no_sign(dice));
            &made
        }
        4 if sign == none => {
            made = no_sign(dice);
            &made
        }
        _ => shapes.any(sign, dice)?,
    };
    // Strokes of a pen are written by a hand in half of the cases.
    let by_pen;
    let shape = match shape.fills.is_empty() && !shape.by_hand && dice.chance(0.5) {
        true => {
            by_pen = pen::by_hand(shape, dice);
            &by_pen
        }
        false => shape,
    };
    let mut shape = written(shape, dice);
    // A line of the drawing beside a digit leaves it what it is; a line through it makes it no sign that is sure.
    let mut sign = sign;
    let digit = shapes.signs.get(sign).is_some_and(char::is_ascii_digit);
    if digit && dice.chance(0.08) {
        let through = dice.chance(0.35);
        let span = ink(&shape).span(&LEVEL);
        let level = dice.chance(0.6);
        let (low, high) = if level {
            (span.v0, span.v1)
        } else {
            (span.u0, span.u1)
        };
        let at = match (through, dice.chance(0.5)) {
            (true, _) => dice.range(low + 0.25 * (high - low), high - 0.25 * (high - low)),
            (false, true) => low - dice.range(0.8, 2.5),
            (false, false) => high + dice.range(0.8, 2.5),
        };
        let points = match level {
            true => vec![[span.u0 - 30.0, at], [span.u1 + 30.0, at]],
            false => vec![[at, span.v0 - 30.0], [at, span.v1 + 30.0]],
        };
        shape.strokes.push(Stroke {
            points,
            pen: dice.range(0.3, 1.0),
        });
        if through {
            sign = none;
        }
    }
    let (cap, base) = (
        10.0 * (dice.bell() * 0.035).exp(),
        10.0 + dice.bell() * 0.35,
    );
    let placed = dice.chance(0.8);
    let mut seen = ink(&shape).seen(
        &LEVEL,
        &Lines {
            top: base - cap,
            base,
            placed,
        },
    )?;
    if dice.chance(0.5) {
        scanned(&mut seen[..SIDE * SIDE], SIDE, dice);
    }
    Some((seen, sign))
}
