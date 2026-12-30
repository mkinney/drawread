//! Technical lettering by hand, made up: the digits and the signs of a size as a person writes them with a pen, each in
//! the ways that drawings know (a 4 that is open at its top, a 1 of one stroke or with a flag and a foot, a 7 with and
//! without a bar, a 3 with a flat top, a 9 with a straight stem, a point as a short stroke), and a hand that wobbles,
//! misses the end of a stroke and writes upright or leaning by 15 degrees.
//! Provenance: original code. Each shape was thought out here on a grid 6 wide and 10 high; no font and no drawing was
//! looked at for it.

use crate::make::{Dice, Shape};
use pdf2sc_letters::ink::Stroke;

type Line = Vec<[f64; 2]>;

/// A bow of an ellipse, from one angle to another in degrees; with y down, a growing angle goes with the clock.
fn bow(middle: [f64; 2], radius: [f64; 2], from: f64, to: f64) -> Line {
    let steps = ((to - from).abs() / 15.0).ceil().max(2.0) as usize;
    let at = |k: usize| {
        let angle = (from + (to - from) * k as f64 / steps as f64).to_radians();
        [
            middle[0] + radius[0] * angle.cos(),
            middle[1] + radius[1] * angle.sin(),
        ]
    };
    (0..=steps).map(at).collect()
}

fn joined(parts: &[Line]) -> Line {
    parts.concat()
}

/// Each sign with the ways of writing it; a way is its strokes.
pub fn ways() -> Vec<(char, Vec<Vec<Line>>)> {
    let l = |points: &[[f64; 2]]| points.to_vec();
    let ring = |middle, radius| bow(middle, radius, -90.0, 270.0);
    vec![
        (
            '0',
            vec![
                vec![ring([3.0, 5.0], [2.6, 5.0])],
                vec![ring([2.6, 5.0], [2.0, 5.0])],
            ],
        ),
        (
            '1',
            vec![
                vec![l(&[[3.0, 0.0], [3.0, 10.0]])],
                vec![l(&[[1.4, 2.4], [3.2, 0.0], [3.2, 10.0]])],
                vec![
                    l(&[[1.4, 2.4], [3.2, 0.0], [3.2, 10.0]]),
                    l(&[[1.6, 10.0], [4.8, 10.0]]),
                ],
            ],
        ),
        (
            '2',
            vec![
                vec![joined(&[
                    bow([3.0, 2.8], [2.6, 2.8], -180.0, 45.0),
                    l(&[[0.4, 10.0], [5.8, 10.0]]),
                ])],
                vec![joined(&[
                    bow([3.0, 2.5], [2.5, 2.5], -170.0, 10.0),
                    l(&[[5.2, 4.2], [0.5, 10.0], [5.8, 10.0]]),
                ])],
            ],
        ),
        (
            '3',
            vec![
                vec![joined(&[
                    bow([2.8, 2.6], [2.5, 2.6], -150.0, 90.0),
                    bow([2.8, 7.3], [2.8, 2.7], -90.0, 150.0),
                ])],
                vec![joined(&[
                    l(&[[0.6, 0.0], [5.4, 0.0], [2.8, 4.2]]),
                    bow([2.8, 7.1], [2.9, 2.9], -90.0, 150.0),
                ])],
            ],
        ),
        (
            '4',
            vec![
                vec![l(&[[4.2, 10.0], [4.2, 0.0], [0.3, 6.8], [5.9, 6.8]])],
                vec![
                    l(&[[1.0, 0.0], [0.4, 6.5], [5.8, 6.5]]),
                    l(&[[4.2, 1.6], [4.2, 10.0]]),
                ],
                vec![
                    l(&[[2.6, 0.0], [0.3, 6.6], [5.8, 6.6]]),
                    l(&[[4.3, 3.4], [4.3, 10.0]]),
                ],
            ],
        ),
        (
            '5',
            vec![
                vec![joined(&[
                    l(&[[5.2, 0.0], [1.2, 0.0], [0.9, 4.4]]),
                    bow([2.9, 6.9], [2.9, 3.1], -135.0, 140.0),
                ])],
                vec![
                    joined(&[
                        l(&[[1.2, 0.0], [0.9, 4.4]]),
                        bow([2.9, 6.9], [2.9, 3.1], -135.0, 140.0),
                    ]),
                    l(&[[1.2, 0.0], [5.4, 0.0]]),
                ],
            ],
        ),
        (
            '6',
            vec![
                vec![joined(&[
                    bow([3.6, 5.2], [3.1, 5.2], -70.0, -180.0),
                    bow([3.1, 7.0], [2.6, 3.0], 180.0, -180.0),
                ])],
                vec![joined(&[
                    l(&[[4.4, 0.0], [0.8, 6.0]]),
                    bow([3.1, 7.0], [2.6, 3.0], 180.0, -180.0),
                ])],
            ],
        ),
        (
            '7',
            vec![
                vec![l(&[[0.4, 0.0], [5.8, 0.0], [2.2, 10.0]])],
                vec![
                    l(&[[0.4, 0.0], [5.8, 0.0], [2.2, 10.0]]),
                    l(&[[1.9, 5.2], [5.4, 5.2]]),
                ],
                vec![l(&[[0.4, 1.4], [0.4, 0.0], [5.8, 0.0], [2.4, 10.0]])],
            ],
        ),
        (
            '8',
            vec![
                vec![ring([3.0, 2.4], [2.2, 2.4]), ring([3.0, 7.3], [2.8, 2.7])],
                vec![joined(&[
                    bow([3.0, 2.5], [2.3, 2.5], 20.0, -200.0),
                    bow([3.0, 7.4], [2.8, 2.6], -110.0, 250.0),
                    l(&[[5.0, 1.6]]),
                ])],
            ],
        ),
        (
            '9',
            vec![
                vec![joined(&[
                    bow([3.0, 3.0], [2.6, 3.0], 0.0, 360.0),
                    bow([2.5, 4.8], [3.1, 5.2], 0.0, 110.0),
                ])],
                vec![joined(&[
                    bow([3.0, 3.0], [2.6, 3.0], 0.0, 360.0),
                    l(&[[5.6, 3.0], [4.8, 10.0]]),
                ])],
            ],
        ),
        (
            '.',
            vec![
                vec![l(&[[0.3, 9.4], [0.8, 10.0]])],
                vec![ring([0.5, 9.6], [0.35, 0.35])],
                vec![l(&[[0.2, 9.8], [0.9, 9.7]])],
            ],
        ),
        (
            ',',
            vec![
                vec![l(&[[0.9, 9.2], [0.2, 11.2]])],
                vec![l(&[[0.7, 9.2], [0.9, 10.0], [0.2, 11.4]])],
            ],
        ),
        ('/', vec![vec![l(&[[0.2, 10.6], [4.2, -0.6]])]]),
        ('-', vec![vec![l(&[[0.4, 5.6], [4.4, 5.6]])]]),
        (
            '+',
            vec![vec![
                l(&[[0.3, 5.4], [5.3, 5.4]]),
                l(&[[2.8, 2.9], [2.8, 7.9]]),
            ]],
        ),
        (
            '±',
            vec![vec![
                l(&[[0.3, 4.2], [5.3, 4.2]]),
                l(&[[2.8, 1.8], [2.8, 6.6]]),
                l(&[[0.3, 9.4], [5.3, 9.4]]),
            ]],
        ),
        ('°', vec![vec![ring([1.4, 1.4], [1.3, 1.3])]]),
        (
            'Ø',
            vec![
                vec![ring([3.4, 5.0], [3.0, 4.6]), l(&[[0.4, 10.8], [6.4, -0.8]])],
                vec![ring([3.6, 5.0], [3.6, 3.9]), l(&[[1.0, 10.6], [6.2, -0.6]])],
            ],
        ),
        (
            'R',
            vec![vec![
                joined(&[
                    l(&[[0.6, 10.0], [0.6, 0.0], [3.2, 0.0]]),
                    bow([3.2, 2.5], [2.4, 2.5], -90.0, 90.0),
                    l(&[[0.6, 5.0]]),
                ]),
                l(&[[2.8, 5.0], [5.8, 10.0]]),
            ]],
        ),
        (
            'X',
            vec![vec![
                l(&[[0.4, 0.0], [5.8, 10.0]]),
                l(&[[5.8, 0.0], [0.4, 10.0]]),
            ]],
        ),
        (
            'x',
            vec![vec![
                l(&[[0.3, 4.0], [4.3, 10.0]]),
                l(&[[4.3, 4.0], [0.3, 10.0]]),
            ]],
        ),
        (
            'M',
            vec![vec![l(&[
                [0.4, 10.0],
                [0.4, 0.0],
                [3.6, 6.2],
                [6.8, 0.0],
                [6.8, 10.0],
            ])]],
        ),
    ]
}

/// How wide the pen of these shapes is, in the frame of a capital that is 10 high.
pub const PEN: f64 = 0.9;

pub fn shape(way: &[Line]) -> Shape {
    let strokes = way.iter().map(|points| Stroke {
        points: points.clone(),
        pen: PEN,
    });
    Shape {
        strokes: strokes.collect(),
        fills: Vec::new(),
        by_hand: false,
    }
}

/// The strokes of a shape as a hand writes them: each wobbles along its way, is moved a little as a whole and ends a
/// little early or late, and the whole sign leans as slanted lettering does in two of five.
pub fn by_hand(shape: &Shape, dice: &mut Dice) -> Shape {
    // freehand wobbles more than a lettering guide lets a pen
    let rough = if dice.chance(0.5) {
        dice.range(0.02, 0.1)
    } else {
        dice.range(0.1, 0.32)
    };
    let lean = if dice.chance(0.4) {
        0.27 + dice.bell() * 0.05
    } else {
        0.0
    };
    let strokes = shape.strokes.iter().map(|stroke| {
        let moved = [dice.bell() * rough * 0.8, dice.bell() * rough * 0.8];
        let (wave, phase) = (dice.range(3.0, 10.0), dice.range(0.0, 6.3));
        let (wave2, phase2) = (dice.range(1.5, 4.0), dice.range(0.0, 6.3));
        let mut points: Line = Vec::new();
        let mut along = 0.0;
        for pair in stroke.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let long = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            let steps = (long / 0.7).ceil().max(1.0) as usize;
            let across = [
                -(b[1] - a[1]) / long.max(1e-9),
                (b[0] - a[0]) / long.max(1e-9),
            ];
            for k in 0..steps {
                let t = k as f64 / steps as f64;
                let s = along + t * long;
                let off = rough
                    * ((s / wave * std::f64::consts::TAU + phase).sin()
                        + 0.5 * (s / wave2 * std::f64::consts::TAU + phase2).sin());
                points.push([
                    a[0] + (b[0] - a[0]) * t + across[0] * off + moved[0],
                    a[1] + (b[1] - a[1]) * t + across[1] * off + moved[1],
                ]);
            }
            along += long;
        }
        if let Some(last) = stroke.points.last() {
            points.push([last[0] + moved[0], last[1] + moved[1]]);
        }
        // the end of a stroke comes early or runs on
        if points.len() > 3 && dice.chance(0.3) {
            let n = points.len();
            let (a, b) = (points[n - 2], points[n - 1]);
            let by = dice.range(-0.8, 1.2);
            points[n - 1] = [b[0] + (b[0] - a[0]) * by, b[1] + (b[1] - a[1]) * by];
        }
        points.iter_mut().for_each(|p| p[0] += lean * (10.0 - p[1]));
        Stroke {
            points,
            pen: stroke.pen,
        }
    });
    Shape {
        strokes: strokes.collect(),
        fills: shape.fills.clone(),
        by_hand: true,
    }
}
