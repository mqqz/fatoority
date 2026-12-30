# Send your first sandbox invoice

Source: https://docs.fatoority.com/rust/guides/sandbox-walkthrough/

You run one program that creates an invoice for SAR 115, signs it, checks it and
sends it to ZATCA's test system. First you run it offline, then for real.

## 1. Download the project

[Download the Rust project](https://docs.fatoority.com/assets/examples/journey/rust.zip)

Extract it into an empty folder, open a terminal there, and prepare it:

```sh
cargo build
```

**Read the program**

```rust
//! One simplified invoice: create, sign, validate,
//! report, inspect the result.
use fatoora_core::Timestamp;
use fatoora_core::api::{ProductionCsid, ValidationMessage, ValidationResponse, ZatcaClient};
use fatoora_core::config::Environment;
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{
    Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, OtherId,
    PaymentMeans, Seller, VatCategory,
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

/// The place after the last invoice of this device. `last` is
/// null if there is none.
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
    let summary = json!({
        "http_status": response.http_status(),
        "outcome": format!("{:?}", response.outcome()),
        "reporting_status": response.reporting_status().map(|status| status.as_str()),
        "validation_status": results.status().map(|status| status.as_str()),
        "info": messages(results.info_messages()),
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
    // Read credentials before creating an invoice; never
    // write them into artifacts.
    let certificate = std::fs::read_to_string(required("ZATCA_CERT_PATH")?)?;
    let key = std::fs::read_to_string(required("ZATCA_KEY_PATH")?)?;
    let credentials = if submit {
        Some(ProductionCsid::new(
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
        "SA".parse()?,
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
        .issue_datetime(Timestamp::now().into())
        .currency("SAR".parse()?)
        .chain_position(position.clone())
        .seller(Seller::new(
            field(seller, "name")?,
            address,
            field(seller, "vat_id")?.parse()?,
            Some(OtherId::with_scheme(field(seller, "crn")?, "CRN")),
        ))
        .payment_means(PaymentMeans::new("10"))
        .line_item(LineItem::new(
            "دفتر",
            2.into(),
            "PCE",
            50.into(),
            15.into(),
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
    let now = Timestamp::now();
    let checked = Validator::new().validate_for_issuance(&signed, &position, now);
    // One report, whether the invoice passed or not.
    let report = match &checked {
        Ok(validated) => validated.report(),
        Err(error) => error.report(),
    };
    save_json(output.join("validation.json"), &json!(report))?;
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
    let client = ZatcaClient::new(ENVIRONMENT)?;
    let response = client
        .report_simplified_invoice(&signed, &credentials, Some("en"))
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

```

## 2. Run it offline

Use the public practice certificate first. Nothing is sent.

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

**Linux, macOS**

```sh
export ZATCA_CERT_PATH=certificate.pem
export ZATCA_KEY_PATH=private-key.pem
cargo run
```

**PowerShell**

```powershell
$env:ZATCA_CERT_PATH = "certificate.pem"
$env:ZATCA_KEY_PATH = "private-key.pem"
cargo run
```

You should see:

```text
Artifacts: runs/<uuid>
Created: SAR 100 net + SAR 15 VAT = SAR 115 payable
Local validation passed; inspect validation.json for warnings
Local run complete. No reporting request sent. Use --submit with sandbox credentials.
```

The invoice is in `runs/<uuid>/signed.xml`.

If a check fails, for example because the VAT number is not the one in the certificate, the program
stops and prints the code of each error. `runs/<uuid>/validation.json` has
the same report as for an invoice that passed, now with the `outcome` `rejected`.

## 3. Get sandbox credentials

Follow [get credentials](https://docs.fatoority.com/rust/guides/api/#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| Token | `binarySecurityToken` in the final response |
| Secret | `secret` in the final response |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

Keep the practice certificate and key. The sandbox does not issue a final certificate for your own
key: everyone gets this sample, so only its key can sign. In simulation and production you
[sign with the certificate in your credentials](https://docs.fatoority.com/rust/guides/api/#use-the-certificate).

## 4. Send it to ZATCA

Set the token and secret:

**Linux, macOS**

```sh
export ZATCA_TOKEN='...'
export ZATCA_SECRET='...'
cargo run -- --submit
```

**PowerShell**

```powershell
$env:ZATCA_TOKEN = '...'
$env:ZATCA_SECRET = '...'
cargo run -- --submit
```

When ZATCA accepts the invoice, the last line is:

```text
Sandbox reporting accepted. Keep any warnings in response.json.
```

ZATCA's full response is in `response.json`, next to the invoice. For anything else,
see [what each result means](https://docs.fatoority.com/rust/guides/api/#read-the-result) and
[common errors](https://docs.fatoority.com/rust/guides/troubleshooting/).

## Send another one

Before the next run, change `input.json`:

- `invoice_id`: a new number
- `last_invoice`: the counter and hash of the last invoice, from `state.json` of the last run:

    ```json
    "last_invoice": { "counter": "1", "hash": "..." }
    ```

In a real application your database does this for you.

## What the sandbox cannot show

The sandbox checks the form of your requests but keeps no state about your devices or invoices, so
some of your code never runs there. Test these parts in [simulation](https://docs.fatoority.com/rust/guides/go-live/) before production.

| | The sandbox | Expected in simulation and production | So you cannot test here |
| --- | --- | --- | --- |
| The same invoice twice | Accepts it again, as if it were new | Return HTTP 208 for a clearance and HTTP 409 for a report of a simplified invoice, for 24 hours | What your code does with a [duplicate](https://docs.fatoority.com/rust/reference/send-again/), and sending an invoice again after a lost response |
| The cleared invoice | Has the public sample certificate, and a signature that is not from its key | Has ZATCA's signature | [Checking the signature](https://docs.fatoority.com/rust/reference/cleared-invoices/) of a cleared invoice. It always fails here. Matching it with your invoice works. |
| The production certificate | The same sample for everyone, whatever key your CSR has | A certificate for the key of your CSR | Signing with your own key and the certificate from your credentials |
| A renewal | Returns the final credentials at once | Returns HTTP 428 with compliance credentials. You run the compliance checks and then ask for the final ones. | The [steps of a renewal](https://docs.fatoority.com/rust/reference/credentials/#renewal) |
| An old invoice | A simplified invoice with an issue time 30 hours ago got no warning | Warn with `BR-KSA-98` after 24 hours | That your invoices arrive in time |

The first column is what we saw in sandbox calls with synthetic data in December 2026. ZATCA can change
the sandbox, and does not document these points. The second column is from ZATCA's documents and
announcements, not from calls of our own. The announcement about duplicates only names production. The pages on
[cleared invoices](https://docs.fatoority.com/development/cleared-invoice-evidence/), [renewals](https://docs.fatoority.com/development/renewal-evidence/)
and [credentials](https://docs.fatoority.com/development/binary-security-token-evidence/) have the sources.

## Next

- [Clear a standard (B2B) invoice](https://docs.fatoority.com/rust/guides/api/#clear-a-standard-invoice)
- [Go live](https://docs.fatoority.com/rust/guides/go-live/)
