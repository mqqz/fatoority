[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraValidationMessage

Source: https://docs.fatoority.com/c/reference/api/FatooraValidationMessage/

One message in a ZATCA response.

```c
typedef struct FatooraValidationMessage FatooraValidationMessage
```

## Methods

### `fatoora_validation_message_message_type`

```c
FatooraStatus fatoora_validation_message_message_type(const FatooraValidationMessage *self,
    FatooraMessageType *out,
    bool *has_value,
    FatooraError **error);
```

The parsed message `type`, or null when the message has none.

### `fatoora_validation_message_message_type_raw`

```c
FatooraStatus fatoora_validation_message_message_type_raw(const FatooraValidationMessage *self,
    char **out,
    FatooraError **error);
```

The message `type` exactly as ZATCA sent it, or null when absent.

### `fatoora_validation_message_code`

```c
FatooraStatus fatoora_validation_message_code(const FatooraValidationMessage *self,
    char **out,
    FatooraError **error);
```

### `fatoora_validation_message_category`

```c
FatooraStatus fatoora_validation_message_category(const FatooraValidationMessage *self,
    char **out,
    FatooraError **error);
```

### `fatoora_validation_message_message`

```c
FatooraStatus fatoora_validation_message_message(const FatooraValidationMessage *self,
    char **out,
    FatooraError **error);
```

### `fatoora_validation_message_status`

```c
FatooraStatus fatoora_validation_message_status(const FatooraValidationMessage *self,
    FatooraValidationStatus *out,
    bool *has_value,
    FatooraError **error);
```

The parsed message `status`, or null when the message has none.

### `fatoora_validation_message_status_raw`

```c
FatooraStatus fatoora_validation_message_status_raw(const FatooraValidationMessage *self,
    char **out,
    FatooraError **error);
```

The message `status` exactly as ZATCA sent it, or null when absent.

### `fatoora_validation_message_free`

```c
void fatoora_validation_message_free(FatooraValidationMessage *self);
```

Free the handle. Accepts `NULL`.
