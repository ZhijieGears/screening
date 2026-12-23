//! The lists as their publishers write them.

mod canada;
mod eu;
mod fields;
mod swiss;
mod trade;
mod treasury;
mod treasury_long;
mod uk;
mod un;
mod xml;

use std::collections::HashSet;

use jiff::civil::Date;

use crate::country::country;
use crate::entry::{Birth, Entry, Id, IdKind, List, Name, Source};
use crate::error::Error;

/// More bytes than this no list has; the longest has 130 million.
const LONGEST: usize = 600_000_000;
/// More entries than this no list has; the longest has 26,000.
const MOST: usize = 1_000_000;

impl List {
    /// Reads a list as it was published, whichever it is. Fails if it is not whole: half a list would let people
    /// through without anybody knowing.
    pub fn read(file: &[u8]) -> Result<Self, Error> {
        if file.len() > LONGEST {
            return Err(Error::TooLarge("file"));
        }
        let file = file.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(file);
        let text = std::str::from_utf8(file).map_err(|e| Error::Damaged(e.valid_up_to()))?;
        if text.trim_start().starts_with('{') {
            return trade::read(text);
        }
        let root = xml::root(text).ok_or(Error::UnknownFormat)?;
        match root.name.as_str() {
            "sdnList" => treasury::read(text),
            "Sanctions" => treasury_long::read(text),
            "CONSOLIDATED_LIST" => un::read(text, &root),
            "Designations" => uk::read(text),
            "export" => eu::read(text, &root),
            "swiss-sanctions-list" => swiss::read(text, &root),
            "data-set" => canada::read(text),
            _ => Err(Error::UnknownFormat),
        }
    }
}

/// A list being read.
struct Making {
    list: List,
    ids: HashSet<String>,
    unknown: HashSet<String>,
}

impl Making {
    fn new(source: Source, date: Option<Date>) -> Self {
        let list = List {
            source,
            date,
            entries: Vec::new(),
            unknown: Vec::new(),
        };
        Self {
            list,
            ids: HashSet::new(),
            unknown: HashSet::new(),
        }
    }

    /// Something in the file nobody told us about, once.
    fn unknown(&mut self, what: &str) {
        if self.unknown.len() < 1000 && self.unknown.insert(what.to_owned()) {
            self.list.unknown.push(what.to_owned());
        }
    }

    /// Puts an entry on the list. One without a name or a number of its own says that the file is not what it should be.
    fn add(&mut self, mut entry: Entry) -> Result<(), Error> {
        if self.list.entries.len() == MOST {
            return Err(Error::TooLarge("entries"));
        }
        let mut seen = HashSet::new();
        entry.names.retain(|n| seen.insert(n.text.clone()));
        let mut seen = HashSet::new();
        entry.countries.retain(|c| seen.insert(c.clone()));
        let mut seen = HashSet::new();
        entry.addresses.retain(|c| seen.insert(c.clone()));
        entry.births.dedup();
        entry.ids.dedup();
        if entry.names.is_empty() || entry.id.is_empty() {
            return Err(Error::Incomplete(
                self.list.entries.len() + 1,
                self.list.entries.len(),
            ));
        }
        // The same number twice happens in one of the lists. Both stay, or somebody would be missing.
        let id = entry.id.clone();
        let mut nth = 2;
        while !self.ids.insert(entry.id.clone()) {
            entry.id = format!("{id}#{nth}");
            nth += 1;
        }
        self.list.entries.push(entry);
        Ok(())
    }

    fn done(self) -> Result<List, Error> {
        // An empty list is no list: somebody would be let through by it.
        if self.list.entries.is_empty() {
            return Err(Error::Incomplete(1, 0));
        }
        Ok(self.list)
    }
}

impl Entry {
    fn name(&mut self, text: &str, weak: bool, former: bool) {
        let text = tidy(text);
        if text.chars().any(char::is_alphanumeric) {
            self.names.push(Name { text, weak, former });
        }
    }

    fn country(&mut self, written: &str) {
        self.countries.extend(country(written));
    }

    fn number(&mut self, kind: IdKind, value: &str, of: &str) {
        let value = tidy(value);
        if !value.is_empty() {
            self.ids.push(Id {
                kind,
                value,
                country: country(of),
            });
        }
    }

    /// Days of birth: "1972-08-26 or 1974-05-31" are two.
    fn born(&mut self, written: &str) {
        self.births.extend(written.split(" or ").filter_map(birth));
    }

    /// A remark, on a line of its own.
    fn remark(&mut self, what: &str, text: &str) {
        let text = tidy(text);
        if text.is_empty() {
            return;
        }
        if !self.remarks.is_empty() {
            self.remarks.push('\n');
        }
        if !what.is_empty() {
            self.remarks
                .push_str(what.trim_end_matches([':', '-', ' ']));
            self.remarks.push_str(": ");
        }
        self.remarks.push_str(&text);
    }

    fn program(&mut self, text: &str) {
        let text = tidy(text);
        if !text.is_empty() && !self.programs.contains(&text) {
            self.programs.push(text);
        }
    }

    fn address(&mut self, parts: &[&str]) {
        let line = join(parts, ", ");
        if !line.is_empty() {
            self.addresses.push(line);
        }
    }
}

/// One blank between words, none around.
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn join(parts: &[&str], between: &str) -> String {
    let mut line = String::new();
    for part in parts {
        let part = part.trim();
        if part.is_empty() || part == "-" {
            continue;
        }
        if !line.is_empty() {
            line.push_str(between);
        }
        line.push_str(part);
    }
    line
}

/// The sort of a number by what a list calls it; `None` if it is no number but something to be told.
fn sort(called: &str) -> Option<IdKind> {
    let called = called.trim().to_lowercase();
    let has = |part: &str| called.contains(part);
    Some(match called.as_str() {
        _ if has("digital currency address") => IdKind::Wallet,
        _ if has("passport") || has("travel document") => IdKind::Passport,
        _ if has("vessel registration identification") || called == "imo" => IdKind::Imo,
        _ if has("mmsi") => IdKind::Mmsi,
        _ if has("swift") || has("bic") => IdKind::Bic,
        _ if has("aircraft") && (has("number") || has("serial") || has("transponder")) => {
            IdKind::Aircraft
        }
        _ if has("aircraft") || has("vessel") => return None,
        _ if has("email") => IdKind::Email,
        _ if has("website") => IdKind::Website,
        _ if has("phone") => IdKind::Phone,
        "c.u.r.p."
        | "cedula no."
        | "ssn"
        | "d.n.i."
        | "n.i.e."
        | "c.i.n."
        | "tarjeta de identidad"
        | "numero de identidad" => IdKind::National,
        _ if has("national id")
            || has("national foreign id")
            || has("personal id")
            || has("id card")
            || has("identification card") =>
        {
            IdKind::National
        }
        _ if has("kenyan id")
            || has("citizen's card")
            || has("uae identification")
            || has("birth certificate")
            || has("cnp (") =>
        {
            IdKind::National
        }
        _ if has("tax")
            || has("v.a.t")
            || has("fiscal")
            || has("fein")
            || has("identificacao tributaria") =>
        {
            IdKind::Tax
        }
        "r.f.c." | "rfc" | "nit #" | "ruc #" | "rif #" | "c.i.f." | "n.i.f." | "c.u.i.t."
        | "rtn" | "c.u.i." => IdKind::Tax,
        _ if has("registration")
            || has("registry")
            || has("company number")
            || has("commerc")
            || has("chamber of comm") =>
        {
            IdKind::Company
        }
        _ if has("folio mercantil")
            || has("matricula mercantil")
            || has("credit code")
            || has("enterprise number") =>
        {
            IdKind::Company
        }
        _ if has("economic register")
            || has("legal entity number")
            || has("business number")
            || has("trade license") =>
        {
            IdKind::Company
        }
        _ if has("d-u-n-s")
            || has("incorporation")
            || has("c.r. no")
            || has("organization code")
            || has("entity code") =>
        {
            IdKind::Company
        }
        _ if has("number")
            || has(" no.")
            || has(" code")
            || has("license")
            || has("bik")
            || has("identification")
            || has("isin")
            || has("ticker") =>
        {
            IdKind::Other
        }
        "c.u.i.p."
        | "i.f.e."
        | "credencial electoral"
        | "cartilla de servicio militar nacional" => IdKind::Other,
        _ => return None,
    })
}

/// A day, a month, a year or some years, as lists write them.
fn birth(written: &str) -> Option<Birth> {
    // It asks itself for both ends of "1960 to 1965".
    if written.len() > 80 {
        return None;
    }
    let mut text = written.trim().to_lowercase();
    let mut about = false;
    for word in ["circa", "approximately", "approx.", "about", "ca."] {
        if let Some(rest) = text.strip_prefix(word) {
            about = true;
            text = rest.trim().to_owned();
        }
    }
    let ends = |from: &str, to: &str| {
        let (a, b) = (birth(from)?, birth(to)?);
        (a.from <= b.to).then_some(Birth {
            from: a.from,
            to: b.to,
            about: about || a.about || b.about,
        })
    };
    for between in [" to ", " - ", " and "] {
        if let Some((from, to)) = text.split_once(between) {
            return ends(from, to);
        }
    }
    if text.len() == 9
        && let Some((from, to)) = text.split_once('-')
    {
        return ends(from, to);
    }
    let parts: Vec<&str> = text
        .split(['-', '/', '.', ' ', ','])
        .filter(|p| !p.is_empty())
        .collect();
    let year = |p: &str| {
        if p.len() == 4 {
            p.parse::<i16>().ok()
        } else {
            None
        }
    };
    let month = |p: &str| match p.parse::<i8>() {
        Ok(n) => (1..=12).contains(&n).then_some(n),
        Err(_) => {
            let months = [
                "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
            ];
            (1..)
                .zip(months)
                .find(|(_, m)| p.starts_with(m))
                .map(|(n, _)| n)
        }
    };
    let made = match parts.as_slice() {
        [y] => Birth::year(year(y)?),
        [m, y] if year(y).is_some() => match month(m) {
            Some(m) => Birth::month(year(y)?, m),
            None => Birth::year(year(y)?),
        },
        [y, m] => Birth::month(year(y)?, month(m)?),
        [y, m, d] if year(y).is_some() => Date::new(year(y)?, month(m)?, d.parse().ok()?)
            .ok()
            .map(Birth::day),
        // 14/02/1965, dd/02/1965, dd/mm/1965
        [d, m, y] => match (d.parse::<i8>().ok().filter(|&d| d > 0), month(m)) {
            (Some(d), Some(m)) => Date::new(year(y)?, m, d).ok().map(Birth::day),
            (None, Some(m)) => Birth::month(year(y)?, m),
            (_, None) => Birth::year(year(y)?),
        },
        _ => None,
    }?;
    Some(Birth { about, ..made })
}

/// The day at the beginning of a day and time, by ISO 8601.
fn iso(text: &str) -> Option<Date> {
    text.trim().get(..10)?.parse().ok()
}

/// 22/12/2026 the British way, 12/22/2026 the American one.
fn slashed(text: &str, american: bool) -> Option<Date> {
    let mut parts = text.trim().split('/').map(|p| p.parse::<i16>().ok());
    let (a, b, year) = (parts.next()??, parts.next()??, parts.next()??);
    let (day, month) = if american { (b, a) } else { (a, b) };
    Date::new(year, month.try_into().ok()?, day.try_into().ok()?).ok()
}
