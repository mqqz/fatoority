# Submission JSON of earlier releases

Written by the released command line tool of the version in the file name, `fatoora-cli-x86_64-unknown-linux-gnu.tar.gz`, from the synthetic invoices and the public sample key in `../sdk-parity`:

```sh
fatoora sign --invoice CASE/input.xml --cert credentials/certificate.der --cert-format der \
  --key credentials/private-key.der --key-format der --signed-invoice signed.xml
fatoora invoice-request --invoice signed.xml --api-request CASE-VERSION.json
```

They were never sent to ZATCA. Do not regenerate them: they show that this version reads what those releases wrote. That is no promise for later versions.

The 0.4 releases wrote a QR code with a ninth field on standard invoices and notes, and signed XML with such a QR code is refused.
