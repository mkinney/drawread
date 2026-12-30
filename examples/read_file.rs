//! Reads one real file with this slice and prints one line of JSON: each text with its place on the page of the file (in
//! points from its top left corner), its height, its angle, whether it is sure, its doubts and what else it can be.
//!
//!     cargo run --release --example read_file -- FILE [PAGE] [--seconds 120] [--try QUARTERS DEGREES]
//!
//! FILE is a PDF (PAGE counts from 1), a PNG or a JPEG. It opens this one file and nothing else, and has no network.
//! A page of a PDF is painted and read as a picture: the letters that the PDF names are not used here, slice 1 hands
//! them on. Time has a limit (`--seconds`), and memory by the limits of `file/load.rs`. `--try` turns the picture first, by
//! quarter turns with the clock and by degrees: to try whether a sheet that lies so is read as one that stands upright.
//! Provenance: original code.

#[path = "file/load.rs"]
mod load;
#[path = "file/out.rs"]
mod out;
#[path = "file/upright.rs"]
mod upright;

use load::Grey;
use pdf2sc_letters::doubt::Doubt;
use pdf2sc_letters::ink::{Page, Picture};
use pdf2sc_letters::read::{Read, Reader};
use std::sync::mpsc;
use std::time::{Duration, Instant};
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
    pub read: Read,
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

fn work(file: &str, number: usize, tried: Option<(i32, f64)>) -> Result<Done, String> {
    let size = std::fs::metadata(file).map_err(|e| format!("cannot be opened: {e}"))?;
    if size.len() > load::MOST_BYTES as u64 {
        return Err(load::Why::TooLarge.said().to_string());
    }
    let bytes = std::fs::read(file).map_err(|e| format!("cannot be opened: {e}"))?;
    let mut first = load::load(&bytes, number).map_err(|why| why.said().to_string())?;
    if let Some((turns, degrees)) = tried {
        first = level(&quarters(&first, turns).0, -degrees).0;
    }
    drop(bytes);
    let reader = Reader::new().ok_or("the numbers of this slice are broken")?;
    let by = askew(&first);
    let (mut grey, mut back) = level(&first, by);
    let refused = |why| format!("the page is not read: {why:?}");
    let mut read = reader.read(&page_of(&grey)).map_err(refused)?;
    let mut turned = 0;
    // A sheet on its side or on its head: most of its sure letters say so. Twice at most.
    for _ in 0..2 {
        // A row that reads only from its other end has the mark `Turned` and no other: it counts too.
        let turned_only = |t: &&pdf2sc_letters::read::Found| {
            let doubts = t.claim.doubts().iter();
            doubts.clone().all(|d| d.what == Doubt::Turned) && !t.named
        };
        let rows = read.texts.iter().filter(turned_only);
        let count = |t: &pdf2sc_letters::read::Found| t.claim.value().letters.chars().count();
        let rows: Vec<(f64, usize)> = rows.map(|t| (t.turned, count(t))).collect();
        let more = most_turned(&rows.into_iter().filter(|r| r.1 > 1).collect::<Vec<_>>());
        if more == 0 {
            break;
        }
        let (next, step) = quarters(&grey, more);
        (grey, back, turned) = (next, after(&back, &step), turned + more);
        read = reader.read(&page_of(&grey)).map_err(refused)?;
    }
    Ok(Done {
        read,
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seconds = args.iter().position(|a| a == "--seconds");
    let limit = seconds
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok());
    let limit: u64 = limit.unwrap_or(LONGEST);
    let tries = args.iter().position(|a| a == "--try");
    let number_at = |i: usize| args.get(i).and_then(|s| s.parse::<f64>().ok());
    let tried = tries.and_then(|i| Some((number_at(i + 1)? as i32, number_at(i + 2)?)));
    let option = |k: usize| {
        seconds.is_some_and(|i| k == i || k == i + 1)
            || tries.is_some_and(|i| (i..i + 3).contains(&k))
    };
    let plain = args.iter().enumerate().filter(|(k, _)| !option(*k));
    let plain: Vec<&String> = plain.map(|(_, a)| a).collect();
    let Some(file) = plain.first().map(|f| f.to_string()) else {
        eprintln!("read_file FILE [PAGE] [--seconds 120] [--try QUARTERS DEGREES]");
        std::process::exit(2);
    };
    let number: usize = plain.get(1).and_then(|n| n.parse().ok()).unwrap_or(1);
    let name = std::path::Path::new(&file).file_name();
    let name = name
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let start = Instant::now();
    let (send, receive) = mpsc::channel();
    let asked = file.clone();
    // The work runs beside the clock: a file that takes too long ends with a sentence, not with a wait.
    std::thread::spawn(move || {
        let _ = send.send(work(&asked, number.saturating_sub(1), tried));
    });
    let done = match receive.recv_timeout(Duration::from_secs(limit)) {
        Ok(done) => done,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            Err(format!("it takes longer than {limit} seconds"))
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err("the file could not be read to its end".to_string())
        }
    };
    let seconds = start.elapsed().as_secs_f64();
    match done {
        Ok(done) => println!("{}", out::line(&name, number, seconds, &done)),
        Err(why) => {
            println!("{}", out::refused(&name, number, &why));
            std::process::exit(1);
        }
    }
}
