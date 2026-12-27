/* Included by generate_c_facade.py; not compiled separately. */
struct FatooraError {
    FatooraStatus code;
    char *message;
    char *details;
    uint16_t http_status;
    bool is_transient;
    bool is_unsent;
    bool should_resend_to_confirm;
    bool is_clearance_disabled;
    bool has_retry_after;
    uint32_t retry_after_seconds;
    bool has_outcome;
    FatooraInvoiceOutcome outcome;
};

void fatoora_string_free(char *value) { free(value); }
void fatoora_error_free(FatooraError *error) {
    if (!error) return;
    free(error->message);
    free(error->details);
    free(error);
}
FatooraStatus fatoora_error_code(const FatooraError *error) {
    return error ? error->code : FATOORA_OK;
}
const char *fatoora_error_message(const FatooraError *error) {
    return error && error->message ? error->message : "";
}
const char *fatoora_error_details_json(const FatooraError *error) {
    return error && error->details ? error->details : "{}";
}
uint16_t fatoora_error_http_status(const FatooraError *error) {
    return error ? error->http_status : 0;
}
bool fatoora_error_is_transient(const FatooraError *error) {
    return error && error->is_transient;
}
bool fatoora_error_is_unsent(const FatooraError *error) {
    return error && error->is_unsent;
}
bool fatoora_error_should_resend_to_confirm(const FatooraError *error) {
    return error && error->should_resend_to_confirm;
}
bool fatoora_error_is_clearance_disabled(const FatooraError *error) {
    return error && error->is_clearance_disabled;
}
bool fatoora_error_retry_after_seconds(const FatooraError *error, uint32_t *out) {
    if (out) *out = error ? error->retry_after_seconds : 0;
    return error && error->has_retry_after;
}

bool fatoora_error_outcome(const FatooraError *error, FatooraInvoiceOutcome *out) {
    if (out) *out = error && error->has_outcome ? error->outcome : FATOORA_OUTCOME_UNKNOWN;
    return error && error->has_outcome;
}

/* Allocate with the facade's C allocator, never free Rust allocations in C. */
static bool fatoora_private_grow(DiplomatWrite *write, size_t capacity) {
    if (capacity > PTRDIFF_MAX - 1) return false;
    char *buffer = realloc(write->buf, capacity + 1);
    if (!buffer) return false;
    write->buf = buffer;
    write->cap = capacity;
    return true;
}
static void fatoora_private_flush(DiplomatWrite *write) {
    if (write->buf) write->buf[write->len] = '\0';
}
static DiplomatWrite fatoora_private_writer(void) {
    DiplomatWrite write = {0};
    write.flush = fatoora_private_flush;
    write.grow = fatoora_private_grow;
    /* Rust requires a valid buffer, even when writing an empty string. */
    write.buf = malloc(1);
    write.grow_failed = !write.buf;
    if (write.buf) write.buf[0] = '\0';
    return write;
}
static char *fatoora_private_copy(const char *text) {
    size_t len = strlen(text);
    char *copy = malloc(len + 1);
    if (copy) memcpy(copy, text, len + 1);
    return copy;
}
static FatooraStatus fatoora_private_fail(FatooraStatus code, const char *message,
                                         FatooraError **error) {
    if (error) {
        *error = calloc(1, sizeof(FatooraError));
        if (*error) {
            (*error)->code = code;
            (*error)->message = fatoora_private_copy(message);
            (*error)->details = fatoora_private_copy("{\"type\":\"binding_error\"}");
        }
    }
    return code;
}
/* For a wrong argument of a request: nothing was sent. */
static FatooraStatus fatoora_private_fail_unsent(FatooraStatus code, const char *message,
                                                FatooraError **error) {
    fatoora_private_fail(code, message, error);
    if (error && *error) {
        free((*error)->details);
        (*error)->details = fatoora_private_copy("{\"type\":\"binding_error\",\"unsent\":true}");
        (*error)->is_unsent = true;
    }
    return code;
}
static FatooraStatus fatoora_private_error(BindingError *native, FatooraError **error) {
    FatooraStatus code = fatoora_BindingError_code(native);
    if (error) {
        *error = calloc(1, sizeof(FatooraError));
        if (*error) {
            DiplomatWrite message = fatoora_private_writer();
            DiplomatWrite details = fatoora_private_writer();
            fatoora_BindingError_message(native, &message);
            fatoora_BindingError_details_json(native, &details);
            fatoora_BindingError_http_status_result status = fatoora_BindingError_http_status(native);
            fatoora_BindingError_retry_after_seconds_result wait =
                fatoora_BindingError_retry_after_seconds(native);
            (*error)->http_status = status.is_ok ? status.ok : 0;
            (*error)->is_transient = fatoora_BindingError_is_transient(native);
            (*error)->is_unsent = fatoora_BindingError_is_unsent(native);
            (*error)->should_resend_to_confirm = fatoora_BindingError_should_resend_to_confirm(native);
            (*error)->is_clearance_disabled = fatoora_BindingError_is_clearance_disabled(native);
            fatoora_BindingError_outcome_result outcome = fatoora_BindingError_outcome(native);
            (*error)->has_outcome = outcome.is_ok;
            (*error)->outcome = outcome.is_ok ? (FatooraInvoiceOutcome)outcome.ok : FATOORA_OUTCOME_UNKNOWN;
            (*error)->has_retry_after = wait.is_ok;
            (*error)->retry_after_seconds = wait.is_ok ? wait.ok : 0;
            (*error)->code = code;
            if (!message.grow_failed) (*error)->message = message.buf;
            else free(message.buf);
            if (!details.grow_failed) (*error)->details = details.buf;
            else free(details.buf);
        }
    }
    fatoora_BindingError_destroy(native);
    return code;
}
static FatooraStatus fatoora_private_finish(DiplomatWrite *write, char **out,
                                          FatooraError **error) {
    if (write->grow_failed) {
        free(write->buf);
        return fatoora_private_fail(FATOORA_INTERNAL, "output allocation failed", error);
    }
    /* C strings end at the first NUL, so a value containing one cannot be returned. */
    if (memchr(write->buf, '\0', write->len)) {
        free(write->buf);
        return fatoora_private_fail(FATOORA_INVALID_INPUT, "text must not contain NUL", error);
    }
    fatoora_private_flush(write);
    *out = write->buf;
    return FATOORA_OK;
}
static DiplomatStringView fatoora_private_string(const char *value) {
    DiplomatStringView view = {value, strlen(value)};
    return view;
}
static OptionStringView fatoora_private_optional(const char *value) {
    OptionStringView option = {0};
    option.is_ok = value != NULL;
    if (value) option.ok = fatoora_private_string(value);
    return option;
}
