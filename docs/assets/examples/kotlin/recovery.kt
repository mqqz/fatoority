import com.fatoora.*
import java.io.File

// --8<-- [start:store]
/** Keeps an answer, also one that broke off or is too large. A database row with six columns works as well. */
fun store(operation: InvoiceOperation, response: ZatcaHttpResponse) {
    File("response.body").writeBytes(response.body().use { it.toByteArray() })
    File("response.txt").writeText(
        "$operation ${response.status} ${response.isComplete} ${response.exceededLimit} ${response.retryAfter?.seconds}")
}

/**
 * Reads the answer again. This needs no client, invoice or credentials. An incomplete answer
 * throws the same kind of exception as before, and never gives the outcome of the part that arrived.
 */
fun load(): ValidationResponse {
    val (operation, status, isComplete, exceededLimit, wait) = File("response.txt").readText().split(" ")
    val body = File("response.body").readBytes()
    // An exception keeps how long the server asked you to wait. A missing
    // value was written as "null".
    val headers = if (wait == "null") emptyMap() else mapOf("Retry-After" to listOf(wait))
    return ZatcaHttpResponse.create(
        status.toInt(), headers, body, isComplete.toBooleanStrict(), exceededLimit.toLongOrNull(),
    ).use {
        ValidationResponse.decodeResponse(InvoiceOperation.valueOf(operation), it)
    }
}
// --8<-- [end:store]

fun main() {
    if (File("response.txt").exists()) {
        load().use { response ->
            println("Outcome: ${response.outcome}")
            response.validationResults().use { results ->
                results.warnings.forEach { println("Warning: ${it.code}") }
            }
        }
    } else {
        // `client.send(request)` gives you ZATCA's
        // answer. We made this one up.
        val body = """{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                       "reportingStatus": "REPORTED"}"""
        ZatcaHttpResponse.create(200, emptyMap(), body.toByteArray()).use {
            store(InvoiceOperation.Reporting, it)
        }
        println("Stored the answer. Run this again to read it.")
    }
}
