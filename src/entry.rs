use jiff::civil::Date;

/// A list as it was published, or one of your own.
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    /// Who published it.
    pub source: Source,
    /// The day it says it is of.
    pub date: Option<Date>,
    /// Who is on it, in its order.
    pub entries: Vec<Entry>,
    /// What stands in the file and was not understood, each once: a new kind of list or field.
    pub unknown: Vec<String>,
}

/// Who published a list.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// The Treasury of the United States: the SDN list and the consolidated one.
    UsTreasury,
    /// The Department of Commerce of the United States: a dozen lists of three ministries in one, for exports.
    UsTrade,
    /// The Security Council of the United Nations.
    UnitedNations,
    /// The European Union.
    EuropeanUnion,
    /// The United Kingdom.
    UnitedKingdom,
    /// Switzerland.
    Switzerland,
    /// Canada.
    Canada,
    /// Another one, or your own, by the name you give it.
    Other(String),
}

/// Somebody or something on a list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    /// What the list calls it by; unique within a list.
    pub id: String,
    /// `None` if the list does not say.
    pub kind: Option<Kind>,
    /// All names, the main one first.
    pub names: Vec<Name>,
    /// Days of birth, often several that are only presumed. Of a ship or a company nothing.
    pub births: Vec<Birth>,
    /// Nationalities, or where it is registered or has an address: two capital letters by ISO 3166, or as written if
    /// that is no country known here.
    pub countries: Vec<String>,
    /// Passports, tax numbers, numbers of ships, wallets.
    pub ids: Vec<Id>,
    /// Each in one line.
    pub addresses: Vec<String>,
    /// Why it is there: the programme, the regulation or the list within the list.
    pub programs: Vec<String>,
    /// Since when it is listed.
    pub since: Option<Date>,
    /// What else the list says, for the person who decides.
    pub remarks: String,
}

/// What something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A human.
    Person,
    /// A company, an authority, a group.
    Organisation,
    /// A ship.
    Ship,
    /// An aircraft.
    Aircraft,
}

/// A name of somebody.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Name {
    /// In whatever script, given names before the family name where the list says which is which.
    pub text: String,
    /// The list itself says that many others have it, or that it is only a nickname.
    pub weak: bool,
    /// No longer used.
    pub former: bool,
}

/// A day of birth, as exactly as it is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Birth {
    /// The first day it can be: of `1965` the first of January.
    pub from: Date,
    /// The last one.
    pub to: Date,
    /// The list says "about".
    pub about: bool,
}

/// A number or address that only one has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Id {
    /// What it is.
    pub kind: IdKind,
    /// As written.
    pub value: String,
    /// Of which country, like [`Entry::countries`].
    pub country: Option<String>,
}

/// What sort of number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdKind {
    /// Of a passport.
    Passport,
    /// Of a card or register of persons.
    National,
    /// Of a taxpayer.
    Tax,
    /// Of a company in a register.
    Company,
    /// Of a ship at the IMO, seven digits that stay with it.
    Imo,
    /// Of a ship's radio.
    Mmsi,
    /// Of a bank: SWIFT, BIC.
    Bic,
    /// Of a legal entity: LEI.
    Lei,
    /// Where cryptocurrency is sent.
    Wallet,
    /// On the tail of an aircraft, or its maker's.
    Aircraft,
    /// An address for e-mail.
    Email,
    /// Of a telephone.
    Phone,
    /// On the web.
    Website,
    /// Another number.
    Other,
}

impl Birth {
    /// On this day.
    pub fn day(day: Date) -> Self {
        Self {
            from: day,
            to: day,
            about: false,
        }
    }

    /// In this year; `None` for one that is none.
    pub fn year(year: i16) -> Option<Self> {
        Self::years(year, year)
    }

    /// In one of these years.
    pub fn years(from: i16, to: i16) -> Option<Self> {
        if !(1..=9999).contains(&from) || from > to {
            return None;
        }
        Some(Self {
            from: Date::new(from, 1, 1).ok()?,
            to: Date::new(to, 12, 31).ok()?,
            about: false,
        })
    }

    /// In this month.
    pub fn month(year: i16, month: i8) -> Option<Self> {
        let from = Date::new(year, month, 1).ok()?;
        Some(Self {
            from,
            to: from.last_of_month(),
            about: false,
        })
    }

    /// How many days lie between the two at least: 0 if they may be the same.
    pub(crate) fn apart(&self, other: &Self) -> i64 {
        let gap = |a: Date, b: Date| {
            a.until((jiff::Unit::Day, b))
                .map_or(i64::MAX, |s| i64::from(s.get_days()))
        };
        if self.to < other.from {
            gap(self.to, other.from)
        } else if other.to < self.from {
            gap(other.to, self.from)
        } else {
            0
        }
    }
}

impl Name {
    /// A name used now and good to go by.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            weak: false,
            former: false,
        }
    }
}
