//! The UK Sanctions List.

use super::{Making, fields, join, slashed, xml};
use crate::entry::{Entry, IdKind, Kind, List, Source};
use crate::error::Error;

pub(super) fn read(text: &str) -> Result<List, Error> {
    let mut making = Making::new(Source::UnitedKingdom, None);
    let odd = xml::records(
        text,
        &["DateGenerated", "Designation"],
        fields::KINGDOM,
        |node| {
            if node.name == "DateGenerated" {
                making.list.date = slashed(node.text(), false);
                return Ok(());
            }
            let mut entry = Entry {
                id: node.said("UniqueID").to_owned(),
                since: slashed(node.said("DateDesignated"), false),
                ..Entry::default()
            };
            entry.kind = match node.said("IndividualEntityShip") {
                "Individual" => Some(Kind::Person),
                "Entity" => Some(Kind::Organisation),
                "Ship" => Some(Kind::Ship),
                other => {
                    making.unknown(other);
                    None
                }
            };
            let mut names: Vec<_> = node
                .all("Names/Name")
                .into_iter()
                .map(|n| (n.said("NameType").to_lowercase() != "primary name", n))
                .collect();
            names.sort_by_key(|(other, _)| *other);
            for (_, n) in names {
                let whole = join(
                    &["Name1", "Name2", "Name3", "Name4", "Name5", "Name6"].map(|p| n.said(p)),
                    " ",
                );
                entry.name(&whole, n.said("AliasStrength").starts_with("Low"), false);
            }
            for n in node.all("NonLatinNames/NonLatinName/NameNonLatinScript") {
                entry.name(n.text(), false, false);
            }
            entry.program(node.said("RegimeName"));
            let person = "IndividualDetails/Individual";
            for d in node.all(&format!("{person}/DOBs/DOB")) {
                entry.born(d.text());
            }
            for n in node.all(&format!("{person}/Nationalities/Nationality")) {
                entry.country(n.text());
            }
            for a in node.all("Addresses/Address") {
                entry.country(a.said("AddressCountry"));
                let fields = [
                    "AddressLine1",
                    "AddressLine2",
                    "AddressLine3",
                    "AddressLine4",
                    "AddressLine5",
                    "AddressLine6",
                    "AddressPostalCode",
                    "AddressCountry",
                ];
                entry.address(&fields.map(|f| a.said(f)));
            }
            let mut numbers = |path: &str, kind: IdKind| {
                for n in node.all(path) {
                    entry.number(kind, n.text(), "");
                }
            };
            numbers(
                &format!("{person}/PassportDetails/Passport/PassportNumber"),
                IdKind::Passport,
            );
            numbers(
                &format!(
                    "{person}/NationalIdentifierDetails/NationalIdentifier/NationalIdentifierNumber"
                ),
                IdKind::National,
            );
            numbers(
                "EntityDetails/Entity/BusinessRegistrationNumbers/BusinessRegistrationNumber",
                IdKind::Company,
            );
            numbers("ShipDetails/Ship/IMONumbers/IMONumber", IdKind::Imo);
            numbers("PhoneNumbers/PhoneNumber", IdKind::Phone);
            numbers("EmailAddresses/EmailAddress", IdKind::Email);
            numbers("Websites/Website", IdKind::Website);
            for flag in
                node.all("ShipDetails/Ship/CurrentBelievedFlagOfShips/CurrentBelievedFlagOfShip")
            {
                entry.country(flag.text());
            }
            for owner in node.all("ShipDetails/Ship/CurrentOwnerOperators/CurrentOwnerOperator") {
                entry.remark("Owner or operator", owner.text());
            }
            for t in node.all("Titles/Title") {
                entry.remark("Title", t.text());
            }
            for p in node.all(&format!("{person}/Positions/Position")) {
                entry.remark("Position", p.text());
            }
            for (what, path) in [
                ("Sanctions", "SanctionsImposed"),
                ("UN reference", "UNReferenceNumber"),
                ("", "OtherInformation"),
                ("Reasons", "UKStatementofReasons"),
            ] {
                entry.remark(what, node.said(path));
            }
            making.add(entry)
        },
    )?;
    odd.iter().for_each(|name| making.unknown(name));
    making.done()
}
