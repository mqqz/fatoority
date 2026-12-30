---
title: "Sign a ZATCA Invoice{{ in_language }}"
description: Sign ZATCA invoice XML in {{ language }} with a certificate and private key, and get the signed XML with its hash and QR code.
---

# Sign an invoice

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [{{ "the command line installed" if slug == "cli" else "a project with the package installed" }}](../index.md#set-up-a-project) and
three files. These are public samples, for practice only:

{{ files("invoice.xml", "certificate.pem", "private-key.pem") }}

=== "CLI"

    ```sh
    fatoora sign --invoice invoice.xml --cert certificate.pem --key private-key.pem \
      --signed-invoice signed.xml
    ```

=== "C"

    {{ example("signing") }}

    The signed invoice is now in `signed.xml`.

=== "Other languages"

    {{ example("signing", output="Saved signed.xml") }}

{% if slug != "cli" %}
{% set sign = {"rust": "invoice.sign(&signer)", "python": "invoice.sign(signer)", "csharp": "signer.Sign(invoice)", "c": "fatoora_invoice_signer_sign"}.get(slug, "signer.sign(invoice)") %}
An invoice that you just built needs no XML first: sign it with `{{ sign }}`. That uses it up, so
read what you need from it before.{% if slug == "c" %} You still have to free its handle.{% endif %}

{% endif %}

!!! warning "Keep the signed XML as it is"

    Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](csr.md). It is part of your credentials, so you can
[create the signer from them](api.md#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](external-signing.md).

## Next

- [Validate the signed invoice](validation.md)
- [Read the QR code](qr.md)
{% if exists("reference/invoice-signing.md") %}
- [Signing reference](../reference/invoice-signing.md)
{% endif %}
