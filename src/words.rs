//! All words on the lists, and those that may be the same as one that is asked for.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use crate::sound::{LEAST, LONGEST, Measure, bones, sound};
use crate::text::Word;

/// FNV-1a: short keys, and the same on every machine.
#[derive(Clone)]
pub(crate) struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

pub(crate) type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;

pub(crate) type FastSet<K> = HashSet<K, BuildHasherDefault<Fnv>>;

fn hash(bytes: impl Iterator<Item = u8>) -> u32 {
    let mut h = Fnv::default();
    bytes.for_each(|b| h.write(&[b]));
    (h.finish() ^ (h.finish() >> 32)) as u32
}

/// A word on the lists.
#[derive(Debug)]
struct Known {
    /// Where its sound stands in `sounds`.
    from: u32,
    long: u8,
    bare: bool,
    /// Put together of several.
    joined: bool,
    han: Option<char>,
    /// Letters as it is written.
    letters: u8,
    /// In how many names.
    names: u32,
    fixed: Option<f32>,
}

/// Every word once, by number.
#[derive(Debug, Default)]
pub(crate) struct Words {
    known: Vec<Known>,
    sounds: Vec<u8>,
    by_word: FastMap<Word, u32>,
    /// In order of the bones, then of the sound.
    by_bones: Vec<Boned>,
}

/// A word under the hash of its bones, or of its bones without one.
#[derive(Clone, Copy, Debug)]
struct Boned {
    key: u32,
    word: u32,
    /// With so many signs the one before under this key begins, too.
    same: u8,
}

/// A word on the lists that may be the one asked for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Like {
    pub word: u32,
    pub how: f32,
}

/// What forms of companies and single letters count for.
pub(crate) fn fixed(word: &Word) -> Option<f32> {
    match word.text.as_str() {
        text if crate::weight::is_form(text) => Some(0.03),
        text if crate::weight::is_beside(text) => Some(0.04),
        text if text.len() == 1 && word.han.is_none() => Some(0.12),
        _ => None,
    }
}

/// The bones, and the bones with one left out: two words whose bones differ in one have one of these in common.
fn keys(sound: &[u8], missing: bool) -> Vec<u32> {
    let mut keys = Vec::new();
    for bones in bones(sound) {
        keys.push(hash(bones.iter().copied()));
        // Of two there is not enough left.
        if missing && bones.len() >= 3 {
            for skip in 0..bones.len() {
                keys.push(hash(
                    bones
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != skip)
                        .map(|(_, b)| *b),
                ));
            }
        }
    }
    keys.sort_unstable();
    keys.dedup();
    keys
}

impl Words {
    /// The number of a word; `whole` if a letter may be missing: not of words put together, which are many.
    pub fn add(&mut self, word: Word, whole: bool, joined: bool) -> u32 {
        let next = self.known.len() as u32;
        let at = *self.by_word.entry(word.clone()).or_insert(next);
        if let Some(known) = self.known.get_mut(at as usize) {
            // First seen as two words written as one, now as a word.
            if known.joined && !joined {
                known.joined = false;
                let keys = keys(&sound(&word.text, word.bare), whole);
                self.by_bones.extend(keys.into_iter().map(|key| Boned {
                    key,
                    word: at,
                    same: 0,
                }));
            }
        } else {
            let sign = sound(&word.text, word.bare);
            for key in keys(&sign, whole) {
                self.by_bones.push(Boned {
                    key,
                    word: at,
                    same: 0,
                });
            }
            self.known.push(Known {
                from: self.sounds.len() as u32,
                long: sign.len() as u8,
                bare: word.bare,
                joined,
                letters: word.text.len().min(255) as u8,
                han: word.han,
                names: 0,
                fixed: fixed(&word),
            });
            self.sounds.extend(&sign);
        }
        at
    }

    /// Another name has this word.
    pub fn count(&mut self, word: u32) {
        if let Some(known) = self.known.get_mut(word as usize) {
            known.names += 1;
        }
    }

    pub fn names(&self, word: u32) -> u32 {
        self.known.get(word as usize).map_or(0, |k| k.names)
    }

    /// What it counts for whatever the lists say; `None` if that depends on how many have it.
    pub fn weight(&self, word: u32) -> Option<f32> {
        self.known.get(word as usize).and_then(|k| k.fixed)
    }

    /// The first sign of its sound, and whether it is a letter alone.
    pub fn first(&self, word: u32) -> Option<(u8, bool)> {
        let known = self.known.get(word as usize)?;
        Some((
            *self.sound(known).first()?,
            known.letters == 1 && known.han.is_none(),
        ))
    }

    pub fn len(&self) -> usize {
        self.known.len()
    }

    /// Once all are there.
    pub fn sort(&mut self) {
        let mut all = std::mem::take(&mut self.by_bones);
        let of = |word: u32| {
            self.known
                .get(word as usize)
                .map(|k| (k.bare, self.sound(k)))
        };
        all.sort_unstable_by(|a, b| {
            a.key
                .cmp(&b.key)
                .then_with(|| of(a.word).cmp(&of(b.word)))
                .then(a.word.cmp(&b.word))
        });
        all.dedup_by_key(|b| (b.key, b.word));
        let mut last: Option<(u32, bool, &[u8])> = None;
        for one in &mut all {
            let now = of(one.word).map(|(bare, sound)| (one.key, bare, sound));
            if let (Some((k, b, s)), Some((key, bare, sound))) = (last, now)
                && (k, b) == (key, bare)
            {
                one.same = s.iter().zip(sound).take_while(|(a, b)| a == b).count() as u8;
            }
            last = now;
        }
        all.shrink_to_fit();
        self.by_bones = all;
        self.sounds.shrink_to_fit();
    }

    /// All words that may be this one, each once.
    pub fn like(&self, word: &Word, joined: bool) -> Vec<Like> {
        let sign = sound(&word.text, word.bare);
        let mut measure = Measure::new(&sign, word.bare);
        let mut found: Vec<Like> = Vec::new();
        for key in keys(&sign, true) {
            let from = self.by_bones.partition_point(|b| b.key < key);
            // Of those passed over, how much the last one measured has in common with this one.
            let mut same = 0;
            for (n, one) in self
                .by_bones
                .iter()
                .skip(from)
                .take_while(|b| b.key == key)
                .enumerate()
            {
                let Some(known) = self.known.get(one.word as usize) else {
                    continue;
                };
                let long = usize::from(known.long);
                same = if n == 0 {
                    0
                } else {
                    usize::from(one.same).min(same)
                };
                if !known.bare
                    && !word.bare
                    && long.abs_diff(sign.len()) * 3 > long.max(sign.len()) + 3
                {
                    continue;
                }
                // A few consonants without vowels are like any two short words written as one.
                if joined && known.bare && !word.bare && long < 5
                    || known.joined && word.bare && !known.bare && sign.len() < 5
                {
                    continue;
                }
                let how = match (word.han, known.han) {
                    // The same sound may be another character, or the same in its long form.
                    (Some(a), Some(b)) if a == b => 1.0,
                    (Some(_), Some(_)) if self.sound(known) == sign.as_slice() => 0.8,
                    (Some(_), Some(_)) => continue,
                    _ => {
                        let how = measure.alike(self.sound(known), known.bare, same);
                        same = LONGEST;
                        // X sounds like KSS and is not it.
                        let short = usize::from(known.letters).min(word.text.len()) < 4
                            && !known.bare
                            && !word.bare;
                        if how == 1.0 && usize::from(known.letters) != word.text.len() {
                            if short { 0.8 } else { 0.97 }
                        } else {
                            how
                        }
                    }
                };
                if how >= LEAST {
                    found.push(Like {
                        word: one.word,
                        how,
                    });
                }
            }
        }
        found.sort_unstable_by_key(|l| l.word);
        found.dedup_by_key(|l| l.word);
        found
    }

    fn sound(&self, known: &Known) -> &[u8] {
        let from = known.from as usize;
        self.sounds
            .get(from..from + usize::from(known.long).min(LONGEST))
            .unwrap_or_default()
    }
}
