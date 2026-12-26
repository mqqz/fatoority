//! One simplified invoice: create, sign, validate, report, inspect the result.
use chrono::Utc;
use fatoora_core::api::{
    ClearanceMode, CsidCredentials, MessageList, Production, ValidationMessage, ValidationResponse,
    ZatcaClient,
};
use fatoora_core::config::{Config, Environment};
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{
    Address, ChainPosition, CountryCode, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem,
    OtherId, Party, PaymentMeans, SellerRole, VatCategory, VatId,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use uuid::Uuid;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const ENVIRONMENT: Environment = Environment::NonProduction; // Integration Sandbox only.

fn required(name: &str) -> Result<String> {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(value.trim().to_owned()),
        _ => Err(format!("Set {name} first").into()),
    }
}

fn save_json(path: PathBuf, value: &Value) -> Result<()> {
    Ok(std::fs::write(
        path,
        serde_json::to_string_pretty(value)? + "\n",
    )?)
}

fn field<'a>(data: &'a Value, name: &str) -> Result<&'a str> {
    data[name]
        .as_str()
        .ok_or_else(|| format!("Missing input field: {name}").into())
}

/// The place after the last invoice of this device. `last` is null if there is none.
fn position_after(last: &Value) -> Result<ChainPosition> {
    if last.is_null() {
        return Ok(ChainPosition::first());
    }
    let counter = field(last, "counter")?.parse()?;
    Ok(ChainPosition::after(counter, field(last, "hash")?.parse()?)?)
}

fn messages(items: &[ValidationMessage]) -> Vec<Value> {
    items
        .iter()
        .map(|item| json!({"code": item.code(), "message": item.message()}))
        .collect()
}

fn handle_response(response: &ValidationResponse, output: &Path) -> Result<()> {
    let results = response.validation_results();
    let info = match results.info_messages() {
        MessageList::One(message) => std::slice::from_ref(message),
        MessageList::Many(messages) => messages,
        MessageList::Empty => &[],
    };
    let summary = json!({
        "http_status": response.http_status(),
        "outcome": format!("{:?}", response.outcome()),
        "reporting_status": response.reporting_status().map(|status| status.as_str()),
        "validation_status": results.status().map(|status| status.as_str()),
        "info": messages(info),
        "warnings": messages(results.warning_messages()),
        "errors": messages(results.error_messages()),
    });
    println!("{}", serde_json::to_string_pretty(&summary)?);
    save_json(output.join("response.json"), &summary)?;
    response.ensure_accepted()?; // A successful HTTP status alone is insufficient.
    println!("Sandbox reporting accepted. Keep any warnings in response.json.");
    Ok(())
}

async fn issue(data: &Value, submit: bool, output: &Path, state: &mut Value) -> Result<()> {
    // Read credentials before creating an invoice; never write them into artifacts.
    let certificate = std::fs::read_to_string(required("ZATCA_CERT_PATH")?)?;
    let key = std::fs::read_to_string(required("ZATCA_KEY_PATH")?)?;
    let credentials = if submit {
        Some(CsidCredentials::<Production>::new(
            ENVIRONMENT,
            None,
            required("ZATCA_TOKEN")?,
            required("ZATCA_SECRET")?,
        ))
    } else {
        None
    };

    let seller = &data["seller"];
    let address = Address::new(
        CountryCode::parse("SA")?,
        field(seller, "city")?,
        field(seller, "street")?,
        field(seller, "building_number")?,
        field(seller, "postal_code")?,
    )
    .with_additional_number(field(seller, "additional_number")?)
    .with_district(field(seller, "district")?);
    let last = data.get("last_invoice");
    let position = position_after(last.ok_or("Missing input field: last_invoice")?)?;
    state["invoice_counter"] = position.invoice_counter().to_string().into();
    let invoice = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id(field(data, "invoice_id")?)
        .uuid(field(state, "uuid")?.parse()?)
        .issue_datetime(Utc::now().into())
        .currency("SAR".parse()?)
        .chain_position(position.clone())
        .vat_category(VatCategory::Standard)
        .seller(Party::<SellerRole>::new(
            field(seller, "name")?,
            address,
            VatId::parse(field(seller, "vat_id")?)?,
            Some(OtherId::with_scheme(field(seller, "crn")?, "CRN")),
        ))
        .payment_means(PaymentMeans::new("10"))
        .line_item(LineItem::new(
            "دفتر",
            "2".parse()?,
            "PCE",
            "50".parse()?,
            "15".parse()?,
            VatCategory::Standard,
        )?)
        .build()?;
    std::fs::write(output.join("invoice.xml"), invoice.to_xml()?)?;
    println!("Created: SAR 100 net + SAR 15 VAT = SAR 115 payable");

    state["stage"] = "sign".into();
    let signed = invoice.sign(&InvoiceSigner::from_pem(&certificate, &key)?)?;
    std::fs::write(output.join("signed.xml"), signed.xml())?;
    state["invoice_hash"] = signed.invoice_hash().to_string().into();

    state["stage"] = "validate".into();
    let now = Utc::now().into();
    let checked = Validator::new().validate_for_issuance(&signed, &position, now);
    let result = match &checked {
        Ok(validated) => json!(validated.report()),
        Err(error) => json!({
            "findings": error.findings().collect::<Vec<_>>(),
            "report": error.report(),
        }),
    };
    save_json(output.join("validation.json"), &result)?;
    if let Err(error) = checked {
        return Err(format!("{error}; inspect validation.json. Nothing was submitted.").into());
    }
    println!("Local validation passed; inspect validation.json for warnings");
    let Some(credentials) = credentials else {
        state["stage"] = "local_only".into();
        println!(
            "Local run complete. No reporting request sent. Use --submit with sandbox credentials."
        );
        return Ok(());
    };

    state["stage"] = "report".into();
    state["submitted"] = true.into(); // Attempted; outcome may be unknown if the connection fails.
    save_json(output.join("state.json"), state)?;
    let client = ZatcaClient::new(Config::new(ENVIRONMENT))?;
    let response = client
        .report_simplified_invoice(&signed, &credentials, ClearanceMode::Disabled, Some("en"))
        .await?;
    handle_response(&response, output)?;
    state["stage"] = "accepted".into();
    Ok(())
}

async fn run() -> Result<()> {
    let (mut input, mut submit) = ("input.json".to_owned(), false);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--submit" => submit = true, // Report to the Integration Sandbox.
            "--input" => input = args.next().ok_or("--input needs a path")?,
            _ => return Err("Usage: cargo run -- [--input input.json] [--submit]".into()),
        }
    }
    let data: Value = serde_json::from_str(&std::fs::read_to_string(input)?)?;
    let uuid = Uuid::new_v4().to_string();
    let output = Path::new("runs").join(&uuid);
    std::fs::create_dir_all(&output)?;
    println!("Artifacts: {}", output.display());
    let mut state = json!({
        "uuid": uuid, "invoice_id": data["invoice_id"], "stage": "create", "submitted": false,
    });
    save_json(output.join("state.json"), &state)?;
    let result = issue(&data, submit, &output, &mut state).await;
    if let Err(error) = &result {
        save_json(
            output.join("error.json"),
            &json!({"message": error.to_string()}),
        )?;
    }
    save_json(output.join("state.json"), &state)?;
    result
}

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("Stopped: {error}");
        eprintln!("No automatic retry. Inspect saved artifacts before another run.");
        std::process::exit(1);
    }
}
