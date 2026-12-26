//! The JSON that ZATCA's reporting, clearance and compliance endpoints take.
use super::SignedInvoice;
use super::xml::parse::{ParseError, parse_signed_invoice_xml};
use base64ct::{Base64, Encoding};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use thiserror::Error;

/// What is wrong with the JSON given to [`SignedInvoice::from_submission_json`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
#[non_exhaustive]
pub enum SubmissionJsonProblem {
    /// The text is not a JSON object with exactly the text fields `invoiceHash`, `uuid` and
    /// `invoice`.
    #[error("it is not a JSON object with only `invoiceHash`, `uuid` and `invoice`")]
    Malformed,
    /// The `invoice` field is not the Base64 of UTF-8 text.
    #[error("`invoice` is not Base64 of UTF-8 text")]
    InvalidInvoiceEncoding,
    /// The `uuid` field is not the UUID in the invoice.
    #[error("`uuid` does not match the invoice")]
    UuidMismatch,
    /// The `invoiceHash` field is not the hash of the invoice.
    #[error("`invoiceHash` does not match the invoice")]
    InvoiceHashMismatch,
}

/// The only definition of the format, for writing and for reading.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SubmissionJson<'a> {
    #[serde(borrow)]
    invoice: Cow<'a, str>,
    #[serde(borrow)]
    invoice_hash: Cow<'a, str>,
    #[serde(borrow)]
    uuid: Cow<'a, str>,
}

impl SubmissionJson<'_> {
    fn write(&self) -> String {
        serde_json::to_string(self).expect("text fields always serialize")
    }
}

impl SignedInvoice {
    /// Write the JSON body that ZATCA receives when the invoice is reported, cleared or
    /// checked for compliance.
    ///
    /// It has the invoice hash, the UUID and the Base64 of the exact signed XML, and no
    /// credentials, so it can be stored or handed to another program that sends it.
    /// [`ZatcaClient`](crate::api::ZatcaClient) sends the same body. It does contain the
    /// whole invoice: do not log it.
    ///
    /// The values are always those of this invoice, but the order of the fields and the
    /// spacing may change between versions of this crate. Do not compare the text.
    ///
    /// # Examples
    /// ```rust
    /// # use fatoora_core::invoice::xml::parse::parse_signed_invoice_xml;
    /// use fatoora_core::invoice::SignedInvoice;
    ///
    /// # let xml = include_str!("../../tests/fixtures/invoices/sample-simplified-invoice.xml");
    /// # let signed = parse_signed_invoice_xml(xml)?;
    /// let json = signed.to_submission_json();
    /// // Later, perhaps in another process:
    /// let restored = SignedInvoice::from_submission_json(&json)?;
    /// assert_eq!(restored.xml(), signed.xml());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn to_submission_json(&self) -> String {
        SubmissionJson {
            invoice: self.to_xml_base64().into(),
            invoice_hash: self.invoice_hash().as_str().into(),
            uuid: self.uuid().as_str().into(),
        }
        .write()
    }

    /// Read a signed invoice from the JSON that
    /// [`to_submission_json`](Self::to_submission_json) or the `fatoora invoice-request`
    /// command wrote, in version 0.5.0 or later.
    ///
    /// The invoice keeps the exact XML in the JSON. It passes the same checks as in
    /// [`parse_signed_invoice_xml`], and the UUID and the hash in the JSON must be those
    /// of the XML. Changes that the invoice hash leaves out, such as other line endings or
    /// comments, are not noticed and are kept. It does not prove that the signing
    /// certificate is trusted or that ZATCA accepted the invoice.
    ///
    /// # Errors
    /// - [`ParseError::SubmissionJson`] if the JSON is malformed or does not match its
    ///   invoice.
    /// - The errors of [`parse_signed_invoice_xml`] for the invoice itself.
    pub fn from_submission_json(json: &str) -> Result<Self, ParseError> {
        use SubmissionJsonProblem::{
            InvalidInvoiceEncoding, InvoiceHashMismatch, Malformed, UuidMismatch,
        };
        // Serde also reads a struct from an array of its values, without their names.
        if !json.trim_start().starts_with('{') {
            return Err(ParseError::SubmissionJson(Malformed));
        }
        let fields: SubmissionJson<'_> =
            serde_json::from_str(json).map_err(|_| ParseError::SubmissionJson(Malformed))?;
        let xml = Base64::decode_vec(&fields.invoice)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or(ParseError::SubmissionJson(InvalidInvoiceEncoding))?;
        let signed = parse_signed_invoice_xml(&xml)?;
        if fields.uuid != signed.uuid().as_str() {
            return Err(ParseError::SubmissionJson(UuidMismatch));
        }
        if fields.invoice_hash != signed.invoice_hash().as_str() {
            return Err(ParseError::SubmissionJson(InvoiceHashMismatch));
        }
        Ok(signed)
    }
}
