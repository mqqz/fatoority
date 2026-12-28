using System;
using System.Collections.Generic;
using System.Text.Json;

namespace Fatoora;

#nullable enable

/// <summary>Category of a library failure; each value is the stable numeric error code.</summary>
public enum ErrorKind
{
    /// <summary>A caller-supplied value is malformed, out of range or does not fit the client.</summary>
    InvalidInput = 1,
    /// <summary>Input is well-formed but fails invoice, CSR, or schema validation rules.</summary>
    Validation = 2,
    /// <summary>Structured input, such as a properties file or an API response body, could not be parsed.</summary>
    Parse = 3,
    /// <summary>XML could not be serialized, parsed, or processed.</summary>
    Xml = 4,
    /// <summary>Key handling, signing, hashing, or certificate processing failed.</summary>
    Crypto = 5,
    /// <summary>A file or other I/O operation failed.</summary>
    Io = 6,
    /// <summary>The HTTP request or response transport failed.</summary>
    Network = 7,
    /// <summary>The ZATCA API rejected the supplied credentials.</summary>
    Unauthorized = 8,
    /// <summary>An internal invariant error.</summary>
    Internal = 9,
    /// <summary>The ZATCA API returned an error or non-accepted response.</summary>
    Api = 10,
}

/// <summary>
/// Base class of every exception the Fatoora bindings throw for a library failure.
/// Catch a subclass such as <see cref="InvalidInputException"/> to handle one
/// <see cref="ErrorKind"/>; an unknown code throws this class with a <c>null</c>
/// <see cref="Kind"/>.
/// </summary>
/// <remarks>
/// The native error is copied when the exception is created, so there is nothing to
/// dispose, also not for an <see cref="IssuanceValidationException"/>.
/// </remarks>
public class FatooraException : Exception
{
    public FatooraException(string message, int code, string detailsJson = "{}") : base(message)
    {
        Code = code;
        DetailsJson = detailsJson;
    }

    /// <summary>Numeric error code.</summary>
    public int Code { get; }

    /// <summary>The error category, or <c>null</c> for a code this version does not know.</summary>
    public ErrorKind? Kind => Enum.IsDefined(typeof(ErrorKind), Code) ? (ErrorKind)Code : null;

    /// <summary>Structured error details as a JSON object.</summary>
    public string DetailsJson { get; }

    /// <summary>The HTTP status of the response, or <c>null</c> when none arrived.</summary>
    public int? HttpStatus => Detail("http_status") is { ValueKind: JsonValueKind.Number } status ? status.GetInt32() : null;

    /// <summary>
    /// Whether the same request may succeed later without a change: a failed or broken
    /// connection, a timeout, HTTP 429 or HTTP 5xx.
    /// </summary>
    /// <remarks>
    /// It does not say what happened to this request. Unless <see cref="IsUnsent"/> is true,
    /// ZATCA may already have accepted the invoice, so send the same signed XML again. A copy
    /// that you sign again has the same hash, but it is not the document that ZATCA may have.
    /// <para>It is false if a request with an OTP, for first credentials or a renewal, got no
    /// complete answer (the details type <c>api_credentials_response_lost</c>). ZATCA takes an
    /// OTP once, so get a new one.</para>
    /// </remarks>
    public bool IsTransient => Detail("transient") is { ValueKind: JsonValueKind.True };

    /// <summary>
    /// Whether the request certainly never left: it could not be prepared, or no connection
    /// was made. An error that is not from a request, such as one from loading an invoice, is
    /// <c>false</c>. That does not mean that ZATCA received it. If
    /// <see cref="HttpStatus"/> is <c>null</c> too, nobody knows.
    /// </summary>
    public bool IsUnsent => Detail("unsent") is { ValueKind: JsonValueKind.True };

    /// <summary>
    /// Whether ZATCA may have the invoice of this request, and sending the same signed XML
    /// again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was
    /// successful but broke off, is too large, cannot be read, or does not clearly say what
    /// ZATCA decided. If it is too large, raise <see cref="ZatcaClientOptions.MaxResponseBytes"/>
    /// first.
    /// </summary>
    /// <remarks>
    /// <c>false</c> does not mean that the outcome is known, or that there is nothing to send.
    /// A request with <see cref="IsUnsent"/> has nothing to confirm: send it later if
    /// <see cref="IsTransient"/> is true. A standard invoice that was reported with HTTP 409 may
    /// be reported already, but sending it again does not settle that.
    /// Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate
    /// for 24 hours. The library never sends anything again on its own.
    /// </remarks>
    public bool ShouldResendToConfirm => Detail("resend_to_confirm") is { ValueKind: JsonValueKind.True };

    /// <summary>
    /// What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be
    /// read: the same value as <see cref="ValidationResponse.Outcome"/>.
    /// </summary>
    /// <remarks>
    /// A rejection with HTTP 400 is an exception with the outcome
    /// <see cref="InvoiceOutcome.Rejected"/>, and one with HTTP 200 is a response with that
    /// outcome, so ask both in the same way. <see cref="InvoiceOutcome.Unknown"/> means that
    /// ZATCA answered and did not clearly say what it decided.
    /// <c>null</c> means that there is no answer to read: nothing arrived, it broke off, or it
    /// had another error status than 400, whatever its body says. See <see cref="ShouldResendToConfirm"/> and
    /// <see cref="IsTransient"/> then.
    /// </remarks>
    public InvoiceOutcome? Outcome =>
        Detail("outcome") is { ValueKind: JsonValueKind.String } name
            && Enum.TryParse<InvoiceOutcome>(name.GetString(), ignoreCase: true, out var outcome)
            && Enum.IsDefined(outcome) ? outcome : null;

    /// <summary>
    /// How long the server asked to wait, from the <c>Retry-After</c> header, or <c>null</c>.
    /// </summary>
    public TimeSpan? RetryAfter =>
        Detail("retry_after_seconds") is { ValueKind: JsonValueKind.Number } seconds
            ? TimeSpan.FromSeconds(Math.Min(seconds.GetDouble(), uint.MaxValue)) : null;

    private JsonElement? Detail(string name) => Detail(DetailsJson, name);

    private protected static string? Text(string detailsJson, string name) =>
        Detail(detailsJson, name) is { ValueKind: JsonValueKind.String } text ? text.GetString() : null;

    private static JsonElement? Detail(string detailsJson, string name)
    {
        try
        {
            using var details = JsonDocument.Parse(detailsJson);
            return details.RootElement.ValueKind == JsonValueKind.Object
                && details.RootElement.TryGetProperty(name, out var value) ? value.Clone() : null;
        }
        catch (JsonException)
        {
            return null; // An exception made by hand can have any text here.
        }
    }

    internal static FatooraException FromNative(BindingError error)
    {
        using (error)
        {
            if (error.IssuanceReport() is not { } report)
            {
                return FromCode(error.Code, error.Message, error.DetailsJson);
            }
            var findings = PlainData.List(
                error.IssuanceFindingsLen, index => error.IssuanceFinding(index)!, item => new ZatcaFindingData(item));
            return new IssuanceValidationException(error.Message, error.DetailsJson, findings, report);
        }
    }

    /// <summary>Create the subclass that matches <paramref name="code"/>; <see cref="FatooraException"/> for an unknown code.</summary>
    public static FatooraException FromCode(int code, string message, string detailsJson = "{}") => code switch
    {
        (int)ErrorKind.InvalidInput => new InvalidInputException(message, detailsJson),
        (int)ErrorKind.Validation => new ValidationException(message, detailsJson),
        (int)ErrorKind.Parse when Text(detailsJson, "type") == "api_cleared_invoice" =>
            new ClearedInvoiceException(message, detailsJson),
        (int)ErrorKind.Parse => new ParseException(message, detailsJson),
        (int)ErrorKind.Xml => new XmlException(message, detailsJson),
        (int)ErrorKind.Crypto => new CryptoException(message, detailsJson),
        (int)ErrorKind.Io => new IoException(message, detailsJson),
        (int)ErrorKind.Network => new NetworkException(message, detailsJson),
        (int)ErrorKind.Unauthorized => new UnauthorizedException(message, detailsJson),
        (int)ErrorKind.Internal => new InternalException(message, detailsJson),
        (int)ErrorKind.Api when Text(detailsJson, "type") == "api_clearance_disabled" =>
            new ClearanceDisabledException(message, detailsJson),
        (int)ErrorKind.Api => new ApiException(message, detailsJson),
        _ => new FatooraException(message, code, detailsJson),
    };
}

/// <summary>A caller-supplied value is malformed, out of range or does not fit the client (code 1).</summary>
public class InvalidInputException : FatooraException
{
    public InvalidInputException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.InvalidInput, detailsJson) { }
}

/// <summary>Input is well-formed but fails invoice, CSR, or schema validation rules (code 2).</summary>
public class ValidationException : FatooraException
{
    public ValidationException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Validation, detailsJson) { }
}

/// <summary>A signed invoice did not pass <see cref="SignedInvoice.ValidateForIssuance"/> (code 2).</summary>
/// <remarks>The finalizer releases the report, so you do not have to dispose it.</remarks>
public class IssuanceValidationException : ValidationException
{
    internal IssuanceValidationException(
        string message, string detailsJson, IReadOnlyList<ZatcaFindingData> findings, IssuanceReport report)
        : base(message, detailsJson)
    {
        Findings = findings;
        Report = report;
    }

    /// <summary>
    /// Every finding, errors and warnings: those of the profile report, then those of the checks that it does not cover.
    /// </summary>
    public IReadOnlyList<ZatcaFindingData> Findings { get; }

    /// <summary>
    /// The report of the whole run, with the outcome <see cref="IssuanceOutcome.Rejected"/>. Store this one:
    /// its <see cref="IssuanceReport.ProfileReport"/> alone can be valid, if only the counter or the certificate is wrong.
    /// </summary>
    public IssuanceReport Report { get; }
}

/// <summary>Structured input could not be parsed (code 3).</summary>
public class ParseException : FatooraException
{
    public ParseException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Parse, detailsJson) { }
}

/// <summary>
/// The cleared invoice in a response is missing, unreadable or not the submitted one, or its
/// signature could not be verified (code 3).
/// </summary>
/// <remarks>
/// It does not mean that ZATCA rejected the invoice, so do not issue the invoice again.
/// <see cref="ClearedInvoice.VerifySignature"/> sends nothing, so its exception has no
/// <see cref="FatooraException.HttpStatus"/>.
/// </remarks>
public class ClearedInvoiceException : ParseException
{
    public ClearedInvoiceException(string message, string detailsJson = "{}") : base(message, detailsJson) { }

    /// <summary>
    /// What is wrong, such as <c>missing</c> or <c>invoice_hash_mismatch</c>. New reasons can appear in any version.
    /// </summary>
    public string Reason => Text(DetailsJson, "reason") ?? "";

    /// <summary>
    /// The field that differs, such as <c>seller</c>, if <see cref="Reason"/> is <c>field_mismatch</c>, otherwise <c>null</c>.
    /// </summary>
    public string? Field => Text(DetailsJson, "field");
}

/// <summary>XML could not be serialized, parsed, or processed (code 4).</summary>
public class XmlException : FatooraException
{
    public XmlException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Xml, detailsJson) { }
}

/// <summary>Key handling, signing, hashing, or certificate processing failed (code 5).</summary>
public class CryptoException : FatooraException
{
    public CryptoException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Crypto, detailsJson) { }
}

/// <summary>A file or other I/O operation failed (code 6).</summary>
public class IoException : FatooraException
{
    public IoException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Io, detailsJson) { }
}

/// <summary>The HTTP request or response transport failed (code 7).</summary>
public class NetworkException : FatooraException
{
    public NetworkException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Network, detailsJson) { }
}

/// <summary>The ZATCA API rejected the supplied credentials (code 8).</summary>
public class UnauthorizedException : FatooraException
{
    public UnauthorizedException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Unauthorized, detailsJson) { }
}

/// <summary>An internal invariant error (code 9).</summary>
public class InternalException : FatooraException
{
    public InternalException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Internal, detailsJson) { }
}

/// <summary>The ZATCA API returned an error or non-accepted response (code 10).</summary>
public class ApiException : FatooraException
{
    public ApiException(string message, string detailsJson = "{}") : base(message, (int)ErrorKind.Api, detailsJson) { }
}

/// <summary>
/// ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled (code 10).
/// </summary>
/// <remarks>
/// The invoice is neither cleared nor reported. Pass the same signed invoice to
/// <see cref="ZatcaClient.ReportStandardInvoice"/>; the client never does that on its own.
/// Any other HTTP 303 is an <see cref="ApiException"/>. Only the English message is recognised,
/// so do not ask for Arabic messages when you clear.
/// </remarks>
public class ClearanceDisabledException : ApiException
{
    public ClearanceDisabledException(string message, string detailsJson = "{}") : base(message, detailsJson) { }
}
