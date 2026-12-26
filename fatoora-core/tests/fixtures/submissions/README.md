# Submission JSON of earlier releases

Written by the released 0.8.0 command line tool, `fatoora-cli-x86_64-unknown-linux-gnu.tar.gz`, from the synthetic invoices and the public sample key in `../sdk-parity`:

```sh
fatoora sign --invoice CASE/input.xml --cert credentials/certificate.der --cert-format der \
  --key credentials/private-key.der --key-format der --signed-invoice signed.xml
fatoora invoice-request --invoice signed.xml --api-request CASE-0.8.0.json
```

They were never sent to ZATCA. Do not regenerate them: later versions have to keep reading these files.
