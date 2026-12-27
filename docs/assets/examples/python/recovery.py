from pathlib import Path

from fatoora import HttpResponse, InvoiceOperation, ValidationResponse

BODY, DETAILS = Path("response.body"), Path("response.txt")


# --8<-- [start:store]
def store(operation: InvoiceOperation, response: HttpResponse) -> None:
    """Keep an answer. A database row with three columns works as well."""
    if not response.is_complete:
        return  # It broke off, so it proves nothing. Send the same signed XML again.
    BODY.write_bytes(response.body)
    DETAILS.write_text(f"{operation.name} {response.status}")


def load() -> ValidationResponse:
    """Read the answer again. This needs no client, invoice or credentials."""
    operation, status = DETAILS.read_text().split()
    return ValidationResponse.decode_response(InvoiceOperation[operation], int(status), BODY.read_bytes())
# --8<-- [end:store]


if DETAILS.exists():
    response = load()
    print("Outcome:", response.outcome.name)
    for message in response.validation_results.warning_messages:
        print("Warning:", message.code)
else:
    # ``client.send(request)`` gives you ZATCA's answer. We made this one up.
    body = b"""{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                "reportingStatus": "REPORTED"}"""
    store(InvoiceOperation.REPORTING, HttpResponse(200, {}, body))
    print("Stored the answer. Run this again to read it.")
