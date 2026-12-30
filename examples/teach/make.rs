//! Made-up letters for the teaching: a shape of the pack, written anew each time: leaning, wider or narrower, with another pen,
//! a little off its line, and often as a scanner would give it: soft, grey, with grain and specks.
//! Provenance: original code. The troubles are those that `tests/signs/hand.py` names, done here to the picture of one sign.

use pdf2sc_letters::frame::{LEVEL, Lines};
use pdf2sc_letters::ink::{Fill, Stroke};
use pdf2sc_letters::look::Ink;
use pdf2sc_letters::net::{INPUT, SIDE};
use pdf2sc_letters::pack::Case;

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
        of.iter_mut()
            .for_each(|groups| groups.retain(|g| !g.is_empty()));
        Self { of }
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
    let (a, b) = (
        written(shapes.any(dice.below(signs), dice)?, dice),
        written(shapes.any(dice.below(signs), dice)?, dice),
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

/// What a scanner or a copy does to the picture of one sign.
fn scanned(v: &mut [f32], dice: &mut Dice) {
    let soft = |v: &mut [f32]| {
        let old = v.to_vec();
        let at = |x: isize, y: isize| {
            let inside = x >= 0 && y >= 0 && x < SIDE as isize && y < SIDE as isize;
            if inside {
                old[y as usize * SIDE + x as usize]
            } else {
                0.0
            }
        };
        for (i, place) in v.iter_mut().enumerate() {
            let (x, y) = ((i % SIDE) as isize, (i / SIDE) as isize);
            let around = at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1);
            *place = (2.0 * at(x, y) + around) / 6.0;
        }
    };
    // how many pixels high the letter was: few pixels are a soft picture
    let high = dice.range(6.0, 40.0);
    for _ in 0..(18.0 / high).round() as usize {
        soft(v);
    }
    let (low, top) = (dice.range(0.0, 0.2) as f32, dice.range(0.55, 1.0) as f32);
    let (grain, bow) = (dice.range(0.0, 0.1), dice.range(0.6, 1.7) as f32);
    for place in v.iter_mut() {
        let grey = ((*place - low) / (top - low)).clamp(0.0, 1.0).powf(bow);
        *place = (grey + (dice.bell() * grain) as f32).clamp(0.0, 1.0);
    }
    if dice.chance(0.3) {
        let edge = dice.range(0.3, 0.6) as f32;
        v.iter_mut()
            .for_each(|place| *place = if *place > edge { 1.0 } else { 0.0 });
        if dice.chance(0.6) {
            soft(v);
        }
    }
    if dice.chance(0.15) {
        for _ in 0..1 + dice.below(3) {
            v[dice.below(SIDE * SIDE)] = 1.0;
        }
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
    let sign = if dice.chance(0.12) {
        none
    } else {
        dice.below(none)
    };
    let made;
    let shape = match dice.below(10) {
        0..=2 if sign == none => {
            made = pair(shapes, dice).unwrap_or_else(|| no_sign(dice));
            &made
        }
        3 if sign == none => {
            made = no_sign(dice);
            &made
        }
        _ => shapes.any(sign, dice)?,
    };
    let shape = written(shape, dice);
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
        scanned(&mut seen[..SIDE * SIDE], dice);
    }
    Some((seen, sign))
}
