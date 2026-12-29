import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    val text = File("csr.properties").readText()
    CsrProperties.fromStr(text).use { properties ->
        SigningKey.generate().use { key ->
            properties.build(key, Environment.NonProduction).use { csr ->
                File("csr.pem").writeText(csr.toPem())
                File("key.pem").writeText(key.toPem())
            }
        }
    }
    println("Saved csr.pem and key.pem")
}
