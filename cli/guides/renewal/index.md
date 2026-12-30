# Renew your credentials

Source: https://docs.fatoority.com/cli/guides/renewal/

Your production certificate expires, and you cannot sign with an expired one. Renew it while the old one still works.

You need the credentials you use now, access to the Fatoora portal, and the sample invoices that you sent when you
[got your first credentials](https://docs.fatoority.com/cli/guides/api/#get-credentials).

## Find the expiry date

Put the date in your calendar or your monitoring.

`fatoora cert-info --cert certificate.pem` shows the date.

## Renew

1. Send the invoices that are still waiting. We do not know whether ZATCA accepts an invoice that was signed with the
   old certificate after you renewed.
2. [Create a new key and CSR](https://docs.fatoority.com/cli/guides/csr/), and get an OTP from the Fatoora portal.
3. Ask for the renewal with your current credentials. ZATCA responds with new *compliance* credentials. You cannot
   report or clear invoices with them.
4. Sign your sample invoices with the certificate in those credentials and the new key, and send them to the
   compliance check.
5. Get the new production credentials.
6. Only now replace the old key, certificate and secret, all together. ZATCA revokes the old ones.

`$API` is the address of your [environment](https://docs.fatoority.com/cli/reference/configuration/), and
`credentials.json` has the credentials you use now:

```sh
curl -s -X PATCH $API/production/csids -H 'Accept-Version: V2' -H "OTP: $ZATCA_OTP" \
  -u "$(jq -r '.binarySecurityToken + ":" + .secret' credentials.json)" \
  --json "{\"csr\": \"$(base64 < new-csr.pem | tr -d '\n')\"}" -w '%{stderr}HTTP %{http_code}\n' > renewal.json
```

`renewal.json` has a `dispositionMessage` that has to match the status:

| Response | What to do |
| --- | --- |
| `HTTP 428`, `NOT_COMPLIANT` | Use `renewal.json` as `compliance.json` in [parts 2 and 3](https://docs.fatoority.com/cli/guides/api/#get-credentials) |
| `HTTP 200`, `ISSUED` | These are the new production credentials |
| Anything else | Do not use the response. Keep the old credentials. |

**Rehearse this in simulation.** The sandbox skips the checks and gives you the production credentials in step 3. Its
certificate is a public sample that does not match your key, so you cannot sign with it.

## Decide where the chain goes on

**Ask ZATCA whether the invoice counter restarts with the new credentials.**
Its staff [say that it starts at 1 again](https://zatca1.discourse.group/t/invoice-counter-value-reset/659),
but its [E-Invoicing Implementation Resolution](https://zatca.gov.sa/en/E-Invoicing/Introduction/LawsAndRegulations/Documents/E-Invoicing%20Implementation%20Resolution_EN.pdf)
says that the counter cannot be reset.

[What we found](https://docs.fatoority.com/development/chain-evidence/#the-counter-after-a-renewal) has all the sources.

## Next

- [Fix common errors](https://docs.fatoority.com/cli/guides/troubleshooting/)
