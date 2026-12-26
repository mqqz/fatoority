// One simplified invoice: create, sign, validate, report, inspect the result.
import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.math.BigInteger
import java.time.Instant
import java.time.temporal.ChronoUnit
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

fun messages(count: BigInteger, get: (BigInteger) -> ValidationMessage) = buildJsonArray {
    for (index in 0 until count.toInt()) {
        get(index.toBigInteger()).use {
            addJsonObject {
                put("code", it.code)
                put("message", it.message)
            }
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
            put("info", messages(results.infoLen, results::infoMessage))
            put("warnings", messages(results.warningLen, results::warningMessage))
            put("errors", messages(results.errorLen, results::errorMessage))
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

/** Check the invoice strictly and keep the report, or every finding if a check fails. */
fun validate(signed: SignedInvoice, position: ChainPosition, output: File) {
    val file = File(output, "validation.json")
    try {
        signed.validateForIssuance(position).use { validated ->
            validated.report().use { file.writeText(it.toJson()) }
        }
    } catch (error: IssuanceValidationException) {
        file.writeText(error.detailsJson)
        throw error
    }
}

fun buildInvoice(data: JsonObject, uuid: String, position: ChainPosition): FinalizedInvoice {
    val seller = data.getValue("seller").jsonObject
    return InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
        builder.setId(data.text("invoice_id"))
        builder.setUuid(uuid)
        builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString())
        builder.setCurrency("SAR")
        builder.setChainPosition(position)
        builder.setVatCategory(VatCategory.Standard)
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
                client.reportSimplifiedInvoice(signed, credentials, ClearanceMode.Disabled, "en")
                    .use { handleResponse(it, output) }
            }
        }
    }

fun run(inputPath: String, submit: Boolean) {
    // Read credentials before creating an invoice; never write them into artifacts.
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
