//! `sdn.xml` and `consolidated.xml` of the Treasury of the United States: names in Latin letters only.

use super::{Making, fields, join, slashed, sort, xml};
use crate::entry::{Entry, IdKind, Kind, List, Source};
use crate::error::Error;

pub(super) fn read(text: &str) -> Result<List, Error> {
    let mut making = Making::new(Source::UsTreasury, None);
    let mut said = None;
    let odd = xml::records(
        text,
        &["publshInformation", "sdnEntry"],
        fields::TREASURY,
        |node| {
            if node.name == "publshInformation" {
                making.list.date = slashed(node.said("Publish_Date"), true);
                said = node.said("Record_Count").parse::<usize>().ok();
                return Ok(());
            }
            let mut entry = Entry {
                id: node.said("uid").to_owned(),
                ..Entry::default()
            };
            entry.kind = match node.said("sdnType") {
                "Individual" => Some(Kind::Person),
                "Entity" => Some(Kind::Organisation),
                "Vessel" => Some(Kind::Ship),
                "Aircraft" => Some(Kind::Aircraft),
                other => {
                    making.unknown(other);
                    None
                }
            };
            entry.name(
                &join(&[node.said("firstName"), node.said("lastName")], " "),
                false,
                false,
            );
            for aka in node.all("akaList/aka") {
                let name = join(&[aka.said("firstName"), aka.said("lastName")], " ");
                entry.name(
                    &name,
                    aka.said("category") == "weak",
                    aka.said("type") == "f.k.a.",
                );
            }
            for one in node.all("programList/program") {
                entry.program(one.text());
            }
            for item in node.all("dateOfBirthList/dateOfBirthItem") {
                entry.born(item.said("dateOfBirth"));
            }
            for path in ["nationalityList/nationality", "citizenshipList/citizenship"] {
                node.all(path)
                    .iter()
                    .for_each(|n| entry.country(n.said("country")));
            }
            for id in node.all("idList/id") {
                let (called, value) = (id.said("idType"), id.said("idNumber"));
                match sort(called) {
                    Some(kind) => entry.number(kind, value, id.said("idCountry")),
                    None => entry.remark(called, value),
                }
            }
            for a in node.all("addressList/address") {
                entry.country(a.said("country"));
                let fields = [
                    "address1",
                    "address2",
                    "address3",
                    "city",
                    "stateOrProvince",
                    "postalCode",
                    "country",
                ];
                entry.address(&fields.map(|f| a.said(f)));
            }
            for vessel in node.all("vesselInfo") {
                entry.country(vessel.said("vesselFlag"));
                entry.number(IdKind::Other, vessel.said("callSign"), "");
                entry.remark("Vessel type", vessel.said("vesselType"));
                entry.remark("Owner", vessel.said("vesselOwner"));
            }
            for place in node.all("placeOfBirthList/placeOfBirthItem") {
                entry.remark("Born in", place.said("placeOfBirth"));
            }
            entry.remark("Title", node.said("title"));
            entry.remark("", node.said("remarks"));
            making.add(entry)
        },
    )?;
    odd.iter().for_each(|name| making.unknown(name));
    match said {
        Some(said) if said != making.list.entries.len() => {
            Err(Error::Incomplete(said, making.list.entries.len()))
        }
        _ => making.done(),
    }
}
