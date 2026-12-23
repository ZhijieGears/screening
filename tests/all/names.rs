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
        ("Jurij Sokolov", "Yuri Sokolov"),
        ("Katherine Osterfeld", "Kathrine Osterfeld"),
        ("Osterfeld Maschinenbau", "Osterfled Maschinenbau"),
    ]);
}

#[test]
fn scripts() {
    alike(&[
        ("Дмитрий Воронин", "Dmitri Voronin"),
        ("Γιώργος Παπαδόπουλος", "Giorgos Papadopoulos"),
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
