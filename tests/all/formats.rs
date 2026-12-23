//! Each list in small, as its publisher writes it, with people who do not exist.

use screening::{Birth, Error, IdKind, Kind, List, Source};

const TREASURY: &str = r#"<?xml version="1.0" standalone="yes"?>
<sdnList xmlns="https://example.org/XML"><publshInformation><Publish_Date>12/18/2026</Publish_Date><Record_Count>2</Record_Count></publshInformation>
<sdnEntry><uid>36</uid><firstName>Dmitri</firstName><lastName>VORONIN</lastName><title>Director &amp; owner</title><sdnType>Individual</sdnType>
<programList><program>TEST</program></programList>
<idList><id><uid>1</uid><idType>Passport</idType><idNumber>AB1234567</idNumber><idCountry>Russia</idCountry></id><id><uid>2</uid><idType>Gender</idType><idNumber>Male</idNumber></id></idList>
<akaList><aka><uid>3</uid><type>a.k.a.</type><category>weak</category><lastName>DIMA</lastName></aka><aka><uid>4</uid><type>f.k.a.</type><category>strong</category><lastName>VORONOV</lastName><firstName>Dmitri</firstName></aka></akaList>
<addressList><address><uid>5</uid><address1>1 Test Street</address1><city>Hamburg</city><country>Germany</country></address></addressList>
<dateOfBirthList><dateOfBirthItem><uid>6</uid><dateOfBirth>02 Apr 1971</dateOfBirth><mainEntry>true</mainEntry></dateOfBirthItem><dateOfBirthItem><uid>7</uid><dateOfBirth>circa 1970 to 1972</dateOfBirth><mainEntry>false</mainEntry></dateOfBirthItem></dateOfBirthList></sdnEntry>
<sdnEntry><uid>37</uid><lastName>MV MADE UP</lastName><sdnType>Vessel</sdnType><programList><program>TEST</program></programList>
<idList><id><uid>8</uid><idType>Vessel Registration Identification</idType><idNumber>IMO 9999993</idNumber></id></idList><vesselInfo><callSign>ABCD</callSign><vesselType>Crude Oil Tanker</vesselType><vesselFlag>Panama</vesselFlag></vesselInfo></sdnEntry>
</sdnList>"#;

const TREASURY_LONG: &str = r#"<?xml version="1.0"?><Sanctions Version="6"><DateOfIssue CalendarTypeID="1"><Year>2026</Year><Month>12</Month><Day>18</Day></DateOfIssue>
<ReferenceValueSets><CountryValues><Country ID="1" ISO2="RU">Russia</Country></CountryValues><DetailReferenceValues><DetailReference ID="9">Male</DetailReference></DetailReferenceValues>
<FeatureTypeValues><FeatureType ID="8">Birthdate</FeatureType><FeatureType ID="10">Nationality Country</FeatureType><FeatureType ID="224">Gender</FeatureType></FeatureTypeValues>
<IDRegDocTypeValues><IDRegDocType ID="1571">Passport</IDRegDocType></IDRegDocTypeValues><ListValues><List ID="1550">SDN List</List></ListValues>
<PartySubTypeValues><PartySubType ID="4" PartyTypeID="1">Unknown</PartySubType></PartySubTypeValues></ReferenceValueSets>
<Locations><Location ID="50"><LocationCountry CountryID="1"/></Location></Locations>
<IDRegDocuments><IDRegDocument ID="1" IDRegDocTypeID="1571" IdentityID="70" IssuedBy-CountryID="1"><IDRegistrationNo>AB1234567</IDRegistrationNo></IDRegDocument></IDRegDocuments>
<DistinctParties><DistinctParty FixedRef="36"><Comment/><Profile ID="36" PartySubTypeID="4"><Identity ID="70" FixedRef="36" Primary="true">
<Alias FixedRef="36" AliasTypeID="1400" Primary="false" LowQuality="false"><DocumentedName ID="2"><DocumentedNamePart><NamePartValue NamePartGroupID="101" ScriptID="220">Воронин</NamePartValue></DocumentedNamePart><DocumentedNamePart><NamePartValue NamePartGroupID="102" ScriptID="220">Дмитрий</NamePartValue></DocumentedNamePart></DocumentedName></Alias>
<Alias FixedRef="36" AliasTypeID="1403" Primary="true" LowQuality="false"><DocumentedName ID="1"><DocumentedNamePart><NamePartValue NamePartGroupID="101" ScriptID="215">Voronin</NamePartValue></DocumentedNamePart><DocumentedNamePart><NamePartValue NamePartGroupID="102" ScriptID="215">Dmitri</NamePartValue></DocumentedNamePart></DocumentedName></Alias>
<NamePartGroups><MasterNamePartGroup><NamePartGroup ID="101" NamePartTypeID="1520"/></MasterNamePartGroup><MasterNamePartGroup><NamePartGroup ID="102" NamePartTypeID="1521"/></MasterNamePartGroup></NamePartGroups></Identity>
<Feature ID="1" FeatureTypeID="8"><FeatureVersion ID="1"><DatePeriod><Start Approximate="false"><From><Year>1971</Year><Month>4</Month><Day>2</Day></From><To><Year>1971</Year><Month>4</Month><Day>2</Day></To></Start><End Approximate="false"><From><Year>1971</Year><Month>4</Month><Day>2</Day></From><To><Year>1971</Year><Month>4</Month><Day>2</Day></To></End></DatePeriod></FeatureVersion></Feature>
<Feature ID="2" FeatureTypeID="10"><FeatureVersion ID="2"><VersionLocation LocationID="50"/></FeatureVersion></Feature>
<Feature ID="3" FeatureTypeID="224"><FeatureVersion ID="3"><VersionDetail DetailTypeID="1431" DetailReferenceID="9"/></FeatureVersion></Feature></Profile></DistinctParty></DistinctParties>
<SanctionsEntries><SanctionsEntry ID="1" ProfileID="36" ListID="1550"><EntryEvent ID="1"><Date><Year>2020</Year><Month>5</Month><Day>6</Day></Date></EntryEvent><SanctionsMeasure ID="1" SanctionsTypeID="1"><Comment>TEST</Comment></SanctionsMeasure></SanctionsEntry></SanctionsEntries></Sanctions>"#;

const NATIONS: &str = r#"<?xml version="1.0" encoding="UTF-8"?><CONSOLIDATED_LIST dateGenerated="2026-12-23T00:00:01.000Z"><INDIVIDUALS><INDIVIDUAL><DATAID>1</DATAID><FIRST_NAME>DMITRI</FIRST_NAME><SECOND_NAME>VORONIN</SECOND_NAME><THIRD_NAME>na</THIRD_NAME><UN_LIST_TYPE>Test</UN_LIST_TYPE><REFERENCE_NUMBER>TSi.001</REFERENCE_NUMBER><LISTED_ON>2020-05-06</LISTED_ON><NAME_ORIGINAL_SCRIPT>Дмитрий Воронин</NAME_ORIGINAL_SCRIPT><COMMENTS1>Made up.</COMMENTS1>
<NATIONALITY><VALUE>Russian Federation</VALUE></NATIONALITY><INDIVIDUAL_ALIAS><QUALITY>Low</QUALITY><ALIAS_NAME>Dima</ALIAS_NAME></INDIVIDUAL_ALIAS><INDIVIDUAL_ALIAS><QUALITY/><ALIAS_NAME/></INDIVIDUAL_ALIAS>
<INDIVIDUAL_DATE_OF_BIRTH><TYPE_OF_DATE>EXACT</TYPE_OF_DATE><DATE>1971-04-02</DATE></INDIVIDUAL_DATE_OF_BIRTH><INDIVIDUAL_DATE_OF_BIRTH><TYPE_OF_DATE>BETWEEN</TYPE_OF_DATE><FROM_YEAR>1970</FROM_YEAR><TO_YEAR>1972</TO_YEAR></INDIVIDUAL_DATE_OF_BIRTH>
<INDIVIDUAL_DOCUMENT><TYPE_OF_DOCUMENT>Passport</TYPE_OF_DOCUMENT><NUMBER>AB1234567</NUMBER><ISSUING_COUNTRY>Russian Federation</ISSUING_COUNTRY></INDIVIDUAL_DOCUMENT></INDIVIDUAL></INDIVIDUALS>
<ENTITIES><ENTITY><DATAID>2</DATAID><FIRST_NAME>MADE UP TRADING</FIRST_NAME><REFERENCE_NUMBER>TSe.001</REFERENCE_NUMBER><ENTITY_ALIAS><QUALITY>f.k.a.</QUALITY><ALIAS_NAME>Invented Trading</ALIAS_NAME></ENTITY_ALIAS></ENTITY></ENTITIES></CONSOLIDATED_LIST>"#;

const KINGDOM: &str = r#"<?xml version="1.0"?><Designations><DateGenerated>22/12/2026</DateGenerated><Designation><DateDesignated>06/05/2020</DateDesignated><UniqueID>TST0001</UniqueID><Names><Name><Name1>Dima</Name1><NameType>Alias</NameType><AliasStrength>Low Quality AKA</AliasStrength></Name><Name><Name1>Dmitri</Name1><Name6>VORONIN</Name6><NameType>Primary Name</NameType></Name></Names>
<NonLatinNames><NonLatinName><NameNonLatinScript>Дмитрий Воронин</NameNonLatinScript></NonLatinName></NonLatinNames><RegimeName>Test</RegimeName><IndividualEntityShip>Individual</IndividualEntityShip>
<IndividualDetails><Individual><DOBs><DOB>02/04/1971</DOB><DOB>dd/mm/1970</DOB></DOBs><Nationalities><Nationality>Russia</Nationality></Nationalities><PassportDetails><Passport><PassportNumber>AB1234567</PassportNumber></Passport></PassportDetails></Individual></IndividualDetails></Designation></Designations>"#;

const UNION: &str = r#"<?xml version="1.0" encoding="UTF-8"?><export xmlns="http://example.org/export" generationDate="2026-12-16T11:21:07.460+01:00" globalFileId="1"><sanctionEntity designationDate="2020-05-06" unitedNationId="" euReferenceNumber="EU.1.1" logicalId="13"><remark>Made up.</remark><regulation programme="TEST" numberTitle="1/2020 (OJ L1)"/><subjectType code="person" classificationCode="P"/>
<nameAlias firstName="Dmitri" lastName="Voronin" wholeName="Dmitri Voronin" function="Director" strong="true"/><nameAlias wholeName="Дмитрий Воронин" strong="true"/>
<citizenship countryIso2Code="RU" countryDescription="RUSSIAN FEDERATION"/><birthdate circa="false" birthdate="1971-04-02" year="1971" city="Testograd" countryDescription="UNKNOWN"/><birthdate circa="true" yearRangeFrom="1970" yearRangeTo="1972"/>
<identification identificationTypeCode="passport" number="AB1234567" countryIso2Code="RU"/></sanctionEntity></export>"#;

const SWISS: &str = r#"<?xml version="1.0" encoding="UTF-8"?><swiss-sanctions-list list-type="whole-list" date="2026-12-22"><sanctions-program ssid="1"><program-key lang="eng">Test</program-key><sanctions-set lang="eng" ssid="2">Annex</sanctions-set></sanctions-program>
<target ssid="100"><sanctions-set-id>2</sanctions-set-id><individual sex="male"><identity ssid="101" main="true"><name ssid="102" name-type="primary-name" quality="good"><name-part ssid="103" order="1" name-part-type="family-name"><value>Voronin</value><spelling-variant ssid="104" lang="rus" script="CYRL">Воронин</spelling-variant></name-part><name-part ssid="105" order="2" name-part-type="given-name"><value>Dmitri</value><spelling-variant ssid="106" lang="rus" script="CYRL">Дмитрий</spelling-variant></name-part></name>
<nationality ssid="107"><country iso-code="RU">Russian Federation</country></nationality><day-month-year ssid="108" day="2" month="4" year="1971" quality="good"/><address ssid="109" place-id="900"><address-details>1 Test Street</address-details></address><identification-document ssid="110" document-type="passport"><number>AB1234567</number><issuer code="RU">Russian Federation</issuer></identification-document></identity><justification ssid="111">Made up.</justification></individual><modification modification-type="listed" enactment-date="2020-05-06" effective-date="2020-05-06"/></target>
<target ssid="200"><sanctions-set-id>2</sanctions-set-id><entity><identity ssid="201" main="true"><name ssid="202" name-type="primary-name" quality="good"><name-part ssid="203" order="1" name-part-type="whole-name"><value>Taken Off Trading</value></name-part></name></identity></entity><modification modification-type="de-listed" effective-date="2021-01-01"/><modification modification-type="listed" effective-date="2020-05-06"/></target>
<target ssid="300"><sanctions-set-id>2</sanctions-set-id><object object-type="vessel"><identity ssid="301" main="true"><name ssid="302" name-type="primary-name" quality="good"><name-part ssid="303" order="1" name-part-type="whole-name"><value>Made Up</value></name-part></name></identity><other-information ssid="304">IMO Number: 9999993</other-information></object><modification modification-type="listed" effective-date="2020-05-06"/></target>
<place ssid="900"><location>Hamburg</location><country iso-code="DE">Germany</country></place></swiss-sanctions-list>"#;

const CANADA: &str = r#"<?xml version="1.0" encoding="UTF-8"?><data-set><record><Country-Pays>Testland / Testlande</Country-Pays><LastName-NomDeFamille>Voronin</LastName-NomDeFamille><GivenName-Prenom>Dmitri</GivenName-Prenom><DateOfBirthOrShipBuildDate-DateDeNaissanceOuDateDeConstructionDuNavire>1971-04-02 or 1970</DateOfBirthOrShipBuildDate-DateDeNaissanceOuDateDeConstructionDuNavire><Schedule-Annexe>1, Part 1</Schedule-Annexe><Item-NumeroDarticle>7</Item-NumeroDarticle><DateOfListing-DateDinscription>2020-05-06</DateOfListing-DateDinscription><Aliases-Alias>Russian: Дмитрий Воронин, Dima</Aliases-Alias></record>
<record><Country-Pays>Testland / Testlande</Country-Pays><EntityOrShip-EntiteOuNavire>Made Up</EntityOrShip-EntiteOuNavire><ShipIMONumber-NumeroOMIDuNavire>9999993</ShipIMONumber-NumeroOMIDuNavire><Schedule-Annexe>2</Schedule-Annexe><Item-NumeroDarticle>1</Item-NumeroDarticle><DateOfListing-DateDinscription>2021-01-01</DateOfListing-DateDinscription><Aliases-Alias>Delo Co., Ltd.</Aliases-Alias></record></data-set>"#;

const TRADE: &str = r#"{"search_performed_at":"x","total":2,"sources":[{"a":1}],"results":[{"id":"a1","source":"Test List","type":"Individual","name":"VORONIN, Dmitri","alt_names":["DIMA"],"programs":["TEST"],"addresses":[{"address":"1 Test Street","city":"Hamburg","country":"DE"}],"ids":[{"type":"Passport","number":"AB1234567","country":"RU"}],"dates_of_birth":["1971-04-02","1970 to 1972"],"nationalities":["RU"],"citizenships":null,"remarks":"Made up."},
{"id":"a2","source":"Test List","type":null,"name":"Made Up Trading, Ltd.","alt_names":null,"start_date":"2020-05-06"}]}"#;

pub const ALL: [(&str, &str); 8] = [
    ("treasury", TREASURY),
    ("treasury long", TREASURY_LONG),
    ("nations", NATIONS),
    ("kingdom", KINGDOM),
    ("union", UNION),
    ("swiss", SWISS),
    ("canada", CANADA),
    ("trade", TRADE),
];

fn read(text: &str) -> List {
    let list = List::read(text.as_bytes()).unwrap();
    assert_eq!(list.unknown, Vec::<String>::new());
    list
}

#[test]
fn the_same_person_in_every_list() {
    for (list, text) in ALL {
        let read = read(text);
        let who = &read.entries[0];
        assert_eq!(who.kind, Some(Kind::Person), "{list}");
        assert_eq!(who.names[0].text.to_lowercase(), "dmitri voronin", "{list}");
        assert_eq!(
            who.births[0],
            Birth::day("1971-04-02".parse().unwrap()),
            "{list}"
        );
        if list != "canada" {
            assert!(
                who.countries.contains(&"RU".to_owned()) || list == "treasury",
                "{list}: {:?}",
                who.countries
            );
            assert_eq!(
                (who.ids[0].kind, who.ids[0].value.as_str()),
                (IdKind::Passport, "AB1234567"),
                "{list}"
            );
        }
        if !["treasury", "trade"].contains(&list) {
            assert!(
                who.names.iter().any(|n| n.text == "Дмитрий Воронин"),
                "{list}: {:?}",
                who.names
            );
            assert_eq!(who.since, Some("2020-05-06".parse().unwrap()), "{list}");
        }
        if ["treasury", "nations", "union", "trade"].contains(&list) {
            assert_eq!(
                (who.births[1].from.year(), who.births[1].to.year()),
                (1970, 1972),
                "{list}"
            );
        }
    }
}

#[test]
fn what_only_some_lists_say() {
    let list = read(TREASURY);
    assert_eq!(
        (list.source, list.date),
        (Source::UsTreasury, Some("2026-12-18".parse().unwrap()))
    );
    let (who, ship) = (&list.entries[0], &list.entries[1]);
    assert!(who.names[1].weak && who.names[2].former && who.births[1].about);
    assert_eq!(
        (who.countries.as_slice(), who.addresses.as_slice()),
        (
            ["DE".to_owned()].as_slice(),
            ["1 Test Street, Hamburg, Germany".to_owned()].as_slice()
        )
    );
    assert_eq!(who.remarks, "Gender: Male\nTitle: Director & owner");
    assert_eq!(
        (ship.kind, ship.ids[0].kind, ship.countries[0].as_str()),
        (Some(Kind::Ship), IdKind::Imo, "PA")
    );

    let list = read(TREASURY_LONG);
    assert_eq!(
        (list.date, list.entries[0].programs.join("|")),
        (Some("2026-12-18".parse().unwrap()), "SDN List|TEST".into())
    );
    let list = read(NATIONS);
    assert!(list.entries[0].names[1].weak && list.entries[1].names[1].former);
    assert_eq!(
        (list.date, list.entries[0].id.as_str()),
        (Some("2026-12-23".parse().unwrap()), "TSi.001")
    );
    let list = read(KINGDOM);
    assert!(list.entries[0].names[1].weak);
    assert_eq!(
        (list.date, list.entries[0].births[1]),
        (
            Some("2026-12-22".parse().unwrap()),
            Birth::year(1970).unwrap()
        )
    );
}

#[test]
fn the_swiss_list_keeps_those_taken_off() {
    let list = read(SWISS);
    assert_eq!(
        list.entries
            .iter()
            .map(|e| e.id.as_str())
            .collect::<Vec<_>>(),
        ["100", "300"]
    );
    assert_eq!(
        list.entries[0].addresses,
        ["1 Test Street, Hamburg, Germany"]
    );
    assert_eq!(list.entries[0].countries, ["RU", "DE"]);
    assert_eq!(list.entries[1].ids[0].value, "9999993");
}

#[test]
fn names_in_one_line() {
    let list = read(CANADA);
    let names = |e: usize| {
        list.entries[e]
            .names
            .iter()
            .map(|n| n.text.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(0), ["Dmitri Voronin", "Дмитрий Воронин", "Dima"]);
    assert_eq!(names(1), ["Made Up", "Delo Co., Ltd."]);
    assert_eq!(
        (list.entries[0].births.len(), list.entries[1].kind),
        (2, Some(Kind::Ship))
    );
}

#[test]
fn a_company_keeps_its_comma() {
    let list = read(TRADE);
    assert_eq!(
        (list.entries[1].names[0].text.as_str(), list.entries[1].kind),
        ("Made Up Trading, Ltd.", None)
    );
}

#[test]
fn what_is_refused() {
    let error = |text: &str| List::read(text.as_bytes()).unwrap_err();
    for text in [
        "",
        "a,b,c",
        "<html></html>",
        "{}",
        "{\"a\":[1,2]}",
        "<!DOCTYPE a><sdnList/>",
    ] {
        assert_eq!(error(text), Error::UnknownFormat, "{text}");
    }
    assert_eq!(
        error(&TREASURY.replace("<Record_Count>2", "<Record_Count>3")),
        Error::Incomplete(3, 2)
    );
    assert_eq!(
        error(&TREASURY_LONG.replace("ProfileID=\"36\"", "ProfileID=\"37\"")).code(),
        "incomplete"
    );
    assert_eq!(error("<Designations></Designations>").code(), "incomplete");
    assert_eq!(
        error(&UNION.replace("</sanctionEntity>", "")).code(),
        "damaged"
    );
    assert_eq!(
        error(&UNION.replace("Made up.", "&evil;")).code(),
        "damaged"
    );
    assert_eq!(
        List::read(b"<sdnList>\xff</sdnList>"),
        Err(Error::Damaged(9))
    );
    assert_eq!(
        List::read(&vec![b' '; 600_000_001]),
        Err(Error::TooLarge("file"))
    );
}

#[test]
fn a_new_name_for_a_field_is_told() {
    let unknown = |text: String| List::read(text.as_bytes()).unwrap().unknown;
    assert_eq!(
        unknown(NATIONS.replace("INDIVIDUAL_DOCUMENT", "DOCUMENT")),
        ["DOCUMENT"]
    );
    assert_eq!(
        unknown(NATIONS.replace("INDIVIDUAL>", "PERSON>")),
        ["PERSON"]
    );
    assert_eq!(unknown(UNION.replace("function=", "duty=")), ["duty"]);
    assert_eq!(
        unknown(TRADE.replace("nationalities", "nations")),
        ["nations"]
    );
    assert_eq!(
        List::read(format!("{NATIONS} more").as_bytes())
            .unwrap_err()
            .code(),
        "damaged"
    );
}

#[test]
fn a_new_kind_of_thing_is_told() {
    let list = List::read(TREASURY.replace("Individual", "Robot").as_bytes()).unwrap();
    assert_eq!(
        (list.entries[0].kind, list.unknown),
        (None, vec!["Robot".to_owned()])
    );
}
