//! Runs the programs of the guides that send nothing, each in a folder with the files that its
//! page tells the reader to download. `api` and `axum` are only built.
use crate::support::{Result, asset};
use std::path::Path;
use std::process::Command;

const DOWNLOADS: [&str; 6] = [
    "certificate.pem",
    "csr.properties",
    "invoice.xml",
    "previous-hash.txt",
    "private-key.pem",
    "public-key.pem",
];

fn run(program: &str, folder: &Path, expected: &str) -> Result<()> {
    let output = Command::new(program)
        .current_dir(folder)
        .env("ZATCA_CERT_PATH", "certificate.pem")
        .env("ZATCA_KEY_PATH", "private-key.pem")
        .output()?;
    let text = String::from_utf8(output.stdout)?;
    let errors = String::from_utf8(output.stderr)?;
    assert!(output.status.success(), "{program}: {text}{errors}");
    assert!(text.contains(expected), "{program}: {text}");
    Ok(())
}

#[test]
fn the_programs_of_the_guides_run() -> Result<()> {
    let folder = tempfile::tempdir()?;
    for name in DOWNLOADS {
        std::fs::copy(asset(name), folder.path().join(name))?;
    }
    std::fs::copy(
        asset("journey/input.json"),
        folder.path().join("input.json"),
    )?;
    for (program, expected) in [
        (
            env!("CARGO_BIN_EXE_quickstart"),
            "Local ZATCA validation: passed",
        ),
        (env!("CARGO_BIN_EXE_creation"), "Saved invoice.xml"),
        (env!("CARGO_BIN_EXE_recipes"), "credit-note: VAT 15"),
        (env!("CARGO_BIN_EXE_csr"), "Saved csr.pem and key.pem"),
        (env!("CARGO_BIN_EXE_validation"), "XSD valid"),
        (env!("CARGO_BIN_EXE_external-signing"), "Saved signed.xml"),
        (env!("CARGO_BIN_EXE_signing"), "Saved signed.xml"),
        (env!("CARGO_BIN_EXE_qr"), "AQ"),
        (env!("CARGO_BIN_EXE_recovery"), "Stored the answer."),
        (env!("CARGO_BIN_EXE_recovery"), "Outcome: "),
        (env!("CARGO_BIN_EXE_journey"), "Local run complete."),
    ] {
        run(program, folder.path(), expected)?;
    }
    Ok(())
}
