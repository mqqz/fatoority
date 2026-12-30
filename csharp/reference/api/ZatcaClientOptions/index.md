[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaClientOptions

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaClientOptions/

Settings for `ZatcaClient.Create`. Everything you leave out keeps its default.

## Properties

| Property | Description |
| --- | --- |
| `TimeSpan? Timeout { get; init; }` | Limits each whole request, from connecting until the response is read. After a timeout ZATCA may still have processed it. The default is 60 seconds. It is rounded up to whole milliseconds, and can be at most 4294967.295 seconds. |
| `TimeSpan? ConnectTimeout { get; init; }` | Limits making a connection, with the DNS lookup and the TLS handshake. It counts towards `Timeout`. The default is 10 seconds. It is rounded up to whole milliseconds, and can be at most 4294967.295 seconds. |
| `long? MaxResponseBytes { get; init; }` | Limits the size of a response, in bytes. Reading stops at the limit, and the request throws a `NetworkException`. The default is 16 MiB, and the most is 4294967295. |
| `Uri? Endpoint { get; init; }` | Sends the requests, with the credentials and invoices in them, to another address: a test server, or a gateway that you are allowed to use. A production client only takes an `https` address, or `http` to this machine. |
| `Uri? Proxy { get; init; }` | Sends every request through this HTTP proxy, whatever the proxy settings of the system are. The address can have a user name and password. A production client does not take a proxy together with an `http` endpoint. Without it, requests to an `https` address use the proxy of the system. |
| `bool UseProxy { get; init; }` | Set this to `false` to always connect directly: neither `Proxy` nor the proxy of the system is used. |
| `bool DisableSandboxClearance { get; init; }` | Makes the sandbox answer every clearance as if ZATCA had disabled clearance, to try what your application does then. It changes nothing at ZATCA. For simulation and production, creating the client throws an `InvalidInputException`. |
