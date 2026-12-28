//! `InvoiceData` saved with serde: data of 0.8 loads, and older data never loads without its
//! discounts and charges.
mod common;
use fatoora_core::Decimal;
use fatoora_core::invoice::{
    Adjustment, AllowanceCharge, DocumentAdjustment, InvoiceBuilder, InvoiceData, InvoiceSubType,
    InvoiceType, LineAdjustment, LineItem, PaymentMeans, VatCategory,
};
use serde_json::{Value, json};

/// The data of [`current_invoice`], saved by the published 0.8.0 as JSON and with bincode. 0.7.0
/// writes the same.
const V0_8_0_JSON: &str = include_str!("fixtures/serde/invoice-data-v0.8.0.json");
const V0_8_0_BINCODE: &[u8] = include_bytes!("fixtures/serde/invoice-data-v0.8.0.bincode");

/// The same data, saved by 0.5.1, which has `charge` instead of `kind`.
const V0_5_1_JSON: &str = include_str!("fixtures/serde/invoice-data-v0.5.1.json");

/// Saved by 0.6.0: a discount of 10 and a charge of 4 that are not in `adjustments`.
const V0_6_0_JSON: &str = include_str!("fixtures/serde/invoice-data-v0.6.0-aggregates.json");
const V0_6_0_BINCODE: &[u8] =
    include_bytes!("fixtures/serde/invoice-data-v0.6.0-aggregates.bincode");

fn d(value: &str) -> Decimal {
    Decimal::parse(value).unwrap()
}

/// The hash of [`current_invoice`], which is the same since 0.5.1.
const HASH: &str = "zcgG7AnCQWejCWF1+FIkVctXxgiYy6DXPrHvQplBr84=";

/// One document allowance, one document charge, one line allowance and one line charge.
fn current_invoice() -> InvoiceData {
    let source = common::dummy_finalized_invoice();
    let line = LineItem::builder()
        .item_name("Widget")
        .invoiced_quantity(d("2"))
        .invoiced_quantity_unit_code("PCE")
        .item_net_price(d("100"))
        .vat_category(VatCategory::Standard)
        .vat_rate(d("15"))
        .allowance(
            Adjustment::amount(d("5.00"))
                .with_reason("Line discount")
                .with_reason_code("95"),
        )
        .charge(
            Adjustment::percent_of(d("100.00"), d("10"))
                .with_reason("Line handling")
                .with_reason_code("ABL"),
        )
        .build()
        .unwrap();
    let invoice = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-LEGACY-1")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash(source.data().previous_invoice_hash().clone())
        .invoice_counter(0)
        .seller(source.data().seller().clone())
        .payment_means(PaymentMeans::new("10"))
        .allowance(
            DocumentAdjustment::new(
                Adjustment::amount(d("10.00")),
                VatCategory::Standard,
                d("15"),
            )
            .with_reason("Loyalty discount")
            .with_reason_code("95"),
        )
        .charge(
            DocumentAdjustment::new(
                Adjustment::amount(d("4.00")),
                VatCategory::Standard,
                d("15"),
            )
            .with_reason("Freight")
            .with_reason_code("FC"),
        )
        .line_item(line)
        .build()
        .unwrap();
    assert_eq!(invoice.compute_invoice_hash().unwrap().as_str(), HASH);
    invoice.data().clone()
}

/// Every adjustment object in serialized invoice data.
fn adjustments(data: &mut Value) -> Vec<&mut Value> {
    let mut out = Vec::new();
    for (key, value) in data.as_object_mut().unwrap() {
        match key.as_str() {
            "line_items" => {
                for line in value.as_array_mut().unwrap() {
                    out.extend(line["adjustments"].as_array_mut().unwrap());
                }
            }
            "adjustments" => out.extend(value.as_array_mut().unwrap()),
            _ => {}
        }
    }
    out
}

#[test]
fn data_of_0_8_loads_and_is_written_in_the_same_form() {
    let current = current_invoice();
    assert_eq!(
        serde_json::from_str::<InvoiceData>(V0_8_0_JSON).unwrap(),
        current
    );
    assert_eq!(
        bincode::deserialize::<InvoiceData>(V0_8_0_BINCODE).unwrap(),
        current
    );
    // So 0.8 can load it too.
    assert_eq!(
        serde_json::to_value(&current).unwrap(),
        serde_json::from_str::<Value>(V0_8_0_JSON).unwrap()
    );
    assert_eq!(bincode::serialize(&current).unwrap(), V0_8_0_BINCODE);
}

#[test]
fn an_old_discount_or_charge_outside_the_adjustments_is_refused() {
    fn refused<E: ToString>(result: Result<InvoiceData, E>) {
        let error = result.unwrap_err().to_string();
        assert!(error.contains("saved by 0.6 or earlier"), "{error}");
    }
    refused(serde_json::from_str(V0_6_0_JSON));
    refused(bincode::deserialize(V0_6_0_BINCODE));

    // Each one alone is refused too. A reason alone was a discount of zero in the XML.
    let mut saved: Value = serde_json::from_str(V0_6_0_JSON).unwrap();
    for (field, empty) in [
        ("invoice_level_discount", json!("0")),
        ("invoice_level_charge", json!("0")),
        ("allowance_reason", Value::Null),
    ] {
        saved[field] = empty;
    }
    let source: Value = serde_json::from_str(V0_6_0_JSON).unwrap();
    for field in [
        "invoice_level_discount",
        "invoice_level_charge",
        "allowance_reason",
    ] {
        let mut one = saved.clone();
        one[field] = source[field].clone();
        refused(serde_json::from_value(one));
    }
    // Without any of them, nothing is lost.
    let loaded: InvoiceData = serde_json::from_value(saved).unwrap();
    assert!(loaded.adjustments().is_empty());
}

#[test]
fn an_adjustment_without_a_kind_is_refused() {
    let error = serde_json::from_str::<InvoiceData>(V0_5_1_JSON)
        .unwrap_err()
        .to_string();
    assert!(error.contains("missing field `kind`"), "{error}");

    let base = serde_json::to_value(current_invoice()).unwrap();
    for index in 0..adjustments(&mut base.clone()).len() {
        let mut value = base.clone();
        let adjustment = adjustments(&mut value).swap_remove(index);
        let kind = adjustment.as_object_mut().unwrap().remove("kind").unwrap();
        adjustment["charge"] = json!(kind == "charge");
        let error = serde_json::from_value::<InvoiceData>(value)
            .unwrap_err()
            .to_string();
        assert!(error.contains("missing field `kind`"), "{error}");
    }
}

#[test]
fn data_without_its_adjustments_is_refused() {
    let current = serde_json::to_value(current_invoice()).unwrap();
    for path in ["", "/line_items/0"] {
        let mut value = current.clone();
        let object = value.pointer_mut(path).unwrap().as_object_mut().unwrap();
        object.remove("adjustments").unwrap();
        let error = serde_json::from_value::<InvoiceData>(value)
            .unwrap_err()
            .to_string();
        assert!(error.contains("missing field `adjustments`"), "{error}");
    }
}

#[test]
fn option_aware_formats_round_trip_adjustments() {
    let data = current_invoice();
    let ron_text = ron::to_string(&data).unwrap();
    assert_eq!(ron::from_str::<InvoiceData>(&ron_text).unwrap(), data);
    // With struct names on, `InvoiceData` must read back under its public name.
    let named =
        ron::ser::to_string_pretty(&data, ron::ser::PrettyConfig::default().struct_names(true))
            .unwrap();
    assert!(named.starts_with("InvoiceData("), "{named}");
    assert_eq!(ron::from_str::<InvoiceData>(&named).unwrap(), data);

    for entry in data.adjustments() {
        let text = ron::to_string(entry).unwrap();
        assert_eq!(&ron::from_str::<AllowanceCharge>(&text).unwrap(), entry);
    }
    for line in data.line_items() {
        for adjustment in line.adjustments() {
            let text = ron::to_string(adjustment).unwrap();
            assert_eq!(&ron::from_str::<LineAdjustment>(&text).unwrap(), adjustment);
        }
    }
}

#[test]
fn compact_formats_round_trip_adjustments() {
    // `data_of_0_8_loads_and_is_written_in_the_same_form` covers them inside an invoice.
    let data = current_invoice();
    for entry in data.adjustments() {
        let bytes = bincode::serialize(entry).unwrap();
        assert_eq!(
            &bincode::deserialize::<AllowanceCharge>(&bytes).unwrap(),
            entry
        );
    }
    for adjustment in data.line_items()[0].adjustments() {
        let bytes = bincode::serialize(adjustment).unwrap();
        assert_eq!(
            &bincode::deserialize::<LineAdjustment>(&bytes).unwrap(),
            adjustment
        );
    }
}

#[test]
fn getters_are_computed_from_the_entries() {
    let source = common::dummy_finalized_invoice();
    let adjustment = |amount: &str, reason: &str| {
        DocumentAdjustment::new(
            Adjustment::amount(d(amount)),
            VatCategory::Standard,
            d("15"),
        )
        .with_reason(reason)
    };
    let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-GETTERS")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash(source.data().previous_invoice_hash().clone())
        .invoice_counter(0)
        .seller(source.data().seller().clone())
        .payment_means(PaymentMeans::new("10"))
        .allowance(adjustment("3.00", "Same"))
        .allowance(adjustment("2.50", "Same"))
        .charge(adjustment("1.25", "Same"));
    for line in source.data().line_items() {
        builder = builder.line_item(line.clone());
    }
    let invoice = builder.clone().build().unwrap();
    assert_eq!(invoice.data().invoice_level_discount(), d("5.50"));
    assert_eq!(invoice.data().invoice_level_charge(), d("1.25"));
    assert_eq!(invoice.data().allowance_reason(), Some("Same"));
    assert_eq!(invoice.totals().allowance_total(), d("5.50"));
    assert_eq!(invoice.totals().charge_total(), d("1.25"));

    let invoice = builder.charge(adjustment("1.00", "Other")).build().unwrap();
    assert_eq!(invoice.data().invoice_level_charge(), d("2.25"));
    assert_eq!(invoice.data().allowance_reason(), None);

    let plain = source.data();
    assert!(plain.adjustments().is_empty());
    assert_eq!(plain.invoice_level_discount(), Decimal::ZERO);
    assert_eq!(plain.invoice_level_charge(), Decimal::ZERO);
    assert_eq!(plain.allowance_reason(), None);
}

#[test]
fn out_of_range_entry_totals_are_rejected() {
    let mut value = serde_json::to_value(current_invoice()).unwrap();
    let huge = "79228162514264337593543950335";
    for adjustment in value["adjustments"].as_array_mut().unwrap() {
        adjustment["amount"] = json!(huge);
        adjustment["kind"] = json!("charge");
    }
    let error = serde_json::from_value::<InvoiceData>(value)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("document-level allowance or charge total is out of range"),
        "{error}"
    );
}
