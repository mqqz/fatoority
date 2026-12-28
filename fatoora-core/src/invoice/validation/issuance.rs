//! Strict local validation of a signed invoice before it is issued.
use super::{
    Severity, ValidationFinding, ValidationLayer, ValidationLocation, Validator, ZatcaFinding,
    ZatcaValidationError, ZatcaValidationOptions, ZatcaValidationReport,
};
use crate::invoice::{ChainPosition, SignedInvoice};
use chrono::{DateTime, FixedOffset};

/// How a run of [`Validator::validate_for_issuance`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IssuanceOutcome {
    /// Every check completed and none found an error. Only this outcome gives a
    /// [`LocallyValidatedInvoice`].
    Passed,
    /// The checks ran and at least one found an error.
    Rejected,
    /// Validation stopped before every check was complete, so nothing is established: the
    /// invoice is neither passed nor rejected.
    Incomplete,
}

/// Everything one run of [`Validator::validate_for_issuance`] established, whether it passed
/// or not.
///
/// This is the record to store: [`outcome`](Self::outcome) is the verdict on the whole run, and
/// the findings include those of the counter and certificate checks, which the
/// [profile report](Self::profile_report) alone does not have. It serializes as JSON and is not
/// read back, so a stored report never stands in for a run.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct IssuanceReport {
    schema_version: u32,
    outcome: IssuanceOutcome,
    profile_report: ZatcaValidationReport,
    additional_findings: Vec<ZatcaFinding>,
}

impl IssuanceReport {
    fn new(
        outcome: IssuanceOutcome,
        profile_report: ZatcaValidationReport,
        additional_findings: Vec<ZatcaFinding>,
    ) -> Self {
        Self {
            schema_version: 1,
            outcome,
            profile_report,
            additional_findings,
        }
    }

    /// The verdict on the whole run.
    pub fn outcome(&self) -> IssuanceOutcome {
        self.outcome
    }

    /// The report of [`Validator::validate_zatca`] alone, with the profile, the evaluation time
    /// and the coverage of each stage; a partial one if the run is
    /// [incomplete](IssuanceOutcome::Incomplete).
    ///
    /// It is not the verdict: it can be valid in a rejected run, when only the counter or the
    /// certificate is wrong.
    pub fn profile_report(&self) -> &ZatcaValidationReport {
        &self.profile_report
    }

    /// Findings of the checks that the profile does not have, errors and warnings. Their layer
    /// is [`ValidationLayer::InvoiceCounter`] or [`ValidationLayer::Certificate`]. A check
    /// without a finding passed, unless the run is incomplete.
    pub fn additional_findings(&self) -> &[ZatcaFinding] {
        &self.additional_findings
    }

    /// Every finding, errors and warnings: those of the profile report, then the additional ones.
    pub fn findings(&self) -> impl Iterator<Item = &ZatcaFinding> {
        self.profile_report
            .stages
            .iter()
            .flat_map(|stage| &stage.findings)
            .chain(&self.additional_findings)
    }
}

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
    report: IssuanceReport,
}

// The invoice itself stays out of logs.
impl std::fmt::Debug for LocallyValidatedInvoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let profile = &self.report.profile_report;
        f.debug_struct("LocallyValidatedInvoice")
            .field("uuid", self.invoice.uuid())
            .field("invoice_hash", self.invoice.invoice_hash())
            .field("profile", &profile.profile)
            .field("evaluated_at", &profile.evaluated_at)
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

    /// The whole evidence, to store. Its outcome is always [`IssuanceOutcome::Passed`].
    pub fn report(&self) -> &IssuanceReport {
        &self.report
    }

    /// Every warning: those of the profile report, then those of the additional checks.
    ///
    /// The additional checks have the layers [`ValidationLayer::InvoiceCounter`] and
    /// [`ValidationLayer::Certificate`]. One that has no warning passed.
    pub fn warnings(&self) -> impl Iterator<Item = &ZatcaFinding> {
        // Errors never get here, so every finding is a warning.
        self.report.findings()
    }
}

/// Why a signed invoice did not pass [`Validator::validate_for_issuance`].
///
/// [`report`](Self::report) has the same shape as on success, so one record serves both.
///
/// `Debug` lists the code, severity and location of each finding, and where validation stopped
/// if it did. It leaves out the messages, which can quote the invoice, and the coverage of the
/// report. `Display` has the message of the error; read the others from
/// [`findings`](Self::findings) and [`report`](Self::report).
#[derive(thiserror::Error)]
#[non_exhaustive]
pub enum IssuanceValidationError {
    /// The checks ran and the invoice did not pass. The outcome of the report is
    /// [`IssuanceOutcome::Rejected`]: at least one check found an error.
    #[error("{}", summary(.0))]
    Invalid(Box<IssuanceReport>),
    /// Validation stopped before every stage was complete, so nothing is established: the
    /// outcome is [`IssuanceOutcome::Incomplete`].
    #[error("{source}")]
    #[non_exhaustive]
    Execution {
        /// What stopped the validation.
        source: ZatcaValidationError,
        /// What was found until then.
        report: Box<IssuanceReport>,
    },
}

impl From<ZatcaValidationError> for IssuanceValidationError {
    fn from(source: ZatcaValidationError) -> Self {
        let report = IssuanceReport::new(
            IssuanceOutcome::Incomplete,
            (*source.report).clone(),
            Vec::new(),
        );
        Self::Execution {
            source,
            report: Box::new(report),
        }
    }
}

// Manual impl: the report lists more than a hundred assertions, and `?` in `main` prints this.
impl std::fmt::Debug for IssuanceValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut output = match self {
            Self::Invalid(_) => f.debug_struct("Invalid"),
            Self::Execution { source, .. } => {
                let mut output = f.debug_struct("Execution");
                output
                    .field("kind", &source.kind)
                    .field("stage", &source.stage)
                    .field("assertion_site", &source.assertion_site)
                    .field("location", &source.location.as_ref().map(BriefLocation));
                output
            }
        };
        let findings: Vec<_> = self.findings().map(Brief).collect();
        output
            .field("outcome", &self.report().outcome)
            .field("findings", &findings)
            .finish_non_exhaustive()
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
    /// The whole evidence, to store: the outcome, the profile report (a partial one if
    /// validation stopped) and the additional findings.
    pub fn report(&self) -> &IssuanceReport {
        match self {
            Self::Invalid(report) | Self::Execution { report, .. } => report,
        }
    }

    /// Every finding, errors and warnings: those of the profile report, then those of the
    /// additional checks.
    pub fn findings(&self) -> impl Iterator<Item = &ZatcaFinding> {
        self.report().findings()
    }

    /// Shared classification used by bindings.
    pub fn kind(&self) -> crate::ErrorKind {
        match self {
            Self::Invalid(_) => crate::ErrorKind::Validation,
            Self::Execution { source, .. } => source.kind(),
        }
    }
}

fn is_error(finding: &&ZatcaFinding) -> bool {
    finding.severity() == Severity::Error
}

fn summary(report: &IssuanceReport) -> String {
    let mut codes: Vec<&str> = Vec::new();
    for finding in report.findings().filter(is_error) {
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
    profile_report: ZatcaValidationReport,
    additional_findings: Vec<ZatcaFinding>,
) -> Result<LocallyValidatedInvoice, IssuanceValidationError> {
    // Every run of `validate` that gets here is complete. The last case keeps a report that is
    // not, and has no error either, from ever counting as a pass.
    let rejected = profile_report.has_errors() || additional_findings.iter().any(|f| is_error(&f));
    let outcome = if rejected {
        IssuanceOutcome::Rejected
    } else if profile_report.is_complete() {
        IssuanceOutcome::Passed
    } else {
        IssuanceOutcome::Incomplete
    };
    let report = IssuanceReport::new(outcome, profile_report, additional_findings);
    if outcome != IssuanceOutcome::Passed {
        return Err(IssuanceValidationError::Invalid(Box::new(report)));
    }
    Ok(LocallyValidatedInvoice {
        invoice: invoice.clone(),
        report,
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
