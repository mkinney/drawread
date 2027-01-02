//! The direction of a row, from its signs: the line along their heads and the line along their feet run the same way, and
//! that way is the row's. It is measured from the signs themselves, at any angle.
//! Provenance: original code; the line along heads or feet is fitted by least squares, a textbook way.

use crate::frame::{Frame, LEVEL, Span, UPRIGHT};
use crate::rows::{SpanOf, linked};

/// The heads and the feet of a row stand on their lines, but for this part of a capital: a hand misses them by less.
const OFF: f64 = 0.15;
/// Two signs alone may miss them by so many times as much: no third one says that the hand did not slip.
const TWO: f64 = 1.3;
/// Only signs of at least this part of the height of the highest one say where the lines are.
const HIGH: f64 = 0.75;
/// Two signs of a level row climb by less than this part of the way from one to the other: about 11 degrees.
pub const STEEP: f64 = 0.2;
/// So often a direction is made better by the signs as they stand in it.
pub const ROUNDS: usize = 4;

/// How far the heads and the feet of these signs climb or fall for each step along the row: [heads, feet].
fn climbs(spans: &[Span]) -> [f64; 2] {
    let most = spans.iter().map(Span::high).fold(0.0, f64::max);
    let high: Vec<&Span> = spans.iter().filter(|s| s.high() >= HIGH * most).collect();
    let n = high.len().max(1) as f64;
    let along = |s: &Span| (s.u0 + s.u1) / 2.0;
    let mu = high.iter().map(|s| along(s)).sum::<f64>() / n;
    let uu: f64 = high.iter().map(|s| (along(s) - mu).powi(2)).sum();
    let climb = |of: fn(&Span) -> f64| {
        let uv: f64 = high.iter().map(|s| (along(s) - mu) * of(s)).sum();
        if uu > 0.0 { uv / uu } else { 0.0 }
    };
    [climb(|s| s.v0), climb(|s| s.v1)]
}

/// Do these signs stand on two lines along their frame? If not, heads and feet leave them the same way.
pub fn flush(spans: &[Span]) -> bool {
    let [heads, feet] = climbs(spans);
    let most = spans.iter().map(Span::high).fold(0.0, f64::max);
    let middles = || spans.iter().map(|s| (s.u0 + s.u1) / 2.0);
    let long = middles().fold(f64::MIN, f64::max) - middles().fold(f64::MAX, f64::min);
    let off = heads.abs().min(feet.abs()) * long.max(0.0);
    let loose = if spans.len() < 3 { TWO * OFF } else { OFF };
    heads * feet <= 0.0 || off <= loose * most
}

/// Do these two signs stand beside each other on two lines, level or on their side? Both their heads and their feet say so, and
/// the way from one to the other: two slim signs (`11`) stand so near that they miss no line by much in a row at 30 degrees.
pub fn on_lines(a: usize, b: usize, span: SpanOf) -> bool {
    [LEVEL, UPRIGHT].iter().any(|frame| {
        let (a, b) = (span(&[a], frame), span(&[b], frame));
        let high = a.high().max(b.high());
        let (heads, feet) = (b.v0 - a.v0, b.v1 - a.v1);
        let along = ((a.u0 + a.u1 - b.u0 - b.u1) / 2.0).abs();
        let down = ((heads + feet) / 2.0).abs();
        let off = heads.abs().max(feet.abs());
        linked(&a, &b).is_some() && off <= TWO * OFF * high && down <= STEEP * along
    })
}

/// The way from the left to the right, or from below to above: as a drawing is read.
fn readable([x, y]: [f64; 2]) -> Frame {
    let long = x.hypot(y);
    let sign = if x - y < 0.0 { -1.0 } else { 1.0 };
    Frame {
        dir: [sign * x / long, sign * y / long],
    }
}

/// The frame in which the heads and the feet of these pieces run along the row.
pub fn straight(which: &[usize], mut frame: Frame, span: SpanOf) -> (Frame, Vec<Span>) {
    let of = |frame: &Frame| which.iter().map(|i| span(&[*i], frame)).collect();
    let mut spans: Vec<Span> = of(&frame);
    for _ in 0..ROUNDS {
        let [heads, feet] = climbs(&spans);
        frame = frame.turn(-((heads + feet) / 2.0).atan().to_degrees());
        spans = of(&frame);
    }
    (frame, spans)
}

/// The direction of two pieces, when they are as high as each other along it.
pub fn pair(a: usize, b: usize, boxes: &[Span], span: SpanOf) -> Option<Frame> {
    let mid = |i: usize| {
        let s = &boxes[i];
        [(s.u0 + s.u1) / 2.0, (s.v0 + s.v1) / 2.0]
    };
    let (p, q) = (mid(a), mid(b));
    let step = [q[0] - p[0], q[1] - p[1]];
    if step == [0.0, 0.0] {
        return None;
    }
    let (frame, spans) = straight(&[a, b], readable(step), span);
    let [a, b] = [spans[0], spans[1]];
    let off = (a.v0 - b.v0).abs().max((a.v1 - b.v1).abs());
    (off <= OFF * a.high().max(b.high()) && linked(&a, &b).is_some()).then_some(frame)
}

/// Does this frame stand farther from level and from its side than two signs of a level row climb?
pub fn leans(frame: &Frame) -> bool {
    let [x, y] = frame.dir.map(f64::abs);
    x.min(y) > STEEP * x.max(y)
}

/// Level, or on its side: what is nearer to this frame.
pub fn quarter(frame: &Frame) -> Frame {
    let [x, y] = frame.dir;
    if x.abs() > y.abs() { LEVEL } else { UPRIGHT }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hand_may_miss_its_line_a_little_and_stairs_are_no_line() {
        let span = |u0: f64, v0: f64| Span {
            u0,
            u1: u0 + 6.0,
            v0,
            v1: v0 + 10.0,
        };
        assert!(flush(&[span(0.0, 0.0), span(8.0, 1.0), span(16.0, 0.5)]));
        assert!(!flush(&[span(0.0, 0.0), span(8.0, 3.0), span(16.0, 6.0)]));
        assert!(!flush(&[span(0.0, 0.0), span(8.0, 3.0)]));
    }
}
