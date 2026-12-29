//! UBL validation against the embedded schemas.
use super::XmlValidationError;
use crate::Diagnostic;
use crate::invoice::xml::lexical;
use std::{
    cell::{Cell, RefCell},
    sync::{Mutex, PoisonError},
    thread::available_parallelism,
};
use xsd_schema::validation::{
    AttributeView, DriveWithError, ElementStartView, EndElementInfo, EndOfAttributesView,
    SchemaInfo, SchemaValidator, SchemaValidity, TextKind, ValidationError, ValidationEventHandler,
    ValidationFlags, ValidationSink, ValidationWarning, drive_quick_xml_with_bytes,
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

/// The most errors of one document. Their text has a limit too, since a message can be long.
pub(super) const MAX_ERRORS: usize = 1_000;
const MAX_ERROR_BYTES: usize = 8 * 1024 * 1024;

/// Keeps the errors up to the limits above.
struct Errors<'a> {
    kept: &'a mut Vec<Diagnostic>,
    bytes: usize,
    full: &'a Cell<bool>,
}

impl ValidationSink for Errors<'_> {
    fn on_error(&mut self, error: ValidationError) {
        if self.full.get() {
            return;
        }
        let diagnostic = Diagnostic::from_schema(error);
        self.bytes += diagnostic.message().len();
        self.kept.push(diagnostic);
        self.full
            .set(self.kept.len() >= MAX_ERRORS || self.bytes >= MAX_ERROR_BYTES);
    }

    fn on_warning(&mut self, _: ValidationWarning) {}
}

/// Ends the run after the event that gives the last error that is kept. The validator checks
/// something, and can report errors, only before the events below.
struct StopWhenFull<'a>(&'a Cell<bool>);

struct Stopped;

impl StopWhenFull<'_> {
    fn check(&self) -> Result<(), Stopped> {
        if self.0.get() { Err(Stopped) } else { Ok(()) }
    }
}

impl ValidationEventHandler for StopWhenFull<'_> {
    type Error = Stopped;

    fn after_element(&mut self, _: ElementStartView<'_>, _: &SchemaInfo) -> Result<(), Stopped> {
        self.check()
    }

    fn after_attribute(&mut self, _: AttributeView<'_>, _: &SchemaInfo) -> Result<(), Stopped> {
        self.check()
    }

    fn after_end_of_attributes(&mut self, _: EndOfAttributesView<'_>) -> Result<(), Stopped> {
        self.check()
    }

    fn after_end_element(&mut self, _: &EndElementInfo, _: usize) -> Result<(), Stopped> {
        self.check()
    }

    fn on_text(&mut self, _: TextKind, _: &str) -> Result<(), Stopped> {
        self.check()
    }
}

fn validate_with(
    schema: &SchemaSet,
    validator: &SchemaValidator<'_>,
    xml: &str,
) -> Result<(), XmlValidationError> {
    let mut errors = Vec::new();
    let full = Cell::new(false);
    let outcome = {
        let mut runtime = validator.start_run(Errors {
            kept: &mut errors,
            bytes: 0,
            full: &full,
        });
        let handler = &mut StopWhenFull(&full);
        drive_quick_xml_with_bytes(xml.as_bytes(), &mut runtime, schema, handler).map(|outcome| {
            // The checks at the end of the document, such as references to IDs.
            let end = runtime.end_validation().map_err(Diagnostic::from_schema);
            (outcome.root_validity, end.err())
        })
    };
    if full.get() {
        errors.push(Diagnostic::fatal(
            "The schema check stopped here: too many errors",
        ));
        return Err(XmlValidationError::SchemaValidation { errors });
    }
    validation_result(outcome, errors)
}

/// `outcome` has the verdict on the root, and the error of the checks at the end.
fn validation_result(
    outcome: Result<(Option<SchemaValidity>, Option<Diagnostic>), DriveWithError<Stopped>>,
    mut errors: Vec<Diagnostic>,
) -> Result<(), XmlValidationError> {
    let (validity, end) = outcome.map_err(|error| XmlValidationError::XmlParse {
        message: error.to_string(),
    })?;
    errors.extend(end);
    if errors.is_empty() {
        if validity == Some(SchemaValidity::Valid) {
            return Ok(());
        }
        errors.push(Diagnostic::new("document has no valid UBL root"));
    }
    Err(XmlValidationError::SchemaValidation { errors })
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
            // Nobody reads the warnings, and the check does not stop at them.
            let flags = ValidationFlags::default() - ValidationFlags::REPORT_WARNINGS;
            SchemaValidator::new(schema, flags)
        })
    }

    fn validate(&self, xml: &str) -> Result<(), XmlValidationError> {
        self.with_dependent(|schema, validator| validate_with(schema, validator, xml))
    }
}

/// The most memory for the names that a schema set keeps between documents. Above it, a thread
/// compiles a new one.
const MAX_NAME_BYTES: usize = 32 * 1024 * 1024;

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

    fn prepared(&self) -> &Prepared {
        self.prepared.as_ref().expect("held until drop")
    }

    fn validate(&self, xml: &str) -> Result<(), XmlValidationError> {
        self.prepared().validate(xml)
    }

    /// Whether the names of other documents have filled the schema set.
    fn is_full(&self) -> bool {
        self.prepared().borrow_owner().name_table.heap_bytes() > MAX_NAME_BYTES
    }
}

impl Drop for ThreadSchema {
    fn drop(&mut self) {
        if self.is_full() {
            return;
        }
        let prepared = self.prepared.take().expect("held until drop");
        let limit = available_parallelism().map_or(1, usize::from);
        self.idle.put(prepared.into_owner(), limit);
    }
}

// NameTable uses interior mutability: a compiled schema set belongs to one thread
// at a time, while every document gets a fresh runtime (IDs and errors cannot
// leak).
thread_local! {
    static SCHEMA: RefCell<Option<Result<ThreadSchema, String>>> = const { RefCell::new(None) };
}

pub(super) fn validate(xml: &str) -> Result<(), XmlValidationError> {
    lexical::document(xml)
        .and_then(|document| lexical::check_values(&document))
        .map_err(|error| XmlValidationError::XmlParse {
            message: error.to_string(),
        })?;
    SCHEMA.with_borrow_mut(|cache| {
        let schema = match cache.get_or_insert_with(|| ThreadSchema::acquire(&IDLE)) {
            Ok(schema) => schema,
            Err(message) => {
                return Err(XmlValidationError::SchemaParse {
                    errors: vec![Diagnostic::new(message.clone())],
                });
            }
        };
        let result = schema.validate(xml);
        if schema.is_full() {
            *cache = None;
        }
        result
    })
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
