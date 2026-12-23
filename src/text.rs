//! A name taken apart: words in small Latin letters, whatever script they came in.

use crate::weight::says_little;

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

/// The name without the branch behind it: of "Bank Voronin AG, Hamburg Branch" it is Bank Voronin AG.
pub(crate) fn whole(name: &str) -> Option<&str> {
    let (at, _) = name
        .char_indices()
        .rfind(|&(at, c)| at > 0 && matches!(c, ',' | '(' | '–'))?;
    let (head, tail) = name.split_at(at);
    let branch = tail.split(|c: char| !c.is_alphanumeric()).any(|w| {
        let w = w.to_lowercase();
        matches!(
            w.as_str(),
            "branch"
                | "filiale"
                | "zweigniederlassung"
                | "niederlassung"
                | "succursale"
                | "sucursal"
                | "филиал"
        )
    });
    // More behind it than the place is part of the name.
    let short = tail.split_whitespace().count() <= 5;
    (branch && short && head.chars().any(char::is_alphanumeric)).then_some(head)
}

/// The words of a name.
pub(crate) fn words(name: &str) -> Vec<Word> {
    let mut words = apart(name, MAX_WORDS);
    // The names of ships often begin so.
    if let [motor, vessel, _, ..] = words.as_slice()
        && motor.text == "motor"
        && matches!(vessel.text.as_str(), "vessel" | "tanker" | "ship")
    {
        words.drain(..2);
    }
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
    let mut taking = Taking::default();
    let seen: String = name.chars().filter(|&c| !unseen(c)).collect();
    // Up to here it belongs to the form of a company.
    let mut form = 0;
    let mut letters = seen.char_indices().peekable();
    while let Some((at, c)) = letters.next() {
        if taking.found.len() >= most {
            break;
        }
        if within(c) || at < form {
            continue;
        }
        let kind = script(c);
        let next = letters.peek().map(|(_, n)| *n);
        if matches!(kind, Script::Han | Script::Hangul) {
            taking.finish(false);
            let rest = seen.get(at..).unwrap_or_default();
            let known = EASTERN.iter().find(|f| rest.starts_with(**f));
            let text = match known {
                Some(_) => "ltd".to_owned(),
                None if kind == Script::Hangul => korean(c),
                None => small(c),
            };
            form = known.map_or(form, |f| at + f.len());
            let han = (kind == Script::Han && known.is_none()).then_some(c);
            taking.put(Word {
                text,
                bare: false,
                han,
            });
        } else if c.is_alphanumeric() {
            taking.run.push(c);
        } else if c == '.'
            || c == '/' && taking.run.len() == 1 && next.is_some_and(char::is_alphanumeric)
        {
            // S.A. is one word, and so are J.S.C and M/V; "Co.Ltd" are two.
            taking.finish(taking.run.len() == 1);
        } else if c != '&' || taking.run.is_empty() || next.is_none_or(char::is_whitespace) {
            taking.finish(false);
        }
    }
    taking.finish(false);
    // S.V. Lavrov: no word but two initials, unless it is the form of a company.
    let mut words = Vec::with_capacity(taking.found.len());
    for (word, grown) in taking.found {
        if grown && word.text.len() <= 3 && !says_little(&word.text) {
            words.extend(word.text.chars().map(|c| Word {
                text: c.to_string(),
                bare: false,
                han: None,
            }));
        } else {
            words.push(word);
        }
    }
    words.truncate(most);
    words
}

/// What a Greek letter and the next one stand for together.
fn greek(run: &[char], at: usize) -> Option<char> {
    Some(match (run.get(at)?, run.get(at + 1)?) {
        ('ν' | 'Ν', 'τ' | 'Τ') => 'd',
        ('μ' | 'Μ', 'π' | 'Π') => 'b',
        ('γ' | 'Γ', 'κ' | 'Κ') => 'g',
        _ => return None,
    })
}

/// Forms of companies in Chinese, Japanese and Korean, the longer ones first.
const EASTERN: [&str; 14] = [
    "股份有限公司",
    "有限责任公司",
    "有限責任公司",
    "有限公司",
    "集团公司",
    "集團公司",
    "株式会社",
    "有限会社",
    "合同会社",
    "주식회사",
    "유한회사",
    "公司",
    "集团",
    "集團",
];

/// Words being taken out of a name.
#[derive(Default)]
struct Taking {
    run: Vec<char>,
    /// Each word, and whether it grew from letters with points between.
    found: Vec<(Word, bool)>,
    /// The last one was a letter with a point behind.
    dotted: bool,
}

impl Taking {
    fn put(&mut self, word: Word) {
        if !word.text.is_empty() {
            self.found.push((word, false));
        }
    }

    /// Ends a word. `single` letters with points between grow together.
    fn finish(&mut self, single: bool) {
        if self.run.is_empty() {
            self.dotted = self.dotted && single;
            return;
        }
        let run = std::mem::take(&mut self.run);
        let one = run.len() == 1;
        let (text, bare) = latin(&run);
        // The article is written together with its word: الستار. Not that of الله, which nobody parts.
        let article = matches!(run.as_slice(), ['ا' | 'أ', 'ل', third, _, _, ..] if *third != 'ل');
        match (self.found.last_mut(), text.strip_prefix("al")) {
            (_, Some(rest)) if article => {
                self.put(Word {
                    text: "al".to_owned(),
                    bare,
                    han: None,
                });
                self.put(Word {
                    text: rest.to_owned(),
                    bare,
                    han: None,
                });
            }
            (Some((last, grown)), _) if self.dotted && one && !last.bare && last.han.is_none() => {
                last.text.push_str(&text);
                *grown = true;
            }
            _ => self.put(Word {
                text,
                bare,
                han: None,
            }),
        }
        self.dotted = single && one;
    }
}

/// A word in small Latin letters, and whether its script leaves out the vowels.
fn latin(run: &[char]) -> (String, bool) {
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
            // Omar, Ali, Abd: heard as some vowel at the beginning.
            _ if i == 0 && c == 'ع' => text.push('a'),
            // Greek writes d, b and g with two letters.
            _ if greek(run, i).is_some() => text.push(greek(run, i).unwrap_or_default()),
            _ if i > 0 && greek(run, i - 1).is_some() => {}
            _ if i == 0 && c == 'ב' => text.push('b'),
            _ if i == 0 && c == 'פ' => text.push('p'),
            _ if i == 0 && c == 'כ' => text.push('k'),
            _ if i > 0 && c == 'ו' => text.push('w'),
            _ => text.push_str(&small(c)),
        }
    }
    (text, bare)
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
        assert_eq!(of("عبد الستار"), "abd al star");
        assert_eq!(of("الطاھر الله"), "al tahr allh");
        assert_eq!(of("박천산"), "pak chon san");
        assert_eq!(of("رضا رضی"), "rda rzy");
        assert_eq!(of("בנימין נתניהו"), "bnymyn ntnyhw");
        assert_eq!(of("هيئة تحرير الشام"), "hyih thryr al sham");
        assert_eq!(of("Daedong Credit Bank (DCB)"), "daedong credit bank");
        assert_eq!(of("(DCB)"), "dcb");
        assert_eq!(of("Co.Ltd S.A. AT&T"), "co ltd sa att");
        assert_eq!(of("S.V. Lavrov"), "s v lavrov");
        assert_eq!(of("Lavrov S. V."), "lavrov s v");
        assert_eq!(of("M/V Ocean, Motor Vessel 7"), "mv ocean motor vessel 7");
        assert_eq!(of("Motor Vessel Ocean"), "ocean");
        assert_eq!(of("上海大众汽车有限公司"), "shang hai da zhong qi che ltd");
        assert_eq!(of("Βλαντίμιρ Μπάρκας"), "vladimir barkas");
        assert_eq!(
            of("Открытое акционерное общество «Ферокс»"),
            "otkrytoe aktsionernoe obshchestvo feroks"
        );
    }
}
