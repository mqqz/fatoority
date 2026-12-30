# Send your first sandbox invoice

Source: https://docs.fatoority.com/kotlin/guides/sandbox-walkthrough/

You run one program that creates an invoice for SAR 115, signs it, checks it and
sends it to ZATCA's test system. First you run it offline, then for real.

## 1. Download the project

[Download the Kotlin project](https://docs.fatoority.com/assets/examples/journey/kotlin.zip)

Extract it into an empty folder, open a terminal there, and prepare it:

```sh
gradle build
```

**Read the program**

```kotlin
// One simplified invoice: create, sign, validate, report, inspect the result.
import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.math.BigInteger
import java.time.OffsetDateTime
import java.util.UUID
import kotlin.system.exitProcess
import kotlinx.serialization.json.*

val ENVIRONMENT = Environment.NonProduction // Integration Sandbox only.
val pretty = Json { prettyPrint = true }

fun required(name: String): String =
    requireNotNull(System.getenv(name)?.trim()?.ifEmpty { null }) { "Set $name first" }

fun JsonObject.text(name: String): String =
    requireNotNull(this[name]?.jsonPrimitive?.contentOrNull) { "Missing input field: $name" }

fun saveJson(file: File, value: JsonElement) =
    file.writeText(pretty.encodeToString(JsonElement.serializer(), value) + "\n")

fun messages(items: List<ValidationMessageData>) = buildJsonArray {
    for (item in items) {
        addJsonObject {
            put("code", item.code)
            put("message", item.message)
        }
    }
}

fun handleResponse(response: ValidationResponse, output: File) {
    val summary = response.validationResults().use { results ->
        buildJsonObject {
            put("http_status", response.httpStatus)
            put("outcome", response.outcome.name)
            put("reporting_status", response.reportingStatusRaw)
            put("validation_status", results.statusRaw)
            put("info", messages(results.infos))
            put("warnings", messages(results.warnings))
            put("errors", messages(results.errors))
        }
    }
    saveJson(File(output, "response.json"), summary)
    println(pretty.encodeToString(JsonElement.serializer(), summary))
    response.ensureAccepted() // A successful HTTP status alone is insufficient.
    println("Sandbox reporting accepted. Keep any warnings in response.json.")
}

/** The place after the last invoice of this device. The input has null if there is none. */
fun positionAfter(last: JsonElement?): ChainPosition =
    when (requireNotNull(last) { "Missing input field: last_invoice" }) {
        JsonNull -> ChainPosition.first()
        else -> last.jsonObject.let { ChainPosition.after(BigInteger(it.text("counter")), it.text("hash")) }
    }

/** Check the invoice strictly and keep its report, whether it passed or not. */
fun validate(signed: SignedInvoice, position: ChainPosition, output: File) {
    val file = File(output, "validation.json")
    try {
        signed.validateForIssuance(position).use { validated ->
            validated.report().use { file.writeText(it.toJson()) }
        }
    } catch (error: IssuanceValidationException) {
        file.writeText(error.report.toJson())
        throw error
    }
}

fun buildInvoice(data: JsonObject, uuid: String, position: ChainPosition): FinalizedInvoice {
    val seller = data.getValue("seller").jsonObject
    return InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
        builder.setId(data.text("invoice_id"))
        builder.setUuid(uuid)
        builder.setIssueDatetime(OffsetDateTime.now())
        builder.setCurrency("SAR")
        builder.setChainPosition(position)
        Address.create("SA", seller.text("city"), seller.text("street"), seller.text("building_number"),
            seller.text("postal_code"), additionalNumber = seller.text("additional_number"),
            district = seller.text("district")).use { address ->
            builder.setSeller(seller.text("name"), address, seller.text("vat_id"), seller.text("crn"), "CRN")
        }
        PaymentMeans.create("10").use { builder.addPaymentMeans(it) }
        builder.addLineItem("دفتر", BigDecimal("2"), "PCE", BigDecimal("50"), BigDecimal("15"),
            VatCategory.Standard)
        builder.build()
    }
}

fun report(signed: SignedInvoice, token: String, secret: String, output: File) =
    Config.create(ENVIRONMENT).use { config ->
        ZatcaClient.create(config).use { client ->
            ProductionCsid.create(ENVIRONMENT, null, token, secret).use { credentials ->
                client.reportSimplifiedInvoice(signed, credentials, "en")
                    .use { handleResponse(it, output) }
            }
        }
    }

fun run(inputPath: String, submit: Boolean) {
    // Read credentials before creating an invoice; never
    // write them into artifacts.
    val certificate = File(required("ZATCA_CERT_PATH")).readText()
    val key = File(required("ZATCA_KEY_PATH")).readText()
    val token = if (submit) required("ZATCA_TOKEN") else ""
    val secret = if (submit) required("ZATCA_SECRET") else ""
    val data = Json.parseToJsonElement(File(inputPath).readText()).jsonObject
    val uuid = UUID.randomUUID().toString()
    val output = File("runs", uuid)
    check(output.mkdirs()) { "Cannot create $output" }
    println("Artifacts: $output")
    val state = mutableMapOf<String, JsonElement>(
        "uuid" to JsonPrimitive(uuid), "invoice_id" to JsonPrimitive(data.text("invoice_id")),
        "stage" to JsonPrimitive("create"), "submitted" to JsonPrimitive(false),
    )
    val saveState = { saveJson(File(output, "state.json"), JsonObject(state)) }
    fun stage(name: String) { state["stage"] = JsonPrimitive(name) }
    saveState()
    try {
        val position = positionAfter(data["last_invoice"])
        state["invoice_counter"] = JsonPrimitive(position.invoiceCounter.toString())
        buildInvoice(data, uuid, position).use { invoice ->
            File(output, "invoice.xml").writeText(invoice.xml)
            println("Created: SAR 100 net + SAR 15 VAT = SAR 115 payable")
            stage("sign")
            InvoiceSigner.fromPem(certificate, key).use { signer -> signer.sign(invoice) }.use { signed ->
                File(output, "signed.xml").writeText(signed.xml)
                state["invoice_hash"] = JsonPrimitive(signed.invoiceHash)
                stage("validate")
                validate(signed, position, output)
                println("Local validation passed; inspect validation.json for warnings")
                if (!submit) {
                    stage("local_only")
                    println("Local run complete. No reporting request sent. Use --submit with sandbox credentials.")
                    return
                }
                stage("report")
                state["submitted"] = JsonPrimitive(true) // Attempted; a failed connection leaves the outcome unknown.
                saveState()
                report(signed, token, secret, output)
                stage("accepted")
            }
        }
    } catch (error: Exception) {
        state["error_type"] = JsonPrimitive(error.javaClass.simpleName)
        if (error is FatooraException) {
            saveJson(File(output, "error.json"), buildJsonObject {
                put("code", error.code)
                put("details", Json.parseToJsonElement(error.detailsJson))
            })
        }
        throw error
    } finally {
        saveState()
    }
}

fun main(args: Array<String>) {
    try {
        var input = "input.json"
        var submit = false
        val rest = args.iterator()
        while (rest.hasNext()) {
            when (val arg = rest.next()) {
                "--submit" -> submit = true // Report to the Integration Sandbox.
                "--input" -> input = rest.next()
                else -> error("Unknown argument: $arg")
            }
        }
        run(input, submit)
    } catch (error: Exception) {
        System.err.println("Stopped: ${error.message}")
        System.err.println("No automatic retry. Inspect saved artifacts before another run.")
        exitProcess(1)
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
gradle -q run
```

**PowerShell**

```powershell
$env:ZATCA_CERT_PATH = "certificate.pem"
$env:ZATCA_KEY_PATH = "private-key.pem"
gradle -q run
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

Follow [get credentials](https://docs.fatoority.com/kotlin/guides/api/#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| Token | `binarySecurityToken` in the final response |
| Secret | `secret` in the final response |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

Keep the practice certificate and key. The sandbox does not issue a final certificate for your own
key: everyone gets this sample, so only its key can sign. In simulation and production you
[sign with the certificate in your credentials](https://docs.fatoority.com/kotlin/guides/api/#use-the-certificate).

## 4. Send it to ZATCA

Set the token and secret:

**Linux, macOS**

```sh
export ZATCA_TOKEN='...'
export ZATCA_SECRET='...'
gradle -q run --args="--submit"
```

**PowerShell**

```powershell
$env:ZATCA_TOKEN = '...'
$env:ZATCA_SECRET = '...'
gradle -q run --args="--submit"
```

When ZATCA accepts the invoice, the last line is:

```text
Sandbox reporting accepted. Keep any warnings in response.json.
```

ZATCA's full response is in `response.json`, next to the invoice. For anything else,
see [what each result means](https://docs.fatoority.com/kotlin/guides/api/#read-the-result) and
[common errors](https://docs.fatoority.com/kotlin/guides/troubleshooting/).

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
some of your code never runs there. Test these parts in [simulation](https://docs.fatoority.com/kotlin/guides/go-live/) before production.

| | The sandbox | Expected in simulation and production | So you cannot test here |
| --- | --- | --- | --- |
| The same invoice twice | Accepts it again, as if it were new | Return HTTP 208 for a clearance and HTTP 409 for a report of a simplified invoice, for 24 hours | What your code does with a [duplicate](https://docs.fatoority.com/kotlin/reference/send-again/), and sending an invoice again after a lost response |
| The cleared invoice | Has the public sample certificate, and a signature that is not from its key | Has ZATCA's signature | [Checking the signature](https://docs.fatoority.com/kotlin/reference/cleared-invoices/) of a cleared invoice. It always fails here. Matching it with your invoice works. |
| The production certificate | The same sample for everyone, whatever key your CSR has | A certificate for the key of your CSR | Signing with your own key and the certificate from your credentials |
| A renewal | Returns the final credentials at once | Returns HTTP 428 with compliance credentials. You run the compliance checks and then ask for the final ones. | The [steps of a renewal](https://docs.fatoority.com/kotlin/reference/credentials/#renewal) |
| An old invoice | A simplified invoice with an issue time 30 hours ago got no warning | Warn with `BR-KSA-98` after 24 hours | That your invoices arrive in time |

The first column is what we saw in sandbox calls with synthetic data in December 2026. ZATCA can change
the sandbox, and does not document these points. The second column is from ZATCA's documents and
announcements, not from calls of our own. The announcement about duplicates only names production. The pages on
[cleared invoices](https://docs.fatoority.com/development/cleared-invoice-evidence/), [renewals](https://docs.fatoority.com/development/renewal-evidence/)
and [credentials](https://docs.fatoority.com/development/binary-security-token-evidence/) have the sources.

## Next

- [Clear a standard (B2B) invoice](https://docs.fatoority.com/kotlin/guides/api/#clear-a-standard-invoice)
- [Go live](https://docs.fatoority.com/kotlin/guides/go-live/)
