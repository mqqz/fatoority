using System;

namespace Fatoora;

#nullable enable

public partial class ZatcaClientBuilder
{
    /// <summary>
    /// Limit each whole request, from connecting until the response is read. After a
    /// timeout ZATCA may still have processed it. Until you set it, 60 seconds.
    /// The timeout is rounded up to whole milliseconds.
    /// </summary>
    /// <exception cref="ArgumentOutOfRangeException">
    /// <paramref name="timeout"/> is zero, negative, or longer than 4294967.295 seconds.
    /// </exception>
    /// <exception cref="FatooraException"></exception>
    public void SetTimeout(TimeSpan timeout) =>
        SetTimeoutMilliseconds(ZatcaClient.TimeoutMilliseconds(timeout));

    /// <summary>
    /// Limit making a connection, with the DNS lookup and the TLS handshake. It counts
    /// towards the timeout of the request. Until you set it, 10 seconds.
    /// The timeout is rounded up to whole milliseconds.
    /// </summary>
    /// <exception cref="ArgumentOutOfRangeException">
    /// <paramref name="timeout"/> is zero, negative, or longer than 4294967.295 seconds.
    /// </exception>
    /// <exception cref="FatooraException"></exception>
    public void SetConnectTimeout(TimeSpan timeout) =>
        SetConnectTimeoutMilliseconds(ZatcaClient.TimeoutMilliseconds(timeout));
}
