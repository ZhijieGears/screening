//! Every name of an element and, with `@`, of an attribute in the lists of December 2026. Another one is told.

#[rustfmt::skip]
pub(super) const TREASURY: &[&str] = &[
    "Publish_Date", "Record_Count", "address", "address1", "address2", "address3", "addressList", "aka", "akaList",
    "callSign", "category", "citizenship", "citizenshipList", "city", "country", "dateOfBirth", "dateOfBirthItem",
    "dateOfBirthList", "expirationDate", "firstName", "grossRegisteredTonnage", "id", "idCountry", "idList",
    "idNumber", "idType", "issueDate", "lastName", "mainEntry", "nationality", "nationalityList", "placeOfBirth",
    "placeOfBirthItem", "placeOfBirthList", "postalCode", "program", "programList", "publshInformation", "remarks",
    "sdnEntry", "sdnList", "sdnType", "stateOrProvince", "title", "tonnage", "type", "uid", "vesselFlag",
    "vesselInfo", "vesselOwner", "vesselType",
];

#[rustfmt::skip]
pub(super) const TREASURY_LONG: &[&str] = &[
    "@Acronym", "@AliasTypeID", "@Approximate", "@AreaCodeID", "@AreaCodeTypeID", "@CalendarTypeID", "@CountryID",
    "@CountryRelevanceID", "@DayFixed", "@DecisionMakingBodyID", "@Description", "@DetailReferenceID",
    "@DetailTypeID", "@DocNameStatusID", "@DocumentedNameID", "@EntryEventTypeID", "@False", "@FeatureTypeGroupID",
    "@FeatureTypeID", "@FeatureVersionID", "@FixedRef", "@Former", "@From-ProfileID", "@ID", "@IDRegDocDateTypeID",
    "@IDRegDocTypeID", "@IDRegDocumentID", "@ISO2", "@IdentityFeatureLinkTypeID", "@IdentityID",
    "@IssuedBy-CountryID", "@IssuedIn-LocationID", "@LegalBasisID", "@LegalBasisShortRef", "@LegalBasisTypeID",
    "@ListID", "@LocPartTypeID", "@LocPartValueStatusID", "@LocPartValueTypeID", "@LocationID", "@LowQuality",
    "@MonthFixed", "@NamePartGroupID", "@NamePartTypeID", "@Notional", "@OrganisationID", "@PartySubTypeID",
    "@PartyTypeID", "@Primary", "@ProfileID", "@RelationQualityID", "@RelationTypeID", "@ReliabilityID",
    "@SanctionsEntryID", "@SanctionsProgramID", "@SanctionsTypeID", "@ScriptCode", "@ScriptID", "@ScriptStatusID",
    "@SubsidiaryBodyID", "@Symmetrical", "@To-ProfileID", "@ValidityID", "@Version", "@YearFixed", "@schemaLocation",
    "Alias", "AliasType", "AliasTypeValues", "AreaCode", "AreaCodeType", "AreaCodeTypeValues", "AreaCodeValues",
    "CalendarType", "CalendarTypeValues", "Comment", "Country", "CountryRelevance", "CountryRelevanceValues",
    "CountryValues", "Date", "DateOfIssue", "DatePeriod", "Day", "DecisionMakingBody", "DecisionMakingBodyValues",
    "DetailReference", "DetailReferenceValues", "DetailType", "DetailTypeValues", "DistinctParties", "DistinctParty",
    "DocNameStatus", "DocNameStatusValues", "DocumentDate", "DocumentedName", "DocumentedNamePart",
    "DocumentedNameReference", "End", "EntryEvent", "EntryEventType", "EntryEventTypeValues", "EntryLinkTypeValues",
    "ExRefTypeValues", "Feature", "FeatureType", "FeatureTypeGroup", "FeatureTypeGroupValues", "FeatureTypeValues",
    "FeatureVersion", "FeatureVersionReference", "From", "IDRegDocDateType", "IDRegDocDateTypeValues",
    "IDRegDocType", "IDRegDocTypeValues", "IDRegDocument", "IDRegDocumentReference", "IDRegDocuments",
    "IDRegistrationNo", "Identity", "IdentityFeatureLinkType", "IdentityFeatureLinkTypeValues", "IdentityReference",
    "IssuingAuthority", "LegalBasis", "LegalBasisType", "LegalBasisTypeValues", "LegalBasisValues", "List",
    "ListValues", "LocPartType", "LocPartTypeValues", "LocPartValueStatus", "LocPartValueStatusValues",
    "LocPartValueType", "LocPartValueTypeValues", "Location", "LocationAreaCode", "LocationCountry", "LocationPart",
    "LocationPartValue", "Locations", "MasterNamePartGroup", "Month", "NamePartGroup", "NamePartGroups",
    "NamePartType", "NamePartTypeValues", "NamePartValue", "Organisation", "OrganisationValues", "PartySubType",
    "PartySubTypeValues", "PartyType", "PartyTypeValues", "Profile", "ProfileRelationship", "ProfileRelationships",
    "ReferenceValueSets", "RelationQuality", "RelationQualityValues", "RelationType", "RelationTypeValues",
    "Reliability", "ReliabilityValues", "Sanctions", "SanctionsEntries", "SanctionsEntry", "SanctionsEntryLinks",
    "SanctionsMeasure", "SanctionsProgram", "SanctionsProgramValues", "SanctionsType", "SanctionsTypeValues",
    "Script", "ScriptStatus", "ScriptStatusValues", "ScriptValues", "Start", "SubsidiaryBody",
    "SubsidiaryBodyValues", "SupInfoTypeValues", "TargetTypeValues", "To", "Validity", "ValidityValues", "Value",
    "VersionDetail", "VersionLocation", "Year",
];

#[rustfmt::skip]
pub(super) const NATIONS: &[&str] = &[
    "@dateGenerated", "@noNamespaceSchemaLocation", "ALIAS_NAME", "CITY", "CITY_OF_BIRTH", "CITY_OF_ISSUE",
    "COMMENTS1", "CONSOLIDATED_LIST", "COUNTRY", "COUNTRY_OF_BIRTH", "COUNTRY_OF_ISSUE", "DATAID", "DATE",
    "DATE_OF_BIRTH", "DATE_OF_EXPIRY", "DATE_OF_ISSUE", "DESIGNATION", "ENTITIES", "ENTITY", "ENTITY_ADDRESS",
    "ENTITY_ALIAS", "FIRST_NAME", "FOURTH_NAME", "FROM_YEAR", "GENDER", "HAS_INTERPOL_LINK", "INDIVIDUAL",
    "INDIVIDUALS", "INDIVIDUAL_ADDRESS", "INDIVIDUAL_ALIAS", "INDIVIDUAL_DATE_OF_BIRTH", "INDIVIDUAL_DOCUMENT",
    "INDIVIDUAL_PLACE_OF_BIRTH", "INTERPOL_LINK", "ISSUING_COUNTRY", "LAST_DAY_UPDATED", "LAST_REVIEWED_ON",
    "LISTED_ON", "LIST_TYPE", "NAME_ORIGINAL_SCRIPT", "NATIONALITY", "NOTE", "NUMBER", "QUALITY", "REFERENCE_NUMBER",
    "SECOND_NAME", "SORT_KEY", "SORT_KEY_LAST_MOD", "STATE_PROVINCE", "STREET", "THIRD_NAME", "TITLE", "TO_YEAR",
    "TYPE_OF_DATE", "TYPE_OF_DOCUMENT", "TYPE_OF_DOCUMENT2", "UN_LIST_TYPE", "VALUE", "VERSIONNUM", "YEAR",
    "ZIP_CODE",
];

#[rustfmt::skip]
pub(super) const KINGDOM: &[&str] = &[
    "Address", "AddressCountry", "AddressLine1", "AddressLine2", "AddressLine3", "AddressLine4", "AddressLine5",
    "AddressLine6", "AddressPostalCode", "Addresses", "AliasStrength", "ArmsEmbargo", "AssetFreeze", "BirthDetails",
    "BusinessRegistrationNumber", "BusinessRegistrationNumbers", "CharteringOfShips",
    "ClosureOfRepresentativeOffices", "CountryOfBirth", "CrewServicingOfShipsAndAircraft",
    "CurrentBelievedFlagOfShip", "CurrentBelievedFlagOfShips", "CurrentOwnerOperator", "CurrentOwnerOperators",
    "DOB", "DOBs", "DateDesignated", "DateGenerated", "Deflag", "Designation", "DesignationSource", "Designations",
    "DirectorDisqualificationSanction", "EmailAddress", "EmailAddresses", "Entity", "EntityDetails", "Gender",
    "Genders", "IMONumber", "IMONumbers", "Individual", "IndividualDetails", "IndividualEntityShip", "LastUpdated",
    "LengthOfShip", "LengthOfShipDetails", "Location", "Name", "Name1", "Name2", "Name3", "Name4", "Name5", "Name6",
    "NameNonLatinScript", "NameType", "Names", "NationalIdentifier", "NationalIdentifierAdditionalInformation",
    "NationalIdentifierDetails", "NationalIdentifierNumber", "Nationalities", "Nationality", "NonLatinName",
    "NonLatinNames", "NonLatinScriptLanguage", "NonLatinScriptType", "OFSIGroupID", "OtherInformation",
    "ParentCompanies", "ParentCompany", "Passport", "PassportAdditionalInformation", "PassportDetails",
    "PassportNumber", "PhoneNumber", "PhoneNumbers", "Position", "Positions", "PreventionOfBusinessArrangements",
    "PreventionOfCharteringOfShips", "PreventionOfCharteringOfShipsAndAircraft", "PreviousFlag", "PreviousFlags",
    "PreviousOwnerOperator", "PreviousOwnerOperators", "ProhibitionOfPortEntry", "RegimeName", "SanctionsImposed",
    "SanctionsImposedIndicators", "Ship", "ShipDetails", "Subsidiaries", "Subsidiary", "TargetedArmsEmbargo",
    "TechnicalAssistanceRelatedToAircraft", "Title", "Titles", "TonnageOfShip", "TonnageOfShipDetails",
    "TownOfBirth", "TravelBan", "TrustServicesSanctions", "TypeOfEntities", "TypeOfEntity", "TypeOfShip",
    "TypeOfShipDetails", "UKStatementofReasons", "UNReferenceNumber", "UniqueID", "Website", "Websites", "YearBuilt",
    "YearsBuilt",
];

#[rustfmt::skip]
pub(super) const UNION: &[&str] = &[
    "@asAtListingTime", "@birthdate", "@calendarType", "@circa", "@city", "@classificationCode", "@code",
    "@countryDescription", "@countryIso2Code", "@dayOfMonth", "@designationDate", "@designationDetails",
    "@diplomatic", "@entryIntoForceDate", "@euReferenceNumber", "@firstName", "@function", "@gender",
    "@generationDate", "@globalFileId", "@identificationTypeCode", "@identificationTypeDescription", "@issueDate",
    "@issuedBy", "@key", "@knownExpired", "@knownFalse", "@lastName", "@latinNumber", "@logicalId", "@middleName",
    "@monthOfYear", "@nameLanguage", "@nameOnDocument", "@number", "@numberTitle", "@organisationType", "@place",
    "@poBox", "@programme", "@publicationDate", "@publicationUrl", "@region", "@regulationLanguage",
    "@regulationType", "@reportedLost", "@revokedByIssuer", "@street", "@strong", "@title", "@unitedNationId",
    "@validFrom", "@validTo", "@value", "@wholeName", "@year", "@yearRangeFrom", "@yearRangeTo", "@zipCode",
    "address", "birthdate", "citizenship", "contactInfo", "export", "identification", "nameAlias", "publicationUrl",
    "regulation", "regulationSummary", "remark", "sanctionEntity", "subjectType",
];

#[rustfmt::skip]
pub(super) const SWISS: &[&str] = &[
    "@calendar", "@code", "@current", "@date", "@day", "@document-type", "@effective-date", "@enactment-date",
    "@iso-code", "@lang", "@list-type", "@main", "@modification-type", "@month", "@name-part-type", "@name-type",
    "@object-type", "@order", "@place-id", "@predecessor-version-date", "@publication-date", "@quality",
    "@relation-type", "@script", "@sex", "@spelling-variant-type", "@ssid", "@target-id", "@variant-type",
    "@version-date", "@year", "added", "address", "address-details", "area", "area-variant", "c-o", "country",
    "date-of-issue", "day-month-year", "entity", "expiry-date", "foreign-identifier", "identification-document",
    "identity", "individual", "issuer", "justification", "location", "location-variant", "modification", "name",
    "name-part", "nationality", "number", "object", "origin", "other-information", "p-o-box", "place",
    "place-of-birth", "place-of-issue", "program-key", "program-name", "relation", "remark", "removed",
    "sanctions-program", "sanctions-set", "sanctions-set-id", "spelling-variant", "swiss-sanctions-list", "target",
    "value", "zip-code",
];

#[rustfmt::skip]
pub(super) const CANADA: &[&str] = &[
    "Aliases-Alias", "Country-Pays", "DateOfBirthOrShipBuildDate-DateDeNaissanceOuDateDeConstructionDuNavire",
    "DateOfListing-DateDinscription", "EntityOrShip-EntiteOuNavire", "GivenName-Prenom", "Item-NumeroDarticle",
    "LastName-NomDeFamille", "Schedule-Annexe", "ShipIMONumber-NumeroOMIDuNavire",
    "TitleOrShipType-TitreOuTypeDeNavire", "data-set", "record",
];

#[rustfmt::skip]
pub(super) const TRADE: &[&str] = &[
    "addresses", "alt_names", "call_sign", "citizenships", "country", "dates_of_birth", "end_date", "entity_number",
    "federal_register_notice", "gross_registered_tonnage", "gross_tonnage", "id", "ids", "license_policy",
    "license_requirement", "name", "nationalities", "places_of_birth", "programs", "remarks", "source",
    "source_information_url", "source_list_url", "standard_order", "start_date", "title", "type", "vessel_flag",
    "vessel_owner", "vessel_type",
];
