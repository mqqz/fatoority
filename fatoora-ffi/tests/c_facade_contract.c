#define _POSIX_C_SOURCE 200809L
#include "fatoora.h"
#include <arpa/inet.h>
#include <assert.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Reads a stored status and body. The result has to outlive the response that it came from. */
#define DECODE_STORED(name, Context, Type) \
    static FatooraStatus decode_##name(Context context, uint16_t status, const uint8_t *body, size_t length, \
                                       Type **out, FatooraError **error) { \
        FatooraHttpResponse *response = NULL; \
        assert(fatoora_http_response_new(status, body, length, &response, error) == FATOORA_OK); \
        FatooraStatus result = fatoora_##name##_decode_response(context, response, out, error); \
        fatoora_http_response_free(response); \
        return result; \
    }
DECODE_STORED(validation_response, FatooraInvoiceOperation, FatooraValidationResponse)
DECODE_STORED(compliance_csid, FatooraEnvironment, FatooraComplianceCsid)
DECODE_STORED(production_csid, FatooraEnvironment, FatooraProductionCsid)
DECODE_STORED(renewal_outcome, FatooraEnvironment, FatooraRenewalOutcome)
DECODE_STORED(invoice_request, const FatooraInvoiceRequest *, FatooraValidationResponse)
DECODE_STORED(renewal_request, const FatooraRenewalRequest *, FatooraRenewalOutcome)

static void failure(FatooraStatus status, FatooraError **error) {
    assert(status != FATOORA_OK);
    assert(*error);
    assert(fatoora_error_code(*error) == status);
    assert(strlen(fatoora_error_message(*error)));
    assert(strlen(fatoora_error_details_json(*error)));
    fatoora_error_free(*error);
    *error = NULL;
}

static FatooraInvoiceBuilder *builder(void) {
    FatooraInvoiceBuilder *b = NULL;
    FatooraInvoiceOptions options = {.kind = FATOORA_TAX, .subtype = FATOORA_SIMPLIFIED};
    assert(fatoora_invoice_builder_new(&options, &b, NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_id(b, "INV-1", NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_uuid(b, "8e6000cf-1a98-4174-b3e7-b5d5954bc10d", NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_issue_datetime(b, "2024-01-01T12:30:00Z", NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_currency(b, "SAR", NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_previous_invoice_hash(b, "hash", NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_invoice_counter(b, 1, NULL) == FATOORA_OK);
    FatooraPaymentMeans *means = NULL;
    assert(fatoora_payment_means_new("10", NULL, &means, NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_add_payment_means(b, means, NULL) == FATOORA_OK);
    fatoora_payment_means_free(means);
    FatooraAddress *address = NULL;
    FatooraAddressOptions a = {
        .country_code = "SA", .city = "Riyadh", .street = "King Fahd",
        .building_number = "1234", .postal_code = "12222", .district = "Olaya"
    };
    assert(fatoora_address_new(&a, &address, NULL) == FATOORA_OK);
    /* Optional string output: NULL when absent, an owned string when present. */
    char *province = (char *)"stale";
    assert(fatoora_address_province(address, &province, NULL) == FATOORA_OK && !province);
    FatooraAddress *with_province = NULL;
    assert(fatoora_address_with_province(address, "Riyadh", &with_province, NULL) == FATOORA_OK);
    assert(fatoora_address_province(with_province, &province, NULL) == FATOORA_OK);
    assert(strcmp(province, "Riyadh") == 0);
    fatoora_string_free(province);
    fatoora_address_free(with_province);
    FatooraPartyOptions seller = {.name = "Seller", .address = address, .vat_id = "399999999900003"};
    assert(fatoora_invoice_builder_set_seller(b, &seller, NULL) == FATOORA_OK);
    fatoora_address_free(address);
    return b;
}

static void invoices(const char *fixture) {
    FatooraError *error = NULL;
    FatooraInvoiceBuilder *b = builder();
    FatooraLineItemOptions item = {
        .description = "Item", .quantity = "3", .unit_code = "PCE",
        .unit_price = "invalid", .vat_rate = "15", .category = FATOORA_VAT_STANDARD
    };
    FatooraStatus status = fatoora_invoice_builder_add_line_item(b, &item, &error);
    assert(status == FATOORA_INVALID_INPUT);
    assert(strstr(fatoora_error_details_json(error), "invalid_decimal"));
    failure(status, &error);
    item.unit_price = "0.3333";
    assert(fatoora_invoice_builder_add_line_item(b, &item, &error) == FATOORA_OK);
    FatooraFinalizedInvoice *invoice = NULL;
    assert(fatoora_invoice_builder_build(b, &invoice, &error) == FATOORA_OK);
    FatooraInvoiceData *data = NULL;
    FatooraInvoiceTotals *totals = NULL;
    assert(fatoora_finalized_invoice_data(invoice, &data, &error) == FATOORA_OK);
    assert(fatoora_finalized_invoice_totals(invoice, &totals, &error) == FATOORA_OK);
    char *xml = NULL;
    assert(fatoora_finalized_invoice_xml(invoice, &xml, &error) == FATOORA_OK);
    fatoora_finalized_invoice_free(invoice);
    assert(strstr(xml, ">0.3333</cbc:PriceAmount>"));
    assert(strstr(xml, ">1.15</cbc:TaxInclusiveAmount>"));
    fatoora_string_free(xml);
    char *value = NULL;
    assert(fatoora_invoice_totals_tax_inclusive(totals, &value, &error) == FATOORA_OK);
    assert(strcmp(value, "1.15") == 0);
    fatoora_string_free(value);
    fatoora_invoice_totals_free(totals);
    assert(fatoora_invoice_data_id(data, &value, &error) == FATOORA_OK);
    assert(strcmp(value, "INV-1") == 0);
    fatoora_string_free(value);
    FatooraParty *buyer = NULL;
    assert(fatoora_invoice_data_buyer(data, &buyer, &error) == FATOORA_OK);
    assert(!buyer);
    FatooraInvoiceLineItem *line = NULL;
    failure(fatoora_invoice_data_line_item(data, 99, &line, &error), &error);
    assert(!line);
    fatoora_invoice_data_free(data);
    invoice = (FatooraFinalizedInvoice *)b; /* Sentinel must be cleared on failure. */
    failure(fatoora_invoice_builder_build(b, &invoice, &error), &error);
    assert(!invoice);
    failure(fatoora_invoice_builder_set_id(b, "again", &error), &error);
    fatoora_invoice_builder_free(b);

    /* Validation failure consumes the builder too. */
    FatooraInvoiceOptions options = {.subtype = FATOORA_SIMPLIFIED};
    assert(fatoora_invoice_builder_new(&options, &b, &error) == FATOORA_OK);
    failure(fatoora_invoice_builder_build(b, &invoice, &error), &error);
    failure(fatoora_invoice_builder_set_id(b, "again", &error), &error);
    fatoora_invoice_builder_free(b);

    FatooraSignedInvoice *signed_invoice = NULL;
    assert(fatoora_signed_invoice_from_file(fixture, &signed_invoice, &error) == FATOORA_OK);
    char *computed_hash = NULL, *raw_hash = NULL;
    assert(fatoora_signed_invoice_hash(signed_invoice, &computed_hash, &error) == FATOORA_OK);
    assert(fatoora_signed_invoice_xml(signed_invoice, &xml, &error) == FATOORA_OK);
    assert(fatoora_xml_hash(xml, &raw_hash, &error) == FATOORA_OK);
    assert(strcmp(computed_hash, raw_hash) == 0);
    fatoora_string_free(computed_hash);
    fatoora_string_free(raw_hash);
    fatoora_string_free(xml);
    char *key_signature = NULL;
    assert(fatoora_signed_invoice_zatca_key_signature(signed_invoice, &key_signature, &error) == FATOORA_OK);
    assert(key_signature && strlen(key_signature));
    fatoora_string_free(key_signature);
    assert(fatoora_signed_invoice_into_xml(signed_invoice, &xml, &error) == FATOORA_OK);
    assert(strstr(xml, "Invoice"));
    failure(fatoora_signed_invoice_xml(signed_invoice, &value, &error), &error);
    assert(!value);
    /* A consumed invoice fails rather than reporting an absent signature. */
    key_signature = (char *)"stale";
    failure(fatoora_signed_invoice_zatca_key_signature(signed_invoice, &key_signature, &error), &error);
    assert(!key_signature);
    fatoora_signed_invoice_free(signed_invoice);
    fatoora_string_free(xml);
}

static void crypto(void) {
    FatooraSigningKey *key = NULL, *copy = NULL;
    FatooraBytes *der = NULL;
    assert(fatoora_signing_key_generate(&key, NULL) == FATOORA_OK);
    assert(fatoora_signing_key_to_der(key, &der, NULL) == FATOORA_OK);
    FatooraBytesView view = {0};
    assert(fatoora_bytes_as_slice(der, &view, NULL) == FATOORA_OK);
    assert(view.len);
    assert(fatoora_signing_key_from_der(view.data, view.len, &copy, NULL) == FATOORA_OK);
    fatoora_bytes_free(der);
    char *pem = NULL;
    assert(fatoora_signing_key_to_pem(copy, &pem, NULL) == FATOORA_OK);
    assert(strstr(pem, "PRIVATE KEY"));
    fatoora_string_free(pem);
    fatoora_signing_key_free(copy);
    fatoora_signing_key_free(key);
}

static void optionals_and_arguments(void) {
    FatooraError *error = NULL;
    FatooraComplianceCsid *credentials = NULL;
    char *request = NULL;
    assert(fatoora_compliance_csid_new(FATOORA_SIMULATION, NULL, "token", "secret", &credentials, &error) == FATOORA_OK);
    assert(fatoora_compliance_csid_request_id(credentials, &request, &error) == FATOORA_OK);
    assert(!request);
    fatoora_compliance_csid_free(credentials);
    assert(fatoora_compliance_csid_new(FATOORA_SIMULATION, "", "token", "secret", &credentials, &error) == FATOORA_OK);
    assert(fatoora_compliance_csid_request_id(credentials, &request, &error) == FATOORA_OK);
    assert(request && !*request);
    fatoora_compliance_csid_free(credentials);
    fatoora_string_free(request);
    FatooraConfig *config = NULL;
    failure(fatoora_config_new(256, &config, &error), &error);
    failure(fatoora_config_new(-1, &config, &error), &error);
    assert(fatoora_config_new(FATOORA_SIMULATION, &config, &error) == FATOORA_OK);
    failure(fatoora_xml_validate(NULL, NULL, &error), &error);
    fatoora_config_free(config);
    failure(fatoora_invoice_builder_set_id(NULL, "INV-1", &error), &error);
    FatooraInvoiceBuilder *b = NULL;
    failure(fatoora_invoice_builder_new(NULL, &b, &error), &error);
    FatooraInvoiceOptions options = {.subtype = FATOORA_SIMPLIFIED};
    failure(fatoora_invoice_builder_new(&options, NULL, &error), &error);
    assert(fatoora_invoice_builder_new(&options, &b, &error) == FATOORA_OK);
    const char bad_utf8[] = {(char)0xff, 0};
    failure(fatoora_invoice_builder_set_id(b, bad_utf8, &error), &error);
    fatoora_invoice_builder_free(b);
    FatooraSigningKey *key = NULL;
    failure(fatoora_signing_key_from_der(NULL, 1, &key, &error), &error);
    failure(fatoora_signing_key_from_der((const uint8_t *)"", SIZE_MAX, &key, &error), &error);
    failure(fatoora_signing_key_from_der(NULL, 0, &key, &error), &error);
    fatoora_string_free(NULL);
    fatoora_error_free(NULL);
    fatoora_config_free(NULL);
}

static void line_builder(void) {
    FatooraError *error = NULL;
    failure(fatoora_line_item_builder_new(NULL, &error), &error);
    FatooraLineItemBuilder *line = NULL;
    assert(fatoora_line_item_builder_new(&line, &error) == FATOORA_OK);
    assert(line && !error);
    assert(fatoora_line_item_builder_set_item_name(line, "case", NULL) == FATOORA_OK);
    assert(fatoora_line_item_builder_set_invoiced_quantity(line, "12", NULL) == FATOORA_OK);
    assert(fatoora_line_item_builder_set_item_net_price(line, "100", NULL) == FATOORA_OK);
    assert(fatoora_line_item_builder_set_item_price_base_quantity(line, "12", NULL) == FATOORA_OK);
    assert(fatoora_line_item_builder_set_vat_category(line, FATOORA_VAT_OUT_OF_SCOPE, NULL) == FATOORA_OK);
    assert(fatoora_line_item_builder_set_tax_total_present(line, false, NULL) == FATOORA_OK);
    FatooraInvoiceLineItem *item = NULL;
    assert(fatoora_line_item_builder_build(line, &item, &error) == FATOORA_OK);
    fatoora_line_item_builder_free(line);
    {
        /* Issue 201: without a tax total the line states no amount with VAT. */
        char *gross = (char *)"unchanged";
        assert(fatoora_invoice_line_item_gross_amount(item, &gross, NULL) == FATOORA_OK && gross == NULL);
    }
    FatooraInvoiceBuilder *b = builder();
    assert(fatoora_invoice_builder_add_item(b, item, NULL) == FATOORA_OK);
    fatoora_invoice_line_item_free(item);
    FatooraFinalizedInvoice *invoice = NULL;
    assert(fatoora_invoice_builder_build(b, &invoice, &error) == FATOORA_OK);
    char *xml = NULL;
    assert(fatoora_finalized_invoice_xml(invoice, &xml, NULL) == FATOORA_OK);
    assert(strstr(xml, "<cbc:BaseQuantity>12</cbc:BaseQuantity>"));
    fatoora_string_free(xml);
    fatoora_finalized_invoice_free(invoice);
    fatoora_invoice_builder_free(b);
    fatoora_line_item_builder_free(NULL);
}

static void statuses(const char *fixture) {
    FatooraError *error = NULL;
    FatooraConfig *config = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraProductionCsid *credentials = NULL;
    FatooraSignedInvoice *invoice = NULL;
    FatooraInvoiceRequest *request = NULL;
    assert(fatoora_config_new(FATOORA_NON_PRODUCTION, &config, &error) == FATOORA_OK);
    FatooraEnvironment env = FATOORA_PRODUCTION;
    assert(fatoora_config_env(config, &env, &error) == FATOORA_OK && env == FATOORA_NON_PRODUCTION);
    assert(fatoora_zatca_client_new(config, &client, &error) == FATOORA_OK);
    assert(fatoora_production_csid_new(FATOORA_NON_PRODUCTION, NULL, "token", "secret", &credentials, &error) == FATOORA_OK);
    assert(fatoora_signed_invoice_from_file(fixture, &invoice, &error) == FATOORA_OK);
    FatooraInvoiceOperation reported;
    assert(fatoora_zatca_client_prepare_report_standard_invoice(client, invoice, credentials,
        NULL, &request, &error) == FATOORA_OK);
    assert(fatoora_invoice_request_operation(request, &reported, &error) == FATOORA_OK
        && reported == FATOORA_OPERATION_STANDARD_REPORTING);
    fatoora_invoice_request_free(request);
    request = NULL;
    FatooraValidationResponse *unsent = NULL;
    assert(fatoora_zatca_client_report_standard_invoice(client, NULL, credentials, NULL, &unsent, &error)
        == FATOORA_INVALID_INPUT && !unsent && fatoora_error_is_unsent(error));
    fatoora_error_free(error);
    error = NULL;
    assert(fatoora_zatca_client_prepare_clear_standard_invoice(client, invoice, credentials,
        NULL, &request, &error) == FATOORA_OK);
    FatooraInvoiceOperation operation;
    assert(fatoora_invoice_request_operation(request, &operation, &error) == FATOORA_OK && operation == FATOORA_OPERATION_CLEARANCE);
    const char *body = "{\"validationResults\":{\"status\":\"PARTIAL\",\"errorMessages\":[{\"type\":\"ERROR\"}]},"
        "\"clearanceStatus\":\"CLEARED\"}";
    FatooraValidationResponse *response = NULL;
    /* Code for 0.8 decodes a status and a body. */
    assert(fatoora_invoice_request_decode(request, 200, (const uint8_t *)body, strlen(body), &response, &error) == FATOORA_OK);
    bool has_value = true;
    FatooraReportingStatus reporting = FATOORA_REPORTING_STATUS_REPORTED;
    assert(fatoora_validation_response_reporting_status(response, &reporting, &has_value, &error) == FATOORA_OK);
    assert(!has_value);
    FatooraClearanceStatus clearance = FATOORA_CLEARANCE_STATUS_UNKNOWN;
    assert(fatoora_validation_response_clearance_status(response, &clearance, &has_value, &error) == FATOORA_OK);
    assert(has_value && clearance == FATOORA_CLEARANCE_STATUS_CLEARED);
    FatooraValidationResults *results = NULL;
    assert(fatoora_validation_response_validation_results(response, &results, &error) == FATOORA_OK);
    FatooraValidationStatus validation = FATOORA_VALIDATION_STATUS_PASS;
    assert(fatoora_validation_results_status(results, &validation, &has_value, &error) == FATOORA_OK);
    assert(has_value && validation == FATOORA_VALIDATION_STATUS_UNKNOWN);
    char *raw = NULL;
    assert(fatoora_validation_results_status_raw(results, &raw, &error) == FATOORA_OK);
    assert(raw && strcmp(raw, "PARTIAL") == 0);
    fatoora_string_free(raw);
    FatooraValidationMessage *message = NULL;
    assert(fatoora_validation_results_error_message(results, 0, &message, &error) == FATOORA_OK);
    FatooraMessageType type = FATOORA_MESSAGE_TYPE_UNKNOWN;
    assert(fatoora_validation_message_message_type(message, &type, &has_value, &error) == FATOORA_OK);
    assert(has_value && type == FATOORA_MESSAGE_TYPE_ERROR);
    fatoora_validation_message_free(message);
    fatoora_validation_results_free(results);
    char *cleared = (char *)"stale";
    assert(fatoora_validation_response_cleared_invoice_xml(response, &cleared, &error) == FATOORA_OK);
    assert(!cleared);
    fatoora_validation_response_free(response);
    const char *bodies[] = {
        "{\"validationResults\":{},\"clearedInvoice\":\"PEludm9pY2UvPg==\"}",
        "{\"validationResults\":{},\"clearedInvoice\":\"!!!\"}",
    };
    for (size_t i = 0; i < 2; i++) {
        assert(decode_invoice_request(request, 200, (const uint8_t *)bodies[i], strlen(bodies[i]),
            &response, &error) == FATOORA_OK);
        if (i == 0) {
            assert(fatoora_validation_response_cleared_invoice_xml(response, &cleared, &error) == FATOORA_OK);
            assert(cleared && strcmp(cleared, "<Invoice/>") == 0);
            fatoora_string_free(cleared);
        } else {
            failure(fatoora_validation_response_cleared_invoice_xml(response, &cleared, &error), &error);
            assert(!cleared);
        }
        fatoora_validation_response_free(response);
    }
    fatoora_invoice_request_free(request);
    fatoora_signed_invoice_free(invoice);
    fatoora_production_csid_free(credentials);
    fatoora_zatca_client_free(client);
    fatoora_config_free(config);
}

static void client_settings(void) {
    FatooraError *error = NULL;
    FatooraConfig *config = NULL;
    FatooraZatcaClientBuilder *settings = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraComplianceCsid *credentials = NULL;
    FatooraProductionRequest *request = NULL;
    assert(fatoora_config_new(FATOORA_PRODUCTION, &config, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_new(config, &settings, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_set_timeout(settings, 30000, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_set_connect_timeout(settings, 5000, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_set_max_response_bytes(settings, 1024, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_disable_proxy(settings, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_set_endpoint(settings, "http://gateway.example", &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_build(settings, &client, &error) == FATOORA_INVALID_INPUT && !client);
    assert(strstr(fatoora_error_details_json(error), "\"insecure_endpoint\""));
    fatoora_error_free(error);
    error = NULL;
    assert(fatoora_zatca_client_builder_set_endpoint(settings, "https://gateway.example/zatca", &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_build(settings, &client, &error) == FATOORA_OK);
    /* Only the sandbox can answer as if clearance were disabled. */
    FatooraZatcaClient *refused = NULL;
    assert(fatoora_zatca_client_builder_disable_sandbox_clearance(settings, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_build(settings, &refused, &error) == FATOORA_INVALID_INPUT && !refused);
    assert(strstr(fatoora_error_details_json(error), "\"sandbox_only\""));
    fatoora_error_free(error);
    error = NULL;
    fatoora_zatca_client_builder_free(settings);
    assert(fatoora_compliance_csid_new(FATOORA_PRODUCTION, "1", "token", "secret", &credentials, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_prepare_request_production_csid(client, credentials, &request, &error) == FATOORA_OK);
    char *url = NULL;
    assert(fatoora_production_request_url(request, &url, &error) == FATOORA_OK);
    assert(strcmp(url, "https://gateway.example/zatca/production/csids") == 0);
    fatoora_string_free(url);
    fatoora_production_request_free(request);
    fatoora_compliance_csid_free(credentials);
    fatoora_zatca_client_free(client);
    fatoora_config_free(config);
}

static void stored_responses(void) {
    FatooraError *error = NULL;
    const char *body = "{\"operation\":\"Clearance\",\"validationResults\":{\"status\":\"PASS\"},\"reportingStatus\":\"REPORTED\"}";
    const uint8_t *bytes = (const uint8_t *)body;
    FatooraValidationResponse *response = NULL;
    FatooraInvoiceOutcome outcome;
    assert(decode_validation_response(FATOORA_OPERATION_REPORTING, 200, bytes, strlen(body),
        &response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_outcome(response, &outcome, &error) == FATOORA_OK);
    assert(outcome == FATOORA_OUTCOME_ACCEPTED);
    fatoora_validation_response_free(response);
    /* A duplicate answer can have no body. */
    assert(decode_validation_response(FATOORA_OPERATION_REPORTING, 409, NULL, 0,
        &response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_outcome(response, &outcome, &error) == FATOORA_OK);
    assert(outcome == FATOORA_OUTCOME_DUPLICATE);
    fatoora_validation_response_free(response);
    assert(decode_validation_response(FATOORA_OPERATION_CLEARANCE, 409, NULL, 0,
        &response, &error) == FATOORA_API);
    assert(!response && error && !fatoora_error_is_clearance_disabled(error));
    fatoora_error_free(error);
    error = NULL;
    assert(!fatoora_error_is_clearance_disabled(NULL));
    const char *disabled = "{\"message\": \"Clearance is deactiviated. "
        "Please use the /invoices/reporting/single endpoint instead.\"}";
    const FatooraInvoiceOperation operations[] = {FATOORA_OPERATION_CLEARANCE, FATOORA_OPERATION_STANDARD_REPORTING};
    for (size_t i = 0; i < 2; i++) {
        assert(decode_validation_response(operations[i], 303, (const uint8_t *)disabled,
            strlen(disabled), &response, &error) == FATOORA_API);
        assert(!response && fatoora_error_http_status(error) == 303);
        assert(fatoora_error_is_clearance_disabled(error) == (i == 0));
        fatoora_error_free(error);
        error = NULL;
    }
    assert(decode_validation_response((FatooraInvoiceOperation)9, 200, bytes, strlen(body),
        &response, &error) == FATOORA_INVALID_INPUT);
    fatoora_error_free(error);
    error = NULL;

    body = "{\"requestID\":88,\"dispositionMessage\":\"ISSUED\",\"binarySecurityToken\":\"new-token\",\"secret\":\"new-secret\"}";
    bytes = (const uint8_t *)body;
    FatooraComplianceCsid *compliance = NULL;
    FatooraProductionCsid *production = NULL;
    FatooraRenewalOutcome *renewal = NULL;
    FatooraEnvironment environment;
    assert(decode_compliance_csid(FATOORA_SIMULATION, 200, bytes, strlen(body), &compliance, &error) == FATOORA_OK);
    assert(fatoora_compliance_csid_env(compliance, &environment, &error) == FATOORA_OK && environment == FATOORA_SIMULATION);
    assert(decode_production_csid(FATOORA_SIMULATION, 200, bytes, strlen(body), &production, &error) == FATOORA_OK);
    fatoora_production_csid_free(production);
    assert(decode_renewal_outcome(FATOORA_SIMULATION, 200, bytes, strlen(body), &renewal, &error) == FATOORA_OK);
    assert(fatoora_renewal_outcome_production_csid(renewal, &production, &error) == FATOORA_OK);
    assert(fatoora_production_csid_env(production, &environment, &error) == FATOORA_OK && environment == FATOORA_SIMULATION);
    fatoora_renewal_outcome_free(renewal);
    fatoora_production_csid_free(production);
    fatoora_compliance_csid_free(compliance);

    /* The same body, but part of it is missing. Only the request without an OTP can be sent again. */
    FatooraHttpResponse *cut = NULL;
    assert(fatoora_http_response_new(200, bytes, strlen(body), &cut, &error) == FATOORA_OK);
    assert(fatoora_http_response_mark_incomplete(cut, &error) == FATOORA_OK);
    assert(fatoora_compliance_csid_decode_response(FATOORA_SIMULATION, cut, &compliance, &error) == FATOORA_NETWORK && !compliance);
    assert(!fatoora_error_is_transient(error) && strstr(fatoora_error_details_json(error), "api_credentials_response_lost"));
    fatoora_error_free(error);
    assert(fatoora_production_csid_decode_response(FATOORA_SIMULATION, cut, &production, &error) == FATOORA_NETWORK && !production);
    assert(fatoora_error_is_transient(error) && strstr(fatoora_error_details_json(error), "api_response_read"));
    fatoora_error_free(error);
    assert(fatoora_renewal_outcome_decode_response(FATOORA_SIMULATION, cut, &renewal, &error) == FATOORA_NETWORK && !renewal);
    assert(!fatoora_error_is_transient(error) && strstr(fatoora_error_details_json(error), "api_credentials_response_lost"));
    fatoora_error_free(error);
    error = NULL;
    failure(fatoora_validation_response_decode_response(FATOORA_OPERATION_REPORTING, NULL, &response, &error), &error);
    failure(fatoora_compliance_csid_decode_response(FATOORA_SIMULATION, NULL, &compliance, &error), &error);
    failure(fatoora_production_csid_decode_response(FATOORA_SIMULATION, NULL, &production, &error), &error);
    failure(fatoora_renewal_outcome_decode_response(FATOORA_SIMULATION, NULL, &renewal, &error), &error);
    failure(fatoora_production_csid_decode_response((FatooraEnvironment)9, cut, &production, &error), &error);
    failure(fatoora_production_csid_decode_response(FATOORA_SIMULATION, cut, NULL, &error), &error);
    fatoora_http_response_free(cut);
}

static void renewal(void) {
    FatooraError *error = NULL;
    FatooraConfig *config = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraProductionCsid *current = NULL;
    FatooraSigningKey *key = NULL;
    FatooraCsrProperties *properties = NULL;
    FatooraCsr *csr = NULL;
    FatooraRenewalRequest *request = NULL;
    assert(fatoora_config_new(FATOORA_SIMULATION, &config, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_new(config, &client, &error) == FATOORA_OK);
    assert(fatoora_production_csid_new(FATOORA_SIMULATION, NULL, "token", "secret", &current, &error) == FATOORA_OK);
    assert(fatoora_signing_key_generate(&key, &error) == FATOORA_OK);
    assert(fatoora_csr_properties_from_str(
        "csr.common.name=TST-886431145-399999999900003\n"
        "csr.serial.number=1-TST|2-TST|3-ed22f1d8-e6a2-1118-9b58-d9a8f11e445f\n"
        "csr.organization.identifier=399999999900003\ncsr.organization.unit.name=Riyadh Branch\n"
        "csr.organization.name=Maximum Speed Tech Supply LTD\ncsr.country.name=SA\ncsr.invoice.type=1100\n"
        "csr.location.address=RRRD2929\ncsr.industry.business.category=Supply activities\n",
        &properties, &error) == FATOORA_OK);
    assert(fatoora_csr_properties_build(properties, key, FATOORA_SIMULATION, &csr, &error) == FATOORA_OK);
    /* Read again what was saved. */
    char *pem = NULL;
    assert(fatoora_csr_to_pem(csr, &pem, &error) == FATOORA_OK);
    fatoora_csr_free(csr);
    csr = NULL;
    assert(fatoora_csr_from_pem(pem, &csr, &error) == FATOORA_OK);
    fatoora_string_free(pem);
    /* The saved request is signed, and asks for the public key of this signing key. */
    assert(fatoora_csr_verify(csr, &error) == FATOORA_OK);
    FatooraPublicKey *requested = NULL, *own = NULL;
    FatooraBytes *requested_der = NULL, *own_der = NULL;
    FatooraBytesView requested_view = {0}, own_view = {0};
    assert(fatoora_csr_public_key(csr, &requested, &error) == FATOORA_OK);
    assert(fatoora_signing_key_public_key(key, &own, &error) == FATOORA_OK);
    assert(fatoora_public_key_to_spki_der(requested, &requested_der, &error) == FATOORA_OK);
    assert(fatoora_public_key_to_spki_der(own, &own_der, &error) == FATOORA_OK);
    assert(fatoora_bytes_as_slice(requested_der, &requested_view, &error) == FATOORA_OK);
    assert(fatoora_bytes_as_slice(own_der, &own_view, &error) == FATOORA_OK);
    assert(requested_view.len > 0 && requested_view.len == own_view.len
        && !memcmp(requested_view.data, own_view.data, own_view.len));
    fatoora_bytes_free(requested_der);
    fatoora_bytes_free(own_der);
    fatoora_public_key_free(requested);
    fatoora_public_key_free(own);
    assert(fatoora_zatca_client_prepare_renew_csid(client, current, csr, "123456", "fr", &request, &error) == FATOORA_INVALID_INPUT);
    assert(strstr(fatoora_error_details_json(error), "unsupported_language") && fatoora_error_is_unsent(error));
    fatoora_error_free(error);
    error = NULL;
    /* Not UTF-8, so nothing was sent. */
    assert(fatoora_zatca_client_prepare_renew_csid(client, current, csr, "12\xff", NULL, &request, &error) == FATOORA_INVALID_INPUT);
    assert(fatoora_error_is_unsent(error) && !fatoora_error_is_transient(error) && !fatoora_error_http_status(error));
    fatoora_error_free(error);
    error = NULL;
    assert(fatoora_zatca_client_prepare_renew_csid(client, current, csr, NULL, NULL, &request, &error) == FATOORA_INVALID_INPUT);
    assert(fatoora_error_is_unsent(error) && strstr(fatoora_error_details_json(error), "\"unsent\":true"));
    fatoora_error_free(error);
    error = NULL;
    FatooraHttpResponse *response = NULL;
    assert(fatoora_zatca_client_send_renewal_request(client, NULL, &response, &error) == FATOORA_INVALID_INPUT && !response);
    assert(fatoora_error_is_unsent(error));
    fatoora_error_free(error);
    error = NULL;
    /* Not an argument of a request. */
    assert(fatoora_http_response_body(NULL, NULL, &error) == FATOORA_INVALID_INPUT && !fatoora_error_is_unsent(error));
    fatoora_error_free(error);
    error = NULL;
    assert(fatoora_zatca_client_prepare_renew_csid(client, current, csr, "123456", NULL, &request, &error) == FATOORA_OK);
    FatooraEnvironment environment;
    assert(fatoora_renewal_request_env(request, &environment, &error) == FATOORA_OK && environment == FATOORA_SIMULATION);
    const char *bodies[] = {
        "{\"requestID\":88,\"dispositionMessage\":\"NOT_COMPLIANT\",\"binarySecurityToken\":\"new-token\",\"secret\":\"new-secret\"}",
        "{\"requestID\":88,\"dispositionMessage\":\"ISSUED\",\"binarySecurityToken\":\"new-token\",\"secret\":\"new-secret\"}"};
    const uint16_t statuses[] = {428, 200};
    for (size_t i = 0; i < 2; i++) {
        const char *body = bodies[i];
        FatooraRenewalOutcome *outcome = NULL;
        /* The other status contradicts this body. */
        assert(decode_renewal_request(request, statuses[1 - i], (const uint8_t *)body, strlen(body),
            &outcome, &error) == FATOORA_PARSE);
        assert(!outcome && error);
        fatoora_error_free(error);
        error = NULL;
        FatooraComplianceCsid *compliance = NULL;
        FatooraProductionCsid *renewed = NULL;
        assert(decode_renewal_request(request, statuses[i], (const uint8_t *)body, strlen(body),
            &outcome, &error) == FATOORA_OK);
        assert(fatoora_renewal_outcome_compliance_csid(outcome, &compliance, &error) == FATOORA_OK);
        assert(fatoora_renewal_outcome_production_csid(outcome, &renewed, &error) == FATOORA_OK);
        /* The credentials outlive the outcome. */
        fatoora_renewal_outcome_free(outcome);
        char *token = NULL;
        if (statuses[i] == 428) {
            assert(compliance && !renewed);
            assert(fatoora_compliance_csid_binary_security_token(compliance, &token, &error) == FATOORA_OK);
        } else {
            assert(renewed && !compliance);
            assert(fatoora_production_csid_binary_security_token(renewed, &token, &error) == FATOORA_OK);
        }
        assert(strcmp(token, "new-token") == 0);
        fatoora_string_free(token);
        fatoora_compliance_csid_free(compliance);
        fatoora_production_csid_free(renewed);
    }
    fatoora_renewal_request_free(request);
    fatoora_csr_free(csr);
    fatoora_csr_properties_free(properties);
    fatoora_signing_key_free(key);
    fatoora_production_csid_free(current);
    fatoora_zatca_client_free(client);
    fatoora_config_free(config);
}

static unsigned char *read_fixture(const char *fixture, const char *relative, size_t *len) {
    /* fixture is .../sdk-parity/cases/<case>/<file>; credentials live beside cases/. */
    const char *cases = strstr(fixture, "cases/");
    assert(cases);
    char path[4096];
    int prefix = (int)(cases - fixture);
    assert(snprintf(path, sizeof path, "%.*s%s", prefix, fixture, relative) < (int)sizeof path);
    FILE *file = fopen(path, "rb");
    assert(file);
    assert(fseek(file, 0, SEEK_END) == 0);
    long size = ftell(file);
    assert(size > 0 && fseek(file, 0, SEEK_SET) == 0);
    unsigned char *data = malloc((size_t)size + 1);
    assert(data && fread(data, 1, (size_t)size, file) == (size_t)size);
    data[size] = 0;
    fclose(file);
    *len = (size_t)size;
    return data;
}

static void owned_equals(FatooraStatus status, char **value, const char *expected) {
    assert(status == FATOORA_OK && *value && !strcmp(*value, expected));
    fatoora_string_free(*value);
    *value = NULL;
}

static void cleared_invoice(const char *fixture) {
    FatooraError *error = NULL;
    FatooraSignedInvoice *submitted = NULL;
    FatooraValidationResponse *response = NULL;
    FatooraClearedInvoice *cleared = NULL;
    size_t length = 0;
    unsigned char *body = read_fixture(fixture, "../clearance/submitted.xml", &length);
    assert(fatoora_signed_invoice_from_xml((const char *)body, &submitted, &error) == FATOORA_OK);
    free(body);
    body = read_fixture(fixture, "../clearance/synthetic-200.json", &length);
    assert(decode_validation_response(FATOORA_OPERATION_CLEARANCE, 200, body, length,
        &response, &error) == FATOORA_OK);
    free(body);
    assert(fatoora_validation_response_match_cleared_invoice(response, submitted, &cleared, &error) == FATOORA_OK);
    char *xml = NULL, *expected = NULL;
    assert(fatoora_validation_response_cleared_invoice_xml(response, &expected, &error) == FATOORA_OK);
    fatoora_validation_response_free(response); /* The cleared invoice has its own copy. */
    assert(fatoora_cleared_invoice_xml(cleared, &xml, &error) == FATOORA_OK && strcmp(xml, expected) == 0);
    fatoora_string_free(xml);
    fatoora_string_free(expected);
    char *hash = NULL;
    assert(fatoora_signed_invoice_invoice_hash(submitted, &hash, &error) == FATOORA_OK);
    owned_equals(fatoora_cleared_invoice_invoice_hash(cleared, &xml, NULL), &xml, hash);
    fatoora_string_free(hash);
    assert(fatoora_cleared_invoice_uuid(cleared, &xml, &error) == FATOORA_OK && *xml);
    fatoora_string_free(xml);
    assert(fatoora_cleared_invoice_qr_code(cleared, &xml, &error) == FATOORA_OK && *xml);
    fatoora_string_free(xml);
    assert(fatoora_cleared_invoice_verify_signature(cleared, &error) == FATOORA_OK);
    {
        /* The certificate next to the new signature, and the bytes of its key. */
        FatooraCertificate *stamp_signer = NULL;
        FatooraBytes *stamp_key = NULL;
        FatooraPublicKey *no_key = NULL;
        FatooraBytesView key_view = {0};
        assert(fatoora_cleared_invoice_signer_certificate(cleared, &stamp_signer, &error) == FATOORA_OK);
        assert(fatoora_certificate_public_key_spki_der(stamp_signer, &stamp_key, &error) == FATOORA_OK);
        assert(fatoora_bytes_as_slice(stamp_key, &key_view, &error) == FATOORA_OK);
        assert(key_view.len > 0 && key_view.data[0] == 0x30);
        /* A P-256 key, like that of the simulation, is no key to sign with. */
        assert(fatoora_certificate_public_key(stamp_signer, &no_key, &error) != FATOORA_OK);
        fatoora_error_free(error);
        error = NULL;
        fatoora_bytes_free(stamp_key);
        fatoora_certificate_free(stamp_signer);
    }
    fatoora_cleared_invoice_free(cleared);
    cleared = NULL;

    /* A duplicate without an invoice is accepted, and an answer to another request has none. */
    assert(decode_validation_response(FATOORA_OPERATION_CLEARANCE, 208, NULL, 0,
        &response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_ensure_accepted(response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_match_cleared_invoice(response, submitted, &cleared, &error) == FATOORA_OK);
    assert(!cleared && !error);
    fatoora_validation_response_free(response);
    /* One that cannot be read is not one without an invoice. */
    assert(decode_validation_response(FATOORA_OPERATION_CLEARANCE, 208, (const uint8_t *)"{", 1,
        &response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_match_cleared_invoice(response, submitted, &cleared, &error) == FATOORA_PARSE);
    assert(!cleared && error && strstr(fatoora_error_details_json(error), "unreadable_response"));
    fatoora_error_free(error);
    error = NULL;
    fatoora_validation_response_free(response);
    assert(decode_validation_response(FATOORA_OPERATION_REPORTING, 409, NULL, 0,
        &response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_match_cleared_invoice(response, submitted, &cleared, &error) == FATOORA_PARSE);
    assert(!cleared && error && strstr(fatoora_error_details_json(error), "not_clearance"));
    fatoora_error_free(error);
    fatoora_validation_response_free(response);
    fatoora_signed_invoice_free(submitted);
}

/* The standard fixture was signed by ZATCA's SDK, which printed this hash. */
static void invoice_hashes(const char *path) {
    const char *expected = "XnojNFGYVaNWwqEh3NRN09p8Irx6n0H8ldi+A+XoRyg=";
    size_t len = 0;
    char *xml = (char *)read_fixture(path, "cases/standard-invoice/sdk-signed.xml", &len);
    char *hash = NULL;
    FatooraError *error = NULL;
    FatooraSignedInvoice *invoice = NULL;
    assert(fatoora_signed_invoice_from_xml(xml, &invoice, NULL) == FATOORA_OK);
    owned_equals(fatoora_signed_invoice_invoice_hash(invoice, &hash, NULL), &hash, expected);
    owned_equals(fatoora_signed_invoice_compute_invoice_hash(invoice, &hash, NULL), &hash, expected);
    owned_equals(fatoora_xml_compute_invoice_hash(xml, &hash, NULL), &hash, expected);
    /* The former names keep working. */
    owned_equals(fatoora_signed_invoice_hash(invoice, &hash, NULL), &hash, expected);
    owned_equals(fatoora_xml_hash(xml, &hash, NULL), &hash, expected);
    fatoora_signed_invoice_free(invoice);

    FatooraFinalizedInvoice *finalized = NULL;
    char *generated = NULL, *generated_hash = NULL;
    assert(fatoora_finalized_invoice_from_xml(xml, &finalized, NULL) == FATOORA_OK);
    assert(fatoora_finalized_invoice_xml(finalized, &generated, NULL) == FATOORA_OK);
    assert(fatoora_xml_compute_invoice_hash(generated, &generated_hash, NULL) == FATOORA_OK);
    owned_equals(fatoora_finalized_invoice_compute_invoice_hash(finalized, &hash, NULL), &hash, generated_hash);
    owned_equals(fatoora_finalized_invoice_hash(finalized, &hash, NULL), &hash, generated_hash);
    fatoora_string_free(generated_hash);
    fatoora_string_free(generated);
    fatoora_finalized_invoice_free(finalized);

    /* Computing does not verify the stored hash; reading the signed invoice does. */
    char *id = strstr(xml, "INV-STD-1001");
    assert(id);
    id[0] = 'X';
    assert(fatoora_xml_compute_invoice_hash(xml, &hash, NULL) == FATOORA_OK && strcmp(hash, expected));
    fatoora_string_free(hash);
    failure(fatoora_signed_invoice_from_xml(xml, &invoice, &error), &error);
    free(xml);
}

/* The stored JSON restores the same invoice, and nothing else. */
static void submission_json(const char *path) {
    size_t len = 0;
    char *stored = (char *)read_fixture(path, "../submissions/simplified-invoice-0.8.0.json", &len);
    char *json = NULL, *again = NULL, *xml = NULL, *restored_xml = NULL;
    FatooraError *error = NULL;
    FatooraSignedInvoice *invoice = NULL, *restored = NULL;
    assert(fatoora_signed_invoice_from_submission_json(stored, &invoice, NULL) == FATOORA_OK);
    assert(fatoora_signed_invoice_to_submission_json(invoice, &json, NULL) == FATOORA_OK);
    assert(fatoora_signed_invoice_from_submission_json(json, &restored, NULL) == FATOORA_OK);
    owned_equals(fatoora_signed_invoice_to_submission_json(restored, &again, NULL), &again, json);
    assert(fatoora_signed_invoice_xml(invoice, &xml, NULL) == FATOORA_OK);
    owned_equals(fatoora_signed_invoice_xml(restored, &restored_xml, NULL), &restored_xml, xml);
    fatoora_string_free(xml);
    fatoora_string_free(json);
    fatoora_signed_invoice_free(restored);
    fatoora_signed_invoice_free(invoice);

    char *hash = strstr(stored, "\"invoiceHash\": \"");
    assert(hash);
    hash[strlen("\"invoiceHash\": \"")] ^= 1;
    FatooraSignedInvoice *invalid = NULL;
    FatooraStatus status = fatoora_signed_invoice_from_submission_json(stored, &invalid, &error);
    assert(status == FATOORA_INVALID_INPUT && !invalid);
    assert(strstr(fatoora_error_details_json(error), "\"invoice_hash_mismatch\""));
    failure(status, &error);
    free(stored);
}

static void external_signing(const char *fixture) {
    FatooraError *error = NULL;
    size_t cert_len = 0, key_len = 0, xml_len = 0;
    unsigned char *cert_der = read_fixture(fixture, "credentials/certificate.der", &cert_len);
    unsigned char *key_der = read_fixture(fixture, "credentials/private-key.der", &key_len);
    char *xml = (char *)read_fixture(fixture, "cases/simplified-invoice/input.xml", &xml_len);

    FatooraCertificate *certificate = NULL;
    assert(fatoora_certificate_from_der(cert_der, cert_len, &certificate, NULL) == FATOORA_OK);
    char *text = NULL;
    assert(fatoora_certificate_vat_number(certificate, &text, NULL) == FATOORA_OK);
    assert(strcmp(text, "399999999900003") == 0);
    fatoora_string_free(text);
    assert(fatoora_certificate_not_after(certificate, &text, NULL) == FATOORA_OK);
    assert(strcmp(text, "2029-01-09T09:19:30+00:00") == 0);
    fatoora_string_free(text);
    bool permitted = false;
    assert(fatoora_certificate_permits_simplified_invoices(certificate, &permitted, NULL) == FATOORA_OK && permitted);
    FatooraCertificate *invalid = NULL;
    failure(fatoora_certificate_from_der((const uint8_t *)"x", 1, &invalid, &error), &error);

    FatooraSigningKey *key = NULL, *other = NULL;
    assert(fatoora_signing_key_from_der(key_der, key_len, &key, NULL) == FATOORA_OK);
    assert(fatoora_signing_key_generate(&other, NULL) == FATOORA_OK);
    FatooraInvoiceSigner *signer = NULL;
    failure(fatoora_invoice_signer_new(certificate, other, &signer, &error), &error);
    assert(fatoora_invoice_signer_new(certificate, key, &signer, NULL) == FATOORA_OK);
    FatooraCertificate *own = NULL;
    assert(fatoora_invoice_signer_certificate(signer, &own, NULL) == FATOORA_OK);
    FatooraBytes *own_der = NULL;
    FatooraBytesView view = {0};
    assert(fatoora_certificate_to_der(own, &own_der, NULL) == FATOORA_OK);
    assert(fatoora_bytes_as_slice(own_der, &view, NULL) == FATOORA_OK);
    assert(view.len == cert_len && memcmp(view.data, cert_der, cert_len) == 0);
    fatoora_bytes_free(own_der);
    fatoora_certificate_free(own);

    FatooraPendingXmlSignature *pending = NULL;
    assert(fatoora_xml_begin_signing(xml, certificate, &pending, NULL) == FATOORA_OK);
    FatooraBytesView prehash = {0};
    assert(fatoora_pending_xml_signature_prehash(pending, &prehash, NULL) == FATOORA_OK);
    assert(prehash.len == 32);
    char *signed_xml = NULL;
    const uint8_t short_signature[10] = {0};
    failure(fatoora_pending_xml_signature_finish_raw(pending, short_signature, sizeof short_signature, &signed_xml, &error), &error);
    /* Consumed even on failure; the prehash stays readable. */
    failure(fatoora_pending_xml_signature_finish_raw(pending, short_signature, sizeof short_signature, &signed_xml, &error), &error);
    assert(fatoora_pending_xml_signature_prehash(pending, &prehash, NULL) == FATOORA_OK && prehash.len == 32);
    fatoora_pending_xml_signature_free(pending);

    FatooraFinalizedInvoice *invoice = NULL;
    assert(fatoora_finalized_invoice_from_xml(xml, &invoice, NULL) == FATOORA_OK);
    FatooraPendingInvoiceSignature *invoice_pending = NULL;
    assert(fatoora_finalized_invoice_begin_signing(invoice, certificate, &invoice_pending, NULL) == FATOORA_OK);
    assert(fatoora_pending_invoice_signature_prehash(invoice_pending, &prehash, NULL) == FATOORA_OK && prehash.len == 32);
    FatooraSignedInvoice *signed_invoice = NULL;
    failure(fatoora_pending_invoice_signature_finish_der(invoice_pending, short_signature, sizeof short_signature, &signed_invoice, &error), &error);
    fatoora_pending_invoice_signature_free(invoice_pending);
    {
        /* Issue 164: at a time from the caller, two signings are the same. */
        const char *at = "2026-12-23T12:00:00+03:00";
        char *first = NULL, *second = NULL;
        assert(fatoora_invoice_signer_sign_xml_at(signer, xml, at, &first, NULL) == FATOORA_OK);
        assert(fatoora_invoice_signer_sign_xml_at(signer, xml, "2026-12-23T09:00:00Z", &second, NULL) == FATOORA_OK);
        assert(strcmp(first, second) == 0 && strstr(first, "2026-12-23T09:00:00"));
        fatoora_string_free(first);
        fatoora_string_free(second);
        first = NULL;
        /* The certificate is not valid then, and this is no time. */
        failure(fatoora_invoice_signer_sign_xml_at(signer, xml, "1999-01-01T00:00:00Z", &first, &error), &error);
        failure(fatoora_invoice_signer_sign_xml_at(signer, xml, "yesterday", &first, &error), &error);
        assert(first == NULL);
        FatooraPendingXmlSignature *xml_at = NULL;
        FatooraPendingInvoiceSignature *invoice_at = NULL;
        assert(fatoora_xml_begin_signing_at(xml, certificate, at, &xml_at, NULL) == FATOORA_OK);
        assert(fatoora_finalized_invoice_begin_signing_at(invoice, certificate, at, &invoice_at, NULL) == FATOORA_OK);
        fatoora_pending_xml_signature_free(xml_at);
        fatoora_pending_invoice_signature_free(invoice_at);
        FatooraFinalizedInvoice *copy = NULL;
        FatooraSignedInvoice *signed_at = NULL;
        assert(fatoora_finalized_invoice_from_xml(xml, &copy, NULL) == FATOORA_OK);
        assert(fatoora_invoice_signer_sign_at(signer, copy, at, &signed_at, NULL) == FATOORA_OK);
        fatoora_signed_invoice_free(signed_at);
        fatoora_finalized_invoice_free(copy);
    }
    /* begin_signing borrows: the invoice can still be signed by software. */
    assert(fatoora_invoice_signer_sign(signer, invoice, &signed_invoice, NULL) == FATOORA_OK);
    FatooraChainPosition *position = NULL;
    assert(fatoora_chain_position_first(&position, NULL) == FATOORA_OK);
    FatooraStatus status = fatoora_signed_invoice_ensure_chain_position(signed_invoice, position, &error);
    assert(status == FATOORA_VALIDATION);
    failure(status, &error);
    fatoora_chain_position_free(position);
    fatoora_signed_invoice_free(signed_invoice);
    fatoora_finalized_invoice_free(invoice);

    FatooraPublicKey *public_key = NULL;
    assert(fatoora_public_key_from_sec1(key_der + key_len - 65, 65, &public_key, NULL) == FATOORA_OK);
    FatooraPublicKey *bad_key = NULL;
    failure(fatoora_public_key_from_sec1(key_der, 3, &bad_key, &error), &error);
    FatooraCsrProperties *properties = NULL;
    assert(fatoora_csr_properties_from_str("csr.common.name=TST-886431145-399999999900003\n"
        "csr.serial.number=1-TST|2-TST|3-ed22f1d8-e6a2-1118-9b58-d9a8f11e445f\n"
        "csr.organization.identifier=399999999900003\ncsr.organization.unit.name=Riyadh Branch\n"
        "csr.organization.name=Maximum Speed Tech Supply LTD\ncsr.country.name=SA\ncsr.invoice.type=1100\n"
        "csr.location.address=RRRD2929\ncsr.industry.business.category=Supply activities\n",
        &properties, NULL) == FATOORA_OK);
    FatooraPendingCsrSignature *csr_pending = NULL;
    assert(fatoora_csr_properties_begin_signing(properties, public_key, FATOORA_PRODUCTION, &csr_pending, NULL) == FATOORA_OK);
    assert(fatoora_pending_csr_signature_prehash(csr_pending, &prehash, NULL) == FATOORA_OK && prehash.len == 32);
    FatooraCsr *csr = NULL;
    failure(fatoora_pending_csr_signature_finish_der(csr_pending, short_signature, sizeof short_signature, &csr, &error), &error);
    fatoora_pending_csr_signature_free(csr_pending);
    fatoora_csr_properties_free(properties);
    fatoora_public_key_free(public_key);

    fatoora_invoice_signer_free(signer);
    fatoora_signing_key_free(other);
    fatoora_signing_key_free(key);
    fatoora_certificate_free(certificate);
    free(xml);
    free(key_der);
    free(cert_der);
}

static void credential_certificate(const char *fixture) {
    FatooraError *error = NULL;
    size_t token_len = 0, cert_len = 0;
    char *token = (char *)read_fixture(fixture, "../certs/zatca_cert_b64.txt", &token_len);
    token[strcspn(token, "\r\n")] = 0;
    unsigned char *cert_der = read_fixture(fixture, "credentials/certificate.der", &cert_len);

    FatooraComplianceCsid *compliance = NULL;
    FatooraProductionCsid *production = NULL;
    FatooraCertificate *certificates[3] = {NULL, NULL, NULL};
    assert(fatoora_compliance_csid_new(FATOORA_NON_PRODUCTION, NULL, token, "secret", &compliance, NULL) == FATOORA_OK);
    assert(fatoora_production_csid_new(FATOORA_NON_PRODUCTION, NULL, token, "secret", &production, NULL) == FATOORA_OK);
    assert(fatoora_compliance_csid_certificate(compliance, &certificates[0], NULL) == FATOORA_OK);
    assert(fatoora_production_csid_certificate(production, &certificates[1], NULL) == FATOORA_OK);
    assert(fatoora_certificate_from_binary_security_token(token, &certificates[2], NULL) == FATOORA_OK);
    fatoora_compliance_csid_free(compliance);
    fatoora_production_csid_free(production);
    for (size_t i = 0; i < 3; i++) {
        /* The certificate outlives the credentials. */
        FatooraBytes *der = NULL;
        FatooraBytesView view = {0};
        assert(fatoora_certificate_to_der(certificates[i], &der, NULL) == FATOORA_OK);
        assert(fatoora_bytes_as_slice(der, &view, NULL) == FATOORA_OK);
        assert(view.len == cert_len && memcmp(view.data, cert_der, cert_len) == 0);
        fatoora_bytes_free(der);
        fatoora_certificate_free(certificates[i]);
    }

    FatooraCertificate *invalid = NULL;
    assert(fatoora_certificate_from_binary_security_token("opaque-token", &invalid, &error) == FATOORA_INVALID_INPUT);
    assert(!invalid && strstr(fatoora_error_details_json(error), "\"invalid_base64\""));
    assert(!strstr(fatoora_error_message(error), "opaque-token"));
    fatoora_error_free(error);
    free(cert_der);
    free(token);
}

static void certificate_public_key(const char *fixture) {
    FatooraError *error = NULL;
    size_t cert_len = 0, key_len = 0, pem_len = 0;
    unsigned char *cert_der = read_fixture(fixture, "credentials/certificate.der", &cert_len);
    unsigned char *key_der = read_fixture(fixture, "credentials/private-key.der", &key_len);
    char *p256_pem = (char *)read_fixture(fixture, "../certs/synthetic_p256.pem", &pem_len);

    FatooraCertificate *certificate = NULL;
    FatooraPublicKey *keys[4] = {NULL, NULL, NULL, NULL};
    assert(fatoora_certificate_from_der(cert_der, cert_len, &certificate, NULL) == FATOORA_OK);
    assert(fatoora_certificate_public_key(certificate, &keys[0], NULL) == FATOORA_OK);
    /* The key outlives the certificate. */
    fatoora_certificate_free(certificate);

    FatooraBytes *spki = NULL, *point = NULL;
    FatooraBytesView spki_view = {0}, point_view = {0};
    char *pem = NULL;
    assert(fatoora_public_key_to_spki_der(keys[0], &spki, NULL) == FATOORA_OK);
    assert(fatoora_public_key_to_spki_pem(keys[0], &pem, NULL) == FATOORA_OK);
    assert(fatoora_public_key_to_sec1(keys[0], &point, NULL) == FATOORA_OK);
    assert(fatoora_bytes_as_slice(spki, &spki_view, NULL) == FATOORA_OK);
    assert(fatoora_bytes_as_slice(point, &point_view, NULL) == FATOORA_OK);
    /* PKCS#8 for secp256k1 ends with the same uncompressed point. */
    assert(point_view.len == 65 && memcmp(point_view.data, key_der + key_len - 65, 65) == 0);

    assert(fatoora_public_key_from_spki_der(spki_view.data, spki_view.len, &keys[1], NULL) == FATOORA_OK);
    assert(fatoora_public_key_from_spki_pem(pem, &keys[2], NULL) == FATOORA_OK);
    assert(fatoora_public_key_from_sec1(point_view.data, point_view.len, &keys[3], NULL) == FATOORA_OK);
    for (size_t i = 0; i < 4; i++) {
        FatooraBytes *again = NULL;
        FatooraBytesView view = {0};
        assert(fatoora_public_key_to_spki_der(keys[i], &again, NULL) == FATOORA_OK);
        assert(fatoora_bytes_as_slice(again, &view, NULL) == FATOORA_OK);
        assert(view.len == spki_view.len && memcmp(view.data, spki_view.data, view.len) == 0);
        fatoora_bytes_free(again);
        fatoora_public_key_free(keys[i]);
    }
    fatoora_string_free(pem);
    fatoora_bytes_free(point);
    fatoora_bytes_free(spki);

    FatooraPublicKey *unsupported = NULL;
    assert(fatoora_certificate_from_pem(p256_pem, &certificate, NULL) == FATOORA_OK);
    assert(fatoora_certificate_public_key(certificate, &unsupported, &error) == FATOORA_INVALID_INPUT);
    assert(!unsupported && strstr(fatoora_error_details_json(error), "\"unsupported_key\""));
    fatoora_error_free(error);
    fatoora_certificate_free(certificate);
    free(p256_pem);
    free(key_der);
    free(cert_der);
}

/* The invoice counter and previous hash as one value. */
static void chain_position(void) {
    static const char *const hash = "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=";
    FatooraError *error = NULL;
    FatooraChainPosition *position = NULL;
    uint64_t counter = 0;
    char *previous = NULL;
    assert(fatoora_chain_position_first(&position, NULL) == FATOORA_OK);
    assert(fatoora_chain_position_invoice_counter(position, &counter, NULL) == FATOORA_OK && counter == 1);
    assert(fatoora_chain_position_previous_invoice_hash(position, &previous, NULL) == FATOORA_OK);
    assert(strncmp(previous, "NWZlY2Vi", 8) == 0 && strlen(previous) == 88);

    /* The initial hash is not the hash of an invoice, and no invoice has counter 0. */
    FatooraChainPosition *next = NULL;
    FatooraStatus status = fatoora_chain_position_after(0, previous, &next, &error);
    assert(status == FATOORA_VALIDATION && !next);
    assert(strstr(fatoora_error_details_json(error), "out_of_range"));
    assert(strstr(fatoora_error_details_json(error), "invalid_format"));
    failure(status, &error);
    fatoora_string_free(previous);
    assert(fatoora_chain_position_after(1, hash, &next, NULL) == FATOORA_OK);

    FatooraLineItemOptions item = {
        .description = "Item", .quantity = "1", .unit_code = "PCE",
        .unit_price = "100", .vat_rate = "15", .category = FATOORA_VAT_STANDARD
    };
    FatooraFinalizedInvoice *invoice = NULL;
    FatooraInvoiceBuilder *b = builder(); /* Counter 1 and the previous hash "hash". */
    assert(fatoora_invoice_builder_add_line_item(b, &item, NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_chain_position(b, next, NULL) == FATOORA_OK);
    failure(fatoora_invoice_builder_build(b, &invoice, &error), &error);
    fatoora_invoice_builder_free(b);

    b = builder();
    assert(fatoora_invoice_builder_add_line_item(b, &item, NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_invoice_counter(b, 2, NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_previous_invoice_hash(b, hash, NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_set_chain_position(b, next, NULL) == FATOORA_OK);
    assert(fatoora_invoice_builder_build(b, &invoice, NULL) == FATOORA_OK);
    fatoora_invoice_builder_free(b);
    assert(fatoora_finalized_invoice_ensure_chain_position(invoice, next, NULL) == FATOORA_OK);
    status = fatoora_finalized_invoice_ensure_chain_position(invoice, position, &error);
    assert(status == FATOORA_VALIDATION);
    assert(strstr(fatoora_error_details_json(error), "invoice_counter"));
    assert(strstr(fatoora_error_details_json(error), "previous_invoice_hash"));
    failure(status, &error);
    fatoora_finalized_invoice_free(invoice);
    fatoora_chain_position_free(next);
    fatoora_chain_position_free(position);
}

/* The strict check before an invoice is issued. The fixture has counter 1. */
static void issuance(const char *fixture) {
    static const char *const time = "2026-09-23T12:00:00+03:00";
    size_t len = 0;
    char *xml = (char *)read_fixture(fixture, "../issuance/first-invoice.xml", &len);
    FatooraError *error = NULL;
    FatooraSignedInvoice *invoice = NULL, *checked = NULL;
    FatooraChainPosition *first = NULL, *next = NULL;
    FatooraLocallyValidatedInvoice *validated = NULL;
    assert(fatoora_signed_invoice_from_xml(xml, &invoice, NULL) == FATOORA_OK);
    assert(fatoora_chain_position_first(&first, NULL) == FATOORA_OK);
    assert(fatoora_chain_position_after_invoice(invoice, &next, NULL) == FATOORA_OK);

    FatooraStatus status = fatoora_signed_invoice_validate_for_issuance(invoice, next, time, &validated, &error);
    assert(status == FATOORA_VALIDATION && !validated);
    assert(strstr(fatoora_error_details_json(error), "issuance_validation"));
    assert(strstr(fatoora_error_details_json(error), "ICV_MISMATCH"));
    assert(strstr(fatoora_error_details_json(error), "\"outcome\":\"rejected\""));
    failure(status, &error);
    failure(fatoora_signed_invoice_validate_for_issuance(invoice, first, "today", &validated, &error), &error);

    assert(fatoora_signed_invoice_validate_for_issuance(invoice, first, NULL, &validated, NULL) == FATOORA_OK);
    fatoora_locally_validated_invoice_free(validated);
    assert(fatoora_signed_invoice_validate_for_issuance(invoice, first, time, &validated, NULL) == FATOORA_OK);
    fatoora_signed_invoice_free(invoice);

    FatooraZatcaValidationReport *report = NULL;
    FatooraZatcaFinding *warning = NULL;
    size_t warnings = 0;
    bool valid = false;
    char *text = NULL;
    assert(fatoora_chain_position_previous_invoice_hash(first, &text, NULL) == FATOORA_OK);
    assert(fatoora_xml_validate_zatca_with_previous_invoice_hash(xml, text, time, &report, NULL) == FATOORA_OK);
    assert(fatoora_zatca_validation_report_is_valid(report, &valid, NULL) == FATOORA_OK && valid);
    fatoora_zatca_validation_report_free(report);
    assert(fatoora_xml_validate_zatca_with_previous_invoice_hash(xml, NULL, NULL, &report, NULL) == FATOORA_OK);
    assert(fatoora_zatca_validation_report_is_complete(report, &valid, NULL) == FATOORA_OK && !valid);
    fatoora_zatca_validation_report_free(report);
    failure(fatoora_xml_validate_zatca_with_previous_invoice_hash(xml, text, "today", &report, &error), &error);
    fatoora_string_free(text);
    text = NULL;
    assert(fatoora_locally_validated_invoice_invoice(validated, &checked, NULL) == FATOORA_OK);
    FatooraIssuanceReport *whole = NULL;
    FatooraIssuanceOutcome outcome = FATOORA_ISSUANCE_INCOMPLETE;
    size_t additional = 1;
    assert(fatoora_locally_validated_invoice_report(validated, &whole, NULL) == FATOORA_OK);
    assert(fatoora_issuance_report_outcome(whole, &outcome, NULL) == FATOORA_OK && outcome == FATOORA_ISSUANCE_PASSED);
    assert(fatoora_issuance_report_additional_findings_len(whole, &additional, NULL) == FATOORA_OK && additional == 0);
    failure(fatoora_issuance_report_additional_finding(whole, 0, &warning, &error), &error);
    assert(fatoora_issuance_report_to_json(whole, &text, NULL) == FATOORA_OK);
    assert(strstr(text, "\"outcome\":\"passed\"") && strstr(text, "\"profile_report\""));
    fatoora_string_free(text);
    text = NULL;
    assert(fatoora_issuance_report_profile_report(whole, &report, NULL) == FATOORA_OK);
    fatoora_issuance_report_free(whole);
    assert(fatoora_locally_validated_invoice_warnings_len(validated, &warnings, NULL) == FATOORA_OK && warnings > 0);
    failure(fatoora_locally_validated_invoice_warning(validated, warnings, &warning, &error), &error);
    assert(fatoora_locally_validated_invoice_warning(validated, 0, &warning, NULL) == FATOORA_OK);
    /* What was read outlives the validated invoice. */
    fatoora_locally_validated_invoice_free(validated);
    assert(fatoora_zatca_validation_report_is_valid(report, &valid, NULL) == FATOORA_OK && valid);
    assert(fatoora_signed_invoice_xml(checked, &text, NULL) == FATOORA_OK && strcmp(text, xml) == 0);
    fatoora_string_free(text);
    fatoora_zatca_finding_free(warning);
    fatoora_zatca_validation_report_free(report);
    fatoora_signed_invoice_free(checked);
    fatoora_chain_position_free(next);
    fatoora_chain_position_free(first);
    free(xml);
}

static void own_response(void) {
    FatooraError *error = NULL;
    FatooraConfig *config = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraComplianceCsid *credentials = NULL;
    FatooraProductionRequest *request = NULL;
    FatooraProductionCsid *production = NULL;
    FatooraHttpResponse *response = NULL;
    uint32_t seconds = 0;
    const uint8_t body[] = "later";
    assert(fatoora_config_new(FATOORA_NON_PRODUCTION, &config, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_new(config, &client, &error) == FATOORA_OK);
    assert(fatoora_compliance_csid_new(FATOORA_NON_PRODUCTION, "1", "token", "secret", &credentials, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_prepare_request_production_csid(client, credentials, &request, &error) == FATOORA_OK);
    assert(fatoora_http_response_new(429, body, 5, &response, &error) == FATOORA_OK);
    assert(fatoora_http_response_add_header(response, "Retry-After", "120", &error) == FATOORA_OK);
    assert(fatoora_production_request_decode_response(request, response, &production, &error) == FATOORA_API && !production);
    assert(fatoora_error_http_status(error) == 429 && fatoora_error_retry_after_seconds(error, &seconds) && seconds == 120);
    fatoora_error_free(error);
    error = NULL;
    failure(fatoora_http_response_add_header(response, NULL, "1", &error), &error);
    failure(fatoora_http_response_add_header(response, "Retry-After", "\xff", &error), &error);
    fatoora_http_response_free(response);
    response = NULL;
    /* An empty body needs no pointer. */
    assert(fatoora_http_response_new(503, NULL, 0, &response, &error) == FATOORA_OK);
    fatoora_http_response_free(response);
    /* A stored duplicate, and then the same without its whole body. */
    FatooraValidationResponse *validation = NULL;
    response = NULL;
    assert(fatoora_http_response_new(208, NULL, 0, &response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_decode_response(FATOORA_OPERATION_CLEARANCE, response, &validation, &error) == FATOORA_OK);
    fatoora_validation_response_free(validation);
    validation = NULL;
    assert(fatoora_http_response_mark_incomplete(response, &error) == FATOORA_OK);
    bool complete = true;
    assert(fatoora_http_response_is_complete(response, &complete, &error) == FATOORA_OK && !complete);
    assert(fatoora_validation_response_decode_response(FATOORA_OPERATION_CLEARANCE, response, &validation, &error) == FATOORA_NETWORK && !validation);
    assert(fatoora_error_http_status(error) == 208 && fatoora_error_should_resend_to_confirm(error));
    /* Broken off: the same request can get the whole answer. Too large is another error. */
    uint32_t limit = 7;
    bool too_large = true;
    assert(fatoora_http_response_exceeded_limit(response, &limit, &too_large, NULL) == FATOORA_OK && !too_large);
    assert(fatoora_error_is_transient(error));
    fatoora_error_free(error);
    error = NULL;
    assert(fatoora_http_response_mark_too_large(response, 16, &error) == FATOORA_OK);
    assert(fatoora_http_response_is_complete(response, &complete, &error) == FATOORA_OK && !complete);
    assert(fatoora_http_response_exceeded_limit(response, &limit, &too_large, &error) == FATOORA_OK && too_large && limit == 16);
    assert(fatoora_validation_response_decode_response(FATOORA_OPERATION_CLEARANCE, response, &validation, &error) == FATOORA_NETWORK && !validation);
    assert(!fatoora_error_is_transient(error) && fatoora_error_should_resend_to_confirm(error));
    assert(strstr(fatoora_error_details_json(error), "api_response_too_large"));
    fatoora_error_free(error);
    error = NULL;
    fatoora_http_response_free(response);
    fatoora_production_request_free(request);
    fatoora_compliance_csid_free(credentials);
    fatoora_zatca_client_free(client);
    fatoora_config_free(config);
}

/* Answers each connection once in a child process, then exits. */
static pid_t serve(int listener, const char *const *answers, size_t count) {
    pid_t child = fork();
    assert(child >= 0);
    if (child) return child;
    for (size_t i = 0; i < count; i++) {
        int connection = accept(listener, NULL, NULL);
        char request[8192] = {0};
        size_t length = 0;
        while (!strstr(request, "compliance_request_id")) {
            ssize_t got = read(connection, request + length, sizeof request - 1 - length);
            if (got <= 0) _exit(1);
            length += (size_t)got;
        }
        if (write(connection, answers[i], strlen(answers[i])) < 0) _exit(1);
        close(connection);
    }
    _exit(0);
}

static void sent_responses(void) {
    int listener = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in address = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
    socklen_t address_len = sizeof address;
    assert(!bind(listener, (struct sockaddr *)&address, address_len) && !listen(listener, 4));
    assert(!getsockname(listener, (struct sockaddr *)&address, &address_len));
    const char *const answers[] = {
        "HTTP/1.1 503 Test\r\nRetry-After: 30\r\nX-Request-Id: abc-1\r\nConnection: close\r\nContent-Length: 4\r\n\r\ndown",
        "HTTP/1.1 200 Test\r\nConnection: close\r\nContent-Length: 500\r\n\r\n{",
    };
    pid_t server = serve(listener, answers, 2);
    close(listener);

    char endpoint[64];
    snprintf(endpoint, sizeof endpoint, "http://127.0.0.1:%d", ntohs(address.sin_port));
    FatooraError *error = NULL;
    FatooraConfig *config = NULL;
    FatooraZatcaClientBuilder *settings = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraComplianceCsid *credentials = NULL;
    FatooraProductionRequest *request = NULL;
    FatooraProductionCsid *production = NULL;
    FatooraHttpResponse *response = NULL;
    assert(fatoora_config_new(FATOORA_NON_PRODUCTION, &config, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_new(config, &settings, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_set_endpoint(settings, endpoint, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_builder_build(settings, &client, &error) == FATOORA_OK);
    assert(fatoora_compliance_csid_new(FATOORA_NON_PRODUCTION, "1", "token", "secret", &credentials, &error) == FATOORA_OK);
    assert(fatoora_zatca_client_prepare_request_production_csid(client, credentials, &request, &error) == FATOORA_OK);

    assert(fatoora_zatca_client_send_production_request(client, request, &response, &error) == FATOORA_OK);
    uint16_t status = 0;
    uint32_t seconds = 0;
    bool complete = false, has_value = false;
    char *text = NULL;
    FatooraBytes *body = NULL;
    FatooraBytesView view;
    assert(fatoora_http_response_status(response, &status, &error) == FATOORA_OK && status == 503);
    assert(fatoora_http_response_is_complete(response, &complete, &error) == FATOORA_OK && complete);
    assert(fatoora_http_response_body(response, &body, &error) == FATOORA_OK);
    assert(fatoora_bytes_as_slice(body, &view, &error) == FATOORA_OK);
    assert(view.len == 4 && !memcmp(view.data, "down", 4));
    fatoora_bytes_free(body);
    assert(fatoora_http_response_header(response, "x-request-id", &text, &error) == FATOORA_OK && !strcmp(text, "abc-1"));
    fatoora_string_free(text);
    assert(fatoora_http_response_header(response, "missing", &text, &error) == FATOORA_OK && !text);
    assert(fatoora_http_response_headers_json(response, &text, &error) == FATOORA_OK && strstr(text, "abc-1"));
    fatoora_string_free(text);
    assert(fatoora_http_response_retry_after_seconds(response, &seconds, &has_value, &error) == FATOORA_OK);
    assert(has_value && seconds == 30);
    assert(fatoora_production_request_decode_response(request, response, &production, &error) == FATOORA_API && !production);
    seconds = 0;
    assert(fatoora_error_http_status(error) == 503 && fatoora_error_is_transient(error) && !fatoora_error_is_unsent(error));
    assert(fatoora_error_retry_after_seconds(error, &seconds) && seconds == 30);
    /* A refused request for credentials is not about an invoice. */
    assert(!fatoora_error_should_resend_to_confirm(error));
    fatoora_error_free(error);
    error = NULL;
    fatoora_http_response_free(response);

    assert(fatoora_zatca_client_send_production_request(client, request, &response, &error) == FATOORA_OK);
    assert(fatoora_http_response_is_complete(response, &complete, &error) == FATOORA_OK && !complete);
    assert(fatoora_production_request_decode_response(request, response, &production, &error) == FATOORA_NETWORK);
    assert(fatoora_error_http_status(error) == 200 && !fatoora_error_retry_after_seconds(error, &seconds) && !seconds);
    assert(fatoora_error_should_resend_to_confirm(error));
    fatoora_error_free(error);
    error = NULL;
    fatoora_http_response_free(response);
    int result = 1;
    assert(waitpid(server, &result, 0) == server && !result);

    /* Nothing listens any more, so nothing was sent. */
    assert(fatoora_zatca_client_send_production_request(client, request, &response, &error) == FATOORA_NETWORK && !response);
    assert(!fatoora_error_http_status(error) && fatoora_error_is_transient(error) && fatoora_error_is_unsent(error));
    assert(!fatoora_error_should_resend_to_confirm(error) && !fatoora_error_should_resend_to_confirm(NULL));
    fatoora_error_free(error);
    error = NULL;
    const char *unclear = "{\"validationResults\":{}}";
    FatooraValidationResponse *invoice_response = NULL;
    bool resend = false;
    assert(decode_validation_response(FATOORA_OPERATION_REPORTING, 200, (const uint8_t *)unclear,
        strlen(unclear), &invoice_response, &error) == FATOORA_OK);
    assert(fatoora_validation_response_should_resend_to_confirm(invoice_response, &resend, &error) == FATOORA_OK && resend);
    assert(fatoora_validation_response_ensure_accepted(invoice_response, &error) == FATOORA_API);
    assert(fatoora_error_should_resend_to_confirm(error) && !fatoora_error_is_transient(error));
    FatooraInvoiceOutcome outcome = FATOORA_OUTCOME_ACCEPTED;
    assert(fatoora_error_outcome(error, &outcome) && outcome == FATOORA_OUTCOME_UNKNOWN);
    fatoora_error_free(error);
    error = NULL;
    fatoora_validation_response_free(invoice_response);
    invoice_response = NULL;
    /* A rejection has the same outcome with HTTP 400 as with HTTP 200. */
    const char *rejected = "{\"validationResults\":{\"status\":\"ERROR\"},\"reportingStatus\":\"NOT_REPORTED\"}";
    assert(decode_validation_response(FATOORA_OPERATION_REPORTING, 400, (const uint8_t *)rejected,
        strlen(rejected), &invoice_response, &error) == FATOORA_API && !invoice_response);
    assert(fatoora_error_outcome(error, &outcome) && outcome == FATOORA_OUTCOME_REJECTED);
    assert(fatoora_error_outcome(error, NULL));
    fatoora_error_free(error);
    error = NULL;
    assert(decode_validation_response(FATOORA_OPERATION_REPORTING, 503, (const uint8_t *)rejected,
        strlen(rejected), &invoice_response, &error) == FATOORA_API && !invoice_response);
    outcome = FATOORA_OUTCOME_ACCEPTED;
    assert(!fatoora_error_outcome(error, &outcome) && outcome == FATOORA_OUTCOME_UNKNOWN);
    assert(!fatoora_error_outcome(NULL, &outcome) && !fatoora_error_outcome(NULL, NULL));
    fatoora_error_free(error);
    error = NULL;
    assert(!fatoora_error_http_status(NULL) && !fatoora_error_is_transient(NULL) && !fatoora_error_is_unsent(NULL));
    assert(!fatoora_error_retry_after_seconds(NULL, &seconds) && !fatoora_error_retry_after_seconds(NULL, NULL));
    fatoora_production_request_free(request);
    fatoora_compliance_csid_free(credentials);
    fatoora_zatca_client_free(client);
    fatoora_zatca_client_builder_free(settings);
    fatoora_config_free(config);
}

int main(int argc, char **argv) {
    assert(argc == 2);
    own_response();
    sent_responses();
    invoices(argv[1]);
    statuses(argv[1]);
    client_settings();
    stored_responses();
    cleared_invoice(argv[1]);
    renewal();
    chain_position();
    issuance(argv[1]);
    crypto();
    optionals_and_arguments();
    line_builder();
    external_signing(argv[1]);
    invoice_hashes(argv[1]);
    submission_json(argv[1]);
    credential_certificate(argv[1]);
    certificate_public_key(argv[1]);
    puts("C API contract passed");
    return 0;
}
