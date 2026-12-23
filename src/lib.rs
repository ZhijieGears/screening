#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod changes;
mod country;
mod entry;
mod error;
mod index;
mod number;
mod question;
mod read;
mod sound;
mod text;
mod weight;
mod words;

pub use changes::Changes;
pub use entry::{Birth, Entry, Id, IdKind, Kind, List, Name, Source};
pub use error::Error;
pub use index::Index;
pub use question::{Fact, Hit, Party, Rules};
