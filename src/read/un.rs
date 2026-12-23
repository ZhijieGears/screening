//! The consolidated list of the Security Council.

use super::{Making, birth, fields, iso, join, sort, xml};
use crate::entry::{Entry, IdKind, Kind, List, Source};
use crate::error::Error;

pub(super) fn read(text: &str, root: &xml::Node) -> Result<List, Error> {
    let mut making = Making::new(Source::UnitedNations, iso(root.get("dateGenerated")));
    let odd = xml::records(text, &["INDIVIDUAL", "ENTITY"], fields::NATIONS, |node| {
        let person = node.name == "INDIVIDUAL";
        let kind = if person {
            Kind::Person
        } else {
            Kind::Organisation
        };
        let id = [node.said("REFERENCE_NUMBER"), node.said("DATAID")]
            .into_iter()
            .find(|s| !s.is_empty())
            .unwrap_or("");
        let mut entry = Entry {
            id: id.to_owned(),
            kind: Some(kind),
            since: iso(node.said("LISTED_ON")),
            ..Entry::default()
        };
        let parts = ["FIRST_NAME", "SECOND_NAME", "THIRD_NAME", "FOURTH_NAME"].map(|n| match node
            .said(n)
        {
            // Not available.
            "na" | "Na" => "",
            name => name,
        });
        entry.name(&join(&parts, " "), false, false);
        for path in ["INDIVIDUAL_ALIAS", "ENTITY_ALIAS"] {
            for alias in node.all(path) {
                let quality = alias.said("QUALITY");
                for name in alias.said("ALIAS_NAME").split(';') {
                    entry.name(name, quality == "Low", quality.starts_with("f.k.a"));
                }
                entry.born(alias.said("DATE_OF_BIRTH"));
            }
        }
        entry.name(node.said("NAME_ORIGINAL_SCRIPT"), false, false);
        entry.program(node.said("UN_LIST_TYPE"));
        for b in node.all("INDIVIDUAL_DATE_OF_BIRTH") {
            let written = match (
                b.said("DATE"),
                b.said("YEAR"),
                b.said("FROM_YEAR"),
                b.said("TO_YEAR"),
            ) {
                ("", "", "", _) => continue,
                ("", "", from, to) => format!("{from} to {to}"),
                ("", year, ..) => year.to_owned(),
                (date, ..) => date.get(..10).unwrap_or(date).to_owned(),
            };
            let about = b.said("TYPE_OF_DATE").eq_ignore_ascii_case("approximately");
            entry
                .births
                .extend(birth(&written).map(|b| crate::entry::Birth { about, ..b }));
        }
        node.all("NATIONALITY/VALUE")
            .iter()
            .for_each(|n| entry.country(n.text()));
        for path in ["INDIVIDUAL_ADDRESS", "ENTITY_ADDRESS"] {
            for a in node.all(path) {
                entry.country(a.said("COUNTRY"));
                entry.address(
                    &[
                        "STREET",
                        "CITY",
                        "STATE_PROVINCE",
                        "ZIP_CODE",
                        "COUNTRY",
                        "NOTE",
                    ]
                    .map(|f| a.said(f)),
                );
            }
        }
        for d in node.all("INDIVIDUAL_DOCUMENT") {
            let called = join(
                &[d.said("TYPE_OF_DOCUMENT"), d.said("TYPE_OF_DOCUMENT2")],
                ", ",
            );
            let of = [d.said("ISSUING_COUNTRY"), d.said("COUNTRY_OF_ISSUE")]
                .into_iter()
                .find(|s| !s.is_empty())
                .unwrap_or("");
            entry.number(sort(&called).unwrap_or(IdKind::Other), d.said("NUMBER"), of);
            entry.remark(&called, d.said("NOTE"));
        }
        for p in node.all("INDIVIDUAL_PLACE_OF_BIRTH") {
            entry.remark(
                "Born in",
                &join(
                    &["CITY", "STATE_PROVINCE", "COUNTRY", "NOTE"].map(|f| p.said(f)),
                    ", ",
                ),
            );
        }
        for (what, path) in [
            ("Title", "TITLE/VALUE"),
            ("Designation", "DESIGNATION/VALUE"),
        ] {
            node.all(path)
                .iter()
                .for_each(|n| entry.remark(what, n.text()));
        }
        entry.remark("", node.said("COMMENTS1"));
        making.add(entry)
    })?;
    odd.iter().for_each(|name| making.unknown(name));
    making.done()
}
