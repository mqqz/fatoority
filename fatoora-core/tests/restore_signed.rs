//! Every invoice that `build` returns can be written, and reading its XML gives an equal invoice,
//! before signing and after it. Text and numbers that make this impossible are refused by `build`.
mod common;
use base64ct::{Base64, Encoding};
use fatoora_core::invoice::xml::{InvoiceXmlError, XmlFormat, XmlLimit};
use fatoora_core::invoice::{InvoiceField as F, ValidationKind as K, *};
use fatoora_core::{Decimal, Timestamp};
use proptest::prelude::*;
use std::collections::BTreeMap;

/// Text that can be blank: ZATCA's rules decide about it, not the builder.
const FREE_TEXT: &[&str] = &[
    "note",
    "note_language",
    "billing_type",
    "seller_street",
    "seller_building",
    "seller_city",
    "seller_postal",
    "seller_additional_street",
    "seller_additional_number",
    "seller_district",
    "seller_province",
    "buyer_name",
    "buyer_street",
    "buyer_building",
    "buyer_city",
    "buyer_postal",
    "buyer_additional_street",
    "buyer_additional_number",
    "buyer_district",
    "buyer_province",
    "payment_note",
    "payment_instruction",
    "account_id",
    "account_terms",
    "allowance_reason",
    "allowance_code",
    "allowance_exemption",
    "allowance_exemption_code",
    "group_exemption",
    "group_exemption_code",
    "line_exemption",
    "line_exemption_code",
    "line_reason",
    "line_reason_code",
    "reference_type",
    "subtotal_exemption",
    "subtotal_exemption_code",
];
/// Text that `build` refuses if it is blank.
const NOT_BLANK: &[&str] = &[
    "id",
    "uuid",
    "previous_hash",
    "purchase_order",
    "contract",
    "billing_id",
    "billing_uuid",
    "seller_name",
    "seller_vat",
    "seller_id",
    "seller_scheme",
    "buyer_vat",
    "buyer_id",
    "buyer_scheme",
    "payment_code",
    "line_id",
    "line_name",
    "line_unit",
    "line_base_unit",
    "item_seller_id",
    "item_buyer_id",
    "item_standard_id",
    "item_scheme",
    "reference_id",
    "reference_uuid",
    "advance_name",
    "advance_id",
];

fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}
fn cents(value: i64) -> Decimal {
    d(&format!("{}.{:02}", value / 100, value % 100))
}

/// The text of some fields. The others have a plain value.
#[derive(Clone, Debug, Default)]
struct Texts(BTreeMap<&'static str, String>);
impl Texts {
    fn get(&self, field: &str, default: &str) -> String {
        assert!(
            FREE_TEXT.contains(&field) || NOT_BLANK.contains(&field),
            "{field}"
        );
        self.0.get(field).cloned().unwrap_or(default.into())
    }
    fn exemption(&self, field: &str) -> TaxExemption {
        TaxExemption::default()
            .with_reason(self.get(field, "Export"))
            .with_reason_code(self.get(&format!("{field}_code"), "VATEX-SA-32"))
    }
    fn id(&self, value: &str, scheme: &str) -> OtherId {
        OtherId::with_scheme(self.get(value, "1010010000"), self.get(scheme, "CRN"))
    }
    fn address(&self, party: &str) -> Address {
        let get = |part: &str, default: &str| self.get(&format!("{party}_{part}"), default);
        Address::new(
            "SA".parse().unwrap(),
            get("city", "Riyadh"),
            get("street", "King Fahd"),
            get("building", "1234"),
            get("postal", "12222"),
        )
        .with_additional_street(get("additional_street", "Branch"))
        .with_additional_number(get("additional_number", "5678"))
        .with_district(get("district", "Olaya"))
        .with_province(get("province", "Riyadh"))
    }
}

/// The numbers and optional parts of an invoice.
#[derive(Clone, Debug)]
struct Shape {
    kind: InvoiceType,
    buyer: bool,
    /// Category and rate, price in cents.
    sales: Vec<(usize, i64)>,
    /// Paid amounts before VAT, in cents.
    advances: Vec<(usize, i64)>,
    /// Allowance and charge, in cents.
    adjustments: Option<(i64, i64)>,
    /// Category and rate of the allowance and charge.
    adjusted: usize,
    /// Whether they are a percentage of the amounts above.
    percent: bool,
    /// Whether the VAT breakdown is supplied.
    supplied: bool,
    /// Leaves out what is optional: reasons, the rate without VAT, and all of a second payment.
    bare: bool,
    /// VAT in another tax currency, in cents.
    tax_currency: Option<i64>,
    flags: u8,
    /// Whether the lines state their amount with VAT.
    gross: bool,
    /// Quantity and price of a line, which can be too large to calculate with.
    extreme: Option<(Decimal, Decimal)>,
    time: &'static str,
}
const VAT: [(VatCategory, i64); 5] = [
    (VatCategory::Standard, 15),
    (VatCategory::Standard, 5),
    (VatCategory::Zero, 0),
    (VatCategory::Exempt, 0),
    (VatCategory::OutOfScope, 0),
];
fn kinds() -> impl Iterator<Item = InvoiceType> {
    [InvoiceSubType::Standard, InvoiceSubType::Simplified]
        .into_iter()
        .flat_map(|subtype| {
            [
                InvoiceType::Tax(subtype),
                InvoiceType::Prepayment(subtype),
                InvoiceType::CreditNote(subtype),
                InvoiceType::DebitNote(subtype),
            ]
        })
}
/// Everything that an invoice can have.
fn full(kind: InvoiceType) -> Shape {
    Shape {
        kind,
        buyer: true,
        sales: (0..VAT.len()).map(|vat| (vat, 333)).collect(),
        advances: vec![(0, 2_000), (4, 100)],
        adjustments: Some((101, 250)),
        adjusted: 2,
        percent: false,
        supplied: false,
        bare: false,
        tax_currency: Some(40),
        flags: 0b11111,
        gross: true,
        extreme: None,
        time: "2024-01-01T00:30:00",
    }
}

fn detailed_line(t: &Texts) -> Result<LineItem, InvoiceError> {
    let item_id = |field| t.id(field, "item_scheme");
    LineItem::builder()
        .item_name(t.get("line_name", "Pen"))
        .id(t.get("line_id", "1"))
        .invoiced_quantity(d("3"))
        .invoiced_quantity_unit_code(t.get("line_unit", "PCE"))
        .item_net_price(d("3.3333"))
        .item_price_discount(d("0.5"))
        .item_price_base_quantity(d("2"))
        .item_price_base_quantity_unit_code(t.get("line_base_unit", "PCE"))
        .vat_category(VatCategory::Zero)
        .vat_rate(d("0"))
        .exemption(t.exemption("line_exemption"))
        .charge(
            Adjustment::percent_of(d("100"), d("12.5"))
                .with_reason(t.get("line_reason", "Box"))
                .with_reason_code(t.get("line_reason_code", "ABL")),
        )
        .item_seller_identifier(item_id("item_seller_id"))
        .item_buyer_identifier(item_id("item_buyer_id"))
        .item_standard_identifier(item_id("item_standard_id"))
        .document_reference(
            OriginalInvoiceRef::new(t.get("reference_id", "DN-1"))
                .with_uuid(t.get("reference_uuid", "uuid-1").parse()?)
                .with_document_type_code(t.get("reference_type", "130")),
        )
        .build()
}

fn build(shape: &Shape, t: &Texts) -> Result<FinalizedInvoice, InvoiceError> {
    let mut builder = InvoiceBuilder::new(shape.kind)
        .id(t.get("id", "INV-1"))
        .uuid(
            t.get("uuid", "8e6000cf-1a98-4174-b3e7-b5d5954bc10d")
                .parse()?,
        )
        .issue_datetime(shape.time.parse()?)
        .flags(InvoiceFlags::from_bits(shape.flags).unwrap())
        .currency("SAR".parse()?)
        .previous_invoice_hash(t.get("previous_hash", "aGFzaA==").parse()?)
        .invoice_counter(1)
        .seller(Seller::new(
            t.get("seller_name", "Acme"),
            t.address("seller"),
            t.get("seller_vat", "399999999900003").parse()?,
            Some(t.id("seller_id", "seller_scheme")),
        ))
        .note(InvoiceNote::new(
            t.get("note_language", "ar"),
            t.get("note", "Note"),
        ))
        .purchase_order_id(t.get("purchase_order", "PO-1"))
        .contract_id(t.get("contract", "C-1"))
        .billing_reference(
            OriginalInvoiceRef::new(t.get("billing_id", "INV-0"))
                .with_uuid(t.get("billing_uuid", "uuid-0").parse()?)
                .with_document_type_code(t.get("billing_type", "388")),
        )
        .delivery(Delivery::default().with_actual_date("2024-01-01".parse()?))
        .payment_means(
            PaymentMeans::new(t.get("payment_code", "42"))
                .with_instruction_note(t.get("payment_note", "Transfer"))
                .with_payee_financial_account(
                    PaymentAccount::default()
                        .with_payment_account_identifier(t.get("account_id", "SA00"))
                        .with_payment_terms(t.get("account_terms", "30 days")),
                ),
        )
        .payment_instruction(t.get("payment_instruction", "Returned"))
        .tax_exemption(VatCategory::Zero, d("0"), t.exemption("group_exemption"))
        .line_item(detailed_line(t)?);
    if shape.buyer {
        builder = builder.buyer(Buyer::new(
            t.get("buyer_name", "Buyer"),
            Some(t.address("buyer")),
            Some(t.get("buyer_vat", "399999999800003").parse()?),
            Some(t.id("buyer_id", "buyer_scheme")),
        ));
    }
    for (vat, price) in &shape.sales {
        let (category, rate) = VAT[*vat];
        let line = LineItem::builder()
            .item_name("Ink")
            .invoiced_quantity(d("1.5"))
            .item_net_price(cents(*price))
            .gross_amount_present(shape.gross)
            .vat_category(category);
        builder = builder.line_item(if category == VatCategory::OutOfScope {
            line.tax_total_present(false).build()?
        } else {
            line.vat_rate(rate.into()).build()?
        });
    }
    if let Some((quantity, price)) = shape.extreme {
        let line = LineItem::new("Bulk", quantity, "KGM", price, d("0"), VatCategory::Zero)?;
        builder = builder.line_item(line);
    }
    for (vat, paid) in &shape.advances {
        let (category, rate) = VAT[*vat];
        let paid = VatBreakdown::new(
            category,
            rate.into(),
            cents(*paid),
            cents((paid * rate + 50) / 100),
        )?;
        builder = builder.line_item(LineItem::prepayment(
            t.get("advance_name", "Advance"),
            OriginalInvoiceRef::new(t.get("advance_id", "PRE-1"))
                .with_issue_date("2023-12-31".parse()?)
                .with_issue_time("09:00:00".parse()?),
            paid.with_exemption(t.exemption("subtotal_exemption")),
        )?);
    }
    if let Some((allowance, charge)) = shape.adjustments {
        let (category, rate) = VAT[shape.adjusted];
        let entry = |amount| {
            let amount = if shape.percent {
                Adjustment::percent_of(cents(amount), d("12.5"))
            } else {
                Adjustment::amount(cents(amount))
            };
            let entry = DocumentAdjustment::new(amount, category, rate.into());
            match (shape.bare, category) {
                (true, VatCategory::OutOfScope) => entry.omit_vat_rate(),
                (true, _) => entry,
                _ => entry
                    .with_reason(t.get("allowance_reason", "Sale"))
                    .with_reason_code(t.get("allowance_code", "95"))
                    .with_exemption(t.exemption("allowance_exemption")),
            }
        };
        builder = builder.allowance(entry(allowance)).charge(entry(charge));
    }
    if let Some(amount) = shape.tax_currency {
        builder = builder.tax_currency("USD".parse()?, cents(amount));
    }
    if shape.bare {
        builder = builder
            .note(InvoiceNote::without_language("Bare"))
            .payment_means(PaymentMeans::new("10"));
    }
    if shape.supplied {
        for group in builder.clone().build()?.totals().vat_breakdown() {
            let omit = shape.bare && group.category() == VatCategory::OutOfScope;
            let group = group.clone();
            builder = builder.vat_breakdown(if omit { group.omit_vat_rate()? } else { group });
        }
    }
    builder.build()
}

/// Writes and reads the invoice, and signs, stores and restores it.
fn restore(invoice: FinalizedInvoice) -> SignedInvoice {
    let compact = invoice.to_xml_with_format(XmlFormat::Compact).unwrap();
    for xml in [invoice.to_xml().unwrap(), compact] {
        assert!(
            FinalizedInvoice::from_xml(&xml).unwrap() == invoice,
            "{xml}"
        );
    }
    let signed = invoice.clone().sign(&common::fixture_signer()).unwrap();
    let json = signed.to_submission_json();
    let restored = SignedInvoice::from_submission_json(&json).expect("restore");
    assert!(restored == signed && restored.data() == invoice.data());
    assert_eq!(restored.to_submission_json(), json);
    restored
}

fn issues(error: InvoiceError) -> Vec<(F, K, Option<usize>)> {
    let InvoiceError::Validation(error) = error else {
        panic!("{error:?}");
    };
    let issues = error.issues().iter();
    issues
        .map(|issue| (issue.field(), issue.kind(), issue.line_item_index()))
        .collect()
}

#[test]
fn every_type_with_blank_free_text_can_be_restored() {
    for (index, kind) in kinds().enumerate() {
        let blank = ["", " ", "\r\n", "\u{a0}\u{3000}"][index % 4];
        let texts = Texts(FREE_TEXT.iter().map(|f| (*f, blank.to_owned())).collect());
        let restored = restore(build(&full(kind), &texts).unwrap());
        assert_eq!(restored.data().notes()[0].text(), blank);
        assert_eq!(restored.data().buyer().unwrap().name(), blank);
        let address = restored.data().seller().address().unwrap();
        assert_eq!((address.street(), address.city()), (blank, blank));
    }
}

#[test]
fn padded_text_is_kept_and_identifiers_lose_the_padding() {
    let texts = Texts(
        FREE_TEXT
            .iter()
            .chain(NOT_BLANK)
            .map(|field| (*field, " X\u{202e}\t\r\nش ".to_owned()))
            .collect(),
    );
    let invoice = build(&full(kinds().next().unwrap()), &texts).unwrap();
    let restored = restore(invoice);
    assert_eq!(restored.data().id(), "X\u{202e}\t\r\nش");
    assert_eq!(restored.data().notes()[0].text(), " X\u{202e}\t\r\nش ");
    let id = restored.data().line_items()[0].item_seller_identifier();
    assert_eq!(id.unwrap().scheme_id(), Some("X\u{202e}\t\r\nش"));
}

#[test]
fn a_blank_identifier_is_refused_with_its_field() {
    let shape = full(kinds().next().unwrap());
    let fails = |field: &'static str, text: &str| {
        let texts = Texts([(field, text.to_owned())].into());
        build(&shape, &texts).unwrap_err()
    };
    for blank in ["", " \t\r\n", "\u{a0}"] {
        for (name, field) in [
            ("purchase_order", F::PurchaseOrderId),
            ("contract", F::ContractId),
            ("seller_id", F::SellerIdentifier),
            ("seller_scheme", F::SellerIdentifier),
            ("buyer_id", F::BuyerIdentifier),
            ("buyer_scheme", F::BuyerIdentifier),
            ("item_seller_id", F::LineItemSellerIdentifier),
            ("item_buyer_id", F::LineItemBuyerIdentifier),
            ("item_standard_id", F::LineItemStandardIdentifier),
            ("seller_name", F::Seller),
        ] {
            assert_eq!(
                issues(fails(name, blank)),
                [(field, K::Empty, None)],
                "{name}"
            );
        }
        for name in NOT_BLANK {
            fails(name, blank);
        }
    }
}

/// The field of an issue about one of the texts.
fn field_of(text: &str) -> F {
    match text {
        "id" => F::Id,
        "uuid" => F::Uuid,
        "previous_hash" => F::PreviousInvoiceHash,
        "purchase_order" => F::PurchaseOrderId,
        "contract" => F::ContractId,
        "note" | "note_language" => F::Note,
        "payment_code" => F::PaymentMeansCode,
        "payment_note" | "payment_instruction" => F::PaymentInstruction,
        "account_id" | "account_terms" => F::PaymentAccount,
        "seller_id" | "seller_scheme" => F::SellerIdentifier,
        "buyer_id" | "buyer_scheme" => F::BuyerIdentifier,
        "allowance_reason" | "allowance_code" => F::InvoiceLevelDiscount,
        "line_id" => F::LineItemId,
        "line_name" | "advance_name" => F::LineItemDescription,
        "line_unit" => F::LineItemUnitCode,
        "line_base_unit" => F::LineItemPriceBaseQuantityUnitCode,
        "line_reason" | "line_reason_code" => F::LineItemCharge,
        "item_seller_id" | "item_scheme" => F::LineItemSellerIdentifier,
        "item_buyer_id" => F::LineItemBuyerIdentifier,
        "item_standard_id" => F::LineItemStandardIdentifier,
        _ if text.contains("exemption") => F::TaxExemption,
        _ if text.starts_with("seller_") => F::Seller,
        _ if text.starts_with("buyer_") => F::Buyer,
        _ if text.starts_with("billing_") => F::OriginalInvoiceId,
        _ if text.starts_with("reference_") || text == "advance_id" => {
            F::LineItemDocumentReferenceId
        }
        _ => panic!("{text}"),
    }
}

#[test]
fn a_character_that_xml_cannot_have_is_refused_with_its_field() {
    let shape = full(kinds().next().unwrap());
    for name in FREE_TEXT.iter().chain(NOT_BLANK) {
        for forbidden in ["\0", "a\u{1b}b", "a\u{fffe}", "a\u{ffff}"] {
            let texts = Texts([(*name, forbidden.to_owned())].into());
            let (field, kind, line) = issues(build(&shape, &texts).unwrap_err())[0];
            assert_eq!((field, kind), (field_of(name), K::InvalidFormat), "{name}");
            let in_line = ["line_", "item_", "reference_", "advance_", "subtotal_"];
            let in_line = in_line.iter().any(|prefix| name.starts_with(prefix));
            assert_eq!(line.is_some(), in_line, "{name}");
        }
    }
    let supplied = VatBreakdown::new(VatCategory::Zero, d("0"), d("1"), d("0")).unwrap();
    let error = simple()
        .line_item(zero_rated(d("1")))
        .vat_breakdown(supplied.with_exemption(TaxExemption::default().with_reason("\0")))
        .build();
    assert_eq!(
        issues(error.unwrap_err()),
        [(F::TaxExemption, K::InvalidFormat, None)]
    );
}

/// A simplified invoice without lines.
fn simple() -> InvoiceBuilder {
    let source = common::dummy_finalized_invoice();
    InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("SIMPLE")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2024-01-01T12:30:00".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .chain_position(ChainPosition::first())
        .seller(source.data().seller().clone())
}
fn zero_rated(amount: Decimal) -> LineItem {
    LineItem::new("Item", d("1"), "PCE", amount, d("0"), VatCategory::Zero).unwrap()
}

/// A value with one part of its JSON replaced.
fn changed<T: serde::Serialize + serde::de::DeserializeOwned>(
    value: &T,
    pointer: &str,
    new: serde_json::Value,
) -> T {
    let mut json = serde_json::to_value(value).unwrap();
    *json.pointer_mut(pointer).unwrap() = new;
    serde_json::from_value(json).unwrap()
}

#[test]
fn an_address_without_a_street_can_be_read() {
    let address = Address::new("SA".parse().unwrap(), "Riyadh", "", "1234", "12222");
    let vat = "399999999900003".parse().unwrap();
    let builder = simple().line_item(zero_rated(d("1")));
    let invoice = builder.seller(Seller::new("Acme", address.clone(), vat, None));
    let restored = restore(invoice.build().unwrap());
    assert_eq!(restored.data().seller().address(), Some(&address));
}

#[test]
fn saved_parts_are_completed_as_reading_does() {
    let mut line = detailed_line(&Texts::default()).unwrap();
    line = changed(&line, "/adjustments/0/adjustment/amount", ().into());
    assert!(
        serde_json::to_string(&line)
            .unwrap()
            .contains("\"amount\":null")
    );
    let flags = InvoiceFlags::from_bits_retain(InvoiceFlags::EXPORT.bits() | 0x40);
    let restored = restore(simple().line_item(line).flags(flags).build().unwrap());
    assert_eq!(restored.data().flags(), InvoiceFlags::EXPORT);
}

#[test]
fn saved_parts_that_could_not_be_read_again_are_refused() {
    let seller = common::dummy_finalized_invoice().data().seller().clone();
    for part in ["/address", "/vat_id"] {
        let builder = simple().seller(changed(&seller, part, ().into()));
        let error = builder.line_item(zero_rated(d("1"))).build().unwrap_err();
        assert_eq!(issues(error), [(F::Seller, K::Missing, None)]);
    }
    let paid = VatBreakdown::new(VatCategory::Zero, d("0"), d("1"), d("0")).unwrap();
    let line = zero_rated(d("1")).tax_subtotal(paid.clone());
    for (pointer, value, field, kind) in [
        ("/unit_code", " ".into(), F::LineItemUnitCode, K::Empty),
        (
            "/price_base_unit",
            "PCE".into(),
            F::LineItemPriceBaseQuantity,
            K::Missing,
        ),
        (
            "/tax_subtotals/0/omitted_rate",
            true.into(),
            F::VatBreakdownRate,
            K::OutOfRange,
        ),
        (
            "/tax_subtotals/0/taxable_amount",
            "-1".into(),
            F::VatBreakdownTaxableAmount,
            K::OutOfRange,
        ),
    ] {
        let builder = simple().line_item(changed::<LineItem>(&line, pointer, value));
        let error = builder.build().unwrap_err();
        assert_eq!(issues(error), [(field, kind, Some(0))], "{pointer}");
    }
    let supplied = changed(&paid, "/omitted_rate", true.into());
    let builder = simple().line_item(line).vat_breakdown(supplied);
    assert_eq!(
        issues(builder.build().unwrap_err()),
        [(F::VatBreakdownRate, K::OutOfRange, None)]
    );
}

/// An invoice with this issue time, and with this date in every other place for one.
fn dated(issued: IssueTimestamp, date: &InvoiceDate, time: &InvoiceTime) -> FinalizedInvoice {
    let reference = OriginalInvoiceRef::new("INV-0")
        .with_issue_date(date.clone())
        .with_issue_time(time.clone());
    let delivery = Delivery::default()
        .with_actual_date(date.clone())
        .with_latest_date(date.clone());
    let kind = InvoiceType::CreditNote(InvoiceSubType::Simplified);
    let source = common::dummy_finalized_invoice();
    InvoiceBuilder::new(kind)
        .id("DATED")
        .uuid(source.data().uuid().clone())
        .issue_datetime(issued)
        .currency("SAR".parse().unwrap())
        .chain_position(ChainPosition::first())
        .seller(source.data().seller().clone())
        .billing_reference(reference)
        .payment_means(PaymentMeans::new("10"))
        .payment_instruction("Return")
        .delivery(delivery)
        .line_item(zero_rated(d("1")))
        .build()
        .unwrap()
}

#[test]
fn dates_and_times_at_the_limits_can_be_restored() {
    let first = Timestamp::parse("0000-01-01T00:00:00Z").unwrap();
    let last = Timestamp::parse("9999-12-31T23:59:59.999999999Z").unwrap();
    for issued in [
        IssueTimestamp::from(first),
        last.into(),
        "0000-01-01T00:00:00Z".parse().unwrap(),
        "0000-01-01T03:00:00".parse().unwrap(),
        "9999-12-31T23:59:59Z".parse().unwrap(),
        "9999-12-31T23:59:59".parse().unwrap(),
    ] {
        for (date, time) in [("0000-01-01", "00:00:00"), ("9999-12-31", "24:00:00Z")] {
            let (date, time) = (date.parse().unwrap(), time.parse().unwrap());
            let invoice = dated(issued.clone(), &date, &time);
            let json = serde_json::to_string(invoice.data()).unwrap();
            let saved: InvoiceData = serde_json::from_str(&json).unwrap();
            assert!(&saved == invoice.data());
            restore(invoice);
        }
    }
    for time in [first, last] {
        let date = InvoiceDate::from(time);
        assert_eq!(InvoiceDate::parse(date.as_str()).unwrap(), date);
    }
}

/// Conversions start from a `Timestamp`, which has no other years: see `tests/timestamp.rs`.
#[test]
fn years_without_four_digits_are_refused_everywhere() {
    let refused = |value: &str| {
        assert!(Timestamp::parse(value).is_err(), "{value}");
        assert!(IssueTimestamp::parse(value).is_err(), "{value}");
        assert!(serde_json::from_value::<Timestamp>(value.into()).is_err());
    };
    let invoice = dated(
        "2024-01-01T12:30:00".parse().unwrap(),
        &"2024-01-02".parse().unwrap(),
        &"09:00:00".parse().unwrap(),
    );
    let xml = invoice.to_xml().unwrap();
    let saved = serde_json::to_value(invoice.data()).unwrap();
    for year in ["-0001", "-1", "10000", "+10000", "+262142", "24"] {
        let date = format!("{year}-01-01");
        assert!(InvoiceDate::parse(date.as_str()).is_err(), "{date}");
        assert!(InvoiceDate::try_from(date.as_str()).is_err());
        assert!(serde_json::from_value::<InvoiceDate>(date.as_str().into()).is_err());
        for zone in ["Z", "+03:00"] {
            refused(&format!("{date}T12:30:00{zone}"));
        }
        for pointer in [
            "/issue_date_override",
            "/billing_references/0/issue_date",
            "/delivery/actual_date",
            "/delivery/latest_date",
        ] {
            let mut json = saved.clone();
            *json.pointer_mut(pointer).expect(pointer) = date.as_str().into();
            assert!(serde_json::from_value::<InvoiceData>(json).is_err());
        }
        let mut json = saved.clone();
        json["issue_datetime"] = format!("{date}T09:30:00Z").into();
        assert!(serde_json::from_value::<InvoiceData>(json).is_err());
        for (element, stated, places) in [
            ("IssueDate", "2024-01-01", 1),
            ("IssueDate", "2024-01-02", 1),
            ("ActualDeliveryDate", "2024-01-02", 1),
            ("LatestDeliveryDate", "2024-01-02", 1),
        ] {
            let stated = format!("<cbc:{element}>{stated}<");
            assert_eq!(xml.matches(&stated).count(), places, "{stated}");
            let changed = xml.replace(&stated, &format!("<cbc:{element}>{date}<"));
            assert!(
                FinalizedInvoice::from_xml(&changed).is_err(),
                "{stated} {date}"
            );
        }
    }
    // Four digits, but another year in UTC.
    refused("0000-01-01T02:59:59+03:00");
    assert!(IssueTimestamp::parse("0000-01-01T02:59:59").is_err());
    // Saved parts that contradict each other would be read back as another moment.
    for (date, time) in [
        ("0000-01-01", "02:59:59"),
        ("9999-12-31", "24:00:00Z"),
        ("2024-01-02", "12:30:00"),
    ] {
        let mut json = saved.clone();
        json["issue_date_override"] = date.into();
        json["issue_time_override"] = time.into();
        assert!(serde_json::from_value::<InvoiceData>(json).is_err());
    }
}

#[test]
fn an_invoice_that_is_too_large_to_read_is_not_written() {
    let note = || InvoiceNote::without_language("");
    let invoice = |notes| {
        let builder = simple().line_item(zero_rated(d("1")));
        builder.notes((0..notes).map(|_| note())).build().unwrap()
    };
    let elements = |xml: &str| xml.matches('<').count() - xml.matches("</").count() - 1;
    let notes = XmlLimit::Elements.max() - elements(&invoice(0).to_xml().unwrap());
    let largest = invoice(notes);
    assert!(FinalizedInvoice::from_xml(&largest.to_xml().unwrap()).unwrap() == largest);
    let error = invoice(notes + 1).to_xml().unwrap_err();
    assert!(
        matches!(error, InvoiceXmlError::TooLarge { limit } if limit == XmlLimit::Elements),
        "{error}"
    );
}

#[test]
fn an_invoice_that_only_deducts_advances_is_refused() {
    let line = || {
        LineItem::prepayment(
            "Advance",
            OriginalInvoiceRef::new("PRE-1"),
            VatBreakdown::new(VatCategory::Standard, d("15"), d("20"), d("3")).unwrap(),
        )
        .unwrap()
    };
    let builder = || simple().line_item(line());
    assert_eq!(
        issues(builder().build().unwrap_err()),
        [(F::LineItems, K::Missing, None)]
    );
    let charge =
        DocumentAdjustment::new(Adjustment::amount(d("1")), VatCategory::Standard, d("15"));
    restore(builder().charge(charge).build().unwrap());
}

#[test]
fn a_stored_line_with_a_blank_identifier_is_refused_with_its_index() {
    let mut line = serde_json::to_value(detailed_line(&Texts::default()).unwrap()).unwrap();
    line["buyer_item_id"]["value"] = " ".into();
    let error = simple()
        .line_item(serde_json::from_value(line).unwrap())
        .build()
        .unwrap_err();
    assert_eq!(
        issues(error),
        [(F::LineItemBuyerIdentifier, K::Empty, Some(0))]
    );
}

#[test]
fn a_cleared_invoice_with_blank_text_can_be_read() {
    let body: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/clearance/synthetic-200.json")).unwrap();
    let xml = Base64::decode_vec(body["clearedInvoice"].as_str().unwrap()).unwrap();
    let cleared = String::from_utf8(xml).unwrap().replacen(
        "<cbc:DocumentCurrencyCode>",
        "<cbc:Note></cbc:Note><cbc:DocumentCurrencyCode>",
        1,
    );
    let invoice = FinalizedInvoice::from_xml(&cleared).unwrap();
    assert_eq!(invoice.data().notes()[0].text(), "");
}

#[test]
fn the_largest_amounts_can_be_restored() {
    // Two more digits do not fit into a `Decimal`, and the XML has ".00".
    let max = d("7922816251426433759354395033");
    let subtotal = VatBreakdown::new(VatCategory::Zero, d("0"), max, d("0")).unwrap();
    let base = Adjustment::percent_of(max, d("0"));
    for builder in [
        simple().line_item(zero_rated(max)),
        simple()
            .line_item(zero_rated(d("1")))
            .tax_currency("USD".parse().unwrap(), max),
        simple()
            .line_item(zero_rated(d("1")))
            .charge(DocumentAdjustment::new(base, VatCategory::Zero, d("0"))),
        simple().line_item(zero_rated(d("1")).tax_subtotal(subtotal)),
    ] {
        restore(builder.build().unwrap());
    }
}

/// Characters that XML 1.0 cannot have, not even as a reference.
fn forbidden(c: char) -> bool {
    matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
}

fn text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        6 => prop::sample::select(vec![
            " ", "\t", "\n", "\r", "\r\n", "\u{85}", "\u{a0}", "\u{2028}", "\u{3000}", "\u{200b}",
            "\u{feff}", "\u{202e}", "\u{7f}", "\u{9f}", "e\u{301}", "\u{1f600}", "\u{10ffff}",
            "ش", "X", "<", "&", "]]>", "&#32;", "<!--", "\"'",
        ])
        .prop_map(str::to_owned),
        1 => any::<char>().prop_map(String::from),
    ];
    prop::collection::vec(piece, 0..6).prop_map(|pieces| pieces.concat())
}

fn texts() -> impl Strategy<Value = Texts> {
    let fields: Vec<_> = FREE_TEXT.iter().chain(NOT_BLANK).copied().collect();
    prop::collection::btree_map(prop::sample::select(fields), text(), 0..8).prop_map(Texts)
}

/// Any number that a `Decimal` can hold and is not negative.
fn decimals() -> impl Strategy<Value = Decimal> {
    (0u128..1 << 96, 0u32..=96, 0usize..=28).prop_map(|(digits, small, scale)| {
        let digits = format!("{:0width$}", digits >> small, width = scale + 1);
        let (whole, fraction) = digits.split_at(digits.len() - scale);
        d(&format!("{whole}.{fraction}0"))
    })
}

fn shapes() -> impl Strategy<Value = Shape> {
    let lines = |max| prop::collection::vec((0..VAT.len(), 0i64..1_000_000), 0..max);
    let times = [
        "2024-01-01T00:30:00",
        "2024-02-29T23:59:59Z",
        "0001-01-01T00:00:00",
        "9999-12-31T23:59:59",
    ];
    (
        prop::sample::select(kinds().collect::<Vec<_>>()),
        any::<bool>(),
        lines(5),
        lines(3),
        prop::option::of((0i64..1_000).prop_flat_map(|a| (Just(a), a..2_000))),
        prop::option::of(0i64..10_000),
        (0u8..32, any::<bool>()),
        prop::option::of((decimals(), decimals())),
        prop::sample::select(times.to_vec()),
        (0..VAT.len(), any::<[bool; 3]>()),
    )
        .prop_map(
            |(
                kind,
                buyer,
                sales,
                advances,
                adjustments,
                tax_currency,
                (flags, gross),
                extreme,
                time,
                (adjusted, [percent, supplied, bare]),
            )| Shape {
                kind,
                buyer,
                sales,
                advances,
                adjustments,
                tax_currency,
                flags,
                gross,
                extreme,
                time,
                adjusted,
                percent,
                supplied,
                bare,
            },
        )
}

fn config() -> ProptestConfig {
    let default = ProptestConfig {
        failure_persistence: Some(Box::new(
            proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"),
        )),
        ..ProptestConfig::default()
    };
    // Each case signs an invoice and verifies it twice.
    match std::env::var_os("PROPTEST_CASES") {
        Some(_) => default,
        None => ProptestConfig {
            cases: 64,
            ..default
        },
    }
}

proptest! {
    #![proptest_config(config())]
    #[test]
    fn property_what_is_built_can_be_written_signed_and_read(shape in shapes(), texts in texts()) {
        match build(&shape, &texts) {
            Ok(invoice) => {
                restore(invoice);
            }
            // The numbers were too large to calculate with.
            Err(InvoiceError::Decimal(_)) => prop_assert!(shape.extreme.is_some()),
            // Only text that is blank or impossible in XML is a reason to refuse one of these.
            Err(error) => {
                let reason = texts.0.iter().any(|(field, text)| {
                    text.contains(forbidden) || NOT_BLANK.contains(field) && text.trim().is_empty()
                });
                prop_assert!(reason, "{error}");
            }
        }
    }
}
