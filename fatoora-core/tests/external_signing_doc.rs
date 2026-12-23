//! Runs the external-signing guide example against the demonstration inputs.
//! Its own test binary, because the example uses paths relative to the working directory.
mod example {
    include!("../../docs/assets/examples/rust/external-signing.rs");

    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        main()
    }
}

#[test]
fn external_signing_guide_example_runs() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/assets/examples");
    let directory =
        std::env::temp_dir().join(format!("fatoority-external-signing-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    for file in [
        "public-key.pem",
        "private-key.pem",
        "csr.properties",
        "certificate.pem",
        "invoice.xml",
    ] {
        std::fs::copy(assets.join(file), directory.join(file)).unwrap();
    }
    std::env::set_current_dir(&directory).unwrap();
    example::run().unwrap();

    let csr = std::fs::read_to_string(directory.join("csr.pem")).unwrap();
    assert!(csr.starts_with("-----BEGIN CERTIFICATE REQUEST-----"));
    let signed = std::fs::read_to_string(directory.join("signed.xml")).unwrap();
    let parsed = fatoora_core::invoice::xml::parse::parse_signed_invoice_xml(&signed).unwrap();
    assert!(!parsed.signature().is_empty());
    std::fs::remove_dir_all(directory).unwrap();
}
