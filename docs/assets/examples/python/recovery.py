from pathlib import Path

from fatoora import HttpResponse, InvoiceOperation, ValidationResponse

BODY, DETAILS = Path("response.body"), Path("response.txt")


# --8<-- [start:store]
def store(operation: InvoiceOperation, response: HttpResponse) -> None:
    """Keep an answer, also one that broke off. A database row with four columns works as well."""
    BODY.write_bytes(response.body)
    DETAILS.write_text(f"{operation.name} {response.status} {response.is_complete}")


def load() -> ValidationResponse:
    """Read the answer again. This needs no client, invoice or credentials.

    An answer that broke off raises an error, and never gives the outcome of the part that arrived.
    """
    operation, status, is_complete = DETAILS.read_text().split()
    response = HttpResponse(int(status), {}, BODY.read_bytes(), is_complete=is_complete == "True")
    return ValidationResponse.decode_http_response(InvoiceOperation[operation], response)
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
