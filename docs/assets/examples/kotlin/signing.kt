import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    InvoiceSigner.fromPem(File("certificate.pem").readText(), File("private-key.pem").readText()).use { signer ->
        File("signed.xml").writeText(signer.signXml(File("invoice.xml").readText()))
    }
    println("Saved signed.xml")
}
