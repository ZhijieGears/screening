//! The whole list of the State Secretariat for Economic Affairs, `list-type="whole-list"`.
//!
//! It keeps those who were taken off it, too, and says so only at the end of each.

use std::collections::HashMap;

use super::{Making, fields, iso, join, xml};
use crate::entry::{Birth, Entry, IdKind, Kind, List, Source};
use crate::error::Error;

pub(super) fn read(text: &str, root: &xml::Node) -> Result<List, Error> {
    let mut making = Making::new(Source::Switzerland, iso(root.get("date")));
    let mut programs: HashMap<String, String> = HashMap::new();
    // Places stand behind everybody who is there: which entry, which address of it, which place.
    let mut there: Vec<(usize, Vec<String>, String)> = Vec::new();
    let mut places: HashMap<String, (String, String)> = HashMap::new();
    let odd = xml::records(
        text,
        &["sanctions-program", "target", "place"],
        fields::SWISS,
        |node| {
            match node.name.as_str() {
                "sanctions-program" => {
                    let english = |path: &str| {
                        node.all(path)
                            .iter()
                            .find(|n| n.get("lang") == "eng")
                            .map(|n| n.text().to_owned())
                    };
                    for set in node.all("sanctions-set") {
                        programs.insert(
                            set.get("ssid").to_owned(),
                            english("program-key").unwrap_or_default(),
                        );
                    }
                    return Ok(());
                }
                "place" => {
                    let line = join(&["location", "area", "country"].map(|f| node.said(f)), ", ");
                    let code = node
                        .all("country")
                        .first()
                        .map_or("", |c| c.get("iso-code"))
                        .to_owned();
                    places.insert(node.get("ssid").to_owned(), (line, code));
                    return Ok(());
                }
                _ => {}
            }
            if gone(node) {
                return Ok(());
            }
            let mut entry = Entry {
                id: node.get("ssid").to_owned(),
                ..Entry::default()
            };
            entry.since = changes(node)
                .filter(|(kind, _)| *kind == "listed")
                .map(|(_, day)| day)
                .min()
                .and_then(iso);
            for set in node.all("sanctions-set-id") {
                entry.program(programs.get(set.text()).map_or("", String::as_str));
            }
            let Some(body) = node
                .inside
                .iter()
                .find(|n| matches!(n.name.as_str(), "individual" | "entity" | "object"))
            else {
                making.unknown("target without a body");
                return Err(Error::Incomplete(
                    making.list.entries.len() + 1,
                    making.list.entries.len(),
                ));
            };
            entry.kind = match (body.name.as_str(), body.get("object-type")) {
                ("individual", _) => Some(Kind::Person),
                ("entity", _) => Some(Kind::Organisation),
                (_, "vessel") => Some(Kind::Ship),
                (_, "aircraft") => Some(Kind::Aircraft),
                (_, other) => {
                    making.unknown(other);
                    None
                }
            };
            for foreign in node.all("foreign-identifier") {
                entry.remark("UN reference", foreign.text());
            }
            for identity in body.all("identity") {
                let mut names = identity.all("name");
                names.sort_by_key(|n| n.get("name-type") != "primary-name");
                for name in names {
                    spellings(name, &mut entry);
                }
                for d in identity.all("day-month-year") {
                    let number = |field: &str| d.get(field).parse::<i16>().ok();
                    let day = match (number("year"), number("month"), number("day")) {
                        (Some(y), Some(m), Some(d)) => i8::try_from(m)
                            .ok()
                            .zip(i8::try_from(d).ok())
                            .and_then(|(m, d)| jiff::civil::Date::new(y, m, d).ok())
                            .map(Birth::day),
                        (Some(y), Some(m), None) => {
                            i8::try_from(m).ok().and_then(|m| Birth::month(y, m))
                        }
                        (Some(y), None, _) => Birth::year(y),
                        _ => None,
                    };
                    if entry.kind == Some(Kind::Person) {
                        entry.births.extend(day);
                    }
                }
                for c in identity.all("nationality/country") {
                    entry.country(c.get("iso-code"));
                }
                for a in identity.all("address") {
                    let lines = ["c-o", "address-details", "p-o-box", "zip-code"]
                        .map(|f| a.said(f).to_owned());
                    there.push((
                        making.list.entries.len(),
                        lines.to_vec(),
                        a.get("place-id").to_owned(),
                    ));
                }
                for d in identity.all("identification-document") {
                    let kind = match d.get("document-type") {
                        "passport" | "diplomatic-passport" | "resident-permit" => IdKind::Passport,
                        "id-card" | "driving-license" => IdKind::National,
                        _ => IdKind::Other,
                    };
                    entry.number(
                        kind,
                        d.said("number"),
                        d.all("issuer").first().map_or("", |i| i.get("code")),
                    );
                }
            }
            for more in body.all("other-information") {
                let text = more.text();
                // Ships carry their number only in a sentence.
                if let Some(at) = text.find("IMO") {
                    let digits: String = text
                        .get(at..)
                        .unwrap_or("")
                        .chars()
                        .skip_while(|c| !c.is_ascii_digit())
                        .take_while(char::is_ascii_digit)
                        .collect();
                    if digits.len() == 7 && entry.kind == Some(Kind::Ship) {
                        entry.number(IdKind::Imo, &digits, "");
                    }
                }
                entry.remark("", text);
            }
            for j in body.all("justification") {
                entry.remark("Reasons", j.text());
            }
            making.add(entry)
        },
    )?;
    odd.iter().for_each(|name| making.unknown(name));
    for (at, lines, place) in there {
        let (line, code) = places.get(&place).cloned().unwrap_or_default();
        if let Some(entry) = making.list.entries.get_mut(at) {
            let mut parts: Vec<&str> = lines.iter().map(String::as_str).collect();
            parts.push(&line);
            entry.address(&parts);
            if !code.is_empty() && !entry.countries.contains(&code) {
                entry.countries.push(code);
            }
        }
    }
    making.done()
}

/// What happened to it, and when.
fn changes(node: &xml::Node) -> impl Iterator<Item = (&str, &str)> {
    node.inside
        .iter()
        .filter(|n| n.name == "modification")
        .map(|m| {
            let day = ["effective-date", "enactment-date", "publication-date"]
                .map(|d| m.get(d))
                .into_iter()
                .find(|d| !d.is_empty());
            (m.get("modification-type"), day.unwrap_or(""))
        })
}

/// Taken off the list: the last thing that happened to it. The newest stands first.
fn gone(node: &xml::Node) -> bool {
    let mut last = ("listed", "");
    for (kind, day) in changes(node).filter(|(kind, _)| *kind != "amended") {
        if day > last.1 {
            last = (kind, day);
        }
    }
    last.0 == "de-listed"
}

/// A name in all its spellings: each language and script is one.
fn spellings(name: &xml::Node, entry: &mut Entry) {
    let mut parts = name.all("name-part");
    let rank = |kind: &str| match kind {
        "given-name" | "further-given-name" => 0,
        "father-name" | "grand-father-name" => 1,
        "maiden-name" => 3,
        "family-name" | "tribal-name" => 2,
        _ => 1,
    };
    parts.sort_by_key(|p| rank(p.get("name-part-type")));
    let (weak, former) = (
        name.get("quality") == "low",
        name.get("name-type") == "formerly-known-as",
    );
    let whole: Vec<&str> = parts.iter().map(|p| p.said("value")).collect();
    entry.name(&join(&whole, " "), weak, former);
    let mut kinds: Vec<(&str, &str)> = Vec::new();
    for v in parts
        .iter()
        .flat_map(|p| p.inside.iter())
        .filter(|v| v.name == "spelling-variant")
    {
        let kind = (v.get("lang"), v.get("script"));
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    for (lang, script) in kinds {
        // There may be several in one language, for each part as many: the first with the first.
        let of = |part: &xml::Node, nth: usize| {
            let same = part.inside.iter().filter(|v| {
                v.name == "spelling-variant" && v.get("lang") == lang && v.get("script") == script
            });
            same.map(|v| v.text().to_owned()).nth(nth)
        };
        for nth in 0..4 {
            if parts.iter().all(|p| of(p, nth).is_none()) {
                break;
            }
            let spelt: Vec<String> = parts
                .iter()
                .filter_map(|p| {
                    of(p, nth)
                        .or_else(|| of(p, 0))
                        .or_else(|| (script == "LATN").then(|| p.said("value").to_owned()))
                })
                .collect();
            entry.name(
                &join(&spelt.iter().map(String::as_str).collect::<Vec<_>>(), " "),
                weak,
                former,
            );
        }
    }
}
