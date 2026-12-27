//! Rust toolkit for ZATCA Phase 1/2 e-invoicing (CSR, signing, validation, QR, and API).
//!
//! # Examples
//! ```rust
//! use fatoora_core::config::{Config, Environment};
//!
//! let config = Config::new(Environment::NonProduction);
//! # let _ = config;
//! ```
#![warn(missing_docs)]
#![warn(clippy::missing_errors_doc)]
#![warn(clippy::missing_panics_doc)]
mod error;
pub use error::{Diagnostic, DiagnosticSeverity, Error, ErrorKind};
mod decimal;
mod identifier;
pub use decimal::{Decimal, DecimalError};
pub mod api;
pub mod certificate;
mod clock;
pub mod config;
pub mod csr;
pub mod invoice;

/// Host-supplied time for WASM, where no system clock exists.
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub mod host_clock {
    use chrono::{DateTime, FixedOffset};

    /// Run `f` with the current time supplied by the host (for pre-sign certificate checks).
    pub fn with_host_time<R>(now: DateTime<FixedOffset>, f: impl FnOnce() -> R) -> R {
        crate::clock::host::NOW.with(|cell| {
            let previous = cell.replace(Some(now));
            let result = f();
            cell.set(previous);
            result
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, ErrorKind};
    use crate::Diagnostic;
    use crate::invoice::sign::SigningError;
    use crate::invoice::validation::XmlValidationError;
    use crate::invoice::xml::InvoiceXmlError;
    use crate::invoice::xml::parse::ParseError;
    use crate::{
        api::ZatcaError,
        csr::CsrError,
        invoice::{
            InvoiceError, InvoiceField, QrCodeError, ValidationError, ValidationIssue,
            ValidationKind,
        },
    };

    #[test]
    fn error_conversions_cover_variants() {
        let invoice_err =
            InvoiceError::Validation(ValidationError::new(vec![ValidationIssue::new(
                InvoiceField::Id,
                ValidationKind::Missing,
                None,
            )]));
        let err: Error = invoice_err.into();
        assert_eq!(err.kind(), ErrorKind::Validation);

        let err: Error = SigningError::SigningError("sign".into()).into();
        assert_eq!(err.kind(), ErrorKind::Crypto);

        let err: Error = QrCodeError::MissingSellerName.into();
        assert_eq!(err.kind(), ErrorKind::InvalidInput);

        let xml_err = InvoiceXmlError::Serialize {
            source: Diagnostic::new("xml"),
        };
        let err: Error = xml_err.into();
        assert_eq!(err.kind(), ErrorKind::Xml);

        let err: Error = ParseError::MissingField("uuid").into();
        assert_eq!(err.kind(), ErrorKind::InvalidInput);

        let err: Error = XmlValidationError::XmlParse {
            message: "bad".into(),
        }
        .into();
        assert_eq!(err.kind(), ErrorKind::Xml);

        let err: Error =
            ZatcaError::ClientState(crate::api::ClientStateProblem::MissingRequestId).into();
        assert_eq!(err.kind(), ErrorKind::InvalidInput);

        let err: Error = CsrError::Validation {
            field: "common_name",
            message: "csr".into(),
        }
        .into();
        assert_eq!(err.kind(), ErrorKind::Validation);
    }
}

#[cfg(test)]
mod fixture_hash_sign;
