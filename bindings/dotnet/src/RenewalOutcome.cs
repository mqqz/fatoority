namespace Fatoora;

#nullable enable

/// <summary>
/// What ZATCA returned for a renewal: <see cref="ComplianceRequired"/> or <see cref="Renewed"/>.
/// Keep the current production credentials until you have the new ones.
/// </summary>
/// <remarks>You own the credentials in either case, so dispose them when you are done.</remarks>
public abstract record RenewalOutcome
{
    private RenewalOutcome() { }

    /// <summary>
    /// The new certificate must pass the compliance checks first. Send sample invoices with
    /// these credentials, then exchange them through <see cref="ZatcaClient.RequestProductionCsid"/>.
    /// They cannot report or clear invoices.
    /// </summary>
    public sealed record ComplianceRequired(ComplianceCsid Credentials) : RenewalOutcome;

    /// <summary>The renewal is complete: these are the new production credentials.</summary>
    public sealed record Renewed(ProductionCsid Credentials) : RenewalOutcome;

    /// <summary>
    /// Decode the response to a renewal, for example one stored before a restart, with
    /// <see cref="ZatcaHttpResponse.Create"/>. The result is the same as from the client or the
    /// prepared request.
    /// </summary>
    /// <param name="environment">The environment the request went to: the response does not say it.</param>
    /// <param name="response">
    /// The response. Its body has the token and secret, so protect it like the credentials.
    /// </param>
    /// <exception cref="NetworkException">The body has the credentials, and it is not complete.</exception>
    /// <exception cref="FatooraException">The response has no usable credentials.</exception>
    public static RenewalOutcome DecodeResponse(ZatcaEnvironment environment, ZatcaHttpResponse response) =>
        FromNative(NativeRenewalOutcome.DecodeResponse(environment, response));

    /// <summary>Move the credentials out of the native outcome and free it.</summary>
    internal static RenewalOutcome FromNative(NativeRenewalOutcome native)
    {
        using (native)
        {
            return native.ComplianceCsid() is { } compliance
                ? new ComplianceRequired(compliance)
                : new Renewed(native.ProductionCsid()!);
        }
    }
}
