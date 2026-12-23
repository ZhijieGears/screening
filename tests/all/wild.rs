use screening::{Birth, Index, List, Party, Rules};

use crate::formats::ALL;
use crate::{list, named};

/// Numbers that look like chance, always the same.
fn next(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 11) as usize
}

#[test]
fn half_a_list_is_never_a_list() {
    for (name, file) in ALL {
        let whole = file.trim_end();
        for cut in (0..whole.len()).filter(|&c| whole.is_char_boundary(c)) {
            assert!(
                List::read(&whole.as_bytes()[..cut]).is_err(),
                "{name} cut at {cut}"
            );
        }
    }
}

#[test]
fn damaged_lists_end_in_an_error_or_a_list() {
    let mut seed = 7;
    for (_, file) in ALL {
        for _ in 0..3000 {
            let mut bytes = file.as_bytes().to_vec();
            for _ in 0..=next(&mut seed) % 4 {
                let at = next(&mut seed) % bytes.len();
                match next(&mut seed) % 3 {
                    0 => bytes[at] = b"<>&\"'/= 09aZ\xff"[next(&mut seed) % 13],
                    1 => {
                        bytes.remove(at);
                    }
                    _ => {
                        let to = (at + next(&mut seed) % 200).min(bytes.len());
                        let piece = bytes[at..to].to_vec();
                        bytes.splice(at..at, piece);
                    }
                }
            }
            if let Ok(list) = List::read(&bytes) {
                Index::new(vec![list]).unwrap();
            }
        }
    }
}

#[test]
fn deep_and_long_things() {
    let deep = format!("<sdnList>{}", "<sdnEntry>".repeat(200_000));
    assert!(List::read(deep.as_bytes()).is_err());
    assert!(List::read("{\"results\":[".repeat(100_000).as_bytes()).is_err());
    let years = "1960 to ".repeat(100_000);
    let file = format!(
        "<sdnList><publshInformation><Publish_Date>12/18/2026</Publish_Date><Record_Count>1</Record_Count></publshInformation><sdnEntry><uid>1</uid><lastName>A</lastName><sdnType>Individual</sdnType><dateOfBirthList><dateOfBirthItem><dateOfBirth>{years}</dateOfBirth></dateOfBirthItem></dateOfBirthList></sdnEntry></sdnList>"
    );
    assert!(List::read(file.as_bytes()).is_ok());
}

#[test]
fn any_letters_may_be_asked_for() {
    let index = Index::new(vec![list(&[
        "Dmitri Voronin",
        "王建国",
        "محمد حسن",
        "X 1",
        "Öl & Gas",
    ])])
    .unwrap();
    let mut seed = 11;
    let from: Vec<char> = "aeiouvrndmtXZ019 .,-'&()األ محدьъЖЁß王建😀\u{301}\u{200b}\u{0}ﷺ㈱Ⅷ½"
        .chars()
        .collect();
    for _ in 0..20_000 {
        let name: String = (0..next(&mut seed) % 40)
            .map(|_| from[next(&mut seed) % from.len()])
            .collect();
        let party = Party {
            birth: Birth::year(1970),
            ids: vec![(None, name.clone())],
            ..named(&name)
        };
        if let Ok(hits) = index.check(
            &party,
            &Rules {
                least: 1,
                ..Rules::default()
            },
        ) {
            assert!(hits.iter().all(|h| h.score <= 100));
        }
        index
            .check_text(
                &name,
                &Rules {
                    least: 1,
                    ..Rules::default()
                },
            )
            .unwrap();
    }
}
