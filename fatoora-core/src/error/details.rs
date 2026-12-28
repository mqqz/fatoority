//! Explicit binding schema: independent of Rust enum names and backend formats.
use super::{Diagnostic, DiagnosticSeverity, Error};
use crate::api::{
    ClearedInvoiceProblem, ClientConfigProblem, ClientStateProblem, RenewalResponseProblem,
    ZatcaError,
};
use crate::certificate::BinarySecurityTokenProblem;
use crate::csr::CsrError;
use crate::invoice::sign::SigningError;
use crate::invoice::validation::{
    IssuanceValidationError, XmlValidationError, ZatcaValidationError,
};
use crate::invoice::xml::{InvoiceXmlError, parse::ParseError};
use crate::invoice::{
    InvoiceError, InvoiceField, QrCodeError, SubmissionJsonProblem, ValidationKind,
};
use serde_json::{Value, json};

impl Error {
    /// Structured details for bindings, encoded as UTF-8 JSON.
    ///
    /// Every object has a `type` discriminator. Consumers must tolerate unknown
    /// types and additional fields. Decimal values are strings; item indices are
    /// zero-based. Messages are diagnostic text, not stable identifiers.
    /// See the error reference for the binding schema.
    pub fn details_json(&self) -> String {
        let details = match self {
            Self::Environment(crate::config::EnvironmentParseError::Invalid { input }) => {
                json!({"type": "invalid_environment", "value": input})
            }
            Self::Decimal(error) => decimal_details(error),
            Self::Csr(error) => error.details(),
            Self::Invoice(error) => error.details(),
            Self::Certificate(error) => error.details(),
            Self::Signing(error) => error.details(),
            Self::Qr(error) => error.details(),
            Self::Xml(error) => error.details(),
            Self::Parse(error) => error.details(),
            Self::XmlValidation(error) => error.details(),
            Self::ZatcaValidation(error) => error.details(),
            Self::IssuanceValidation(error) => error.details(),
            Self::Api(error) => error.details(),
        };
        details.to_string()
    }
}

impl InvoiceError {
    fn details(&self) -> Value {
        match self {
            Self::Validation(error) => json!({
                "type": "invoice_validation",
                "issues": error.issues().iter().map(|issue| json!({
                    "field": field_name(issue.field()),
                    "kind": validation_kind_name(issue.kind()),
                    "line_item_index": issue.line_item_index(),
                    "supplied": issue.supplied().map(|value| value.to_string()),
                    "expected": issue.expected().map(|value| value.to_string()),
                })).collect::<Vec<_>>()
            }),
            Self::Decimal(error) => decimal_details(error),
            Self::InvalidCountryCode(value) => {
                json!({"type": "invalid_country_code", "value": value})
            }
            Self::InvalidCurrencyCode(value) => {
                json!({"type": "invalid_currency_code", "value": value})
            }
            Self::InvalidTimestamp(value) => json!({"type": "invalid_timestamp", "value": value}),
            Self::InvalidIssueDate(value) => json!({"type": "invalid_issue_date", "value": value}),
            Self::MissingVatForSeller => json!({"type": "missing_seller_vat"}),
            Self::MissingBuyerId => json!({"type": "missing_buyer_id"}),
            Self::InvalidVatFormat => json!({"type": "invalid_vat_format"}),
        }
    }
}

impl XmlValidationError {
    fn details(&self) -> Value {
        match self {
            Self::SchemaParse { errors } => diagnostics("schema_parse", errors),
            Self::SchemaValidation { errors } => diagnostics("schema_validation", errors),
            Self::InvalidXsdPath { path } => json!({"type": "invalid_xsd_path", "path": path}),
            Self::XmlParse { message } => message_details("xml_parse", message),
        }
    }
}

impl ZatcaValidationError {
    fn details(&self) -> Value {
        json!({
            "type": "zatca_validation_execution",
            "kind": self.kind,
            "stage": self.stage,
            "assertion_site": self.assertion_site,
            "location": self.location,
            "diagnostics": [{ "message": self.message }],
            "report": self.report,
        })
    }
}

impl IssuanceValidationError {
    fn details(&self) -> Value {
        match self {
            Self::Invalid(report) => json!({
                "type": "issuance_validation",
                "findings": self.findings().collect::<Vec<_>>(),
                "report": report,
            }),
            Self::Execution { source, .. } => source.details(),
        }
    }
}

impl InvoiceXmlError {
    fn details(&self) -> Value {
        match self {
            Self::Serialize { source } => {
                diagnostics("xml_serialize", std::slice::from_ref(source))
            }
            Self::TooLarge { limit } => too_large(*limit, &self.to_string()),
        }
    }
}

impl crate::certificate::CertificateError {
    fn details(&self) -> Value {
        match self {
            Self::Invalid(source) => diagnostics("certificate", std::slice::from_ref(source)),
            Self::UnsupportedKey(source) => {
                diagnostics("unsupported_key", std::slice::from_ref(source))
            }
            Self::BinarySecurityToken(problem) => {
                let reason = match problem {
                    BinarySecurityTokenProblem::InvalidBase64 => "invalid_base64",
                    BinarySecurityTokenProblem::InvalidNestedBase64 => "invalid_nested_base64",
                };
                json!({"type": "binary_security_token", "reason": reason})
            }
        }
    }
}

impl SigningError {
    fn details(&self) -> Value {
        match self {
            Self::SigningError(message) => message_details("signing", message),
            Self::Xml(source) => diagnostics("signing_xml", std::slice::from_ref(source)),
            Self::InvalidInput(source) => {
                diagnostics("signing_input", std::slice::from_ref(source))
            }
            Self::TooLarge { limit } => too_large(*limit, &self.to_string()),
            Self::Serialize(error) => error.details(),
            Self::Invoice(error) => error.details(),
            Self::Qr(error) => error.details(),
        }
    }
}

fn too_large(limit: crate::invoice::xml::XmlLimit, message: &str) -> Value {
    json!({
        "type": "invoice_too_large",
        "limit": limit.as_str(),
        "max": limit.max(),
        "diagnostics": [{"message": message}],
    })
}

impl ParseError {
    fn details(&self) -> Value {
        match self {
            Self::Qr(error) => error.details(),
            Self::Integrity(finding) => json!({"type": "invoice_integrity", "findings": [finding]}),
            Self::Invoice(error) => error.details(),
            Self::Decimal(error) => decimal_details(error),
            Self::Io { path, source } => {
                json!({"type": "io", "path": path.to_string_lossy(), "diagnostics": [{"message": source.to_string()}]})
            }
            Self::MissingField(field) => json!({"type": "missing_field", "field": field}),
            Self::InvalidValue { field, value } => {
                json!({"type": "invalid_value", "field": field, "value": value})
            }
            Self::XmlParse(message) => message_details("xml_parse", message),
            Self::XPath(message) => message_details("xpath", message),
            Self::SubmissionJson(problem) => {
                let reason = match problem {
                    SubmissionJsonProblem::Malformed => "malformed",
                    SubmissionJsonProblem::InvalidInvoiceEncoding => "invalid_invoice_encoding",
                    SubmissionJsonProblem::UuidMismatch => "uuid_mismatch",
                    SubmissionJsonProblem::InvoiceHashMismatch => "invoice_hash_mismatch",
                };
                json!({"type": "submission_json", "reason": reason})
            }
        }
    }
}

impl CsrError {
    fn details(&self) -> Value {
        match self {
            Self::MissingProperty { path, key } => {
                json!({"type": "missing_property", "path": path.to_string_lossy(), "key": key})
            }
            Self::PropertiesRead { path, source } => {
                json!({"type": "properties_parse", "path": path.to_string_lossy(), "diagnostics": [diagnostic_json(source)]})
            }
            Self::Io { path, source } => {
                json!({"type": "io", "path": path.to_string_lossy(), "diagnostics": [{"message": source.to_string()}]})
            }
            Self::DerEncode { context, source } => {
                json!({"type": "der_encode", "context": context, "diagnostics": [diagnostic_json(source)]})
            }
            Self::Decode(source) => {
                json!({"type": "csr_decode", "diagnostics": [diagnostic_json(source)]})
            }
            Self::AddExtension { which, message } => {
                json!({"type": "csr_extension", "extension": which, "diagnostics": [{"message": message}]})
            }
            Self::InvalidSubject { message } => message_details("invalid_subject", message),
            Self::InvalidSan { message } => message_details("invalid_san", message),
            Self::RequestBuild { message } => message_details("csr_request", message),
            Self::CsrBuild { message } => message_details("csr_build", message),
            Self::KeyDecode { message } => message_details("key_decode", message),
            Self::KeyEncode { message } => message_details("key_encode", message),
            Self::Validation { field, message } => {
                json!({"type": "csr_validation", "field": field, "diagnostics": [{"message": message}]})
            }
            Self::InvalidSignature { message } => message_details("csr_signature", message),
        }
    }
}

impl QrCodeError {
    fn details(&self) -> Value {
        match self {
            Self::ValueTooLong { tag, len } => {
                json!({"type": "qr_value_too_long", "tag": tag, "length": len, "limit": 255})
            }
            Self::EncodedTooLong { len } => {
                json!({"type": "qr_encoded_too_long", "length": len, "limit": 700})
            }
            Self::MissingSellerName => json!({"type": "missing_seller_name"}),
            Self::MissingSellerVat => json!({"type": "missing_seller_vat"}),
            Self::Xml(message) => message_details("qr_xml", message),
            Self::InvalidField(message) => message_details("qr_invalid_field", message),
        }
    }
}

impl ZatcaError {
    fn details(&self) -> Value {
        let mut details = self.base_details();
        // One list of names, for Rust and for the bindings.
        debug_assert_eq!(details["type"], self.code());
        details["type"] = self.code().into();
        details["transient"] = Value::Bool(self.is_transient());
        details["unsent"] = Value::Bool(self.is_unsent());
        details["resend_to_confirm"] = Value::Bool(self.should_resend_to_confirm());
        if let Some(wait) = self.retry_after() {
            details["retry_after_seconds"] = wait.as_secs().into();
        }
        if let Some(outcome) = self.outcome() {
            details["outcome"] = match outcome {
                crate::api::InvoiceOutcome::Accepted => "accepted",
                crate::api::InvoiceOutcome::Rejected => "rejected",
                crate::api::InvoiceOutcome::Duplicate => "duplicate",
                crate::api::InvoiceOutcome::Unknown => "unknown",
            }
            .into();
        }
        details
    }

    fn base_details(&self) -> Value {
        match self {
            Self::Response(response) | Self::ClearanceDisabled(response) => {
                let kind = match self {
                    Self::ClearanceDisabled(_) => "api_clearance_disabled",
                    _ => "api_response",
                };
                let body = crate::api::redacted_text(response.body());
                json!({"type": kind, "http_status": response.http_status(), "body": body, "response": serde_json::from_str::<Value>(&body).ok()})
            }
            Self::ResponseDecode { response, message } => {
                json!({"type": "api_response_decode", "http_status": response.http_status(), "body": crate::api::redacted_text(response.body()), "message": message})
            }
            Self::ResponseEncoding(response) => {
                json!({"type": "api_response_encoding", "http_status": response.http_status()})
            }
            Self::ResponseRead {
                http_status,
                message,
            } => {
                json!({"type": "api_response_read", "http_status": http_status, "message": message})
            }
            Self::ResponseTooLarge { http_status, limit } => {
                json!({"type": "api_response_too_large", "http_status": http_status, "limit": limit})
            }
            Self::CredentialsResponseLost {
                http_status,
                message,
            } => {
                json!({"type": "api_credentials_response_lost", "http_status": http_status, "message": message})
            }
            Self::NotAccepted(response) => {
                let mut body = json!(response);
                crate::api::redact(&mut body);
                json!({"type": "api_not_accepted", "http_status": response.http_status(), "response": body})
            }
            Self::ClearedInvoice {
                http_status,
                problem,
            } => {
                let (reason, field) = match problem {
                    ClearedInvoiceProblem::NotClearance => ("not_clearance", None),
                    ClearedInvoiceProblem::UnreadableResponse => ("unreadable_response", None),
                    ClearedInvoiceProblem::InvalidBase64 => ("invalid_base64", None),
                    ClearedInvoiceProblem::InvalidText => ("invalid_text", None),
                    ClearedInvoiceProblem::InvalidXml => ("invalid_xml", None),
                    ClearedInvoiceProblem::FieldMismatch(field) => {
                        ("field_mismatch", Some(field_name(*field)))
                    }
                    ClearedInvoiceProblem::InvoiceHashMismatch => ("invoice_hash_mismatch", None),
                    ClearedInvoiceProblem::MissingSignature => ("missing_signature", None),
                    ClearedInvoiceProblem::InvalidSignature => ("invalid_signature", None),
                    ClearedInvoiceProblem::UnsupportedSignature => ("unsupported_signature", None),
                    ClearedInvoiceProblem::MissingQrCode => ("missing_qr_code", None),
                    ClearedInvoiceProblem::InvalidQrCode => ("invalid_qr_code", None),
                };
                json!({"type": "api_cleared_invoice", "http_status": http_status, "reason": reason, "field": field, "message": problem.to_string()})
            }
            Self::Unauthorized(response) => {
                json!({"type": "api_unauthorized", "http_status": self.http_status(), "response": {
                    "timestamp": response.timestamp(), "status": response.status(), "error": response.error(), "message": response.message()
                }})
            }
            Self::ServerError(response) => {
                json!({"type": "api_server", "http_status": self.http_status(), "response": {
                    "category": response.category(), "code": response.code(), "message": response.message()
                }})
            }
            Self::ConnectFailed(message) | Self::NetworkError(message) => {
                message_details("network", message)
            }
            Self::InvalidResponse(message) => message_details("invalid_response", message),
            Self::RenewalResponse {
                http_status,
                problem,
            } => {
                let (reason, field) = match problem {
                    RenewalResponseProblem::MalformedBody => ("malformed_body", None),
                    RenewalResponseProblem::InvalidField(field) => ("invalid_field", Some(field)),
                    RenewalResponseProblem::UnexpectedDisposition => {
                        ("unexpected_disposition", None)
                    }
                };
                json!({"type": "api_renewal_response", "http_status": http_status, "reason": reason, "field": field})
            }
            Self::Http(message) => message_details("http", message),
            Self::ClientState(problem) => {
                let reason = match problem {
                    ClientStateProblem::EnvironmentMismatch => "environment_mismatch",
                    ClientStateProblem::EndpointMismatch => "endpoint_mismatch",
                    ClientStateProblem::MissingRequestId => "missing_request_id",
                    ClientStateProblem::InvoiceNotSimplified => "invoice_not_simplified",
                    ClientStateProblem::InvoiceNotStandard => "invoice_not_standard",
                    ClientStateProblem::UnsupportedLanguage => "unsupported_language",
                };
                let mut details = message_details("client_state", &problem.to_string());
                details["reason"] = reason.into();
                details
            }
            Self::ClientConfig(problem) => {
                let reason = match problem {
                    ClientConfigProblem::InvalidTimeout => "invalid_timeout",
                    ClientConfigProblem::InvalidConnectTimeout => "invalid_connect_timeout",
                    ClientConfigProblem::InvalidMaxResponseBytes => "invalid_max_response_bytes",
                    ClientConfigProblem::InvalidEndpoint => "invalid_endpoint",
                    ClientConfigProblem::InsecureEndpoint => "insecure_endpoint",
                    ClientConfigProblem::InvalidProxy => "invalid_proxy",
                    ClientConfigProblem::EndpointVariable => "endpoint_variable",
                    ClientConfigProblem::SandboxOnly => "sandbox_only",
                };
                json!({"type": "client_config", "reason": reason})
            }
        }
    }
}

fn decimal_details(error: &crate::DecimalError) -> Value {
    match error {
        crate::DecimalError::InvalidSyntax => json!({"type": "invalid_decimal"}),
        crate::DecimalError::OutOfRange => json!({"type": "decimal_out_of_range"}),
    }
}

fn diagnostics(kind: &str, values: &[Diagnostic]) -> Value {
    json!({"type": kind, "diagnostics": values.iter().map(diagnostic_json).collect::<Vec<_>>()})
}

fn message_details(kind: &str, message: &str) -> Value {
    json!({"type": kind, "diagnostics": [{"message": message}]})
}

fn diagnostic_json(diagnostic: &Diagnostic) -> Value {
    let severity = diagnostic.severity().map(|severity| match severity {
        DiagnosticSeverity::Warning => "warning",
        DiagnosticSeverity::Error => "error",
        DiagnosticSeverity::Fatal => "fatal",
    });
    json!({"message": diagnostic.message(), "file": diagnostic.file(), "line": diagnostic.line(), "column": diagnostic.column(), "severity": severity})
}

fn field_name(value: InvoiceField) -> &'static str {
    match value {
        InvoiceField::Id => "id",
        InvoiceField::Uuid => "uuid",
        InvoiceField::IssueDateTime => "issue_date_time",
        InvoiceField::Currency => "currency",
        InvoiceField::PreviousInvoiceHash => "previous_invoice_hash",
        InvoiceField::InvoiceCounter => "invoice_counter",
        InvoiceField::Seller => "seller",
        InvoiceField::Buyer => "buyer",
        InvoiceField::LineItems => "line_items",
        InvoiceField::PaymentMeansCode => "payment_means_code",
        InvoiceField::PaymentInstruction => "payment_instruction",
        InvoiceField::PaymentAccount => "payment_account",
        InvoiceField::Note => "note",
        InvoiceField::OriginalInvoiceId => "original_invoice_id",
        InvoiceField::PurchaseOrderId => "purchase_order_id",
        InvoiceField::ContractId => "contract_id",
        InvoiceField::SellerIdentifier => "seller_identifier",
        InvoiceField::BuyerIdentifier => "buyer_identifier",
        InvoiceField::VatCategory => "vat_category",
        InvoiceField::TaxExemption => "tax_exemption",
        InvoiceField::VatBreakdownRate => "vat_breakdown_rate",
        InvoiceField::VatBreakdownTaxableAmount => "vat_breakdown_taxable_amount",
        InvoiceField::VatBreakdownTaxAmount => "vat_breakdown_tax_amount",
        InvoiceField::TaxCurrencyAmount => "tax_currency_amount",
        InvoiceField::PrepaidAmount => "prepaid_amount",
        InvoiceField::PayableRoundingAmount => "payable_rounding_amount",
        InvoiceField::LineItemDocumentReferenceId => "line_item_document_reference_id",
        InvoiceField::LineItemId => "line_item_id",
        InvoiceField::LineItemDescription => "line_item_description",
        InvoiceField::LineItemSellerIdentifier => "line_item_seller_identifier",
        InvoiceField::LineItemBuyerIdentifier => "line_item_buyer_identifier",
        InvoiceField::LineItemStandardIdentifier => "line_item_standard_identifier",
        InvoiceField::LineItemUnitCode => "line_item_unit_code",
        InvoiceField::LineItemQuantity => "line_item_quantity",
        InvoiceField::LineItemUnitPrice => "line_item_unit_price",
        InvoiceField::LineItemGrossPrice => "line_item_gross_price",
        InvoiceField::LineItemPriceDiscount => "line_item_price_discount",
        InvoiceField::LineItemPriceBaseQuantity => "line_item_price_base_quantity",
        InvoiceField::LineItemPriceBaseQuantityUnitCode => {
            "line_item_price_base_quantity_unit_code"
        }
        InvoiceField::LineItemAllowance => "line_item_allowance",
        InvoiceField::LineItemCharge => "line_item_charge",
        InvoiceField::LineItemTotalAmount => "line_item_total_amount",
        InvoiceField::LineItemVatRate => "line_item_vat_rate",
        InvoiceField::LineItemVatAmount => "line_item_vat_amount",
        InvoiceField::LineItemGrossAmount => "line_item_gross_amount",
        InvoiceField::InvoiceLevelDiscount => "invoice_level_discount",
        InvoiceField::InvoiceLevelCharge => "invoice_level_charge",
    }
}

fn validation_kind_name(value: ValidationKind) -> &'static str {
    match value {
        ValidationKind::Missing => "missing",
        ValidationKind::Empty => "empty",
        ValidationKind::InvalidFormat => "invalid_format",
        ValidationKind::OutOfRange => "out_of_range",
        ValidationKind::Mismatch => "mismatch",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invoice::validation::{
        Severity, ValidationFinding, ValidationLayer, ValidationLocation, ZatcaFailureKind,
        ZatcaFinding, ZatcaRuleSource, ZatcaStage, ZatcaStageReport, ZatcaStageStatus,
        ZatcaValidationError, ZatcaValidationReport,
    };

    #[test]
    fn zatca_execution_details_preserve_partial_stage_evidence_and_locations() {
        let location = ValidationLocation::XPath("/*[local-name()='Invoice'][1]".to_owned());
        let stages = vec![
            ZatcaStageReport {
                stage: ZatcaStage::Cen,
                status: ZatcaStageStatus::Completed,
                provenance: Some(ZatcaRuleSource {
                    stylesheet: "CEN-EN16931-UBL.xsl".to_owned(),
                    sha256: "pinned-cen-digest".to_owned(),
                }),
                evaluated_assertions: vec!["cen:001:BR-01".to_owned()],
                findings: Vec::new(),
            },
            ZatcaStageReport {
                stage: ZatcaStage::Ksa,
                status: ZatcaStageStatus::EvaluationFailed,
                provenance: None,
                evaluated_assertions: vec!["ksa:001:BR-KSA-F-01".to_owned()],
                findings: vec![ZatcaFinding {
                    assertion_site: Some("ksa:001:BR-KSA-F-01".to_owned()),
                    finding: ValidationFinding {
                        layer: ValidationLayer::BusinessRules,
                        code: "BR-KSA-F-01".to_owned(),
                        severity: Severity::Warning,
                        message: "earlier finding".to_owned(),
                        location: Some(location.clone()),
                    },
                }],
            },
        ];
        let report = ZatcaValidationReport {
            schema_version: 1,
            profile: "zatca-sdk-238-R3.4.8".to_owned(),
            evaluated_at: chrono::DateTime::parse_from_rfc3339("2026-09-23T12:00:00+03:00")
                .unwrap(),
            stages,
        };
        let message = "خطأ\u{0}\n\"invalid numeric operand\"";
        let error = Error::from(ZatcaValidationError {
            kind: ZatcaFailureKind::RuleEvaluation,
            stage: Some(ZatcaStage::Ksa),
            assertion_site: Some("ksa:017:BR-KSA-80".to_owned()),
            location: Some(location.clone()),
            message: message.to_owned(),
            report: Box::new(report.clone()),
        });
        let details: Value = serde_json::from_str(&error.details_json()).unwrap();
        assert_eq!(details["type"], "zatca_validation_execution");
        assert_eq!(details["kind"], "rule_evaluation");
        assert_eq!(details["stage"], "ksa");
        assert_eq!(details["assertion_site"], "ksa:017:BR-KSA-80");
        assert_eq!(details["location"], json!(location));
        assert_eq!(details["diagnostics"], json!([{ "message": message }]));
        let restored: ZatcaValidationReport =
            serde_json::from_value(details["report"].clone()).unwrap();
        assert_eq!(restored, report);
        assert!(!restored.is_complete());
        assert_eq!(restored.validation_report().issues.len(), 1);
    }

    #[test]
    fn zatca_execution_details_preserve_absent_stage_and_assertion_metadata() {
        let error = Error::from(ZatcaValidationError {
            kind: ZatcaFailureKind::InvalidXml,
            stage: None,
            assertion_site: None,
            location: None,
            message: "malformed XML".to_owned(),
            report: Box::new(ZatcaValidationReport {
                schema_version: 1,
                profile: "zatca-sdk-238-R3.4.8".to_owned(),
                evaluated_at: chrono::DateTime::parse_from_rfc3339("2026-09-23T12:00:00+03:00")
                    .unwrap(),
                stages: Vec::new(),
            }),
        });
        let details: Value = serde_json::from_str(&error.details_json()).unwrap();
        assert_eq!(details["type"], "zatca_validation_execution");
        assert_eq!(details["kind"], "invalid_xml");
        assert!(details["stage"].is_null());
        assert!(details["assertion_site"].is_null());
        assert!(details["location"].is_null());
        assert_eq!(details["report"]["stages"], json!([]));
    }
}
