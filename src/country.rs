//! Which country a name of a country means.

/// Two letters by ISO 3166 for a country as lists write it, by a code of two or three letters or in English; what is not known stays as it is.
/// `None` if there is nothing, or it says that it does not know.
pub(crate) fn country(written: &str) -> Option<String> {
    let trimmed = written.trim();
    if trimmed.len() == 2
        && trimmed.bytes().all(|b| b.is_ascii_alphabetic())
        && !trimmed.eq_ignore_ascii_case("na")
    {
        return Some(trimmed.to_ascii_uppercase());
    }
    let plain: String = trimmed
        .chars()
        .flat_map(|c| {
            if c.is_ascii() {
                c.to_ascii_lowercase().to_string()
            } else {
                any_ascii::any_ascii_char(c).to_ascii_lowercase()
            }
            .chars()
            .collect::<Vec<_>>()
        })
        .map(|c| {
            if c.is_ascii_lowercase() || c == '&' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let plain = plain.replace('&', " and ");
    let mut key = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    // "Ukrainian SSR (now Ukraine)" is what it is now.
    for word in [" now ", " currently "] {
        if let Some((_, now)) = key.rsplit_once(word) {
            key = now.to_owned();
        }
    }
    if matches!(
        key.as_str(),
        "" | "unknown" | "undetermined" | "na" | "none identified" | "not available"
    ) {
        return None;
    }
    match NAMES.binary_search_by(|(name, _)| (*name).cmp(key.as_str())) {
        Ok(at) => NAMES.get(at).map(|(_, code)| (*code).to_owned()),
        Err(_) => Some(trimmed.to_owned()),
    }
}

/// In the order of the alphabet.
#[rustfmt::skip]
const NAMES: &[(&str, &str)] = &[
    ("abw", "AW"), ("afg", "AF"), ("afghanistan", "AF"), ("ago", "AO"), ("aia", "AI"), ("ala", "AX"),
    ("aland islands", "AX"), ("alb", "AL"), ("albania", "AL"), ("algeria", "DZ"), ("american samoa", "AS"),
    ("and", "AD"), ("andorra", "AD"), ("angola", "AO"), ("anguilla", "AI"), ("antarctica", "AQ"),
    ("antigua amp barbuda", "AG"), ("antigua and barbuda", "AG"), ("are", "AE"), ("arg", "AR"), ("argentina", "AR"),
    ("arm", "AM"), ("armenia", "AM"), ("aruba", "AW"), ("asm", "AS"), ("ata", "AQ"), ("atf", "TF"), ("atg", "AG"),
    ("aus", "AU"), ("australia", "AU"), ("austria", "AT"), ("aut", "AT"), ("aze", "AZ"), ("azerbaijan", "AZ"),
    ("bahamas", "BS"), ("bahamas the", "BS"), ("bahrain", "BH"), ("bangladesh", "BD"), ("barbados", "BB"),
    ("bdi", "BI"), ("bel", "BE"), ("belarus", "BY"), ("belarusian ssr", "BY"), ("belgium", "BE"), ("belize", "BZ"),
    ("ben", "BJ"), ("benin", "BJ"), ("bermuda", "BM"), ("bes", "BQ"), ("bfa", "BF"), ("bgd", "BD"), ("bgr", "BG"),
    ("bhr", "BH"), ("bhs", "BS"), ("bhutan", "BT"), ("bih", "BA"), ("blm", "BL"), ("blr", "BY"), ("blz", "BZ"),
    ("bmu", "BM"), ("bol", "BO"), ("bolivarian republic of venezuela", "VE"), ("bolivia", "BO"),
    ("bolivia plurinational state of", "BO"), ("bonaire sint eustatius and saba", "BQ"), ("bosnia", "BA"),
    ("bosnia and herzegovina", "BA"), ("bosnia and herzegowina", "BA"), ("botswana", "BW"), ("botswana false", "BW"),
    ("bouvet island", "BV"), ("bra", "BR"), ("brazil", "BR"), ("brb", "BB"), ("britain", "GB"),
    ("british indian ocean territory", "IO"), ("british virgin islands", "VG"), ("brn", "BN"), ("brunei", "BN"),
    ("brunei darussalam", "BN"), ("btn", "BT"), ("bulgaria", "BG"), ("burkina faso", "BF"), ("burma", "MM"),
    ("burma myanmar", "MM"), ("burundi", "BI"), ("bvt", "BV"), ("bwa", "BW"), ("cabo verde", "CV"), ("caf", "CF"),
    ("cambodia", "KH"), ("cameroon", "CM"), ("can", "CA"), ("canada", "CA"), ("cape verde", "CV"),
    ("cayman islands", "KY"), ("cck", "CC"), ("central african republic", "CF"), ("chad", "TD"), ("che", "CH"),
    ("chile", "CL"), ("china", "CN"), ("china hong kong special administrative region", "HK"),
    ("china macao special administrative region", "MO"), ("china prc", "CN"), ("chinese taipei", "TW"), ("chl", "CL"),
    ("chn", "CN"), ("christmas island", "CX"), ("civ", "CI"), ("cmr", "CM"), ("cocos islands", "CC"),
    ("cocos keeling islands", "CC"), ("cod", "CD"), ("cog", "CG"), ("cok", "CK"), ("col", "CO"), ("colombia", "CO"),
    ("com", "KM"), ("comoros", "KM"), ("congo", "CG"), ("congo brazzaville", "CG"), ("congo democratic republic", "CD"),
    ("congo democratic republic of the", "CD"), ("congo democratic republic of was zaire", "CD"), ("congo dr", "CD"),
    ("congo kinshasa", "CD"), ("congo people s republic of", "CG"), ("congo republic of the", "CG"),
    ("cook islands", "CK"), ("costa rica", "CR"), ("cote d ivoire", "CI"), ("cpv", "CV"), ("cri", "CR"),
    ("croatia", "HR"), ("cub", "CU"), ("cuba", "CU"), ("curacao", "CW"), ("cuw", "CW"), ("cxr", "CX"), ("cym", "KY"),
    ("cyp", "CY"), ("cyprus", "CY"), ("cze", "CZ"), ("czech republic", "CZ"), ("czechia", "CZ"),
    ("democratic people s republic of korea", "KP"), ("democratic republic of the congo", "CD"), ("denmark", "DK"),
    ("deu", "DE"), ("dji", "DJ"), ("djibouti", "DJ"), ("dma", "DM"), ("dnk", "DK"), ("dom", "DO"), ("dominica", "DM"),
    ("dominican republic", "DO"), ("dpr korea", "KP"), ("dprk", "KP"), ("dr congo", "CD"), ("drc", "CD"), ("dza", "DZ"),
    ("east timor", "TL"), ("ecu", "EC"), ("ecuador", "EC"), ("egy", "EG"), ("egypt", "EG"), ("el salvador", "SV"),
    ("england", "GB"), ("equatorial guinea", "GQ"), ("eri", "ER"), ("eritrea", "ER"), ("esh", "EH"), ("esp", "ES"),
    ("est", "EE"), ("estonia", "EE"), ("eswatini", "SZ"), ("eth", "ET"), ("ethiopia", "ET"), ("falkland islands", "FK"),
    ("faroe islands", "FO"), ("federal republic of germany", "DE"), ("federated states of micronesia", "FM"),
    ("fiji", "FJ"), ("fin", "FI"), ("finland", "FI"), ("fji", "FJ"), ("flk", "FK"),
    ("former german democratic republic", "DE"), ("fra", "FR"), ("france", "FR"), ("french guiana", "GF"),
    ("french polynesia", "PF"), ("french southern territories", "TF"), ("fro", "FO"), ("fsm", "FM"), ("gab", "GA"),
    ("gabon", "GA"), ("gambia", "GM"), ("gambia the", "GM"), ("gaza", "PS"), ("gbr", "GB"), ("geo", "GE"),
    ("georgia", "GE"), ("germany", "DE"), ("ggy", "GG"), ("gha", "GH"), ("ghana", "GH"), ("gib", "GI"),
    ("gibraltar", "GI"), ("gin", "GN"), ("glp", "GP"), ("gmb", "GM"), ("gnb", "GW"), ("gnq", "GQ"), ("grc", "GR"),
    ("grd", "GD"), ("great britain", "GB"), ("greece", "GR"), ("greenland", "GL"), ("grenada", "GD"), ("grl", "GL"),
    ("gtm", "GT"), ("guadeloupe", "GP"), ("guam", "GU"), ("guatemala", "GT"), ("guernsey", "GG"), ("guf", "GF"),
    ("guinea", "GN"), ("guinea bissau", "GW"), ("gum", "GU"), ("guy", "GY"), ("guyana", "GY"), ("haiti", "HT"),
    ("heard island and mcdonald islands", "HM"), ("hkg", "HK"), ("hmd", "HM"), ("hnd", "HN"), ("holland", "NL"),
    ("holy see", "VA"), ("honduras", "HN"), ("hong kong", "HK"), ("hong kong sar", "HK"), ("hong kong sar china", "HK"),
    ("hrv", "HR"), ("hti", "HT"), ("hun", "HU"), ("hungary", "HU"), ("iceland", "IS"), ("idn", "ID"), ("imn", "IM"),
    ("ind", "IN"), ("india", "IN"), ("indonesia", "ID"), ("iot", "IO"), ("iran", "IR"),
    ("iran islamic republic of", "IR"), ("iraq", "IQ"), ("ireland", "IE"), ("irl", "IE"), ("irn", "IR"), ("irq", "IQ"),
    ("isl", "IS"), ("islamic republic of iran", "IR"), ("isle of man", "IM"), ("isr", "IL"), ("israel", "IL"),
    ("ita", "IT"), ("italy", "IT"), ("ivory coast", "CI"), ("jam", "JM"), ("jamaica", "JM"), ("japan", "JP"),
    ("jersey", "JE"), ("jey", "JE"), ("jor", "JO"), ("jordan", "JO"), ("jpn", "JP"), ("kaz", "KZ"),
    ("kazakh soviet socialist republic", "KZ"), ("kazakh ssr", "KZ"), ("kazakhstan", "KZ"), ("ken", "KE"),
    ("kenya", "KE"), ("kgz", "KG"), ("khm", "KH"), ("kingdom of saudi arabia", "SA"),
    ("kingdom of the netherlands", "NL"), ("kir", "KI"), ("kiribati", "KI"), ("kna", "KN"), ("komi assr", "RU"),
    ("kor", "KR"), ("korea", "KR"), ("korea democratic people s republic of", "KP"), ("korea north", "KP"),
    ("korea republic of", "KR"), ("korea south", "KR"), ("kosovo", "XK"), ("kuwait", "KW"), ("kwt", "KW"),
    ("kyrgyz ssr", "KG"), ("kyrgyzstan", "KG"), ("lao", "LA"), ("lao pdr", "LA"),
    ("lao people s democratic republic", "LA"), ("laos", "LA"), ("latvia", "LV"), ("lbn", "LB"), ("lbr", "LR"),
    ("lby", "LY"), ("lca", "LC"), ("lebanon", "LB"), ("lesotho", "LS"), ("liberia", "LR"), ("libya", "LY"),
    ("libyan arab jamahiriya", "LY"), ("lie", "LI"), ("liechtenstein", "LI"), ("lithuania", "LT"), ("lka", "LK"),
    ("lso", "LS"), ("ltu", "LT"), ("lux", "LU"), ("luxembourg", "LU"), ("lva", "LV"), ("mac", "MO"), ("macao", "MO"),
    ("macao sar", "MO"), ("macau", "MO"), ("macedonia", "MK"), ("madagascar", "MG"), ("maf", "MF"), ("malawi", "MW"),
    ("malaysia", "MY"), ("maldives", "MV"), ("mali", "ML"), ("malta", "MT"), ("man isle of", "IM"), ("mar", "MA"),
    ("marshall islands", "MH"), ("martinique", "MQ"), ("mauritania", "MR"), ("mauritius", "MU"), ("mayotte", "YT"),
    ("mco", "MC"), ("mda", "MD"), ("mdg", "MG"), ("mdv", "MV"), ("mex", "MX"), ("mexico", "MX"), ("mhl", "MH"),
    ("micronesia", "FM"), ("micronesia federated states of", "FM"), ("mkd", "MK"), ("mli", "ML"), ("mlt", "MT"),
    ("mmr", "MM"), ("mne", "ME"), ("mng", "MN"), ("mnp", "MP"), ("moldova", "MD"), ("moldova republic of", "MD"),
    ("moldovan ssr", "MD"), ("moldovian ssr", "MD"), ("monaco", "MC"), ("mongolia", "MN"), ("montenegro", "ME"),
    ("montserrat", "MS"), ("morocco", "MA"), ("moz", "MZ"), ("mozambique", "MZ"), ("mozambique false", "MZ"),
    ("mrt", "MR"), ("msr", "MS"), ("mtq", "MQ"), ("mus", "MU"), ("mwi", "MW"), ("myanmar", "MM"),
    ("myanmar burma", "MM"), ("mys", "MY"), ("myt", "YT"), ("nam", "NA"), ("namibia", "NA"), ("nauru", "NR"),
    ("ncl", "NC"), ("nepal", "NP"), ("ner", "NE"), ("netherlands", "NL"), ("new caledonia", "NC"),
    ("new zealand", "NZ"), ("nfk", "NF"), ("nga", "NG"), ("nic", "NI"), ("nicaragua", "NI"), ("niger", "NE"),
    ("nigeria", "NG"), ("niu", "NU"), ("niue", "NU"), ("nld", "NL"), ("nor", "NO"), ("norfolk island", "NF"),
    ("north korea", "KP"), ("north macedonia", "MK"), ("north macedonia the republic of", "MK"),
    ("northern ireland", "GB"), ("northern mariana islands", "MP"), ("norway", "NO"), ("npl", "NP"), ("nru", "NR"),
    ("nzl", "NZ"), ("occupied palestinian territories", "PS"), ("oman", "OM"), ("omn", "OM"), ("pak", "PK"),
    ("pakistan", "PK"), ("palau", "PW"), ("palestine", "PS"), ("palestinian", "PS"), ("palestinian territories", "PS"),
    ("palestinian territory", "PS"), ("palestinian territory occupied", "PS"), ("pan", "PA"), ("panama", "PA"),
    ("papua new guinea", "PG"), ("paraguay", "PY"), ("pcn", "PN"), ("people s republic of china", "CN"),
    ("people s republic of china prc", "CN"), ("per", "PE"), ("peru", "PE"), ("philippines", "PH"), ("phl", "PH"),
    ("pitcairn", "PN"), ("plurinational state of bolivia", "BO"), ("plw", "PW"), ("png", "PG"), ("pol", "PL"),
    ("poland", "PL"), ("portugal", "PT"), ("pr china", "CN"), ("prc", "CN"), ("pri", "PR"), ("prk", "KP"),
    ("prt", "PT"), ("pry", "PY"), ("pse", "PS"), ("puerto rico", "PR"), ("pyf", "PF"), ("qat", "QA"), ("qatar", "QA"),
    ("region crimea", "UA"), ("region gaza", "PS"), ("region iran", "IR"), ("region north gaza", "PS"),
    ("region northern gaza", "PS"), ("region northern mali", "ML"), ("region russia", "RU"), ("region west bank", "PS"),
    ("republic of ireland", "IE"), ("republic of korea", "KR"), ("republic of moldova", "MD"),
    ("republic of moldovia", "MD"), ("republic of palau", "PW"), ("republic of serbia", "RS"),
    ("republic of the congo", "CG"), ("republic of turkiye", "TR"), ("reu", "RE"), ("reunion", "RE"), ("romania", "RO"),
    ("rou", "RO"), ("rus", "RU"), ("russia", "RU"), ("russia ussr", "RU"), ("russian federation", "RU"),
    ("russian sfsr", "RU"), ("russian soviet federative socialist republic rsfsr", "RU"), ("rwa", "RW"),
    ("rwanda", "RW"), ("saint barthelemy", "BL"), ("saint helena", "SH"), ("saint kitts and nevis", "KN"),
    ("saint lucia", "LC"), ("saint martin", "MF"), ("saint pierre and miquelon", "PM"),
    ("saint vincent and the grenadines", "VC"), ("samoa", "WS"), ("san marino", "SM"), ("sao tome amp principe", "ST"),
    ("sao tome and principe", "ST"), ("sau", "SA"), ("saudi arabia", "SA"), ("scotland", "GB"), ("sdn", "SD"),
    ("sen", "SN"), ("senegal", "SN"), ("serbia", "RS"), ("seychelles", "SC"), ("sgp", "SG"), ("sgs", "GS"),
    ("shn", "SH"), ("sierra leone", "SL"), ("singapore", "SG"), ("sint maarten", "SX"), ("sjm", "SJ"), ("slb", "SB"),
    ("sle", "SL"), ("slovak republic", "SK"), ("slovakia", "SK"), ("slovenia", "SI"), ("slv", "SV"), ("smr", "SM"),
    ("socialist republic of vietnam", "VN"), ("solomon islands", "SB"), ("som", "SO"), ("somalia", "SO"),
    ("south africa", "ZA"), ("south georgia and the south sandwich islands", "GS"), ("south korea", "KR"),
    ("south sudan", "SS"), ("spain", "ES"), ("spm", "PM"), ("srb", "RS"), ("sri lanka", "LK"), ("ssd", "SS"),
    ("st kitts amp nevis", "KN"), ("st kitts and nevis", "KN"), ("st lucia", "LC"), ("st vincent", "VC"),
    ("st vincent and grenadines", "VC"), ("st vincent and the grenadines", "VC"), ("state of palestine", "PS"),
    ("stp", "ST"), ("sudan", "SD"), ("sur", "SR"), ("suriname", "SR"), ("svalbard and jan mayen", "SJ"), ("svk", "SK"),
    ("svn", "SI"), ("swaziland", "SZ"), ("swe", "SE"), ("sweden", "SE"), ("switzerland", "CH"), ("swz", "SZ"),
    ("sxm", "SX"), ("syc", "SC"), ("syr", "SY"), ("syria", "SY"), ("syrian arab republic", "SY"), ("taiwan", "TW"),
    ("taiwan province of china", "TW"), ("tajikistan", "TJ"), ("tanzania", "TZ"), ("tanzania united republic of", "TZ"),
    ("tca", "TC"), ("tcd", "TD"), ("tgo", "TG"), ("tha", "TH"), ("thailand", "TH"), ("the bahamas", "BS"),
    ("the former yugoslav republic of macedonia", "MK"), ("the gambia", "GM"), ("the netherlands", "NL"),
    ("timor leste", "TL"), ("tjk", "TJ"), ("tkl", "TK"), ("tkm", "TM"), ("tls", "TL"), ("togo", "TG"),
    ("tokelau", "TK"), ("ton", "TO"), ("tonga", "TO"), ("trinidad and tobago", "TT"), ("tto", "TT"), ("tun", "TN"),
    ("tunisia", "TN"), ("tur", "TR"), ("turkey", "TR"), ("turkiye", "TR"), ("turkmenistan", "TM"),
    ("turks and caicos islands", "TC"), ("tuv", "TV"), ("tuvalu", "TV"), ("twn", "TW"), ("tza", "TZ"), ("u a e", "AE"),
    ("u s a", "US"), ("uae", "AE"), ("uga", "UG"), ("uganda", "UG"), ("uk", "GB"), ("ukr", "UA"), ("ukraine", "UA"),
    ("ukrainian ssr", "UA"), ("umi", "UM"), ("united arab emirates", "AE"), ("united kingdom", "GB"),
    ("united kingdom of great britain and northern ireland", "GB"), ("united republic of tanzania", "TZ"),
    ("united states", "US"), ("united states minor outlying islands", "UM"), ("united states of america", "US"),
    ("uruguay", "UY"), ("ury", "UY"), ("us", "US"), ("us virgin islands", "VI"), ("usa", "US"), ("uzb", "UZ"),
    ("uzbekistan", "UZ"), ("uzbekistan ssr", "UZ"), ("vanuatu", "VU"), ("vat", "VA"), ("vatican", "VA"),
    ("vatican city", "VA"), ("vatican city state", "VA"), ("vct", "VC"), ("ven", "VE"), ("venezuela", "VE"),
    ("venezuela bolivarian republic of", "VE"), ("vgb", "VG"), ("viet nam", "VN"), ("vietnam", "VN"), ("vir", "VI"),
    ("virgin islands british", "VG"), ("virgin islands u s", "VI"), ("vnm", "VN"), ("vut", "VU"), ("wales", "GB"),
    ("wallis and futuna", "WF"), ("west bank", "PS"), ("western sahara", "EH"), ("wlf", "WF"), ("wsm", "WS"),
    ("yakut autonomous ssr", "RU"), ("yem", "YE"), ("yemen", "YE"), ("zaf", "ZA"), ("zambia", "ZM"), ("zimbabwe", "ZW"),
    ("zmb", "ZM"), ("zwe", "ZW"),
];
