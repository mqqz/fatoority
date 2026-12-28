using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.Json;
using System.Xml.Linq;
using System.Threading;
using System.Threading.Tasks;
using Fatoora;

static void Check(bool value, string message)
{
    if (!value) throw new Exception(message);
}
static void Throws<T>(Action action) where T : Exception
{
    try { action(); } catch (T) { return; }
    throw new Exception($"Expected {typeof(T).Name}");
}
static void NotUsable(Action action, string reason, string? field = null, int? status = null)
{
    try { action(); }
    catch (ParseException error)
    {
        Check(error is ClearedInvoiceException problem && problem.Kind == ErrorKind.Parse
            && (problem.Reason, problem.Field, problem.HttpStatus) == (reason, field, status), "Cleared invoice problem: " + reason);
        return;
    }
    throw new Exception("Expected a ClearedInvoiceException: " + reason);
}
static void NativeError(Action action, int code, string? message = null)
{
    try { action(); }
    catch (FatooraException error)
    {
        Check(error.Code == code, $"Error code: {error.Code} != {code}");
        Check(error.Kind == (ErrorKind)code, "Error kind");
        Check(error.GetType() == FatooraException.FromCode(code, "").GetType(), $"Exception type: {error.GetType().Name}");
        Check(error.GetType().Name == $"{error.Kind}Exception", $"Exception type: {error.GetType().Name}");
        if (message != null) Check(error.Message.Contains(message), "Unexpected error message");
        using var details = JsonDocument.Parse(error.DetailsJson);
        Check(details.RootElement.ValueKind == JsonValueKind.Object, "Error details object");
        return;
    }
    throw new Exception("Expected native error");
}
static string QrCodeOf(string signedXml)
{
    using var signed = SignedInvoice.FromXml(signedXml);
    return signed.QrCode;
}

// An answer that the application stored: its status and its whole body.
static ZatcaHttpResponse Answered(ushort status, byte[] body) => ZatcaHttpResponse.Create(status, [], body);
static byte[] Copy(Bytes bytes)
{
    using (bytes) return bytes.ToArray();
}
var root = args[0];
using var absent = Address.Create("SA", "الرياض", "Street", "1234", "12345", null, null, null);
Check(absent.City == "الرياض", "UTF-8 round trip");
Check(absent.AdditionalStreet is null, "Null optional string");
using var present = Address.Create("SA", "Riyadh", "Street", "1234", "12345", "", null, "حي العليا");
Check(present.AdditionalStreet == "" && present.District == "حي العليا", "Optional string round trip");
Check(present.Province is null, "Null optional string return");
using (var withProvince = present.WithProvince("منطقة الرياض"))
    Check(withProvince.Province == "منطقة الرياض", "Optional string return");
foreach (var invalid in new[] { "\uD800", "\uDC00" })
{
    Throws<EncoderFallbackException>(() => Address.Create("SA", invalid, "s", "1234", "12345", null, null, null));
    Throws<EncoderFallbackException>(() => Address.Create("SA", "c", "s", "1234", "12345", invalid, null, null));
}
NativeError(() => Address.Create("XX", "a", "b", "1", "1", null, null, null), 1, "Invalid country code");
NativeError(() => Address.Create("SA", "bad\0city", "s", "1234", "12345", null, null, null), 1, "NUL");
foreach (var kind in Enum.GetValues<ErrorKind>())
{
    var mapped = FatooraException.FromCode((int)kind, "m");
    Check(mapped.GetType().Name == $"{kind}Exception" && mapped.Kind == kind && mapped.Code == (int)kind, $"Exception for {kind}");
}
var unknown = FatooraException.FromCode(99, "future", "{\"type\":\"future\"}");
Check(unknown.GetType() == typeof(FatooraException) && unknown.Kind == null && unknown.DetailsJson == "{\"type\":\"future\"}", "Unknown error code");
absent.Dispose(); absent.Dispose();
Throws<ObjectDisposedException>(() => _ = absent.City);

using var key = SigningKey.Generate();
var pem = key.ToPem();
using var restored = SigningKey.FromPem(pem);
Check(restored.ToPem() == pem, "PEM round trip");
var der = Copy(key.ToDer());
using var restoredDer = SigningKey.FromDer(der);
Check(restoredDer.ToPem() == pem, "DER round trip");
using var bytes = key.ToDer();
var copy = bytes.ToArray();
Check(copy.SequenceEqual(der) && !ReferenceEquals(copy, bytes.ToArray()), "Independent byte copies");
bytes.Dispose();
Check(copy.SequenceEqual(der), "Copy survives owner disposal");
Throws<ObjectDisposedException>(() => bytes.ToArray());
key.Dispose();
Throws<ObjectDisposedException>(() => key.ToPem());
NativeError(() => SigningKey.FromDer(new byte[] { 1, 2 }), 1);
NativeError(() => SigningKey.FromPem("invalid key"), 1); // Matches the errors example.

// Decimals cross the boundary exactly and independent of the current culture.
var culture = System.Globalization.CultureInfo.CurrentCulture;
System.Globalization.CultureInfo.CurrentCulture = new System.Globalization.CultureInfo("de-DE");
using (var line = InvoiceLineItem.Create("item", 1.50m, "PCE", 0.0000000000000000000000000001m, 15m, VatCategory.Standard))
{
    Check(line.Quantity == 1.5m && line.UnitPrice == 0.0000000000000000000000000001m && line.VatRate == 15m, "Decimal round trip");
    Check(line.ItemGrossPrice is null && line.VatCategory == VatCategory.Standard, "Optional decimal and enum properties");
}
using (var percent = Adjustment.PercentOf(-1234567890.123456789m, 12.5m))
    Check(percent.BaseAmount == -1234567890.123456789m && percent.Percentage == 12.5m, "Optional decimal round trip");
using (var rebate = Adjustment.PercentOf(250m, 10m))
using (var supplied = rebate.SuppliedAmount(25m))
    Check(rebate.Percentage == 10m && supplied.Value == 25m, "Supplied adjustment amount");
System.Globalization.CultureInfo.CurrentCulture = culture;

using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Standard, null, null, null, null);
NativeError(() => builder.Build(), 2);
NativeError(() => builder.SetId("again"), 1, "consumed");

var corpus = Path.Combine(root, "fatoora-core/tests/fixtures/sdk-parity");
using var signer = InvoiceSigner.FromDer(File.ReadAllBytes(Path.Combine(corpus, "credentials/certificate.der")), File.ReadAllBytes(Path.Combine(corpus, "credentials/private-key.der")));
using (var signerCertificate = signer.Certificate())
    Check(Copy(signerCertificate.ToDer()).SequenceEqual(File.ReadAllBytes(Path.Combine(corpus, "credentials/certificate.der"))), "Certificate fixture");
using (var invoice = SignedInvoice.FromXml(File.ReadAllText(Path.Combine(corpus, "cases/standard-invoice/sdk-signed.xml")))) // Counter 7.
using (var first = ChainPosition.First())
using (var next = ChainPosition.AfterInvoice(invoice))
using (var stored = ChainPosition.After(7, invoice.InvoiceHash))
{
    using (var data = invoice.Data())
        Check(first.InvoiceCounter == 1 && first.PreviousInvoiceHash == data.PreviousInvoiceHash, "First chain position");
    Check(next.InvoiceCounter == 8 && next.PreviousInvoiceHash == invoice.InvoiceHash, "Next chain position");
    Check(stored.InvoiceCounter == 8 && stored.PreviousInvoiceHash == next.PreviousInvoiceHash, "Position after stored values");
    NativeError(() => ChainPosition.After(0, invoice.InvoiceHash), 2);
    NativeError(() => ChainPosition.After(ulong.MaxValue, invoice.InvoiceHash), 2);
    NativeError(() => ChainPosition.After(1, first.PreviousInvoiceHash), 2);
    NativeError(() => invoice.EnsureChainPosition(first), 2, "InvoiceCounter");
    using var conflicting = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Standard, null, null, null, null);
    conflicting.SetChainPosition(next);
    conflicting.SetInvoiceCounter(7);
    NativeError(() => conflicting.Build(), 2, "InvoiceCounter: Mismatch");
}
{
    var issuedXml = File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/issuance/first-invoice.xml"));
    var time = new DateTimeOffset(2026, 9, 23, 12, 0, 0, TimeSpan.FromHours(3));
    using var issued = SignedInvoice.FromXml(issuedXml);
    using var first = ChainPosition.First();
    using var second = ChainPosition.AfterInvoice(issued);
    using (var validated = issued.ValidateForIssuance(first, time))
    using (var checkedInvoice = validated.Invoice())
    using (var whole = validated.Report())
    using (var report = whole.ProfileReport())
    {
        Check(checkedInvoice.Xml == issuedXml, "Validated invoice keeps its exact XML");
        Check(whole.Outcome == IssuanceOutcome.Passed && whole.AdditionalFindings.Count == 0, "Issuance outcome");
        using (var stored = JsonDocument.Parse(whole.ToJson()))
            Check(stored.RootElement.GetProperty("outcome").GetString() == "passed"
                && stored.RootElement.GetProperty("profile_report").GetProperty("is_valid").GetBoolean(), "Issuance report as JSON");
        Check(!typeof(IssuanceReport).GetMembers().Any(member => member.Name is "AdditionalFinding" or "AdditionalFindingsLen"),
            "Additional findings are only a list");
        Check(report.IsValid && DateTimeOffset.Parse(report.EvaluatedAt) == time, "Issuance report");
        Check(validated.Warnings.Count > 0 && validated.Warnings.All(w => w.Severity == Severity.Warning), "Issuance warnings");
        Check(validated.Warnings.SequenceEqual(report.Stages.SelectMany(stage => stage.Findings)), "Issuance warnings are those of the report");
        Check(!typeof(LocallyValidatedInvoice).GetMembers().Any(member => member.Name is "Warning" or "WarningsLen"),
            "Issuance warnings are only a list");
    }
    using (var now = issued.ValidateForIssuance(first))
    using (var whole = now.Report())
    using (var report = whole.ProfileReport())
        Check((DateTimeOffset.UtcNow - DateTimeOffset.Parse(report.EvaluatedAt)).Duration() < TimeSpan.FromMinutes(1), "Current time is the default");
    (string[] Codes, bool ProfileIsValid, string[] Additional) Refused(ChainPosition position, DateTimeOffset at)
    {
        try { issued.ValidateForIssuance(position, at).Dispose(); }
        catch (IssuanceValidationException error)
        {
            Check(error is ValidationException && error.Kind == ErrorKind.Validation, "Issuance exception kind");
            Check(error.DetailsJson.Contains("issuance_validation"), "Issuance exception details");
            Check(error.Report.Outcome == IssuanceOutcome.Rejected, "Issuance exception outcome");
            using var profile = error.Report.ProfileReport();
            return (error.Findings.Where(f => f.Severity == Severity.Error).Select(f => f.Code).ToArray(), profile.IsValid,
                error.Report.AdditionalFindings.Select(f => f.Code).ToArray());
        }
        throw new Exception("Expected an IssuanceValidationException");
    }
    var chain = Refused(second, time);
    Check(chain.Codes.SequenceEqual(new[] { "PIH_MISMATCH", "ICV_MISMATCH" }) && !chain.ProfileIsValid, "Issuance chain findings");
    Check(chain.Additional.SequenceEqual(new[] { "ICV_MISMATCH" }), "Issuance counter finding is additional");
    var expired = Refused(first, time.AddYears(10));
    // The profile is satisfied here, so only the report of the run says why it failed.
    Check(expired.Codes.SequenceEqual(new[] { "CERTIFICATE_EXPIRED" }) && expired.ProfileIsValid, "Issuance certificate finding");
    Check(expired.Additional.SequenceEqual(new[] { "CERTIFICATE_EXPIRED" }), "Issuance certificate finding is additional");
}
{
    var submissionJson = File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/submissions/standard-credit-0.8.0.json"));
    using var parsed = JsonDocument.Parse(submissionJson);
    using var earlier = SignedInvoice.FromSubmissionJson(submissionJson);
    Check(earlier.ToXmlBase64() == parsed.RootElement.GetProperty("invoice").GetString(), "Submission of an earlier release");
    Check(earlier.InvoiceHash == parsed.RootElement.GetProperty("invoiceHash").GetString(), "Hash of an earlier release");
    NativeError(() => SignedInvoice.FromSubmissionJson(submissionJson.Replace(earlier.InvoiceHash, "other")).Dispose(), 1, "`invoiceHash` does not match");
    NativeError(() => SignedInvoice.FromSubmissionJson("{}").Dispose(), 1, "submission JSON");
}
{
    // Two-phase signing: the deterministic software signature stands in for an HSM.
    var certDer = File.ReadAllBytes(Path.Combine(corpus, "credentials/certificate.der"));
    var keyDer = File.ReadAllBytes(Path.Combine(corpus, "credentials/private-key.der"));
    var unsigned = File.ReadAllText(Path.Combine(corpus, "cases/simplified-invoice/input.xml"));
    using var certificate = Certificate.FromDer(certDer);
    Check(Copy(certificate.ToDer()).SequenceEqual(certDer), "Certificate DER round trip");
    using (var fromPem = Certificate.FromPem(certificate.ToPem()))
        Check(fromPem.Subject == certificate.Subject, "Certificate PEM round trip");
    Check(certificate.Issuer.Contains("PRZEINVOICESCA4-CA"), "Certificate issuer");
    Check(certificate.NotAfter == "2029-01-09T09:19:30+00:00", "Certificate not after");
    Check(certificate.VatNumber == "399999999900003" && certificate.InvoiceTypes == "1100", "Certificate ZATCA fields");
    Check(certificate.PermitsStandardInvoices && certificate.PermitsSimplifiedInvoices, "Certificate permissions");
    NativeError(() => Certificate.FromDer(new byte[] { 1, 2, 3 }).Dispose(), 1);
    var token = File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/certs/zatca_cert_b64.txt")).Trim();
    using (var issuedCompliance = ComplianceCsid.Create(ZatcaEnvironment.NonProduction, null, token, "secret"))
    using (var issuedProduction = ProductionCsid.Create(ZatcaEnvironment.NonProduction, null, token, "secret"))
    using (var fromCompliance = issuedCompliance.Certificate())
    using (var fromProduction = issuedProduction.Certificate())
    using (var fromToken = Certificate.FromBinarySecurityToken(token))
        foreach (var issued in new[] { fromCompliance, fromProduction, fromToken })
            Check(Copy(issued.ToDer()).SequenceEqual(certDer), "Certificate of the credentials");
    using (var opaque = ProductionCsid.Create(ZatcaEnvironment.NonProduction, null, "opaque-token", "secret"))
        NativeError(() => opaque.Certificate().Dispose(), 1, "binary security token");
    PublicKey certificateKey;
    using (var closing = Certificate.FromDer(certDer))
        certificateKey = closing.PublicKey();
    using (certificateKey)
    {
        // The key outlives its certificate. PKCS#8 for secp256k1 ends with the same point.
        var spki = Copy(certificateKey.ToSpkiDer());
        Check(Copy(certificateKey.ToSec1()).SequenceEqual(keyDer[^65..]), "Public key of the certificate");
        using var fromSpkiDer = PublicKey.FromSpkiDer(spki);
        using var fromSpkiPem = PublicKey.FromSpkiPem(certificateKey.ToSpkiPem());
        using var fromSec1 = PublicKey.FromSec1(Copy(certificateKey.ToSec1()));
        foreach (var readBack in new[] { fromSpkiDer, fromSpkiPem, fromSec1 })
            Check(Copy(readBack.ToSpkiDer()).SequenceEqual(spki), "Public key round trip");
    }
    using (var p256 = Certificate.FromPem(File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/certs/synthetic_p256.pem"))))
        NativeError(() => p256.PublicKey().Dispose(), 1, "secp256k1");
    using (var signingKey = SigningKey.FromDer(keyDer))
    using (var created = InvoiceSigner.Create(certificate, signingKey))
        Check(QrCodeOf(created.SignXml(unsigned)) == QrCodeOf(signer.SignXml(unsigned)), "InvoiceSigner.Create signs");
    using (var otherKey = SigningKey.Generate())
        NativeError(() => InvoiceSigner.Create(certificate, otherKey).Dispose(), 1, "does not match");
    {
        // Issue 164: the caller gives the time, so two signings are the same.
        var at = new DateTimeOffset(2026, 12, 23, 12, 0, 0, TimeSpan.FromHours(3));
        var fixedXml = signer.SignXmlAt(unsigned, at);
        Check(fixedXml.Contains("2026-12-23T09:00:00"), "The signing time is the given time");
        Check(signer.SignXmlAt(unsigned, at.ToUniversalTime()) == fixedXml, "Signing at a time is repeatable");
        Check(signer.SignXmlAt(unsigned, at.AddSeconds(1)) != fixedXml, "Another time is another signature");
        using var atInvoice = FinalizedInvoice.FromXml(unsigned);
        using var atPending = atInvoice.BeginSigningAt(certificate, at);
        using var atXmlPending = Xml.BeginSigningAt(atInvoice.Xml, certificate, at);
        Check(atPending.Prehash().SequenceEqual(atXmlPending.Prehash()), "Prehash at a time");
        using var atSigned = signer.SignAt(atInvoice, at);
        Check(atSigned.SigningTime == "2026-12-23T09:00:00", "SignAt uses the given time");
        NativeError(() => signer.SignXmlAt(unsigned, new DateTimeOffset(1999, 1, 1, 0, 0, 0, TimeSpan.Zero)), 1);
        // The invoice states whole seconds, but the certificate is checked at the exact time.
        Check(signer.SignXmlAt(unsigned, at.AddTicks(9_999_999)) == fixedXml, "A fraction of a second is not in the invoice");
        var end = new DateTimeOffset(2029, 1, 9, 9, 19, 30, TimeSpan.Zero);
        signer.SignXmlAt(unsigned, end);
        NativeError(() => signer.SignXmlAt(unsigned, end.AddTicks(1)), 1, "expired");
    }

    // Two signings differ only in the time. The QR code has the hash, signature and key.
    string softwareQrCode;
    byte[] softwareSignature;
    using (var finalized = FinalizedInvoice.FromXml(unsigned))
    using (var softwareSigned = signer.Sign(finalized))
    {
        softwareQrCode = softwareSigned.QrCode;
        softwareSignature = Convert.FromBase64String(softwareSigned.Signature);
    }
    using (var pending = Xml.BeginSigning(unsigned, certificate))
    {
        var prehash = pending.Prehash();
        var expectedPrehash = System.Security.Cryptography.SHA256.HashData(Convert.FromBase64String(Xml.ComputeInvoiceHash(unsigned)));
        Check(prehash.SequenceEqual(expectedPrehash), "Prehash is SHA-256 of the invoice hash");
        Check(QrCodeOf(pending.FinishDer(softwareSignature)) == softwareQrCode, "XML two-phase signing");
        NativeError(() => pending.FinishDer(softwareSignature), 1, "consumed");
        Check(pending.Prehash().SequenceEqual(prehash), "Prehash readable after finish");
    }
    using (var finalized = FinalizedInvoice.FromXml(unsigned))
    {
        using (var failed = finalized.BeginSigning(certificate))
            NativeError(() => failed.FinishRaw(new byte[10]), 1, "64 bytes");
        using var retry = finalized.BeginSigning(certificate);
        using var externallySigned = retry.FinishDer(softwareSignature);
        Check(externallySigned.QrCode == softwareQrCode, "Invoice two-phase signing after retry");
    }
    using (var properties = CsrProperties.FromStr(File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties"))))
    using (var signingKey = SigningKey.FromDer(keyDer))
    using (var expectedCsr = properties.Build(signingKey, ZatcaEnvironment.Production))
    {
        // PKCS#8 for secp256k1 ends with the 65-byte uncompressed public point.
        using var publicKey = PublicKey.FromSec1(keyDer[^65..]);
        using var pending = properties.BeginSigning(publicKey, ZatcaEnvironment.Production);
        Check(pending.Prehash().Length == 32, "CSR prehash length");
        NativeError(() => pending.FinishDer(new byte[] { 0x30 }), 1);
        NativeError(() => pending.FinishDer(new byte[] { 0x30 }), 1, "consumed");
        NativeError(() => PublicKey.FromSpkiDer(new byte[] { 1 }).Dispose(), 1);
    }
}
using var config = Config.Create(ZatcaEnvironment.NonProduction);
Check(config.Env == ZatcaEnvironment.NonProduction, "Environment round trip");
using var client = ZatcaClient.Create(config);
ZatcaClient.WithTimeout(config, TimeSpan.FromSeconds(30)).Dispose();
ZatcaClient.WithTimeout(config, TimeSpan.FromTicks(1)).Dispose(); // Rounds up to 1 ms.
ZatcaClient.WithTimeout(config, TimeSpan.FromMilliseconds(uint.MaxValue)).Dispose();
foreach (var bad in new[] { TimeSpan.Zero, TimeSpan.FromTicks(-1), Timeout.InfiniteTimeSpan,
                            TimeSpan.FromMilliseconds(uint.MaxValue) + TimeSpan.FromTicks(1), TimeSpan.MaxValue })
{
    Throws<ArgumentOutOfRangeException>(() => ZatcaClient.WithTimeout(config, bad));
}
Throws<ArgumentNullException>(() => ZatcaClient.WithTimeout(null!, TimeSpan.FromSeconds(1)));
Check(typeof(ZatcaClient).GetMethods().Where(m => m.Name == "WithTimeout")
        .Select(m => m.GetParameters()[1].ParameterType).SequenceEqual(new[] { typeof(TimeSpan) }),
      "TimeSpan is the only public timeout overload");
using (var checkCsid = ComplianceCsid.Create(ZatcaEnvironment.NonProduction, "1", "token", "secret"))
using (var gateway = new System.Net.Sockets.TcpListener(System.Net.IPAddress.Loopback, 0))
{
    const string issued = "{\"requestID\":1,\"binarySecurityToken\":\"issued\",\"secret\":\"issued\"}";
    gateway.Start();
    var address = $"http://127.0.0.1:{((System.Net.IPEndPoint)gateway.LocalEndpoint).Port}";
    // Answers one request and returns its first line.
    Task<string> Answer() => Task.Run(() =>
    {
        using var connection = gateway.AcceptTcpClient();
        using var stream = connection.GetStream();
        using var reader = new StreamReader(stream);
        var first = reader.ReadLine()!;
        var length = 0;
        while (reader.ReadLine() is { Length: > 0 } header)
        {
            if (header.StartsWith("content-length:", StringComparison.OrdinalIgnoreCase)) length = int.Parse(header[15..]);
        }
        reader.ReadBlock(new char[length], 0, length); // The request is ASCII.
        stream.Write(System.Text.Encoding.ASCII.GetBytes(
            $"HTTP/1.1 200 OK\r\nContent-Length: {issued.Length}\r\nConnection: close\r\n\r\n{issued}"));
        return first;
    });

    var request = Answer();
    using (var local = ZatcaClient.Create(config, new ZatcaClientOptions
    {
        Timeout = TimeSpan.FromSeconds(20),
        ConnectTimeout = TimeSpan.FromSeconds(5),
        MaxResponseBytes = issued.Length,
        Endpoint = new Uri(address + "/zatca"),
        Proxy = new Uri("http://proxy.invalid:3128"),
        UseProxy = false, // Also turns off the proxy above, which does not exist.
    }))
    using (var issuedCsid = local.RequestProductionCsid(checkCsid))
    {
        Check(issuedCsid.Secret == "issued", "Request through a custom endpoint");
        Check(request.Result.StartsWith("POST /zatca/production/csids "), "Path of a custom endpoint");
    }

    request = Answer();
    using (var local = ZatcaClient.Create(config, new ZatcaClientOptions
    {
        Endpoint = new Uri(address),
        MaxResponseBytes = issued.Length - 1,
    }))
    {
        try
        {
            local.RequestProductionCsid(checkCsid).Dispose();
            throw new Exception("An oversized response was accepted");
        }
        catch (NetworkException error)
        {
            Check(error.DetailsJson.Contains("api_response_too_large"), "Oversized response details");
        }
    }
    request.Wait();

    // The gateway is the proxy here: the host itself does not exist.
    request = Answer();
    using (var local = ZatcaClient.Create(config, new ZatcaClientOptions
    {
        Endpoint = new Uri("http://بوابة.invalid:8080/zatca"),
        Proxy = new Uri(address),
    }))
    {
        local.RequestProductionCsid(checkCsid).Dispose();
        Check(request.Result.StartsWith("POST http://xn--mgbbbe6m.invalid:8080/zatca/production/csids "),
            "International host: " + request.Result);
    }
    request = Answer();
    using (var local = ZatcaClient.Create(config, new ZatcaClientOptions
    {
        Endpoint = new Uri("http://gateway.invalid"),
        Proxy = new Uri(address),
    }))
    {
        local.RequestProductionCsid(checkCsid).Dispose();
        Check(request.Result.StartsWith("POST http://gateway.invalid/production/csids "), "Request through a proxy");
    }

    void Rejected<T>(ZatcaClientOptions options, string expected) where T : Exception
    {
        try
        {
            ZatcaClient.Create(config, options).Dispose();
            throw new Exception($"{expected} was accepted");
        }
        catch (T error)
        {
            Check(((error as FatooraException)?.DetailsJson ?? error.Message).Contains(expected), expected);
        }
    }
    foreach (var bad in new[] { TimeSpan.Zero, Timeout.InfiniteTimeSpan, TimeSpan.MaxValue })
    {
        Rejected<ArgumentOutOfRangeException>(new ZatcaClientOptions { Timeout = bad }, "Timeout must be");
        Rejected<ArgumentOutOfRangeException>(new ZatcaClientOptions { ConnectTimeout = bad }, "ConnectTimeout must be");
    }
    foreach (var bad in new[] { 0, -1, uint.MaxValue + 1L })
    {
        Rejected<ArgumentOutOfRangeException>(new ZatcaClientOptions { MaxResponseBytes = bad }, "MaxResponseBytes must be");
    }
    Rejected<InvalidInputException>(
        new ZatcaClientOptions { Endpoint = new Uri("gateway.example", UriKind.Relative) }, "\"invalid_endpoint\"");
    Rejected<InvalidInputException>(
        new ZatcaClientOptions { Endpoint = new Uri("https://user:hidden@gateway.example") }, "\"invalid_endpoint\"");
    Rejected<InvalidInputException>(new ZatcaClientOptions { Proxy = new Uri("ftp://proxy.example") }, "\"invalid_proxy\"");
    using var live = Config.Create(ZatcaEnvironment.Production);
    ZatcaClient.Create(live, new ZatcaClientOptions { Endpoint = new Uri("https://gateway.example") }).Dispose();
    try
    {
        ZatcaClient.Create(live, new ZatcaClientOptions { Endpoint = new Uri("http://gateway.example") }).Dispose();
        throw new Exception("An insecure endpoint was accepted");
    }
    catch (InvalidInputException error)
    {
        Check(error.DetailsJson.Contains("\"insecure_endpoint\""), "Insecure endpoint");
    }
    try
    {
        ZatcaClient.Create(live, new ZatcaClientOptions { DisableSandboxClearance = true }).Dispose();
        throw new Exception("Clearance was disabled outside the sandbox");
    }
    catch (InvalidInputException error)
    {
        Check(error.DetailsJson.Contains("\"sandbox_only\""), "Clearance outside the sandbox");
    }
    ZatcaClient.Create(config, new ZatcaClientOptions()).Dispose();
    Throws<ArgumentNullException>(() => ZatcaClient.Create(null!, new ZatcaClientOptions()));
    Throws<ArgumentNullException>(() => ZatcaClient.Create(config, null!));
    Check(typeof(ZatcaClient).Assembly.GetExportedTypes().All(t => t.Name != "ZatcaClientBuilder"), "The builder is internal");
}
using var credentials = ProductionCsid.Create(ZatcaEnvironment.NonProduction, null, "token", "secret");
foreach (var kind in new[] { "simplified", "standard" })
{
    var fixture = Path.Combine(corpus, $"cases/{kind}-invoice");
    var xml = File.ReadAllText(Path.Combine(fixture, "input.xml"));
    using var expected = JsonDocument.Parse(File.ReadAllText(Path.Combine(fixture, "expected.json")));
    Check(Xml.ComputeInvoiceHash(xml) == expected.RootElement.GetProperty("hash").GetString(), "Frozen SDK hash parity");
    using var imported = SignedInvoice.FromXml(File.ReadAllText(Path.Combine(fixture, "sdk-signed.xml")));
    var hash = expected.RootElement.GetProperty("hash").GetString();
    Check(imported.InvoiceHash == hash && imported.ComputeInvoiceHash() == hash && Xml.ComputeInvoiceHash(imported.Xml) == hash,
          "Stored and computed invoice hashes agree, before and after signing");
    // Computing does not verify the stored hash; reading the signed invoice does.
    using var importedData = imported.Data();
    var changed = imported.Xml.Replace(importedData.Id, "CHANGED");
    Check(Xml.ComputeInvoiceHash(changed) != hash, "Changed content changes the computed hash");
    try { SignedInvoice.FromXml(changed).Dispose(); Check(false, "Changed signed XML must be rejected"); }
    catch (FatooraException) { }
#pragma warning disable CS0618 // The former names keep working.
    Check(imported.Hash == hash && Xml.Hash(imported.Xml) == hash, "Former hash names");
#pragma warning restore CS0618
    using var invoice = FinalizedInvoice.FromXml(xml);
    Check(invoice.ComputeInvoiceHash() == Xml.ComputeInvoiceHash(invoice.Xml), "Finalized invoice hash");
    using var signed = signer.Sign(invoice);
    NativeError(() => _ = invoice.Xml, 1, "consumed");
    using var data = signed.Data();
    using var totals = signed.Totals();
    var inputTotal = XDocument.Parse(xml).Descendants().Single(e => e.Name.LocalName == "LegalMonetaryTotal").Elements().Single(e => e.Name.LocalName == "PayableAmount").Value;
    Check(totals.PayableAmount == decimal.Parse(inputTotal, System.Globalization.CultureInfo.InvariantCulture), "Invoice totals match XML");
    using var request = kind == "simplified"
        ? client.PrepareReportSimplifiedInvoice(signed, credentials, null)
        : client.PrepareClearStandardInvoice(signed, credentials, "ar");
    Check(request.Method == "POST", "Prepared method");
    Check(request.Operation == (kind == "simplified" ? InvoiceOperation.Reporting : InvoiceOperation.Clearance), "Prepared operation");
    using var headers = JsonDocument.Parse(request.HeadersJson);
    using var body = JsonDocument.Parse(Copy(request.Body()));
    Check(body.RootElement.GetProperty("invoiceHash").GetString() == signed.InvoiceHash, "Prepared hash");
    Check(Encoding.UTF8.GetString(Convert.FromBase64String(body.RootElement.GetProperty("invoice").GetString()!)) == signed.Xml, "Prepared invoice");
    Check(!string.IsNullOrEmpty(signed.ZatcaKeySignature), "ZATCA key signature");
    var submission = signed.ToSubmissionJson();
    Check(Encoding.UTF8.GetString(Copy(request.Body())) == submission, "Prepared request sends the submission JSON");
    using (var reread = SignedInvoice.FromSubmissionJson(submission))
        Check(reread.Xml == signed.Xml && reread.InvoiceHash == signed.InvoiceHash, "Restored submission");
    var signedXml = signed.IntoXml();
    NativeError(() => _ = signed.Xml, 1, "consumed");
    NativeError(() => _ = signed.ZatcaKeySignature, 1, "consumed");
    signed.Dispose();
    Check(data.Id.Length != 0 && totals.PayableAmount > 0, "Owned snapshots survive source");
    var responseBody = kind == "simplified"
        ? "{\"validationResults\":{\"status\":\"PASS\",\"warningMessages\":[{\"code\":\"WARN\"}]},\"reportingStatus\":\"REPORTED\"}"
        : JsonSerializer.Serialize(new { validationResults = new { status = "PASS", warningMessages = new[] { new { code = "WARN" } } }, clearanceStatus = "CLEARED", clearedInvoice = Convert.ToBase64String(Encoding.UTF8.GetBytes(signedXml)) });
    using var response = request.DecodeResponse(Answered(200, Encoding.UTF8.GetBytes(responseBody)));
    Check(response.HttpStatus == 200 && response.Outcome == InvoiceOutcome.Accepted, "Response outcome/status");
    response.EnsureAccepted();
    if (kind == "simplified")
    {
        Check(response.ReportingStatus == ReportingStatus.Reported && response.ClearanceStatus == null, "Reporting status enum");
        Check(response.ReportingStatusRaw == "REPORTED", "Reporting status wire value");
        Check(response.ClearedInvoiceXml is null, "Absent cleared invoice");
    }
    else
    {
        Check(response.ClearanceStatus == ClearanceStatus.Cleared, "Clearance status enum");
        Check(response.ClearedInvoiceXml == signedXml, "Cleared invoice XML");
    }
    using var results = response.ValidationResults();
    Check(results.Status == ValidationStatus.Pass, "Validation status enum");
    response.Dispose();
    var warnings = results.Warnings;
    Check(ReferenceEquals(warnings, results.Warnings) && results.Errors.Count == 0 && results.Infos.Count == 0, "Message lists");
#pragma warning disable CS0618 // The former members still work.
    Check(results.WarningLen == 1, "Former warning count");
    using var warning = results.WarningMessage(0);
#pragma warning restore CS0618
    results.Dispose();
    Check(warnings.Single().Code == "WARN" && warning.Code == "WARN", "Response snapshots survive disposal");
    Throws<ObjectDisposedException>(() => _ = results.Warnings);
    NativeError(() => request.DecodeResponse(Answered(401, Encoding.UTF8.GetBytes("{}"))), 8);
    NativeError(() => request.DecodeResponse(Answered(200, Encoding.UTF8.GetBytes("invalid json"))), 3);
    using var invalid = request.DecodeResponse(Answered(200, Encoding.UTF8.GetBytes("{\"validationResults\":{},\"clearedInvoice\":\"!!!\"}")));
    NotUsable(() => _ = invalid.ClearedInvoiceXml, "invalid_base64", null, 200);
}
using var compliance = ComplianceCsid.Create(ZatcaEnvironment.NonProduction, "request-id", "token", "secret");
using var productionRequest = client.PrepareRequestProductionCsid(compliance);
using (var renewalKey = SigningKey.Generate())
using (var renewalProperties = CsrProperties.FromStr(File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties"))))
using (var renewalCsr = renewalProperties.Build(renewalKey, ZatcaEnvironment.NonProduction))
using (var renewal = client.PrepareRenewCsid(credentials, renewalCsr, "123456", null))
{
    byte[] Answer(string disposition) => Encoding.UTF8.GetBytes(
        $"{{\"requestID\":88,\"dispositionMessage\":\"{disposition}\",\"binarySecurityToken\":\"new-token\",\"secret\":\"new-secret\"}}");
    NativeError(() => renewal.DecodeResponse(Answered(200, Answer("NOT_COMPLIANT"))), 3);
    using var required = renewal.DecodeResponse(Answered(428, Answer("NOT_COMPLIANT"))) switch
    {
        RenewalOutcome.ComplianceRequired(var next) => next,
        _ => throw new Exception("HTTP 428 credentials need compliance checks"),
    };
    Check(required.RequestId == "88" && required.Env == ZatcaEnvironment.NonProduction, "Renewal compliance credentials");
    using var exchange = client.PrepareRequestProductionCsid(required);
    Check(exchange.Method == "POST", "Renewal exchange");
    var complete = renewal.DecodeResponse(Answered(200, Answer("ISSUED")));
    Check(!complete.ToString().Contains("new-secret"), "Renewal outcome hides credentials");
    using var renewed = ((RenewalOutcome.Renewed)complete).Credentials;
    Check(renewed.BinarySecurityToken == "new-token", "Renewed credentials");
}
compliance.Dispose(); client.Dispose();
{
    var clearance = Path.Combine(root, "fatoora-core/tests/fixtures/clearance");
    using var submitted = SignedInvoice.FromXml(File.ReadAllText(Path.Combine(clearance, "submitted.xml")));
    var synthetic = File.ReadAllBytes(Path.Combine(clearance, "synthetic-200.json"));
    using var stamped = ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, Answered(208, synthetic));
    using var cleared = stamped.MatchClearedInvoice(submitted)!;
    Check(cleared.Xml == stamped.ClearedInvoiceXml, "Exact cleared XML");
    using var submittedData = submitted.Data();
    Check(cleared.Uuid == submittedData.Uuid && cleared.InvoiceHash == submitted.InvoiceHash, "Cleared invoice identity");
    Check(cleared.QrCode != submitted.QrCode, "Cleared QR code");
    cleared.VerifySignature();
    using var sandboxResponse = ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, Answered(202, File.ReadAllBytes(Path.Combine(clearance, "sandbox-202.json"))));
    using var sandboxCleared = sandboxResponse.MatchClearedInvoice(submitted)!;
    NotUsable(() => sandboxCleared.VerifySignature(), "invalid_signature");
    using var clearedSigner = cleared.SignerCertificate();
    Check(cleared.Xml.Contains(Convert.ToBase64String(Copy(clearedSigner.ToDer()))), "Signer certificate of a cleared invoice");
    var clearedSignerKey = Copy(clearedSigner.PublicKeySpkiDer());
    using var sandboxSigner = sandboxCleared.SignerCertificate();
    var sandboxSignerKey = Copy(sandboxSigner.PublicKeySpkiDer());
    using var sandboxSignerPublicKey = sandboxSigner.PublicKey();
    Check(clearedSignerKey[0] == 0x30 && !clearedSignerKey.SequenceEqual(sandboxSignerKey), "Keys of two signers differ");
    Check(Copy(sandboxSignerPublicKey.ToSpkiDer()).SequenceEqual(sandboxSignerKey), "SPKI of a secp256k1 certificate");
    using var another = SignedInvoice.FromXml(File.ReadAllText(Path.Combine(corpus, "cases/standard-invoice/sdk-signed.xml")));
    NotUsable(() => stamped.MatchClearedInvoice(another), "field_mismatch", "uuid", 208);
    using var checkedOnly = ValidationResponse.DecodeResponse(InvoiceOperation.Compliance, Answered(200, synthetic));
    NotUsable(() => checkedOnly.MatchClearedInvoice(submitted), "not_clearance", null, 200);
    using var withoutInvoice = ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, Answered(208, Array.Empty<byte>()));
    Check(withoutInvoice.MatchClearedInvoice(submitted) is null, "Accepted without a cleared invoice");
    using var unreadable = ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, Answered(208, new byte[] { (byte)'{' }));
    NotUsable(() => unreadable.MatchClearedInvoice(submitted), "unreadable_response", null, 208);
}
{
    var reported = Encoding.UTF8.GetBytes("{\"operation\":\"Clearance\",\"validationResults\":{\"status\":\"PASS\"},\"reportingStatus\":\"REPORTED\"}");
    using var accepted = ValidationResponse.DecodeResponse(InvoiceOperation.Reporting, Answered(200, reported));
    Check(accepted.Outcome == InvoiceOutcome.Accepted && accepted.HttpStatus == 200, "Stored report");
    using var mismatched = ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, Answered(200, reported));
    Check(mismatched.Outcome == InvoiceOutcome.Unknown, "Stored response of another operation");
    using var repeated = ValidationResponse.DecodeResponse(InvoiceOperation.Reporting, Answered(409, Array.Empty<byte>()));
    Check(repeated.Outcome == InvoiceOutcome.Duplicate, "Stored duplicate");
    NativeError(() => ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, Answered(409, Array.Empty<byte>())), 10);
    byte[] Stored(string disposition) => Encoding.UTF8.GetBytes(
        $"{{\"requestID\":88,\"dispositionMessage\":\"{disposition}\",\"binarySecurityToken\":\"new-token\",\"secret\":\"new-secret\"}}");
    using var storedCompliance = ComplianceCsid.DecodeResponse(ZatcaEnvironment.Simulation, Answered(200, Stored("ISSUED")));
    using var storedProduction = ProductionCsid.DecodeResponse(ZatcaEnvironment.Simulation, Answered(200, Stored("ISSUED")));
    Check(storedCompliance.Env == ZatcaEnvironment.Simulation && storedProduction.Env == ZatcaEnvironment.Simulation, "Stored credentials");
    var storedRenewal = RenewalOutcome.DecodeResponse(ZatcaEnvironment.Simulation, Answered(428, Stored("NOT_COMPLIANT")));
    using var storedRequired = ((RenewalOutcome.ComplianceRequired)storedRenewal).Credentials;
    Check(storedRequired.Env == ZatcaEnvironment.Simulation, "Stored renewal");
    NativeError(() => ProductionCsid.DecodeResponse(ZatcaEnvironment.Simulation, Answered(428, Stored("NOT_COMPLIANT"))), 10);
    // A stored answer keeps its headers and what is missing. The whole body arrived here, and is not used.
    var simulation = ZatcaEnvironment.Simulation;
    using var slow = ZatcaHttpResponse.Create(
        429, new System.Collections.Generic.Dictionary<string, System.Collections.Generic.IEnumerable<string>> { ["Retry-After"] = ["120"] }, []);
    using var cutCredentials = ZatcaHttpResponse.Create(200, [], Stored("ISSUED"), isComplete: false);
    foreach (var (decode, transient) in new (Action<ZatcaHttpResponse>, bool)[]
    {
        (response => ComplianceCsid.DecodeResponse(simulation, response), false),
        (response => ProductionCsid.DecodeResponse(simulation, response), true),
        (response => RenewalOutcome.DecodeResponse(simulation, response), false),
    })
    {
        try { decode(slow); throw new Exception("Expected an error"); }
        catch (ApiException error) { Check(error.RetryAfter == TimeSpan.FromSeconds(120) && error.IsTransient == transient, "Stored credentials: wait"); }
        try { decode(cutCredentials); throw new Exception("Expected an error"); }
        catch (NetworkException error) { Check(error.HttpStatus == 200 && error.IsTransient == transient, "Stored credentials: broken off"); }
        Throws<ArgumentNullException>(() => decode(null!));
    }
    // C# casts any integer to an enum. Rust must never see one it does not know.
    foreach (var undefined in new[] { -1, 4, 9, 256 })
        Throws<ArgumentOutOfRangeException>(() => ValidationResponse.DecodeResponse((InvoiceOperation)undefined, Answered(200, reported)));
    foreach (var undefined in new[] { -1, 3, 9, 256 })
    {
        Throws<ArgumentOutOfRangeException>(() => ComplianceCsid.DecodeResponse((ZatcaEnvironment)undefined, Answered(200, Stored("ISSUED"))));
        Throws<ArgumentOutOfRangeException>(() => ProductionCsid.DecodeResponse((ZatcaEnvironment)undefined, Answered(200, Stored("ISSUED"))));
        Throws<ArgumentOutOfRangeException>(() => RenewalOutcome.DecodeResponse((ZatcaEnvironment)undefined, Answered(200, Stored("ISSUED"))));
        Throws<ArgumentOutOfRangeException>(() => Config.Create((ZatcaEnvironment)undefined));
    }
}
{
    using var submitted = SignedInvoice.FromXml(File.ReadAllText(Path.Combine(corpus, "cases/standard-invoice/sdk-signed.xml")));
    using var simplified = SignedInvoice.FromXml(File.ReadAllText(Path.Combine(corpus, "cases/simplified-invoice/sdk-signed.xml")));
    var disabled = File.ReadAllBytes(Path.Combine(root, "fatoora-core/tests/fixtures/clearance/specification-303.json"));
    using var submitter = ZatcaClient.Create(config);
    using var clearance = submitter.PrepareClearStandardInvoice(submitted, credentials, null);
    using var report = submitter.PrepareReportStandardInvoice(submitted, credentials, null);
    using var simplifiedReport = submitter.PrepareReportSimplifiedInvoice(simplified, credentials, null);
    using var rehearsal = ZatcaClient.Create(config, new ZatcaClientOptions { DisableSandboxClearance = true });
    using var refused = rehearsal.PrepareClearStandardInvoice(submitted, credentials, null);
    static string ClearanceStatusHeader(InvoiceRequest request)
    {
        using var headers = JsonDocument.Parse(request.HeadersJson);
        return headers.RootElement.EnumerateArray().Single(h => h[0].GetString() == "Clearance-Status")[1].GetString()!;
    }
    Check(new[] { simplifiedReport, clearance, report, refused }.Select(ClearanceStatusHeader).SequenceEqual(new[] { "0", "1", "0", "0" }),
          "Each call has its own Clearance-Status");
    Check(report.Operation == InvoiceOperation.StandardReporting, "Standard reporting operation");
    Check(report.Url.EndsWith("/invoices/reporting/single"), "Standard reporting address");
    Check(Copy(report.Body()).SequenceEqual(Copy(clearance.Body())), "Both requests have the same document");
    try
    {
        clearance.DecodeResponse(Answered(303, disabled)).Dispose();
        Check(false, "Clearance is disabled");
    }
    catch (ApiException error)
    {
        Check(error is ClearanceDisabledException && error.HttpStatus == 303 && !error.IsTransient && !error.IsUnsent, "Clearance is disabled");
    }
    NativeError(() => clearance.DecodeResponse(Answered(303, Encoding.UTF8.GetBytes("{\"message\":\"See other\"}"))), 10);
    NativeError(() => clearance.DecodeResponse(Answered(400, disabled)), 10);
    NativeError(() => report.DecodeResponse(Answered(303, disabled)), 10);
    NativeError(() => report.DecodeResponse(Answered(409, Array.Empty<byte>())), 10);
    using var reported = report.DecodeResponse(Answered(200, Encoding.UTF8.GetBytes("{\"validationResults\":{\"status\":\"PASS\"},\"reportingStatus\":\"REPORTED\"}")));
    Check(reported.Outcome == InvoiceOutcome.Accepted && reported.ClearedInvoiceXml is null, "Reported, not cleared");
    NotUsable(() => reported.MatchClearedInvoice(submitted), "not_clearance", null, 200);
    NativeError(() => submitter.PrepareReportStandardInvoice(simplified, credentials, null), 1, "simplified");
    // Refused before anything is sent.
    NativeError(() => submitter.ReportStandardInvoice(simplified, credentials, null), 1, "simplified");
}
{
    // One answer for each connection, on a plain socket.
    var listener = new System.Net.Sockets.TcpListener(System.Net.IPAddress.Loopback, 0);
    listener.Start();
    var endpoint = new Uri($"http://127.0.0.1:{((System.Net.IPEndPoint)listener.LocalEndpoint).Port}");
    byte[] answered = { 0xFF, 0, (byte)'{' };
    var serving = Task.Run(() =>
    {
        foreach (var length in new[] { answered.Length, 500 })
        {
            using var connection = listener.AcceptTcpClient();
            using var stream = connection.GetStream();
            var received = new StringBuilder();
            var buffer = new byte[4096];
            while (!received.ToString().Contains("compliance_request_id")) received.Append(Encoding.ASCII.GetString(buffer, 0, stream.Read(buffer)));
            stream.Write(Encoding.ASCII.GetBytes($"HTTP/1.1 429 Test\r\nRetry-After: 30\r\nX-Request-Id: abc-1\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n"));
            stream.Write(answered);
        }
    });
    using var local = Config.Create(ZatcaEnvironment.NonProduction);
    using var sender = ZatcaClient.Create(local, new ZatcaClientOptions { Endpoint = endpoint });
    using var exchanged = ComplianceCsid.Create(ZatcaEnvironment.NonProduction, "1", "token", "secret");
    using var prepared = sender.PrepareRequestProductionCsid(exchanged);
    foreach (var complete in new[] { true, false })
    {
        using var response = sender.Send(prepared);
        Check(response.Status == 429 && response.IsComplete == complete, "Response status");
        Check(Copy(response.Body()).SequenceEqual(answered), "Response bytes");
        Check(response.Header("X-REQUEST-ID") == "abc-1" && response.Header("missing") == null, "Response header");
        Check(response.HeadersJson.Contains("abc-1"), "Response headers");
        Check(response.RetryAfter == TimeSpan.FromSeconds(30), "Retry-After");
        try { prepared.DecodeResponse(response).Dispose(); throw new Exception("Expected an error"); }
        catch (ApiException error)
        {
            Check(error.HttpStatus == 429 && error.IsTransient && !error.IsUnsent && error.RetryAfter == TimeSpan.FromSeconds(30), "Error evidence");
            Check(error.ShouldResendToConfirm, "Too many requests is not known");
        }
    }
    serving.Wait();
    listener.Stop();
    try { sender.RequestProductionCsid(exchanged).Dispose(); throw new Exception("Expected an error"); }
    catch (NetworkException error) { Check(error.IsUnsent && error.IsTransient && error.HttpStatus == null && error.RetryAfter == null && !error.ShouldResendToConfirm, "Refused connection"); }
    using var otpProperties = CsrProperties.FromStr(File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties")));
    using var otpKey = SigningKey.Generate();
    using var otpCsr = otpProperties.Build(otpKey, ZatcaEnvironment.NonProduction);
    try { sender.RequestComplianceCsid(otpCsr, "12\0" + "3").Dispose(); throw new Exception("Expected an error"); }
    catch (InvalidInputException error) { Check(error.IsUnsent && !error.IsTransient && error.HttpStatus == null, "Wrong input is unsent"); }
    try { SignedInvoice.FromXml("<nope/>").Dispose(); throw new Exception("Expected an error"); }
    catch (FatooraException error) { Check(!error.IsUnsent, "Loading an invoice is not a request"); }
    // An answer from another HTTP client, with the headers as HttpClient has them.
    using (var message = new System.Net.Http.HttpResponseMessage((System.Net.HttpStatusCode)429))
    {
        message.Headers.Add("Retry-After", "120");
        message.Headers.Add("X-Request-Id", new[] { "abc-1", "abc-2" });
        using var own = ZatcaHttpResponse.Create((ushort)message.StatusCode, message.Headers, answered);
        Check(own.Status == 429 && own.IsComplete && own.RetryAfter == TimeSpan.FromSeconds(120), "Own response");
        Check(own.HeadersJson.Contains("abc-1") && own.HeadersJson.Contains("abc-2"), "Own response headers");
        Check(Copy(own.Body()).SequenceEqual(answered), "Own response bytes");
        try { prepared.DecodeResponse(own).Dispose(); throw new Exception("Expected an error"); }
        catch (ApiException error) { Check(error.RetryAfter == TimeSpan.FromSeconds(120), "Own response error"); }
        // Code for 0.8 passes only these two, which do not say how long to wait.
#pragma warning disable CS0618
        try { prepared.Decode(429, answered).Dispose(); throw new Exception("Expected an error"); }
        catch (ApiException error) { Check(error.RetryAfter == null, "Decode has no headers"); }
#pragma warning restore CS0618
        Throws<ArgumentNullException>(() => ZatcaHttpResponse.Create(200, null!, answered));
        Throws<ArgumentNullException>(() => ZatcaHttpResponse.Create(200, message.Headers, null!));
        NativeError(() => ZatcaHttpResponse.Create(200, new System.Collections.Generic.Dictionary<string, System.Collections.Generic.IEnumerable<string>> { ["a\0"] = new[] { "1" } }, answered), 1);
    }
    // A stored answer whose body broke off, decoded without its request.
    byte[] acceptedBody = System.Text.Encoding.UTF8.GetBytes("""{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED"}""");
    using (var whole = ZatcaHttpResponse.Create(200, [], acceptedBody))
    using (var accepted = ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, whole))
        Check(accepted.Outcome == InvoiceOutcome.Accepted, "A complete stored response");
    foreach (var (status, part) in new[] { ((ushort)200, acceptedBody), ((ushort)208, Array.Empty<byte>()), ((ushort)208, acceptedBody) })
    {
        using var cut = ZatcaHttpResponse.Create(status, [], part, isComplete: false);
        Check(!cut.IsComplete && Copy(cut.Body()).SequenceEqual(part), "An incomplete response");
        try { ValidationResponse.DecodeResponse(InvoiceOperation.Clearance, cut).Dispose(); throw new Exception("Expected an error"); }
        catch (NetworkException error) { Check(error.HttpStatus == status && error.ShouldResendToConfirm, "Not the whole answer"); }
    }
    using (var unavailable = ZatcaHttpResponse.Create(
        503, new System.Collections.Generic.Dictionary<string, System.Collections.Generic.IEnumerable<string>> { ["Retry-After"] = ["7"] }, [], isComplete: false))
    {
        try { ValidationResponse.DecodeResponse(InvoiceOperation.Reporting, unavailable).Dispose(); throw new Exception("Expected an error"); }
        catch (ApiException error) { Check(error.HttpStatus == 503 && error.RetryAfter == TimeSpan.FromSeconds(7), "The status says enough"); }
    }
    // A stored answer keeps why it is incomplete: too large is another error than broken off.
    using (var limitExceeded = ZatcaHttpResponse.Create(200, [], acceptedBody, exceededLimit: 16))
    using (var limitRestored = ZatcaHttpResponse.Create(limitExceeded.Status, [], Copy(limitExceeded.Body()), limitExceeded.IsComplete, limitExceeded.ExceededLimit))
    using (var limitBroken = ZatcaHttpResponse.Create(200, [], acceptedBody, isComplete: false))
    using (var limitWhole = ZatcaHttpResponse.Create(200, [], acceptedBody))
    {
        Check(!limitExceeded.IsComplete && limitExceeded.ExceededLimit == 16 && limitRestored.ExceededLimit == 16, "The limit of a stored response");
        Check(limitBroken.ExceededLimit is null && limitWhole.ExceededLimit is null, "No limit without a response that is too large");
        foreach (var (stored, transient) in new[] { (limitExceeded, false), (limitRestored, false), (limitBroken, true) })
        {
            try { ValidationResponse.DecodeResponse(InvoiceOperation.Reporting, stored).Dispose(); throw new Exception("Expected an error"); }
            catch (NetworkException error) { Check(error.IsTransient == transient && error.ShouldResendToConfirm, "Too large is not transient"); }
        }
        Throws<ArgumentOutOfRangeException>(() => ZatcaHttpResponse.Create(200, [], acceptedBody, exceededLimit: -1));
        Throws<ArgumentOutOfRangeException>(() => ZatcaHttpResponse.Create(200, [], acceptedBody, exceededLimit: 1L << 32));
    }
    using (var savedCsr = Csr.FromPem(otpCsr.ToPem()))
    {
        Check(savedCsr.ToPem() == otpCsr.ToPem(), "Saved CSR");
        // A saved request and a saved key show that they belong together.
        savedCsr.Verify();
        using var savedKey = SigningKey.FromPem(otpKey.ToPem());
        using var otherKey = SigningKey.Generate();
        using var requested = savedCsr.PublicKey();
        using var own = savedKey.PublicKey();
        using var foreign = otherKey.PublicKey();
        var requestedBytes = Copy(requested.ToSpkiDer());
        Check(requestedBytes.SequenceEqual(Copy(own.ToSpkiDer())), "The key of the request is the saved key");
        Check(!requestedBytes.SequenceEqual(Copy(foreign.ToSpkiDer())), "Another key is another key");
        // One changed letter of the organization: the request is read, and does not verify.
        var changedDer = Copy(otpCsr.ToDer());
        var at = Encoding.ASCII.GetString(changedDer).IndexOf("Maximum", StringComparison.Ordinal);
        Check(at > 0, "The organization of the fixture");
        changedDer[at + 1] = (byte)'i';
        using var changedCsr = Csr.FromDer(changedDer);
        NativeError(() => changedCsr.Verify(), 1, "not signed by the key");
    }
    using (var extensions = otpCsr.ExtensionValuesDer())
    {
        var values = extensions.ToList();
        extensions.Dispose();
        Check(values.Count > 0 && values.All(value => value.Length > 0), "CSR extension values");
        Throws<ObjectDisposedException>(() => extensions.ToList());
    }
    NativeError(() => Csr.FromPem("no PEM"), 1);
    using (var renewing = ProductionCsid.Create(ZatcaEnvironment.NonProduction, null, "token", "secret"))
    {
        using (var arabic = sender.PrepareRenewCsid(renewing, otpCsr, "123456", "AR"))
            Check(arabic.HeadersJson.Contains("[\"accept-language\",\"ar\"]"), "Language");
        try { sender.PrepareRenewCsid(renewing, otpCsr, "123456", "fr").Dispose(); throw new Exception("Expected an error"); }
        catch (InvalidInputException error) { Check(error.IsUnsent && error.DetailsJson.Contains("unsupported_language"), "Unknown language"); }
    }
    foreach (var (operation, status, body, expected) in new[]
    {
        (InvoiceOperation.Reporting, 200, "{\"validationResults\":{\"status\":\"PASS\"},\"reportingStatus\":\"REPORTED\"}", false),
        (InvoiceOperation.Reporting, 200, "{\"validationResults\":{}}", true),
        (InvoiceOperation.Clearance, 200, "{\"validationResults\":{}}", true),
        (InvoiceOperation.Compliance, 200, "{\"validationResults\":{}}", false),
        (InvoiceOperation.Reporting, 200, "<html>", true),
        (InvoiceOperation.Reporting, 503, "", true),
        (InvoiceOperation.Reporting, 400, "", false),
        (InvoiceOperation.StandardReporting, 409, "", false),
    })
    {
        try
        {
            using var decoded = ValidationResponse.DecodeResponse(operation, Answered((ushort)status, Encoding.UTF8.GetBytes(body)));
            Check(decoded.ShouldResendToConfirm == expected, $"Resend after {operation} {status} {body}");
            decoded.EnsureAccepted();
            Check(!expected, "An unknown response is not accepted");
        }
        catch (FatooraException error) { Check(error.ShouldResendToConfirm == expected, $"Resend after the error of {operation} {status} {body}"); }
    }
    using var elsewhere = ZatcaClient.Create(local);
    NativeError(() => elsewhere.Send(prepared), 1, "another endpoint");
    // A rejection has the same outcome with HTTP 400 as with HTTP 200.
    var rejectedBody = Encoding.UTF8.GetBytes("{\"validationResults\":{\"status\":\"ERROR\"},\"reportingStatus\":\"NOT_REPORTED\"}");
    using (var rejectedAnswer = ValidationResponse.DecodeResponse(InvoiceOperation.Reporting, Answered(200, rejectedBody)))
    {
        Check(rejectedAnswer.Outcome == InvoiceOutcome.Rejected, "A rejected response");
        try { rejectedAnswer.EnsureAccepted(); Check(false, "A rejected response is not accepted"); }
        catch (FatooraException error) { Check(error.Outcome == InvoiceOutcome.Rejected, "The outcome of a response that is not accepted"); }
    }
    foreach (var (status, expected) in new (int, InvoiceOutcome?)[] { (400, InvoiceOutcome.Rejected), (503, null) })
    {
        try { ValidationResponse.DecodeResponse(InvoiceOperation.Reporting, Answered((ushort)status, rejectedBody)).Dispose(); Check(false, $"HTTP {status} is an error"); }
        catch (FatooraException error) { Check(error.Outcome == expected, $"The outcome of the error of HTTP {status}"); }
    }
    var manual = FatooraException.FromCode(10, "m", "not json");
    Check(manual.Outcome == null, "No outcome in details that are not JSON");
    Check(manual.HttpStatus == null && !manual.IsTransient && !manual.IsUnsent && !manual.ShouldResendToConfirm && manual.RetryAfter == null, "Details that are not JSON");
}
Check(productionRequest.Method == "POST", "Request owns dependencies");
Check(productionRequest.Env == ZatcaEnvironment.NonProduction, "Prepared environment");
using var production = productionRequest.DecodeResponse(Answered(200, Encoding.UTF8.GetBytes("{\"requestID\":123,\"binarySecurityToken\":\"new-token\",\"secret\":\"new-secret\"}")));
Check(production.Secret == "new-secret", "Credential decode");
Check(production.RequestId == "123", "Decoded request id");
using (var anonymous = ComplianceCsid.Create(ZatcaEnvironment.Simulation, null, "token", "secret"))
    Check(anonymous.RequestId == null, "Absent request id is null");
{
    // Every list of an invoice. The items are plain copies, equal by their content.
    using var riyadh = Address.Create("SA", "Riyadh", "Street", "1234", "12345");
    using var lineBuilder = LineItemBuilder.Create();
    lineBuilder.SetItemName("case");
    lineBuilder.SetInvoicedQuantity(3m);
    lineBuilder.SetItemNetPrice(100m);
    lineBuilder.SetVatRate(15m);
    lineBuilder.SetVatCategory(VatCategory.Standard);
    lineBuilder.SetItemSellerIdentifier("SKU-1");
    using var percentage = Adjustment.PercentOf(300m, 10m);
    using var rebate = percentage.WithReason("rebate", "95");
    using var packing = Adjustment.Amount(5m);
    lineBuilder.AddAllowance(rebate);
    lineBuilder.AddCharge(packing);
    using var itemLine = lineBuilder.Build();
    using var none = TaxExemption.Create();
    using var cash = PaymentMeans.Create("10", "by cash");
    using var means = cash.WithInstructionNote("second note");
    using var correctedInvoice = OriginalInvoiceRef.Create("INV-1", date: "2026-09-01");
    using var note = InvoiceBuilder.NewWithReference(InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified, correctedInvoice, "return");
    note.SetId("CN-1");
    note.SetUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d");
    note.SetIssueDatetime(new DateTimeOffset(2026, 1, 1, 1, 30, 59, 999, TimeSpan.FromHours(3)));
    note.SetCurrency("SAR");
    note.SetPreviousInvoiceHash("hash");
    note.SetInvoiceCounter(1);
    Throws<FatooraException>(() => note.AddSellerIdentifier("early")); // An identifier needs its party first.
    Throws<FatooraException>(() => note.AddBuyerIdentifier("early"));
    note.SetSeller("Seller", riyadh, "301121971500003", "first", "CRN");
    note.AddSellerIdentifier("replaced"); // Setting the seller again replaces this one too.
    note.SetSeller("Seller", riyadh, "301121971500003", "first", "CRN");
    note.AddSellerIdentifier("second");
    note.AddPaymentMeans(means);
    note.AddNote("en", "Thank you");
    note.AddNote("ar", "شكرا");
    note.AddCharge(packing, VatCategory.Standard, 15m, none);
    note.AddItem(itemLine);
    using var finalized = note.Build();
    using var data = finalized.Data();
    using var totals = finalized.Totals();
    using var seller = data.Seller();
    Check(data.IssueDatetime == "2026-01-01T01:30:59+03:00", "Issue time on the clock of the invoice, without the fraction");
    Check(data.IssueDate == "2026-01-01" && data.IssueTime == "01:30:59", "The invoice states Riyadh time");
    var item = data.LineItems.Single();
    var (references, payments, notes, adjustments) = (data.BillingReferences, data.PaymentMeansList, data.Notes, data.Adjustments);
    Check(item.Description == "case" && item.Quantity == 3m && item.TotalAmount == 275m, "Line item list");
    Check(item.HasGrossAmount && item.GrossAmount == item.TotalAmount + item.VatAmount, "Line amount with VAT");
    Check(item.Allowances.Single() is { Value: 30m, BaseAmount: 300m, Percentage: 10m, Reason: "rebate", ReasonCode: "95" }, "Line allowances");
    Check(item.Charges.Single() is { Value: 5m, BaseAmount: null }, "Line charges");
    Check(item.ItemSellerIdentifier is { Value: "SKU-1", Scheme: null } && item.ItemBuyerIdentifier is null, "Optional parts of a line");
    Check(item.Exemption is { Reason: null, ReasonCode: null }, "Tax exemption of a line");
    Check(data.Adjustments.Single() is { Kind: AdjustmentKind.Charge, Amount: 5m, TaxCategoryCount: 1 }, "Document adjustments");
    Check(data.BillingReferences.Single() is { Id: "INV-1", IssueDate: "2026-09-01", Uuid: null }, "Billing references");
    Check(data.Notes.Select(n => (n.LanguageId, n.Text)).SequenceEqual(new[] { ((string?)"en", "Thank you"), ("ar", "شكرا") }), "Notes in order");
    Check(data.PaymentMeansList.Single().InstructionNotes.SequenceEqual(new[] { "return", "by cash", "second note" }), "Payment means and their notes");
    Check(seller.Identifiers.Select(i => i.Value).SequenceEqual(new[] { "first", "second" }), "Party identifiers");
    Check(totals.VatBreakdowns.Single() is { Rate: 15m, TaxableAmount: 280m, TaxAmount: 42m }, "VAT breakdown");
    using (var again = finalized.Data())
        Check(again.LineItems.SequenceEqual(data.LineItems) && again.LineItems.Equals(data.LineItems)
            && again.LineItems[0].GetHashCode() == item.GetHashCode(), "Copies are equal by content");
    Check(item.ToString().Contains("Allowances = [AdjustmentData { Value = 30"), "Text of a copy");
    Throws<NotSupportedException>(() => ((System.Collections.Generic.IList<InvoiceLineItemData>)data.LineItems).Clear());
    data.Dispose();
    Check(item.Charges.Count == 1, "Copies outlive the invoice");
    // The items of the lists go into another invoice, although the native objects are gone.
    using var copied = InvoiceBuilder.Create(InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified);
    copied.SetId("CN-1");
    copied.SetUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d");
    copied.SetIssueDatetime(new DateTime(2025, 12, 31, 22, 30, 59, 999, DateTimeKind.Utc));
    copied.SetCurrency("SAR");
    copied.SetPreviousInvoiceHash("hash");
    copied.SetInvoiceCounter(1);
    copied.SetSeller("Seller", riyadh, "301121971500003", "first", "CRN");
    copied.AddSellerIdentifier("second");
    foreach (var reference in references) copied.AddBillingReference(reference);
    foreach (var paid in payments) copied.AddPaymentMeans(paid);
    foreach (var text in notes) copied.AddNote(text.LanguageId, text.Text);
    foreach (var adjustment in adjustments) copied.AddAdjustment(adjustment);
    copied.AddItem(item);
    using var rebuiltNote = copied.Build();
    Check(rebuiltNote.Xml == finalized.Xml, "An invoice from copies has the same XML");
    Throws<ArgumentNullException>(() => copied.AddItem((InvoiceLineItemData)null!));
    Throws<FatooraException>(() => copied.AddItem(item)); // Consumed by Build.
    Throws<ObjectDisposedException>(() => _ = data.LineItems);

    using var simple = InvoiceLineItem.Create("Item", 1m, "PCE", 10m, 15m, VatCategory.Standard);
    using var subtotal = VatBreakdown.Create(VatCategory.Standard, 15m, 10m, 1.5m, none);
    using var referring = simple.WithDocumentReference(correctedInvoice);
    using var prepaid = referring.WithTaxSubtotal(subtotal);
    Check(prepaid.DocumentReferences.Single().Id == "INV-1" && prepaid.TaxSubtotals.Single().TaxAmount == 1.5m, "Prepayment lists of a line");
    using var rebuiltReferring = simple.WithDocumentReference(prepaid.DocumentReferences[0]);
    using var rebuilt = rebuiltReferring.WithTaxSubtotal(prepaid.TaxSubtotals[0]);
    Check(rebuilt.DocumentReferences.SequenceEqual(prepaid.DocumentReferences) && rebuilt.TaxSubtotals.SequenceEqual(prepaid.TaxSubtotals),
        "Copies go into another line");
    using var charging = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
    charging.AddAllowance(item.Allowances[0], VatCategory.Standard, 15m, item.Exemption);
    charging.SetIssueDatetime(DateTime.Now);
    // A time from a database often does not say its zone. Reading it as local time would move it silently.
    Throws<ArgumentException>(() => charging.SetIssueDatetime(new DateTime(2026, 1, 1)));
    // 15 and 15.00 are the same rate, so the copies are equal too.
    using var trailingZeros = VatBreakdown.Create(VatCategory.Standard, 15.00m, 10.0m, 1.50m, none);
    using var precise = simple.WithTaxSubtotal(trailingZeros);
    Check(precise.TaxSubtotals[0] == prepaid.TaxSubtotals[0]
        && precise.TaxSubtotals[0].GetHashCode() == prepaid.TaxSubtotals[0].GetHashCode(), "Equality ignores trailing zeros");
    Check(simple.DocumentReferences.Count == 0 && simple.Allowances.Count == 0, "Empty lists");

    // Two advances, one of them with mixed VAT.
    using var advanceInvoice = OriginalInvoiceRef.Create("PRE-1001", date: "2026-10-25", time: "09:00:00");
    using var paidStandard = VatBreakdown.Create(VatCategory.Standard, 15m, 20m, 3m, none);
    using var paidZero = VatBreakdown.Create(VatCategory.Zero, 0m, 10m, 0m, none);
    using var firstAdvance = InvoiceLineItem.Prepayment("First advance", advanceInvoice, paidStandard);
    using var mixedAdvance = firstAdvance.WithTaxSubtotal(paidZero);
    using var secondAdvance = InvoiceLineItem.Prepayment("Second advance", firstAdvance.DocumentReferences[0], firstAdvance.TaxSubtotals[0]);
    Check(secondAdvance.DocumentReferences.Single() is { Id: "PRE-1001", DocumentTypeCode: "386" }, "Reference of a prepayment line");
    FinalizedInvoice WithAdvances(decimal? prepaid)
    {
        using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
        builder.SetId("PREPAID");
        builder.SetUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d");
        builder.SetIssueDatetime("2026-01-01T01:30:59");
        builder.SetCurrency("SAR");
        builder.SetPreviousInvoiceHash("hash");
        builder.SetInvoiceCounter(1);
        builder.SetSeller("Seller", riyadh, "301121971500003");
        builder.AddLineItem("Item", 1m, "PCE", 100m, 15m, VatCategory.Standard);
        builder.AddItem(mixedAdvance);
        builder.AddItem(secondAdvance);
        if (prepaid is { } amount) builder.SetPrepaidAmount(amount);
        return builder.Build();
    }
    foreach (var given in new decimal?[] { null, 56m })
    {
        using var deducted = WithAdvances(given);
        using var deductedTotals = deducted.Totals();
        Check(deductedTotals.PrepaidAmount == 56m && deductedTotals.PayableAmount == 59m, "Prepayment lines are added up");
    }
    Throws<ValidationException>(() => WithAdvances(0m));
    Throws<ValidationException>(() => WithAdvances(55.99m));
}
using (var report = Xml.ValidateZatca("<wrong/>", new ZatcaValidationOptions
{
    EvaluatedAt = new DateTimeOffset(2026, 9, 23, 12, 0, 0, TimeSpan.FromHours(3)),
}))
{
    Check(!report.IsValid && report.HasErrors, "Typed ZATCA report outcome");
    Check(report.EvaluatedAt == "2026-09-23T12:00:00+03:00", "Typed ZATCA report clock");
    Check(report.Stages.Count == 6, "Typed ZATCA report stages");
    Check(report.Stages[0] is { Stage: ZatcaStage.Xsd, Status: ZatcaStageStatus.Completed, Provenance: null }, "Typed ZATCA stage");
    Check(report.Stages[0].Findings[0] is { Code: "XSD_INVALID", Severity: Severity.Error }, "Typed ZATCA finding");
    using var json = JsonDocument.Parse(report.ToJson());
    Check(!json.RootElement.GetProperty("is_valid").GetBoolean(), "ZATCA report JSON");
}
{
    var issuedXml = File.ReadAllText(Path.Combine(root, "fatoora-core/tests/fixtures/issuance/first-invoice.xml"));
    using var first = ChainPosition.First();
    using var complete = Xml.ValidateZatca(issuedXml, new() { PreviousInvoiceHash = first.PreviousInvoiceHash });
    using var incomplete = Xml.ValidateZatca(issuedXml);
    using var alsoIncomplete = Xml.ValidateZatca(issuedXml, null);
    Check(complete.IsComplete && complete.IsValid, "ZATCA check with the previous hash");
    Check(complete.Stages[1] is { Provenance.Stylesheet.Length: > 0 } cen && cen.EvaluatedAssertions.Count > 0, "Evaluated rules");
    Check(!incomplete.IsComplete && !alsoIncomplete.IsComplete, "ZATCA check without options");
    NativeError(() => Xml.ValidateZatca(issuedXml, new() { PreviousInvoiceHash = " " }).Dispose(), 2);
}
Console.WriteLine("C# contracts passed: strings, decimals, properties, errors, disposal, crypto, signing, SDK hash parity, requests, responses, validation reports");
