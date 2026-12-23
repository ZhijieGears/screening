use screening::{
    Birth, Entry, Error, Fact, Id, IdKind, Index, Kind, List, Name, Party, Rules, Source,
};

use crate::{list, named};

fn day(day: &str) -> Birth {
    Birth::day(day.parse().unwrap())
}

fn one(entry: Entry) -> Index {
    Index::new(vec![List {
        entries: vec![entry],
        ..list(&[])
    }])
    .unwrap()
}

fn voronin() -> Entry {
    Entry {
        id: "17".into(),
        kind: Some(Kind::Person),
        names: vec![
            Name::new("Dmitri Voronin"),
            Name {
                text: "Dima".into(),
                weak: true,
                former: false,
            },
        ],
        births: vec![day("1971-04-02"), Birth::year(1975).unwrap()],
        countries: vec!["RU".into()],
        ids: vec![Id {
            kind: IdKind::Passport,
            value: "AB 123-4567".into(),
            country: None,
        }],
        ..Entry::default()
    }
}

#[test]
fn what_speaks_for_and_against() {
    let index = one(voronin());
    let facts = |party: Party| {
        index
            .check(
                &Party {
                    names: vec!["Dmitri Voronin".into()],
                    ..party
                },
                &Rules::default(),
            )
            .unwrap()[0]
            .facts
            .clone()
    };
    let born = |b| {
        facts(Party {
            birth: Some(b),
            ..Party::default()
        })
    };
    assert_eq!(born(day("1971-04-02")), [Fact::SameBirth]);
    assert_eq!(born(day("1975-06-01")), [Fact::PossibleBirth]);
    assert_eq!(born(Birth::year(1971).unwrap()), [Fact::PossibleBirth]);
    assert_eq!(born(day("1971-04-12")), [Fact::OtherBirth(10)]);
    assert_eq!(
        facts(Party {
            countries: vec!["Russian Federation".into()],
            ..Party::default()
        }),
        [Fact::SameCountry]
    );
    assert_eq!(
        facts(Party {
            countries: vec!["de".into()],
            ..Party::default()
        }),
        [Fact::OtherCountry]
    );
    assert_eq!(
        facts(Party {
            kind: Some(Kind::Organisation),
            ..Party::default()
        }),
        [Fact::OtherKind]
    );
    assert_eq!(facts(Party::default()), []);
}

#[test]
fn the_same_number_is_a_hit() {
    let index = one(voronin());
    let ask = |kind, value: &str| {
        index
            .check(
                &Party {
                    ids: vec![(kind, value.into())],
                    ..named("Somebody Else")
                },
                &Rules::default(),
            )
            .unwrap()
            .len()
    };
    assert_eq!(ask(Some(IdKind::Passport), "ab1234567"), 1);
    assert_eq!(ask(None, "AB-1234567"), 1);
    assert_eq!(ask(Some(IdKind::Imo), "AB1234567"), 0);
    assert_eq!(ask(None, "AB1234568"), 0);
    let hit = index
        .check(
            &Party {
                ids: vec![(None, "AB1234567".into())],
                ..Party::default()
            },
            &Rules::default(),
        )
        .unwrap()[0]
        .clone();
    assert_eq!((hit.score, hit.name, hit.id), (0, None, Some(0)));
}

#[test]
fn the_likeliest_first_and_no_more_than_asked() {
    let mut other = voronin();
    other.id = "18".into();
    other.births = vec![day("1950-01-01")];
    let index = Index::new(vec![List {
        entries: vec![other, voronin()],
        ..list(&[])
    }])
    .unwrap();
    let party = Party {
        birth: Some(day("1971-04-02")),
        ..named("Dmitri Voronin")
    };
    let ids = |most| {
        index
            .check(
                &party,
                &Rules {
                    most,
                    ..Rules::default()
                },
            )
            .unwrap()
            .iter()
            .map(|h| h.entry.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(10), ["17", "18"]);
    assert_eq!(ids(1), ["17"]);
}

#[test]
fn weak_names_can_be_left_out() {
    let index = one(voronin());
    let ask = |weak| {
        index
            .check(
                &named("Dima"),
                &Rules {
                    weak,
                    ..Rules::default()
                },
            )
            .unwrap()
            .len()
    };
    assert_eq!((ask(true), ask(false)), (1, 0));
}

#[test]
fn people_are_not_ships() {
    let ship = Entry {
        kind: Some(Kind::Ship),
        names: vec![Name::new("Maria Petrova")],
        id: "1".into(),
        ..Entry::default()
    };
    let index = one(ship);
    let ask = |kind| {
        index
            .check(
                &Party {
                    kind,
                    ..named("Maria Petrova")
                },
                &Rules::default(),
            )
            .unwrap()
            .len()
    };
    assert_eq!(
        (ask(None), ask(Some(Kind::Ship)), ask(Some(Kind::Person))),
        (1, 1, 0)
    );
}

#[test]
fn names_within_a_text() {
    let index = Index::new(vec![list(&[
        "Dmitri Voronin",
        "Ferrox Trading LLC",
        "Orion Shipping",
    ])])
    .unwrap();
    let ask = |text: &str| {
        index
            .check_text(text, &Rules::default())
            .unwrap()
            .iter()
            .map(|h| h.entry.id.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    };
    let long = "bolts and nuts, ".repeat(150);
    assert_eq!(ask(&format!("{long} to VORONIN DMITRI, {long}")), ["0"]);
    assert_eq!(
        ask(&format!(
            "{long} for Ferrox Trading, by Orion Shipping {long}"
        )),
        ["1", "2"]
    );
    assert_eq!(
        ask("shipping of trading goods, orion belt"),
        Vec::<String>::new()
    );
    assert_eq!(ask("order for Voronin"), Vec::<String>::new());
    assert_eq!(ask(""), Vec::<String>::new());
}

#[test]
fn a_question_without_content_is_refused() {
    let index = one(voronin());
    let rules = Rules::default();
    assert_eq!(
        index.check(&Party::default(), &rules),
        Err(Error::BadInput("names"))
    );
    assert_eq!(
        index.check(&named(" - "), &rules),
        Err(Error::BadInput("names"))
    );
    assert_eq!(
        index.check(&named("A B"), &Rules { least: 0, ..rules }),
        Err(Error::BadInput("least"))
    );
    assert_eq!(
        index.check(
            &Party {
                names: vec!["a".into(); 51],
                ..Party::default()
            },
            &rules
        ),
        Err(Error::TooLarge("names"))
    );
    assert_eq!(
        index.check(&named(&"a".repeat(1001)), &rules),
        Err(Error::TooLarge("name"))
    );
    assert_eq!(
        index.check_text(&"a".repeat(10_001), &rules),
        Err(Error::TooLarge("text"))
    );
}

#[test]
fn marks_and_changes() {
    let a = voronin();
    let mut turned = a.clone();
    turned.names.reverse();
    turned.remarks = "more".into();
    assert_eq!(a.mark(), turned.mark());
    let mut other = a.clone();
    other.births.pop();
    assert_ne!(a.mark(), other.mark());
    // Kept in databases: never another one for the same entry.
    assert_eq!(a.mark(), 3_765_393_650_983_693_046);
    let of = |e: &Entry| List {
        entries: vec![e.clone()],
        ..list(&[])
    };
    assert_eq!(of(&turned).changes_since(&of(&a)).changed, ["17"]);
    assert_eq!(of(&a).changes_since(&of(&a)), screening::Changes::default());
    assert_eq!(
        Index::new(vec![of(&a)])
            .unwrap()
            .find(&Source::Other("made up".into()), "18"),
        None
    );
}
