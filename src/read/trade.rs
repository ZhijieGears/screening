//! `consolidated.json` of the International Trade Administration: the lists of the Departments of Commerce, State and
//! the Treasury of the United States in one.

use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use super::{Making, fields, iso, sort};
use crate::entry::{Entry, IdKind, Kind, List, Source};
use crate::error::Error;

pub(super) fn read(text: &str) -> Result<List, Error> {
    let mut making = Making::new(Source::UsTrade, None);
    let mut wrong = None;
    let mut reader = serde_json::Deserializer::from_str(text);
    let read = Whole {
        making: &mut making,
        wrong: &mut wrong,
    }
    .deserialize(&mut reader)
    .and_then(|seen| reader.end().map(|()| seen));
    match (wrong, read) {
        (Some(error), _) => Err(error),
        (None, Ok(true)) => making.done(),
        (None, Ok(false)) => Err(Error::UnknownFormat),
        (None, Err(e)) => Err(Error::Damaged(
            text.lines()
                .take(e.line().saturating_sub(1))
                .map(|l| l.len() + 1)
                .sum::<usize>()
                + e.column(),
        )),
    }
}

/// The outermost object; says whether there was a list in it.
struct Whole<'a> {
    making: &'a mut Making,
    wrong: &'a mut Option<Error>,
}

impl<'de> DeserializeSeed<'de> for Whole<'_> {
    type Value = bool;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<bool, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Whole<'_> {
    type Value = bool;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the consolidated screening list")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<bool, A::Error> {
        let mut seen = false;
        while let Some(key) = map.next_key::<String>()? {
            if key == "results" {
                seen = true;
                map.next_value_seed(Results {
                    making: self.making,
                    wrong: self.wrong,
                })?;
            } else {
                map.next_value::<serde::de::IgnoredAny>()?;
            }
        }
        Ok(seen)
    }
}

/// The entries, one after the other: all at once would take ten times the file.
struct Results<'a> {
    making: &'a mut Making,
    wrong: &'a mut Option<Error>,
}

impl<'de> DeserializeSeed<'de> for Results<'_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for Results<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a list of entries")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<(), A::Error> {
        while let Some(value) = all.next_element::<Value>()? {
            if let Err(error) = entry(&value, self.making) {
                *self.wrong = Some(error);
                return Err(serde::de::Error::custom("entry"));
            }
        }
        Ok(())
    }
}

fn entry(value: &Value, making: &mut Making) -> Result<(), Error> {
    let said = |field: &str| {
        value
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
    };
    let many = |field: &str| {
        value
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
    };
    let mut entry = Entry {
        id: said("id").to_owned(),
        since: iso(said("start_date")),
        ..Entry::default()
    };
    for key in value.as_object().into_iter().flat_map(|o| o.keys()) {
        if fields::TRADE.binary_search(&key.as_str()).is_err() {
            making.unknown(key);
        }
    }
    entry.kind = match said("type") {
        "Individual" => Some(Kind::Person),
        "Entity" => Some(Kind::Organisation),
        "Vessel" => Some(Kind::Ship),
        "Aircraft" => Some(Kind::Aircraft),
        "" => None,
        other => {
            making.unknown(other);
            None
        }
    };
    let name = said("name");
    if name.is_empty() {
        // It happens: there is one without a name. Its aliases stand for it, or nothing can be found by it.
        making.unknown("entry without a name");
    }
    // AL-ZOMOR, Abboud: the family name in front, of people only.
    let turned = |name: &str| match name.split_once(", ") {
        Some((family, given)) if entry_is_person(value) => format!("{given} {family}"),
        _ => name.to_owned(),
    };
    entry.name(&turned(name), false, false);
    for alias in many("alt_names").filter_map(Value::as_str) {
        entry.name(&turned(alias), false, false);
    }
    if entry.names.is_empty() {
        return Ok(());
    }
    entry.program(said("source"));
    many("programs")
        .filter_map(Value::as_str)
        .for_each(|p| entry.program(p));
    many("dates_of_birth")
        .filter_map(Value::as_str)
        .for_each(|b| entry.born(b));
    for field in ["nationalities", "citizenships"] {
        many(field)
            .filter_map(Value::as_str)
            .for_each(|c| entry.country(c));
    }
    entry.country(said("country"));
    entry.country(said("vessel_flag"));
    for a in many("addresses") {
        let part = |field: &str| a.get(field).and_then(Value::as_str).unwrap_or("");
        entry.country(part("country"));
        entry.address(&["address", "city", "state", "postal_code", "country"].map(part));
    }
    for i in many("ids") {
        let part = |field: &str| i.get(field).and_then(Value::as_str).unwrap_or("");
        match sort(part("type")) {
            Some(kind) => entry.number(kind, part("number"), part("country")),
            None => entry.remark(part("type"), part("number")),
        }
    }
    entry.number(IdKind::Other, said("call_sign"), "");
    let more = [
        ("Title", "title"),
        ("Vessel type", "vessel_type"),
        ("Owner", "vessel_owner"),
        ("License requirement", "license_requirement"),
        ("License policy", "license_policy"),
        ("Federal Register", "federal_register_notice"),
        ("Until", "end_date"),
        ("", "remarks"),
    ];
    more.iter()
        .for_each(|(what, field)| entry.remark(what, said(field)));
    making.add(entry)
}

fn entry_is_person(value: &Value) -> bool {
    value.get("type").and_then(Value::as_str) == Some("Individual")
}
