---
title: "Create a ZATCA CSR and Private Key{{ in_language }}"
description: Create the private key and certificate request (CSR) that ZATCA needs to register your device, in {{ language }}.
---

# Create a CSR and private key

A CSR introduces your device to ZATCA. You create it once per device, together
with the private key that will sign its invoices.

You need [{{ "the command line installed" if slug == "cli" else "a project with the package installed" }}](../index.md#set-up-a-project) and
a file that describes the device. Start with the sample:

{{ files("csr.properties") }}

=== "CLI"

    ```sh
    fatoora csr --csr-config csr.properties --generated-csr csr.pem --private-key key.pem --pem
    ```

=== "Other languages"

    {{ example("csr", output="Saved csr.pem and key.pem") }}

!!! warning "Keep `key.pem` secret"

    You send ZATCA the CSR, never the key. If you lose the key, you need a new CSR
    and a new certificate.

## Describe your own device

| Property | Example | What it is |
| --- | --- | --- |
| `csr.common.name` | `TST-886431145-399999999900003` | A name for the device |
| `csr.serial.number` | <code>1-TST&#124;2-TST&#124;3-ed22f1d8-...</code> | Maker, model and serial number of your solution |
| `csr.organization.identifier` | `399999999900003` | Your VAT number |
| `csr.organization.unit.name` | `Riyadh Branch` | The branch |
| `csr.organization.name` | `Example Store LTD` | The legal name |
| `csr.country.name` | `SA` | The country |
| `csr.invoice.type` | `1100` | First digit: standard invoices. Second digit: simplified invoices. `1` means yes. |
| `csr.location.address` | `RRRD2929` | The branch address |
| `csr.industry.business.category` | `Retail` | Your line of business |

## Choose the environment

=== "CLI"

    The CSR is for the sandbox. Add `--env simulation` or `--env production` for
    the others.

=== "Other languages"

    The example makes a CSR for the sandbox. Pass another
    {{ api("Environment", csharp="ZatcaEnvironment") }} for simulation or production. Use the same one for the API
    client later.

## Next

- [Get credentials with the CSR](api.md#get-credentials)
- [Create a CSR for a key in an HSM or KMS](external-signing.md)
{% if exists("reference/csr.md") %}
- [CSR reference](../reference/csr.md)
{% endif %}
