[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraRenewalOutcome

Source: https://docs.fatoority.com/c/reference/api/FatooraRenewalOutcome/

What ZATCA returned for a renewal: compliance credentials to check first, or new production credentials.

```c
typedef struct FatooraRenewalOutcome FatooraRenewalOutcome
```

## Create

### `fatoora_renewal_outcome_decode_response`

```c
FatooraStatus fatoora_renewal_outcome_decode_response(FatooraEnvironment environment,
    const FatooraHttpResponse *response,
    FatooraRenewalOutcome **out,
    FatooraError **error);
```

## Methods

### `fatoora_renewal_outcome_compliance_csid`

```c
FatooraStatus fatoora_renewal_outcome_compliance_csid(const FatooraRenewalOutcome *self,
    FatooraComplianceCsid **out,
    FatooraError **error);
```

### `fatoora_renewal_outcome_production_csid`

```c
FatooraStatus fatoora_renewal_outcome_production_csid(const FatooraRenewalOutcome *self,
    FatooraProductionCsid **out,
    FatooraError **error);
```

### `fatoora_renewal_outcome_free`

```c
void fatoora_renewal_outcome_free(FatooraRenewalOutcome *self);
```

Free the handle. Accepts `NULL`.
