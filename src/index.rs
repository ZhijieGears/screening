use std::rc::Rc;

use crate::entry::{Entry, Kind, List, Source};
use crate::error::Error;
use crate::number;
use crate::question::{Fact, Hit, Party, Rules};
use crate::sound::{initial, sound};
use crate::text::{MAX_WORDS, Word, all_words, whole, words};
use crate::weight::{is_form, is_place};
use crate::words::{FastMap, FastSet, Like, Words, fixed};

/// Lists put in order for questions. It is only read: one for all threads, and a new one when a list has changed.
#[derive(Debug)]
pub struct Index {
    lists: Vec<List>,
    /// Of which list and where in it, one for each entry of all.
    entries: Vec<(u32, u32)>,
    names: Vec<Named>,
    spans: Vec<Span>,
    words: Words,
    /// Where the places of a word begin in `places`.
    begins: Vec<u32>,
    /// In which name, and which of its spans.
    places: Vec<u32>,
    numbers: FastMap<String, Vec<(u32, u32)>>,
}

/// A name on a list.
#[derive(Debug)]
struct Named {
    entry: u32,
    which: u32,
    /// Its spans begin here.
    from: u32,
    spans: u16,
    words: u8,
    /// One of its words is a letter alone, which may stand for any word.
    initials: bool,
    /// What all its words count for together.
    weight: f32,
}

/// A word of a name, or some that follow each other written as one.
#[derive(Clone, Copy, Debug)]
struct Span {
    word: u32,
    /// A bit for each word it covers.
    covers: u32,
}

/// Words that follow each other may as well be written as one: Abu Bakr, Shen Zhen.
fn joined(words: &[Word]) -> Vec<(Word, u32)> {
    let mut found: Vec<(Word, u32)> = words
        .iter()
        .take(MAX_WORDS)
        .enumerate()
        .map(|(i, w)| (w.clone(), 1 << i))
        .collect();
    for long in 2..=3 {
        for (i, some) in words.windows(long).enumerate() {
            let article = |w: &Word| {
                matches!(
                    w.text.as_str(),
                    "al" | "el" | "ul" | "ur" | "ad" | "ar" | "as" | "at" | "az" | "an"
                )
            };
            // I. B. M. is IBM.
            let letters = some
                .iter()
                .all(|w| w.text.len() == 1 && w.han.is_none() && w.text != "s");
            let odd = !letters
                && some.iter().any(|w| {
                    !article(w) && (is_form(&w.text) || w.text.len() == 1 && w.han.is_none())
                        || w.text.bytes().any(|b| b.is_ascii_digit())
                });
            // Three only around an article: Abd al Rahman. Four Chinese characters are no one word.
            if odd
                || long == 3 && !letters && !some.get(1).is_some_and(article)
                || some.iter().all(|w| w.han.is_some()) && long == 3
            {
                continue;
            }
            let text: String = some.iter().map(|w| w.text.as_str()).collect();
            if text.len() <= 24 {
                found.push((
                    Word {
                        text,
                        bare: some.iter().all(|w| w.bare),
                        han: None,
                    },
                    ((1 << long) - 1) << i,
                ));
            }
        }
    }
    found
}

/// What the words of a question count for, and what they may be on the lists.
struct Asked {
    spans: Vec<Asking>,
    /// What each word counts for.
    weights: Vec<f32>,
    /// How many letters each has; 0 for those that say little.
    letters: Vec<usize>,
    /// How much of that is held against a name that does not have it.
    missed: Vec<f32>,
    /// The first sign of the sound of each, and whether it is a letter alone.
    firsts: Vec<Option<(u8, bool)>>,
    /// How much it speaks against a name that a word asked for is not in it.
    there: f32,
}

struct Asking {
    covers: u32,
    weight: f32,
    like: Rc<[Like]>,
}

/// What is kept from one name of a question to the next.
#[derive(Default)]
struct Seen {
    like: FastMap<Word, Rc<[Like]>>,
    /// For each name what the words found in it count for: in the question, and on the list.
    sums: Vec<(f32, f32)>,
    /// Which of these are not nothing.
    touched: Vec<u32>,
}

/// Of each entry the best score, which name it is from, and which number is the same.
type Found = FastMap<u32, (f32, Option<(u32, u32)>, Option<u32>)>;

/// How much counts against a name that words of it were not asked for, or were asked for and are not in it.
const NOT_ASKED: f32 = 0.35;
const NOT_THERE: f32 = 0.7;
const UNLIKE: f32 = 2.0;
/// How much of a word is not known if only its first letter is there.
const INITIAL: f32 = 0.35;
/// How much it counts that the name of a country is missing.
const PLACE: f32 = 0.2;
/// Words that must have been found together to say something: one rare word, or two common ones.
const ENOUGH: f32 = 0.8;

impl Index {
    /// Puts lists in order. Together they may have 2 million names. A list of your own must not have an id twice.
    pub fn new(lists: Vec<List>) -> Result<Self, Error> {
        let mut index = Self {
            lists,
            entries: Vec::new(),
            names: Vec::new(),
            spans: Vec::new(),
            words: Words::default(),
            begins: Vec::new(),
            places: Vec::new(),
            numbers: FastMap::default(),
        };
        for (l, list) in index.lists.iter().enumerate() {
            let mut ids: FastSet<&str> = FastSet::default();
            for (e, entry) in list.entries.iter().enumerate() {
                if !ids.insert(&entry.id) {
                    return Err(Error::BadInput("id"));
                }
                let at = index.entries.len() as u32;
                index.entries.push((l as u32, e as u32));
                for (n, name) in entry.names.iter().enumerate() {
                    if index.names.len() == 2_000_000 {
                        return Err(Error::TooLarge("names"));
                    }
                    let words = words(&name.text);
                    let from = index.spans.len() as u32;
                    for (word, covers) in joined(&words) {
                        let word = index.words.add(
                            word,
                            covers.count_ones() != 2,
                            covers.count_ones() > 1,
                        );
                        if covers.count_ones() == 1 {
                            index.words.count(word);
                        }
                        index.spans.push(Span { word, covers });
                    }
                    let spans = (index.spans.len() as u32 - from) as u16;
                    index.names.push(Named {
                        entry: at,
                        which: n as u32,
                        from,
                        spans,
                        words: words.len() as u8,
                        initials: words.iter().any(|w| w.text.len() == 1 && w.han.is_none()),
                        weight: 0.0,
                    });
                }
                for (n, id) in entry.ids.iter().enumerate() {
                    for key in number::keys(id.kind, &id.value) {
                        index.numbers.entry(key).or_default().push((at, n as u32));
                    }
                }
            }
        }
        index.words.sort();
        // The places of each word, one after the other.
        let mut begins = vec![0u32; index.words.len() + 1];
        for span in &index.spans {
            if let Some(n) = begins.get_mut(span.word as usize + 1) {
                *n += 1;
            }
        }
        let mut sum = 0;
        for n in &mut begins {
            sum += *n;
            *n = sum;
        }
        let mut next = begins.clone();
        index.places = vec![0; index.spans.len()];
        for (at, name) in index.names.iter().enumerate() {
            for span in index
                .spans
                .iter()
                .skip(name.from as usize)
                .take(usize::from(name.spans))
            {
                if let Some(slot) = next.get_mut(span.word as usize) {
                    if let Some(place) = index.places.get_mut(*slot as usize) {
                        *place = at as u32;
                    }
                    *slot += 1;
                }
            }
        }
        index.begins = begins;
        let weights: Vec<f32> = index
            .names
            .iter()
            .map(|n| {
                index
                    .spans
                    .iter()
                    .skip(n.from as usize)
                    .take(usize::from(n.words))
                    .map(|s| index.counts(s.word))
                    .sum()
            })
            .collect();
        index
            .names
            .iter_mut()
            .zip(weights)
            .for_each(|(name, weight)| name.weight = weight);
        Ok(index)
    }

    /// The lists in it, in the order given.
    pub fn lists(&self) -> &[List] {
        &self.lists
    }

    /// Who on the lists this may be, the likeliest first.
    pub fn check(&self, party: &Party, rules: &Rules) -> Result<Vec<Hit<'_>>, Error> {
        rules.check()?;
        party.check()?;
        let mut found = Found::default();
        let mut seen = Seen::default();
        let names = party.names.iter().enumerate();
        for (n, name) in names.flat_map(|(n, name)| {
            [Some(name.as_str()), whole(name)]
                .into_iter()
                .flatten()
                .map(move |name| (n, name))
        }) {
            self.keep(
                &self.asked(&words(name), NOT_THERE, &mut seen),
                rules,
                n as u32,
                &mut found,
                &mut seen,
            );
        }
        for (kind, value) in &party.ids {
            for key in number::asked(*kind, value) {
                for &(entry, which) in self.numbers.get(&key).into_iter().flatten() {
                    let there = self
                        .entry(entry)
                        .and_then(|(_, e)| e.ids.get(which as usize));
                    // A number is the same only if it is of the same sort, as far as both are said.
                    if there.is_some_and(|id| number::same(*kind, id.kind)) {
                        found.entry(entry).or_insert((0.0, None, None)).2 = Some(which);
                    }
                }
            }
        }
        Ok(self.hits(found, party, rules))
    }

    /// Who on the lists is named within a text: what a payment is for, a description of goods, a letter. Words around
    /// the name do not count against it, so ask for whole names with [`Index::check`]. At most 10,000 letters.
    pub fn check_text(&self, text: &str, rules: &Rules) -> Result<Vec<Hit<'_>>, Error> {
        rules.check()?;
        if text.len() > 40_000 || text.chars().count() > 10_000 {
            return Err(Error::TooLarge("text"));
        }
        let mut found = Found::default();
        let mut seen = Seen::default();
        for key in number::in_text(text) {
            for &(entry, which) in self.numbers.get(&key).into_iter().flatten() {
                let kind = self
                    .entry(entry)
                    .and_then(|(_, e)| e.ids.get(which as usize))
                    .map(|id| id.kind);
                if kind.is_some_and(|k| number::tells(&key, k)) {
                    found.entry(entry).or_insert((0.0, None, None)).2 = Some(which);
                }
            }
        }
        let words = all_words(text);
        let mut done: FastSet<&[Word]> = FastSet::default();
        // Pieces that overlap by half: a name of up to eight words is whole in one of them.
        for from in (0..words.len()).step_by(MAX_WORDS / 4) {
            let piece = words
                .get(from..(from + MAX_WORDS / 2).min(words.len()))
                .unwrap_or_default();
            if done.insert(piece) {
                self.keep(
                    &self.asked(piece, 0.0, &mut seen),
                    rules,
                    0,
                    &mut found,
                    &mut seen,
                );
            }
            if from + MAX_WORDS / 2 >= words.len() {
                break;
            }
        }
        Ok(self.hits(found, &Party::default(), rules))
    }

    /// Keeps the best name of each entry.
    fn keep(&self, asked: &Asked, rules: &Rules, nth: u32, found: &mut Found, seen: &mut Seen) {
        for (score, at) in self.named(asked, rules, seen) {
            let Some(named) = self.names.get(at as usize) else {
                continue;
            };
            let best = found.entry(named.entry).or_insert((0.0, None, None));
            if score > best.0 {
                best.0 = score;
                best.1 = Some((nth, named.which));
            }
        }
    }

    fn hits(&self, found: Found, party: &Party, rules: &Rules) -> Vec<Hit<'_>> {
        let mut hits: Vec<Hit<'_>> = Vec::with_capacity(found.len());
        for (at, (score, name, id)) in found {
            let Some((list, entry)) = self.entry(at) else {
                continue;
            };
            let facts = facts(party, entry);
            if id.is_none()
                && facts.contains(&Fact::OtherKind)
                && matches!(entry.kind, Some(Kind::Ship | Kind::Aircraft))
            {
                continue;
            }
            hits.push(Hit {
                source: &list.source,
                entry,
                name,
                id,
                score: (score * 100.0).round() as u8,
                facts,
            });
        }
        hits.sort_by(|a, b| {
            b.rank()
                .cmp(&a.rank())
                .then_with(|| a.entry.id.cmp(&b.entry.id))
        });
        hits.truncate(rules.most);
        hits
    }

    fn entry(&self, at: u32) -> Option<(&List, &Entry)> {
        let &(l, e) = self.entries.get(at as usize)?;
        let list = self.lists.get(l as usize)?;
        Some((list, list.entries.get(e as usize)?))
    }

    /// The entry of a list by what it calls it.
    pub fn find(&self, source: &Source, id: &str) -> Option<&Entry> {
        self.lists
            .iter()
            .filter(|l| l.source == *source)
            .flat_map(|l| &l.entries)
            .find(|e| e.id == id)
    }

    /// What a word counts for that is in so many names: one that everybody has says little.
    fn weight(&self, names: u32) -> f32 {
        let all = (self.names.len().max(20_000)) as f32;
        ((all / names.max(1) as f32).ln() / (all / 3.0).ln()).clamp(0.12, 1.0)
    }

    /// What a word on the lists counts for.
    fn counts(&self, word: u32) -> f32 {
        self.words
            .weight(word)
            .unwrap_or_else(|| self.weight(self.words.names(word)))
    }

    fn asked(&self, words: &[Word], there: f32, seen: &mut Seen) -> Asked {
        let mut weights = vec![1.0f32; words.len()];
        let letters = words
            .iter()
            // Two Chinese characters are in any text, three as in a name are not.
            .map(|w| match (fixed(w), w.han) {
                (Some(_), _) => 0,
                (_, Some(_)) => 3,
                _ => w.text.len(),
            })
            .collect();
        let missed = words
            .iter()
            .map(|w| {
                if w.han.is_none() && is_place(&w.text) {
                    PLACE
                } else {
                    1.0
                }
            })
            .collect();
        let firsts = words
            .iter()
            .map(|w| {
                Some((
                    *sound(&w.text, w.bare).first()?,
                    w.text.len() == 1 && w.han.is_none(),
                ))
            })
            .collect();
        let mut spans: Vec<Asking> = Vec::new();
        for (word, covers) in joined(words) {
            let single = covers.count_ones() == 1;
            // In a text nobody is called "of", and words come again.
            let like = match seen.like.get(&word) {
                Some(like) => Rc::clone(like),
                None if there == 0.0 && fixed(&word).is_some() => Rc::default(),
                None => {
                    let like: Rc<[Like]> = self.words.like(&word, !single).into();
                    seen.like.insert(word.clone(), Rc::clone(&like));
                    like
                }
            };
            let weight = if single {
                // Muhammad, Mohamed and Mohammad are one word, and a common one.
                let names: u32 = like
                    .iter()
                    .filter(|l| l.how > 0.87)
                    .map(|l| self.words.names(l.word))
                    .sum();
                let weight = fixed(&word).unwrap_or_else(|| self.weight(names));
                if let Some(slot) = weights.get_mut(covers.trailing_zeros() as usize) {
                    *slot = weight;
                }
                weight
            } else {
                weights
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| covers >> i & 1 == 1)
                    .map(|(_, w)| w)
                    .sum()
            };
            spans.push(Asking {
                covers,
                weight,
                like,
            });
        }
        // The rarest first.
        spans.sort_by(|a, b| b.weight.total_cmp(&a.weight));
        Asked {
            spans,
            weights,
            letters,
            missed,
            firsts,
            there,
        }
    }

    /// Names like this one: how much, and which.
    fn named(&self, asked: &Asked, rules: &Rules, seen: &mut Seen) -> Vec<(f32, u32)> {
        let least = f32::from(rules.least) / 100.0 - 0.005;
        let within = asked.there == 0.0;
        let all: f32 = asked.weights.iter().sum();
        let mut passed = 0.0f32;
        let mut against = 0.0f32;
        // So much of what is missing does not count.
        let free: f32 = asked
            .weights
            .iter()
            .zip(&asked.missed)
            .map(|(w, m)| w * (1.0 - m))
            .sum();
        let Seen { sums, touched, .. } = seen;
        sums.resize(self.names.len(), (0.0, 0.0));
        for asking in &asked.spans {
            // A name that has none of the rarer words cannot be like enough any more.
            let rest = (all - passed).max(0.0);
            let open =
                rest / (rest + asked.there * against) >= least && (!within || rest >= ENOUGH / 2.0);
            if asking.covers.count_ones() == 1 {
                passed += asking.weight;
                against += asking.weight
                    * asked
                        .missed
                        .get(asking.covers.trailing_zeros() as usize)
                        .copied()
                        .unwrap_or(1.0);
            }
            let mut last = u32::MAX;
            for like in asking.like.iter() {
                let (from, to) = (
                    self.begins.get(like.word as usize),
                    self.begins.get(like.word as usize + 1),
                );
                let (Some(&from), Some(&to)) = (from, to) else {
                    continue;
                };
                let (add, counts) = (asking.weight * like.how, self.counts(like.word));
                for &at in self
                    .places
                    .get(from as usize..to as usize)
                    .unwrap_or_default()
                {
                    if at == last {
                        continue;
                    }
                    last = at;
                    let Some(sum) = sums.get_mut(at as usize) else {
                        continue;
                    };
                    if sum.0 == 0.0 {
                        if !open {
                            continue;
                        }
                        touched.push(at);
                    }
                    sum.0 += add;
                    sum.1 += counts;
                }
            }
        }
        let initials = asked.firsts.iter().flatten().any(|(_, short)| *short);
        let mut found = Vec::new();
        for at in touched.drain(..) {
            let Some(sum) = sums.get_mut(at as usize) else {
                continue;
            };
            let (sum, theirs) = std::mem::take(sum);
            let sum = sum.min(all);
            if within && sum < ENOUGH / 2.0 {
                continue;
            }
            let Some(named) = self.names.get(at as usize) else {
                continue;
            };
            // At least this much of the name was not asked for, or was and is not there.
            let more = (named.weight - theirs).max(0.0)
                * unasked(asked)
                * if initials { INITIAL } else { 1.0 };
            let missing = (all - sum - free).max(0.0)
                * asked.there
                * if named.initials {
                    NOT_ASKED * INITIAL
                } else {
                    1.0
                };
            if sum / (sum + more.max(missing) * (ENOUGH / sum).max(1.0)) < least {
                continue;
            }
            if !rules.weak
                && self
                    .entry(named.entry)
                    .and_then(|(_, e)| e.names.get(named.which as usize))
                    .is_some_and(|n| n.weak)
            {
                continue;
            }
            let score = self.score(asked, named);
            if score >= least {
                found.push((score, at));
            }
        }
        found
    }

    /// Lays the words of a name on those of the question, the best pairs first.
    fn score(&self, asked: &Asked, named: &Named) -> f32 {
        let spans = self
            .spans
            .iter()
            .skip(named.from as usize)
            .take(usize::from(named.spans));
        let mut pairs: Vec<(f32, f32, u32, u32)> = Vec::new();
        for span in spans {
            for asking in &asked.spans {
                // As many joined on both sides are the same words one by one.
                if span.covers.count_ones() > 1
                    && asking.covers.count_ones() == span.covers.count_ones()
                {
                    continue;
                }
                if let Ok(i) = asking.like.binary_search_by_key(&span.word, |l| l.word) {
                    let how = asking.like.get(i).map_or(0.0, |l| l.how);
                    pairs.push((asking.weight, how, asking.covers, span.covers));
                }
            }
        }
        // By what a pair wins less what it costs: two words that are the same go before one that is only alike.
        let wins = |weight: f32, how: f32| weight * (how - (1.0 - how) * UNLIKE);
        pairs.sort_by(|a, b| wins(b.0, b.1).total_cmp(&wins(a.0, a.1)));
        // Words written as one may take a word from its true partner: once without them, once with them.
        let single = |p: &&(f32, f32, u32, u32)| p.2.count_ones() == 1 && p.3.count_ones() == 1;
        let plain = self.laid(asked, named, pairs.iter().filter(single));
        if pairs.iter().all(|p| single(&p)) {
            plain
        } else {
            plain.max(self.laid(asked, named, pairs.iter()))
        }
    }

    /// The words of a name, each by itself.
    fn spans_of(&self, named: &Named) -> impl Iterator<Item = &Span> {
        self.spans
            .iter()
            .skip(named.from as usize)
            .take(usize::from(named.words))
    }

    /// The score of these pairs, taken in this order.
    fn laid<'p>(
        &self,
        asked: &Asked,
        named: &Named,
        pairs: impl Iterator<Item = &'p (f32, f32, u32, u32)>,
    ) -> f32 {
        let (mut found, mut unlike, mut asked_for, mut there) = (0.0f32, 0.0f32, 0u32, 0u32);
        for &(weight, how, a, b) in pairs {
            if asked_for & a == 0 && there & b == 0 {
                asked_for |= a;
                there |= b;
                found += weight * how;
                unlike += weight * (1.0 - how) * UNLIKE;
            }
        }
        if found <= 0.0 {
            return 0.0;
        }
        // Within a text only the words between those of the name count.
        let among = if asked.there == 0.0 {
            u32::MAX
                .checked_shl(asked_for.trailing_zeros())
                .unwrap_or(0)
                & u32::MAX.checked_shr(asked_for.leading_zeros()).unwrap_or(0)
        } else {
            u32::MAX
        };
        let mut missing = 0.0f32;
        let mut more = 0.0f32;
        for i in (0..asked.weights.len()).filter(|i| (among & !asked_for) >> i & 1 == 1) {
            let weight = asked.weights.get(i).copied().unwrap_or(0.0);
            // S. Lavrov: the first letter stands for the word. It says a little for him, and little is missing.
            let first = asked.firsts.get(i).copied().flatten();
            let theirs = self
                .spans_of(named)
                .filter(|s| there & s.covers == 0)
                .find(|s| {
                    let (Some((a, short)), Some((b, other))) = (first, self.words.first(s.word))
                    else {
                        return false;
                    };
                    short != other && initial(a, b)
                });
            match theirs {
                Some(span) => {
                    there |= span.covers;
                    more += self.counts(span.word).max(weight) * INITIAL;
                }
                None => missing += weight * asked.missed.get(i).copied().unwrap_or(1.0),
            }
        }
        more += self
            .spans_of(named)
            .filter(|s| there & s.covers == 0)
            .map(|s| self.counts(s.word))
            .sum::<f32>();
        // Where only common words are the same, what differs weighs the more. The same name is the same name.
        let more = more * unasked(asked);
        let against = unlike + NOT_THERE * missing + more;
        let score = found / (found + against * (ENOUGH / found).max(1.0));
        if asked.there == 0.0 {
            // Any text has some short word that is a name somewhere. One word alone has to be just that word.
            let said = asked
                .letters
                .iter()
                .enumerate()
                .filter(|(i, n)| asked_for >> i & 1 == 1 && **n > 0);
            let (words, letters) = said.fold((0, 0), |(w, l), (_, n)| (w + 1, l + n));
            if !(words >= 2 && letters >= 7 || letters >= 5 && score > 0.97) {
                return 0.0;
            }
        }
        score
    }
}

/// How much it speaks against a name that a word of it was not asked for: more within a text, where any word may be.
fn unasked(asked: &Asked) -> f32 {
    if asked.there == 0.0 {
        NOT_THERE
    } else {
        NOT_ASKED
    }
}

/// What besides the name speaks for and against it.
fn facts(party: &Party, entry: &Entry) -> Vec<Fact> {
    let mut facts = Vec::new();
    if let Some(birth) = party.birth
        && !entry.births.is_empty()
    {
        let apart = entry
            .births
            .iter()
            .map(|b| (b.apart(&birth) - if b.about || birth.about { 730 } else { 0 }).max(0))
            .min()
            .unwrap_or(0);
        let exact = entry.births.iter().any(|b| b.from == b.to && *b == birth);
        facts.push(match apart {
            0 if exact => Fact::SameBirth,
            0 => Fact::PossibleBirth,
            days => Fact::OtherBirth(days),
        });
    }
    // What is not understood is no other country.
    let known = |c: &String| c.len() == 2;
    let ours: Vec<String> = party
        .countries
        .iter()
        .filter_map(|c| crate::country::country(c))
        .filter(known)
        .collect();
    if !ours.is_empty() && entry.countries.iter().any(known) {
        facts.push(if ours.iter().any(|c| entry.countries.contains(c)) {
            Fact::SameCountry
        } else {
            Fact::OtherCountry
        });
    }
    if let (Some(a), Some(b)) = (party.kind, entry.kind)
        && a != b
    {
        facts.push(Fact::OtherKind);
    }
    facts
}
