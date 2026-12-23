//! A name taken apart: words in small Latin letters, whatever script they came in.

/// More words than this no name has: what is behind them is not looked at.
pub(crate) const MAX_WORDS: usize = 32;

/// A word of a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Word {
    /// In small Latin letters and digits.
    pub text: String,
    /// It came in a script that leaves out the short vowels.
    pub bare: bool,
    /// The Chinese character it is.
    pub han: Option<char>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    Latin,
    /// Letters of which some look like Latin ones: Cyrillic and Greek.
    Alike,
    Bare,
    Han,
    Hangul,
    Other,
}

fn script(c: char) -> Script {
    match c as u32 {
        0x41..=0x5a | 0x61..=0x7a | 0xc0..=0x24f | 0x1e00..=0x1eff => Script::Latin,
        0x370..=0x52f | 0x1f00..=0x1fff | 0x2de0..=0x2dff | 0xa640..=0xa69f => Script::Alike,
        0x590..=0x8ff | 0xfb1d..=0xfdff | 0xfe70..=0xfefc => Script::Bare,
        0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x3ffff => Script::Han,
        0xac00..=0xd7af => Script::Hangul,
        _ => Script::Other,
    }
}

/// The Latin letter a Cyrillic or Greek one looks like.
fn looks_like(c: char) -> Option<char> {
    Some(match c {
        'а' | 'А' | 'Α' | 'α' => 'a',
        'В' | 'Β' => 'b',
        'с' | 'С' | 'ϲ' => 'c',
        'ԁ' => 'd',
        'е' | 'Е' | 'ё' | 'Ё' | 'Ε' => 'e',
        'һ' | 'Н' | 'Η' => 'h',
        'і' | 'І' | 'ї' | 'Ї' | 'Ι' | 'ι' => 'i',
        'ј' | 'Ј' => 'j',
        'к' | 'К' | 'Κ' | 'κ' => 'k',
        'М' | 'Μ' => 'm',
        'Ν' => 'n',
        'о' | 'О' | 'Ο' | 'ο' => 'o',
        'р' | 'Р' | 'Ρ' | 'ρ' => 'p',
        'ԛ' => 'q',
        'ѕ' | 'Ѕ' => 's',
        'Т' | 'Τ' | 'т' | 'τ' => 't',
        'ν' => 'v',
        'ԝ' => 'w',
        'х' | 'Х' | 'Χ' | 'χ' => 'x',
        'у' | 'У' | 'Υ' | 'γ' => 'y',
        'Ζ' => 'z',
        _ => return None,
    })
}

/// The sound of the Cyrillic letter a Latin one looks like, where it is another one.
fn stands_for(c: char) -> Option<&'static str> {
    Some(match c {
        'B' => "v",
        'c' | 'C' => "s",
        'H' => "n",
        'p' | 'P' => "r",
        'x' | 'X' => "kh",
        'y' | 'Y' => "u",
        _ => return None,
    })
}

/// Seen by nobody: joiners, marks of direction, soft hyphens, accents standing alone.
fn unseen(c: char) -> bool {
    matches!(c as u32,
        0xad | 0x34f | 0x61c | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfe00..=0xfe0f | 0xfeff
        | 0x300..=0x36f | 0x483..=0x489 | 0x591..=0x5bd | 0x5bf..=0x5c7 | 0x610..=0x61a | 0x640 | 0x64b..=0x65f | 0x670 | 0x6d6..=0x6ed)
}

/// Stands within a word without parting it: O'Neill, Sana'a.
fn within(c: char) -> bool {
    matches!(
        c,
        '\'' | '’'
            | '‘'
            | '`'
            | '´'
            | 'ʼ'
            | 'ʻ'
            | 'ʿ'
            | 'ʾ'
            | '′'
            | '"'
            | '״'
            | '׳'
            | '“'
            | '”'
    )
}

/// The words of a name.
pub(crate) fn words(name: &str) -> Vec<Word> {
    let mut words = apart(name, MAX_WORDS);
    if name.contains('(') {
        // Daedong Credit Bank (DCB): the same once more.
        let firsts: String = words.iter().filter_map(|w| w.text.chars().next()).collect();
        words.retain(|w| w.han.is_some() || w.text.len() < 3 || !firsts.contains(&w.text));
    }
    words
}

/// The words of a whole text.
pub(crate) fn all_words(text: &str) -> Vec<Word> {
    apart(text, usize::MAX)
}

fn apart(name: &str, most: usize) -> Vec<Word> {
    let mut found: Vec<Word> = Vec::new();
    let mut run: Vec<char> = Vec::new();
    let mut dotted = false;
    let mut letters = name.chars().filter(|&c| !unseen(c)).peekable();
    while let Some(c) = letters.next() {
        if found.len() >= most {
            break;
        }
        if within(c) {
            continue;
        }
        let kind = script(c);
        if matches!(kind, Script::Han | Script::Hangul) {
            finish(&mut run, &mut found, &mut dotted, false);
            let text = if kind == Script::Hangul {
                korean(c)
            } else {
                small(c)
            };
            if !text.is_empty() {
                found.push(Word {
                    text,
                    bare: false,
                    han: (kind == Script::Han).then_some(c),
                });
            }
        } else if c.is_alphanumeric() {
            run.push(c);
        } else if c == '.' {
            // S.A. is one word, and so is J.S.C; "Co.Ltd" are two.
            let single = run.len() == 1;
            finish(&mut run, &mut found, &mut dotted, single);
        } else {
            let more =
                c == '&' && letters.peek().is_some_and(|n| !n.is_whitespace()) && !run.is_empty();
            if !more {
                finish(&mut run, &mut found, &mut dotted, false);
            }
        }
    }
    if found.len() < most {
        finish(&mut run, &mut found, &mut dotted, false);
    }
    found
}

/// Ends a word. `single` letters with points between grow together.
fn finish(run: &mut Vec<char>, found: &mut Vec<Word>, dotted: &mut bool, single: bool) {
    if run.is_empty() {
        *dotted = *dotted && single;
        return;
    }
    let latin = run.iter().any(|&c| script(c) == Script::Latin);
    let alike = run.iter().any(|&c| script(c) == Script::Alike);
    let bare = run.iter().any(|&c| script(c) == Script::Bare);
    // One word in two scripts: somebody put in letters that only look like those of the other. It is in the script of
    // the letters that look like none.
    let mixed = latin && alike;
    let own = mixed
        && run
            .iter()
            .any(|&c| script(c) == Script::Alike && looks_like(c).is_none());
    // Letters that Arabic does not have: there the four s and z of Arabic are read as such.
    let persian = run
        .iter()
        .any(|&c| matches!(c, 'ی' | 'ک' | 'گ' | 'پ' | 'چ' | 'ژ'));
    let mut text = String::with_capacity(run.len() + 4);
    for (i, &c) in run.iter().enumerate() {
        match (looks_like(c), stands_for(c)) {
            (Some(like), _) if mixed && !own => text.push(like),
            (_, Some(sound)) if own => text.push_str(sound),
            _ if persian && matches!(c, 'ض' | 'ظ' | 'ذ') => text.push('z'),
            _ if persian && c == 'ث' => text.push('s'),
            // Three Hebrew letters are hard only at the beginning; another is a vowel, but not there.
            _ if i == 0 && c == 'ב' => text.push('b'),
            _ if i == 0 && c == 'פ' => text.push('p'),
            _ if i == 0 && c == 'כ' => text.push('k'),
            _ if i > 0 && c == 'ו' => text.push('w'),
            _ => text.push_str(&small(c)),
        }
    }
    let one = run.len() == 1;
    // The article is written together with its word: الستار. Not that of الله, which nobody parts.
    let article = matches!(run.as_slice(), ['ا' | 'أ', 'ل', third, _, _, ..] if *third != 'ل');
    run.clear();
    if let (true, Some(rest)) = (article, text.strip_prefix("al")) {
        found.push(Word {
            text: "al".to_owned(),
            bare,
            han: None,
        });
        text = rest.to_owned();
    }
    if !text.is_empty() {
        match found.last_mut() {
            Some(last) if *dotted && one && !last.bare && last.han.is_none() => {
                last.text.push_str(&text)
            }
            _ => found.push(Word {
                text,
                bare,
                han: None,
            }),
        }
    }
    *dotted = single && one;
}

/// A Korean syllable as names are written in passports and on lists: Pak, Chon, Yong.
fn korean(c: char) -> String {
    const FIRST: [&str; 19] = [
        "k", "k", "n", "t", "t", "r", "m", "p", "p", "s", "s", "", "j", "j", "ch", "k", "t", "p",
        "h",
    ];
    const VOWEL: [&str; 21] = [
        "a", "ae", "ya", "yae", "o", "e", "yo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo",
        "we", "wi", "yu", "u", "ui", "i",
    ];
    const LAST: [&str; 28] = [
        "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p",
        "p", "t", "t", "ng", "t", "t", "k", "t", "p", "t",
    ];
    let at = (c as usize).saturating_sub(0xac00);
    let of = |table: &[&'static str], i: usize| table.get(i).copied().unwrap_or("");
    [
        of(&FIRST, at / 588),
        of(&VOWEL, at % 588 / 28),
        of(&LAST, at % 28),
    ]
    .concat()
}

fn small(c: char) -> String {
    if c.is_ascii() {
        return c.to_ascii_lowercase().to_string();
    }
    match c {
        'ь' | 'Ь' | 'ъ' | 'Ъ' => String::new(),
        'ا' | 'أ' | 'آ' | 'ٱ' => "a".to_owned(),
        'إ' => "i".to_owned(),
        _ => any_ascii::any_ascii_char(c)
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn scripts_become_latin() {
        let of = |name: &str| {
            super::words(name)
                .into_iter()
                .map(|w| w.text)
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(of("عبد الستار"), "bd al star");
        assert_eq!(of("الطاھر الله"), "al tahr allh");
        assert_eq!(of("박천산"), "pak chon san");
        assert_eq!(of("رضا رضی"), "rda rzy");
        assert_eq!(of("בנימין נתניהו"), "bnymyn ntnyhw");
        assert_eq!(of("هيئة تحرير الشام"), "hyih thryr al sham");
        assert_eq!(of("Daedong Credit Bank (DCB)"), "daedong credit bank");
        assert_eq!(of("(DCB)"), "dcb");
        assert_eq!(of("Co.Ltd S.A. AT&T"), "co ltd sa att");
    }
}
