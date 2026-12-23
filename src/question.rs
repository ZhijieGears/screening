use crate::entry::{Birth, Entry, IdKind, Kind, Source};
use crate::error::Error;

/// Whom you want to know about.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Party {
    /// All names you know, at most 50, in whatever script.
    pub names: Vec<String>,
    /// What it is, if you know. People and companies are then not held for ships.
    pub kind: Option<Kind>,
    /// Of a person.
    pub birth: Option<Birth>,
    /// Nationality, seat, address: by code or in English.
    pub countries: Vec<String>,
    /// Numbers, and what they are, if you know.
    pub ids: Vec<(Option<IdKind>, String)>,
}

/// What to look for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// From 1 to 100: names less alike are not told.
    pub least: u8,
    /// Whether names count that the list itself calls weak.
    pub weak: bool,
    /// So many hits at most, the likeliest. As many hits as this mean that there may be more.
    pub most: usize,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            least: 80,
            weak: true,
            most: 100,
        }
    }
}

/// Somebody on a list whom this may be. A person decides whether it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit<'a> {
    /// On which list.
    pub source: &'a Source,
    /// Who.
    pub entry: &'a Entry,
    /// Which names are alike: of [`Party::names`] and of [`Entry::names`].
    pub name: Option<(u32, u32)>,
    /// Which of [`Entry::ids`] is the same.
    pub id: Option<u32>,
    /// How alike the names are, up to 100. 0 if only a number is the same.
    pub score: u8,
    /// What else speaks for it and against it.
    pub facts: Vec<Fact>,
}

/// What besides name and number is known of both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    /// Born on the same day.
    SameBirth,
    /// The list knows only a year or some years, and it may be.
    PossibleBirth,
    /// Born on another day: so many days apart at least.
    OtherBirth(i64),
    /// They have a country in common.
    SameCountry,
    /// They have none in common.
    OtherCountry,
    /// One is a person, the other a company.
    OtherKind,
}

impl Hit<'_> {
    /// In which order to look at them: the score, with what the facts add and take. The same number is 200.
    pub fn rank(&self) -> i32 {
        let facts = self.facts.iter().map(|fact| match fact {
            Fact::SameBirth => 20,
            Fact::PossibleBirth => 5,
            Fact::OtherBirth(0..=366) => -5,
            Fact::OtherBirth(_) => -25,
            Fact::SameCountry => 5,
            Fact::OtherCountry => -5,
            Fact::OtherKind => -20,
        });
        i32::from(self.score) + facts.sum::<i32>() + if self.id.is_some() { 200 } else { 0 }
    }
}

/// Letters in a name at most.
const LONGEST: usize = 1000;

impl Rules {
    pub(crate) fn check(&self) -> Result<(), Error> {
        match self {
            Self {
                least: 0 | 101.., ..
            } => Err(Error::BadInput("least")),
            Self { most: 0, .. } => Err(Error::BadInput("most")),
            _ => Ok(()),
        }
    }
}

impl Party {
    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.names.len() > 50 {
            return Err(Error::TooLarge("names"));
        }
        if self.ids.len() > 100 {
            return Err(Error::TooLarge("ids"));
        }
        if self.names.iter().any(|n| n.len() > LONGEST)
            || self.ids.iter().any(|(_, v)| v.len() > LONGEST)
        {
            return Err(Error::TooLarge("name"));
        }
        // Nobody asked for is nobody found, and that would read like "not on a list".
        let named = self.names.iter().any(|n| !crate::text::words(n).is_empty());
        if named
            || self
                .ids
                .iter()
                .any(|(k, v)| !crate::number::asked(*k, v).is_empty())
        {
            Ok(())
        } else {
            Err(Error::BadInput("names"))
        }
    }
}
