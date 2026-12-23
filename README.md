# screening

Is this customer, supplier, consignee or ship on a sanctions list? For programs written in Rust.

- **Reads the lists as they are published**: the United Nations, the European Union, the United Kingdom, Switzerland, Canada, and of the United States the Treasury and the Consolidated Screening List. You download the file, this reads it, whichever it is.
- **Finds names however they are written**: other order, other spelling, typing mistakes, left out middle names, and other scripts: Владимир, 弗, محمد, 박, Γιώργος, נתן against Latin letters and against each other.
- **Says why**: which name of which entry, how alike, the same or another day of birth, a country in common, the same passport or ship's number.
- **Tells what a new list changes**, so that customers are asked for again only when there is a reason.

It finds who **may** be meant. Whether it is them a person decides, and what follows from it the law says: this is no legal advice, and no list here replaces asking which ones you must go by.

Nothing here loads anything from the web, reads a clock or keeps anything between calls. There is no `unsafe` code. A file that breaks off is refused, since half a list would let people through without anybody knowing.

What it does **not** do: find companies that belong by half or more to somebody listed (the lists do not say who owns whom); lists of politicians or bad news; decide.

```toml
[dependencies]
jiff = "1" # dates come from it
screening = { git = "https://github.com/ZhijieGears/screening", tag = "v0.1.0" }
```

## Ask

```rust
use screening::{Birth, Entry, Fact, IdKind, Index, Kind, List, Name, Party, Rules, Source};

// In earnest: let list = List::read(&std::fs::read("sdn.xml")?)?; here one of our own.
let own = List {
    source: Source::Other("ours".into()),
    date: None,
    entries: vec![Entry {
        id: "17".into(),
        kind: Some(Kind::Person),
        names: vec![Name::new("Dmitri Aleksandrovich Voronin"), Name::new("Дмитрий Воронин")],
        births: vec![Birth::day("1971-04-02".parse()?)],
        countries: vec!["RU".into()],
        ..Entry::default()
    }],
    unknown: vec![],
};
let index = Index::new(vec![own])?; // all lists into one; share it between threads

let customer = Party {
    // Numbers, with what they are if you know: Some(IdKind::Imo), Some(IdKind::Tax), Some(IdKind::Bic) ...
    ids: vec![(Some(IdKind::Passport), "75 1234567".into()), (None, "7701234567".into())],
    names: vec!["VORONIN, Dimitry".into()],
    kind: Some(Kind::Person),
    birth: Some(Birth::day("1971-04-02".parse()?)),
    countries: vec!["Germany".into()],
    ..Party::default()
};
let hits = index.check(&customer, &Rules::default())?; // names at least 80 of 100 alike
assert_eq!(hits.len(), 1);
assert_eq!(hits[0].entry.id, "17");
assert!(hits[0].score >= 90);
assert_eq!(hits[0].facts, [Fact::SameBirth, Fact::OtherCountry]);
// The customer's first name is like the entry's second one, Дмитрий Воронин. None if only a number is the same.
assert_eq!(hits[0].name, Some((0, 1)));
assert_eq!(hits[0].id, None); // which of the entry's numbers is the same

// A decision "that is somebody else" holds as long as the entry is the same.
let decided = hits[0].entry.mark();
assert_eq!(index.find(&Source::Other("ours".into()), "17").map(Entry::mark), Some(decided));

// What a payment is for, a description of goods: names within a text.
let hits = index.check_text("Invoice 2231, spare parts for Dmitri Voronin, Hamburg", &Rules::default())?;
assert_eq!(hits.len(), 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

- **Give all you know.** A day of birth, a country, a number never hide a hit; they are told as `facts`, and hits come in the order of `rank()`: the score, and 200 for the same number, +20 for the same day of birth, +5 if it may be the same, −25 for another one (−5 within a year), ±5 for the country, −20 if one is a person and the other a company. If `kind` says that it is a person or a company, ships and aircraft are left out.
- **A number that is the same is a hit** even if the name is another one; `score` is then 0. Ships are renamed all the time: give `(Some(IdKind::Imo), "9999993".into())`. What a number is may be left open with `None`, except for the marks of aircraft. Passport, national, tax, company and other numbers are compared with each other, since the lists mix them.
- **`least`** is yours to set. Lower finds more and asks people more often; see the numbers below. Below 70 most hits are others.
- **`weak`** names are those the list itself calls weak, mostly nicknames. The default asks for them, too. **`most`** is 100: as many hits as that mean that there may be more.
- **First letters** count: `S. Lavrenko`, `Lavrenko S.V.` find Sergey Viktorovich, somewhat lower. Leave titles out if you can: the usual ones count for little, others as a word of the name.
- One word alone (`Ali`) finds only those whose whole name is about that. A family name alone may find nobody.
- **A branch or a country behind the name** of a company does no harm: `Voronin Bank AG, Hamburg Branch`, `Voronin Bank (Germany)`. Other words added do.
- **Countries** are understood by code (`DE`, `DEU`) or in English; what is not understood is no fact.
- **In a text** names must be nearly whole, and a single word exactly right and of five letters or more. IMO numbers, SWIFT codes, wallets, addresses for e-mail and numbers of eight signs and more are found there, too. A text without words finds nobody and is no error.
- **`mark()`** is made of kind, names, births, countries and numbers. A new remark, address or programme does not change it, but is a change in `changes_since` below. It stays the same in later versions of this crate.
- `Err` with `bad_input` means that nothing was asked: no name with a letter or digit in it, and no number. That is not "nobody found".

## Lists

| `Source` | File | From |
|---|---|---|
| `UsTreasury` | `sdn.xml`, `consolidated.xml`, or `sdn_advanced.xml`, `cons_advanced.xml` | sanctionslistservice.ofac.treas.gov |
| `UsTrade` | `consolidated.json`: a dozen lists of three ministries, the ones above too | data.trade.gov |
| `UnitedNations` | `consolidated.xml` | scsanctions.un.org |
| `EuropeanUnion` | `xmlFullSanctionsList_1_1` | webgate.ec.europa.eu/fsd |
| `UnitedKingdom` | `UK-Sanctions-List.xml` | sanctionslist.fcdo.gov.uk |
| `Switzerland` | the whole list as XML; those taken off it are left out | seco.admin.ch |
| `Canada` | `sema-lmes.xml` | international.gc.ca |

- Of the American Treasury take the **advanced** files: only they have names in their own scripts.
- **Look at `list.unknown` each time.** It tells what stands in a file and was not understood: a field that is called differently from now on, a new kind of thing. It is empty for all lists today but one entry of `UsTrade` that has no name. If it is not, people may be missing.
- Only the American `sdn.xml` says how many are on it, and only there is a gap in the middle noticed. Compare `list.entries.len()` with the time before.
- `list.date` is the day the publisher wrote into the file (`UsTrade` has none). Look at it: an old file is read as gladly as a new one.
- After a failed read go on with the list you had, and tell somebody.
- Your own list, or one not known here, is a `List` you fill yourself.

## A new list

```rust
# use screening::{Entry, List, Name, Source};
# let entry = |id: &str, name: &str| Entry { id: id.into(), names: vec![Name::new(name)], ..Entry::default() };
# let list = |entries| List { source: Source::UnitedNations, date: None, entries, unknown: vec![] };
# let old = list(vec![entry("1", "A One"), entry("2", "B Two"), entry("3", "C Three")]);
# let new = list(vec![entry("1", "A One"), entry("2", "B Twoo"), entry("4", "D Four")]);
let changes = new.changes_since(&old);
assert_eq!((changes.added, changes.changed, changes.removed), (vec!["4".into()], vec!["2".into()], vec!["3".into()]));
```

Make a new `Index`, ask for all customers, and look only at hits whose entry was added or changed. If thousands were removed at once, look at the file before you believe it. Stay with one kind of file for each publisher: from `sdn.xml` to `sdn_advanced.xml` everybody is changed.

## How good it is

Measured in December 2026 with the lists of that day. The same people, companies and ships stand on several of them; what links them is a reference of the United Nations, a passport or an IMO number. For each, one name from one list was asked for on another list, **by the name alone**. Of 100, so many were found:

| Asked for | Questions | `least` 90 | **80** | 70 | 60 |
|---|---|---|---|---|---|
| Person, main name | 7,184 | 97 | **98** | 99 | 99 |
| Person, name in another script | 3,078 | 94 | **97** | 98 | 99 |
| Organisation, main name | 1,758 | 95 | **97** | 99 | 99 |
| Organisation, name in another script | 387 | 90 | **91** | 92 | 95 |
| Ship, name | 1,824 | 73 | **74** | 75 | 76 |
| *Others told by mistake, for each question and list* | | *0.04* | ***0.13*** | *0.37* | *1.26* |

And of ordinary people, how many would somebody have to look at? 4,000 names put together from the commonest given and family names of ten peoples, asked for on all lists at once, without birth or country. Of 100 have a hit:

| | `least` 90 | 85 | **80** |
|---|---|---|---|
| All ten | 3 | 7 | **13** |
| Chinese of two syllables | 7 | 18 | **36** |
| Russian | 9 | 22 | **30** |
| Arabic | 10 | 15 | **21** |
| Spanish; Chinese of three syllables | 1 to 2 | 3 to 5 | **11** |
| American; Korean | 2 | 3 to 4 | **6 to 8** |
| German; French; Indian | 0 | 0 to 1 | **0 to 2** |

These are the worst names there are; most people have rarer ones. A day of birth tells most of them apart at a glance.

- With one letter wrong, left out, added or swapped at random, 92 of 100 persons were still found, 88 organisations, 62 ships. All words written as one are mostly not found.
- Ships are renamed: give their IMO number.
- What is missed is mostly another name altogether, a name translated instead of transcribed (a Chinese company by its English name), Chinese names read in Cantonese, and foreign names written in Chinese, Japanese or Korean (블라디미르 푸틴).
- Files were read a second time by a program written apart, with another XML reader, and compared: names of the American Treasury, the European Union, the United Kingdom and the United Nations; days of birth of the first two; passports and IMO numbers of the American and the British list; who is still on the Swiss one. All were the same but for six American entries, whose travel documents this crate calls passports. `UsTrade` and `Canada` were not compared.

All seven publishers in one index, 204,000 names: 4 to 5 seconds to read and make it on a laptop, 190 MB. A question takes 1 to 2 ms, one in a hundred 5 to 7 ms; a text of 20 words 6 to 8 ms; 4,000 names in 8 threads 1 to 2 seconds. The slowest text we could think of, 10,000 letters of common names in disorder, took 2 seconds, 10,000 Chinese characters of names in disorder 7 seconds; the slowest name 0.15 seconds. If strangers write the texts, ask for fewer letters at a time.

## Limits

| What | At most | Else |
|---|---|---|
| A list | 600 MB, 1,000,000 entries | `too_large` |
| All lists in an index | 2,000,000 names | `too_large` |
| A question | 50 names, 100 numbers, 1,000 bytes each | `too_large` |
| `least`; `most` | 1 to 100; 1 or more | `bad_input` |
| Your own list | no `id` twice | `bad_input` |
| A text | 10,000 letters: longer ones in parts | `too_large` |
| Words of a name | 32; what follows is not looked at | |

`Error::code()` is what programs go by: `unknown_format`, `damaged` (with the byte), `incomplete` (how many it says, how many there are), `too_large`, `bad_input`. They never change once published.

## Licence

Apache-2.0. The lists belong to their publishers, and none is in here.
