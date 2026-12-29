import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    val environment = Environment.NonProduction // Credentials must match.
    val token = requireNotNull(System.getenv("ZATCA_TOKEN")) {
        "Set ZATCA_TOKEN first"
    }
    val secret = requireNotNull(System.getenv("ZATCA_SECRET")) {
        "Set ZATCA_SECRET first"
    }
    Config.create(environment).use { config ->
        ZatcaClient.create(config).use { client ->
            ProductionCsid.create(
                environment, null, token, secret,
            ).use { credentials ->
                val xml = File("signed.xml").readText()
                SignedInvoice.fromXml(xml).use { invoice ->
                    client.reportSimplifiedInvoice(
                        invoice, credentials, "en",
                    ).use { response ->
                        response.ensureAccepted()
                        println("Invoice reporting accepted")
                    }
                }
            }
        }
    }
}
