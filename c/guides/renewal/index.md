# Renew your credentials

Source: https://docs.fatoority.com/c/guides/renewal/

Your production certificate expires, and you cannot sign with an expired one. Renew it while the old one still works.

You need the credentials you use now, access to the Fatoora portal, and the sample invoices that you sent when you
[got your first credentials](https://docs.fatoority.com/c/guides/api/#get-credentials).

## Find the expiry date

Put the date in your calendar or your monitoring.

`fatoora_certificate_not_after` gives you the date. The
certificate is [in your credentials](https://docs.fatoority.com/c/guides/api/#use-the-certificate).

## Renew

1. Send the invoices that are still waiting. We do not know whether ZATCA accepts an invoice that was signed with the
   old certificate after you renewed.
2. [Create a new key and CSR](https://docs.fatoority.com/c/guides/csr/), and get an OTP from the Fatoora portal.
3. Ask for the renewal with your current credentials. ZATCA responds with new *compliance* credentials. You cannot
   report or clear invoices with them.
4. Sign your sample invoices with the certificate in those credentials and the new key, and send them to the
   compliance check.
5. Get the new production credentials.
6. Only now replace the old key, certificate and secret, all together. ZATCA revokes the old ones.

```c
/* Signs sample number `index` with the new certificate, or sets *sample to NULL after the last one. */
typedef FatooraStatus (*SignSample)(const FatooraComplianceCsid *compliance, size_t index,
                                    FatooraSignedInvoice **sample, FatooraError **error);

/* Sets *out to the new credentials. Keep using `current` until then. */
FatooraStatus renew(const FatooraZatcaClient *client, const FatooraProductionCsid *current,
                    const FatooraCsr *csr, const char *otp, SignSample sign_sample,
                    FatooraProductionCsid **out, FatooraError **error) {
    FatooraRenewalOutcome *outcome = NULL;
    FatooraComplianceCsid *compliance = NULL;
    FatooraStatus status = fatoora_zatca_client_renew_csid(client, current, csr, otp, NULL, &outcome, error);
    if (status == FATOORA_OK) status = fatoora_renewal_outcome_production_csid(outcome, out, error);
    if (status == FATOORA_OK) status = fatoora_renewal_outcome_compliance_csid(outcome, &compliance, error);
    fatoora_renewal_outcome_free(outcome);
    if (status != FATOORA_OK || compliance == NULL) return status; /* Failed, or already renewed. */

    for (size_t i = 0; status == FATOORA_OK; i++) {
        FatooraSignedInvoice *sample = NULL;
        FatooraValidationResponse *response = NULL;
        status = sign_sample(compliance, i, &sample, error);
        if (status == FATOORA_OK && sample == NULL) break;
        if (status == FATOORA_OK) status = fatoora_zatca_client_check_invoice_compliance(client, sample, compliance, &response, error);
        if (status == FATOORA_OK) status = fatoora_validation_response_ensure_accepted(response, error);
        fatoora_validation_response_free(response);
        fatoora_signed_invoice_free(sample);
    }
    if (status == FATOORA_OK) status = fatoora_zatca_client_request_production_csid(client, compliance, out, error);
    fatoora_compliance_csid_free(compliance);
    return status;
}
```

If the response is lost or not clear, [get a new OTP and ask again](https://docs.fatoority.com/c/reference/credentials/#unclear-renewal). ZATCA
takes an OTP only once, also when the request failed.

**Rehearse this in simulation.** The sandbox skips the checks and gives you the production credentials in step 3. Its
certificate is a public sample that does not match your key, so you cannot sign with it.

## Decide where the chain goes on

**Ask ZATCA whether the invoice counter restarts with the new credentials.**
Its staff [say that it starts at 1 again](https://zatca1.discourse.group/t/invoice-counter-value-reset/659),
but its [E-Invoicing Implementation Resolution](https://zatca.gov.sa/en/E-Invoicing/Introduction/LawsAndRegulations/Documents/E-Invoicing%20Implementation%20Resolution_EN.pdf)
says that the counter cannot be reset.

The library does not choose for you:

- If it restarts, use `fatoora_chain_position_first` for the first invoice with the new credentials.
- If it goes on, use `fatoora_chain_position_after` with the last invoice you issued.

[What we found](https://docs.fatoority.com/development/chain-evidence/#the-counter-after-a-renewal) has all the sources.

## Next

- [Fix common errors](https://docs.fatoority.com/c/guides/troubleshooting/)
- [Credentials reference](https://docs.fatoority.com/c/reference/credentials/), with every outcome of a renewal
