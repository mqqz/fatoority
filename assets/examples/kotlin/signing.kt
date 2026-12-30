import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    InvoiceSigner.fromPem(
        File("certificate.pem").readText(),
        File("private-key.pem").readText(),
    ).use { signer ->
        val signed = signer.signXml(File("invoice.xml").readText())
        File("signed.xml").writeText(signed)
    }
    println("Saved signed.xml")
}
