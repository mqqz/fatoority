using System;
using System.Collections.Generic;

namespace Fatoora;

#nullable enable

/// <summary>
/// An HTTP response before it is decoded: as it arrived from
/// <see cref="ZatcaClient.Send(InvoiceRequest)"/>, or your own. Store its status and body, with
/// the operation or environment of the request, to decode it again later.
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
    /// A complete response that you received with your own HTTP client, or for a test. Pass it to
    /// <c>DecodeResponse</c> of the request. With its headers, an exception has
    /// <see cref="FatooraException.RetryAfter"/>, which <c>Decode(status, body)</c> cannot know.
    /// </summary>
    /// <param name="status">The HTTP status.</param>
    /// <param name="headers">The headers, such as <c>HttpResponseMessage.Headers</c>.</param>
    /// <param name="body">The whole body.</param>
    public static ZatcaHttpResponse Create(
        ushort status, IEnumerable<KeyValuePair<string, IEnumerable<string>>> headers, byte[] body)
    {
        ArgumentNullException.ThrowIfNull(headers);
        var response = CreateWithoutHeaders(status, body);
        try
        {
            foreach (var (name, values) in headers)
            {
                foreach (string value in values)
                {
                    response.AddHeader(name, value);
                }
            }
            return response;
        }
        catch
        {
            response.Dispose();
            throw;
        }
    }

    /// <summary>
    /// How long the server asks you to wait, from the <c>Retry-After</c> header, or
    /// <see langword="null"/> when it does not say.
    /// </summary>
    public TimeSpan? RetryAfter =>
        RetryAfterSeconds is { } seconds ? TimeSpan.FromSeconds(seconds) : null;
}
