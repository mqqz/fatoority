//! Strict local validation of a signed invoice before it is issued.
use super::{
    Severity, ValidationFinding, ValidationLayer, ValidationLocation, Validator, ZatcaFinding,
    ZatcaValidationError, ZatcaValidationOptions, ZatcaValidationReport,
};
use crate::invoice::{ChainPosition, SignedInvoice};
use chrono::{DateTime, FixedOffset};

/// A signed invoice that passed [`Validator::validate_for_issuance`].
///
/// Holds the invoice, whose [`xml`](SignedInvoice::xml) is exactly the text that was
/// checked, and the evidence. Only a completed run creates one: it cannot be built from a
/// report, and it cannot be deserialized.
///
/// It says that the local checks passed at [`evaluated_at`](ZatcaValidationReport::evaluated_at).
/// It does not say that ZATCA accepted, cleared or received the invoice, that the certificate
/// is trusted or not revoked, or that no other invoice took the same chain position.
///
/// A report is not enough to get one:
/// ```compile_fail
/// use fatoora_core::invoice::validation::LocallyValidatedInvoice;
/// fn restore(json: &str) -> LocallyValidatedInvoice {
///     serde_json::from_str(json).unwrap()
/// }
/// ```
#[derive(Clone, PartialEq)]
pub struct LocallyValidatedInvoice {
    invoice: SignedInvoice,
    report: ZatcaValidationReport,
    additional_findings: Vec<ZatcaFinding>,
}

// The invoice itself stays out of logs.
impl std::fmt::Debug for LocallyValidatedInvoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocallyValidatedInvoice")
            .field("uuid", self.invoice.uuid())
            .field("invoice_hash", self.invoice.invoice_hash())
            .field("profile", &self.report.profile)
            .field("evaluated_at", &self.report.evaluated_at)
            .field("warnings", &self.warnings().count())
            .finish_non_exhaustive()
    }
}

impl LocallyValidatedInvoice {
    /// The invoice that was checked, to send to ZATCA.
    pub fn invoice(&self) -> &SignedInvoice {
        &self.invoice
    }

    /// Take the invoice and drop the evidence.
    pub fn into_invoice(self) -> SignedInvoice {
        self.invoice
    }

    /// The report of [`Validator::validate_zatca`], with the profile, the evaluation time and
    /// the coverage of each stage.
    ///
    /// It is always valid, and does not cover the checks that this profile does not have. Their
    /// warnings, about the counter and the certificate, are only in
    /// [`warnings`](Self::warnings): if you store the report as evidence, store those too.
    pub fn report(&self) -> &ZatcaValidationReport {
        &self.report
    }

    /// Every warning: those of the report, then those of the additional checks.
    ///
    /// The additional checks have the layers [`ValidationLayer::InvoiceCounter`] and
    /// [`ValidationLayer::Certificate`]. One that has no warning passed.
    pub fn warnings(&self) -> impl Iterator<Item = &ZatcaFinding> {
        // Errors never get here, so every finding is a warning.
        all_findings(&self.report, &self.additional_findings)
    }
}

/// Why a signed invoice did not pass [`Validator::validate_for_issuance`].
///
/// `Debug` lists the code, severity and location of each finding, and where validation stopped
/// if it did. It leaves out the messages, which can quote the invoice, and the coverage of the
/// report. `Display` has the message of the error; read the others from
/// [`findings`](Self::findings) and [`report`](Self::report).
#[derive(thiserror::Error)]
#[non_exhaustive]
pub enum IssuanceValidationError {
    /// The checks ran and at least one of them found an error.
    #[error("{}", summary(report, additional_findings))]
    Invalid {
        /// The report of [`Validator::validate_zatca`]. It can be valid, if only an additional
        /// check found an error.
        report: Box<ZatcaValidationReport>,
        /// Findings of the checks that the report does not cover, including warnings. Their
        /// layer is [`ValidationLayer::InvoiceCounter`] or [`ValidationLayer::Certificate`].
        additional_findings: Vec<ZatcaFinding>,
    },
    /// Validation stopped before every stage was complete, so nothing is established.
    #[error("{0}")]
    Execution(#[from] ZatcaValidationError),
}

// Manual impl: the report lists more than a hundred assertions, and `?` in `main` prints this.
impl std::fmt::Debug for IssuanceValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut output = match self {
            Self::Invalid { .. } => f.debug_struct("Invalid"),
            Self::Execution(error) => {
                let mut output = f.debug_struct("Execution");
                output
                    .field("kind", &error.kind)
                    .field("stage", &error.stage)
                    .field("assertion_site", &error.assertion_site)
                    .field("location", &error.location.as_ref().map(BriefLocation));
                output
            }
        };
        let findings: Vec<_> = self.findings().map(Brief).collect();
        output.field("findings", &findings).finish_non_exhaustive()
    }
}

/// A finding without its message.
struct Brief<'a>(&'a ZatcaFinding);

impl std::fmt::Debug for Brief<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let severity = match self.0.severity() {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{} ({severity})", self.0.code())?;
        self.0.location().map_or(Ok(()), |location| {
            write!(f, " at {:?}", BriefLocation(location))
        })
    }
}

/// A location without the namespaces of its XPath.
struct BriefLocation<'a>(&'a ValidationLocation);

impl std::fmt::Debug for BriefLocation<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            ValidationLocation::Field(name) => f.write_str(name),
            ValidationLocation::XPath(path) => {
                // `/*[local-name()='Invoice' and namespace-uri()='urn:...'][1]` as `/Invoice[1]`.
                let mut steps = path.split("/*[local-name()='");
                f.write_str(steps.next().unwrap_or_default())?;
                for step in steps {
                    match step.split_once("' and ").zip(step.split_once("'][")) {
                        Some(((name, _), (_, index))) => write!(f, "/{name}[{index}")?,
                        None => write!(f, "/{step}")?,
                    }
                }
                Ok(())
            }
            ValidationLocation::Xml { line, column } => {
                write!(f, "line {line}")?;
                column.map_or(Ok(()), |column| write!(f, ", column {column}"))
            }
        }
    }
}

impl IssuanceValidationError {
    /// The report of [`Validator::validate_zatca`]; a partial one if validation stopped.
    pub fn report(&self) -> &ZatcaValidationReport {
        match self {
            Self::Invalid { report, .. } => report,
            Self::Execution(error) => &error.report,
        }
    }

    /// Every finding, errors and warnings: those of the report, then those of the additional
    /// checks.
    pub fn findings(&self) -> impl Iterator<Item = &ZatcaFinding> {
        let additional: &[ZatcaFinding] = match self {
            Self::Invalid {
                additional_findings,
                ..
            } => additional_findings,
            Self::Execution(_) => &[],
        };
        all_findings(self.report(), additional)
    }

    /// Shared classification used by bindings.
    pub fn kind(&self) -> crate::ErrorKind {
        match self {
            Self::Invalid { .. } => crate::ErrorKind::Validation,
            Self::Execution(error) => error.kind(),
        }
    }
}

fn all_findings<'a>(
    report: &'a ZatcaValidationReport,
    additional: &'a [ZatcaFinding],
) -> impl Iterator<Item = &'a ZatcaFinding> {
    report
        .stages
        .iter()
        .flat_map(|stage| &stage.findings)
        .chain(additional)
}

fn is_error(finding: &&ZatcaFinding) -> bool {
    finding.severity() == Severity::Error
}

fn summary(report: &ZatcaValidationReport, additional: &[ZatcaFinding]) -> String {
    let mut codes: Vec<&str> = Vec::new();
    for finding in all_findings(report, additional).filter(is_error) {
        if !codes.contains(&finding.code()) {
            codes.push(finding.code());
        }
    }
    if codes.is_empty() {
        return "local validation is incomplete".to_owned();
    }
    format!("local validation found errors: {}", codes.join(", "))
}

/// Implementation of [`Validator::validate_for_issuance`].
pub(super) fn validate(
    validator: &Validator,
    invoice: &SignedInvoice,
    position: &ChainPosition,
    evaluated_at: DateTime<FixedOffset>,
) -> Result<LocallyValidatedInvoice, IssuanceValidationError> {
    let options = ZatcaValidationOptions {
        evaluated_at: Some(super::zatca::riyadh_time(evaluated_at)),
        previous_invoice_hash: Some(position.previous_invoice_hash().clone()),
    };
    let report = validator.validate_zatca(invoice.xml(), &options)?;
    let mut additional = Vec::new();
    check_counter(invoice, position, &mut additional);
    check_certificate(invoice, evaluated_at, &mut additional);
    conclude(invoice, report, additional)
}

/// The only place that creates a [`LocallyValidatedInvoice`].
fn conclude(
    invoice: &SignedInvoice,
    report: ZatcaValidationReport,
    additional_findings: Vec<ZatcaFinding>,
) -> Result<LocallyValidatedInvoice, IssuanceValidationError> {
    if !report.is_valid() || additional_findings.iter().any(|f| is_error(&f)) {
        return Err(IssuanceValidationError::Invalid {
            report: Box::new(report),
            additional_findings,
        });
    }
    Ok(LocallyValidatedInvoice {
        invoice: invoice.clone(),
        report,
        additional_findings,
    })
}

/// The profile compares the previous hash itself, but knows nothing about the counter.
fn check_counter(
    invoice: &SignedInvoice,
    position: &ChainPosition,
    findings: &mut Vec<ZatcaFinding>,
) {
    let counter = invoice.data().invoice_counter();
    if !position.mismatches(Some(counter), None).is_empty() {
        findings.push(finding(
            ValidationLayer::InvoiceCounter,
            "ICV_MISMATCH",
            Severity::Error,
            format!(
                "Invoice counter is {counter}, but the chain position is {}",
                position.invoice_counter()
            ),
            Some("invoice_counter"),
        ));
    }
}

/// What the signing certificate states against the invoice and the evaluation time. That it
/// holds the signing key was established when the invoice was signed or parsed.
/// Sources: docs/development/issuance-evidence.md.
fn check_certificate(
    invoice: &SignedInvoice,
    evaluated_at: DateTime<FixedOffset>,
    findings: &mut Vec<ZatcaFinding>,
) {
    let certificate = invoice.certificate();
    let data = invoice.data();
    let mut push = |code, severity, message, field| {
        findings.push(finding(
            ValidationLayer::Certificate,
            code,
            severity,
            message,
            field,
        ));
    };

    // The buyer issues a self-billed invoice, with its own certificate.
    let (party, vat_number) = if data.is_self_billed() {
        ("buyer", data.buyer().and_then(|buyer| buyer.vat_id()))
    } else {
        ("seller", data.seller().vat_id())
    };
    match certificate.vat_number() {
        None => push(
            "CERTIFICATE_VAT_UNKNOWN",
            Severity::Warning,
            format!(
                "The signing certificate has no readable VAT number to compare with the {party}'s"
            ),
            Some(party),
        ),
        stated if stated != vat_number => push(
            "CERTIFICATE_VAT_MISMATCH",
            Severity::Error,
            format!("The {party}'s VAT number is not the one in the signing certificate"),
            Some(party),
        ),
        _ => {}
    }

    let (kind, permitted) = if data.invoice_type().is_simplified() {
        ("simplified", certificate.permits_simplified_invoices())
    } else {
        ("standard", certificate.permits_standard_invoices())
    };
    if certificate.invoice_types().is_none() {
        push(
            "CERTIFICATE_INVOICE_TYPES_UNKNOWN",
            Severity::Warning,
            "The signing certificate has no readable invoice types".to_owned(),
            None,
        );
    } else if !permitted {
        push(
            "CERTIFICATE_INVOICE_TYPE_MISMATCH",
            Severity::Error,
            format!("The signing certificate does not permit {kind} invoices"),
            None,
        );
    }

    if !certificate.is_within_validity_period(evaluated_at) {
        let (code, reason, limit) = if evaluated_at < certificate.not_before() {
            (
                "CERTIFICATE_NOT_YET_VALID",
                "is not valid before",
                certificate.not_before(),
            )
        } else {
            ("CERTIFICATE_EXPIRED", "expired at", certificate.not_after())
        };
        push(
            code,
            Severity::Error,
            format!("The signing certificate {reason} {}", limit.to_rfc3339()),
            None,
        );
    }
}

fn finding(
    layer: ValidationLayer,
    code: &str,
    severity: Severity,
    message: String,
    field: Option<&str>,
) -> ZatcaFinding {
    ZatcaFinding {
        assertion_site: None,
        finding: ValidationFinding {
            layer,
            code: code.to_owned(),
            severity,
            message,
            location: field.map(|field| ValidationLocation::Field(field.to_owned())),
        },
    }
}

#[cfg(test)]
#[path = "issuance_tests.rs"]
mod tests;
