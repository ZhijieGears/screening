//! What the crate promises, on lists made up for it. Nobody in them exists.
#![allow(
    missing_docs,
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test may end so"
)]

mod asking;
mod formats;
mod names;
mod wild;

use screening::{Entry, Index, List, Name, Party, Rules, Source};

/// A list of these names, each an entry; its number is its place.
pub fn list(names: &[&str]) -> List {
    let entries = names.iter().enumerate().map(|(i, n)| Entry {
        id: i.to_string(),
        names: vec![Name::new(*n)],
        ..Entry::default()
    });
    List {
        source: Source::Other("made up".into()),
        date: None,
        entries: entries.collect(),
        unknown: vec![],
    }
}

pub fn named(name: &str) -> Party {
    Party {
        names: vec![name.into()],
        ..Party::default()
    }
}

/// How alike two names are, 0 if not at all.
pub fn score(a: &str, b: &str) -> u8 {
    let index = Index::new(vec![list(&[b])]).unwrap();
    index
        .check(
            &named(a),
            &Rules {
                least: 1,
                ..Rules::default()
            },
        )
        .unwrap()
        .first()
        .map_or(0, |h| h.score)
}
