//! `sdn_advanced.xml` and `cons_advanced.xml` of the Treasury of the United States: the same people, with their names
//! in their own scripts, too.

use std::collections::HashMap;

use jiff::civil::Date;

use super::{Making, fields, sort, xml};
use crate::entry::{Birth, Entry, IdKind, Kind, List, Source};
use crate::error::Error;

type Table = HashMap<String, String>;

pub(super) fn read(text: &str) -> Result<List, Error> {
    let mut making = Making::new(Source::UsTreasury, None);
    // What numbers stand for: countries, places, sorts of numbers and of features.
    let (mut countries, mut documents, mut features, mut details, mut lists) = (
        Table::new(),
        Table::new(),
        Table::new(),
        Table::new(),
        Table::new(),
    );
    let mut kinds: HashMap<String, Option<Kind>> = HashMap::new();
    let mut places: HashMap<String, (String, String)> = HashMap::new();
    let mut numbers: HashMap<String, Vec<(String, String, String)>> = HashMap::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    let wanted = [
        "DateOfIssue",
        "Country",
        "IDRegDocType",
        "FeatureType",
        "DetailReference",
        "List",
        "PartySubType",
        "Location",
        "IDRegDocument",
        "DistinctParty",
        "SanctionsEntry",
    ];
    let odd = xml::records(text, &wanted, fields::TREASURY_LONG, |node| {
        let keep = |table: &mut Table| {
            table.insert(node.get("ID").to_owned(), node.text().to_owned());
        };
        match node.name.as_str() {
            "DateOfIssue" => making.list.date = day(node),
            "Country" => {
                countries.insert(
                    node.get("ID").to_owned(),
                    if node.get("ISO2").is_empty() {
                        node.text()
                    } else {
                        node.get("ISO2")
                    }
                    .to_owned(),
                );
            }
            "IDRegDocType" => keep(&mut documents),
            "FeatureType" => keep(&mut features),
            "DetailReference" => keep(&mut details),
            "List" => keep(&mut lists),
            "PartySubType" => {
                let kind = match (node.get("PartyTypeID"), node.text()) {
                    ("1", _) => Some(Kind::Person),
                    ("2", _) => Some(Kind::Organisation),
                    (_, "Vessel") => Some(Kind::Ship),
                    (_, "Aircraft") => Some(Kind::Aircraft),
                    (_, other) => {
                        making.unknown(other);
                        None
                    }
                };
                kinds.insert(node.get("ID").to_owned(), kind);
            }
            "Location" => {
                let code = node
                    .all("LocationCountry")
                    .first()
                    .map_or("", |c| c.get("CountryID"));
                let code = countries.get(code).cloned().unwrap_or_default();
                let parts: Vec<&str> = node
                    .all("LocationPart/LocationPartValue/Value")
                    .iter()
                    .map(|v| v.text())
                    .collect();
                places.insert(node.get("ID").to_owned(), (super::join(&parts, ", "), code));
            }
            "IDRegDocument" => {
                let called = documents
                    .get(node.get("IDRegDocTypeID"))
                    .cloned()
                    .unwrap_or_default();
                let of = countries
                    .get(node.get("CountryID"))
                    .or_else(|| countries.get(node.get("IssuedBy-CountryID")))
                    .cloned()
                    .unwrap_or_default();
                numbers
                    .entry(node.get("IdentityID").to_owned())
                    .or_default()
                    .push((called, node.said("IDRegistrationNo").to_owned(), of));
            }
            "DistinctParty" => {
                let mut entry = Entry {
                    id: node.get("FixedRef").to_owned(),
                    ..Entry::default()
                };
                for profile in node.all("Profile") {
                    entry.kind = kinds.get(profile.get("PartySubTypeID")).copied().flatten();
                    at.insert(profile.get("ID").to_owned(), making.list.entries.len());
                    party(profile, &mut entry, &numbers);
                    for feature in profile.all("Feature") {
                        let called = features
                            .get(feature.get("FeatureTypeID"))
                            .map_or("", String::as_str);
                        for version in feature.all("FeatureVersion") {
                            told(called, version, &mut entry, (&places, &details, &countries));
                        }
                    }
                }
                entry.remark("", node.said("Comment"));
                making.add(entry)?;
            }
            "SanctionsEntry" => {
                let Some(entry) = at
                    .get(node.get("ProfileID"))
                    .and_then(|&at| making.list.entries.get_mut(at))
                else {
                    return Err(Error::Incomplete(
                        making.list.entries.len() + 1,
                        making.list.entries.len(),
                    ));
                };
                let since = node.all("EntryEvent/Date").first().and_then(|d| day(d));
                entry.since = match (entry.since, since) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                entry.program(lists.get(node.get("ListID")).map_or("", String::as_str));
                for measure in node.all("SanctionsMeasure/Comment") {
                    entry.program(measure.text());
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    odd.iter().for_each(|name| making.unknown(name));
    making.done()
}

/// Names and numbers.
fn party(
    profile: &xml::Node,
    entry: &mut Entry,
    numbers: &HashMap<String, Vec<(String, String, String)>>,
) {
    for identity in profile.all("Identity") {
        // Last, first, middle name and so on stand in groups: which group is of which sort.
        let sorts: HashMap<&str, &str> = identity
            .all("NamePartGroups/MasterNamePartGroup/NamePartGroup")
            .iter()
            .map(|g| (g.get("ID"), g.get("NamePartTypeID")))
            .collect();
        let mut aliases = identity.all("Alias");
        aliases.sort_by_key(|a| a.get("Primary") != "true");
        for alias in aliases {
            for name in alias.all("DocumentedName") {
                let mut parts: Vec<(u8, &str)> = Vec::new();
                for part in name.all("DocumentedNamePart/NamePartValue") {
                    let rank = match sorts
                        .get(part.get("NamePartGroupID"))
                        .copied()
                        .unwrap_or("")
                    {
                        "1521" => 0,
                        "1522" | "91708" => 1,
                        "1520" | "91709" => 2,
                        "1523" => 3,
                        _ => 1,
                    };
                    parts.push((rank, part.text()));
                }
                parts.sort_by_key(|(rank, _)| *rank);
                let whole: Vec<&str> = parts.iter().map(|(_, t)| *t).collect();
                entry.name(
                    &whole.join(" "),
                    alias.get("LowQuality") == "true",
                    alias.get("AliasTypeID") == "1401",
                );
            }
        }
        for (called, value, of) in numbers.get(identity.get("ID")).into_iter().flatten() {
            entry.number(sort(called).unwrap_or(IdKind::Other), value, of);
        }
    }
}

/// A feature: what is known of somebody besides names and documents.
fn told(
    called: &str,
    version: &xml::Node,
    entry: &mut Entry,
    tables: (&HashMap<String, (String, String)>, &Table, &Table),
) {
    let (places, details, countries) = tables;
    for period in version.all("DatePeriod") {
        if called == "Birthdate" {
            let ends = period
                .all("Start/From")
                .first()
                .and_then(|d| day(d))
                .zip(period.all("End/To").first().and_then(|d| day(d)));
            let about = period
                .all("Start")
                .iter()
                .any(|s| s.get("Approximate") == "true");
            entry.births.extend(
                ends.filter(|(from, to)| from <= to)
                    .map(|(from, to)| Birth { from, to, about }),
            );
        } else if let Some(from) = period.all("Start/From").first().and_then(|d| day(d)) {
            entry.remark(called, &from.to_string());
        }
    }
    let mut values: Vec<&str> = Vec::new();
    for detail in version.all("VersionDetail") {
        values.push(detail.text());
        values.push(
            details
                .get(detail.get("DetailReferenceID"))
                .map_or("", String::as_str),
        );
        for place in detail.all("LocationCountry") {
            values.push(
                countries
                    .get(place.get("CountryID"))
                    .map_or("", String::as_str),
            );
        }
    }
    values.push(version.said("Comment"));
    for place in version.all("VersionLocation") {
        let Some((line, code)) = places.get(place.get("LocationID")) else {
            continue;
        };
        match called {
            "Location" => {
                entry.country(code);
                entry.address(&[line, code]);
            }
            "Nationality Country"
            | "Citizenship Country"
            | "Nationality of Registration"
            | "Registration Country"
            | "Vessel Flag" => entry.country(code),
            _ => values.push(if line.is_empty() { code } else { line }),
        }
    }
    let value = super::join(&values, ", ");
    match sort(called) {
        Some(kind) => entry.number(kind, &value, ""),
        None if called == "Vessel Flag" => entry.country(&value),
        None if called == "Vessel Call Sign" => entry.number(IdKind::Other, &value, ""),
        None => entry.remark(called, &value),
    }
}

fn day(node: &xml::Node) -> Option<Date> {
    let part = |name: &str| node.said(name).parse::<i16>().ok();
    let small = |n: Option<i16>| n.and_then(|n| i8::try_from(n).ok()).unwrap_or(1);
    Date::new(part("Year")?, small(part("Month")), small(part("Day"))).ok()
}
