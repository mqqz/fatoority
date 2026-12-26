using System;

namespace Fatoora;

#nullable enable

/// <summary>
/// An HTTP response as it arrived, from <see cref="ZatcaClient.Send(InvoiceRequest)"/>. Store
/// its status and body, with the operation or environment of the request, to decode it again
/// later.
/// </summary>
/// <remarks>
/// The body can have an invoice, or the token and secret of new credentials, so protect it and
/// keep it out of your logs. Do not store a response as ZATCA's answer when
/// <see cref="IsComplete"/> is false. Then the connection broke, the request timed out or the
/// body is larger than the limit.
/// </remarks>
public partial class ZatcaHttpResponse
{
    /// <summary>
    /// How long the server asks you to wait, from the <c>Retry-After</c> header, or
    /// <see langword="null"/> when it does not say.
    /// </summary>
    public TimeSpan? RetryAfter =>
        RetryAfterSeconds is { } seconds ? TimeSpan.FromSeconds(seconds) : null;
}
