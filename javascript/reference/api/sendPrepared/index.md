[All types](https://docs.fatoority.com/javascript/reference/api/)

# sendPrepared

Source: https://docs.fatoority.com/javascript/reference/api/sendPrepared/

Send a prepared request with your own `fetch` and decode the answer. To keep the answer as it arrived, use `ZatcaClient.send`.

```ts
function sendPrepared(request: InvoiceRequest, options?: TransportOptions): Promise<ValidationResponse>
function sendPrepared(request: ComplianceRequest, options?: TransportOptions): Promise<ComplianceCsid>
function sendPrepared(request: ProductionRequest, options?: TransportOptions): Promise<ProductionCsid>
function sendPrepared(request: RenewalRequest, options?: TransportOptions): Promise<RenewalOutcome>
```
