[All types](https://docs.fatoority.com/python/reference/api/)

# ZatcaClient

Source: https://docs.fatoority.com/python/reference/api/ZatcaClient/

Blocking ZATCA gateway client. Reuse one client: it keeps its connections open.

Every setting is optional:

`timeout` limits each whole request, from connecting until the response body is read, in seconds (`int`/`float`) or as a `datetime.timedelta`. It is rounded up to whole milliseconds. A request that exceeds it raises `NetworkError`, and ZATCA may still have processed it. The default is 60 seconds.

`connect_timeout` limits making the connection, and counts towards `timeout`. The default is 10 seconds.

`max_response_bytes` limits the size of a response. A larger one raises `NetworkError`. The default is 16 MiB.

`endpoint` sends the requests, with the credentials and invoices in them, to another address: a test server, or a gateway that you are allowed to use. A production client only takes an `https` address, or `http` to this machine.

`proxy` is the URL of an HTTP proxy for every request, or `False` to connect directly. By default, `https` requests use the proxy of the system. A production client does not take a proxy together with an `http` endpoint.

`disable_sandbox_clearance=True` makes the sandbox answer every clearance as if ZATCA had disabled clearance, to try what your application does then. It changes nothing at ZATCA. For simulation and production it raises `InvalidInputError`.

## Constructor

### `ZatcaClient`

```python
ZatcaClient(
    config: Config,
    *,
    timeout: Optional[Union[float, timedelta]]=None,
    connect_timeout: Optional[Union[float, timedelta]]=None,
    max_response_bytes: Optional[int]=None,
    endpoint: Optional[str]=None,
    proxy: Union[str, Literal[False], None]=None,
    disable_sandbox_clearance: bool=False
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

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `send`

```python
send(request: PreparedRequest) -> HttpResponse
```

Send a prepared request once and return the response as it arrived, whatever its status is.

Store it, then pass it to `decode_response` of the request. The methods below do both in one step. Raises `NetworkError` if no response arrived. Unless its `is_unsent` is true, ZATCA may have received the request.

### `request_compliance_csid`

```python
request_compliance_csid(csr: Csr, otp: str) -> ComplianceCsid
```

Exchange a CSR and OTP for compliance CSID credentials.

### `request_production_csid`

```python
request_production_csid(ccsid: ComplianceCsid) -> ProductionCsid
```

Exchange compliance credentials for production CSID credentials.

### `renew_csid`

```python
renew_csid(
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
check_invoice_compliance(
    invoice: SignedInvoice,
    ccsid: ComplianceCsid
) -> ValidationResponse
```

### `report_simplified_invoice`

```python
report_simplified_invoice(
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
clear_standard_invoice(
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
report_standard_invoice(
    invoice: SignedInvoice,
    pcsid: ProductionCsid,
    *,
    accept_language: Optional[str]=None
) -> ValidationResponse
```

Report a standard invoice, credit note or debit note while ZATCA has disabled clearance. The response has no cleared invoice.

Use it only after the clearance of this invoice raised `ClearanceDisabledError`, and pass the same signed invoice. HTTP 409 raises `ApiError` here: ZATCA describes it as a duplicate only for simplified invoices. The invoice may already be reported, so read the message.

`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value raises `InvalidInputError`.
