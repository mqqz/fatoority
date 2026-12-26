import com.fatoora.*
import java.io.File
import java.math.BigInteger

// --8<-- [start:store]
/** Keeps an answer. A database row with three columns works as well. */
fun store(operation: InvoiceOperation, status: Int, body: ByteArray) {
    File("response.body").writeBytes(body)
    File("response.txt").writeText("$operation $status")
}

/** Reads the answer again. This needs no client, invoice or credentials. */
fun load(): ValidationResponse {
    val (operation, status) = File("response.txt").readText().split(" ")
    return ValidationResponse.decodeResponse(
        InvoiceOperation.valueOf(operation), status.toInt(), File("response.body").readBytes())
}
// --8<-- [end:store]

fun main() {
    if (File("response.txt").exists()) {
        load().use { response ->
            println("Outcome: ${response.outcome}")
            response.validationResults().use { results ->
                for (i in 0 until results.warningLen.toInt()) {
                    results.warningMessage(BigInteger.valueOf(i.toLong())).use { println("Warning: ${it.code}") }
                }
            }
        }
    } else {
        // This is where your HTTP client gets ZATCA's answer. We made this one up.
        val body = """{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                       "reportingStatus": "REPORTED"}"""
        store(InvoiceOperation.Reporting, 200, body.toByteArray())
        println("Stored the answer. Run this again to read it.")
    }
}
