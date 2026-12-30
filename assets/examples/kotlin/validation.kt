import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    val xml = File("invoice.xml").readText()
    if (args.contains("--zatca")) {
        val hash = File("previous-hash.txt").readText().trim()
        val options = ZatcaValidationOptions(previousInvoiceHash = hash)
        Xml.validateZatca(xml, options).use { report ->
            println(report.toJson())
            if (!report.isValid) kotlin.system.exitProcess(1)
        }
    } else {
        Xml.validate(xml)
        println("XSD valid")
    }
}
