[All types](https://docs.fatoority.com/python/reference/api/)

# AsyncZatcaClient

Source: https://docs.fatoority.com/python/reference/api/AsyncZatcaClient/

Asynchronous ZATCA gateway client for `asyncio`.

It has the methods of `fatoora.ZatcaClient`, as coroutines, and returns the same objects and raises the same errors. The native library builds and decodes each request; httpx sends it, without following redirects.

`timeout`, `connect_timeout`, `max_response_bytes`, `endpoint`, `proxy` and `disable_sandbox_clearance` are the settings of `fatoora.ZatcaClient`, with the same defaults.

Pass `http_client` to send through your own `httpx.AsyncClient` (to share its connection pool, proxies or TLS settings). Its own timeouts also apply. `connect_timeout` and `proxy` belong to that client, so setting one of them here as well raises `ValueError`. Closing this client leaves it open. Without one, the client creates an `httpx.AsyncClient` and closes it in `aclose`. Use `async with` to close the client when done.

Requires httpx: `pip install "fatoority[async]"`.

## Constructor

### `AsyncZatcaClient`

```python
AsyncZatcaClient(
    config: Config,
    *,
    timeout: Optional[Union[float, timedelta]]=None,
    connect_timeout: Optional[Union[float, timedelta]]=None,
    max_response_bytes: Optional[int]=None,
    endpoint: Optional[str]=None,
    proxy: Union[str, Literal[False], None]=None,
    disable_sandbox_clearance: bool=False,
    http_client: Optional['httpx.AsyncClient']=None
)
```

## Methods

### `prepare_request_compliance_csid`

```python
prepare_request_compliance_csid(csr: Csr, otp: str) -> ComplianceRequest
```

Prepare `request_compliance_csid` for `send` or your own HTTP client.

### `prepare_request_production_csid`

```python
prepare_request_production_csid(ccsid: ComplianceCsid) -> ProductionRequest
```

Prepare `request_production_csid` for `send` or your own HTTP client.

### `prepare_renew_csid`

```python
prepare_renew_csid(
    pcsid: ProductionCsid,
    csr: Csr,
    otp: str,
    accept_language: Optional[str]=None
) -> RenewalRequest
```

Prepare `renew_csid` for `send` or your own HTTP client.

### `prepare_check_invoice_compliance`

```python
prepare_check_invoice_compliance(
    invoice: SignedInvoice,
    ccsid: ComplianceCsid
) -> InvoiceRequest
```

Prepare `check_invoice_compliance` for `send` or your own HTTP client.

### `prepare_report_simplified_invoice`

```python
prepare_report_simplified_invoice(
    invoice: SignedInvoice,
    pcsid: ProductionCsid,
    *,
    accept_language: Optional[str]=None
) -> InvoiceRequest
```

Prepare `report_simplified_invoice` for `send` or your own HTTP client.

### `prepare_clear_standard_invoice`

```python
prepare_clear_standard_invoice(
    invoice: SignedInvoice,
    pcsid: ProductionCsid,
    *,
    accept_language: Optional[str]=None
) -> InvoiceRequest
```

Prepare `clear_standard_invoice` for `send` or your own HTTP client.

Leave `accept_language` unset, or `en`: a `ClearanceDisabledError` is only recognised in English.

### `prepare_report_standard_invoice`

```python
prepare_report_standard_invoice(
    invoice: SignedInvoice,
    pcsid: ProductionCsid,
    *,
    accept_language: Optional[str]=None
) -> InvoiceRequest
```

Prepare `report_standard_invoice` for `send` or your own HTTP client.

Use it only after the clearance of this invoice raised `ClearanceDisabledError`.

### `aclose`

```python
async aclose() -> None
```

Close the client, and the `httpx.AsyncClient` it created (not one passed in).

### `request_compliance_csid`

```python
async request_compliance_csid(csr: Csr, otp: str) -> ComplianceCsid
```

Exchange a CSR and OTP for compliance CSID credentials.

### `request_production_csid`

```python
async request_production_csid(ccsid: ComplianceCsid) -> ProductionCsid
```

Exchange compliance credentials for production CSID credentials.

### `renew_csid`

```python
async renew_csid(
    pcsid: ProductionCsid,
    csr: Csr,
    otp: str,
    accept_language: Optional[str]=None
) -> RenewalOutcome
```

Renew production credentials with a new CSR and OTP. ZATCA normally returns `ComplianceRequired`: the new certificate must pass the compliance checks first.

`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value raises `InvalidInputError`.

### `check_invoice_compliance`

```python
async check_invoice_compliance(
    invoice: SignedInvoice,
    ccsid: ComplianceCsid
) -> ValidationResponse
```

### `report_simplified_invoice`

```python
async report_simplified_invoice(
    invoice: SignedInvoice,
    pcsid: ProductionCsid,
    *,
    accept_language: Optional[str]=None
) -> ValidationResponse
```

Report a simplified invoice.

`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value raises `InvalidInputError`.

### `clear_standard_invoice`

```python
async clear_standard_invoice(
    invoice: SignedInvoice,
    pcsid: ProductionCsid,
    *,
    accept_language: Optional[str]=None
) -> ValidationResponse
```

Clear a standard invoice.

Raises `ClearanceDisabledError` if ZATCA says that clearance is disabled. Then pass the same invoice to `report_standard_invoice`. Only the English message is recognised, so leave `accept_language` unset, or `en`.

### `report_standard_invoice`

```python
async report_standard_invoice(
    invoice: SignedInvoice,
    pcsid: ProductionCsid,
    *,
    accept_language: Optional[str]=None
) -> ValidationResponse
```

Report a standard invoice, credit note or debit note while ZATCA has disabled clearance. The response has no cleared invoice.

Use it only after the clearance of this invoice raised `ClearanceDisabledError`, and pass the same signed invoice. HTTP 409 raises `ApiError` here: ZATCA describes it as a duplicate only for simplified invoices. The invoice may already be reported, so read the message.

`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value raises `InvalidInputError`.

### `send`

```python
async send(request: PreparedRequest) -> HttpResponse
```

Send a prepared request once and return the response as it arrived, whatever its status is.

Store it, then pass it to `decode_response` of the request. The other methods do both in one step. Raises `NetworkError` if no response arrived. Unless its `is_unsent` is true, ZATCA may have received the request. With your own `http_client`, `is_unsent` is not true for a failed connection, because that client may have tried more than once.
