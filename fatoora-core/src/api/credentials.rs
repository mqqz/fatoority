//! The credentials that ZATCA issues, and their saved form.
use super::Redacted;
use crate::{
    certificate::{Certificate, CertificateError},
    config::Environment,
};
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
/// Compliance (CCSID) token scope.
pub struct Compliance;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
/// Production (PCSID) token scope.
pub struct Production;

mod scope {
    /// What the credentials are for, as saved with them.
    pub trait Scope {
        const KIND: &'static str;
    }
    impl Scope for super::Compliance {
        const KIND: &'static str = "compliance";
    }
    impl Scope for super::Production {
        const KIND: &'static str = "production";
    }
}

/// CSID credentials used for API calls.
/// This is usually obtained after requesting a CSID from ZATCA.
/// ie. through [request_production_csid][super::ZatcaClient::request_production_csid] or [request_compliance_csid][super::ZatcaClient::request_compliance_csid].
/// But can also be constructed manually if you have the necessary values.
///
/// `Debug` hides the token and the secret. They are kept as ordinary `String`s and are
/// **not erased from memory** when the credentials are dropped; sending a request also
/// copies them into its headers.
///
/// # Saving and loading
/// Serialized credentials say what they are, in `kind`: `"compliance"` or `"production"`.
/// Loading them as the other type is an error, so compliance credentials are not taken for
/// production ones. Credentials that were saved before 0.9 have no `kind` and load as either
/// type: nothing in them says which they are. Save them again to add it.
///
/// That works in a format that names its fields, such as JSON. A format that does not, such
/// as `bincode`, cannot tell that the kind is missing and fails. Load old credentials in such
/// a format as [`LegacyCsidCredentials`].
///
/// ```rust
/// use fatoora_core::api::{ComplianceCsid, ProductionCsid};
/// use fatoora_core::config::Environment;
///
/// let compliance = ComplianceCsid::new(Environment::Simulation, Some("1".into()), "token", "secret");
/// let saved = serde_json::to_string(&compliance)?;
/// assert!(serde_json::from_str::<ComplianceCsid>(&saved).is_ok());
/// assert!(serde_json::from_str::<ProductionCsid>(&saved).is_err());
/// # Ok::<(), serde_json::Error>(())
/// ```
///
/// # Examples
/// ```rust
/// use fatoora_core::api::ComplianceCsid;
/// use fatoora_core::config::Environment;
///
/// let creds = ComplianceCsid::new(
///     Environment::NonProduction,
///     Some("1234567890123".to_string()), // requestID field
///     "TUlJQ1BUQ0NBZU9nQXdJQkFnS....",   // binarySecurityToken field
///     "Dehvg1fc8GF6Jwt5bOxXwC6en....",   // secret field
/// );
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CsidCredentials<T> {
    env: Environment,
    request_id: Option<String>,
    binary_security_token: String,
    secret: String,
    _marker: PhantomData<T>,
}

/// The saved form of [`CsidCredentials`]. `kind` is missing in credentials from before 0.9.
#[derive(Serialize, Deserialize)]
#[serde(rename = "CsidCredentials")]
struct SavedCredentials<S, K> {
    env: Environment,
    request_id: Option<S>,
    binary_security_token: S,
    secret: S,
    // COMPAT(1.0): credentials saved before 0.9 have no `kind`; make it required, and remove the
    // test of credentials without it.
    #[serde(default)]
    kind: Option<K>,
}

// COMPAT(1.0): bincode of credentials from before 0.9 only loads through this type; remove it.
/// Credentials as they were serialized before 0.9, without their kind.
///
/// Use it to load old credentials in a format that does not name its fields, such as
/// `bincode`: [`CsidCredentials`] cannot read those. You say what they are, because the record
/// does not. Save the result again, so that the next load checks the kind.
///
/// # Examples
/// ```rust
/// use fatoora_core::api::{LegacyCsidCredentials, ProductionCsid};
///
/// fn migrate(old: &str) -> Result<String, serde_json::Error> {
///     let legacy: LegacyCsidCredentials = serde_json::from_str(old)?;
///     // Your own records say that these are the production credentials.
///     let production: ProductionCsid = legacy.into_production();
///     serde_json::to_string(&production)
/// }
/// let old = r#"{"env":"Simulation","request_id":null,"binary_security_token":"t","secret":"s"}"#;
/// assert!(migrate(old)?.contains(r#""kind":"production""#));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename = "CsidCredentials")]
pub struct LegacyCsidCredentials {
    env: Environment,
    request_id: Option<String>,
    binary_security_token: String,
    secret: String,
}

impl LegacyCsidCredentials {
    /// These are compliance credentials.
    pub fn into_compliance(self) -> ComplianceCsid {
        self.into_credentials()
    }

    /// These are production credentials.
    pub fn into_production(self) -> ProductionCsid {
        self.into_credentials()
    }

    fn into_credentials<T>(self) -> CsidCredentials<T> {
        CsidCredentials::new(
            self.env,
            self.request_id,
            self.binary_security_token,
            self.secret,
        )
    }
}

impl std::fmt::Debug for LegacyCsidCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LegacyCsidCredentials")
            .field("env", &self.env)
            .field("request_id", &self.request_id)
            .finish_non_exhaustive()
    }
}

impl<T: scope::Scope> Serialize for CsidCredentials<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        SavedCredentials {
            env: self.env,
            request_id: self.request_id.as_deref(),
            binary_security_token: self.binary_security_token.as_str(),
            secret: self.secret.as_str(),
            kind: Some(T::KIND),
        }
        .serialize(serializer)
    }
}

impl<'de, T: scope::Scope> Deserialize<'de> for CsidCredentials<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let saved = SavedCredentials::<String, String>::deserialize(deserializer)?;
        match saved.kind.as_deref() {
            None => {}
            Some(kind) if kind == T::KIND => {}
            Some(kind @ ("compliance" | "production")) => {
                return Err(D::Error::custom(format_args!(
                    "these are {kind} credentials, not {} credentials",
                    T::KIND
                )));
            }
            // The value is not shown: a damaged record can have anything here.
            Some(_) => return Err(D::Error::custom("the kind of the credentials is not known")),
        }
        Ok(Self {
            env: saved.env,
            request_id: saved.request_id,
            binary_security_token: saved.binary_security_token,
            secret: saved.secret,
            _marker: PhantomData,
        })
    }
}

impl<T> CsidCredentials<T> {
    /// Create credential bundle for ZATCA requests.
    pub fn new(
        env: Environment,
        request_id: Option<String>,
        binary_security_token: impl Into<String>,
        secret: impl Into<String>,
    ) -> Self {
        Self {
            env,
            request_id,
            binary_security_token: binary_security_token.into(),
            secret: secret.into(),
            _marker: PhantomData,
        }
    }

    /// Returns the environment these credentials were issued for.
    pub fn env(&self) -> Environment {
        self.env
    }

    /// Returns the ZATCA `requestID`, required to exchange a compliance CSID
    /// for a production CSID.
    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    /// Returns the `binarySecurityToken`, used as the basic-auth username. It holds the
    /// [certificate](Self::certificate).
    pub fn binary_security_token(&self) -> &str {
        &self.binary_security_token
    }

    /// Reads the certificate in the `binarySecurityToken`, to sign invoices with or to
    /// check its expiry, VAT number and permitted invoice types.
    ///
    /// Combine it with the private key of the CSR in
    /// [`InvoiceSigner::new`](crate::invoice::sign::InvoiceSigner::new), or pass it to
    /// [`begin_signing`](crate::invoice::FinalizedInvoice::begin_signing) when the key is
    /// in an HSM or KMS. Both reject a key that does not match.
    ///
    /// # Errors
    /// See [`Certificate::from_binary_security_token`].
    ///
    /// # Examples
    /// ```rust,no_run
    /// use fatoora_core::{Error, api::ProductionCsid, csr::SigningKey};
    /// use fatoora_core::invoice::sign::InvoiceSigner;
    ///
    /// fn signer(credentials: &ProductionCsid, key: SigningKey) -> Result<InvoiceSigner, Error> {
    ///     Ok(InvoiceSigner::new(credentials.certificate()?, key)?)
    /// }
    /// ```
    pub fn certificate(&self) -> Result<Certificate, CertificateError> {
        Certificate::from_binary_security_token(&self.binary_security_token)
    }

    /// Returns the API secret, used as the basic-auth password.
    pub fn secret(&self) -> &str {
        &self.secret
    }
}

// Manual impl: a derived `Debug` would print the binary security token and secret.
impl<T> std::fmt::Debug for CsidCredentials<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CsidCredentials")
            .field("env", &self.env)
            .field("request_id", &self.request_id)
            .field("binary_security_token", &Redacted)
            .field("secret", &Redacted)
            .finish()
    }
}

/// Compliance CSID (CCSID) credentials, as returned by
/// [`ZatcaClient::request_compliance_csid`](super::ZatcaClient::request_compliance_csid) and, for most renewals,
/// [`ZatcaClient::renew_csid`](super::ZatcaClient::renew_csid).
///
/// Used to run compliance checks and to request a production CSID.
pub type ComplianceCsid = CsidCredentials<Compliance>;

/// Production CSID (PCSID) credentials, as returned by
/// [`ZatcaClient::request_production_csid`](super::ZatcaClient::request_production_csid).
///
/// Used to report and clear invoices.
pub type ProductionCsid = CsidCredentials<Production>;

/// What ZATCA returned for a renewal, from [`ZatcaClient::renew_csid`](super::ZatcaClient::renew_csid).
///
/// Keep the current production credentials until you have the new ones.
///
/// # Examples
/// ```rust
/// use fatoora_core::api::{ProductionCsid, RenewalOutcome, ZatcaClient, ZatcaError};
/// use fatoora_core::invoice::SignedInvoice;
///
/// async fn finish(
///     client: &ZatcaClient,
///     outcome: RenewalOutcome,
///     samples: &[SignedInvoice], // signed with the new certificate
/// ) -> Result<ProductionCsid, ZatcaError> {
///     let compliance = match outcome {
///         RenewalOutcome::Renewed(credentials) => return Ok(credentials),
///         RenewalOutcome::ComplianceRequired(credentials) => credentials,
///     };
///     for invoice in samples {
///         client.check_invoice_compliance(invoice, &compliance).await?.ensure_accepted()?;
///     }
///     client.request_production_csid(&compliance).await
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[must_use = "the renewal is not finished while compliance checks are required"]
pub enum RenewalOutcome {
    /// The new certificate must pass the compliance checks first: HTTP 428 with
    /// `NOT_COMPLIANT`. The credentials always have a request ID. Send sample invoices with these credentials, then exchange them through
    /// [`ZatcaClient::request_production_csid`](super::ZatcaClient::request_production_csid). They cannot report or clear
    /// invoices.
    ComplianceRequired(ComplianceCsid),
    /// The new production credentials, ready to use: HTTP 200 with `ISSUED`. The
    /// developer portal sandbox skips the compliance checks and returns these.
    Renewed(ProductionCsid),
}
