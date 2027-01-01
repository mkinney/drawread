//! From the shapes of a case and their labels to the value that it is, or to the answer that it is none: a piece of a value, or two
//! values in one cut. And which kind of value it is, for the counts.
//! Provenance: original code, the rules of `tests/values.py` of pdf2sc.

use super::judge::{Around, Kind, LIMITS, Part, finish};
use std::collections::HashMap;

const ROW: &str = " ⏎ ";
/// A narrow gap, until it is known what stands on both sides of it, and a wide one.
const THIN: char = '\u{2009}';
const WIDE: char = '\u{2003}';

pub const KINDS: [&str; 7] = [
    "plain sizes",
    "radii and chamfers",
    "holes and threads",
    "tolerances",
    "signs",
    "Chinese notes",
    "the rest",
];

/// Signs that a label may call by a name.
const NAMES: [(&str, &str); 18] = [
    ("diameter", "Ø"),
    ("depth", "↧"),
    ("counterbore", "⌴"),
    ("countersink", "⌵"),
    ("finish", "√"),
    ("finish-raw", "∀"),
    ("position", "⌖"),
    ("flatness", "⏥"),
    ("parallel", "∥"),
    ("perpendicular", "⟂"),
    ("concentric", "◎"),
    ("symmetry", "⌯"),
    ("runout", "↗"),
    ("straightness", "⏤"),
    ("cylindricity", "⌭"),
    ("profile", "⌓"),
    ("box", "□"),
    ("triangle", "△"),
];

fn digit(c: Option<&char>) -> bool {
    c.is_some_and(char::is_ascii_digit)
}

fn of_number(c: Option<&char>) -> bool {
    digit(c) || c == Some(&'.')
}

/// How many signs from here on are a number (`12`, `1.5`, `.5`), as many as can be. 0: none.
fn number(text: &[char]) -> usize {
    let digits = |from: usize| text[from..].iter().take_while(|c| digit(Some(c))).count();
    let whole = digits(0);
    if text.get(whole) == Some(&'.') {
        let behind = digits(whole + 1);
        if behind > 0 {
            return whole + 1 + behind;
        }
    }
    whole
}

fn is_number(text: &[char]) -> bool {
    !text.is_empty() && number(text) == text.len()
}

/// Takes one of the signs off the front, if it is there.
fn after<'a>(text: &'a [char], signs: &str) -> &'a [char] {
    match text.split_first() {
        Some((c, rest)) if signs.contains(*c) => rest,
        _ => text,
    }
}

fn is_chinese(c: char) -> bool {
    ('\u{3400}'..='\u{9fff}').contains(&c)
}

/// What the shapes of a part say: `keys` are those of its shapes, `_` a blank and `__` a wide one. None: a shape has no label. A
/// shape that is no writing (`none`) is left out.
pub fn named(mut part: Part, keys: &str, labels: &HashMap<&str, Option<&str>>) -> Option<Part> {
    let mut out = String::new();
    for key in keys.split(' ').filter(|k| !k.is_empty()) {
        match key {
            "_" => out.push(THIN),
            "__" => out.push(WIDE),
            key => match labels.get(key).copied().flatten()? {
                "none" => {}
                label if finish(label).is_some() => out.push_str(label),
                label => {
                    let name = NAMES.iter().find(|n| n.0 == label);
                    out.push_str(name.map_or(label, |n| n.1));
                }
            },
        }
    }
    let text: Vec<char> = out.chars().collect();
    let before = |i: usize| i.checked_sub(1).and_then(|i| text.get(i));
    // Digits of one number can stand wide: a narrow gap between two of them is no blank, and the reader may say either.
    let within = |i: usize| text[i] == THIN && of_number(before(i)) && of_number(text.get(i + 1));
    part.loose = (0..text.len()).any(within);
    let text: Vec<char> = (0..text.len())
        .filter(|i| !within(*i))
        .map(|i| if text[i] == THIN { ' ' } else { text[i] })
        .collect();
    // Two numbers far apart in one row are two values, but a 0 behind a size is its limit.
    let mut says = String::new();
    for (i, c) in text.iter().enumerate() {
        let before = i.checked_sub(1).and_then(|i| text.get(i));
        let sized = digit(before) || before == Some(&'°');
        if *c == WIDE && sized && is_zero(&text[i + 1..]) {
            says.push_str(LIMITS);
        } else {
            part.two |= *c == WIDE && (sized || before == Some(&'.')) && of_number(text.get(i + 1));
            says.push(*c);
        }
    }
    part.says = says.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(part)
}

/// Does it begin with a whole number `0` or `0.00`?
fn is_zero(text: &[char]) -> bool {
    let n = number(text);
    let zeros = text[..n].iter().all(|c| ['0', '.'].contains(c));
    text.first() == Some(&'0') && zeros && text.get(1) != Some(&'0') && !of_number(text.get(n))
}

/// `4 x` and `M5 ↧ 10` that stand far apart in one row are one row, and so is the sign of a counterbore before its size.
pub fn rows(parts: Vec<Part>) -> Vec<Part> {
    let free = |p: &Part| {
        !p.says.is_empty()
            && p.around == Around::Nothing
            && p.kind != Kind::Small
            && finish(&p.says).is_none()
    };
    let high = |p: &Part| p.sides[3] - p.sides[1];
    let mut order: Vec<usize> = (0..parts.len()).collect();
    order.sort_by(|a, b| parts[*a].sides[0].total_cmp(&parts[*b].sides[0]));
    let mut out: Vec<(usize, Part)> = Vec::new();
    for i in order {
        let part = &parts[i];
        let beside = |row: &&mut (usize, Part)| {
            let row = &row.1;
            free(row) && (part.sides[3] - row.sides[3]).abs() < 0.25 * high(part).min(high(row))
        };
        match out.iter_mut().find(|row| free(part) && beside(row)) {
            Some((_, row)) => {
                let (a, b) = (row.sides, part.sides);
                row.sides = [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ];
                row.kind = Kind::Main;
                row.says = format!("{} {}", row.says, part.says);
                row.loose |= part.loose;
                row.two |= part.two;
            }
            None => out.push((i, part.clone())),
        }
    }
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, p)| p).collect()
}

/// `+0.02`, `-.1°`: how many signs of the front it takes.
fn limit(text: &[char]) -> Option<usize> {
    let n = number(after(text, "+-"));
    if n == 0 || after(text, "+-").len() == text.len() {
        return None;
    }
    Some(1 + n + usize::from(text.get(1 + n) == Some(&'°')))
}

/// A row in which a limit follows its size: (the size, the limit, what stands behind it).
fn sized(text: &[char]) -> Option<[String; 3]> {
    (0..text.len())
        .filter(|i| digit(text.get(*i)))
        .find_map(|i| {
            let end = i + 1 + usize::from(text.get(i + 1) == Some(&'°'));
            let rest = after(&text[end..], " ");
            let n = limit(rest)?;
            let behind = &rest[n..];
            let fits = behind.is_empty() || behind[0] == ' ';
            fits.then(|| [&text[..end], &rest[..n], behind].map(|t| t.iter().collect()))
        })
}

/// The value as one text for a person: `Ø10 ¦ +0.02 ¦ 0`, `surface finish, machined, 3.2`, `[⟂][0.02][A]`, `(3)`.
pub fn whole(parts: &[Part]) -> String {
    let signs = parts.iter().filter_map(|p| finish(&p.says));
    let mut all: Vec<String> = signs.map(|f| f.1.to_string()).collect();
    let others = parts.iter().filter(|p| !p.says.is_empty());
    let mut others: Vec<&Part> = others.filter(|p| finish(&p.says).is_none()).collect();
    let chars = |i: usize| -> Vec<char> { others[i].says.chars().collect() };
    let mut text = String::new();
    if !others.is_empty() && others.iter().all(|p| p.around != Around::Nothing) {
        others.sort_by(|a, b| a.sides[0].total_cmp(&b.sides[0]));
        for p in others {
            let (open, close) = match p.around {
                Around::Ring => ('(', ')'),
                _ => ('[', ']'),
            };
            text.extend([open]);
            text.push_str(&p.says);
            text.extend([close]);
        }
    } else if others.len() == 2
        && (others[0].says == "0" || limit(&chars(0)) == Some(chars(0).len()))
        && let Some([size, lower, behind]) = sized(&chars(1))
    {
        // Limits as high as the size: the lower one stands in its row, and the upper one above it.
        text = [size.trim(), &others[0].says, &lower].join(LIMITS) + &behind;
    } else {
        for p in others {
            if !text.is_empty() {
                text.push_str(if p.kind == Kind::Small { LIMITS } else { ROW });
            }
            text.push_str(&p.says);
        }
    }
    all.extend(Some(text).filter(|t| !t.is_empty()));
    all.join(", ")
}

/// Is this no whole value: a count or a sign without its number, a number that ends at its point, a bracket alone, a frame without
/// its first cell? Or is it a bare sign of a finish with the size that stands beside it?
pub fn is_piece(text: &str) -> bool {
    if text.starts_with("surface finish") {
        let rest = text.strip_prefix("surface finish, ").unwrap_or(text);
        let rest = rest.split_once(", ").map_or("", |r| r.1);
        if !rest.is_empty() && !rest.chars().any(is_chinese) {
            let roughness = ["Ra", "Rz"].iter().find_map(|r| rest.strip_prefix(r));
            let rest = roughness.map_or(rest, |r| r.strip_prefix(' ').unwrap_or(r));
            return !is_number(&rest.chars().collect::<Vec<_>>());
        }
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.first() == Some(&'[') {
        let cell = after(after(&chars[1..], "Ø"), " ");
        let n = number(cell);
        let next = (cell.get(n), cell.get(n + 1), cell.get(n + 2));
        if n > 0 && matches!(next, (Some(']'), Some('['), Some(c)) if c.is_ascii_uppercase()) {
            return true;
        }
    }
    let rows = text.split(LIMITS).flat_map(|r| r.split(ROW));
    rows.map(str::trim).any(is_broken) || text.matches('(').count() != text.matches(')').count()
}

fn is_broken(row: &str) -> bool {
    let c: Vec<char> = row.chars().collect();
    let digits = |from: &[char]| from.iter().take_while(|c| digit(Some(c))).count();
    // `4 x`, `(2-`
    let count = after(&c, "(");
    let count = after(&count[digits(count)..], " ");
    let counted = count.len() == 1 && "-xX*".contains(count[0]);
    // `2-R`
    let of = digits(&c);
    let of_what = after(&c[of..], " ");
    let sign = after(after(of_what, "-xX"), " ");
    let unnumbered = of > 0
        && after(of_what, "-xX").len() < of_what.len()
        && sign.len() == 1
        && "RMC".contains(sign[0]);
    // `205.`, `R5.`, but `1.` is the number of a note.
    let ends = c.strip_suffix(&['.']).is_some_and(|head| {
        let n = head.iter().rev().take_while(|c| digit(Some(c))).count();
        let letter = head
            .iter()
            .rev()
            .nth(n)
            .is_some_and(char::is_ascii_uppercase);
        n >= 2 || (n == 1 && letter)
    });
    let fit = after(&c, "0123456789");
    let quiet = |c: &char| !(c.is_alphanumeric() || "_√∀✓⟂∥◎⌯⌭⏥⌖↗".contains(*c));
    counted
        || unnumbered
        || ends
        || row.ends_with(['Ø', '⌴', '⌵', '↧'])
        || row.starts_with('↧')
        || row.contains("-↧")
        || row.contains("- ↧")
        || c.iter().all(quiet)
        || fit.starts_with(&['H', ' '])
}

/// Which of `KINDS` a value is.
pub fn kind_of(parts: &[Part], text: &str) -> usize {
    let c: Vec<char> = text.chars().collect();
    let boxed = |p: &Part| finish(&p.says).is_some() || p.around != Around::Nothing;
    let pair = |w: &[char]| digit(w.first()) && w[1] == ' ' && "+-".contains(w[2]);
    let signed = |t: &[char]| after(t, "+-").len() < t.len() && digit(t.get(1));
    let word = |c: &char| c.is_alphanumeric() || *c == '_';
    if c.iter().any(|c| is_chinese(*c)) {
        5
    } else if parts.iter().any(boxed) || text.contains(|c| "⌖⏥∥⟂◎⌯↗⏤⌭⌓".contains(c))
    {
        4
    } else if text.contains(LIMITS)
        || text.contains('±')
        || signed(&c)
        || c.windows(4).any(|w| pair(w) && digit(w.get(3)))
    {
        3
    } else if is_number(c.strip_suffix(&['°']).unwrap_or(&c)) {
        0
    } else if is_radius(&c) {
        1
    } else if text.contains(['Ø', '↧', '⌴', '⌵'])
        || (0..c.len()).any(|i| c[i] == 'M' && digit(c.get(i + 1)) && (i == 0 || !word(&c[i - 1])))
        || c.windows(2).any(|w| digit(w.first()) && w[1] == 'x')
        || (digit(c.first()) && c.iter().find(|c| !digit(Some(c))) == Some(&'-'))
    {
        2
    } else {
        6
    }
}

/// `R5`, `SR 9`, `C0.5`, `1 x 45°`
fn is_radius(c: &[char]) -> bool {
    let head = match c {
        ['S', 'R', rest @ ..] | ['R', rest @ ..] | ['C', rest @ ..] => Some(rest),
        _ => None,
    };
    if let Some(rest) = head {
        let blank = rest.first().is_some_and(|c| c.is_whitespace());
        return is_number(&rest[usize::from(blank)..]);
    }
    let n = number(c);
    let times = after(&c[n..], " ");
    let angle = after(after(times, "x"), " ");
    let angled = angle.strip_suffix(&['°']).is_some_and(is_number);
    n > 0 && times.first() == Some(&'x') && angled
}
