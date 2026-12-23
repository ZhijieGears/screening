//! The Consolidated Canadian Autonomous Sanctions List.

use super::{Making, fields, iso, join, xml};
use crate::entry::{Entry, IdKind, Kind, List, Source};
use crate::error::Error;

pub(super) fn read(text: &str) -> Result<List, Error> {
    let mut making = Making::new(Source::Canada, None);
    let odd = xml::records(text, &["record"], fields::CANADA, |node| {
        // Each field has an English and a French name: ours is the English one.
        let said = |name: &str| {
            node.inside
                .iter()
                .find(|n| n.name.split('-').next() == Some(name))
                .map_or("", xml::Node::text)
        };
        let english = |text: &str| {
            text.split(" / ")
                .next()
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        let regulation = english(said("Country"));
        let schedule = said("Schedule");
        let mut entry = Entry {
            id: join(&[&regulation, schedule, said("Item")], ", "),
            since: iso(said("DateOfListing")),
            ..Entry::default()
        };
        let (whole, imo) = (said("EntityOrShip"), said("ShipIMONumber"));
        entry.kind = Some(match (whole, imo) {
            ("", _) => Kind::Person,
            (_, "") => Kind::Organisation,
            _ => Kind::Ship,
        });
        entry.name(
            &join(&[said("GivenName"), said("LastName")], " "),
            false,
            false,
        );
        entry.name(whole, false, false);
        aliases(said("Aliases"))
            .iter()
            .for_each(|a| entry.name(a, false, false));
        if entry.kind == Some(Kind::Person) {
            entry.born(said("DateOfBirthOrShipBuildDate"));
        }
        entry.number(IdKind::Imo, imo, "");
        entry.program(&join(&[&regulation, schedule], ", "));
        entry.remark("Title or type", said("TitleOrShipType"));
        making.list.date = making.list.date.max(entry.since);
        making.add(entry)
    })?;
    odd.iter().for_each(|name| making.unknown(name));
    making.done()
}

/// Several names in one line, parted by commas, semicolons or strokes, some with their language in front:
/// `Siarhei Karcheusky, Belarusian: Сяргей Карчэўскi`. The comma in `Delo Co., Ltd.` parts nothing.
fn aliases(line: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for piece in line.split([';', ',', '/']) {
        let name = piece.rsplit(':').next().unwrap_or(piece).trim();
        let form = crate::text::words(name)
            .iter()
            .all(|w| crate::weight::is_form(&w.text));
        match found.last_mut() {
            Some(last) if form => {
                last.push_str(", ");
                last.push_str(name);
            }
            _ => found.push(name.to_owned()),
        }
    }
    found
}
