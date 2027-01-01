//! From the bytes of a PNG to grey pixels, with how many pixels go on an inch, and whether the file says so. A file is hostile
//! input: its size, its sides and its pixels have limits.
//! Provenance: original code on the public interface of png (MIT or Apache-2.0). How many pixels go on an inch stands in the
//! `pHYs` chunk.

use std::io::Cursor;

/// A larger file is not opened.
pub const MOST_BYTES: usize = 64 << 20;
/// A picture with a longer side is not opened.
pub const LONGEST: usize = 20_000;
/// More pixels than this are not kept: a larger picture is made smaller. A0 at 200 dpi fits.
pub const MOST_PIXELS: usize = 40_000_000;
/// Where a picture does not say how many pixels go on an inch.
pub const USUAL: f64 = 200.0;

pub struct Grey {
    pub w: usize,
    pub h: usize,
    /// Row by row, 0 is black.
    pub v: Vec<u8>,
    /// Pixels to the inch.
    pub dpi: f64,
    /// The file says so; else it is `USUAL`.
    pub dpi_known: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    TooLarge,
    NoPng,
    Broken,
}

impl Why {
    pub fn said(self) -> &'static str {
        match self {
            Why::TooLarge => "the file or its picture is too large",
            Why::NoPng => "the file is no PNG",
            Why::Broken => "the file is broken",
        }
    }
}

fn luma(r: u8, g: u8, b: u8) -> u8 {
    ((299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b) + 500) / 1000) as u8
}

/// Over white paper.
fn over(grey: u8, alpha: u8) -> u8 {
    let (g, a) = (u32::from(grey), u32::from(alpha));
    ((g * a + 255 * (255 - a) + 127) / 255) as u8
}

fn fits(w: usize, h: usize) -> bool {
    (1..=LONGEST).contains(&w) && (1..=LONGEST).contains(&h)
}

fn png(bytes: &[u8]) -> Result<Grey, Why> {
    let limits = png::Limits {
        bytes: 4 * MOST_BYTES,
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|_| Why::Broken)?;
    let info = reader.info();
    let (w, h) = (info.width as usize, info.height as usize);
    if !fits(w, h) {
        return Err(Why::TooLarge);
    }
    let density = info.pixel_dims.filter(|d| d.unit == png::Unit::Meter);
    let dpi = density.map(|d| f64::from(d.xppu) * 0.0254);
    let size = reader.output_buffer_size().ok_or(Why::TooLarge)?;
    if size > 4 * LONGEST * LONGEST / 4 {
        return Err(Why::TooLarge);
    }
    let mut raw = vec![0u8; size];
    let out = reader.next_frame(&mut raw).map_err(|_| Why::Broken)?;
    let each = match out.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err(Why::Broken),
    };
    let row = out.line_size;
    if row < w * each || raw.len() < row * h {
        return Err(Why::Broken);
    }
    let mut v = Vec::with_capacity(w * h);
    for line in raw.chunks(row).take(h) {
        v.extend(line[..w * each].chunks(each).map(|p| match *p {
            [g] => g,
            [g, a] => over(g, a),
            [r, g, b] => luma(r, g, b),
            [r, g, b, a] => over(luma(r, g, b), a),
            _ => 255,
        }));
    }
    Ok(with_dpi(w, h, v, dpi))
}

fn with_dpi(w: usize, h: usize, v: Vec<u8>, dpi: Option<f64>) -> Grey {
    // A density that no scanner has is a field that nobody filled in.
    let dpi = dpi.filter(|d| (50.0..=2400.0).contains(d));
    Grey {
        w,
        h,
        v,
        dpi: dpi.unwrap_or(USUAL),
        dpi_known: dpi.is_some(),
    }
}

/// Each pixel of the smaller picture is the mean of `by` times `by` of the larger one.
fn smaller(grey: Grey, by: usize) -> Grey {
    let (w, h) = ((grey.w / by).max(1), (grey.h / by).max(1));
    let mut v = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0u32;
            let mut count = 0u32;
            for j in y * by..((y + 1) * by).min(grey.h) {
                let row = &grey.v[j * grey.w..(j + 1) * grey.w];
                for g in &row[x * by..((x + 1) * by).min(grey.w)] {
                    sum += u32::from(*g);
                    count += 1;
                }
            }
            v.push((sum / count.max(1)) as u8);
        }
    }
    Grey {
        w,
        h,
        v,
        dpi: grey.dpi / by as f64,
        dpi_known: grey.dpi_known,
    }
}

pub fn load(bytes: &[u8]) -> Result<Grey, Why> {
    if bytes.len() > MOST_BYTES {
        return Err(Why::TooLarge);
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(Why::NoPng);
    }
    let grey = png(bytes)?;
    let by = (1..=8).find(|by| grey.w / by * (grey.h / by) <= MOST_PIXELS);
    match by {
        Some(1) => Ok(grey),
        Some(by) => Ok(smaller(grey, by)),
        None => Err(Why::TooLarge),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_of_no_kind_and_a_broken_one_end_with_a_reason() {
        assert_eq!(load(b"hello").err(), Some(Why::NoPng));
        assert_eq!(load(b"\x89PNG\r\n\x1a\nxxxx").err(), Some(Why::Broken));
    }

    #[test]
    fn a_picture_is_made_smaller_by_the_mean_of_its_pixels() {
        let grey = Grey {
            w: 4,
            h: 2,
            v: vec![0, 100, 200, 200, 100, 200, 200, 200],
            dpi: 300.0,
            dpi_known: true,
        };
        let half = smaller(grey, 2);
        assert_eq!(
            (half.w, half.h, half.v, half.dpi),
            (2, 1, vec![100, 200], 150.0)
        );
    }
}
