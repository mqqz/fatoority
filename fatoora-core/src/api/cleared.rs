//! Matching the invoice in a clearance response with the submitted one.
use super::{InvoiceOperation, ValidationResponse, ZatcaError};
use crate::invoice::{
    InvoiceField, InvoiceHash, InvoiceUuid, SignedInvoice, compute_invoice_hash,
    validation::integrity::cleared,
    xml::{
        lexical,
        nav::{self, Element},
    },
};
use base64ct::{Base64, Encoding};
use std::fmt;

/// The invoice that ZATCA returned for a clearance request, matched with the submitted one.
///
/// Only [`ValidationResponse::match_cleared_invoice`] creates it, so it has the same content
/// as the submitted invoice, and a new signature and QR code. Give the buyer
/// [`xml`](Self::xml), not the XML you submitted.
///
/// Matching does not check that new signature: see [`verify_signature`](Self::verify_signature).
/// Nothing here proves that the invoice comes from ZATCA. That rests on the TLS connection the
/// response came through, or on how you stored it.
#[derive(Clone, PartialEq, Eq)]
pub struct ClearedInvoice {
    xml: String,
    uuid: InvoiceUuid,
    invoice_hash: InvoiceHash,
    qr_code: String,
}

impl ClearedInvoice {
    /// The exact XML that ZATCA returned.
    ///
    /// Store it without changes. To read the invoice data, use
    /// [`FinalizedInvoice::from_xml`](crate::invoice::FinalizedInvoice::from_xml):
    /// a [`SignedInvoice`] is one that was signed with a taxpayer's certificate.
    pub fn xml(&self) -> &str {
        &self.xml
    }

    /// Returns the exact XML without copying it.
    pub fn into_xml(self) -> String {
        self.xml
    }

    /// The UUID, which is the one of the submitted invoice.
    pub fn uuid(&self) -> &InvoiceUuid {
        &self.uuid
    }

    /// The invoice hash, calculated from the returned XML. It equals
    /// [`SignedInvoice::invoice_hash`] of the submitted invoice.
    pub fn invoice_hash(&self) -> &InvoiceHash {
        &self.invoice_hash
    }

    /// The QR code to print on the invoice, in Base64. It replaces the one you submitted.
    pub fn qr_code(&self) -> &str {
        &self.qr_code
    }

    /// Verify the new signature with the certificate inside the XML.
    ///
    /// Success means that the signature, the certificate and the QR code belong together. It
    /// does **not** mean that the certificate is ZATCA's: the SDK checks no issuer, expiry or
    /// revocation, so anyone can make an invoice that passes.
    ///
    /// In the developer sandbox this fails with [`ClearedInvoiceProblem::InvalidSignature`],
    /// because the sandbox returns a sample certificate that does not belong to its signature.
    ///
    /// # Errors
    /// [`ZatcaError::ClearedInvoice`] with one of these problems:
    /// - [`InvalidSignature`](ClearedInvoiceProblem::InvalidSignature) if the signature does
    ///   not belong to the invoice and the certificate, or the QR code has another key.
    /// - [`UnsupportedSignature`](ClearedInvoiceProblem::UnsupportedSignature) if the SDK
    ///   cannot check this kind of signature, for example when there are two. That says
    ///   nothing about the signature.
    pub fn verify_signature(&self) -> Result<(), ZatcaError> {
        cleared::verify_signature(&self.xml).map_err(not_from_a_request)
    }

    /// The certificate that is next to the new signature in the XML, to record who signed or
    /// to notice that the key changed.
    ///
    /// It is read and not checked: call [`verify_signature`](Self::verify_signature) to know
    /// that the signature was made with its key. Neither says that the certificate is
    /// ZATCA's. ZATCA publishes no certificate for its stamp, so the SDK cannot check that,
    /// and comparing it with the one of earlier cleared invoices is the only check there is.
    /// Compare [`Certificate::public_key_spki_der`](crate::certificate::Certificate::public_key_spki_der):
    /// the simulation signs with a P-256 key, for which
    /// [`public_key`](crate::certificate::Certificate::public_key) is an error. In the
    /// developer sandbox it is the public sample certificate, which did not sign.
    ///
    /// ```
    /// # fn run(cleared: &fatoora_core::api::ClearedInvoice, known_key: &[u8]) -> Result<(), fatoora_core::api::ZatcaError> {
    /// cleared.verify_signature()?;
    /// let certificate = cleared.signer_certificate()?;
    /// if certificate.public_key_spki_der() != known_key {
    ///     // A new key: look at certificate.subject(), issuer() and not_after().
    /// }
    /// # Ok(()) }
    /// ```
    ///
    /// # Errors
    /// [`ZatcaError::ClearedInvoice`] with
    /// [`UnsupportedSignature`](ClearedInvoiceProblem::UnsupportedSignature) if the XML does
    /// not have exactly one certificate that can be read.
    pub fn signer_certificate(&self) -> Result<crate::certificate::Certificate, ZatcaError> {
        cleared::signer_certificate(&self.xml).map_err(not_from_a_request)
    }
}

/// A problem that reading the stored invoice found: nothing was sent, so it has no status.
fn not_from_a_request(problem: ClearedInvoiceProblem) -> ZatcaError {
    ZatcaError::ClearedInvoice {
        http_status: None,
        problem,
    }
}

// Manual impl: the XML and the QR code are the content of an invoice.
impl fmt::Debug for ClearedInvoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClearedInvoice")
            .field("uuid", &self.uuid)
            .field("invoice_hash", &self.invoice_hash)
            .finish_non_exhaustive()
    }
}

/// What is wrong with the invoice in a clearance response.
///
/// None of these means that ZATCA rejected the invoice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClearedInvoiceProblem {
    /// The response does not answer a clearance request, or it was deserialized without its
    /// HTTP status and operation. Use [`ValidationResponse::decode_response`].
    NotClearance,
    /// ZATCA says that it already has the invoice (HTTP 208), but the body of the response cannot
    /// be read, so nobody knows whether the invoice was in it. Keep the response, and look for
    /// the cleared invoice in an earlier one.
    UnreadableResponse,
    /// The content is not Base64.
    InvalidBase64,
    /// The decoded content is empty, not UTF-8, or has a NUL character.
    InvalidText,
    /// The content is not XML that the SDK can read.
    InvalidXml,
    /// This field differs from the submitted invoice, so it is another document.
    FieldMismatch(InvoiceField),
    /// The invoice hash differs, so something else in the content changed.
    InvoiceHashMismatch,
    /// There is no new signature: every signature in it was made with the key that signed the
    /// submitted invoice.
    MissingSignature,
    /// The signature does not match the invoice, the certificate or the key in the QR code.
    InvalidSignature,
    /// The SDK cannot check this kind of signature. It can still be good.
    UnsupportedSignature,
    /// There is no QR code.
    MissingQrCode,
    /// The QR code cannot be read, or does not belong to this invoice and signature.
    InvalidQrCode,
}

impl fmt::Display for ClearedInvoiceProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotClearance => "the response does not answer a clearance request",
            Self::UnreadableResponse => "the body of the response cannot be read",
            Self::InvalidBase64 => "it is not valid Base64",
            Self::InvalidText => "it is empty, not UTF-8, or has a NUL character",
            Self::InvalidXml => "it is not readable XML",
            Self::FieldMismatch(field) => {
                return write!(f, "{field:?} differs from the submitted invoice");
            }
            Self::InvoiceHashMismatch => "the invoice hash differs from the submitted invoice",
            Self::MissingSignature => "it has no signature other than your own",
            Self::InvalidSignature => {
                "the signature does not match the invoice, certificate or QR code"
            }
            Self::UnsupportedSignature => "this kind of signature cannot be checked",
            Self::MissingQrCode => "it has no QR code",
            Self::InvalidQrCode => "the QR code does not belong to this invoice and signature",
        })
    }
}

impl std::error::Error for ClearedInvoiceProblem {}

/// Decodes the `clearedInvoice` field without reading the XML.
pub(super) fn decode_xml(encoded: &str) -> Result<String, ClearedInvoiceProblem> {
    let bytes = Base64::decode_vec(encoded).map_err(|_| ClearedInvoiceProblem::InvalidBase64)?;
    if bytes.is_empty() || bytes.contains(&0) {
        return Err(ClearedInvoiceProblem::InvalidText);
    }
    String::from_utf8(bytes).map_err(|_| ClearedInvoiceProblem::InvalidText)
}

impl ValidationResponse {
    /// Get the cleared invoice, after checking that ZATCA accepted it and that it is the one
    /// you `submitted`.
    ///
    /// `None` means that ZATCA accepted the invoice and did not return it, which happens. Look
    /// for the cleared invoice in an earlier response, and do not give the buyer the XML that you
    /// submitted. Everything else that is wrong is an error.
    ///
    /// ZATCA may replace the signature and the QR code when it clears an invoice. Everything else
    /// has to stay the same, which the [invoice hash](SignedInvoice::invoice_hash) proves.
    /// The new QR code must repeat the invoice's own values. The new signature must not be made
    /// with your key, but is not checked further: see [`ClearedInvoice::verify_signature`].
    ///
    /// This works for a duplicate too, for which ZATCA normally returns the invoice again.
    /// Nothing is sent, and the response with its warnings stays yours to read.
    ///
    /// # Errors
    /// - [`ZatcaError::NotAccepted`] if [`ensure_accepted`](Self::ensure_accepted) fails.
    /// - [`ZatcaError::ClearedInvoice`] with a [`ClearedInvoiceProblem`] for everything else.
    ///   ZATCA has accepted the invoice then, unless the problem is
    ///   [`NotClearance`](ClearedInvoiceProblem::NotClearance). Do not issue it again.
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::api::{ClearedInvoice, ValidationResponse, ZatcaError};
    /// use fatoora_core::invoice::SignedInvoice;
    ///
    /// /// The XML to give to the buyer, or `None` if ZATCA accepted the invoice without
    /// /// returning it.
    /// fn for_buyer(
    ///     response: &ValidationResponse,
    ///     submitted: &SignedInvoice,
    /// ) -> Result<Option<String>, ZatcaError> {
    ///     let cleared = response.match_cleared_invoice(submitted)?;
    ///     Ok(cleared.map(ClearedInvoice::into_xml))
    /// }
    /// ```
    pub fn match_cleared_invoice(
        &self,
        submitted: &SignedInvoice,
    ) -> Result<Option<ClearedInvoice>, ZatcaError> {
        let fail = |problem| self.cleared_invoice_error(problem);
        if self.operation != Some(InvoiceOperation::Clearance) {
            return Err(fail(ClearedInvoiceProblem::NotClearance));
        }
        self.ensure_accepted()?;
        self.cleared_invoice_xml()?
            .map(|xml| match_xml(xml, submitted))
            .transpose()
            .map_err(fail)
    }

    pub(super) fn cleared_invoice_error(&self, problem: ClearedInvoiceProblem) -> ZatcaError {
        ZatcaError::ClearedInvoice {
            http_status: self.http_status(),
            problem,
        }
    }
}

fn match_xml(
    xml: String,
    submitted: &SignedInvoice,
) -> Result<ClearedInvoice, ClearedInvoiceProblem> {
    // The hash covers all of these fields. Comparing them first says what is wrong.
    if let Some(field) =
        different_field(&xml, submitted.xml()).map_err(|_| ClearedInvoiceProblem::InvalidXml)?
    {
        return Err(ClearedInvoiceProblem::FieldMismatch(field));
    }
    let invoice_hash = compute_invoice_hash(&xml).map_err(|_| ClearedInvoiceProblem::InvalidXml)?;
    if invoice_hash != *submitted.invoice_hash() {
        return Err(ClearedInvoiceProblem::InvoiceHashMismatch);
    }
    let qr_code = cleared::qr_code(
        &xml,
        invoice_hash.as_str(),
        submitted.signature(),
        submitted.public_key(),
    )?;
    Ok(ClearedInvoice {
        xml,
        uuid: submitted.uuid().clone(),
        invoice_hash,
        qr_code,
    })
}

type Read = fn(Element<'_, '_>) -> Vec<Option<String>>;

/// The first field that identifies an invoice and is not the same in both.
fn different_field(
    returned: &str,
    submitted: &str,
) -> Result<Option<InvoiceField>, lexical::XmlError> {
    fn party(party: Element<'_, '_>) -> Vec<Option<String>> {
        vec![
            party
                .aggregate("PartyTaxScheme")
                .basic("CompanyID")
                .content(),
            party
                .aggregate("PartyLegalEntity")
                .basic("RegistrationName")
                .content(),
        ]
    }
    let fields: [(InvoiceField, Read); 6] = [
        (InvoiceField::Uuid, |i| vec![i.basic("UUID").content()]),
        (InvoiceField::Id, |i| vec![i.basic("ID").content()]),
        (InvoiceField::IssueDateTime, |i| {
            vec![
                i.basic("IssueDate").content(),
                i.basic("IssueTime").content(),
            ]
        }),
        (InvoiceField::InvoiceCounter, |i| {
            vec![nav::document_reference(i, "ICV").basic("UUID").content()]
        }),
        (InvoiceField::Seller, |i| party(nav::seller_party(i))),
        (InvoiceField::Buyer, |i| {
            party(i.aggregate("AccountingCustomerParty").aggregate("Party"))
        }),
    ];
    let (returned, submitted) = (lexical::document(returned)?, lexical::document(submitted)?);
    let (returned, submitted) = (Element::invoice(&returned), Element::invoice(&submitted));
    Ok(fields
        .into_iter()
        .find(|(_, read)| read(returned) != read(submitted))
        .map(|(field, _)| field))
}

#[cfg(test)]
#[path = "cleared_tests.rs"]
mod tests;
