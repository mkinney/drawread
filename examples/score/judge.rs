//! Is one value read right? It knows what the value says, in parts with their places, and what the reader said: nothing of how
//! the reader works. A part is one row of one height: a size, a limit beside it, a sign, a cell of a frame.
//!
//! A gap counts. `4` with a lower limit of `0` is never `40`, and a sign of a surface finish of which only the number is read is
//! wrong. Provenance: original code, the rules of `tests/values.py` of pdf2sc.

/// A box in hundredths of a point: left, top, right, bottom.
pub type Sides = [f64; 4];

pub const LIMITS: &str = " ¦ ";

/// (the label, its words, what a reader of letters can say for it)
pub const FINISH: [(&str, &str, &str); 3] = [
    ("finish", "surface finish, machined", "√"),
    ("finish-raw", "surface finish, not machined", "∀"),
    ("finish-any", "surface finish, any way", "✓"),
];

pub fn finish(says: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    FINISH.iter().find(|f| f.0 == says)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    Right,
    RightMarked,
    WrongMarked,
    /// Wrong without a mark: the worst fault.
    Wrong,
    Nothing,
}

pub const VERDICTS: [(Verdict, &str); 5] = [
    (Verdict::Right, "right"),
    (Verdict::RightMarked, "right, marked"),
    (Verdict::WrongMarked, "wrong, marked"),
    (Verdict::Wrong, "WRONG"),
    (Verdict::Nothing, "nothing"),
];

impl Verdict {
    #[allow(dead_code)] // the test of the values writes it
    pub fn name(self) -> &'static str {
        VERDICTS[self as usize].1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Main,
    /// A limit beside a size.
    Small,
    Sign,
}

/// What stands around a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Around {
    Nothing,
    Box,
    Ring,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub kind: Kind,
    pub around: Around,
    pub sides: Sides,
    pub says: String,
    /// The digits of a number stand so wide that the reader may put a blank between them.
    pub loose: bool,
    /// Two numbers stand far apart in it: this is no single value.
    pub two: bool,
}

impl Part {
    /// From `main 0,0,812,533`, `small`, `sign`, with `[]` or `()` for a box or a ring, and the words behind.
    pub fn of(text: &str) -> Result<(Self, &str), String> {
        let mut words = text.splitn(3, ' ');
        let head = words.next().unwrap_or_default();
        let (head, loose) = match head.strip_suffix('~') {
            Some(head) => (head, true),
            None => (head, false),
        };
        let (name, around) = match (head.strip_suffix("[]"), head.strip_suffix("()")) {
            (Some(name), _) => (name, Around::Box),
            (_, Some(name)) => (name, Around::Ring),
            _ => (head, Around::Nothing),
        };
        let kind = match name {
            "main" => Kind::Main,
            "small" => Kind::Small,
            "sign" => Kind::Sign,
            _ => return Err("a part is no main, small or sign".into()),
        };
        let sides = words.next().unwrap_or_default().split(',');
        let sides: Option<Vec<f64>> = sides.map(|n| n.parse().ok()).collect();
        let sides = sides.and_then(|s| s.try_into().ok());
        let part = Self {
            kind,
            around,
            sides: sides.ok_or("the box of a part is broken")?,
            says: String::new(),
            loose,
            two: false,
        };
        Ok((part, words.next().unwrap_or_default()))
    }

    /// A value that is one text, where nothing is known of its places.
    #[allow(dead_code)]
    pub fn whole(says: &str, sides: Sides) -> Self {
        Self {
            kind: Kind::Main,
            around: Around::Nothing,
            sides,
            says: says.to_string(),
            loose: false,
            two: false,
        }
    }
}

/// What the reader said about one value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub sure: bool,
    /// From the left.
    pub texts: Vec<(Sides, String)>,
}

impl Said {
    /// All texts as one, for a list.
    pub fn line(&self) -> String {
        let texts: Vec<&str> = self.texts.iter().map(|t| t.1.as_str()).collect();
        texts.join(LIMITS)
    }
}

/// Two ways to write one sign, and large and small letters that are one shape: the reader may say either.
pub fn same_sign(c: char) -> char {
    match c {
        'φ' | 'Φ' => 'Ø',
        '×' | 'X' => 'x',
        '⊥' => '⟂',
        '—' | '–' => '-',
        '‚' => ',',
        c => c,
    }
}

fn of_number(c: char) -> bool {
    c.is_ascii_digit() || c == '.'
}

/// Without blanks, but for one between two digits: `2x Ø4` is `2xØ4`, and `4 0` is not `40`.
pub fn plain(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let text: Vec<char> = words.join(" ").chars().map(same_sign).collect();
    let digit = |i: Option<usize>| i.and_then(|i| text.get(i)).is_some_and(|c| of_number(*c));
    let keep = |i: usize| text[i] != ' ' || (digit(i.checked_sub(1)) && digit(Some(i + 1)));
    (0..text.len())
        .filter(|i| keep(*i))
        .map(|i| text[i])
        .collect()
}

/// Is the middle of the text in the box of the part, or just beside it?
fn middle_in(text: &Sides, part: &Sides) -> bool {
    const SLACK: f64 = 60.0;
    let (x, y) = ((text[0] + text[2]) / 2.0, (text[1] + text[3]) / 2.0);
    (part[0] - SLACK..=part[2] + SLACK).contains(&x)
        && (part[1] - SLACK..=part[3] + SLACK).contains(&y)
}

/// Each part has to be read right, and as a text of its own, or behind a blank where a text runs on.
pub fn judge(parts: &[Part], said: &Said) -> Verdict {
    let parts: Vec<&Part> = parts.iter().filter(|p| !p.says.is_empty()).collect();
    let known = |t: &(Sides, String)| t.1.chars().any(|c| c != '\u{fffd}' && c != ' ');
    if !said.texts.iter().any(known) {
        return Verdict::Nothing;
    }
    let mut left: Vec<&(Sides, String)> = said.texts.iter().collect();
    let mut good = true;
    for part in &parts {
        let want = finish(&part.says).map(|f| f.2.to_string());
        let want = want.unwrap_or_else(|| part.says.replace(LIMITS, " "));
        let (own, other): (Vec<_>, Vec<_>) =
            left.into_iter().partition(|t| middle_in(&t.0, &part.sides));
        left = other;
        // A blank may stand in a number whose digits stand wide; two texts for one number may not.
        let each = own.iter().map(|t| match part.loose {
            true => plain(&t.1).replace(' ', ""),
            false => t.1.clone(),
        });
        good &= plain(&each.collect::<Vec<_>>().join(" ")) == plain(&want);
    }
    if !good || !left.is_empty() {
        good = runs_on(&parts, &said.texts);
    }
    // The letters alone do not say that a box or a ring stands around them.
    good &= parts.iter().all(|p| p.around == Around::Nothing);
    match (good, said.sure) {
        (true, true) => Verdict::Right,
        (true, false) => Verdict::RightMarked,
        (false, false) => Verdict::WrongMarked,
        (false, true) => Verdict::Wrong,
    }
}

fn without<'a>(parts: &[&'a Part], at: usize) -> Vec<&'a Part> {
    let others = parts.iter().enumerate().filter(|(i, _)| *i != at);
    others.map(|(_, p)| *p).collect()
}

/// A text that goes on from a size into its limit is right when a blank stands between the two. Each part once, nothing left.
fn runs_on(parts: &[&Part], texts: &[(Sides, String)]) -> bool {
    let bare = |p: &&Part| p.around == Around::Nothing && finish(&p.says).is_none();
    if !parts.iter().all(bare) {
        return false;
    }
    if let ([size, limit], [(_, letters)]) = (parts, texts)
        && limit.says.starts_with('±')
    {
        // ± says itself where the limit begins.
        return plain(letters) == plain(&format!("{}{}", size.says, limit.says));
    }
    let (Some(((sides, letters), rest)), false) = (texts.split_first(), parts.is_empty()) else {
        return texts.is_empty() && parts.is_empty();
    };
    let words: Vec<&str> = letters.split_whitespace().collect();
    parts.iter().enumerate().any(|(i, part)| {
        let others = without(parts, i);
        let says = plain(&part.says);
        if plain(letters) == says && middle_in(sides, &part.sides) && runs_on(&others, rest) {
            return true;
        }
        // The part, behind it a blank, and then the limit.
        (1..words.len()).any(|n| {
            let behind = plain(&words[n..].join(" "));
            let limit = |(j, p): (usize, &&Part)| {
                behind == plain(&p.says)
                    && p.sides[0] > part.sides[0]
                    && runs_on(&without(&others, j), rest)
            };
            plain(&words[..n].join(" ")) == says && others.iter().enumerate().any(limit)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: Sides = [0.0, 0.0, 800.0, 800.0];

    fn part(says: &str) -> Part {
        Part::whole(says, WIDE)
    }

    fn small(says: &str, sides: Sides) -> Part {
        Part {
            kind: Kind::Small,
            ..Part::whole(says, sides)
        }
    }

    fn of(parts: &[Part], sure: bool, texts: &[(Sides, &str)]) -> &'static str {
        let texts = texts.iter().map(|(a, t)| (*a, t.to_string())).collect();
        judge(parts, &Said { sure, texts }).name()
    }

    #[test]
    fn a_limit_of_0_beside_a_4_is_not_40() {
        let limit = [1000.0, 300.0, 1400.0, 860.0];
        let limited = [part("2xØ4"), small("0", limit)];
        let both = [0.0, 0.0, 1400.0, 860.0];
        assert_eq!(of(&limited, true, &[(both, "2xØ40")]), "WRONG");
        assert_eq!(of(&limited, true, &[(both, "2x Ø4 0")]), "right");
        assert_eq!(of(&limited, true, &[(WIDE, "2xØ4"), (limit, "0")]), "right");
        assert_eq!(of(&limited, true, &[(WIDE, "2xØ4")]), "WRONG");
    }

    #[test]
    fn the_lower_limit_may_stay_in_the_row_of_its_size_behind_a_blank() {
        let (upper, lower) = ([1000.0, 0.0, 1500.0, 400.0], [1000.0, 500.0, 1500.0, 900.0]);
        let size = [part("36"), small("+0.1", upper), small("-0.2", lower)];
        let row = [0.0, 0.0, 1500.0, 900.0];
        let marked = |row_says, other: (Sides, &str)| of(&size, false, &[(row, row_says), other]);
        assert_eq!(marked("36 -0.2", (upper, "+0.1")), "right, marked");
        assert_eq!(marked("36-0.2", (upper, "+0.1")), "wrong, marked");
        assert_eq!(marked("36 +0.1", (lower, "+0.1")), "wrong, marked");
    }

    #[test]
    fn a_blank_within_a_number_is_wrong_and_so_are_two_texts() {
        assert_eq!(of(&[part("40")], true, &[(WIDE, "4 0")]), "WRONG");
        assert_eq!(of(&[part("4x Ø5")], true, &[(WIDE, "4 x Ø5")]), "right");
        let wide = Part {
            loose: true,
            ..part("2.5")
        };
        let (a, b) = ([0.0, 0.0, 400.0, 800.0], [500.0, 0.0, 800.0, 800.0]);
        assert_eq!(
            of(std::slice::from_ref(&wide), true, &[(WIDE, "2 .5")]),
            "right"
        );
        assert_eq!(of(&[wide], true, &[(a, "2."), (b, "5")]), "WRONG");
    }

    #[test]
    fn plus_minus_needs_no_blank_but_its_place() {
        let size = [part("35.5"), small("±0.1", [1000.0, 0.0, 1500.0, 800.0])];
        let row = [0.0, 0.0, 1500.0, 800.0];
        assert_eq!(of(&size, true, &[(row, "35.5±0.1")]), "right");
        let lost = [(row, "35.5 0.1"), ([1000.0, 0.0, 1100.0, 800.0], "±")];
        assert_eq!(of(&size, true, &lost), "WRONG");
    }

    #[test]
    fn a_sign_and_its_number_are_one_value() {
        let (number, mark) = ([0.0, 0.0, 600.0, 500.0], [0.0, 500.0, 1400.0, 2000.0]);
        let sign = [Part::whole("3.2", number), Part::whole("finish", mark)];
        assert_eq!(of(&sign, false, &[(number, "3.2")]), "wrong, marked");
        assert_eq!(of(&sign, true, &[(number, "3.2"), (mark, "√")]), "right");
        let boxed = Part {
            around: Around::Box,
            ..part("A")
        };
        assert_eq!(of(&[boxed], true, &[(WIDE, "A")]), "WRONG");
    }

    #[test]
    fn nothing_read_is_told_apart() {
        assert_eq!(of(&[part("7")], false, &[(WIDE, "\u{fffd}")]), "nothing");
        assert_eq!(of(&[part("7")], true, &[]), "nothing");
    }
}
