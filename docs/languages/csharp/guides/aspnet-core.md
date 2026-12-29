---
title: ZATCA E-Invoicing in ASP.NET Core
description: Issue signed ZATCA Phase 2 invoices from an ASP.NET Core endpoint, with one shared signer and a safe invoice chain.
---

# ASP.NET Core

Issue a signed invoice from a web request. One service holds the certificate and
key, so they load once.

## Create the project

```sh
dotnet new web -n ZatcaWeb
cd ZatcaWeb
dotnet add package Fatoority
```

{{ files("certificate.pem", "private-key.pem") }}

## Add the service

Replace `Program.cs` with this ([download](/assets/examples/sdk/csharp/AspNetCore.cs)):

```csharp
--8<-- "docs/assets/examples/sdk/csharp/AspNetCore.cs"
```

Run it and create an invoice:

```sh
dotnet run --urls http://localhost:5000
```

```sh
curl -X POST localhost:5000/invoices -H 'content-type: application/json' \
  -d '{"invoiceId": "INV-1", "lines": [{"description": "Notebook", "quantity": 2, "unitPrice": 50}]}'
```

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

## Before production

- Keep the counter and the last hash in your database, and lock the device's row
  while you issue an invoice. The example keeps them in memory, so a restart begins a second chain.
- Load the certificate and key from Azure Key Vault or another secret store.
- Send invoices to ZATCA from a background service, so a slow network does not slow
  down the sale. The client's methods block; in `async` code send a
  [prepared request](../reference/stored-responses.md#http-failures-and-custom-transport)
  with your own `HttpClient`.

## Next

- [Report the invoice](api.md)
- [Show the QR code](qr.md)
- [Go live](go-live.md)
