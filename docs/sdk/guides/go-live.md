---
title: "Go Live with ZATCA E-Invoicing{{ in_language }}"
description: A short checklist for moving a {{ language }} integration from the ZATCA sandbox to production.
---

# Go live

Your integration works in the sandbox. Go through this list before you issue
real invoices.

## 1. Rehearse in simulation

Simulation behaves like production but has no legal effect. Register a device
there, and send every kind of invoice you plan to issue.

=== "CLI"

    Create the CSR with `--env simulation`, and replace `developer-portal` with
    `simulation` in the API address.

=== "Other languages"

    Use {{ api("Environment.SIMULATION", csharp="ZatcaEnvironment.Simulation", javascript="Environment.Simulation", kotlin="Environment.Simulation", java="Environment.Simulation", rust="Environment::Simulation", dart="Environment.simulation", c="FATOORA_SIMULATION") }}
    everywhere: for the CSR, the client and the credentials.

## 2. Register every device

Each till, server or branch that issues invoices is its own device. Each one needs
its own key, CSR, certificate, token and secret. [Get credentials](api.md#get-credentials)
for each of them in production; sandbox and simulation credentials do not work there.

=== "CLI"

    Create the CSR with `--env production`, and use `core` in the API address.

=== "Other languages"

    Use {{ api("Environment.PRODUCTION", csharp="ZatcaEnvironment.Production", javascript="Environment.Production", kotlin="Environment.Production", java="Environment.Production", rust="Environment::Production", dart="Environment.production", c="FATOORA_PRODUCTION") }}.

## 3. Keep the invoice chain safe

Store these in **one database transaction** for every invoice:

- the counter, which goes up by one
- the invoice hash, which goes into the next invoice
- the signed XML, exactly as it is

Lock the device's row while you do it, so two sales cannot get the same number.
Move on to the next invoice even if ZATCA has not answered yet: the chain follows
what you issued, not what ZATCA accepted.

{% if slug != "cli" %}
A [chain position](../reference/invoice-model.md#chain-position) gives you the next counter and
previous hash from the stored ones. It does not store or lock anything itself.

Before you store a signed invoice, [check it strictly](../reference/invoice-validation.md#issuance)
against that position. An invoice that fails was never issued, so the next one can take its place. An
invoice that ZATCA refuses was issued and [keeps its place](../reference/api-client.md#corrections).
{% endif %}

## 4. Protect the private key

Load it from a secret manager and never put it in your code or your app.
Better still, [keep it in an HSM or KMS](external-signing.md).

## 5. Send reliably

- Put the signed XML in a queue{% if slug != "cli" %}, [read it again](../reference/api-client.md#store-and-send) to send it{% endif %}, and report simplified ones **within 24 hours**.
- After a timeout or server error, send the same XML again. Do not sign it again: the hash would stay the same, but
  you would no longer have the document that ZATCA may have received.
- Give buyers of standard invoices the version ZATCA returned.
- Store every answer{% if slug != "cli" %}, so that you can [read it again](../reference/api-client.md#stored-responses) after a restart{% endif %}. Send yourself an alert for rejections and for a queue that grows.

See [what each result means](api.md#read-the-result).

## 6. Plan the renewal

Production certificates expire. Put the date in your calendar or monitoring, and
renew before it.

=== "CLI"

    `fatoora cert-info --cert certificate.pem` shows the date.

=== "Other languages"

    {{ api("Certificate.not_after", java="Certificate.getNotAfter") }} gives you the date. The
    certificate is [in your credentials](api.md#use-the-certificate).

A renewal is much like the first time:

1. Create a new key and CSR, and get an OTP from the Fatoora portal.
2. Renew with your current credentials. ZATCA answers with new *compliance* credentials.
3. Sign your sample invoices with the new certificate and check them, as when you
   [got your first credentials](api.md#get-credentials).
4. Get the new production credentials. Only now replace the old ones.

**Ask ZATCA whether the invoice counter restarts with the new credentials.**{ #chain-after-renewal }
Its staff [say that it starts at 1 again](https://zatca1.discourse.group/t/invoice-counter-value-reset/659),
but its [E-Invoicing Implementation Resolution](https://zatca.gov.sa/en/E-Invoicing/Introduction/LawsAndRegulations/Documents/E-Invoicing%20Implementation%20Resolution_EN.pdf)
says that the counter cannot be reset. {% if slug != "cli" %}The library does not choose for you:

{% set first = {"rust": "ChainPosition::first()", "csharp": "ChainPosition.First()", "c": "fatoora_chain_position_first"}.get(slug, "ChainPosition.first()") %}
{% set after = {"rust": "ChainPosition::after", "csharp": "ChainPosition.After", "c": "fatoora_chain_position_after"}.get(slug, "ChainPosition.after") %}
- If it restarts, use `{{ first }}` for the first invoice with the new credentials.
- If it goes on, use `{{ after }}` with the last invoice you issued.

{% endif %}[What we found](https://docs.fatoority.com/development/chain-evidence/#the-counter-after-a-renewal) has all the sources.

Rehearse this in simulation. The sandbox gives you the production credentials in step 2, without
the checks.

=== "CLI"

    `$API` is the address of your [environment](../reference/configuration.md), and
    `credentials.json` has the credentials you use now:

    ```sh
    curl -s -X PATCH $API/production/csids -H 'Accept-Version: V2' -H "OTP: $ZATCA_OTP" \
      -u "$(jq -r '.binarySecurityToken + ":" + .secret' credentials.json)" \
      --json "{\"csr\": \"$(base64 < new-csr.pem | tr -d '\n')\"}" -w '%{stderr}HTTP %{http_code}\n' > renewal.json
    ```

    `renewal.json` has a `dispositionMessage` that has to match the status:

    | Answer | What to do |
    | --- | --- |
    | `HTTP 428`, `NOT_COMPLIANT` | Use `renewal.json` as `compliance.json` in [parts 2 and 3](api.md#get-credentials) |
    | `HTTP 200`, `ISSUED` | These are the new production credentials |
    | Anything else | Do not use the answer. Keep the old credentials. |

=== "Other languages"

    See the [code for a renewal](../reference/api-client.md#renewal).

## Requirements from ZATCA

These steps cover the software. For the legal requirements, read ZATCA's
[developer pages](https://zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/Pages/default.aspx) and
[technical guidelines](https://www.zatca.gov.sa/ar/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing%20Detailed%20Technical%20Guidelines.pdf).
