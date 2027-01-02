//! UBL schema checks, local ZATCA profile reports and pre-issuance validation.
//!
//! XSD checks do not run builder field checks, business rules, or signature
//! verification. Signed imports separately check local signature and QR integrity.
pub(crate) mod integrity;
mod integrity_xml;
#[cfg(test)]
mod integrity_xml_tests;
mod issuance;
mod report;
mod schemas;
mod zatca;
mod zatca_report;
#[cfg(test)]
mod zatca_tests;
pub use issuance::{
    IssuanceOutcome, IssuanceReport, IssuanceValidationError, LocallyValidatedInvoice,
};
pub use zatca_report::{
    ZatcaFailureKind, ZatcaFinding, ZatcaRuleSource, ZatcaStage, ZatcaStageReport,
    ZatcaStageStatus, ZatcaValidationError, ZatcaValidationOptions, ZatcaValidationReport,
};
mod business_rules;
pub use report::{
    Severity, ValidationFinding, ValidationLayer, ValidationLocation, ValidationReport,
};
use thiserror::Error;

/// Result of XSD validation: `Ok(())` when the document conforms to the UBL schema.
pub type ValidationResult = Result<(), XmlValidationError>;

/// Errors emitted during XML schema validation.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum XmlValidationError {
    /// An XSD path could not be used. Schemas are embedded, so current validators do not produce
    /// this variant.
    #[error("invalid XSD path: {path}")]
    InvalidXsdPath {
        /// The rejected path.
        path: String,
    },
    /// The embedded UBL schemas failed to compile.
    #[error("schema parser error")]
    SchemaParse {
        /// Schema compiler diagnostics.
        errors: Vec<crate::Diagnostic>,
    },
    /// The input is not well-formed or supported XML.
    #[error("XML parse error: {message}")]
    XmlParse {
        /// Parser error description.
        message: String,
    },
    /// The document does not conform to the UBL invoice schema.
    #[error("schema validation error")]
    SchemaValidation {
        /// Schema diagnostics, including a truncation notice if a reporting limit was reached.
        errors: Vec<crate::Diagnostic>,
    },
}

impl XmlValidationError {
    /// Shared classification used by bindings.
    pub fn kind(&self) -> crate::ErrorKind {
        match self {
            Self::InvalidXsdPath { .. } => crate::ErrorKind::InvalidInput,
            Self::SchemaParse { .. } => crate::ErrorKind::Parse,
            Self::XmlParse { .. } => crate::ErrorKind::Xml,
            Self::SchemaValidation { .. } => crate::ErrorKind::Validation,
        }
    }
}

/// Entry point for local invoice validation.
///
/// The crate embeds the UBL schemas and a pinned ZATCA rule set. Validation runs offline
/// and is independent of the API client's environment. Construct a reusable, `Copy` validator
/// with [`Validator::new`] or [`Validator::default`].
///
/// Each thread prepares its own schemas on first use. To reduce first-request latency,
/// validate a small invoice on each worker thread during startup.
///
/// Use [`validate_for_issuance`](Self::validate_for_issuance) before submission. When using
/// a reporting method, inspect the returned findings even if the call succeeds.
///
/// | Method | Use | `Ok` means |
/// | --- | --- | --- |
/// | [`validate_for_issuance`](Self::validate_for_issuance) | Pre-issuance checks | All applicable stages completed and no profile, chain or certificate check reported an error |
/// | [`validate_zatca`](Self::validate_zatca) | Local ZATCA profile (XSD, CEN, KSA, signature, QR, PIH) | Inspect [`is_valid`](ZatcaValidationReport::is_valid) |
/// | [`validate_xml_report`](Self::validate_xml_report) | UBL XSD only, as a [`ValidationReport`] | Inspect [`has_errors`](ValidationReport::has_errors) |
/// | [`validate_xml`](Self::validate_xml) | UBL XSD only | The XML conforms to the schema |
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions};
///
/// let xml = include_str!("../../tests/fixtures/sdk-parity/cases/standard-invoice/input.xml");
/// let validator = Validator::new();
/// validator.validate_xml(xml)?;
///
/// let options = ZatcaValidationOptions {
///     evaluated_at: Some("2026-09-23T12:00:00+03:00".parse()?),
///     previous_invoice_hash: Some("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==".parse()?),
/// };
/// let report = validator.validate_zatca(xml, &options)?;
/// assert!(report.is_valid());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Validator {
    _private: (),
}

impl Validator {
    /// Create a validator using the bundled UBL XSD and ZATCA rule set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate an XML invoice string against the UBL schema only.
    ///
    /// Success establishes XSD conformance, not business-rule compliance or
    /// signature authenticity. See [`Validator::validate_xml_report`] for
    /// explicit coverage and [`Validator::validate_zatca`] for the full rule set.
    ///
    /// Validation stops at 1,000 errors or 8 MiB of messages. The final diagnostic indicates truncation.
    ///
    /// # Errors
    /// Returns [`XmlValidationError`] if the XML is invalid or validation fails.
    pub fn validate_xml(&self, xml: &str) -> ValidationResult {
        schemas::validate(xml)
    }

    /// Check the bundled UBL XSD and return findings with explicit layer coverage.
    ///
    /// Schema violations return `Ok(report)` with error findings. Only the XSD
    /// layer is marked checked, even when the input contains a signature. Source
    /// locations are included only when supplied by the backend. Fatal
    /// diagnostics are errors. The check stops after 1,000 errors, or 8 MiB of
    /// messages, and its last finding says so.
    ///
    /// # Errors
    /// Returns [`XmlValidationError`] when the schema cannot be loaded or parsed,
    /// or the input is not parseable XML. In those cases XSD validation did not
    /// complete.
    pub fn validate_xml_report(&self, xml: &str) -> Result<ValidationReport, XmlValidationError> {
        schema_validation_report(self.validate_xml(xml))
    }

    /// Validate raw XML against the pinned ZATCA SDK profile using local checks.
    ///
    /// Schema and business-rule rejections return a report. Warnings remain
    /// visible. Malformed input, resource exhaustion, or an interrupted
    /// evaluation return an error carrying the partial report.
    /// `report.is_valid()` requires every applicable stage to complete without
    /// errors; an empty finding list alone never establishes success.
    ///
    /// Set `evaluated_at` for reproducible results. Native builds default to a single clock
    /// reading. WASM requires an explicit time. As in
    /// [`validate_for_issuance`](Self::validate_for_issuance), unzoned dates and times use
    /// Riyadh time. ZATCA's SDK uses the host time zone.
    ///
    /// Omitting `previous_invoice_hash` leaves the chain stage in `context_required` and
    /// the report incomplete. The profile skips signature and QR stages for standard
    /// invoices. Local signature verification checks content and key integrity. It cannot
    /// establish issuer trust, revocation status, invoice history or remote acceptance.
    ///
    /// # Errors
    /// Returns [`ZatcaValidationError`] with completed and partial stage findings.
    pub fn validate_zatca(
        &self,
        xml: &str,
        options: &ZatcaValidationOptions,
    ) -> Result<ZatcaValidationReport, ZatcaValidationError> {
        zatca::validate_zatca(self, xml, options)
    }

    /// Validate a signed invoice against the expected chain position before issuance.
    ///
    /// Success requires a valid [`validate_zatca`](Self::validate_zatca) report and a matching
    /// invoice counter. The profile already compares the previous hash from `position`.
    /// Signed invoice creation and import establish signature, hash and QR consistency
    /// even for standard invoices, where the profile skips signature and QR verification.
    ///
    /// The signing certificate must be valid at `evaluated_at`. Its VAT number must match
    /// the seller's (the buyer's for self-billing) and it must permit the invoice type.
    /// Missing or unreadable VAT and invoice-type fields produce warnings. A known mismatch
    /// is an error. Local checks cannot establish issuer trust, revocation or ZATCA acceptance.
    ///
    /// Use [`Timestamp::now()`](crate::Timestamp::now) for immediate issuance or supply a fixed
    /// instant to reproduce a run. Dates and times without a zone use Riyadh time.
    ///
    /// The input remains usable on failure. Success returns a copy of the
    /// [`SignedInvoice`](crate::invoice::SignedInvoice) with its [`report`](LocallyValidatedInvoice::report).
    /// Store the [`IssuanceReport`] on either path to retain the overall [outcome](IssuanceOutcome)
    /// and findings. The [`profile_report`](IssuanceReport::profile_report) alone excludes
    /// the counter and certificate checks.
    ///
    /// # Errors
    /// Returns [`IssuanceValidationError::Invalid`] with all findings if a check found an
    /// error, and [`IssuanceValidationError::Execution`] if validation could not be completed.
    ///
    /// # Examples
    /// ```rust,no_run
    /// use fatoora_core::Timestamp;
    /// use fatoora_core::invoice::validation::{IssuanceValidationError, Validator};
    /// use fatoora_core::invoice::{ChainPosition, SignedInvoice};
    ///
    /// # fn run(signed: SignedInvoice, position: ChainPosition) -> Result<(), IssuanceValidationError> {
    /// match Validator::new().validate_for_issuance(&signed, &position, Timestamp::now()) {
    ///     Ok(validated) => {
    ///         for warning in validated.warnings() {
    ///             println!("{}: {}", warning.code(), warning.message());
    ///         }
    ///         // Store validated.invoice().xml() and validated.report(), then send
    ///         // validated.invoice().
    ///     }
    ///     Err(error) => {
    ///         // error.report() has the same shape, with the outcome `rejected` or `incomplete`.
    ///         for finding in error.findings() {
    ///             println!("{}: {}", finding.code(), finding.message());
    ///         }
    ///         return Err(error);
    ///     }
    /// }
    /// # Ok(()) }
    /// ```
    pub fn validate_for_issuance(
        &self,
        invoice: &crate::invoice::SignedInvoice,
        position: &crate::invoice::ChainPosition,
        evaluated_at: crate::Timestamp,
    ) -> Result<LocallyValidatedInvoice, IssuanceValidationError> {
        issuance::validate(self, invoice, position, evaluated_at)
    }
}

fn schema_validation_report(
    result: ValidationResult,
) -> Result<ValidationReport, XmlValidationError> {
    let issues = match result {
        Ok(()) => Vec::new(),
        Err(XmlValidationError::SchemaValidation { errors }) => {
            let mut findings: Vec<_> = errors
                .into_iter()
                .map(|diagnostic| ValidationFinding {
                    layer: ValidationLayer::Xsd,
                    code: "XSD_INVALID".to_owned(),
                    severity: match diagnostic.severity() {
                        Some(crate::DiagnosticSeverity::Warning) => Severity::Warning,
                        _ => Severity::Error,
                    },
                    message: diagnostic.message().to_owned(),
                    location: diagnostic.line().map(|line| ValidationLocation::Xml {
                        line,
                        column: diagnostic.column(),
                    }),
                })
                .collect();
            // A backend failure must remain a failure even if it supplies no
            // diagnostics, or only warning diagnostics.
            if !findings
                .iter()
                .any(|finding| finding.severity == Severity::Error)
            {
                findings.push(ValidationFinding {
                    layer: ValidationLayer::Xsd,
                    code: "XSD_INVALID".to_owned(),
                    severity: Severity::Error,
                    message: "XML failed schema validation".to_owned(),
                    location: None,
                });
            }
            findings
        }
        Err(error) => return Err(error),
    };
    Ok(ValidationReport {
        layers_checked: vec![ValidationLayer::Xsd],
        issues,
    })
}

/// QR money shares the bounded XML-decimal domain. Scale remains a separate rule.
pub(crate) fn check_qr_decimal(value: &str) -> Result<(), String> {
    business_rules::decimal_equal(value, value)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod schema_report_tests {
    use super::*;

    #[test]
    fn failure_without_diagnostics_still_reports_an_error() {
        let report = schema_validation_report(Err(XmlValidationError::SchemaValidation {
            errors: Vec::new(),
        }))
        .unwrap();
        assert!(report.has_errors());
        assert_eq!(report.layers_checked, [ValidationLayer::Xsd]);
        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].code, "XSD_INVALID");
        assert_eq!(report.issues[0].location, None);
    }

    #[test]
    fn schema_report_preserves_backend_source_coordinates() {
        for column in [0, 7] {
            let error = xsd_schema::validation::error(
                "cvc-type.3.1.3",
                "invalid decimal",
                Some(xsd_schema::parser::location::SourceLocation {
                    base_uri: "invoice.xml".into(),
                    line: 12,
                    column,
                }),
            )
            .with_path("/Invoice/Quantity");
            let diagnostic = crate::Diagnostic::from_schema(error);
            let message = diagnostic.message().to_owned();
            let report = schema_validation_report(Err(XmlValidationError::SchemaValidation {
                errors: vec![diagnostic],
            }))
            .unwrap();
            assert_eq!(report.issues.len(), 1);
            assert!(report.has_errors());
            assert_eq!(report.issues[0].message, message);
            assert_eq!(
                report.issues[0].location,
                Some(ValidationLocation::Xml {
                    line: 12,
                    column: (column > 0).then_some(column as u32),
                })
            );
        }
    }

    #[test]
    fn incomplete_validation_remains_an_error_instead_of_a_report() {
        for (error, kind) in [
            (
                XmlValidationError::InvalidXsdPath {
                    path: "missing.xsd".into(),
                },
                crate::ErrorKind::InvalidInput,
            ),
            (
                XmlValidationError::SchemaParse {
                    errors: vec![crate::Diagnostic::new("bad schema")],
                },
                crate::ErrorKind::Parse,
            ),
            (
                XmlValidationError::XmlParse {
                    message: "bad XML".into(),
                },
                crate::ErrorKind::Xml,
            ),
        ] {
            let original = error.to_string();
            let returned = schema_validation_report(Err(error)).unwrap_err();
            assert_eq!(returned.kind(), kind);
            assert_eq!(returned.to_string(), original);
        }
        assert_eq!(
            XmlValidationError::SchemaValidation { errors: vec![] }.kind(),
            crate::ErrorKind::Validation
        );
        assert!(matches!(
            Validator::new().validate_xml_report("<Invoice"),
            Err(XmlValidationError::XmlParse { .. })
        ));
    }
}
