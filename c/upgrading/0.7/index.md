# Upgrade from 0.6 to 0.7

Source: https://docs.fatoority.com/c/upgrading/0.7/

Take `fatoora.h`, `fatoora.c`, the generated headers and the shared library
from the same 0.7.0
[release assets](https://github.com/mqqz/fatoority/releases); mixing 0.6
headers with a 0.7 library, or the reverse, is not supported. 0.6 deprecated
nothing in C or C++, so there are no removed aliases.

Still on 0.5? Follow [Upgrade from 0.5 to 0.6](https://docs.fatoority.com/c/upgrading/0.6/) first.

## C

Every `fatoora.h` function keeps its 0.6 signature and behavior, with one
exception.

### Zero timeout is invalid input

`fatoora_zatca_client_with_timeout(config, 0, &client, &error)` returns
`FATOORA_INVALID_INPUT` (details type `invalid_timeout`) instead of
`FATOORA_INTERNAL`. Use `fatoora_zatca_client_new` for no client-side timeout.

## C++ strings replace `Text`

The `fatoora::Text` class and its header are removed. Every getter that
returned a `Text` returns a string:

- Optional text returns `std::optional<std::string>` and no longer fails:
  `std::nullopt` means absent. This covers getters such as
  `Address::district()`, `Adjustment::reason()`, `ComplianceCsid::request_id()`
  and the `ValidationResponse` `*_raw()` statuses.
- `ValidationResponse::cleared_invoice_xml()` and
  `SignedInvoice::zatca_key_signature()` return
  `diplomat::result<std::string, ...>` and fail when the value is absent. Check
  `cleared_invoice_xml_present()` or `zatca_key_signature_present()` first.

```diff
-std::unique_ptr<fatoora::Text> district = address->district().ok().value();
-if (district) {
-    std::string text = district->value().ok().value();
-}
+std::optional<std::string> district = address->district();
+if (district) {
+    std::string text = *district;
+}
```

```diff
-std::unique_ptr<fatoora::Text> xml = response->cleared_invoice_xml().ok().value();
-if (xml) {
-    save(xml->value().ok().value());
-}
+if (response->cleared_invoice_xml_present()) {
+    save(response->cleared_invoice_xml().ok().value());
+}
```

A `_write(W&)` overload of each getter writes into your own buffer.

## Generated C headers

Code that calls the generated functions in `include/generated` directly, rather
than `fatoora.h`, sees the same change: `Text.h` is removed, and each optional
text getter takes a `DiplomatWrite *` and returns a result whose `is_ok` is
`false` when the value is absent. `fatoora.h` handles this for you.

The full list of changes is in the
[changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md).
