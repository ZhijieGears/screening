//! Numbers of passports, ships, banks: the same however they are written.

use crate::entry::IdKind;

fn plain(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

/// Of a bank: with or without the three letters of the branch it is the same one.
fn bank(plain: &str) -> Option<String> {
    let shaped = matches!(plain.len(), 8 | 11)
        && plain.is_ascii()
        && plain.bytes().take(6).all(|b| b.is_ascii_uppercase());
    shaped.then(|| plain.chars().take(8).collect())
}

/// Of a Russian tax office (KPP): hundreds of companies have the same.
fn office(plain: &str) -> bool {
    plain.len() == 9 && plain.bytes().all(|b| b.is_ascii_digit()) && plain.ends_with("01001")
}

/// How a number is looked for. A field may hold several: "ИНН 7704734000 / 770301001 (Russia)".
pub(crate) fn keys(kind: IdKind, value: &str) -> Vec<String> {
    let mut keys = match kind {
        // Big and small letters are different ones there.
        IdKind::Wallet => vec![value.split_whitespace().collect()],
        IdKind::Email | IdKind::Website => vec![web(value)],
        IdKind::Phone => vec![value.chars().filter(char::is_ascii_digit).collect()],
        IdKind::Bic => bank(&plain(value)).into_iter().collect(),
        _ => {
            let mut keys: Vec<String> = Vec::new();
            for part in value.split(|c: char| {
                c.is_whitespace() || matches!(c, '/' | ',' | ';' | '(' | ')' | ':')
            }) {
                let part = plain(part);
                // IMO9562233 and 9562233 are one.
                let part = part.strip_prefix("IMO").unwrap_or(&part);
                if part.len() >= 5 && part.chars().any(|c| c.is_ascii_digit()) {
                    keys.push(part.to_owned());
                }
            }
            let whole = plain(value);
            let whole = whole.strip_prefix("IMO").unwrap_or(&whole);
            // On the tail of an aircraft there may be letters only: EP-MMH.
            if whole.len() >= 4
                && (kind == IdKind::Aircraft || whole.chars().any(|c| c.is_ascii_digit()))
            {
                keys.push(whole.to_owned());
            }
            keys.retain(|k| !office(k));
            keys
        }
    };
    keys.retain(|k| !k.is_empty());
    keys.sort();
    keys.dedup();
    keys
}

fn web(value: &str) -> String {
    let small = value.trim().to_lowercase();
    let bare = small
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.");
    bare.trim_end_matches('/').to_owned()
}

/// How a number is looked for of which nobody said what it is.
pub(crate) fn asked(kind: Option<IdKind>, value: &str) -> Vec<String> {
    let Some(kind) = kind else {
        let mut all = keys(IdKind::Other, value);
        all.extend(keys(IdKind::Bic, value));
        if value.contains(['@', '.']) {
            all.push(web(value));
        } else if value.trim().len() >= 25 && !value.trim().contains(char::is_whitespace) {
            all.push(value.trim().to_owned());
        }
        all.sort();
        all.dedup();
        return all;
    };
    keys(kind, value)
}

/// Whether two sorts may be the same: lists are not strict about them.
pub(crate) fn same(asked: Option<IdKind>, there: IdKind) -> bool {
    use IdKind::{Company, National, Other, Passport, Tax};
    let loose = |k| matches!(k, Company | National | Other | Passport | Tax);
    asked.is_none_or(|a| a == there || loose(a) && loose(there))
}

/// What may be a number within a text: written in one piece, long enough not to be there by chance.
pub(crate) fn in_text(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for word in text.split(|c: char| {
        c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | ':' | '/' | '"' | '<' | '>')
    }) {
        let word = word.trim_matches(['.', '-', '#', '\'']);
        if word.len() >= 25 {
            found.push(word.to_owned());
        }
        if word.contains('@') {
            found.push(web(word));
        }
        let plain = plain(word);
        let number = plain.strip_prefix("IMO").unwrap_or(&plain);
        if number.len() >= 7 && number.bytes().any(|b| b.is_ascii_digit()) && !office(number) {
            found.push(number.to_owned());
        }
        // In capitals, or any word of eight letters would be a bank.
        found.extend(bank(&plain).filter(|_| !word.bytes().any(|b| b.is_ascii_lowercase())));
    }
    found.sort();
    found.dedup();
    found
}

/// Whether a number found in a text says that somebody is meant: seven digits are a ship's or anything's.
pub(crate) fn tells(key: &str, kind: IdKind) -> bool {
    match kind {
        IdKind::Imo => ship(key),
        IdKind::Phone | IdKind::Website => false,
        IdKind::Bic | IdKind::Wallet | IdKind::Email => true,
        _ => key.len() >= 8,
    }
}

/// The last digit of an IMO number is reckoned from the others.
fn ship(key: &str) -> bool {
    let digits: Vec<u32> = key.chars().filter_map(|c| c.to_digit(10)).collect();
    let sum: u32 = digits
        .iter()
        .take(6)
        .zip([7, 6, 5, 4, 3, 2])
        .map(|(d, w)| d * w)
        .sum();
    digits.len() == 7 && digits.last() == Some(&(sum % 10))
}
