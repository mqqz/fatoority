using System;

namespace Fatoora;

#nullable enable

public partial class ZatcaClient
{
    private const uint MaxTimeoutMilliseconds = uint.MaxValue;

    /// <summary>
    /// Create a client with your own settings.
    /// </summary>
    /// <exception cref="ArgumentNullException">
    /// <paramref name="config"/> or <paramref name="options"/> is null.
    /// </exception>
    /// <exception cref="ArgumentOutOfRangeException">
    /// A timeout or the response limit is zero, negative or too large.
    /// </exception>
    /// <exception cref="InvalidInputException">
    /// The endpoint or the proxy cannot be used, or
    /// <see cref="ZatcaClientOptions.DisableSandboxClearance"/> is set for simulation or production.
    /// </exception>
    public static ZatcaClient Create(Config config, ZatcaClientOptions options)
    {
        ArgumentNullException.ThrowIfNull(config);
        ArgumentNullException.ThrowIfNull(options);
        using var builder = ZatcaClientBuilder.Create(config);
        if (options.Timeout is { } timeout)
        {
            builder.SetTimeout(TimeoutMilliseconds(timeout, nameof(options), nameof(options.Timeout)));
        }
        if (options.ConnectTimeout is { } connectTimeout)
        {
            builder.SetConnectTimeout(
                TimeoutMilliseconds(connectTimeout, nameof(options), nameof(options.ConnectTimeout)));
        }
        if (options.MaxResponseBytes is { } bytes)
        {
            if (bytes is <= 0 or > uint.MaxValue)
            {
                throw new ArgumentOutOfRangeException(nameof(options), bytes,
                    $"{nameof(options.MaxResponseBytes)} must be from 1 to {uint.MaxValue}");
            }
            builder.SetMaxResponseBytes((uint)bytes);
        }
        if (options.Endpoint is { } endpoint)
        {
            builder.SetEndpoint(Text(endpoint));
        }
        if (!options.UseProxy)
        {
            builder.DisableProxy();
        }
        else if (options.Proxy is { } proxy)
        {
            builder.SetProxy(Text(proxy));
        }
        if (options.DisableSandboxClearance)
        {
            builder.DisableSandboxClearance();
        }
        return builder.Build();
    }

    /// <summary>
    /// Send a prepared request once and return the response as it arrived, whatever its
    /// status is. Store it, then pass it to <c>DecodeResponse</c> of the request.
    /// </summary>
    /// <exception cref="NetworkException">
    /// No response arrived. If <see cref="FatooraException.IsUnsent"/> is false, ZATCA may
    /// have received the request.
    /// </exception>
    public ZatcaHttpResponse Send(InvoiceRequest request) => SendInvoiceRequest(request);

    /// <inheritdoc cref="Send(InvoiceRequest)"/>
    public ZatcaHttpResponse Send(ComplianceRequest request) => SendComplianceRequest(request);

    /// <inheritdoc cref="Send(InvoiceRequest)"/>
    public ZatcaHttpResponse Send(ProductionRequest request) => SendProductionRequest(request);

    /// <inheritdoc cref="Send(InvoiceRequest)"/>
    public ZatcaHttpResponse Send(RenewalRequest request) => SendRenewalRequest(request);

    /// <summary>
    /// The address in ASCII: escaped, with an international host as punycode. A relative one
    /// is refused by the library.
    /// </summary>
    private static string Text(Uri address)
    {
        if (!address.IsAbsoluteUri) return address.OriginalString;
        if (System.Text.Ascii.IsValid(address.Host)) return address.AbsoluteUri;
        return new UriBuilder(address) { Host = address.IdnHost }.Uri.AbsoluteUri;
    }

    /// <summary>
    /// Create a client whose requests fail with a network error once they take
    /// longer than <paramref name="timeout"/>, from connecting until the response
    /// body is read. The timeout is rounded up to whole milliseconds.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="config"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException">
    /// <paramref name="timeout"/> is zero, negative (including
    /// <see cref="System.Threading.Timeout.InfiniteTimeSpan"/>), or longer than
    /// 4294967.295 seconds (<see cref="uint.MaxValue"/> milliseconds).
    /// </exception>
    /// <exception cref="FatooraException"></exception>
    public static ZatcaClient WithTimeout(Config config, TimeSpan timeout)
    {
        ArgumentNullException.ThrowIfNull(config);
        return WithTimeoutMilliseconds(config, TimeoutMilliseconds(timeout, nameof(timeout), nameof(timeout)));
    }

    /// <summary>A positive timeout in whole milliseconds, rounded up, that fits the native u32.</summary>
    private static uint TimeoutMilliseconds(TimeSpan timeout, string argument, string setting)
    {
        if (timeout <= TimeSpan.Zero)
        {
            throw new ArgumentOutOfRangeException(argument, timeout, $"{setting} must be positive");
        }
        long milliseconds = timeout.Ticks / TimeSpan.TicksPerMillisecond
            + (timeout.Ticks % TimeSpan.TicksPerMillisecond == 0 ? 0 : 1);
        if (milliseconds > MaxTimeoutMilliseconds)
        {
            throw new ArgumentOutOfRangeException(argument, timeout,
                $"{setting} must be at most 4294967.295 seconds");
        }
        return (uint)milliseconds;
    }
}
