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
/// keep it out of your logs. Store <see cref="IsComplete"/> too. It is false if the connection
/// broke, the request timed out or the body is larger than the limit.
/// </remarks>
public partial class ZatcaHttpResponse
{
    /// <summary>
    /// A response that you received with your own HTTP client or stored, or for a test. Pass it to
    /// <c>DecodeResponse</c> of the request or of <see cref="ValidationResponse"/>. With its headers, an
    /// exception has <see cref="FatooraException.RetryAfter"/>, which <c>Decode(status, body)</c> cannot
    /// know.
    /// </summary>
    /// <param name="status">The HTTP status.</param>
    /// <param name="headers">The headers, such as <c>HttpResponseMessage.Headers</c>.</param>
    /// <param name="body">The body, or the part of it that arrived.</param>
    /// <param name="isComplete">
    /// Pass <see langword="false"/> if part of the body is missing, because the connection broke, for
    /// example.
    /// </param>
    public static ZatcaHttpResponse Create(
        ushort status, IEnumerable<KeyValuePair<string, IEnumerable<string>>> headers, byte[] body,
        bool isComplete = true)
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
            if (!isComplete)
                response.MarkIncomplete();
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

public partial class ValidationResponse
{
    /// <summary>
    /// Decode the response to <paramref name="operation"/>, also if its body is not complete, by the
    /// same rules as the prepared request. Use it for a stored response, with
    /// <see cref="ZatcaHttpResponse.Create"/>.
    /// </summary>
    /// <remarks>An incomplete response is never accepted and never a duplicate.</remarks>
    /// <exception cref="NetworkException">The body matters, and it is not complete.</exception>
    /// <exception cref="FatooraException">The response is an error.</exception>
    public static ValidationResponse DecodeResponse(InvoiceOperation operation, ZatcaHttpResponse response) =>
        DecodeHttpResponse(operation, response);
}
