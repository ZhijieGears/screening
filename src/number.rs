//! Numbers of passports, ships, banks: the same however they are written.

use crate::entry::IdKind;

/// How a number is looked for. A field may hold several: "ИНН 7704734000 / 770301001 (Russia)".
pub(crate) fn keys(kind: IdKind, value: &str) -> Vec<String> {
    let plain = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_uppercase)
            .collect::<String>()
    };
    match kind {
        // Big and small letters are different ones there.
        IdKind::Wallet => vec![value.split_whitespace().collect()],
        IdKind::Email | IdKind::Website => {
            let small = value.trim().to_lowercase();
            let bare = small
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .trim_start_matches("www.")
                .trim_end_matches('/');
            vec![bare.to_owned()]
        }
        IdKind::Phone => vec![value.chars().filter(char::is_ascii_digit).collect()],
        _ => {
            let whole = plain(value);
            let mut keys: Vec<String> = Vec::new();
            for part in value.split(|c: char| {
                c.is_whitespace() || matches!(c, '/' | ',' | ';' | '(' | ')' | ':')
            }) {
                let part = plain(part);
                // IMO9562233 and 9562233 are one.
                let part = part.strip_prefix("IMO").map_or(part.clone(), str::to_owned);
                if part.len() >= 5 && part.chars().any(|c| c.is_ascii_digit()) {
                    keys.push(part);
                }
            }
            let whole = whole
                .strip_prefix("IMO")
                .map_or(whole.clone(), str::to_owned);
            if whole.len() >= 4 && whole.chars().any(|c| c.is_ascii_digit())
                || kind == IdKind::Bic && whole.len() >= 8
            {
                keys.push(whole);
            }
            keys.sort();
            keys.dedup();
            keys
        }
    }
}

/// Whether two sorts may be the same: lists are not strict about them.
pub(crate) fn same(asked: Option<IdKind>, there: IdKind) -> bool {
    use IdKind::{Company, National, Other, Passport, Tax};
    let loose = |k| matches!(k, Company | National | Other | Passport | Tax);
    asked.is_none_or(|a| a == there || loose(a) && loose(there))
}
