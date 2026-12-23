use std::collections::HashMap;
use std::hash::Hasher;

use crate::entry::{Entry, List};
use crate::words::Fnv;

/// What a new list has that the one before had not. Ask again about your customers for those who were added or changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// [`Entry::id`] of those who are new.
    pub added: Vec<String>,
    /// Of those of whom something is different: a name more, another passport, another remark.
    pub changed: Vec<String>,
    /// Of those who are gone.
    pub removed: Vec<String>,
}

impl List {
    /// What is different from the list before, in the order of the lists.
    pub fn changes_since(&self, before: &Self) -> Changes {
        let mut old: HashMap<&str, &Entry> =
            before.entries.iter().map(|e| (e.id.as_str(), e)).collect();
        let mut changes = Changes::default();
        for entry in &self.entries {
            match old.remove(entry.id.as_str()) {
                None => changes.added.push(entry.id.clone()),
                Some(was) if was != entry => changes.changed.push(entry.id.clone()),
                Some(_) => {}
            }
        }
        changes.removed = before
            .entries
            .iter()
            .filter(|e| old.contains_key(e.id.as_str()))
            .map(|e| e.id.clone())
            .collect();
        changes
    }
}

impl Entry {
    /// A number for all that tells who this is: kind, names, births, countries and numbers. Keep it with your decision
    /// that a customer is somebody else. As long as it is the same the decision holds; if not, decide again.
    pub fn mark(&self) -> u64 {
        let mut mark = Fnv::default();
        let mut put = |text: &str| {
            mark.write(text.as_bytes());
            mark.write(&[0xff]);
        };
        put(self.kind.map_or("", |k| match k {
            crate::Kind::Person => "person",
            crate::Kind::Organisation => "organisation",
            crate::Kind::Ship => "ship",
            crate::Kind::Aircraft => "aircraft",
        }));
        // Another order says nothing new.
        let mut all: Vec<String> = self
            .names
            .iter()
            .map(|n| format!("n{}", n.text.to_lowercase()))
            .collect();
        all.extend(
            self.births
                .iter()
                .map(|b| format!("b{} {} {}", b.from, b.to, b.about)),
        );
        all.extend(self.countries.iter().map(|c| format!("c{c}")));
        all.extend(self.ids.iter().map(|i| format!("i{}", i.value)));
        all.sort_unstable();
        all.dedup();
        all.iter().for_each(|one| put(one));
        mark.finish()
    }
}
