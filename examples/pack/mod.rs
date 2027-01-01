//! Pages as plain text, for the tests and the tools: what a test tool in Python writes and the examples of this crate read.
//! The form is described in docs/letters.md. A broken line ends the reading with its number; nothing is guessed.
//! Provenance: original code.

#![allow(dead_code)] // each example uses a part of it

use drawread::{Area, Fill, Named, Page, Picture, Point, Stroke};

/// One page of a pack, with the name that its first line gives it and what else that line says (for the teaching: the sign).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Case {
    pub name: String,
    pub words: Vec<String>,
    pub page: Page,
}

/// What is wrong with a pack: the line, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadLine(pub usize);

fn number(word: &str) -> Option<f64> {
    word.parse::<f64>().ok().filter(|n| n.is_finite())
}

fn point(word: &str) -> Option<Point> {
    let (x, y) = word.split_once(',')?;
    Some([number(x)?, number(y)?])
}

fn points(words: &[&str]) -> Option<Vec<Point>> {
    words.iter().map(|w| point(w)).collect()
}

fn picture(words: &[&str], pixels: &[u8]) -> Option<Picture> {
    let [w, h, at] = [0, 1, 2].map(|i| words.get(i).and_then(|n| n.parse::<usize>().ok()));
    let (w, h, at) = (w?, h?, at?);
    let grey = pixels.get(at..at.checked_add(w.checked_mul(h)?)?)?.to_vec();
    let matrix: Vec<f64> = words
        .get(3..9)?
        .iter()
        .map(|n| number(n))
        .collect::<Option<_>>()?;
    let to_page = matrix.try_into().ok()?;
    Some(Picture {
        w,
        h,
        grey,
        to_page,
    })
}

fn named(words: &[&str]) -> Option<Named> {
    let sides: Vec<f64> = words
        .get(..4)?
        .iter()
        .map(|n| number(n))
        .collect::<Option<_>>()?;
    let area = Area::of(sides.try_into().ok()?);
    let letters = words.get(4..)?.join(" ");
    Some(Named { letters, area })
}

/// One line of a case. None: the line is broken.
fn line(case: &mut Case, kind: &str, rest: &[&str], pixels: &[u8]) -> Option<()> {
    let page = &mut case.page;
    match kind {
        "size" => {
            page.width = number(rest.first()?)?;
            page.height = number(rest.get(1)?)?;
        }
        "cap" => page.cap = Some(number(rest.first()?)?),
        "s" => {
            let pen = number(rest.first()?)?;
            let points = points(&rest[1..])?;
            page.strokes.push(Stroke { points, pen });
        }
        "f" => {
            let rings = rest.split(|w| *w == ";").map(points);
            let rings = rings.collect::<Option<Vec<_>>>()?;
            page.fills.push(Fill { rings });
        }
        "p" => page.pictures.push(picture(rest, pixels)?),
        "n" => page.named.push(named(rest)?),
        _ => return None,
    }
    Some(())
}

/// The cases of a pack. `pixels`: the bytes of its pictures, which stand in a file beside it.
pub fn read(text: &str, pixels: &[u8]) -> Result<Vec<Case>, BadLine> {
    let mut out = Vec::new();
    let mut open: Option<Case> = None;
    for (i, row) in text.lines().enumerate() {
        let words: Vec<&str> = row.split_whitespace().collect();
        let Some((kind, rest)) = words.split_first() else {
            continue;
        };
        let bad = BadLine(i + 1);
        match (*kind, &mut open) {
            ("#", _) => {}
            ("case", None) => {
                let name = rest.first().ok_or(bad)?.to_string();
                let words = rest[1..].iter().map(|w| w.to_string()).collect();
                open = Some(Case {
                    name,
                    words,
                    page: Page::default(),
                });
            }
            ("end", Some(_)) => out.extend(open.take()),
            (_, Some(case)) => line(case, kind, rest, pixels).ok_or(bad)?,
            _ => return Err(bad),
        }
    }
    match open {
        Some(_) => Err(BadLine(text.lines().count())),
        None => Ok(out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_with_all_four_kinds() {
        let text = "# made up\ncase one Ø\nsize 100 50\ncap 7.5\ns 0.5 1,2 3,4.5\nf 0,0 1,0 1,1 ; 2,2 3,2 3,3\n\
                    p 2 1 1 0.5 0 0 0.5 10 20\nn 1 2 3 4 4X THRU\nend\n";
        let cases = read(text, &[9, 8, 7]).unwrap();
        let page = &cases[0].page;
        assert_eq!(
            (cases[0].name.as_str(), cases[0].words.as_slice()),
            ("one", &["Ø".to_string()][..])
        );
        assert_eq!(
            (page.width, page.height, page.cap),
            (100.0, 50.0, Some(7.5))
        );
        assert_eq!(
            page.strokes[0],
            Stroke {
                points: vec![[1.0, 2.0], [3.0, 4.5]],
                pen: 0.5
            }
        );
        assert_eq!(page.fills[0].rings.len(), 2);
        assert_eq!(page.pictures[0].grey, [8, 7]);
        assert_eq!(page.pictures[0].at(2.0, 0.0), [11.0, 20.0]);
        assert_eq!(page.named[0].letters, "4X THRU");
    }

    #[test]
    fn a_broken_line_is_named() {
        assert_eq!(read("case a\ns 1 2,x\nend\n", &[]), Err(BadLine(2)));
        assert_eq!(
            read("case a\np 2 2 0 1 0 0 1 0 0\nend\n", &[1, 2, 3]),
            Err(BadLine(2))
        );
        assert_eq!(read("s 1 2,2\n", &[]), Err(BadLine(1)));
        assert_eq!(read("case a\nsize 1 1\n", &[]), Err(BadLine(2)));
        assert_eq!(read("case a\nsize nan 1\nend\n", &[]), Err(BadLine(2)));
    }
}
