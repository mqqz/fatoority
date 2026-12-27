import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    val xml = File("invoice.xml").readText()
    if (args.contains("--zatca")) {
        val hash = File("previous-hash.txt").readText().trim()
        Xml.validateZatca(xml, ZatcaValidationOptions(previousInvoiceHash = hash)).use { report ->
            println(report.toJson())
            if (!report.isValid) kotlin.system.exitProcess(1)
        }
    } else {
        Xml.validate(xml)
        println("XSD valid")
    }
}
