import os
from fatoora import (
    Config, Environment, ProductionCsid, SignedInvoice, ZatcaClient,
)

# Use credentials issued for this same environment.
environment = Environment.NON_PRODUCTION
token = os.environ["ZATCA_TOKEN"]
secret = os.environ["ZATCA_SECRET"]
with ZatcaClient(Config(environment)) as client:
    with ProductionCsid(
        environment, token=token, secret=secret
    ) as credentials:
        with SignedInvoice.from_file("signed.xml") as invoice:
            with client.report_simplified_invoice(
                invoice, credentials, accept_language="en"
            ) as response:
                response.ensure_accepted()
                print("Invoice reporting accepted:", response.outcome.name)
