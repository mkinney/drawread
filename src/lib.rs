//! Reads the letters, digits and signs of technical drawings, where the file does not name them: from strokes of a pen, filled
//! shapes, or pixels of a picture. What it is not sure of, it says.
//!
//! ```
//! use drawread::{Page, Reader, Stroke};
//!
//! // A 7 and a 1, each with one stroke of a pen. Places are points from the top left corner, y down.
//! let seven = vec![[20.0, 20.0], [26.0, 20.0], [22.0, 30.0]];
//! let one = vec![[30.0, 22.0], [32.0, 20.0], [32.0, 30.0]];
//! let page = Page {
//!     width: 60.0,
//!     height: 50.0,
//!     strokes: [seven, one].map(|points| Stroke { points, pen: 0.8 }).to_vec(),
//!     ..Page::default()
//! };
//! let reader = Reader::new().expect("the numbers that the crate was built with");
//! for text in reader.read(&page).expect("a small page is never refused").texts {
//!     println!("{} at {:?}, sure: {}", text.letters, text.area, text.is_sure());
//!     println!("  or {:?}, because of {:?}", text.others, text.doubts);
//! }
//! ```
//!
//! Provenance: original code. How it reads: docs/letters.md.

mod alike;
mod alone;
mod arcs;
mod aslant;
mod blobs;
mod both;
mod callout;
mod chain;
mod claim;
mod decimal;
mod door;
mod doubt;
mod draft;
mod ends;
mod form;
mod fraction;
mod frame;
mod gap;
mod heads;
mod ink;
mod joined;
mod judge;
mod kept;
mod limits;
mod line;
mod lines;
mod look;
mod mend;
mod net;
mod once;
mod oneway;
mod paint;
mod paper;
mod pieces;
mod read;
mod rings;
mod row;
mod rows;
mod seam;
mod settle;
mod settled;
mod sheet;
mod signs;
mod slope;
mod stands;
mod stubs;
mod sure;
mod table;
mod through;
mod torn;
mod turn;
mod twice;
mod usual;
mod weak;
mod whole;
mod words;

pub use door::{Answer, Text};
pub use doubt::Doubt;
pub use fraction::odd_fraction;
pub use ink::{Fill, Named, Page, Picture, Refusal, Stroke};
pub use read::Reader;
pub use seam::{Alt, Area, Margin, Point};
pub use table::{Clearance, Drill, Thread, Word, clearances, drills, threads, words};
pub use usual::unusual;
pub use words::near_word;

/// What the teaching of the network and `examples/trace` use. Not for others: it changes without a word.
#[cfg(feature = "inside")]
#[doc(hidden)]
pub mod inside {
    pub mod frame {
        pub use crate::frame::*;
    }
    pub mod judge {
        pub use crate::judge::*;
    }
    pub mod kept {
        pub use crate::kept::*;
    }
    pub mod look {
        pub use crate::look::*;
    }
    pub mod net {
        pub use crate::net::*;
    }
    pub mod read {
        pub use crate::read::*;
    }
    pub mod rows {
        pub use crate::rows::*;
    }
    pub mod sheet {
        pub use crate::sheet::*;
    }
    pub mod signs {
        pub use crate::signs::*;
    }
    pub mod usual {
        pub use crate::usual::*;
    }
}
