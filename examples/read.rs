//! Reads one picture and prints each text with its place on the page (points from the top left corner), its angle, and what is
//! doubtful about it.
//!
//!     cargo run --release --example read -- FILE.png [--json] [--seconds 120]
//!
//! It opens this one file and nothing else, and has no network. Time has a limit (`--seconds`), and memory by the limits of
//! `file/load.rs`. `--json` prints one line of JSON (docs/letters.md says what is in it).
//! Provenance: original code.

#[path = "file/json.rs"]
mod json;
#[path = "file/load.rs"]
mod load;
#[path = "file/out.rs"]
mod out;
#[path = "file/upright.rs"]
mod upright;

use drawread::{Answer, Doubt, Page, Picture, Reader, Text};
use load::Grey;
use std::sync::mpsc;
use std::time::Duration;
use upright::{Back, after, askew, level, most_turned, quarters};

/// Seconds: a file that takes longer is given up.
const LONGEST: u64 = 120;

fn page_of(grey: &Grey) -> Page {
    let step = 72.0 / grey.dpi;
    Page {
        width: grey.w as f64 * step,
        height: grey.h as f64 * step,
        pictures: vec![Picture {
            w: grey.w,
            h: grey.h,
            grey: grey.v.clone(),
            to_page: [step, 0.0, 0.0, step, step / 2.0, step / 2.0],
        }],
        ..Page::default()
    }
}

/// What was read, and how the picture was turned for it.
pub struct Done {
    pub answer: Answer,
    /// Pixels of the file for one pixel of what was read.
    pub back: Back,
    /// Quarter turns with the clock, and degrees with the clock, by which the picture was turned to stand upright.
    pub quarters: i32,
    pub askew: f64,
    pub dpi: f64,
    pub dpi_known: bool,
    /// Points: the page of the file.
    pub size: [f64; 2],
}

fn work(file: &str) -> Result<Done, String> {
    let size = std::fs::metadata(file).map_err(|e| format!("cannot be opened: {e}"))?;
    if size.len() > load::MOST_BYTES as u64 {
        return Err(load::Why::TooLarge.said().to_string());
    }
    let bytes = std::fs::read(file).map_err(|e| format!("cannot be opened: {e}"))?;
    let first = load::load(&bytes).map_err(|why| why.said().to_string())?;
    drop(bytes);
    let reader = Reader::new().ok_or("the numbers of this crate are broken")?;
    let by = askew(&first);
    let (mut grey, mut back) = level(&first, by);
    let refused = |why| format!("the page is not read: {why:?}");
    let mut answer = reader.read(&page_of(&grey)).map_err(refused)?;
    let mut turned = 0;
    // A sheet on its side or on its head: most of its sure letters say so. Twice at most.
    for _ in 0..2 {
        // A row that reads only from its other end has the mark `Turned` and no other: it counts too.
        let turned_only = |t: &&Text| t.doubts.iter().all(|d| *d == Doubt::Turned) && !t.named;
        let rows = answer.texts.iter().filter(turned_only);
        let rows = rows.map(|t| (t.angle, t.letters.chars().count()));
        let more = most_turned(&rows.filter(|r| r.1 > 1).collect::<Vec<_>>());
        if more == 0 {
            break;
        }
        let (next, step) = quarters(&grey, more);
        (grey, back, turned) = (next, after(&back, &step), turned + more);
        answer = reader.read(&page_of(&grey)).map_err(refused)?;
    }
    Ok(Done {
        answer,
        back,
        quarters: turned.rem_euclid(4),
        askew: if back == upright::SAME || by.abs() < 0.1 {
            0.0
        } else {
            by
        },
        dpi: first.dpi,
        dpi_known: first.dpi_known,
        size: [
            first.w as f64 * 72.0 / first.dpi,
            first.h as f64 * 72.0 / first.dpi,
        ],
    })
}

/// The work runs beside the clock: a file that takes too long ends with a sentence, not with a wait.
fn in_time(file: &str, limit: u64) -> Result<Done, String> {
    let (send, receive) = mpsc::channel();
    let file = file.to_string();
    std::thread::spawn(move || {
        let _ = send.send(work(&file));
    });
    receive
        .recv_timeout(Duration::from_secs(limit))
        .unwrap_or_else(|why| match why {
            mpsc::RecvTimeoutError::Timeout => Err(format!("it takes longer than {limit} seconds")),
            mpsc::RecvTimeoutError::Disconnected => {
                Err("the file could not be read to its end".to_string())
            }
        })
}

fn main() {
    let (mut file, mut json, mut limit) = (None, false, Some(LONGEST));
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--json" => json = true,
            "--seconds" => limit = args.next().and_then(|n| n.parse().ok()),
            _ => file = Some(arg),
        }
    }
    let (Some(file), Some(limit)) = (file, limit) else {
        eprintln!("read FILE.png [--json] [--seconds {LONGEST}]");
        std::process::exit(2);
    };
    let name = std::path::Path::new(&file).file_name();
    let name = name.map(|n| n.to_string_lossy().into_owned());
    let name = name.unwrap_or_default();
    match (in_time(&file, limit), json) {
        (Ok(done), true) => println!("{}", out::line(&name, &done)),
        (Ok(done), false) => println!("{}", out::table(&done)),
        (Err(why), json) => {
            if json {
                println!("{}", out::refused(&name, &why));
            }
            eprintln!("{name}: {why}");
            std::process::exit(1);
        }
    }
}
