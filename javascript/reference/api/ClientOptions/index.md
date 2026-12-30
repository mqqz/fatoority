[All types](https://docs.fatoority.com/javascript/reference/api/)

# ClientOptions

Source: https://docs.fatoority.com/javascript/reference/api/ClientOptions/

Settings for a client.

```ts
interface ClientOptions extends Pick<TransportOptions, 'fetch' | 'timeoutMs' | 'maxResponseBytes'>
```

## Properties

| Property | Description |
| --- | --- |
| `endpoint?: string` | Send the requests, with the credentials and invoices in them, to another address: a test server, or a gateway that you are allowed to use. A production client only takes an `https` address, or `http` to this machine. |
| `disableSandboxClearance?: boolean` | Make the sandbox answer every clearance as if ZATCA had disabled clearance, to try what your application does then. It changes nothing at ZATCA. For simulation and production the constructor throws an `InvalidInputError`. |
