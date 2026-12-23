//! The consolidated list of financial sanctions of the European Union, `xmlFullSanctionsList_1_1`.

use super::{Making, birth, fields, iso, xml};
use crate::entry::{Birth, Entry, IdKind, Kind, List, Source};
use crate::error::Error;

pub(super) fn read(text: &str, root: &xml::Node) -> Result<List, Error> {
    let mut making = Making::new(Source::EuropeanUnion, iso(root.get("generationDate")));
    let odd = xml::records(text, &["sanctionEntity"], fields::UNION, |node| {
        let id = [node.get("euReferenceNumber"), node.get("logicalId")]
            .into_iter()
            .find(|s| !s.is_empty())
            .unwrap_or("");
        let mut entry = Entry {
            id: id.to_owned(),
            since: iso(node.get("designationDate")),
            ..Entry::default()
        };
        entry.kind = match node
            .all("subjectType")
            .first()
            .map_or("", |s| s.get("code"))
        {
            "person" => Some(Kind::Person),
            "enterprise" => Some(Kind::Organisation),
            other => {
                making.unknown(other);
                None
            }
        };
        for n in node.all("nameAlias") {
            entry.name(n.get("wholeName"), n.get("strong") == "false", false);
            entry.remark("Function", n.get("function"));
        }
        for r in node.all("regulation") {
            entry.program(&format!("{} {}", r.get("programme"), r.get("numberTitle")));
        }
        for b in node.all("birthdate") {
            let made = match (
                b.get("birthdate"),
                b.get("year"),
                b.get("yearRangeFrom"),
                b.get("yearRangeTo"),
            ) {
                (day, ..) if !day.is_empty() => birth(day),
                (_, year, ..) if !year.is_empty() => match b.get("monthOfYear") {
                    "" => birth(year),
                    month => birth(&format!("{year}-{month}")),
                },
                (_, _, from, to) => birth(&format!("{from} to {to}")),
            };
            entry.births.extend(made.map(|m| Birth {
                about: b.get("circa") == "true",
                ..m
            }));
            let place: Vec<&str> = ["city", "place", "region", "countryDescription"]
                .map(|f| b.get(f))
                .into_iter()
                .filter(|p| *p != "UNKNOWN")
                .collect();
            entry.remark("Born in", &super::join(&place, ", "));
        }
        for c in node.all("citizenship") {
            entry.country(c.get("countryIso2Code"));
        }
        for a in node.all("address") {
            entry.country(a.get("countryIso2Code"));
            let country = a.get("countryDescription");
            let country = if country == "UNKNOWN" { "" } else { country };
            entry.address(&[
                a.get("street"),
                a.get("poBox"),
                a.get("place"),
                a.get("zipCode"),
                a.get("city"),
                a.get("region"),
                country,
            ]);
            for c in a.all("contactInfo") {
                let kind = match c.get("key") {
                    "EMAIL" => IdKind::Email,
                    "WEB" => IdKind::Website,
                    "PHONE" | "FAX" | "MOBILE" => IdKind::Phone,
                    _ => IdKind::Other,
                };
                entry.number(kind, c.get("value"), "");
            }
        }
        for i in node.all("identification") {
            let kind = match i.get("identificationTypeCode") {
                "passport" => IdKind::Passport,
                "id" | "ssn" | "unssn" | "residentperm" | "electionid" | "nationcert"
                | "birthcert" | "drivinglicence" => IdKind::National,
                "travelcardid" | "refugeecardid" => IdKind::Passport,
                "fiscalcode" | "taxid" | "euvat" => IdKind::Tax,
                "regnumber" | "tradelic" => IdKind::Company,
                "swiftbic" => IdKind::Bic,
                "imo" => IdKind::Imo,
                _ => IdKind::Other,
            };
            entry.number(kind, i.get("number"), i.get("countryIso2Code"));
        }
        if !node.get("unitedNationId").is_empty() {
            entry.remark("UN reference", node.get("unitedNationId"));
        }
        entry.remark("", node.get("designationDetails"));
        node.all("remark")
            .iter()
            .for_each(|r| entry.remark("", r.text()));
        making.add(entry)
    })?;
    odd.iter().for_each(|name| making.unknown(name));
    making.done()
}
