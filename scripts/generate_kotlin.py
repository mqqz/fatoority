#!/usr/bin/env python3
"""Generate the raw Diplomat API and its Java-friendly owning facade."""

import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile

import bridge_lists
import deprecations

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "bindings/kotlin/generated"
FFI = ROOT / "fatoora-ffi/src"

BIG_DECIMAL = "java.math.BigDecimal"

# Decimal text crosses the FFI as plain strings; the facade exposes BigDecimal.
# Parameters are keyed by (class, raw method) and must name every argument the
# FFI parses with `decimal(...)` (checked against fatoora-ffi in check_decimals).
DECIMAL_INPUTS = {
    ("Adjustment", "amount"): {"value"},
    ("Adjustment", "percentOf"): {"base", "percent"},
    ("Adjustment", "suppliedAmount"): {"value"},
    ("AllowanceCharge", "new_"): {"amount", "rate"},
    ("AllowanceCharge", "withPercentage"): {"base", "percent"},
    ("InvoiceBuilder", "addAllowance"): {"rate"},
    ("InvoiceBuilder", "addCharge"): {"rate"},
    ("InvoiceBuilder", "addLineItem"): {"quantity", "unitPrice", "vatRate"},
    ("InvoiceBuilder", "addTaxExemption"): {"rate"},
    ("InvoiceBuilder", "setPayableRoundingAmount"): {"amount"},
    ("InvoiceBuilder", "setPrepaidAmount"): {"amount"},
    ("InvoiceBuilder", "setTaxCurrency"): {"amount"},
    ("InvoiceLineItem", "new_"): {"quantity", "unitPrice", "rate"},
    ("LineItemBuilder", "setInvoicedQuantity"): {"value"},
    ("LineItemBuilder", "setItemGrossPrice"): {"value"},
    ("LineItemBuilder", "setItemNetPrice"): {"value"},
    ("LineItemBuilder", "setItemPriceBaseQuantity"): {"value"},
    ("LineItemBuilder", "setItemPriceDiscount"): {"value"},
    ("LineItemBuilder", "setLineAmountWithVat"): {"value"},
    ("LineItemBuilder", "setLineNetAmount"): {"value"},
    ("LineItemBuilder", "setLineVatAmount"): {"value"},
    ("LineItemBuilder", "setVatRate"): {"value"},
    ("VatBreakdown", "new_"): {"rate", "taxableAmount", "taxAmount"},
}
# Getters whose text is a core Decimal rendered with `to_string()`.
DECIMAL_OUTPUTS = {
    "Adjustment": {"baseAmount", "percentage", "value"},
    "AllowanceCharge": {"amount", "baseAmount", "percentage", "rate"},
    "InvoiceData": {"invoiceLevelCharge", "invoiceLevelDiscount", "taxCurrencyAmount"},
    "InvoiceLineItem": {
        "itemGrossPrice", "itemPriceBaseQuantity", "itemPriceDiscount", "quantity",
        "grossAmount", "totalAmount", "unitPrice", "vatAmount", "vatRate",
    },
    "InvoiceTotals": {
        "allowanceTotal", "chargeTotal", "lineExtension", "payableAmount",
        "payableRoundingAmount", "prepaidAmount", "taxAmount", "taxInclusive",
        "taxableAmount",
    },
    "VatBreakdown": {"rate", "taxAmount", "taxableAmount"},
}
# Millisecond FFI arguments the facade takes as a java.time.Duration (plus a
# kotlin.time.Duration overload), keyed by (class, raw method):
# {raw parameter: facade parameter}. The KDoc replaces the FFI's millisecond one.
DURATION_INPUTS = {
    ("ZatcaClient", "withTimeout"): {"timeoutMs": "timeout"},
}
# Whole seconds the FFI returns, keyed by (class, raw method): the facade property, a
# java.time.Duration, and its KDoc.
DURATION_OUTPUTS = {
    ("ZatcaHttpResponse", "retryAfterSeconds"): ("retryAfter", """/**
 * How long the server asks you to wait, from the `Retry-After` header, or `null` when it
 * does not say.
 */
"""),
}
DURATION_DOCS = {
    ("ZatcaClient", "withTimeout"): """/**
 * Create a client whose requests fail with a network error once they take
 * longer than [timeout], from connecting until the response body is read.
 * The timeout is rounded up to whole milliseconds.
 *
 * @throws IllegalArgumentException if [timeout] is zero, negative, or longer
 *   than 4294967.295 seconds (`UInt.MAX_VALUE` milliseconds).
 */
""",
}
# RFC 3339 arguments the facade takes as a java.time.OffsetDateTime, keyed by
# (class, raw method). The KDoc replaces the FFI's.
TIME_INPUTS = {
    ("InvoiceBuilder", "setIssueDatetimeRfc3339"): {"value"},
    ("SignedInvoice", "validateForIssuance"): {"evaluatedAt"},
    ("InvoiceSigner", "signAt"): {"signingTime"},
    ("InvoiceSigner", "signXmlAt"): {"signingTime"},
    ("FinalizedInvoice", "beginSigningAt"): {"signingTime"},
    ("Xml", "beginSigningAt"): {"signingTime"},
}
# The same words for each function that signs at a time from the caller.
def _signing_time_doc(base: str) -> str:
    return f"""/**
 * [{base}] at a time that you give instead of the time of the system clock, for an
 * application that decides with another clock, such as its database, and for tests.
 *
 * @param signingTime The certificate must be valid then, and it is the signing time in the
 *   invoice, which states it in UTC and whole seconds.
 * @throws FatooraException if the certificate is not valid at [signingTime], and as [{base}].
 */
"""
TIME_DOCS = {
    ("InvoiceSigner", "signAt"): _signing_time_doc("sign"),
    ("InvoiceSigner", "signXmlAt"): _signing_time_doc("signXml"),
    ("FinalizedInvoice", "beginSigningAt"): _signing_time_doc("beginSigning"),
    ("Xml", "beginSigningAt"): _signing_time_doc("beginSigning"),
    ("InvoiceBuilder", "setIssueDatetimeRfc3339"): """/**
 * Set the time of issue. The invoice states [value] in Riyadh time and whole seconds,
 * whatever its offset. A fraction of a second is dropped, not rounded.
 */
""",
    ("SignedInvoice", "validateForIssuance"): """/**
 * Check the invoice strictly, as the last step before you issue and send it.
 *
 * Runs every stage of the local ZATCA profile that applies, and checks that the invoice
 * has the counter and previous hash of [position], and that the signing certificate
 * has the VAT number of the seller (the buyer, if self-billed), permits this type of
 * invoice and is within its validity period. A certificate that states no VAT number
 * or no invoice types gives a warning.
 *
 * Success does not mean that ZATCA accepts the invoice.
 *
 * @param evaluatedAt The time for the time-dependent rules and the certificate, now if null.
 * @throws IssuanceValidationException if a check finds an error, with every finding.
 */
""",
}
# KDoc that names the Kotlin exceptions, keyed by (class, raw method). It replaces the FFI's.
METHOD_DOCS = {
    ("ValidationResponse", "decodeResponse"): """/**
 * Decode the response to [operation], for example one stored before a restart, with
 * [ZatcaHttpResponse.create].
 *
 * The result is the same as from the client or the prepared request. A status or operation
 * inside the body is ignored. An incomplete response is never accepted and never a duplicate.
 *
 * @throws NetworkException if the body matters and is not complete. For other statuses, such
 *   as HTTP 503, the exception is that of the status.
 */
""",
    ("ComplianceCsid", "decodeResponse"): """/**
 * Decode the response to a request for compliance credentials, for example one stored before a
 * restart, with [ZatcaHttpResponse.create].
 *
 * The result is the same as from the client or the prepared request. [environment] is the one
 * the request went to: the response does not say it. The body has the token and secret, so
 * protect it like the credentials.
 *
 * @throws NetworkException if the body has the credentials and is not complete.
 */
""",
    ("ProductionCsid", "decodeResponse"): """/**
 * Decode the response to a first request for production credentials, for example one stored
 * before a restart, with [ZatcaHttpResponse.create]. Decode a renewal with
 * [RenewalOutcome.decodeResponse] instead.
 *
 * The result is the same as from the client or the prepared request. [environment] is the one
 * the request went to: the response does not say it. The body has the token and secret, so
 * protect it like the credentials.
 *
 * @throws NetworkException if the body has the credentials and is not complete.
 */
""",
    ("ZatcaClient", "renewCsid"): """/**
 * Renew production credentials with a new CSR and one-time password.
 *
 * @param acceptLanguage The language of ZATCA's messages: `en`, also for null, or `ar`, with
 *   or without a region.
 * @throws InvalidInputException if [acceptLanguage] is another language.
 */
""",
    ("ZatcaClient", "prepareRenewCsid"): """/**
 * Prepare [renewCsid] for [send] or your own HTTP code.
 *
 * @param acceptLanguage The language of ZATCA's messages: `en`, also for null, or `ar`, with
 *   or without a region.
 * @throws InvalidInputException if [acceptLanguage] is another language.
 */
""",
    ("ZatcaClient", "reportSimplifiedInvoice"): """/**
 * Report a simplified invoice.
 *
 * @param acceptLanguage The language of ZATCA's messages: `en`, also for null, or `ar`, with
 *   or without a region.
 * @throws InvalidInputException if [acceptLanguage] is another language.
 */
""",
    ("ZatcaClient", "prepareReportSimplifiedInvoice"): """/**
 * Prepare [reportSimplifiedInvoice] for [send] or your own HTTP code.
 *
 * @param acceptLanguage The language of ZATCA's messages: `en`, also for null, or `ar`, with
 *   or without a region.
 * @throws InvalidInputException if [acceptLanguage] is another language.
 */
""",
    ("ZatcaClient", "clearStandardInvoice"): """/**
 * Clear a standard invoice, credit note or debit note.
 *
 * Only the English message that clearance is disabled is recognised, so leave
 * [acceptLanguage] null, or `en`.
 *
 * @throws ClearanceDisabledException if ZATCA says that clearance is disabled. Then pass the
 *   same invoice to [reportStandardInvoice].
 */
""",
    ("ZatcaClient", "reportStandardInvoice"): """/**
 * Report a standard invoice, credit note or debit note while ZATCA has disabled
 * clearance. The response has no cleared invoice.
 *
 * Use it only after [clearStandardInvoice] threw a [ClearanceDisabledException] for this
 * invoice, and pass the same signed invoice.
 *
 * HTTP 409 is an [ApiException] here: ZATCA describes it as a duplicate only for simplified
 * invoices. The invoice may already be reported, so read the message.
 *
 * @param acceptLanguage The language of ZATCA's messages: `en`, also for null, or `ar`, with
 *   or without a region.
 * @throws InvalidInputException if [acceptLanguage] is another language.
 */
""",
    ("ZatcaClient", "prepareClearStandardInvoice"): """/**
 * Prepare [clearStandardInvoice] for [send] or your own HTTP code. Leave [acceptLanguage]
 * null, or `en`: a [ClearanceDisabledException] is only recognised in English.
 */
""",
    ("ZatcaClient", "prepareReportStandardInvoice"): """/**
 * Prepare [reportStandardInvoice] for [send] or your own HTTP code. Use it only after the
 * clearance of this invoice threw a [ClearanceDisabledException].
 *
 * @param acceptLanguage The language of ZATCA's messages: `en`, also for null, or `ar`, with
 *   or without a region.
 * @throws InvalidInputException if [acceptLanguage] is another language.
 */
""",
}
# Raw methods the facade exposes under an idiomatic name, with their KDoc,
# keyed by (class, raw method).
RENAMED_METHODS = {
    ("Bytes", "asSlice"): ("toByteArray", """/**
 * Returns a copy of the bytes. The array is independent of this owner and
 * stays valid after it is closed.
 */
"""),
    ("InvoiceBuilder", "setIssueDatetimeRfc3339"): ("setIssueDatetime", TIME_DOCS["InvoiceBuilder", "setIssueDatetimeRfc3339"]),
} | {("ZatcaClient", f"send{kind}Request"): ("send", f"""/**
 * Send a prepared request once and return the response as it arrived, whatever its status
 * is. Store it, then pass it to [{kind}Request.decodeResponse].
 *
 * @throws NetworkException if no response arrived. If [FatooraException.isUnsent] is false,
 *   ZATCA may have received the request.
 */
""") for kind in ("Compliance", "Invoice", "Production", "Renewal")}
# Raw methods behind a factory in FACTORIES, private under this name.
PRIVATE_METHODS = {
    ("Xml", "validateZatcaWithPreviousInvoiceHash"): "validateZatcaWithPreviousInvoiceHash",
    ("ZatcaHttpResponse", "addHeader"): "addHeader",
    ("ZatcaHttpResponse", "markIncomplete"): "markIncomplete",
    ("ZatcaHttpResponse", "markTooLarge"): "markTooLarge",
    ("ZatcaHttpResponse", "new_"): "createWithoutHeaders",
}
# The exact value of an object as text, with which its plain copy becomes the object again.
# The facade has no such methods: the generated `<Class>Data` calls the raw ones.
JSON_METHODS = {"toJson", "fromJson"}
# Raw classes whose facade is written by hand in src/main/kotlin. `Name(raw)`
# converts the ones that a raw method returns, as it does for the generated classes.
HANDWRITTEN = {"RenewalOutcome", "ZatcaClientBuilder"}
# Functions added to a companion object. The one of ZatcaClient is for Kotlin only: Java would
# see a mangled name because of kotlin.time.Duration, and has ZatcaClientBuilder instead.
FACTORIES = {
    "Xml": """/**
 * Run ZATCA's validation rules locally and report every finding.
 *
 * An invoice with errors does not throw: check [ZatcaValidationReport.isValid].
 */
@JvmStatic
@JvmOverloads
fun validateZatca(xml: String, options: ZatcaValidationOptions? = null): ZatcaValidationReport =
    validateZatcaWithPreviousInvoiceHash(xml, options?.previousInvoiceHash, options?.evaluatedAt?.let(::timeText))""",
    "ZatcaHttpResponse": """/**
 * A response that you received with your own HTTP client or stored, or for a test. Pass it
 * to `decodeResponse` of the request, or of [ValidationResponse], [ComplianceCsid],
 * [ProductionCsid] or [RenewalOutcome]. With its headers, an exception has [FatooraException.retryAfter], which `decode(status, body)` cannot know.
 *
 * @param headers The values of each header, such as `response.headers().map()` of the Java
 *   HTTP client or `response.headers.toMultimap()` of OkHttp. The null key that
 *   `HttpURLConnection` has for the status line is left out.
 * @param isComplete Set this to `false` if part of the body is missing, because the connection
 *   broke, for example.
 * @param exceededLimit The limit in bytes, if the body was not read to the end because it is
 *   larger: the [exceededLimit] of a response that you stored. The response is not complete then.
 */
@JvmStatic
@JvmOverloads
fun create(
    status: Int, headers: Map<out String?, List<String>>, body: ByteArray, isComplete: Boolean = true,
    exceededLimit: Long? = null,
): ZatcaHttpResponse {
    val response = createWithoutHeaders(status, body)
    try {
        for ((name, values) in headers) {
            if (name != null) values.forEach { response.addHeader(name, it) }
        }
        if (exceededLimit != null) response.markTooLarge(exceededLimit)
        else if (!isComplete) response.markIncomplete()
        return response
    } catch (error: Throwable) {
        response.close()
        throw error
    }
}""",
    "ZatcaClient": """/**
 * Create a client with your own settings. Name the ones you need; the others keep
 * their defaults.
 *
 * @param timeout Limits each whole request, from connecting until the response is
 *   read. After a timeout ZATCA may still have processed it. The default is 60 seconds.
 * @param connectTimeout Limits making a connection, with the DNS lookup and the TLS
 *   handshake. It counts towards [timeout]. The default is 10 seconds.
 * @param maxResponseBytes Limits the size of a response. Reading stops at the limit, and
 *   the request throws a [NetworkException]. The default is 16 MiB.
 * @param endpoint Sends the requests, with the credentials and invoices in them, to
 *   another address: a test server, or a gateway that you are allowed to use. A
 *   production client only takes an `https` address, or `http` to this machine.
 * @param proxy Sends every request through this HTTP proxy, whatever the proxy settings
 *   of the system are. The URL can have a user name and password. A production client
 *   does not take a proxy together with an `http` endpoint.
 * @param useProxy Set this to `false` to always connect directly: neither [proxy] nor
 *   the proxy of the system is used.
 * @param disableSandboxClearance Makes the sandbox answer every clearance as if ZATCA had
 *   disabled clearance, to try what your application does then. It changes nothing at ZATCA.
 * @throws IllegalArgumentException if a timeout is zero, negative, or longer than
 *   4294967.295 seconds, or [maxResponseBytes] is not from 1 to 4294967295. Timeouts are
 *   rounded up to whole milliseconds.
 * @throws InvalidInputException if the endpoint or the proxy cannot be used, or
 *   [disableSandboxClearance] is set for simulation or production.
 */
@JvmSynthetic
fun create(
    config: Config,
    timeout: kotlin.time.Duration? = null,
    connectTimeout: kotlin.time.Duration? = null,
    maxResponseBytes: Long? = null,
    endpoint: String? = null,
    proxy: String? = null,
    useProxy: Boolean = true,
    disableSandboxClearance: Boolean = false,
): ZatcaClient = createClient(
    config, timeout?.let { timeoutMillis(javaDuration(it)) },
    connectTimeout?.let { timeoutMillis(javaDuration(it), "connectTimeout") },
    maxResponseBytes?.let { responseLimit(it) }, endpoint, proxy, useProxy,
    disableSandboxClearance,
)""",
}
BYTES_TO_LIST = """/** Copy all the values. The arrays stay valid after [close]. */
fun toList(): List<ByteArray> = nativeCall(listOf(this)) {
    plainList(raw.len()) { Bytes(unwrap(raw.get(it))).use(Bytes::toByteArray) }
}"""
# Zero-argument accessors with these prefixes are conversions or operations,
# not properties.
VERB_PREFIXES = ("to", "as", "into", "with", "build", "ensure", "compute")
VERBS = {"len", "isEmpty"}


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(part.title() for part in rest)


DEPRECATED = deprecations.by_name(camel)
UNREPLACED = deprecations.unreplaced(camel)


def check_decimals():
    """Fail when the FFI parses a decimal argument the facade still types as String."""
    parsed = set()
    for path in FFI.glob("*.rs"):
        owner = method = None
        for line in path.read_text().splitlines():
            if m := re.match(r"\s*impl (\w+)", line):
                owner = m.group(1)
            if m := re.match(r"\s*pub fn (\w+)", line):
                method = "new_" if m.group(1) == "new" else camel(m.group(1))
            for argument in re.findall(r"decimal\(\s*(\w+)\s*,", line):
                if owner and method and owner != "ffi":
                    parsed.add((owner, method, camel(argument)))
    declared = {(o, m, a) for (o, m), args in DECIMAL_INPUTS.items() for a in args}
    missing = parsed - declared
    if missing:
        raise SystemExit(f"Decimal FFI arguments missing from DECIMAL_INPUTS: {sorted(missing)}")


def kdoc(content, position, indent):
    """Return the KDoc block that immediately precedes position, re-indented."""
    before = content[:position].rstrip()
    if not before.endswith("*/"):
        return ""
    start = before.rfind("/**")
    lines = [line.strip() for line in before[start:].splitlines()]
    body = [lines[0]] + [(" " + line if line.startswith("*") else " * " + line) for line in lines[1:]]
    return "\n".join(indent + line for line in body) + "\n"


def list_properties(owner, getters, docs):
    """The lists of a class: {length method: Kotlin declarations}."""
    result = {}
    for entry in (e for e in bridge_lists.LISTS if e.owner == owner):
        length, item, name = camel(entry.length), camel(entry.item), camel(entry.name)
        native = getters[item].removeprefix("Result<").removesuffix(">")
        element = "String" if native == "String" else f"{native}Data"
        call = f"unwrap(raw.{item}(it))"
        read = call if native == "String" else f"{native}({call}).use(::{element})"
        include = ""
        if entry.kind:
            method, variant = entry.kind
            include = f", {{ unwrap(raw.{camel(method)}(it)).name == \"{variant}\" }}"
        result.setdefault(length, []).append(f"""{kdoc_text(docs(owner, entry.name), "The items are copies: they stay valid after [close], and have nothing to close.")}\
val {name}: List<{element}>
    get() = nativeCall(listOf(this)) {{
        {name}Copy ?: plainList(raw.{length}(){include}) {{ {read} }}.also {{ {name}Copy = it }}
    }}
private var {name}Copy: List<{element}>? = null""")
    return result


def copy_overload(static, exposed, pairs, returns):
    """The method for plain copies in place of the objects, or None if it takes no such object.
    `pairs`: [(parameter, facade type)]."""
    copies = {n: t for n, t in pairs if t in bridge_lists.DATA}
    if not copies:
        return None
    if any(t.endswith("?") for _, t in pairs if t.rstrip("?") in bridge_lists.DATA):
        raise SystemExit(f"{exposed}: null would fit both the object and its copy")
    declared = ", ".join(f"{n}: {t}Data" if n in copies else f"{n}: {t}" for n, t in pairs)
    call = f"{exposed}({', '.join(f'{n}Object' if n in copies else n for n, _ in pairs)})"
    for n in reversed(copies):
        call = f"{n}.toNative().use {{ {n}Object -> {call} }}"
    objects = " and ".join(f"[{t}]" for t in dict.fromkeys(copies.values()))
    doc = kdoc_text(f"Like the other `{exposed}`, for {'copies' if len(copies) > 1 else 'a copy'} of {objects},"
                    " such as an item of a list.")
    return (doc + ("@JvmStatic\n" if static else "")
            + f"fun {exposed}({declared}): {returns} =\n    {call}")


def data_class(name, members, items, docs, has_json):
    """A plain copy of a class. `members`: {method: (facade type, whether it is a property)}, without
    parameters. `items`: {item method of a list: facade type}."""
    lists = {camel(e.length) for e in bridge_lists.LISTS if e.owner == name}
    fields = []
    for method, (ty, is_property) in members.items():
        base, optional = ty.rstrip("?"), "?" if ty.endswith("?") else ""
        if method in lists:
            continue
        if base in bridge_lists.DATA:
            if base == name:
                continue  # A changed copy of the object itself.
            fields.append((method, f"{base}Data{optional}", f"native.{method}(){optional}.use(::{base}Data)"))
        elif not is_property:
            raise SystemExit(f"{name}.{method}: unexpected member of a plain copy")
        elif base == "java.math.BigInteger":
            fields.append((method, "Int", f"native.{method}.intValueExact()"))
        else:
            fields.append((method, ty, f"native.{method}"))
    snake = {method: re.sub(r"([A-Z])", r"_\1", method).lower() for method, *_ in fields}
    for entry in (e for e in bridge_lists.LISTS if e.owner == name):
        element = items[camel(entry.item)]
        element = element if element == "String" else f"{element}Data"
        snake[camel(entry.name)] = entry.name
        fields.append((camel(entry.name), f"List<{element}>", f"native.{camel(entry.name)}"))
    names = [field for field, *_ in fields]
    # Not in `fields`: equality compares what you can read.
    json = f"""    private val json: String = nativeCall(listOf(native)) {{ unwrap(native.raw.toJson()) }}

    internal fun toNative(): {name} = nativeCall(emptyList()) {{ {name}(unwrap(com.fatoora.raw.{name}.fromJson(json))) }}

""" if has_json else ""
    text = f"""// Generated by scripts/generate_kotlin.py; do not edit.
package com.fatoora

{kdoc_text(docs(name, None), f"Plain data copied from [{name}], with nothing to close.")}\
class {name}Data internal constructor(native: {name}) {{
"""
    for field, ty, value in fields:
        doc = kdoc_text(docs(name, snake[field]))
        annotation = f'@get:JvmName("{field}")\n' if re.match(r"has[A-Z]", field) else ""
        text += "    " + f"{doc}{annotation}val {field}: {ty} = {value}".replace("\n", "\n    ") + "\n\n"
    return text + json + f"""    private val fields: List<Any?> get() = listOf({", ".join(names)})

    override fun equals(other: Any?): Boolean = other is {name}Data && fields == other.fields

    override fun hashCode(): Int = fields.hashCode()

    override fun toString(): String =
        "{name}Data({", ".join(f"{field}=${field}" for field in names)})"
}}
"""


def kdoc_text(*paragraphs):
    lines = "\n\n".join(paragraphs).splitlines()
    if len(lines) == 1:
        return f"/** {lines[0]} */\n"
    return "/**\n" + "".join(f" * {line}".rstrip() + "\n" for line in lines) + " */\n"


def facade(sources):
    bridge_lists.check()
    docs = bridge_lists.documentation()
    replaced_by_list = {(owner, camel(method)): " or ".join(map(camel, names))
                        for (owner, method), names in bridge_lists.deprecated().items()}
    list_only = {(owner, camel(method)) for owner, method in bridge_lists.LIST_ONLY}
    owner, *old = bridge_lists.BYTES_LIST
    replaced_by_list |= {(owner, method): "toList()" for method in old}
    owners = {p.stem for p in sources if "internal val handle: Pointer" in sources[p]}
    public = owners - {"BindingError"}
    if missing := (HANDWRITTEN | set(FACTORIES)) - public:
        raise SystemExit(f"Unknown handwritten classes: {sorted(missing)}")
    # Raw enums are mirrored in com.fatoora by name, so facade signatures never
    # expose com.fatoora.raw types.
    enums = {}
    for path, content in sources.items():
        match = re.search(r"^enum class (\w+)(?:\(val inner: Int\))? \{\n(.*?);", content, re.M | re.S)
        if match:
            enums[match.group(1)] = (
                re.findall(r"^    (\w+)(?:\(-?\d+\))?,?$", match.group(2), re.M),
                [
                    (m.group(1), m.group(2), kdoc(content, m.start(), "    "))
                    for m in re.finditer(r"^    fun (\w+)\(\): (\w+) \{", content, re.M)
                    if m.group(1) != "toNative"
                ],
                kdoc(content, match.start(), ""),
            )
    seen_inputs = set()
    seen_outputs = set()
    seen_durations = set()
    seen_times = set()
    seen_docs = set()
    seen_renames = set()
    seen_private = set()
    seen_deprecated = set()

    def managed(ty, decimal=False):
        if ty.endswith("?"):
            return managed(ty[:-1], decimal) + "?"
        if decimal:
            return BIG_DECIMAL
        return {
            "UByte": "Int",
            "UShort": "Int",
            "UInt": "Long",
            "ULong": "java.math.BigInteger",
            "UByteArray": "ByteArray",
        }.get(ty, ty)

    def argument(name, ty, decimal=False):
        if decimal:
            return f"{name}?.let(::decimalText)" if ty.endswith("?") else f"decimalText({name})"
        if ty.rstrip("?") in enums:
            raw = f"com.fatoora.raw.{ty.rstrip('?')}.valueOf"
            return f"{name}?.let {{ {raw}(it.name) }}" if ty.endswith("?") else f"{raw}({name}.name)"
        if ty.endswith("?") and managed(ty) != ty:
            return f"{name}?.let {{ value -> {argument('value', ty[:-1], decimal)} }}"
        if ty.rstrip("?") in public:
            return name + ("?.raw" if ty.endswith("?") else ".raw")
        return {
            "String": f"checkedText({name})",
            "String?": f"{name}?.let(::checkedText)",
            "UByte": f"checkedUnsigned({name}.toLong(), 255).toUByte()",
            "UShort": f"checkedUnsigned({name}.toLong(), 65535).toUShort()",
            "UInt": f"checkedUnsigned({name}, 4294967295L).toUInt()",
            "ULong": f"checkedCounter({name})",
            "UByteArray": f"{name}.asUByteArray()",
        }.get(ty, name)

    def result(expr, ty, decimal=False):
        if decimal:
            return f"{expr}?.let(::decimalOf)" if ty.endswith("?") else f"decimalOf({expr})"
        if ty.rstrip("?") in enums:
            value = f"{ty.rstrip('?')}.valueOf"
            return f"{expr}?.let {{ {value}(it.name) }}" if ty.endswith("?") else f"{value}({expr}.name)"
        if ty.endswith("?") and managed(ty) != ty:
            return f"{expr}?.let {{ value -> {result('value', ty[:-1], decimal)} }}"
        if ty.rstrip("?") in public:
            return f"{expr}?.let(::{ty[:-1]})" if ty.endswith("?") else f"{ty}({expr})"
        return {
            "UByte": f"{expr}.toInt()",
            "UShort": f"{expr}.toInt()",
            "UInt": f"{expr}.toLong()",
            "ULong": f"java.math.BigInteger({expr}.toString())",
            "UByteArray": f"{expr}.toByteArray()",
        }.get(ty, expr)

    def is_value(ty):
        # Copied values are safe to read as properties; owners stay explicit calls.
        return managed(ty).rstrip("?") in {
            "String", BIG_DECIMAL, "Boolean", "Int", "Long", "java.math.BigInteger",
        } | set(enums)

    def is_property(method, pairs, ty, is_static):
        return (
            not is_static
            and not pairs
            and ty != "Unit"
            and method not in VERBS
            and not re.match(rf"(?:{'|'.join(VERB_PREFIXES)})[A-Z]", method)
            and method not in VERB_PREFIXES
            and is_value(ty)
        )

    def getter_annotations(method):
        # Kotlin already maps isX to a Java isX() getter; keep hasX() and shouldX() natural too.
        if re.match(r"(?:has|should)[A-Z]", method):
            return [f'@get:JvmName("{method}")']
        return []

    output = {}
    for path, content in sources.items():
        name = path.stem
        if name not in public - HANDWRITTEN:
            continue
        properties = []
        methods = []
        statics = []
        members = list(re.finditer(
            r"^(    |        )fun (\w+)\(([^\n]*)\): ([^\n{]+) \{", content, re.M
        ))
        getters = {m.group(2): m.group(4).strip() for m in members if len(m.group(1)) == 4 and not m.group(3)}
        lists = list_properties(name, {m.group(2): m.group(4).strip() for m in members}, docs)
        plain_members, item_types = {}, {}
        # `x_present`/`x` pairs: a fallible optional string the FFI cannot return
        # as Option<()>; the facade merges them into one nullable `x` and hides
        # `xPresent`.
        optional_pairs = {
            m for m, ret in getters.items()
            if ret == "Result<String>" and getters.get(m + "Present") in {"Boolean", "Result<Boolean>"}
        }
        hidden = {m + "Present" for m in optional_pairs}
        for match in members:
            indent, method, params, ret = match.groups()
            if method == "finalize" or method in hidden:
                continue
            if name in bridge_lists.DATA and method in JSON_METHODS:
                continue
            is_static = len(indent) == 8
            doc = kdoc(content, match.start(), "")
            pairs = (
                [tuple(x.split(": ", 1)) for x in params.split(", ")] if params else []
            )
            ret = ret.strip()
            fallible = ret.startswith("Result<")
            ty = ret[7:-1] if fallible else ret
            decimal_args = DECIMAL_INPUTS.get((name, method), set())
            durations = DURATION_INPUTS.get((name, method), {})
            if durations:
                if {n: t for n, t in pairs if n in durations} != {n: "UInt" for n in durations}:
                    raise SystemExit(f"{name}.{method} has no UInt argument(s) {sorted(durations)}")
                seen_durations.add((name, method))
                doc = DURATION_DOCS[(name, method)]
            times = TIME_INPUTS.get((name, method), set())
            if times:
                if not {t for n, t in pairs if n in times} <= {"String", "String?"} or not times <= {n for n, _ in pairs}:
                    raise SystemExit(f"{name}.{method} has no text argument(s) {sorted(times)}")
                seen_times.add((name, method))
                doc = TIME_DOCS[(name, method)]
            unknown = decimal_args - {n for n, _ in pairs}
            if unknown:
                raise SystemExit(f"{name}.{method} has no decimal argument(s) {sorted(unknown)}")
            if decimal_args:
                seen_inputs.add((name, method))
            decimal_out = method in DECIMAL_OUTPUTS.get(name, set()) and not pairs and not is_static
            if decimal_out:
                if ty.rstrip("?") != "String":
                    raise SystemExit(f"{name}.{method} returns {ty}, not decimal text")
                seen_outputs.add((name, method))
            # Default only trailing optional arguments, so Java overloads stay unambiguous.
            optional = len(pairs)
            while optional and pairs[optional - 1][1].endswith("?"):
                optional -= 1
            guards = ([] if is_static else ["this"]) + [
                n for n, t in pairs if t.rstrip("?") in public
            ]
            if (name, method) in METHOD_DOCS:
                doc = METHOD_DOCS[(name, method)]
                seen_docs.add((name, method))
            # Avoid Kotlin keyword escapes in Java source: new_ becomes create.
            exposed = "create" if method == "new_" else method
            if (name, method) in RENAMED_METHODS:
                exposed, doc = RENAMED_METHODS[(name, method)]
                seen_renames.add((name, method))

            private = PRIVATE_METHODS.get((name, method))
            if private:
                exposed, doc = private, ""
                seen_private.add((name, method))

            decl = ", ".join(
                (
                    f"{durations[n]}: java.time.Duration" if n in durations
                    else f"{n}: java.time.OffsetDateTime{'?' if t.endswith('?') else ''}" if n in times
                    else f"{n}: {managed(t, n in decimal_args)}"
                ) + (" = null" if i >= optional else "")
                for i, (n, t) in enumerate(pairs)
            )
            args = ", ".join(
                f"timeoutMillis({durations[n]})" if n in durations
                else (f"{n}?.let(::timeText)" if t.endswith("?") else f"timeText({n})") if n in times
                else argument(n, t, n in decimal_args)
                for n, t in pairs
            )
            call = f"{'com.fatoora.raw.' + name if is_static else 'raw'}.{method}({args})"
            if fallible:
                call = f"unwrap({call})"
            returns = managed(ty, decimal_out)
            value = result(call, ty, decimal_out)
            if method in optional_pairs:
                has = method + "Present"
                present = f"raw.{has}()" if getters[has] == "Boolean" else f"unwrap(raw.{has}())"
                ty, returns = ty + "?", returns + "?"
                value = f"if ({present}) {value} else null"
            body = f"nativeCall(listOfNotNull({', '.join(guards)})) {{\n    {value}\n}}"
            if replacement := DEPRECATED.get((name, method)):
                seen_deprecated.add((name, method))
                # Kotlin and Java call a verb such as computeX() as a method.
                verb = is_static or not is_property(replacement, pairs, ty, is_static)
                target = f"{replacement}({', '.join(n for n, _ in pairs)})" if verb else replacement
                doc = (f"/** The former name of [{replacement}]. */\n"
                       f'@Deprecated("Renamed to {replacement}", ReplaceWith("{target}"))\n')
            if advice := UNREPLACED.get((name, method)):
                seen_deprecated.add((name, method))
                doc = f'/** Deprecated: {advice} */\n@Deprecated("{advice}")\n'
            if replacement := replaced_by_list.get((name, method)):
                properties.extend(lists.pop(method, []))
                if (name, method) in list_only:
                    continue
                doc += f'@Deprecated("Use {replacement}")\n'
            if not is_static and not pairs:
                plain_members[method] = (returns, is_property(method, pairs, ty, is_static))
            elif not is_static:
                item_types[method] = returns
            if seconds := DURATION_OUTPUTS.get((name, method)):
                seen_durations.add((name, method))
                if ty != "UInt?":
                    raise SystemExit(f"{name}.{method} returns {ty}, not optional seconds")
                method, doc = seconds
                returns = "java.time.Duration?"
                body = (f"nativeCall(listOfNotNull(this)) {{\n"
                        f"    {call}?.let {{ java.time.Duration.ofSeconds(it.toLong()) }}\n}}")
            if is_property(method, pairs, ty, is_static):
                lines = getter_annotations(method)
                lines.append(f"val {method}: {returns}")
                lines.append(f"    get() = {body.replace(chr(10), chr(10) + '    ')}")
                properties.append(doc + "\n".join(lines))
                continue
            lines = []
            if is_static and not private:
                lines.append("@JvmStatic")
            if optional < len(pairs) and not private:
                lines.append("@JvmOverloads")
            lines.append(f"{'private ' if private else ''}fun {exposed}({decl}): {returns} = {body}")
            (statics if is_static else methods).append(doc + "\n".join(lines))
            overload = None if private else copy_overload(
                is_static, exposed, [(n, managed(t, n in decimal_args)) for n, t in pairs], returns)
            if overload:
                (statics if is_static else methods).append(overload)
            if durations:
                # Kotlin-only overload: value-class parameters mangle the JVM name.
                kotlin_decl = decl
                for facade_name in durations.values():
                    kotlin_decl = kotlin_decl.replace(
                        f"{facade_name}: java.time.Duration", f"{facade_name}: kotlin.time.Duration"
                    )
                forwarded = ", ".join(
                    f"javaDuration({durations[n]})" if n in durations else n for n, _ in pairs
                )
                (statics if is_static else methods).append(
                    f"/** [{exposed}] taking a [kotlin.time.Duration]. */\n"
                    f"@JvmSynthetic\nfun {exposed}({kotlin_decl}): {returns} = {exposed}({forwarded})"
                )
        if name == bridge_lists.BYTES_LIST[0]:
            methods.append(BYTES_TO_LIST)
        if name in bridge_lists.DATA:
            output[Path("facade/com/fatoora") / f"{name}Data.kt"] = (
                data_class(name, plain_members, item_types, docs, "toJson" in getters).encode())
        if name in FACTORIES:
            statics.append(FACTORIES[name])
        # A class renamed for Kotlin keeps the native name of its functions.
        destroy = re.search(r"\bfatoora_\w+_destroy\b", content).group()
        text = f"""// Generated by scripts/generate_kotlin.py; do not edit.
@file:OptIn(ExperimentalUnsignedTypes::class)
package com.fatoora

{kdoc(content, content.index(f"class {name} internal constructor"), "")}class {name} internal constructor(internal val raw: com.fatoora.raw.{name}) : NativeResource() {{
    init {{
        check(raw.owned && raw.selfEdges.isEmpty()) {{ "Facade requires an independent owned handle" }}
        raw.owned = false
        val handle = raw.handle
        attach {{ com.fatoora.raw.{name}.lib.{destroy}(handle) }}
    }}
"""
        if statics:
            text += (
                "    companion object {\n"
                + "\n\n".join(
                    "        " + m.replace("\n", "\n        ") for m in statics
                )
                + "\n    }\n"
            )
        members = properties + methods
        if members:
            text += "\n" + "\n\n".join("    " + m.replace("\n", "\n    ") for m in members) + "\n"
        text += "}\n"
        output[Path("facade/com/fatoora") / f"{name}.kt"] = text.encode()
    missing_inputs = set(DECIMAL_INPUTS) - seen_inputs
    missing_outputs = {(o, m) for o, ms in DECIMAL_OUTPUTS.items() for m in ms} - seen_outputs
    missing_durations = (set(DURATION_INPUTS) | set(DURATION_OUTPUTS)) - seen_durations
    missing_renames = set(RENAMED_METHODS) - seen_renames
    deprecations.require_all(seen_deprecated, DEPRECATED | UNREPLACED)
    if missing_renames:
        raise SystemExit(f"renamed raw methods not found: {sorted(missing_renames)}")
    if missing_private := set(PRIVATE_METHODS) - seen_private:
        raise SystemExit(f"Unknown private methods: {sorted(missing_private)}")
    if missing_docs := set(METHOD_DOCS) - seen_docs:
        raise SystemExit(f"Unknown documented methods: {sorted(missing_docs)}")
    if missing_times := set(TIME_INPUTS) - seen_times:
        raise SystemExit(f"Unknown time methods: {sorted(missing_times)}")
    if missing_durations:
        raise SystemExit(f"Unknown duration methods: {sorted(missing_durations)}")
    if missing_inputs or missing_outputs:
        raise SystemExit(f"Unknown decimal methods: {sorted(missing_inputs | missing_outputs)}")
    for name, (variants, enum_methods, doc) in sorted(enums.items()):
        body = ", ".join(variants)
        if enum_methods:
            members = []
            for method, ty, method_doc in enum_methods:
                expression = result(f"com.fatoora.raw.{name}.valueOf(name).{method}()", ty)
                members.append(
                    f"{method_doc}    val {method}: {managed(ty)}\n        get() = {expression}"
                )
            body += ";\n\n" + "\n\n".join(members) + "\n"
            text = f"{doc}enum class {name} {{\n    {body}}}\n"
        else:
            text = f"{doc}enum class {name} {{ {body} }}\n"
        output[Path("facade/com/fatoora") / f"{name}.kt"] = (
            "// Generated by scripts/generate_kotlin.py; do not edit.\npackage com.fatoora\n\n" + text
        ).encode()
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    check_decimals()
    tool = os.environ.get(
        "DIPLOMAT_TOOL_KOTLIN",
        str(
            ROOT
            / ".tools/diplomat-kotlin/bin"
            / ("diplomat-tool.exe" if os.name == "nt" else "diplomat-tool")
        ),
    )
    with tempfile.TemporaryDirectory() as directory:
        subprocess.run(
            [
                tool,
                "--entry",
                "fatoora-ffi/src/lib.rs",
                "--config",
                "lib_name=raw",
                "--config",
                "kotlin.domain=com.fatoora",
                "--config",
                "kotlin.dylib_name=fatoora_ffi",
                "--config",
                "kotlin.use_finalizers_not_cleaners=true",
                "kotlin",
                directory,
            ],
            cwd=ROOT,
            check=True,
        )
        raw = {
            p: p.read_text()
            for p in (Path(directory) / "src/main/kotlin").rglob("*.kt")
        }
        if not raw:
            raise SystemExit("Kotlin generator produced no sources")
        sources = {
            Path("raw/com/fatoora/raw") / p.name: ("\n".join(line.rstrip() for line in s.splitlines()).rstrip() + "\n").encode()
            for p, s in raw.items()
        }
        sources.update(facade(raw))
        existing = {p.relative_to(OUTPUT): p.read_bytes() for p in OUTPUT.rglob("*.kt")}
        if args.check:
            if sources != existing:
                raise SystemExit(
                    "Stale Kotlin bindings; run scripts/generate_kotlin.py"
                )
        else:
            for obsolete in existing.keys() - sources.keys():
                (OUTPUT / obsolete).unlink()
            for name, content in sources.items():
                (OUTPUT / name).parent.mkdir(parents=True, exist_ok=True)
                (OUTPUT / name).write_bytes(content)


if __name__ == "__main__":
    main()
