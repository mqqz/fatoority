from pathlib import Path

from fatoora import InvoiceOperation, ValidationResponse

BODY, DETAILS = Path("response.body"), Path("response.txt")


# --8<-- [start:store]
def store(operation: InvoiceOperation, status: int, body: bytes) -> None:
    """Keep an answer. A database row with three columns works as well."""
    BODY.write_bytes(body)
    DETAILS.write_text(f"{operation.name} {status}")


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
    # This is where your HTTP client gets ZATCA's answer. We made this one up.
    body = b"""{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                "reportingStatus": "REPORTED"}"""
    store(InvoiceOperation.REPORTING, 200, body)
    print("Stored the answer. Run this again to read it.")
