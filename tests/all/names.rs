use screening::{Index, Rules};

use crate::{list, named, score};

fn alike(pairs: &[(&str, &str)]) {
    let bad: Vec<_> = pairs
        .iter()
        .flat_map(|(a, b)| [(score(a, b), a, b), (score(b, a), b, a)])
        .filter(|(s, ..)| *s < 80)
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_same_name_is_whole() {
    for name in [
        "Jon Ho",
        "Ali",
        "ABC Ltd",
        "Ri Won Ho",
        "Muhammad Ali",
        "The Company",
        "박천산",
        "李伟",
        "محمد علي",
        "S.A. 1",
        "X",
    ] {
        assert_eq!(score(name, name), 100, "{name}");
    }
}

#[test]
fn order_and_marks_do_not_matter() {
    for (a, b) in [
        ("VORONIN, Dmitri", "Dmitri Voronin"),
        ("Jean-Pierre Nkulu", "nkulu jean pierre"),
        ("O'Neill", "ONeill"),
        ("Müller", "Muller"),
        ("Sana‘a Bank", "Sanaa Bank"),
    ] {
        assert_eq!(score(a, b), 100, "{a} | {b}");
    }
}

#[test]
fn spelling() {
    alike(&[
        ("Mohammed al-Zawiri", "Muhammad Al Zawiri"),
        ("Yusuf Haddad", "Youssef Hadad"),
        ("Abdul Rahman Karim", "Abdulrahman Kareem"),
        ("Abd al-Rahman Karimi", "Abdurrahman Karimi"),
        ("Abu Bakr Sesay", "Abubakar Sesay"),
        ("Sergey Yurchenko", "Serguei Iourtchenko"),
        ("Aleksandr Zhukovski", "Alexander Zhukovsky"),
        (
            "Shenzhen Tianlong Electronics",
            "Shen Zhen Tian Long Electronics",
        ),
        ("Uthman Karimi", "Osman Karimi"),
        ("Sergei Lawrow", "Sergey Lavrov"),
        (
            "Dmitri Wladimirowitsch Medwedew",
            "Dmitry Vladimirovich Medvedev",
        ),
        ("Jurij Sokolov", "Yuri Sokolov"),
        ("Katherine Osterfeld", "Kathrine Osterfeld"),
        ("Osterfeld Maschinenbau", "Osterfled Maschinenbau"),
    ]);
}

#[test]
fn first_letters() {
    // Among many who are called so: a common name says less than the family's.
    let letters = |i: usize| {
        (0..4)
            .map(|k| char::from(b"bdfgklmnprstvz"[((i * 31 + 7) >> (k * 2)) % 14]))
            .flat_map(|c| [c, 'a'])
            .collect::<String>()
    };
    let mut names: Vec<String> = (0..600)
        .map(|i| format!("Sergey Viktorovich {}", letters(i)))
        .collect();
    names.push("Sergey Viktorovich Lavrenko".into());
    let index = Index::new(vec![list(
        &names.iter().map(String::as_str).collect::<Vec<_>>(),
    )])
    .unwrap();
    for name in [
        "S. Lavrenko",
        "Lavrenko S.V.",
        "Лавренко С.В.",
        "Lavrenko S. V.",
        "Sergey V. Lavrenko",
        "Sergey Lavrenko",
    ] {
        let hits = index.check(&named(name), &Rules::default()).unwrap();
        assert_eq!(
            hits.iter().map(|h| h.entry.id.as_str()).collect::<Vec<_>>(),
            ["600"],
            "{name}"
        );
    }
    assert!(
        index
            .check(
                &named("T.P. Lavrenko"),
                &Rules {
                    least: 85,
                    ..Rules::default()
                }
            )
            .unwrap()
            .is_empty()
    );
    assert_eq!(score("I.B.M. Ferrox", "IBM Ferrox"), 100);
}

#[test]
fn titles_and_forms() {
    alike(&[
        ("President Dmitri Voronin", "Dmitri Voronin"),
        ("Herr Dmitri Voronin", "Voronin, Dmitri"),
        ("Господин Дмитрий Воронин", "Dmitri Voronin"),
        ("Motor Vessel Lodestar", "LODESTAR"),
        ("M/V Lodestar", "Lodestar"),
        ("MT Lodestar", "Lodestar"),
        ("Открытое акционерное общество «Ферокс»", "Ferox"),
        (
            "Общество с ограниченной ответственностью «Ферокс»",
            "OOO Ferox",
        ),
        ("天龙有限公司", "Tian Long Co., Ltd."),
    ]);
}

#[test]
fn places_behind_a_name() {
    for name in [
        "Voronin Bank (Germany)",
        "Voronin Bank AG, Hamburg Branch",
        "Voronin Bank AG (Zweigniederlassung Hamburg)",
        "Voronin Bank Switzerland GmbH",
    ] {
        assert!(
            score(name, "Voronin Bank") >= 90,
            "{name}: {}",
            score(name, "Voronin Bank")
        );
    }
    assert_eq!(
        score(
            "Voronin Bank, Hamburg Branch",
            "Voronin Bank, Hamburg Branch"
        ),
        100
    );
    // People are called so, too, and a country alone is nobody.
    assert!(score("Michael Jordan", "Michael Voronin") < 80);
    assert!(score("Germany", "Voronin Bank") == 0);
    assert!(score("Bank of Germany", "Bank of Voronin") < 80);
}

#[test]
fn scripts() {
    alike(&[
        ("Дмитрий Воронин", "Dmitri Voronin"),
        ("Γιώργος Παπαδόπουλος", "Giorgos Papadopoulos"),
        ("محمد عمر", "Mohammed Omar"),
        ("علي حسن", "Ali Hassan"),
        ("فلاديمير بوتين", "Vladimir Putin"),
        ("Βλαντίμιρ Πούτιν", "Vladimir Putin"),
        ("محمد حسن كريم", "Mohammad Hassan Karim"),
        ("عبد الستار عبد المنان", "Abdul Satar Abdul Manan"),
        ("박천산", "Pak Chon San"),
        ("王建国", "Wang Jianguo"),
        ("王建国", "WANG Jian Guo"),
        ("王建國", "王建国"),
        ("רות אברהמי", "Rut Avrahami"),
        ("בנימין נתניהו", "Benjamin Netanyahu"),
        ("مرتضی اسماعیلی", "Morteza Esmaeli"),
        ("ПАО «Северсталь»", "Severstal"),
    ]);
}

#[test]
fn tricks_with_letters() {
    // Cyrillic letters among Latin ones, something unseen in the middle, points between.
    assert_eq!(score("Vоrоnin Dmitri", "Voronin Dmitri"), 100);
    assert_eq!(score("Voro\u{200b}nin Dmi\u{ad}tri", "Voronin Dmitri"), 100);
    assert_eq!(score("S.A. Ferrox", "SA Ferrox"), 100);
}

#[test]
fn forms_of_companies_say_little() {
    alike(&[
        ("Ferrox Metals GmbH", "Ferrox Metals"),
        ("Ferrox Metals Co., Ltd.", "Ferrox Metals LLC"),
        ("ООО Ферокс", "Feroks"),
    ]);
    // ... and are no name.
    let index = Index::new(vec![list(&[
        "Ferrox Trading Co Ltd",
        "Orion Shipping Co Ltd",
    ])])
    .unwrap();
    assert!(
        index
            .check(&named("Zebulon Co Ltd"), &Rules::default())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn others_are_others() {
    for (a, b) in [
        ("John Smith", "John Smythson-Brown"),
        ("Maria Petrova", "Marina Petrenko"),
        ("Li Wei", "Li Ming"),
        ("Orion Shipping", "Orion Bakery"),
        ("Unit 100", "Unit 10"),
        ("Ahmed Hassan", "Ahmed Hussein Mahmoud"),
        ("李伟", "李明"),
        ("X", "KSS"),
        ("上海大众汽车有限公司", "Xin Yu LLC"),
    ] {
        assert!(score(a, b) < 80, "{a} | {b}: {}", score(a, b));
    }
}

#[test]
fn left_out_names_cost_little_and_added_ones_more() {
    let (less, more) = (
        score("Dmitri Voronin", "Dmitri Aleksandrovich Voronin"),
        score("Dmitri Aleksandrovich Voronin", "Dmitri Voronin"),
    );
    assert!(less >= 80 && less > more, "{less} {more}");
}
