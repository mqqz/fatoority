---
title: "Renew ZATCA Credentials{{ in_language }}"
description: Renew ZATCA production credentials in {{ language }} before the certificate expires, run the compliance checks again, and keep the invoice chain right.
---

# Renew your credentials

Your production certificate expires, and you cannot sign with an expired one. Renew it while the old one still works.

You need the credentials you use now, access to the Fatoora portal, and the sample invoices that you sent when you
[got your first credentials](api.md#get-credentials).

## Find the expiry date { #expiry }

Put the date in your calendar or your monitoring.

=== "CLI"

    `fatoora cert-info --cert certificate.pem` shows the date.

=== "Other languages"

    {{ api("Certificate.not_after", java="Certificate.getNotAfter") }} gives you the date. The
    certificate is [in your credentials](api.md#use-the-certificate).

## Renew { #renew }

1. Send the invoices that are still waiting. We do not know whether ZATCA accepts an invoice that was signed with the
   old certificate after you renewed.
2. [Create a new key and CSR](csr.md), and get an OTP from the Fatoora portal.
3. Ask for the renewal with your current credentials. ZATCA responds with new *compliance* credentials. You cannot
   report or clear invoices with them.
4. Sign your sample invoices with the certificate in those credentials and the new key, and send them to the
   compliance check.
5. Get the new production credentials.
6. Only now replace the old key, certificate and secret, all together. ZATCA revokes the old ones.

=== "CLI"

    `$API` is the address of your [environment](../reference/configuration.md), and
    `credentials.json` has the credentials you use now:

    ```sh
    curl -s -X PATCH $API/production/csids -H 'Accept-Version: V2' -H "OTP: $ZATCA_OTP" \
      -u "$(jq -r '.binarySecurityToken + ":" + .secret' credentials.json)" \
      --json "{\"csr\": \"$(base64 < new-csr.pem | tr -d '\n')\"}" -w '%{stderr}HTTP %{http_code}\n' > renewal.json
    ```

    `renewal.json` has a `dispositionMessage` that has to match the status:

    | Response | What to do |
    | --- | --- |
    | `HTTP 428`, `NOT_COMPLIANT` | Use `renewal.json` as `compliance.json` in [parts 2 and 3](api.md#get-credentials) |
    | `HTTP 200`, `ISSUED` | These are the new production credentials |
    | Anything else | Do not use the response. Keep the old credentials. |

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/renewal.dart:renew"
    ```

=== "Other languages"

    {{ snippet("renewal", "renew") }}

{% if slug != "cli" %}
If the response is lost or not clear, [get a new OTP and ask again](../reference/credentials.md#unclear-renewal). ZATCA
takes an OTP only once, also when the request failed.

{% endif %}
**Rehearse this in simulation.** The sandbox skips the checks and gives you the production credentials in step 3. Its
certificate is a public sample that does not match your key, so you cannot sign with it.

## Decide where the chain goes on { #chain-after-renewal }

**Ask ZATCA whether the invoice counter restarts with the new credentials.**
Its staff [say that it starts at 1 again](https://zatca1.discourse.group/t/invoice-counter-value-reset/659),
but its [E-Invoicing Implementation Resolution](https://zatca.gov.sa/en/E-Invoicing/Introduction/LawsAndRegulations/Documents/E-Invoicing%20Implementation%20Resolution_EN.pdf)
says that the counter cannot be reset.
{% if slug != "cli" %}

The library does not choose for you:

{% set first = {"rust": "ChainPosition::first()", "csharp": "ChainPosition.First()", "c": "fatoora_chain_position_first"}.get(slug, "ChainPosition.first()") %}
{% set after = {"rust": "ChainPosition::after", "csharp": "ChainPosition.After", "c": "fatoora_chain_position_after"}.get(slug, "ChainPosition.after") %}
- If it restarts, use `{{ first }}` for the first invoice with the new credentials.
- If it goes on, use `{{ after }}` with the last invoice you issued.
{% endif %}

[What we found](https://docs.fatoority.com/development/chain-evidence/#the-counter-after-a-renewal) has all the sources.

## Next

- [Fix common errors](troubleshooting.md)
{% if slug != "cli" %}
- [Credentials reference](../reference/credentials.md), with every outcome of a renewal
{% endif %}
