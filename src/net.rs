//! A small network that says how likely each sign is for a picture of 24 x 24 places and five numbers beside it. Its numbers
//! are in `letters.bin`; `examples/teach` makes them from made-up letters alone, and the file names the signs that it knows.
//! Provenance: original code; two convolutions and two full layers are common practice. That the weights are kept as one byte
//! each with a step for the layer is taken over from `reader/src/scan/net.rs` of pull request #275 of pdf2sc.

/// Places along each side of the picture of a sign.
pub const SIDE: usize = 24;
/// Numbers beside the picture: how high, how wide, how far its head is under the head of a capital of its row and its foot
/// under the foot line, all in heights of a capital; and 1 when the row says where it stands.
pub const EXTRA: usize = 5;
pub const INPUT: usize = SIDE * SIDE + EXTRA;
/// What no sign explains.
pub const NONE: char = '\u{fffd}';

pub const FIRST: usize = 16;
pub const SECOND: usize = 32;
pub const HIDDEN: usize = 128;
pub const FLAT: usize = SECOND * (SIDE / 4) * (SIDE / 4) + EXTRA;
const MAGIC: &[u8; 4] = b"p2L1";
const MOST_SIGNS: usize = 400;
/// So many sums are added up side by side.
const AT_ONCE: usize = 8;

/// The numbers of one layer: for each thing that comes out a weight for each that goes in, and one more to add.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub weights: Vec<f32>,
    pub add: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Net {
    /// The signs that it can say, in the order of what comes out. The last one is `NONE`.
    pub signs: Vec<char>,
    pub layers: [Layer; 4],
}

/// What each layer gives for one picture: the teaching needs all of them.
#[cfg_attr(not(feature = "inside"), allow(dead_code))]
pub struct Steps {
    pub first: Vec<f32>,
    /// With the numbers beside the picture at its end.
    pub second: Vec<f32>,
    pub hidden: Vec<f32>,
    pub out: Vec<f32>,
}

/// How many weights and how many sums each layer has.
pub fn shape(signs: usize) -> [[usize; 2]; 4] {
    [
        [25 * FIRST, FIRST],
        [9 * FIRST * SECOND, SECOND],
        [FLAT * HIDDEN, HIDDEN],
        [HIDDEN * signs, signs],
    ]
}

impl Net {
    /// A file: the mark, how many signs, each sign as four bytes; then for each layer the size of one step, a byte with a sign
    /// for each weight, and the sums as four bytes each. All numbers have the lowest byte first.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut rest = bytes;
        let mut take = |n: usize| {
            let (own, more) = rest.split_at_checked(n)?;
            rest = more;
            Some(own)
        };
        let four = |b: &[u8]| -> Option<[u8; 4]> { b.try_into().ok() };
        if take(4)? != MAGIC {
            return None;
        }
        let count = u32::from_le_bytes(four(take(4)?)?) as usize;
        if !(2..=MOST_SIGNS).contains(&count) {
            return None;
        }
        let signs = take(4 * count)?
            .chunks(4)
            .map(|b| char::from_u32(u32::from_le_bytes(four(b)?)));
        let signs = signs.collect::<Option<Vec<char>>>()?;
        let mut layer = |[weights, sums]: [usize; 2]| {
            let step = f32::from_le_bytes(four(take(4)?)?);
            let weights = take(weights)?
                .iter()
                .map(|b| f32::from(b.cast_signed()) * step)
                .collect();
            let add = take(4 * sums)?
                .chunks(4)
                .map(|b| four(b).map(f32::from_le_bytes));
            let add = add.collect::<Option<Vec<f32>>>()?;
            step.is_finite().then_some(Layer { weights, add })
        };
        let [a, b, c, d] = shape(count);
        let layers = [layer(a)?, layer(b)?, layer(c)?, layer(d)?];
        let whole = signs.last() == Some(&NONE)
            && layers.iter().all(|l| l.add.iter().all(|n| n.is_finite()));
        whole.then_some(Self { signs, layers })
    }

    /// The same file again. A weight becomes the nearest of 255 steps: so what is written is what is read.
    #[cfg_attr(not(feature = "inside"), allow(dead_code))]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend((self.signs.len() as u32).to_le_bytes());
        out.extend(self.signs.iter().flat_map(|c| u32::from(*c).to_le_bytes()));
        for layer in &self.layers {
            let most = layer.weights.iter().fold(0.0_f32, |m, w| m.max(w.abs()));
            let step = if most > 0.0 { most / 127.0 } else { 1.0 };
            out.extend(step.to_le_bytes());
            out.extend(
                layer
                    .weights
                    .iter()
                    .map(|w| ((w / step).round().clamp(-127.0, 127.0) as i8).cast_unsigned()),
            );
            out.extend(layer.add.iter().flat_map(|a| a.to_le_bytes()));
        }
        out
    }

    /// `input`: the picture row by row, 1 is ink; then the numbers beside it.
    pub fn steps(&self, input: &[f32; INPUT]) -> Steps {
        let [one, two, three, four] = &self.layers;
        let (picture, extra) = input.split_at(SIDE * SIDE);
        let first = one.spread(picture, [1, SIDE], [5, 2]);
        let mut second = two.spread(&first, [FIRST, SIDE / 2], [3, 1]);
        second.extend_from_slice(extra);
        let mut hidden = three.full(&second);
        hidden.iter_mut().for_each(|v| *v = v.max(0.0));
        let out = four.full(&hidden);
        Steps {
            first,
            second,
            hidden,
            out,
        }
    }

    /// How likely each sign of `signs` is: the numbers add up to 1.
    pub fn likely(&self, input: &[f32; INPUT]) -> Vec<f32> {
        soft(self.steps(input).out)
    }
}

/// From what the last layer gives to shares that add up to 1.
pub fn soft(mut out: Vec<f32>) -> Vec<f32> {
    let most = out.iter().copied().fold(f32::MIN, f32::max);
    out.iter_mut().for_each(|v| *v = (*v - most).exp());
    let all: f32 = out.iter().sum();
    out.iter_mut().for_each(|v| *v /= all);
    out
}

impl Layer {
    pub fn full(&self, input: &[f32]) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.add.len());
        // Some rows at once: a sum has to wait for its own last step only. Each is added up in the order of `input`.
        for (rows, adds) in
            (self.weights.chunks(AT_ONCE * input.len())).zip(self.add.chunks(AT_ONCE))
        {
            let mut sums = [-0.0_f32; AT_ONCE];
            let mut each = rows.chunks(input.len());
            let rows: [&[f32]; AT_ONCE] = std::array::from_fn(|_| each.next().unwrap_or(input));
            for (i, v) in input.iter().enumerate() {
                for (sum, row) in sums.iter_mut().zip(&rows) {
                    *sum += row[i] * v;
                }
            }
            out.extend(adds.iter().zip(sums).map(|(add, sum)| add + sum));
        }
        out
    }

    /// Each window of `size` places, two places apart, and nothing below 0. The pictures of `input` lie behind each other.
    pub fn spread(
        &self,
        input: &[f32],
        [deep, side]: [usize; 2],
        [size, pad]: [usize; 2],
    ) -> Vec<f32> {
        let half = side / 2;
        let mut out = Vec::with_capacity(self.add.len() * half * half);
        for (w, add) in self.weights.chunks(deep * size * size).zip(&self.add) {
            let from = out.len();
            out.resize(from + half * half, *add);
            let own = &mut out[from..];
            // One weight for all places, then the next one: each place gets its sum in the same order, and none waits for another.
            for (d, w) in w.chunks(size * size).enumerate() {
                let picture = &input[d * side * side..(d + 1) * side * side];
                for (k, w) in w.iter().enumerate() {
                    let (right, down) = (k % size, k / size);
                    for (y, sums) in own.chunks_mut(half).enumerate() {
                        let j = 2 * y + down;
                        if j < pad || j - pad >= side {
                            continue;
                        }
                        let row = &picture[(j - pad) * side..(j - pad + 1) * side];
                        let skip = pad.saturating_sub(right).div_ceil(2);
                        let there = row[2 * skip + right - pad..].iter().step_by(2);
                        for (sum, v) in sums[skip..].iter_mut().zip(there) {
                            *sum += w * v;
                        }
                    }
                }
            }
            own.iter_mut().for_each(|sum| *sum = sum.max(0.0));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made_up(signs: &str) -> Net {
        let signs: Vec<char> = signs.chars().chain([NONE]).collect();
        let mut n = 7_u32;
        let mut next = || {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((n >> 8) % 255) as f32 / 127.0 - 1.0
        };
        let layers = shape(signs.len()).map(|[w, a]| Layer {
            weights: (0..w).map(|_| next() * 0.1).collect(),
            add: (0..a).map(|_| next()).collect(),
        });
        Net { signs, layers }
    }

    #[test]
    fn what_is_written_is_what_is_read() {
        let net = made_up("0O.");
        let bytes = net.to_bytes();
        let read = Net::from_bytes(&bytes).unwrap();
        assert_eq!(read.signs, ['0', 'O', '.', NONE]);
        assert_eq!(read.to_bytes(), bytes);
        let mut input = [0.0; INPUT];
        input[300] = 1.0;
        let likely = read.likely(&input);
        assert_eq!(likely.len(), 4);
        assert!((likely.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn a_broken_file_is_no_net() {
        let bytes = made_up("0O").to_bytes();
        assert!(Net::from_bytes(&bytes[..bytes.len() - 1]).is_none());
        assert!(Net::from_bytes(b"p2L0").is_none());
        let mut many = bytes.clone();
        many[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Net::from_bytes(&many).is_none());
        // the last sign has to be the one for "no sign"
        let mut other = bytes;
        other[16..20].copy_from_slice(&u32::from('X').to_le_bytes());
        assert!(Net::from_bytes(&other).is_none());
    }
}
