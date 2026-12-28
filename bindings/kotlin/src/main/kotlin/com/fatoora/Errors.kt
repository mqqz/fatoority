package com.fatoora

/** Category of a library failure; [code] is the stable numeric error code carried by [FatooraException.code]. */
enum class ErrorKind(val code: Int) {
    /** A caller-supplied value is malformed, out of range or does not fit the client. */
    InvalidInput(1),
    /** Input is well-formed but fails invoice, CSR, or schema validation rules. */
    Validation(2),
    /** Structured input, such as a properties file or an API response body, could not be parsed. */
    Parse(3),
    /** XML could not be serialized, parsed, or processed. */
    Xml(4),
    /** Key handling, signing, hashing, or certificate processing failed. */
    Crypto(5),
    /** A file or other I/O operation failed. */
    Io(6),
    /** The HTTP request or response transport failed. */
    Network(7),
    /** The ZATCA API rejected the supplied credentials. */
    Unauthorized(8),
    /** An internal invariant error. */
    Internal(9),
    /** The ZATCA API returned an error or non-accepted response. */
    Api(10);

    companion object {
        /** The kind for a numeric error code, or `null` for a code this version does not know. */
        @JvmStatic
        fun fromCode(code: Int): ErrorKind? = entries.firstOrNull { it.code == code }
    }
}

/**
 * Base class of every exception the library throws for a native failure.
 *
 * Failures with a known [kind] are thrown as the matching subclass, such as
 * [InvalidInputException] or [NetworkException]; catch `FatooraException` to
 * handle every library failure. An unknown code throws this class with a `null`
 * [kind]. The native error is copied before it is freed, so there is nothing to
 * close, also not for an [IssuanceValidationException].
 */
open class FatooraException @JvmOverloads constructor(val code: Int, override val message: String, val detailsJson: String = "{}") :
    RuntimeException(message) {
    /** The error category, or `null` when [code] is not known to this version. */
    val kind: ErrorKind? get() = ErrorKind.fromCode(code)

    /** The HTTP status of the response, or `null` when none arrived. */
    val httpStatus: Int? get() = topLevelValue(detailsJson, "http_status")?.toIntOrNull()

    /**
     * Whether the same request may succeed later without a change: a failed or broken
     * connection, a timeout, HTTP 429 or HTTP 5xx.
     *
     * It does not say what happened to this request. Unless [isUnsent] is true, ZATCA may
     * already have accepted the invoice, so send the same signed XML again. A copy that you
     * sign again has the same hash, but it is not the document that ZATCA may have.
     *
     * It is false if a request with an OTP, for first credentials or a renewal, got no
     * complete answer (the details type `api_credentials_response_lost`). ZATCA takes an OTP
     * once, so get a new one.
     */
    val isTransient: Boolean get() = topLevelValue(detailsJson, "transient") == "true"

    /**
     * Whether the request certainly never left: it could not be prepared, or no connection
     * was made. An error that is not from a request, such as one from loading an invoice, is
     * `false`. That does not mean that ZATCA received it. If [httpStatus] is `null` too,
     * nobody knows.
     */
    val isUnsent: Boolean get() = topLevelValue(detailsJson, "unsent") == "true"

    /**
     * Whether ZATCA may have the invoice of this request, and sending the same signed XML
     * again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was
     * successful but broke off, is too large, cannot be read, or does not clearly say what
     * ZATCA decided. If it is too large, raise `maxResponseBytes` of the client first.
     *
     * `false` does not mean that the outcome is known, or that there is nothing to send. A
     * request that [isUnsent] has nothing to confirm: send it later if it [isTransient]. A
     * standard invoice that was reported with HTTP 409 may be reported already, but sending
     * it again does not settle that.
     *
     * Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate
     * for 24 hours. The library never sends anything again on its own.
     */
    @get:JvmName("shouldResendToConfirm")
    val shouldResendToConfirm: Boolean get() = topLevelValue(detailsJson, "resend_to_confirm") == "true"

    /**
     * What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be
     * read: the same value as [ValidationResponse.outcome].
     *
     * A rejection with HTTP 400 is an exception with the outcome [InvoiceOutcome.Rejected],
     * and one with HTTP 200 is a response with that outcome, so ask both in the same way.
     * [InvoiceOutcome.Unknown] means that ZATCA answered and did not clearly say what it
     * decided.
     *
     * `null` means that there is no answer to read: nothing arrived, it broke off, or it had
     * another error status than 400, whatever its body says. See [shouldResendToConfirm] and [isTransient]
     * then.
     */
    val outcome: InvoiceOutcome?
        get() = topLevelText(detailsJson, "outcome")?.let { name ->
            InvoiceOutcome.entries.firstOrNull { it.name.equals(name, ignoreCase = true) }
        }

    /** How long the server asked to wait, from the `Retry-After` header, or `null`. */
    val retryAfter: java.time.Duration?
        get() = topLevelValue(detailsJson, "retry_after_seconds")?.toLongOrNull()?.let(java.time.Duration::ofSeconds)

    companion object {
        /** Create the subclass that matches [code]; `FatooraException` for an unknown code. */
        @JvmStatic
        @JvmOverloads
        fun fromCode(code: Int, message: String, detailsJson: String = "{}"): FatooraException =
            when (ErrorKind.fromCode(code)) {
                ErrorKind.InvalidInput -> InvalidInputException(message, detailsJson)
                ErrorKind.Validation -> ValidationException(message, detailsJson)
                ErrorKind.Parse ->
                    if (topLevelText(detailsJson, "type") == "api_cleared_invoice") ClearedInvoiceException(message, detailsJson)
                    else ParseException(message, detailsJson)
                ErrorKind.Xml -> XmlException(message, detailsJson)
                ErrorKind.Crypto -> CryptoException(message, detailsJson)
                ErrorKind.Io -> IoException(message, detailsJson)
                ErrorKind.Network -> NetworkException(message, detailsJson)
                ErrorKind.Unauthorized -> UnauthorizedException(message, detailsJson)
                ErrorKind.Internal -> InternalException(message, detailsJson)
                ErrorKind.Api ->
                    if (topLevelText(detailsJson, "type") == "api_clearance_disabled") ClearanceDisabledException(message, detailsJson)
                    else ApiException(message, detailsJson)
                null -> FatooraException(code, message, detailsJson)
            }
    }
}

/** A caller-supplied value is malformed, out of range or does not fit the client (code 1). */
class InvalidInputException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.InvalidInput.code, message, detailsJson)

/** Input is well-formed but fails invoice, CSR, or schema validation rules (code 2). */
open class ValidationException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Validation.code, message, detailsJson)

/**
 * A signed invoice did not pass [SignedInvoice.validateForIssuance] (code 2).
 *
 * The report is released with the exception, so you do not have to close it.
 */
class IssuanceValidationException internal constructor(
    message: String,
    detailsJson: String,
    /** Every finding, errors and warnings: those of the profile report, then those of the checks that it does not cover. */
    val findings: List<ZatcaFindingData>,
    /**
     * The report of the whole run, with the outcome [IssuanceOutcome.Rejected]. Store this one: its
     * [IssuanceReport.profileReport] alone can be valid, if only the counter or the certificate is wrong.
     */
    val report: IssuanceReport,
) : ValidationException(message, detailsJson)

/** Structured input, such as a properties file or an API response body, could not be parsed (code 3). */
open class ParseException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Parse.code, message, detailsJson)

/**
 * The cleared invoice in a response is missing, unreadable or not the submitted one, or its
 * signature could not be verified (code 3).
 *
 * It does not mean that ZATCA rejected the invoice, so do not issue the invoice again.
 * [ClearedInvoice.verifySignature] sends nothing, so its exception has no [httpStatus].
 */
class ClearedInvoiceException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    ParseException(message, detailsJson) {
    /** What is wrong, such as `missing` or `invoice_hash_mismatch`. New reasons can appear in any version. */
    val reason: String get() = topLevelText(detailsJson, "reason").orEmpty()

    /** The field that differs, such as `seller`, if [reason] is `field_mismatch`, otherwise `null`. */
    val field: String? get() = topLevelText(detailsJson, "field")
}

/** XML could not be serialized, parsed, or processed (code 4). */
class XmlException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Xml.code, message, detailsJson)

/** Key handling, signing, hashing, or certificate processing failed (code 5). */
class CryptoException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Crypto.code, message, detailsJson)

/** A file or other I/O operation failed (code 6). */
class IoException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Io.code, message, detailsJson)

/** The HTTP request or response transport failed (code 7). */
class NetworkException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Network.code, message, detailsJson)

/** The ZATCA API rejected the supplied credentials (code 8). */
class UnauthorizedException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Unauthorized.code, message, detailsJson)

/** An internal invariant error, such as a consumed builder (code 9). */
class InternalException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Internal.code, message, detailsJson)

/** The ZATCA API returned an error or non-accepted response (code 10). */
open class ApiException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    FatooraException(ErrorKind.Api.code, message, detailsJson)

/**
 * ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled
 * (code 10).
 *
 * The invoice is neither cleared nor reported. Pass the same signed invoice to
 * [ZatcaClient.reportStandardInvoice]; the client never does that on its own. Any other HTTP
 * 303 is an [ApiException]. Only the English message is recognised, so do not ask for Arabic
 * messages when you clear.
 */
class ClearanceDisabledException @JvmOverloads constructor(message: String, detailsJson: String = "{}") :
    ApiException(message, detailsJson)

/** A short text without escapes, such as an error type, at the top level of a JSON object. */
private fun topLevelText(json: String, name: String): String? =
    topLevelValue(json, name)?.takeIf { it.startsWith('"') }?.trim('"')

/**
 * The JSON of a number, boolean, null or short text at the top level of a JSON object. Android and the
 * JVM have no JSON parser in common, and the details can hold ZATCA's own JSON deeper down.
 */
internal fun topLevelValue(json: String, name: String): String? {
    var depth = 0
    var position = 0
    while (position < json.length) {
        when (json[position]) {
            '{', '[' -> depth++
            '}', ']' -> depth--
            '"' -> {
                val start = ++position
                while (position < json.length && json[position] != '"') position += if (json[position] == '\\') 2 else 1
                if (position >= json.length) return null
                val text = json.substring(start, position)
                val rest = json.substring(position + 1, minOf(json.length, position + 40)).trimStart()
                if (depth == 1 && text == name && rest.startsWith(":")) {
                    return rest.drop(1).trimStart().takeWhile { it.isLetterOrDigit() || it in "-_\"" }.ifEmpty { null }
                }
            }
        }
        position++
    }
    return null
}
