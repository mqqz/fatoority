[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraChainPosition

Source: https://docs.fatoority.com/c/reference/api/FatooraChainPosition/

The invoice counter and previous invoice hash that an invoice must have.

```c
typedef struct FatooraChainPosition FatooraChainPosition
```

## Create

### `fatoora_chain_position_first`

```c
FatooraStatus fatoora_chain_position_first(FatooraChainPosition **out,
    FatooraError **error);
```

The position of a device's first invoice: counter 1 and the fixed initial hash.

### `fatoora_chain_position_after`

```c
FatooraStatus fatoora_chain_position_after(uint64_t previous_counter,
    const char *previous_hash,
    FatooraChainPosition **out,
    FatooraError **error);
```

The position after the invoice with this counter and hash.

Pass the last invoice the device issued, even if it was rejected. Fails if the counter is zero or has no successor, or if the hash is not the Base64 of a 32-byte SHA-256 digest.

### `fatoora_chain_position_after_invoice`

```c
FatooraStatus fatoora_chain_position_after_invoice(const FatooraSignedInvoice *previous,
    FatooraChainPosition **out,
    FatooraError **error);
```

The position after a signed invoice.

Fails if its counter is zero or has no successor.

## Methods

### `fatoora_chain_position_invoice_counter`

```c
FatooraStatus fatoora_chain_position_invoice_counter(const FatooraChainPosition *self,
    uint64_t *out,
    FatooraError **error);
```

The invoice counter value (ICV) of the invoice at this position.

### `fatoora_chain_position_previous_invoice_hash`

```c
FatooraStatus fatoora_chain_position_previous_invoice_hash(const FatooraChainPosition *self,
    char **out,
    FatooraError **error);
```

The previous invoice hash (PIH) of the invoice at this position.

### `fatoora_chain_position_free`

```c
void fatoora_chain_position_free(FatooraChainPosition *self);
```

Free the handle. Accepts `NULL`.
