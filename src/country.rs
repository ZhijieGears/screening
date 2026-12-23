//! Which country a name of a country means.

/// Two letters by ISO 3166 for a country as lists write it, by code or in English; what is not known stays as it is.
/// `None` if there is nothing, or it says that it does not know.
pub(crate) fn country(written: &str) -> Option<String> {
    let trimmed = written.trim();
    if trimmed.len() == 2 && trimmed.bytes().all(|b| b.is_ascii_uppercase()) {
        return Some(trimmed.to_owned());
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
    ("afghanistan", "AF"), ("aland islands", "AX"), ("albania", "AL"), ("algeria", "DZ"), ("american samoa", "AS"),
    ("andorra", "AD"), ("angola", "AO"), ("anguilla", "AI"), ("antarctica", "AQ"), ("antigua amp barbuda", "AG"),
    ("antigua and barbuda", "AG"), ("argentina", "AR"), ("armenia", "AM"), ("aruba", "AW"), ("australia", "AU"),
    ("austria", "AT"), ("azerbaijan", "AZ"), ("bahamas", "BS"), ("bahamas the", "BS"), ("bahrain", "BH"),
    ("bangladesh", "BD"), ("barbados", "BB"), ("belarus", "BY"), ("belarusian ssr", "BY"), ("belgium", "BE"),
    ("belize", "BZ"), ("benin", "BJ"), ("bermuda", "BM"), ("bhutan", "BT"), ("bolivarian republic of venezuela", "VE"),
    ("bolivia", "BO"), ("bolivia plurinational state of", "BO"), ("bonaire sint eustatius and saba", "BQ"),
    ("bosnia", "BA"), ("bosnia and herzegovina", "BA"), ("bosnia and herzegowina", "BA"), ("botswana", "BW"),
    ("botswana false", "BW"), ("bouvet island", "BV"), ("brazil", "BR"), ("britain", "GB"),
    ("british indian ocean territory", "IO"), ("british virgin islands", "VG"), ("brunei", "BN"),
    ("brunei darussalam", "BN"), ("bulgaria", "BG"), ("burkina faso", "BF"), ("burma", "MM"), ("burma myanmar", "MM"),
    ("burundi", "BI"), ("cabo verde", "CV"), ("cambodia", "KH"), ("cameroon", "CM"), ("canada", "CA"),
    ("cape verde", "CV"), ("cayman islands", "KY"), ("central african republic", "CF"), ("chad", "TD"),
    ("chile", "CL"), ("china", "CN"), ("china hong kong special administrative region", "HK"),
    ("china macao special administrative region", "MO"), ("chinese taipei", "TW"), ("christmas island", "CX"),
    ("cocos islands", "CC"), ("cocos keeling islands", "CC"), ("colombia", "CO"), ("comoros", "KM"), ("congo", "CG"),
    ("congo brazzaville", "CG"), ("congo democratic republic", "CD"), ("congo democratic republic of the", "CD"),
    ("congo democratic republic of was zaire", "CD"), ("congo dr", "CD"), ("congo kinshasa", "CD"),
    ("congo people s republic of", "CG"), ("congo republic of the", "CG"), ("cook islands", "CK"),
    ("costa rica", "CR"), ("cote d ivoire", "CI"), ("croatia", "HR"), ("cuba", "CU"), ("curacao", "CW"),
    ("cyprus", "CY"), ("czech republic", "CZ"), ("czechia", "CZ"), ("democratic people s republic of korea", "KP"),
    ("democratic republic of the congo", "CD"), ("denmark", "DK"), ("djibouti", "DJ"), ("dominica", "DM"),
    ("dominican republic", "DO"), ("dpr korea", "KP"), ("dprk", "KP"), ("dr congo", "CD"), ("drc", "CD"),
    ("east timor", "TL"), ("ecuador", "EC"), ("egypt", "EG"), ("el salvador", "SV"), ("england", "GB"),
    ("equatorial guinea", "GQ"), ("eritrea", "ER"), ("estonia", "EE"), ("eswatini", "SZ"), ("ethiopia", "ET"),
    ("falkland islands", "FK"), ("faroe islands", "FO"), ("federal republic of germany", "DE"),
    ("federated states of micronesia", "FM"), ("fiji", "FJ"), ("finland", "FI"),
    ("former german democratic republic", "DE"), ("france", "FR"), ("french guiana", "GF"), ("french polynesia", "PF"),
    ("french southern territories", "TF"), ("gabon", "GA"), ("gambia", "GM"), ("gambia the", "GM"), ("gaza", "PS"),
    ("georgia", "GE"), ("germany", "DE"), ("ghana", "GH"), ("gibraltar", "GI"), ("great britain", "GB"),
    ("greece", "GR"), ("greenland", "GL"), ("grenada", "GD"), ("guadeloupe", "GP"), ("guam", "GU"),
    ("guatemala", "GT"), ("guernsey", "GG"), ("guinea", "GN"), ("guinea bissau", "GW"), ("guyana", "GY"),
    ("haiti", "HT"), ("heard island and mcdonald islands", "HM"), ("holland", "NL"), ("holy see", "VA"),
    ("honduras", "HN"), ("hong kong", "HK"), ("hong kong sar", "HK"), ("hong kong sar china", "HK"), ("hungary", "HU"),
    ("iceland", "IS"), ("india", "IN"), ("indonesia", "ID"), ("iran", "IR"), ("iran islamic republic of", "IR"),
    ("iraq", "IQ"), ("ireland", "IE"), ("islamic republic of iran", "IR"), ("isle of man", "IM"), ("israel", "IL"),
    ("italy", "IT"), ("ivory coast", "CI"), ("jamaica", "JM"), ("japan", "JP"), ("jersey", "JE"), ("jordan", "JO"),
    ("kazakh soviet socialist republic", "KZ"), ("kazakh ssr", "KZ"), ("kazakhstan", "KZ"), ("kenya", "KE"),
    ("kingdom of saudi arabia", "SA"), ("kingdom of the netherlands", "NL"), ("kiribati", "KI"), ("komi assr", "RU"),
    ("korea", "KR"), ("korea democratic people s republic of", "KP"), ("korea north", "KP"),
    ("korea republic of", "KR"), ("korea south", "KR"), ("kosovo", "XK"), ("kuwait", "KW"), ("kyrgyz ssr", "KG"),
    ("kyrgyzstan", "KG"), ("lao pdr", "LA"), ("lao people s democratic republic", "LA"), ("laos", "LA"),
    ("latvia", "LV"), ("lebanon", "LB"), ("lesotho", "LS"), ("liberia", "LR"), ("libya", "LY"),
    ("libyan arab jamahiriya", "LY"), ("liechtenstein", "LI"), ("lithuania", "LT"), ("luxembourg", "LU"),
    ("macao", "MO"), ("macao sar", "MO"), ("macau", "MO"), ("macedonia", "MK"), ("madagascar", "MG"), ("malawi", "MW"),
    ("malaysia", "MY"), ("maldives", "MV"), ("mali", "ML"), ("malta", "MT"), ("man isle of", "IM"),
    ("marshall islands", "MH"), ("martinique", "MQ"), ("mauritania", "MR"), ("mauritius", "MU"), ("mayotte", "YT"),
    ("mexico", "MX"), ("micronesia", "FM"), ("micronesia federated states of", "FM"), ("moldova", "MD"),
    ("moldova republic of", "MD"), ("moldovan ssr", "MD"), ("moldovian ssr", "MD"), ("monaco", "MC"),
    ("mongolia", "MN"), ("montenegro", "ME"), ("montserrat", "MS"), ("morocco", "MA"), ("mozambique", "MZ"),
    ("mozambique false", "MZ"), ("myanmar", "MM"), ("myanmar burma", "MM"), ("namibia", "NA"), ("nauru", "NR"),
    ("nepal", "NP"), ("netherlands", "NL"), ("new caledonia", "NC"), ("new zealand", "NZ"), ("nicaragua", "NI"),
    ("niger", "NE"), ("nigeria", "NG"), ("niue", "NU"), ("norfolk island", "NF"), ("north korea", "KP"),
    ("north macedonia", "MK"), ("north macedonia the republic of", "MK"), ("northern ireland", "GB"),
    ("northern mariana islands", "MP"), ("norway", "NO"), ("occupied palestinian territories", "PS"), ("oman", "OM"),
    ("pakistan", "PK"), ("palau", "PW"), ("palestine", "PS"), ("palestinian", "PS"), ("palestinian territories", "PS"),
    ("palestinian territory", "PS"), ("palestinian territory occupied", "PS"), ("panama", "PA"),
    ("papua new guinea", "PG"), ("paraguay", "PY"), ("people s republic of china", "CN"), ("peru", "PE"),
    ("philippines", "PH"), ("pitcairn", "PN"), ("plurinational state of bolivia", "BO"), ("poland", "PL"),
    ("portugal", "PT"), ("pr china", "CN"), ("prc", "CN"), ("puerto rico", "PR"), ("qatar", "QA"),
    ("region crimea", "UA"), ("region gaza", "PS"), ("region iran", "IR"), ("region north gaza", "PS"),
    ("region northern gaza", "PS"), ("region northern mali", "ML"), ("region russia", "RU"),
    ("region west bank", "PS"), ("republic of ireland", "IE"), ("republic of korea", "KR"),
    ("republic of moldova", "MD"), ("republic of moldovia", "MD"), ("republic of palau", "PW"),
    ("republic of serbia", "RS"), ("republic of the congo", "CG"), ("republic of turkiye", "TR"), ("reunion", "RE"),
    ("romania", "RO"), ("russia", "RU"), ("russia ussr", "RU"), ("russian federation", "RU"), ("russian sfsr", "RU"),
    ("russian soviet federative socialist republic rsfsr", "RU"), ("rwanda", "RW"), ("saint barthelemy", "BL"),
    ("saint helena", "SH"), ("saint kitts and nevis", "KN"), ("saint lucia", "LC"), ("saint martin", "MF"),
    ("saint pierre and miquelon", "PM"), ("saint vincent and the grenadines", "VC"), ("samoa", "WS"),
    ("san marino", "SM"), ("sao tome amp principe", "ST"), ("sao tome and principe", "ST"), ("saudi arabia", "SA"),
    ("scotland", "GB"), ("senegal", "SN"), ("serbia", "RS"), ("seychelles", "SC"), ("sierra leone", "SL"),
    ("singapore", "SG"), ("sint maarten", "SX"), ("slovak republic", "SK"), ("slovakia", "SK"), ("slovenia", "SI"),
    ("socialist republic of vietnam", "VN"), ("solomon islands", "SB"), ("somalia", "SO"), ("south africa", "ZA"),
    ("south georgia and the south sandwich islands", "GS"), ("south korea", "KR"), ("south sudan", "SS"),
    ("spain", "ES"), ("sri lanka", "LK"), ("st kitts amp nevis", "KN"), ("st kitts and nevis", "KN"),
    ("st lucia", "LC"), ("st vincent", "VC"), ("st vincent and grenadines", "VC"),
    ("st vincent and the grenadines", "VC"), ("state of palestine", "PS"), ("sudan", "SD"), ("suriname", "SR"),
    ("svalbard and jan mayen", "SJ"), ("swaziland", "SZ"), ("sweden", "SE"), ("switzerland", "CH"), ("syria", "SY"),
    ("syrian arab republic", "SY"), ("taiwan", "TW"), ("taiwan province of china", "TW"), ("tajikistan", "TJ"),
    ("tanzania", "TZ"), ("tanzania united republic of", "TZ"), ("thailand", "TH"), ("the bahamas", "BS"),
    ("the former yugoslav republic of macedonia", "MK"), ("the gambia", "GM"), ("the netherlands", "NL"),
    ("timor leste", "TL"), ("togo", "TG"), ("tokelau", "TK"), ("tonga", "TO"), ("trinidad and tobago", "TT"),
    ("tunisia", "TN"), ("turkey", "TR"), ("turkiye", "TR"), ("turkmenistan", "TM"), ("turks and caicos islands", "TC"),
    ("tuvalu", "TV"), ("u a e", "AE"), ("u s a", "US"), ("uae", "AE"), ("uganda", "UG"), ("uk", "GB"),
    ("ukraine", "UA"), ("ukrainian ssr", "UA"), ("united arab emirates", "AE"), ("united kingdom", "GB"),
    ("united kingdom of great britain and northern ireland", "GB"), ("united republic of tanzania", "TZ"),
    ("united states", "US"), ("united states minor outlying islands", "UM"), ("united states of america", "US"),
    ("uruguay", "UY"), ("us", "US"), ("us virgin islands", "VI"), ("usa", "US"), ("uzbekistan", "UZ"),
    ("uzbekistan ssr", "UZ"), ("vanuatu", "VU"), ("vatican", "VA"), ("vatican city", "VA"),
    ("vatican city state", "VA"), ("venezuela", "VE"), ("venezuela bolivarian republic of", "VE"), ("viet nam", "VN"),
    ("vietnam", "VN"), ("virgin islands british", "VG"), ("virgin islands u s", "VI"), ("wales", "GB"),
    ("wallis and futuna", "WF"), ("west bank", "PS"), ("western sahara", "EH"), ("yakut autonomous ssr", "RU"),
    ("yemen", "YE"), ("zambia", "ZM"), ("zimbabwe", "ZW"),
];
