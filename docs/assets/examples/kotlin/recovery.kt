import com.fatoora.*
import java.io.File

// --8<-- [start:store]
/** Keeps an answer, also one that broke off. A database row with four columns works as well. */
fun store(operation: InvoiceOperation, response: ZatcaHttpResponse) {
    File("response.body").writeBytes(response.body().use { it.toByteArray() })
    File("response.txt").writeText("$operation ${response.status} ${response.isComplete}")
}

/**
 * Reads the answer again. This needs no client, invoice or credentials. An answer that broke
 * off throws an exception, and never gives the outcome of the part that arrived.
 */
fun load(): ValidationResponse {
    val (operation, status, isComplete) = File("response.txt").readText().split(" ")
    val body = File("response.body").readBytes()
    return ZatcaHttpResponse.create(status.toInt(), emptyMap(), body, isComplete.toBooleanStrict()).use {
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
        // `client.send(request)` gives you ZATCA's answer. We made this one up.
        val body = """{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                       "reportingStatus": "REPORTED"}"""
        ZatcaHttpResponse.create(200, emptyMap(), body.toByteArray()).use {
            store(InvoiceOperation.Reporting, it)
        }
        println("Stored the answer. Run this again to read it.")
    }
}
