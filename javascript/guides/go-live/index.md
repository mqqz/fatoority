# Go live

Source: https://docs.fatoority.com/javascript/guides/go-live/

Your integration works in the sandbox. Go through this list before you issue
real invoices.

## 1. Rehearse in simulation

Simulation behaves like production but has no legal effect. Register a device
there, and send every kind of invoice you plan to issue.

Use `Environment.Simulation`
everywhere: for the CSR, the client and the credentials.

## 2. Register every device

Each till, server or branch that issues invoices is its own device. Each one needs
its own key, CSR, certificate, token and secret. [Get credentials](https://docs.fatoority.com/javascript/guides/api/#get-credentials)
for each of them in production; sandbox and simulation credentials do not work there.

Use `Environment.Production`.

## 3. Keep the invoice chain safe

Store these in **one database transaction** for every invoice:

- the counter, which goes up by one
- the invoice hash, which goes into the next invoice
- the signed XML, exactly as it is

Lock the device's row while you do it, so two sales cannot get the same number.
Move on to the next invoice even if ZATCA has not responded yet: the chain follows
what you issued, not what ZATCA accepted.

**New in 0.9** A [chain position](https://docs.fatoority.com/javascript/reference/invoice-model/#chain-position) gives you the next counter and
previous hash from the stored ones. It does not store or lock anything itself.

**New in 0.9** Before you store a signed invoice, run the [strict check](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance)
against that position. An invoice that fails was never issued, so the next one can take its place. An
invoice that ZATCA refuses was issued and [keeps its place](https://docs.fatoority.com/javascript/reference/send-again/#corrections).

## 4. Protect the private key

Load it from a secret manager and never put it in your code or your app.
Better still, [keep it in an HSM or KMS](https://docs.fatoority.com/javascript/guides/external-signing/).

## 5. Send reliably

- Put the signed XML in a queue, [read it again](https://docs.fatoority.com/javascript/reference/send-again/#store-and-send) to send it, and report simplified ones **within 24 hours**.
- After a timeout or server error, send the same XML again, and [never a new copy](https://docs.fatoority.com/javascript/reference/send-again/#send-the-same-xml).
- Give buyers of standard invoices the version ZATCA returned.
- Store every response, so that you can [read it again](https://docs.fatoority.com/javascript/reference/stored-responses/) after a restart. Send yourself an alert for rejections and for a queue that grows.

See [what each result means](https://docs.fatoority.com/javascript/guides/api/#read-the-result).

## 6. Plan the renewal

Production certificates expire. Put the date in your calendar or monitoring now, and rehearse
[a renewal](https://docs.fatoority.com/javascript/guides/renewal/) in simulation. Ask ZATCA whether the invoice counter restarts then, because
[its own sources disagree](https://docs.fatoority.com/javascript/guides/renewal/#chain-after-renewal).

`Certificate.notAfter` gives you the date. The
certificate is [in your credentials](https://docs.fatoority.com/javascript/guides/api/#use-the-certificate).

## Requirements from ZATCA

These steps cover the software. For the legal requirements, read ZATCA's
[developer pages](https://zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/Pages/default.aspx) and
[technical guidelines](https://www.zatca.gov.sa/ar/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing%20Detailed%20Technical%20Guidelines.pdf).
