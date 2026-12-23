//! Words that say little: forms of companies, and what stands between names.

/// Small, in the order of the alphabet.
#[rustfmt::skip]
const FORMS: &[&str] = &[
    "a", "aat", "ab", "ad", "ag", "aio", "akcionarnoe", "aktiengesellschaft", "anonim", "anonima", "anonyme", "ao",
    "aps", "as", "asa", "bhd", "bv", "bvba", "ca", "cia", "closed", "co", "comp", "compania", "company", "corp",
    "corporation", "cv", "da", "de", "del", "der", "dmcc", "doo", "ead", "ec", "ee", "ek", "eood", "est",
    "establishment", "et", "eurl", "ev", "fz", "fzc", "fzco", "fze", "fzllc", "gesellschaft", "gmbh", "haftung",
    "inc", "incorporated", "international", "jllc", "joint", "jsc", "kft", "kg", "kgaa", "kk", "kom",
    "kommanditgesellschaft", "lda", "liability", "limitada", "limited", "limitirovannaya", "llc", "llp", "lp", "ltd",
    "ltda", "mbh", "mchj", "mit", "nv", "obshchestvo", "of", "ohg", "ohne", "ojsc", "ood", "ooo", "open", "org",
    "osoo", "otvetstvennostyu", "oy", "oyj", "pao", "partnership", "pjs", "pjsc", "plc", "private", "pt", "pte",
    "pty", "public", "pvt", "qk", "qsc", "ra", "sa", "saa", "sac", "sae", "sal", "saoc", "saog", "sapi", "sarl",
    "sas", "sasu", "sci", "scs", "sdn", "se", "sicav", "sirketi", "sl", "slu", "snc", "sociedad", "societe", "sooo",
    "spa", "spk", "spol", "spolka", "spzoo", "srl", "sro", "stock", "the", "tic", "ticaret", "too", "trust", "ug",
    "und", "unipessoal", "ve", "wll", "y", "zao", "zoo", "zrt",
];

pub(crate) fn is_form(word: &str) -> bool {
    FORMS.binary_search(&word).is_ok()
}

/// Titles, and what stands between the names of people: they come and go.
#[rustfmt::skip]
const BESIDE: &[&str] = &[
    "al", "alhaj", "alhaji", "ayatollah", "ayatullah", "ben", "bey", "bin", "bint", "bn", "bnt", "brigadier", "capt",
    "captain", "chief", "col", "colonel", "commander", "di", "doctor", "dos", "dr", "du", "el", "eng", "engineer",
    "gen", "general", "hadj", "hadji", "haj", "haji", "hajj", "hajji", "hojjatoleslam", "ibn", "imam", "jr", "la",
    "le", "lieutenant", "lt", "madame", "maj", "major", "maulana", "maulavi", "mawlawi", "minister", "moulavi", "mr",
    "mrs", "ms", "mufti", "mulla", "mullah", "ould", "prof", "professor", "qari", "sayyid", "sergeant", "seyyed",
    "sgt", "shaikh", "shaykh", "sheik", "sheikh", "sir", "sr", "st", "ul", "umm", "ustad", "van", "von", "walad",
    "wld",
];

pub(crate) fn is_beside(word: &str) -> bool {
    BESIDE.binary_search(&word).is_ok()
}
