//! Typed builder inputs, typed `InvoiceData` / signed getters and typed party constructors.
mod common;

use fatoora_core::Timestamp;
use fatoora_core::invoice::{
    Address, Buyer, CountryCode, CurrencyCode, InvoiceBuilder, InvoiceData, InvoiceDate,
    InvoiceError, InvoiceField, InvoiceHash, InvoiceSubType, InvoiceTime, InvoiceType, InvoiceUuid,
    IssueTimestamp, LineItem, OriginalInvoiceRef, OtherId, Seller, ValidationKind, VatCategory,
    VatId,
};

const UUID: &str = "8e6000cf-1a98-4174-b3e7-b5d5954bc10d";
const HASH: &str =
    "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

fn address() -> Address {
    Address::new(
        CountryCode::parse("SAU").unwrap(),
        "Riyadh",
        "King Fahd",
        "1234",
        "12222",
    )
    .with_additional_number("5678")
    .with_district("Olaya")
}

fn seller() -> Seller {
    Seller::new(
        String::from("Acme Inc"),
        address(),
        VatId::parse("399999999900003").unwrap(),
        Some(OtherId::with_scheme("7003339333", "CRN")),
    )
}

fn line() -> LineItem {
    LineItem::new(
        "Item",
        "1".parse().unwrap(),
        "PCE",
        "100".parse().unwrap(),
        "15".parse().unwrap(),
        VatCategory::Standard,
    )
    .unwrap()
}

fn typed_builder() -> InvoiceBuilder {
    InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-1")
        .uuid(InvoiceUuid::parse(UUID).unwrap())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency(CurrencyCode::parse("sar").unwrap())
        .previous_invoice_hash(InvoiceHash::parse(HASH).unwrap())
        .invoice_counter(1)
        .seller(seller())
        .payment_means(fatoora_core::invoice::PaymentMeans::new("10"))
        .line_item(line())
}

#[test]
fn typed_builder_inputs_flow_to_typed_getters() {
    let invoice = typed_builder().build().unwrap();
    let data = invoice.data();
    assert_eq!(data.uuid(), &InvoiceUuid::parse(UUID).unwrap());
    assert_eq!(
        data.issue_datetime(),
        &IssueTimestamp::parse("2024-01-01T12:30:00Z").unwrap()
    );
    assert_eq!(data.currency().as_str(), "SAR");
    assert_eq!(
        data.previous_invoice_hash(),
        &InvoiceHash::parse(HASH).unwrap()
    );
    let date: InvoiceDate = data.issue_date();
    let time: InvoiceTime = data.issue_time();
    assert_eq!(date, InvoiceDate::parse("2024-01-01").unwrap());
    assert_eq!(time, InvoiceTime::parse("12:30:00Z").unwrap());

    let xml = invoice.to_xml().unwrap();
    assert!(xml.contains(&format!("<cbc:UUID>{UUID}</cbc:UUID>")));
    assert!(xml.contains("<cbc:IssueDate>2024-01-01</cbc:IssueDate>"));
    assert!(xml.contains("<cbc:IssueTime>12:30:00Z</cbc:IssueTime>"));
    assert!(xml.contains(HASH));
}

#[test]
fn imported_ast_issue_time_keeps_its_representation() {
    let xml = common::dummy_finalized_invoice()
        .to_xml()
        .unwrap()
        .replace("12:30:00Z", "15:30:00");
    let parsed = fatoora_core::invoice::FinalizedInvoice::from_xml(&xml).unwrap();
    assert_eq!(parsed.data().issue_time().as_str(), "15:30:00");
    assert_eq!(parsed.data().issue_date().as_str(), "2024-01-01");
    assert_eq!(
        parsed.data().issue_datetime().timestamp().to_utc_string(),
        "2024-01-01T12:30:00Z"
    );
}

#[test]
fn builder_reports_unset_typed_fields_as_missing() {
    let err = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-1")
        .invoice_counter(1)
        .seller(seller())
        .line_item(line())
        .build()
        .unwrap_err();
    let InvoiceError::Validation(validation) = err else {
        panic!("expected validation error");
    };
    for field in [
        InvoiceField::Uuid,
        InvoiceField::IssueDateTime,
        InvoiceField::Currency,
        InvoiceField::PreviousInvoiceHash,
    ] {
        assert!(
            validation
                .issues()
                .iter()
                .any(|issue| issue.field() == field && issue.kind() == ValidationKind::Missing),
            "{field:?}"
        );
    }
}

#[test]
fn invoice_time_parses_through_every_conversion() {
    assert_eq!(
        InvoiceTime::parse(" 09:05:00 ").unwrap().as_str(),
        "09:05:00"
    );
    assert_eq!(
        "09:05:00Z".parse::<InvoiceTime>().unwrap().as_str(),
        "09:05:00Z"
    );
    assert_eq!(
        InvoiceTime::try_from("24:00:00").unwrap().as_str(),
        "24:00:00"
    );
    let owned = InvoiceTime::try_from(String::from("23:59:59")).unwrap();
    assert_eq!(AsRef::<str>::as_ref(&owned), "23:59:59");
    assert_eq!(owned.to_string(), "23:59:59");
    for invalid in ["", "9:05:00", "25:00:00", "12:30", "12:30:00+03:00", "noon"] {
        assert!(
            matches!(
                InvoiceTime::try_from(invalid),
                Err(InvoiceError::InvalidTimestamp(_))
            ),
            "{invalid:?}"
        );
    }
}

#[test]
fn typed_newtypes_reject_invalid_input() {
    assert!(matches!(
        IssueTimestamp::try_from("2024-01-01T12:30"),
        Err(InvoiceError::InvalidTimestamp(_))
    ));
    assert!(matches!(
        "2024-13-01T00:00:00Z".parse::<IssueTimestamp>(),
        Err(InvoiceError::InvalidTimestamp(_))
    ));
    assert!(matches!(
        CurrencyCode::try_from("RIYAL"),
        Err(InvoiceError::InvalidCurrencyCode(_))
    ));
    assert!(matches!(
        InvoiceDate::try_from("2024-02-30"),
        Err(InvoiceError::InvalidIssueDate(_))
    ));
    assert!(matches!(
        VatId::try_from(" "),
        Err(InvoiceError::InvalidVatFormat)
    ));
    assert!(InvoiceUuid::try_from("").is_err());
    assert!(InvoiceHash::try_from(" ").is_err());
}

#[test]
fn original_invoice_ref_takes_typed_uuid_and_date() {
    let reference = OriginalInvoiceRef::new("INV-ORIG")
        .with_uuid(InvoiceUuid::parse(UUID).unwrap())
        .with_issue_date(InvoiceDate::try_from("2024-01-15").unwrap());
    assert_eq!(reference.uuid().map(InvoiceUuid::as_str), Some(UUID));
    assert_eq!(
        reference.issue_date().map(InvoiceDate::as_str),
        Some("2024-01-15")
    );
    assert!(OriginalInvoiceRef::new("INV-ORIG").uuid().is_none());
}

#[test]
fn party_constructors_take_typed_vat_ids() {
    let seller = seller();
    assert_eq!(seller.name(), "Acme Inc");
    assert_eq!(seller.vat_id().map(VatId::as_str), Some("399999999900003"));

    let buyer = Buyer::new(
        "Blue Desert",
        None,
        Some(VatId::parse("310122393500003").unwrap()),
        None,
    );
    assert_eq!(buyer.name(), "Blue Desert");
    assert!(buyer.address().is_none());
    assert_eq!(buyer.vat_id().map(VatId::as_str), Some("310122393500003"));

    let anonymous = Buyer::new(
        String::from("Walk-in"),
        address(),
        None,
        Some(OtherId::with_scheme("1234567890", "NAT")),
    );
    assert!(anonymous.vat_id().is_none());
    assert_eq!(anonymous.identifiers().len(), 1);
}

#[test]
fn signed_getters_return_typed_values() {
    let signed = common::dummy_finalized_invoice()
        .sign(&common::fixture_signer())
        .unwrap();
    assert_eq!(signed.uuid(), &InvoiceUuid::parse(UUID).unwrap());
    let hash: &InvoiceHash = signed.invoice_hash();
    assert_eq!(hash, &signed.compute_invoice_hash().unwrap());
    assert_eq!(signed.signed_properties().invoice_hash(), hash);

    let signing_time: Timestamp = signed.signed_properties().signing_time();
    // The XAdES element has the zone-less form.
    let stated = signing_time.to_utc_string();
    let stated = stated.strip_suffix('Z').unwrap();
    assert!(
        signed
            .xml()
            .contains(&format!("<xades:SigningTime>{stated}</xades:SigningTime>"))
    );

    let parsed = fatoora_core::invoice::SignedInvoice::from_xml(signed.xml()).unwrap();
    assert_eq!(parsed.signed_properties().signing_time(), signing_time);
    assert_eq!(parsed.invoice_hash(), hash);
}

#[test]
fn riyadh_issue_time_keeps_the_local_date_through_xml_and_import() {
    for (issued_at, date, time, utc) in [
        (
            "2026-03-01T00:30:00",
            "2026-03-01",
            "00:30:00",
            "2026-02-28T21:30:00Z",
        ),
        (
            "2026-03-01T02:59:59",
            "2026-03-01",
            "02:59:59",
            "2026-02-28T23:59:59Z",
        ),
        (
            "2026-03-01T03:00:00",
            "2026-03-01",
            "03:00:00",
            "2026-03-01T00:00:00Z",
        ),
        (
            "2026-01-01T01:30:00",
            "2026-01-01",
            "01:30:00",
            "2025-12-31T22:30:00Z",
        ),
        (
            "2026-02-28T21:30:00Z",
            "2026-02-28",
            "21:30:00Z",
            "2026-02-28T21:30:00Z",
        ),
    ] {
        let invoice = typed_builder()
            .issue_datetime(issued_at.parse().unwrap())
            .build()
            .unwrap();
        let xml = invoice.to_xml().unwrap();
        assert!(xml.contains(&format!("<cbc:IssueDate>{date}</cbc:IssueDate>")));
        assert!(xml.contains(&format!("<cbc:IssueTime>{time}</cbc:IssueTime>")));
        let parsed = fatoora_core::invoice::FinalizedInvoice::from_xml(&xml).unwrap();
        for data in [invoice.data(), parsed.data()] {
            assert_eq!(data.issue_date().as_str(), date);
            assert_eq!(data.issue_time().as_str(), time);
            assert_eq!(data.issue_datetime().timestamp().to_utc_string(), utc);
            assert_eq!(data.issue_datetime(), &issued_at.parse().unwrap());
        }
    }
}

/// An invoice from XML gives the builder the date and time that it states, also for 24:00:00,
/// which `issue_datetime` does not take as text.
#[test]
fn the_issue_time_of_an_invoice_builds_another_with_the_same_date() {
    let xml = typed_builder()
        .issue_datetime("2026-03-01T00:30:00".parse().unwrap())
        .build()
        .unwrap()
        .to_xml()
        .unwrap();
    for (date, time, text) in [
        ("2026-03-01", "00:30:00", "2026-03-01T00:30:00+03:00"),
        ("2026-02-28", "21:30:00Z", "2026-02-28T21:30:00Z"),
        ("2026-02-28", "24:00:00", "2026-03-01T00:00:00+03:00"),
        ("2026-02-28", "24:00:00Z", "2026-03-01T00:00:00Z"),
    ] {
        let xml = xml
            .replace(
                "<cbc:IssueDate>2026-03-01<",
                &format!("<cbc:IssueDate>{date}<"),
            )
            .replace(
                "<cbc:IssueTime>00:30:00<",
                &format!("<cbc:IssueTime>{time}<"),
            );
        let parsed = fatoora_core::invoice::FinalizedInvoice::from_xml(&xml).unwrap();
        let issued = parsed.data().issue_datetime();
        assert_eq!(issued.to_string(), text);
        let same_moment: IssueTimestamp = text.parse().unwrap();
        assert_eq!(same_moment.timestamp(), issued.timestamp());
        assert_eq!(&same_moment == issued, !time.starts_with("24"));

        let copy = typed_builder()
            .issue_datetime(issued.clone())
            .build()
            .unwrap();
        assert_eq!(copy.data().issue_date().as_str(), date);
        assert_eq!(copy.data().issue_time().as_str(), time);

        let json = serde_json::to_string(parsed.data()).unwrap();
        let stored: InvoiceData = serde_json::from_str(&json).unwrap();
        assert_eq!(stored.issue_datetime(), issued);
        assert_eq!(serde_json::to_string(&stored).unwrap(), json);
    }
}

#[test]
fn the_last_issue_time_set_wins() {
    let utc = IssueTimestamp::parse("2024-01-01T12:30:00Z").unwrap();
    let riyadh = IssueTimestamp::parse("2024-01-01T00:30:00").unwrap();
    let invoice = typed_builder()
        .issue_datetime(riyadh)
        .issue_datetime(utc)
        .build()
        .unwrap();
    assert_eq!(invoice.data().issue_time().as_str(), "12:30:00Z");
}

#[test]
fn issue_timestamp_accepts_riyadh_time_and_utc_only() {
    let riyadh = IssueTimestamp::parse(" 2026-03-01T00:30:00 ").unwrap();
    assert_eq!(riyadh.timestamp().to_utc_string(), "2026-02-28T21:30:00Z");
    assert_eq!(
        IssueTimestamp::try_from("2026-03-01T00:30:00").unwrap(),
        riyadh
    );
    assert_eq!(
        IssueTimestamp::try_from(String::from("2026-03-01T00:30:00")).unwrap(),
        riyadh
    );
    assert_eq!(
        IssueTimestamp::parse("2026-03-01T00:30:00+03:00").unwrap(),
        riyadh
    );
    // The same moment, but the invoice states another clock.
    assert_ne!(
        IssueTimestamp::parse("2026-02-28T21:30:00Z").unwrap(),
        riyadh
    );
    for invalid in [
        "2026-03-01T00:30:00+02:00",
        "2026-03-01T00:30:00+03:00Z",
        "2026-03-01T00:30:00Z+03:00",
        "2026-03-01T00:30:00.5",
        "2026-03-01 00:30:00",
        "2026-03-01t00:30:00Z",
        "2026-3-1T00:30:00",
        "2026-03-01T00:30:60",
        "2026-03-01T24:00:00",
        "2026-03-01T00:30Z",
        "2026-02-30T00:30:00",
        "2026-02-30T00:30:00Z",
        // In UTC this is in the year before 0.
        "0000-01-01T02:59:59",
        "٢٠٢٦-٠١",
        "2026-03-01",
        "",
    ] {
        assert!(
            matches!(
                IssueTimestamp::parse(invalid),
                Err(InvoiceError::InvalidTimestamp(value)) if value == invalid
            ),
            "{invalid}"
        );
    }
}

#[test]
fn owned_and_borrowed_conversions_follow_the_domain_parser() {
    macro_rules! check {
        ($ty:ty, $input:expr) => {
            for input in [$input, ""] {
                let expected = <$ty>::parse(input).map_err(|e| e.to_string());
                assert_eq!(input.parse::<$ty>().map_err(|e| e.to_string()), expected);
                assert_eq!(<$ty>::try_from(input).map_err(|e| e.to_string()), expected);
                assert_eq!(
                    <$ty>::try_from(input.to_owned()).map_err(|e| e.to_string()),
                    expected
                );
            }
        };
    }
    check!(CountryCode, "sau");
    check!(CurrencyCode, "sar");
    check!(InvoiceDate, "2024-02-29");
    check!(InvoiceTime, " 12:00:00Z ");
    check!(IssueTimestamp, "2024-02-29T12:00:00Z");
    check!(InvoiceUuid, UUID);
    check!(InvoiceHash, HASH);
    check!(VatId, "399999999900003");
}
