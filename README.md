# screening

Is this customer, supplier, consignee or ship on a sanctions list? For programs written in Rust.

- **Reads the lists as they are published**: the United Nations, the European Union, the United Kingdom, Switzerland, Canada, and of the United States the Treasury and the Consolidated Screening List. You download the file, this reads it, whichever it is.
- **Finds names however they are written**: other order, other spelling, typing mistakes, left out middle names, and other scripts: Владимир, 弗, محمد, 박, Γιώργος, נתן against Latin letters and against each other.
- **Says why**: which name of which entry, how alike, the same or another day of birth, a country in common, the same passport or ship's number.
- **Tells what a new list changes**, so that customers are asked for again only when there is a reason.

It finds who **may** be meant. Whether it is them a person decides, and what follows from it the law says: this is no legal advice, and no list here replaces asking which ones you must go by.

Nothing here loads anything from the web, reads a clock or keeps anything between calls. There is no `unsafe` code. A list that is not whole is refused, since half a list would let people through without anybody knowing.

What it does **not** do: find companies that belong by half or more to somebody listed (the lists do not say who owns whom); lists of politicians or bad news; decide.

```toml
[dependencies]
jiff = "1" # dates come from it
screening = { git = "https://github.com/ZhijieGears/screening", tag = "v0.1.0" }
```

## Ask

```rust
use screening::{Birth, Entry, Fact, Index, Kind, List, Name, Party, Rules, Source};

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

// A decision "that is somebody else" holds as long as the entry is the same.
let decided = hits[0].entry.mark();
assert_eq!(index.find(&Source::Other("ours".into()), "17").map(Entry::mark), Some(decided));

// What a payment is for, a description of goods: names within a text.
let hits = index.check_text("Invoice 2231, spare parts for Dmitri Voronin, Hamburg", &Rules::default())?;
assert_eq!(hits.len(), 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

- **Give all you know.** A day of birth, a country, a number never hide a hit; they are told as `facts`, and hits come in the order of `rank()`: name, and what speaks for and against. A number that is the same (passport, IMO, tax, SWIFT, wallet …) is a hit even if the name is another one: ships are renamed all the time.
- **`least`** is yours to set. Lower finds more and asks people more often; see the numbers below. Below 70 most hits are others.
- **`weak`** names are those the list itself calls weak, mostly nicknames. The default asks for them, too.
- One word alone (`Ali`) is asked for like any name, and finds only those whose whole name is about that.
- `Err` with `bad_input` means that nothing was asked: no name with a letter in it, and no number. That is not "nobody found".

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
- `list.unknown` tells what stands in a file and was not understood. It is empty for all lists today but one entry of `UsTrade` that has no name; look at it when a list changes.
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

Make a new `Index`, ask for all customers, and look only at hits whose entry was added or changed. If thousands were removed at once, look at the file before you believe it.

## How good it is

Measured in December 2026 with the lists of that day. The same people, companies and ships stand on several of them; what links them is a reference of the United Nations, a passport or an IMO number. For each, one name from one list was asked for on another list, **by the name alone**. Of 100, so many were found:

| Asked for | Questions | `least` 90 | **80** | 70 | 60 |
|---|---|---|---|---|---|
| Person, main name | 7,184 | 97 | **98** | 99 | 99 |
| Person, name in another script | 3,078 | 91 | **96** | 97 | 99 |
| Organisation, main name | 1,758 | 95 | **97** | 99 | 99 |
| Organisation, name in another script | 387 | 90 | **91** | 92 | 95 |
| Ship, name | 1,824 | 73 | **74** | 75 | 76 |
| *Others told by mistake, for each question and list* | | *0.04* | ***0.13*** | *0.35* | *1.17* |

- Ships are renamed: give their IMO number.
- What is missed is mostly another name altogether, a name translated instead of transcribed (a Chinese company by its English name), and Chinese names read in Cantonese.
- Asked for were names that are on lists. How many false hits **ordinary customers** get has not been measured; try it with your own before you choose `least`.
- The files were read a second time by a program written apart, with another XML reader: names, days of birth, passports and IMO numbers were the same in the American, European, British and United Nations lists, and so was who is still on the Swiss one.

All seven publishers in one index, 204,000 names: 4 seconds to read and make it on a laptop, 190 MB. A question takes 1 to 2 ms, one in a hundred 8 ms; a text of 20 words 8 ms. The worst text of 10,000 letters took 2.6 seconds, the worst name 0.25 seconds.

## Limits

| What | At most | Else |
|---|---|---|
| A list | 600 MB, 1,000,000 entries | `too_large` |
| All lists in an index | 2,000,000 names | `too_large` |
| A question | 50 names, 100 numbers, 1,000 bytes each | `too_large` |
| A text | 10,000 letters: longer ones in parts | `too_large` |
| Words of a name | 32; what follows is not looked at | |

`Error::code()` is what programs go by: `unknown_format`, `damaged` (with the byte), `incomplete` (how many it says, how many there are), `too_large`, `bad_input`. They never change once published.

## Licence

Apache-2.0. The lists belong to their publishers, and none is in here.
