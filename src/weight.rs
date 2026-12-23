//! Words that say little: forms of companies, and what stands between names.

/// Small, in the order of the alphabet.
#[rustfmt::skip]
const FORMS: &[&str] = &[
    "a", "aat", "ab", "ad", "ag", "aio", "akcionarnoe", "akcionerno", "aktiengesellschaft", "aktsionernae",
    "aktsionerne", "aktsionernoe", "aktsionernoye", "anonim", "anonima", "anonyme", "ao", "aps", "as", "asa", "bhd",
    "bv", "bvba", "ca", "cia", "closed", "co", "comp", "compania", "company", "corp", "corporation", "cv", "da",
    "de", "del", "der", "dmcc", "doo", "ead", "ec", "ee", "ek", "eood", "est", "establishment", "et", "eurl", "ev",
    "firma", "fz", "fzc", "fzco", "fze", "fzllc", "gesellschaft", "gmbh", "haftung", "holding", "inc",
    "incorporated", "international", "jllc", "joint", "jsc", "kft", "kg", "kgaa", "kk", "kom",
    "kommanditgesellschaft", "kompaniya", "lda", "liability", "limitada", "limited", "limitirovannaya", "llc", "llp",
    "lp", "ltd", "ltda", "mbh", "mchj", "mit", "nepublichnoe", "nv", "obschestvo", "obsestvo", "obshchestva",
    "obshchestvo", "obshestvo", "of", "ogranichennoi", "ogranichennoj", "ogranichennoy", "ohg", "ohne", "ojsc",
    "ood", "ooo", "open", "org", "osoo", "otkrytoe", "otkrytoye", "otvetstvennostiu", "otvetstvennostu",
    "otvetstvennostyu", "oy", "oyj", "pao", "partnership", "pjs", "pjsc", "plc", "private", "pt", "pte", "pty",
    "public", "publichnoe", "publichnoye", "pvt", "qk", "qsc", "ra", "s", "sa", "saa", "sac", "sae", "sal", "saoc",
    "saog", "sapi", "sarl", "sas", "sasu", "sci", "scs", "sdn", "se", "sicav", "sirketi", "sl", "slu", "snc",
    "sociedad", "societe", "sooo", "spa", "spk", "spol", "spolka", "spzoo", "srl", "sro", "stock", "the", "tic",
    "ticaret", "too", "tovarishchestvo", "trust", "ug", "und", "unipessoal", "ve", "wll", "y", "zakrytoe",
    "zakrytoye", "zao", "zoo", "zrt",
];

pub(crate) fn is_form(word: &str) -> bool {
    FORMS.binary_search(&word).is_ok()
}

/// Titles, and what stands between the names of people: they come and go.
#[rustfmt::skip]
const BESIDE: &[&str] = &[
    "al", "alhaj", "alhaji", "ayatollah", "ayatullah", "ben", "bey", "bin", "bint", "bn", "bnt", "branch", "brigadier", "capt", "captain", "chief", "col", "colonel", "commander", "di", "dipl", "doctor", "dos", "dr", "du", "el", "emir", "eng", "engineer", "excellency", "filial", "filiale", "frau", "fraulein", "gen", "general", "gospoda", "gospodin", "gospozha", "hadj", "hadji", "haj", "haji", "hajj", "hajji", "herr", "hojjatoleslam", "ibn", "imam", "ing", "jr", "king", "la", "le", "lieutenant", "lt", "madame", "mag", "maj", "major", "maulana", "maulavi", "mawlawi", "minister", "mlle", "mme", "monsieur", "moulavi", "mr", "mrs", "ms", "mt", "mufti", "mulla", "mullah", "mv", "niederlassung", "ould", "president", "prince", "princess", "prof", "professor", "qari", "sayyid", "senor", "senora", "senorita", "sergeant", "seyyed", "sgt", "shaikh", "shaykh", "sheik", "sheikh", "sir", "sr", "sra", "ss", "st", "succursale", "sucursal", "tanker", "ul", "umm", "ustad", "van", "vessel", "von", "walad", "wld", "zweigniederlassung",
];

pub(crate) fn is_beside(word: &str) -> bool {
    BESIDE.binary_search(&word).is_ok()
}

/// A form of a company or something beside a name.
pub(crate) fn says_little(word: &str) -> bool {
    is_form(word) || is_beside(word)
}

/// The name of a country: behind the name of a company it says where that is. Not those that people are called.
pub(crate) fn is_place(word: &str) -> bool {
    word.len() >= 4
        && !matches!(word, "chad" | "georgia" | "israel" | "jordan")
        && crate::country::country(word).is_some_and(|c| c.len() == 2)
}
