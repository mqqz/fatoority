using System;

namespace Fatoora;

#nullable enable

/// <summary>
/// Settings for <see cref="ZatcaClient.Create(Config, ZatcaClientOptions)"/>. Everything
/// you leave out keeps its default.
/// </summary>
public sealed class ZatcaClientOptions
{
    /// <summary>
    /// Limits each whole request, from connecting until the response is read. After a
    /// timeout ZATCA may still have processed it. The default is 60 seconds. It is
    /// rounded up to whole milliseconds, and can be at most 4294967.295 seconds.
    /// </summary>
    public TimeSpan? Timeout { get; init; }

    /// <summary>
    /// Limits making a connection, with the DNS lookup and the TLS handshake. It counts
    /// towards <see cref="Timeout"/>. The default is 10 seconds. It is rounded up to whole
    /// milliseconds, and can be at most 4294967.295 seconds.
    /// </summary>
    public TimeSpan? ConnectTimeout { get; init; }

    /// <summary>
    /// Limits the size of a response, in bytes. Reading stops at the limit, and the request
    /// throws a <see cref="NetworkException"/>. The default is 16 MiB, and the most is
    /// 4294967295.
    /// </summary>
    public long? MaxResponseBytes { get; init; }

    /// <summary>
    /// Sends the requests, with the credentials and invoices in them, to another address: a
    /// test server, or a gateway that you are allowed to use. A production client only takes
    /// an <c>https</c> address, or <c>http</c> to this machine.
    /// </summary>
    public Uri? Endpoint { get; init; }

    /// <summary>
    /// Sends every request through this HTTP proxy, whatever the proxy settings of the system
    /// are. The address can have a user name and password. A production client does not take a
    /// proxy together with an <c>http</c> endpoint. Without it, requests to an <c>https</c>
    /// address use the proxy of the system.
    /// </summary>
    public Uri? Proxy { get; init; }

    /// <summary>
    /// Set this to <see langword="false"/> to always connect directly: neither
    /// <see cref="Proxy"/> nor the proxy of the system is used.
    /// </summary>
    public bool UseProxy { get; init; } = true;

    /// <summary>
    /// Makes the sandbox answer every clearance as if ZATCA had disabled clearance, to try
    /// what your application does then. It changes nothing at ZATCA. For simulation and
    /// production, creating the client throws an <see cref="InvalidInputException"/>.
    /// </summary>
    public bool DisableSandboxClearance { get; init; }
}
