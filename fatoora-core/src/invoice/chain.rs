//! Position of an invoice in its device's chain.
use super::{
    InvoiceData, InvoiceError, InvoiceField, InvoiceHash, Result, SignedInvoice, ValidationError,
    ValidationIssue, ValidationKind,
};
use crate::Decimal;
use base64ct::{Base64, Encoding};

/// Base64 of the hexadecimal SHA-256 of the character `0`, as ZATCA rule
/// BR-KSA-26 spells it. Invoice hashes are Base64 of the 32 digest bytes instead.
const INITIAL_PREVIOUS_HASH: &str =
    "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

/// The invoice counter (ICV) and previous invoice hash (PIH) that an invoice must have.
///
/// Each device numbers its invoices from 1 and puts the hash of the invoice before
/// into every new one. All documents of the device share this chain: standard and
/// simplified invoices, credit notes and debit notes. A document that ZATCA rejects
/// keeps its place, so the next one follows it.
///
/// A position is computed only from what you pass in. The SDK stores nothing: save the
/// counter and hash of each invoice you issue, and lock them while you issue the next,
/// so that two invoices cannot get the same position.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{ChainPosition, InvoiceHash};
///
/// let first = ChainPosition::first();
/// assert_eq!(first.invoice_counter(), 1);
///
/// // After invoice 41, whose counter and hash your application stored:
/// let hash = InvoiceHash::parse("2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=")?;
/// let next = ChainPosition::after(41, hash.clone())?;
/// assert_eq!(next.invoice_counter(), 42);
/// assert_eq!(next.previous_invoice_hash(), &hash);
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
///
/// Pass it to [`InvoiceBuilder::chain_position`](super::InvoiceBuilder::chain_position).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChainPosition {
    invoice_counter: u64,
    previous_invoice_hash: InvoiceHash,
}

impl ChainPosition {
    /// The position of a device's first invoice: counter 1 and ZATCA's fixed initial hash.
    pub fn first() -> Self {
        Self {
            invoice_counter: 1,
            previous_invoice_hash: InvoiceHash(INITIAL_PREVIOUS_HASH.to_owned()),
        }
    }

    /// The position after the invoice with this counter and hash.
    ///
    /// Pass the last invoice the device issued, even if ZATCA rejected it or has not
    /// answered yet. Whether it really is the last one is for the caller to know.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an issue for each unusable value:
    /// - [`InvoiceField::InvoiceCounter`] / [`ValidationKind::OutOfRange`] if the counter
    ///   is zero or has no successor.
    /// - [`InvoiceField::PreviousInvoiceHash`] / [`ValidationKind::InvalidFormat`] if the
    ///   hash is not the Base64 of a 32-byte SHA-256 digest. The fixed initial hash is
    ///   refused too, because it is not the hash of an invoice.
    pub fn after(previous_counter: u64, previous_hash: InvoiceHash) -> Result<Self> {
        let next = previous_counter
            .checked_add(1)
            .filter(|_| previous_counter != 0);
        let mut issues = Vec::new();
        if next.is_none() {
            issues.push(ValidationIssue::new(
                InvoiceField::InvoiceCounter,
                ValidationKind::OutOfRange,
                None,
            ));
        }
        if !is_invoice_digest(&previous_hash) {
            issues.push(ValidationIssue::new(
                InvoiceField::PreviousInvoiceHash,
                ValidationKind::InvalidFormat,
                None,
            ));
        }
        match next {
            Some(invoice_counter) if issues.is_empty() => Ok(Self {
                invoice_counter,
                previous_invoice_hash: previous_hash,
            }),
            _ => Err(ValidationError::new(issues).into()),
        }
    }

    /// The position after a signed invoice.
    ///
    /// Uses the hash that was checked against the document when it was signed or parsed.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an [`InvoiceField::InvoiceCounter`] /
    /// [`ValidationKind::OutOfRange`] issue if the invoice's counter is zero or has no
    /// successor.
    pub fn after_invoice(previous: &SignedInvoice) -> Result<Self> {
        Self::after(
            previous.data().invoice_counter(),
            previous.invoice_hash().clone(),
        )
    }

    /// The invoice counter value (ICV) of the invoice at this position.
    pub fn invoice_counter(&self) -> u64 {
        self.invoice_counter
    }

    /// The previous invoice hash (PIH) of the invoice at this position.
    pub fn previous_invoice_hash(&self) -> &InvoiceHash {
        &self.previous_invoice_hash
    }

    /// Check that an invoice has this counter and this previous hash.
    ///
    /// Compares the two values only. It does not validate the invoice or its signature,
    /// and it cannot tell whether another invoice already took this position.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with a [`ValidationKind::Mismatch`] issue for
    /// [`InvoiceField::InvoiceCounter`], [`InvoiceField::PreviousInvoiceHash`], or both.
    pub fn check(&self, invoice: &InvoiceData) -> Result<()> {
        let issues = self.mismatches(
            Some(invoice.invoice_counter()),
            Some(invoice.previous_invoice_hash()),
        );
        if issues.is_empty() {
            Ok(())
        } else {
            Err(InvoiceError::from(ValidationError::new(issues)))
        }
    }

    /// One issue for each given value that differs from this position.
    pub(super) fn mismatches(
        &self,
        counter: Option<u64>,
        previous_hash: Option<&InvoiceHash>,
    ) -> Vec<ValidationIssue> {
        let counter = counter
            .filter(|counter| *counter != self.invoice_counter)
            .map(|counter| {
                ValidationIssue::mismatch(
                    InvoiceField::InvoiceCounter,
                    Decimal::from_counter(counter),
                    Decimal::from_counter(self.invoice_counter),
                )
            });
        let hash = previous_hash
            .filter(|hash| *hash != &self.previous_invoice_hash)
            .map(|_| {
                ValidationIssue::new(
                    InvoiceField::PreviousInvoiceHash,
                    ValidationKind::Mismatch,
                    None,
                )
            });
        counter.into_iter().chain(hash).collect()
    }
}

/// Whether the hash is canonical Base64 of 32 bytes, the form of every invoice hash.
fn is_invoice_digest(hash: &InvoiceHash) -> bool {
    let mut digest = [0; 32];
    Base64::decode(hash.as_str(), &mut digest).is_ok_and(|bytes| bytes.len() == 32)
}
