#include "fatoora/ComplianceCsid.hpp"
#include "fatoora/HttpResponse.hpp"
#include "fatoora/ProductionRequest.hpp"
#include "fatoora/ZatcaClient.hpp"
#include "fatoora/ZatcaClientBuilder.hpp"
#include "fatoora/Xml.hpp"
#include "fatoora/Address.hpp"
#include "fatoora/BindingError.hpp"
#include "fatoora/Bytes.hpp"
#include "fatoora/BytesList.hpp"
#include "fatoora/Certificate.hpp"
#include "fatoora/ChainPosition.hpp"
#include "fatoora/ClearedInvoice.hpp"
#include "fatoora/Config.hpp"
#include "fatoora/Csr.hpp"
#include "fatoora/CsrProperties.hpp"
#include "fatoora/FinalizedInvoice.hpp"
#include "fatoora/InvoiceBuilder.hpp"
#include "fatoora/InvoiceData.hpp"
#include "fatoora/InvoiceLineItem.hpp"
#include "fatoora/Party.hpp"
#include "fatoora/PaymentMeans.hpp"
#include "fatoora/PublicKey.hpp"
#include "fatoora/SignedInvoice.hpp"
#include "fatoora/SigningKey.hpp"
#include "fatoora/ValidationResponse.hpp"
#include <algorithm>
#include <cassert>
#include <fstream>
#include <iterator>
#include <optional>
#include <string>
#include <vector>

static auto builder() {
    auto b = fatoora::InvoiceBuilder::new_(fatoora::InvoiceTypeKind::Tax,
        fatoora::InvoiceSubType::Simplified, std::nullopt, std::nullopt,
        std::nullopt, std::nullopt).ok().value();
    assert(b->set_id("INV-1").is_ok());
    assert(b->set_uuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d").is_ok());
    assert(b->set_issue_datetime("2024-01-01T12:30:00Z").is_ok());
    assert(b->set_currency("SAR").is_ok());
    assert(b->set_previous_invoice_hash("hash").is_ok());
    assert(b->set_invoice_counter(1).is_ok());
    auto means = fatoora::PaymentMeans::new_("10", std::nullopt).ok().value();
    assert(b->add_payment_means(*means).is_ok());
    auto address = fatoora::Address::new_("SA", "Riyadh", "King Fahd", "1234", "12222",
        std::nullopt, std::nullopt, "Olaya").ok().value();
    assert(!address->province().has_value());
    std::string unwritten;
    assert(!address->province_write(unwritten).has_value());
    auto with_province = address->with_province("Riyadh").ok().value();
    assert(with_province->province().value() == "Riyadh");
    std::string written;
    assert(with_province->province_write(written).has_value() && written == "Riyadh");
    assert(b->set_seller("Seller", *address, "399999999900003", "7003339333", "CRN").is_ok());
    return b;
}

static std::unique_ptr<fatoora::HttpResponse> answered(uint16_t status, diplomat::span<const uint8_t> body) {
    return fatoora::HttpResponse::new_(status, body).ok().value();
}

static void invoice_contract() {
    const auto standard = fatoora::VatCategory::Standard;
    auto b = builder();
    assert(b->add_line_item(std::string(1, static_cast<char>(0xff)), "3", "PCE", "1", "15", standard)
        .err().value()->code() == 1);
    assert(b->add_line_item(std::string("a\0b", 3), "3", "PCE", "1", "15", standard)
        .err().value()->code() == 1);
    auto error = b->add_line_item("Item", "3", "PCE", "invalid", "15", standard).err().value();
    assert(error->code() == 1);
    auto details = error->details_json();
    error.reset();
    assert(details.find("invalid_decimal") != std::string::npos);
    assert(b->add_line_item("Item", "3", "PCE", "0.3333", "15", standard).is_ok());
    auto invoice = b->build().ok().value();
    auto xml = invoice->xml().ok().value();
    auto data = invoice->data().ok().value();
    invoice.reset();
    auto seller = data->seller().ok().value();
    auto line = data->line_item(0).ok().value();
    assert(data->line_item(1).err().value()->code() == 1);
    data.reset();
    auto address = seller->address().ok().value();
    seller.reset();
    assert(address->city().ok().value() == "Riyadh");
    assert(line->unit_price().ok().value() == "0.3333");
    // Issue 201: the amount with VAT, as the XML states it.
    assert(line->has_gross_amount() && line->gross_amount().has_value());
    assert(xml.find(">" + *line->gross_amount() + "</cbc:RoundingAmount>") != std::string::npos);
    assert(xml.find(">0.3333</cbc:PriceAmount>") != std::string::npos);
    assert(xml.find(">1.15</cbc:TaxInclusiveAmount>") != std::string::npos);
    assert(b->build().err().value()->code() == 1);
    assert(b->set_id("again").err().value()->code() == 1);
    b = builder();
    assert(!b->build().is_ok());
    assert(b->build().err().value()->code() == 1);
}

static void chain_contract() {
    const std::string hash = "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=";
    auto first = fatoora::ChainPosition::first();
    assert(first->invoice_counter() == 1);
    assert(fatoora::ChainPosition::after(0, hash).err().value()->code() == 2);
    auto next = fatoora::ChainPosition::after(1, hash).ok().value();
    auto b = builder(); // Counter 1 contradicts the position.
    assert(b->set_chain_position(*next).is_ok());
    assert(b->add_line_item("Item", "1", "PCE", "100", "15", fatoora::VatCategory::Standard).is_ok());
    assert(b->build().err().value()->details_json().find("mismatch") != std::string::npos);
}

static std::string read_file(const std::string &path) {
    std::ifstream input(path, std::ios::binary);
    assert(input);
    return std::string((std::istreambuf_iterator<char>(input)), std::istreambuf_iterator<char>());
}

static void signed_contract(const char *path) {
    std::string xml = read_file(path);
    auto invoice = fatoora::SignedInvoice::from_xml(xml).ok().value();
    auto hash = fatoora::Xml::compute_invoice_hash(xml).ok().value();
    assert(invoice->invoice_hash().ok().value() == hash);
    assert(invoice->compute_invoice_hash().ok().value() == hash);
    // The former names keep working.
    assert(invoice->hash().ok().value() == hash);
    assert(fatoora::Xml::hash(xml).ok().value() == hash);
    auto counter = invoice->data().ok().value()->invoice_counter();
    auto next = fatoora::ChainPosition::after_invoice(*invoice).ok().value();
    assert(next->invoice_counter() == counter + 1);
    assert(next->previous_invoice_hash().ok().value() == invoice->invoice_hash().ok().value());
    assert(invoice->ensure_chain_position(*next).err().value()->code() == 2);
    const std::string time = "2026-09-23T12:00:00+03:00";
    auto refused = invoice->validate_for_issuance(*next, time).err().value();
    assert(refused->code() == 2 && refused->details_json().find("ICV_MISMATCH") != std::string::npos);
    auto refused_report = refused->issuance_report();
    assert(refused_report->outcome() == fatoora::IssuanceOutcome::Rejected);
    assert(!refused_report->profile_report()->is_valid() && refused_report->additional_findings_len() == 1);
    auto last = refused->issuance_finding(refused->issuance_findings_len() - 1);
    assert(last && last->code().ok().value() == "ICV_MISMATCH");
    std::string directory(path);
    auto issued_xml = read_file(directory.substr(0, directory.find("sdk-parity/")) + "issuance/first-invoice.xml");
    auto issued = fatoora::SignedInvoice::from_xml(issued_xml).ok().value();
    auto validated = issued->validate_for_issuance(*fatoora::ChainPosition::first(), time).ok().value();
    assert(validated->report()->outcome() == fatoora::IssuanceOutcome::Passed);
    assert(validated->report()->profile_report()->is_valid() && validated->warnings_len() > 0);
    assert(validated->invoice()->xml().ok().value() == issued_xml);
    auto first_hash = fatoora::ChainPosition::first()->previous_invoice_hash().ok().value();
    assert(fatoora::Xml::validate_zatca_with_previous_invoice_hash(issued_xml, first_hash, time).ok().value()->is_valid());
    assert(!fatoora::Xml::validate_zatca_with_previous_invoice_hash(issued_xml, std::nullopt, std::nullopt).ok().value()->is_complete());
    auto json = invoice->to_submission_json().ok().value();
    auto restored = fatoora::SignedInvoice::from_submission_json(json).ok().value();
    assert(restored->xml().ok().value() == xml);
    assert(fatoora::SignedInvoice::from_submission_json(xml).err().value()->code() == 1);
    auto copied = invoice->xml().ok().value();
    auto data = invoice->data().ok().value();
    auto owned = invoice->into_xml().ok().value();
    assert(invoice->xml().err().value()->code() == 1);
    assert(invoice->into_xml().err().value()->code() == 1);
    assert(invoice->data().err().value()->code() == 1);
    invoice.reset();
    assert(copied == xml && owned == xml);
    assert(!data->id().ok().value().empty());
    auto seller = data->seller().ok().value();
    data.reset();
    assert(!seller->name().ok().value().empty());
}

static void crypto_contract() {
    auto key = fatoora::SigningKey::generate().ok().value();
    auto der = key->to_der().ok().value();
    auto parsed_key = fatoora::SigningKey::from_der(der->as_slice()).ok().value();
    auto parsed_der = parsed_key->to_der().ok().value();
    auto expected = der->as_slice();
    auto actual = parsed_der->as_slice();
    assert(expected.size() == actual.size());
    assert(std::equal(expected.begin(), expected.end(), actual.begin()));
    key.reset();
    der.reset();
    auto props = fatoora::CsrProperties::new_("TST-886431145-399999999900003",
        "1-TST|2-TST|3-ed22f1d8-e6a2-1118-9b58-d9a8f11e445f", "399999999900003",
        "Riyadh Branch", "Maximum Speed Tech Supply LTD", "SA", "1100", "RRRD2929",
        "Supply activities").ok().value();
    auto csr = props->build(*parsed_key, fatoora::Environment::NonProduction).ok().value();
    // The request is signed, and asks for the public key of this signing key.
    assert(csr->verify().is_ok());
    {
        auto requested = csr->public_key().ok().value()->to_spki_der();
        auto own = parsed_key->public_key().ok().value()->to_spki_der();
        auto a = requested->as_slice(), b = own->as_slice();
        assert(a.size() > 0 && a.size() == b.size() && std::equal(a.begin(), a.end(), b.begin()));
    }
    props.reset();
    parsed_key.reset();
    auto csr_der = csr->to_der().ok().value();
    auto parsed_csr = fatoora::Csr::from_der(csr_der->as_slice()).ok().value();
    assert(fatoora::Csr::from_pem(parsed_csr->to_pem().ok().value()).is_ok());
    assert(fatoora::Csr::from_pem("no PEM").is_err());
    auto own = fatoora::HttpResponse::new_(429, {}).ok().value();
    assert(own->add_header("Retry-After", "120").is_ok());
    assert(own->retry_after_seconds() == 120u && own->is_complete());
    assert(own->mark_incomplete().is_ok() && !own->is_complete());
    auto cut = fatoora::ValidationResponse::decode_response(fatoora::InvoiceOperation::Reporting, *own).err().value();
    assert(cut->retry_after_seconds() == 120u && cut->should_resend_to_confirm());
    auto client_config = fatoora::Config::new_(fatoora::Environment::NonProduction).ok().value();
    auto offline = fatoora::ZatcaClient::new_(*client_config).ok().value();
    auto wrong_otp = offline->prepare_request_compliance_csid(*parsed_csr, std::string_view("12\0003", 4)).err().value();
    assert(wrong_otp->code() == 1 && wrong_otp->is_unsent() && !wrong_otp->is_transient());
    assert(!fatoora::SignedInvoice::from_xml("<nope/>").err().value()->is_unsent());
    auto again = parsed_csr->to_der().ok().value();
    expected = csr_der->as_slice();
    actual = again->as_slice();
    assert(expected.size() == actual.size());
    assert(std::equal(expected.begin(), expected.end(), actual.begin()));
    auto extensions = csr->extension_values_der().ok().value();
    assert(!extensions->is_empty());
    assert(extensions->get(extensions->len()).err().value()->code() == 1);
    auto extension = extensions->get(0).ok().value();
    extensions.reset();
    csr.reset();
    assert(extension->as_slice().size() > 0);
    assert(!parsed_csr->subject_string().ok().value().empty());
}

static void certificate_contract(const std::string &path) {
    // path is .../sdk-parity/cases/<case>/<file>; the certificates live beside sdk-parity.
    const auto certs = path.substr(0, path.find("sdk-parity/")) + "certs/";
    auto token = read_file(certs + "zatca_cert_b64.txt");
    token.erase(token.find_last_not_of("\r\n") + 1);
    auto certificate = fatoora::Certificate::from_binary_security_token(token).ok().value();
    auto key = certificate->public_key().ok().value();
    // The key outlives the certificate.
    certificate.reset();
    const auto pem = key->to_spki_pem().ok().value();
    auto der = key->to_spki_der();
    auto point = key->to_sec1();
    assert(point->as_slice().size() == 65 && *point->as_slice().begin() == 4);
    assert(fatoora::PublicKey::from_spki_der(der->as_slice()).ok().value()->to_spki_pem().ok().value() == pem);
    assert(fatoora::PublicKey::from_spki_pem(pem).ok().value()->to_spki_pem().ok().value() == pem);
    assert(fatoora::PublicKey::from_sec1(point->as_slice()).ok().value()->to_spki_pem().ok().value() == pem);
    auto p256 = fatoora::Certificate::from_pem(read_file(certs + "synthetic_p256.pem")).ok().value();
    assert(p256->public_key().err().value()->code() == 1);

    // Issue 164: preparing at a time from the caller. The bytes to sign are the invoice hash,
    // which has no time in it.
    const auto parity = path.substr(0, path.find("sdk-parity/")) + "sdk-parity/";
    const auto signing_der = read_file(parity + "credentials/certificate.der");
    auto signing = fatoora::Certificate::from_der(
        {reinterpret_cast<const uint8_t *>(signing_der.data()), signing_der.size()}).ok().value();
    const auto unsigned_xml = read_file(parity + "cases/simplified-invoice/input.xml");
    const auto prehash = [&](std::string_view time) {
        auto pending = fatoora::Xml::begin_signing_at(unsigned_xml, *signing, time).ok().value();
        auto bytes = pending->prehash();
        return std::string(bytes.begin(), bytes.end());
    };
    assert(prehash("2026-12-23T12:00:00+03:00") == prehash("2026-12-23T09:00:00Z"));
    assert(prehash("2026-12-23T09:00:00Z").size() == 32);
    // The certificate is not valid then, and this is no time.
    assert(fatoora::Xml::begin_signing_at(unsigned_xml, *signing, "1999-01-01T00:00:00Z").is_err());
    assert(fatoora::Xml::begin_signing_at(unsigned_xml, *signing, "yesterday").err().value()->code() == 1);
}

static void cleared_contract(const std::string &fixture) {
    const auto folder = fixture.substr(0, fixture.rfind('/')) + "/../../../clearance/";
    auto submitted = fatoora::SignedInvoice::from_xml(read_file(folder + "submitted.xml")).ok().value();
    auto decode = [](uint16_t status, const std::string &body) {
        return fatoora::ValidationResponse::decode_response(fatoora::InvoiceOperation::Clearance, *answered(status, {reinterpret_cast<const uint8_t *>(body.data()), body.size()})).ok().value();
    };
    const auto body = read_file(folder + "synthetic-200.json");
    auto response = decode(208, body);
    auto cleared = response->match_cleared_invoice(*submitted).ok().value();
    assert(cleared->xml().ok().value() == response->cleared_invoice_xml().ok().value());
    assert(cleared->uuid().ok().value() == submitted->data().ok().value()->uuid().ok().value());
    assert(cleared->invoice_hash().ok().value() == submitted->invoice_hash().ok().value());
    assert(cleared->qr_code().ok().value() != submitted->qr_code().ok().value());
    assert(cleared->verify_signature().is_ok());
    {
        // The certificate next to the new signature: a P-256 key, with bytes to compare.
        auto stamp_signer = cleared->signer_certificate().ok().value();
        auto stamp_key = stamp_signer->public_key_spki_der();
        assert(stamp_key->as_slice().size() > 0 && stamp_key->as_slice().data()[0] == 0x30);
        assert(stamp_signer->public_key().is_err());
    }
    assert(decode(208, "{}")->match_cleared_invoice(*submitted).ok().value() == nullptr);
    const auto disabled = read_file(folder + "specification-303.json");
    for (const auto operation : {fatoora::InvoiceOperation::Clearance, fatoora::InvoiceOperation::StandardReporting}) {
        auto error = fatoora::ValidationResponse::decode_response(operation, *answered(303, {reinterpret_cast<const uint8_t *>(disabled.data()), disabled.size()})).err().value();
        assert(error->code() == 10 && error->http_status() == 303);
        assert(error->is_clearance_disabled() == (operation == fatoora::InvoiceOperation::Clearance));
    }
}

static void request_contract() {
    auto config = fatoora::Config::new_(fatoora::Environment::NonProduction).ok().value();
    auto settings = fatoora::ZatcaClientBuilder::new_(*config);
    // Port 1 of this machine: nothing listens there, so nothing is sent.
    assert(settings->set_endpoint("http://127.0.0.1:1").ok().has_value());
    auto client = settings->build().ok().value();
    auto credentials = fatoora::ComplianceCsid::new_(fatoora::Environment::NonProduction, "1", "token", "secret").ok().value();
    auto request = client->prepare_request_production_csid(*credentials).ok().value();
    auto error = client->send_production_request(*request).err().value();
    assert(error->code() == 7 && error->is_unsent() && error->is_transient());
    assert(!error->http_status().has_value() && !error->retry_after_seconds().has_value());
    assert(!error->should_resend_to_confirm());
    const uint8_t html[] = {'<', 'p', '>'};
    auto unread = fatoora::ValidationResponse::decode_response(fatoora::InvoiceOperation::Reporting, *answered(200, html)).err().value();
    assert(unread->should_resend_to_confirm() && !unread->is_transient());
    assert(!unread->outcome().has_value());
    // A rejection has the same outcome with HTTP 400 as with HTTP 200.
    const std::string_view rejected = R"({"validationResults":{"status":"ERROR"},"reportingStatus":"NOT_REPORTED"})";
    const diplomat::span<const uint8_t> body(reinterpret_cast<const uint8_t *>(rejected.data()), rejected.size());
    auto refused = fatoora::ValidationResponse::decode_response(fatoora::InvoiceOperation::Reporting, *answered(400, body)).err().value();
    assert(refused->outcome() == fatoora::InvoiceOutcome::Rejected);
    auto rejected_answer = fatoora::ValidationResponse::decode_response(fatoora::InvoiceOperation::Reporting, *answered(200, body)).ok().value();
    assert(rejected_answer->outcome() == fatoora::InvoiceOutcome::Rejected);
    assert(rejected_answer->ensure_accepted().err().value()->outcome() == fatoora::InvoiceOutcome::Rejected);
}

int main(int argc, char **argv) {
    assert(argc == 2 && "pass a signed XML fixture path");
    request_contract();
    invoice_contract();
    chain_contract();
    signed_contract(argv[1]);
    cleared_contract(argv[1]);
    crypto_contract();
    certificate_contract(argv[1]);
}
