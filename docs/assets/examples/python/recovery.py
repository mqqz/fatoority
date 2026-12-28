import json
from pathlib import Path

from fatoora import HttpResponse, InvoiceOperation, ValidationResponse

BODY, DETAILS = Path("response.body"), Path("response.txt")


# --8<-- [start:store]
def store(operation: InvoiceOperation, response: HttpResponse) -> None:
    """Keep an answer, also one that broke off or is too large. A database row with six columns works as well."""
    BODY.write_bytes(response.body)
    wait = response.retry_after
    DETAILS.write_text(json.dumps([
        operation.name, response.status, response.is_complete, response.exceeded_limit,
        None if wait is None else int(wait.total_seconds())]))


def load() -> ValidationResponse:
    """Read the answer again. This needs no client, invoice or credentials.

    An incomplete answer raises the same kind of error as before, and never gives the outcome of the
    part that arrived.
    """
    operation, status, is_complete, exceeded_limit, wait = json.loads(DETAILS.read_text())
    # An error keeps how long the server asked you to wait.
    headers = {} if wait is None else {"Retry-After": str(wait)}
    response = HttpResponse(status, headers, BODY.read_bytes(),
                            is_complete=is_complete, exceeded_limit=exceeded_limit)
    return ValidationResponse.decode_response(InvoiceOperation[operation], response)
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
