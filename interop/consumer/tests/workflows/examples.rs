//! Runs the programs of the guides that send nothing, each in a folder with the files that its
//! page tells the reader to download. `api` and `axum` are only built.
use crate::support::{Result, asset};
use fatoora_core::invoice::compute_invoice_hash;
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

const DOWNLOADS: [&str; 6] = [
    "certificate.pem",
    "csr.properties",
    "invoice.xml",
    "previous-hash.txt",
    "private-key.pem",
    "public-key.pem",
];

fn start(program: &str, folder: &Path) -> Result<Output> {
    Ok(Command::new(program)
        .current_dir(folder)
        .env("ZATCA_CERT_PATH", "certificate.pem")
        .env("ZATCA_KEY_PATH", "private-key.pem")
        .output()?)
}

fn run(program: &str, folder: &Path, expected: &str) -> Result<()> {
    let output = start(program, folder)?;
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

#[test]
fn the_recipes_follow_the_invoice_of_the_creation_example() -> Result<()> {
    let folder = tempfile::tempdir()?;
    run(env!("CARGO_BIN_EXE_creation"), folder.path(), "Saved")?;
    let xml = std::fs::read_to_string(folder.path().join("invoice.xml"))?;
    let hash = compute_invoice_hash(&xml)?;
    for recipes in [
        "c/recipes.c",
        "csharp/recipes.cs",
        "java/recipes.java",
        "javascript/recipes.mjs",
        "kotlin/recipes.kt",
        "python/recipes.py",
        "rust/recipes.rs",
        "../../../bindings/dart/example/recipes.dart",
    ] {
        let source = std::fs::read_to_string(asset(recipes))?;
        assert!(source.contains(hash.as_str()), "{recipes} needs {hash}");
    }
    Ok(())
}

/// Runs the sandbox walkthrough with a changed input, which must stop it. Returns what it wrote
/// to standard error, and `validation.json` if there is one.
fn stopped_journey(change: impl FnOnce(&mut Value)) -> Result<(String, Option<Value>)> {
    let folder = tempfile::tempdir()?;
    for name in ["certificate.pem", "private-key.pem"] {
        std::fs::copy(asset(name), folder.path().join(name))?;
    }
    let mut input = serde_json::from_slice(&std::fs::read(asset("journey/input.json"))?)?;
    change(&mut input);
    std::fs::write(folder.path().join("input.json"), input.to_string())?;
    let output = start(env!("CARGO_BIN_EXE_journey"), folder.path())?;
    assert!(!output.status.success());
    let run = std::fs::read_dir(folder.path().join("runs"))?
        .next()
        .ok_or("no artifacts")??;
    let saved = std::fs::read(run.path().join("validation.json")).ok();
    let saved = saved
        .map(|text| serde_json::from_slice(&text))
        .transpose()?;
    Ok((String::from_utf8(output.stderr)?, saved))
}

#[test]
fn the_walkthrough_saves_a_report_with_the_findings_outside_the_profile() -> Result<()> {
    let (errors, saved) = stopped_journey(|input| {
        input["seller"]["vat_id"] = "310122393500003".into();
    })?;
    assert!(errors.contains("inspect validation.json"), "{errors}");
    let saved = saved.ok_or("no validation.json")?;
    // The profile has no rule about the certificate, so on its own it is satisfied.
    assert_eq!(saved["outcome"], "rejected", "{saved}");
    assert_eq!(saved["profile_report"]["is_valid"], true, "{saved}");
    assert_eq!(
        saved["additional_findings"][0]["code"],
        "CERTIFICATE_VAT_MISMATCH"
    );
    Ok(())
}

#[test]
fn the_walkthrough_does_not_guess_a_missing_last_invoice() -> Result<()> {
    let (errors, _) = stopped_journey(|input| {
        input.as_object_mut().unwrap().remove("last_invoice");
    })?;
    assert!(
        errors.contains("Missing input field: last_invoice"),
        "{errors}"
    );
    Ok(())
}
