//! How the network learns: for one picture, how much each weight is to blame for a wrong answer, and the step that follows.
//! Provenance: original code. Going back through the layers with the chain rule, and the step with a running mean of the blame
//! and of its square (the step that is known as Adam), are textbook ways; no source was copied.

use drawread::inside::net::{FIRST, HIDDEN, INPUT, Layer, Net, SECOND, SIDE, shape, soft};

pub type Blame = [Layer; 4];

pub fn nothing(signs: usize) -> Blame {
    shape(signs).map(|[w, a]| Layer {
        weights: vec![0.0; w],
        add: vec![0.0; a],
    })
}

pub fn add(to: &mut Blame, more: &Blame) {
    for (a, b) in to.iter_mut().zip(more) {
        a.weights
            .iter_mut()
            .zip(&b.weights)
            .for_each(|(x, y)| *x += y);
        a.add.iter_mut().zip(&b.add).for_each(|(x, y)| *x += y);
    }
}

/// Back through a full layer: what its inputs are to blame for.
fn full_back(layer: &Layer, blame: &mut Layer, input: &[f32], out: &[f32]) -> Vec<f32> {
    let mut back = vec![0.0; input.len()];
    for (o, g) in out.iter().enumerate().filter(|(_, g)| **g != 0.0) {
        blame.add[o] += g;
        let row = o * input.len()..(o + 1) * input.len();
        let (own, weights) = (&mut blame.weights[row.clone()], &layer.weights[row]);
        for i in 0..input.len() {
            own[i] += g * input[i];
            back[i] += g * weights[i];
        }
    }
    back
}

/// Back through a layer of windows, as `Layer::spread` goes forward.
fn spread_back(
    layer: &Layer,
    blame: &mut Layer,
    input: &[f32],
    out: &[f32],
    [deep, side]: [usize; 2],
    [size, pad]: [usize; 2],
) -> Vec<f32> {
    let half = side / 2;
    let mut back = vec![0.0; input.len()];
    let window = deep * size * size;
    for o in 0..layer.add.len() {
        let (own, weights) = (
            &mut blame.weights[o * window..(o + 1) * window],
            &layer.weights[o * window..(o + 1) * window],
        );
        for y in 0..half {
            for x in 0..half {
                let g = out[(o * half + y) * half + x];
                if g == 0.0 {
                    continue;
                }
                blame.add[o] += g;
                for d in 0..deep {
                    for k in 0..size * size {
                        let (i, j) = (2 * x + k % size, 2 * y + k / size);
                        if i >= pad && j >= pad && i - pad < side && j - pad < side {
                            let at = (d * side + j - pad) * side + i - pad;
                            own[d * size * size + k] += g * input[at];
                            back[at] += g * weights[d * size * size + k];
                        }
                    }
                }
            }
        }
    }
    back
}

/// Adds the blame of one picture. Gives how wrong the answer was, and whether the likeliest sign was the right one.
pub fn blame(net: &Net, input: &[f32; INPUT], sign: usize, blame: &mut Blame) -> (f32, bool) {
    let steps = net.steps(input);
    let mut out = soft(steps.out);
    let best = (0..out.len()).max_by(|a, b| out[*a].total_cmp(&out[*b]));
    let loss = -out[sign].max(1e-9).ln();
    out[sign] -= 1.0;
    let [one, two, three, four] = &net.layers;
    let [b1, b2, b3, b4] = blame;
    let mut hidden = full_back(four, b4, &steps.hidden, &out);
    hidden
        .iter_mut()
        .zip(&steps.hidden)
        .for_each(|(g, v)| *g *= f32::from(*v > 0.0));
    let mut second = full_back(three, b3, &steps.second, &hidden);
    second.truncate(SECOND * (SIDE / 4) * (SIDE / 4));
    second
        .iter_mut()
        .zip(&steps.second)
        .for_each(|(g, v)| *g *= f32::from(*v > 0.0));
    let mut first = spread_back(two, b2, &steps.first, &second, [FIRST, SIDE / 2], [3, 1]);
    first
        .iter_mut()
        .zip(&steps.first)
        .for_each(|(g, v)| *g *= f32::from(*v > 0.0));
    spread_back(one, b1, &input[..SIDE * SIDE], &first, [1, SIDE], [5, 2]);
    debug_assert_eq!(hidden.len(), HIDDEN);
    (loss, best == Some(sign))
}

/// The running means of the blame and of its square.
pub struct Adam {
    mean: Blame,
    square: Blame,
    steps: i32,
}

impl Adam {
    pub fn new(signs: usize) -> Self {
        Self {
            mean: nothing(signs),
            square: nothing(signs),
            steps: 0,
        }
    }

    /// One step against the blame of `count` pictures.
    pub fn step(&mut self, net: &mut Net, blame: &Blame, count: usize, rate: f32) {
        const KEEP: [f32; 2] = [0.9, 0.999];
        self.steps += 1;
        let fair = [
            1.0 - KEEP[0].powi(self.steps),
            1.0 - KEEP[1].powi(self.steps),
        ];
        let one = |w: &mut f32, g: f32, m: &mut f32, s: &mut f32| {
            let g = g / count as f32;
            *m = KEEP[0] * *m + (1.0 - KEEP[0]) * g;
            *s = KEEP[1] * *s + (1.0 - KEEP[1]) * g * g;
            *w -= rate * (*m / fair[0]) / ((*s / fair[1]).sqrt() + 1e-8);
        };
        for (((layer, blame), mean), square) in net
            .layers
            .iter_mut()
            .zip(blame)
            .zip(&mut self.mean)
            .zip(&mut self.square)
        {
            for i in 0..layer.weights.len() {
                one(
                    &mut layer.weights[i],
                    blame.weights[i],
                    &mut mean.weights[i],
                    &mut square.weights[i],
                );
            }
            for i in 0..layer.add.len() {
                one(
                    &mut layer.add[i],
                    blame.add[i],
                    &mut mean.add[i],
                    &mut square.add[i],
                );
            }
        }
    }
}
