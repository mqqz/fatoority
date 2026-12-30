[All types](https://docs.fatoority.com/java/reference/api/)

# IssuanceReport

Source: https://docs.fatoority.com/java/reference/api/IssuanceReport/

Everything one run of the checks before issuance established, whether it passed or not.

This is the record to store. Its outcome is the verdict on the whole run, and its findings include those about the counter and the certificate, which the profile report alone does not have.

```java
class IssuanceReport implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getOutcome`

```java
IssuanceOutcome getOutcome()
```

The verdict on the whole run.

### `getAdditionalFindings`

```java
List<ZatcaFindingData> getAdditionalFindings()
```

Findings of the checks that the profile does not have, about the counter and the certificate.

The items are copies: they stay valid after `close`, and have nothing to close.

### `profileReport`

```java
ZatcaValidationReport profileReport()
```

The report of the ZATCA profile alone, with the profile, the evaluation time and the coverage of each stage. It is not the verdict: it can be valid in a rejected run, when only the counter or the certificate is wrong.

### `toJson`

```java
String toJson()
```

The report serialized as JSON: `schema_version`, `outcome`, `profile_report` and `additional_findings`.
