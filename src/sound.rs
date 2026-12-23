//! How alike two words are: letters that sound alike, vowels and doubled letters cost little.
#![allow(
    clippy::indexing_slicing,
    reason = "rows and signs are within LONGEST, which the first lines see to"
)]

/// Above this many letters a word is cut.
pub(crate) const LONGEST: usize = 24;

/// Below this two words are not the same one.
pub(crate) const LEAST: f32 = 0.72;

/// The same word, written by its sound: one sign for what is spelt with several letters.
/// `S` is sh, `C` is ch, `X` is kh, `Z` is zh, `T` is th, `D` is dh.
/// `bare` words have no short vowels: t and z that meet in them are two letters.
pub(crate) fn sound(word: &str, bare: bool) -> Vec<u8> {
    let b = word.as_bytes();
    let mut s: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        let rest = b.get(i..).unwrap_or_default();
        let (sign, long): (&[u8], usize) = match c {
            b's' if rest.starts_with(b"shch") => (b"S", 4),
            b's' if rest.starts_with(b"sch") => (b"S", 3),
            b't' if rest.starts_with(b"tsch") => (b"C", 4),
            b't' if rest.starts_with(b"tch") => (b"C", 3),
            b's' if rest.starts_with(b"sh") => (b"S", 2),
            b'c' if rest.starts_with(b"ch") || rest.starts_with(b"cz") => (b"C", 2),
            b'k' if rest.starts_with(b"kh") => (b"X", 2),
            b'z' if rest.starts_with(b"zh") => (b"Z", 2),
            b'p' if rest.starts_with(b"ph") => (b"f", 2),
            b't' if rest.starts_with(b"th") => (b"T", 2),
            b't' if !bare && rest.starts_with(b"tz") || !bare && rest.starts_with(b"ts") => {
                (b"c", 2)
            }
            b'd' if rest.starts_with(b"dh") => (b"D", 2),
            b'd' if !bare && rest.starts_with(b"dj") || !bare && rest.starts_with(b"dz") => {
                (b"j", 2)
            }
            b'g' if rest.starts_with(b"gh") => (b"g", 2),
            b'c' if rest.starts_with(b"ck") => (b"k", 2),
            // Ouali is Wali.
            b'o' if i == 0 && rest.starts_with(b"ou") && rest.get(2).is_some_and(|&v| vowel(v)) => {
                (b"w", 2)
            }
            b'o' if rest.starts_with(b"ou") || rest.starts_with(b"oo") => (b"u", 2),
            b'e' if rest.starts_with(b"ee") => (b"i", 2),
            b'e' if rest.starts_with(b"ei") || rest.starts_with(b"ey") => (b"ei", 2),
            b'i' if rest.starts_with(b"iy") => (b"i", 2),
            b'y' if rest.starts_with(b"yi") => (b"i", 2),
            b'x' => (b"ks", 1),
            b'q' => (b"k", 1),
            _ => (b"", 1),
        };
        let signs = if sign.is_empty() {
            std::slice::from_ref(&c)
        } else {
            sign
        };
        for &sign in signs {
            // Doubled letters are one, digits are not: 100 is not 10.
            if s.last() != Some(&sign) || sign.is_ascii_digit() {
                s.push(sign);
            }
        }
        i += long;
    }
    s.truncate(LONGEST);
    s
}

fn vowel(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
}

/// What it costs to write one sign for the other.
fn change(a: u8, b: u8) -> f32 {
    if a == b {
        return 0.0;
    }
    if a.is_ascii_digit() || b.is_ascii_digit() {
        return 3.0;
    }
    if vowel(a) && vowel(b) {
        return match (a.min(b), a.max(b)) {
            (b'i', b'y') => 0.1,
            (b'a', b'e') | (b'o', b'u') | (b'e', b'i') => 0.3,
            _ => 0.45,
        };
    }
    match (a.min(b), a.max(b)) {
        (b'T', b't') | (b'D', b'd') => 0.1,
        // Uthman and Osman, Dhahabi and Zahabi.
        (b'T', b's') | (b'D', b'z') => 0.2,
        (b'v', b'w') | (b'c', b'k') | (b'X', b'h') | (b'X', b'k') | (b'Z', b'j') | (b'j', b'y') => {
            0.25
        }
        (b'c', b's')
        | (b's', b'z')
        | (b'S', b's')
        | (b'C', b'S')
        | (b'C', b'c')
        | (b'Z', b'z')
        | (b'C', b'j')
        | (b'f', b'v')
        | (b'g', b'k') => 0.4,
        (b'd', b't')
        | (b'b', b'p')
        | (b'g', b'j')
        | (b'g', b'h')
        | (b'h', b'k')
        | (b'b', b'v')
        | (b'c', b'z')
        | (b'd', b'z')
        | (b's', b't')
        | (b'X', b'g')
        | (b'S', b'Z') => 0.5,
        (b'i', b'j') | (b'u', b'w') | (b'u', b'v') | (b'o', b'w') => 0.35,
        (b'm', b'n') => 0.6,
        _ => 1.0,
    }
}

/// Whether a word that begins with the one may be meant by an initial that sounds like the other.
pub(crate) fn initial(a: u8, b: u8) -> bool {
    change(a, b) <= 0.25
}

/// What it costs to leave a sign out. `bare`: the other word came without short vowels.
fn leave(c: u8, before: Option<u8>, bare: bool) -> f32 {
    match c {
        b'0'..=b'9' => 3.0,
        _ if vowel(c) => {
            if bare {
                0.08
            } else {
                0.4
            }
        }
        b'h' => 0.35,
        b'w' => 0.6,
        _ if before == Some(c) => 0.1,
        _ => 1.0,
    }
}

/// One word measured against many. If these come in order, what they begin with alike is reckoned once.
pub(crate) struct Measure {
    word: Vec<u8>,
    bare: bool,
    /// What it costs to turn the first signs of the other word into the first of this: a row for each of its signs.
    rows: [[f32; LONGEST + 1]; LONGEST + 1],
    /// Below this no row up to here comes: too much stays too much.
    floors: [f32; LONGEST + 1],
    /// So many rows are of the word before.
    done: usize,
}

impl Measure {
    pub fn new(word: &[u8], bare: bool) -> Self {
        let word: Vec<u8> = word.iter().take(LONGEST).copied().collect();
        Self {
            word,
            bare,
            rows: [[0.0; LONGEST + 1]; LONGEST + 1],
            floors: [0.0; LONGEST + 1],
            done: 0,
        }
    }

    /// How alike they are, from 0 to 1. `same`: so many signs it begins with are those of the word before, and `bare`
    /// is the same, too; 0 if there was none.
    pub fn alike(&mut self, other: &[u8], bare: bool, same: usize) -> f32 {
        let (n, m) = (self.word.len(), other.len());
        self.done = self.done.min(same);
        if self.word == other {
            return 1.0;
        }
        if n == 0 || m == 0 || m > LONGEST {
            return 0.0;
        }
        let mixed = self.bare != bare;
        let most = n.max(m) as f32 * (1.0 - LEAST);
        if self.floors[self.done] > most {
            return 0.0;
        }
        if self.done == 0 {
            // The first row depends on whether the other one is bare.
            let mut sum = 0.0;
            for i in 0..n {
                sum += leave(self.word[i], i.checked_sub(1).map(|p| self.word[p]), bare);
                self.rows[0][i + 1] = sum;
            }
        }
        for r in self.done..m {
            let y = other[r];
            let drop = leave(y, r.checked_sub(1).map(|p| other[p]), self.bare);
            let mut left = self.rows[r][0] + drop;
            let mut low = left;
            self.rows[r + 1][0] = left;
            for i in 0..n {
                let x = self.word[i];
                let before = i.checked_sub(1).map(|p| self.word[p]);
                // Without vowels in one of them, its a, y and w stand for any that sound a little like them.
                let turn = match change(x, y) {
                    cost if cost > 0.15
                        && mixed
                        && (vowel(x) && vowel(y)
                            || matches!((x.min(y), x.max(y)), (b'o' | b'u', b'w'))) =>
                    {
                        0.15
                    }
                    // Arabic has no p, v and g of its own.
                    cost if cost > 0.2
                        && mixed
                        && matches!(
                            (x.min(y), x.max(y)),
                            (b'b', b'p') | (b'f', b'v') | (b'g', b'j') | (b'g', b'k')
                        ) =>
                    {
                        0.2
                    }
                    cost => cost,
                };
                let mut cost = (self.rows[r][i] + turn)
                    .min(self.rows[r][i + 1] + drop)
                    .min(left + leave(x, before, bare));
                if r > 0 && i > 0 && before == Some(y) && other[r - 1] == x {
                    cost = cost.min(self.rows[r - 1][i - 1] + 0.6);
                }
                self.rows[r + 1][i + 1] = cost;
                low = low.min(cost);
                left = cost;
            }
            self.floors[r + 1] = low.max(self.floors[r]);
            self.done = r + 1;
            if low > most {
                return 0.0;
            }
        }
        let cost = self.rows[m][n];
        let long = if mixed {
            (n + m) as f32 / 2.0
        } else {
            n.max(m) as f32
        };
        // The first letter is seldom the one that is wrong.
        let first = if change(self.word[0], other[0]) > 0.45 {
            0.15
        } else {
            0.0
        };
        (1.0 - (cost + first) / long).clamp(0.0, 0.99)
    }
}

/// How the letters are read that have two readings: `w`, `j` as in Jurij, `th` and `dh`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// w is a consonant at the beginning only, j is as in John.
    Usual,
    /// w is u, j is i, th and dh are s.
    Soft,
    /// Every w is v: Lawrow.
    German,
}

/// What is left of a word when all that differs between spellings is gone, once for each way to read it. Words that
/// may be the same have the same bones, or bones of which one is missing.
pub(crate) fn bones(sound: &[u8]) -> impl Iterator<Item = Vec<u8>> {
    let soft =
        sound.iter().any(|c| matches!(c, b'j' | b'T' | b'D')) || sound.first() == Some(&b'w');
    let german = sound.iter().skip(1).any(|&c| c == b'w');
    let readings = [
        Some(Reading::Usual),
        soft.then_some(Reading::Soft),
        german.then_some(Reading::German),
    ];
    readings
        .into_iter()
        .flatten()
        .map(|reading| read(sound, reading))
}

fn read(sound: &[u8], reading: Reading) -> Vec<u8> {
    let soft = reading == Reading::Soft;
    let mut bones: Vec<u8> = Vec::with_capacity(8);
    for (i, &c) in sound.iter().enumerate() {
        let bone = match c {
            b'a' | b'e' | b'i' | b'o' | b'u' | b'y' | b'h' => continue,
            b'w' if soft || i > 0 && reading != Reading::German => continue,
            b'j' if soft => continue,
            b'T' | b'D' if soft => b's',
            b'b' | b'p' => b'b',
            b'f' | b'v' | b'w' => b'f',
            b'd' | b't' | b'T' | b'D' => b't',
            b'c' | b'k' | b'g' | b'X' => b'k',
            b's' | b'z' | b'S' | b'Z' | b'C' | b'j' => b's',
            b'm' | b'n' => b'n',
            other => other,
        };
        if bones.last() != Some(&bone) || bone.is_ascii_digit() {
            bones.push(bone);
        }
    }
    bones
}
