//! UBL validation against the embedded schemas.
use super::XmlValidationError;
use crate::Diagnostic;
use std::{
    cell::OnceCell,
    sync::{Mutex, PoisonError},
    thread::available_parallelism,
};
use xsd_schema::validation::{
    DriveError, ErrorOnlySink, SchemaValidator, SchemaValidity, ValidationError, ValidationFlags,
    drive_quick_xml_bytes,
};
use xsd_schema::{SchemaError, SchemaLoader, SchemaResult, SchemaSet, SchemaSetBuilder};

#[cfg(not(target_arch = "wasm32"))]
macro_rules! resource {
    ($path:literal) => {
        (
            $path,
            include_bytes!(concat!("../../../assets/schemas/UBL2.1/xsd/", $path))
                as &'static [u8],
        )
    };
}

#[cfg(target_arch = "wasm32")]
macro_rules! resource {
    ($path:literal) => {
        (
            $path,
            include_bytes!(concat!(env!("OUT_DIR"), "/schemas/", $path)) as &'static [u8],
        )
    };
}

const RESOURCES: &[(&str, &[u8])] = &[
    resource!("maindoc/UBL-Invoice-2.1.xsd"),
    resource!("common/CCTS_CCT_SchemaModule-2.1.xsd"),
    resource!("common/UBL-CommonAggregateComponents-2.1.xsd"),
    resource!("common/UBL-CommonBasicComponents-2.1.xsd"),
    resource!("common/UBL-CommonExtensionComponents-2.1.xsd"),
    resource!("common/UBL-CommonSignatureComponents-2.1.xsd"),
    resource!("common/UBL-CoreComponentParameters-2.1.xsd"),
    resource!("common/UBL-ExtensionContentDataType-2.1.xsd"),
    resource!("common/UBL-QualifiedDataTypes-2.1.xsd"),
    resource!("common/UBL-SignatureAggregateComponents-2.1.xsd"),
    resource!("common/UBL-SignatureBasicComponents-2.1.xsd"),
    resource!("common/UBL-UnqualifiedDataTypes-2.1.xsd"),
    resource!("common/UBL-XAdESv132-2.1.xsd"),
    resource!("common/UBL-XAdESv141-2.1.xsd"),
    resource!("common/UBL-xmldsig-core-schema-2.1.xsd"),
];

#[derive(Debug)]
struct BundledLoader;

impl SchemaLoader for BundledLoader {
    fn can_load(&self, location: &str) -> bool {
        resource_at(location).is_some()
    }

    fn load(&self, location: &str) -> SchemaResult<String> {
        let (_, bytes) = resource_at(location).ok_or_else(|| {
            SchemaError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "schema is not a bundled resource",
            ))
        })?;
        #[cfg(target_arch = "wasm32")]
        let decoded = miniz_oxide::inflate::decompress_to_vec_zlib(bytes).map_err(|error| {
            SchemaError::IoError(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid embedded schema {location}: {error:?}"),
            ))
        })?;
        #[cfg(target_arch = "wasm32")]
        let bytes = decoded.as_slice();
        let text = std::str::from_utf8(bytes).expect("embedded schemas are UTF-8");
        Ok(text.to_owned())
    }
}

fn resource_at(location: &str) -> Option<(&'static str, &'static [u8])> {
    // Upstream resolves the virtual root as a filesystem path. Windows adds
    // the current drive and uses backslashes; neither changes resource identity.
    let normalized = location.replace('\\', "/");
    let rooted = if normalized
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        && normalized.as_bytes().get(1) == Some(&b':')
    {
        &normalized[2..]
    } else {
        &normalized
    };
    let relative = rooted.strip_prefix("/fatoora-ubl/")?;
    RESOURCES
        .iter()
        .copied()
        .find(|(name, _)| *name == relative)
}

fn compile() -> Result<SchemaSet, String> {
    Ok(SchemaSetBuilder::with_loader(Box::new(BundledLoader))
        .add("", "/fatoora-ubl/maindoc/UBL-Invoice-2.1.xsd")
        .and_then(|builder| builder.compile())
        .map_err(|error| error.to_string())?
        .into_schema_set())
}

fn validate_with(
    schema: &SchemaSet,
    validator: &SchemaValidator<'_>,
    xml: &str,
) -> Result<(), XmlValidationError> {
    let mut errors = Vec::new();
    let outcome = {
        let mut runtime = validator.start_run(ErrorOnlySink {
            errors: &mut errors,
        });
        // This also runs the checks at the end of the document.
        drive_quick_xml_bytes(xml.as_bytes(), &mut runtime, schema)
    };
    validation_result(outcome.map(|outcome| outcome.root_validity), errors)
}

fn validation_result(
    outcome: Result<Option<SchemaValidity>, DriveError>,
    errors: Vec<ValidationError>,
) -> Result<(), XmlValidationError> {
    let mut diagnostics: Vec<_> = errors.into_iter().map(Diagnostic::from_schema).collect();
    match outcome {
        Ok(Some(SchemaValidity::Valid)) if diagnostics.is_empty() => return Ok(()),
        Ok(_) if diagnostics.is_empty() => {
            diagnostics.push(Diagnostic::new("document has no valid UBL root"));
        }
        Ok(_) => {}
        Err(DriveError::Validation(error)) => diagnostics.push(Diagnostic::from_schema(error)),
        Err(error) => {
            return Err(XmlValidationError::XmlParse {
                message: error.to_string(),
            });
        }
    }
    Err(XmlValidationError::SchemaValidation {
        errors: diagnostics,
    })
}

/// Compiled schemas left by threads that have exited.
///
/// Compiling costs far more than validating a document, so a new thread takes
/// over an idle schema set when there is one.
struct IdleSchemas(Mutex<Vec<SchemaSet>>);

impl IdleSchemas {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    fn take(&self) -> Option<SchemaSet> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).pop()
    }

    /// Keeps at most `limit` sets, so a burst of threads does not hold its peak
    /// memory for the life of the process.
    fn put(&self, schema: SchemaSet, limit: usize) {
        let mut idle = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if idle.len() < limit {
            idle.push(schema);
        }
    }
}

static IDLE: IdleSchemas = IdleSchemas::new();

self_cell::self_cell!(
    /// A schema set with the validator that borrows it. Creating a validator
    /// prepares every content model, which takes longer than validating an
    /// invoice, so both are kept together.
    struct Prepared {
        owner: SchemaSet,
        #[not_covariant]
        dependent: SchemaValidator,
    }
);

impl Prepared {
    fn from_schema(schema: SchemaSet) -> Self {
        Self::new(schema, |schema| {
            SchemaValidator::new(schema, ValidationFlags::default())
        })
    }

    fn validate(&self, xml: &str) -> Result<(), XmlValidationError> {
        self.with_dependent(|schema, validator| validate_with(schema, validator, xml))
    }
}

/// The schema set a thread owns until it exits.
struct ThreadSchema {
    prepared: Option<Prepared>,
    idle: &'static IdleSchemas,
}

impl ThreadSchema {
    fn acquire(idle: &'static IdleSchemas) -> Result<Self, String> {
        // The lock is released before compiling.
        let schema = match idle.take() {
            Some(schema) => schema,
            None => compile()?,
        };
        Ok(Self {
            prepared: Some(Prepared::from_schema(schema)),
            idle,
        })
    }

    fn validate(&self, xml: &str) -> Result<(), XmlValidationError> {
        self.prepared
            .as_ref()
            .expect("held until drop")
            .validate(xml)
    }
}

impl Drop for ThreadSchema {
    fn drop(&mut self) {
        let prepared = self.prepared.take().expect("held until drop");
        let limit = available_parallelism().map_or(1, usize::from);
        self.idle.put(prepared.into_owner(), limit);
    }
}

// NameTable uses interior mutability: a compiled schema set belongs to one thread
// at a time, while every document gets a fresh runtime (IDs and errors cannot
// leak).
thread_local! {
    static SCHEMA: OnceCell<Result<ThreadSchema, String>> = const { OnceCell::new() };
}

pub(super) fn validate(xml: &str) -> Result<(), XmlValidationError> {
    crate::invoice::xml::lexical::document(xml).map_err(|error| XmlValidationError::XmlParse {
        message: error.to_string(),
    })?;
    SCHEMA.with(
        |cache| match cache.get_or_init(|| ThreadSchema::acquire(&IDLE)) {
            Ok(schema) => schema.validate(xml),
            Err(message) => Err(XmlValidationError::SchemaParse {
                errors: vec![Diagnostic::new(message.clone())],
            }),
        },
    )
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
