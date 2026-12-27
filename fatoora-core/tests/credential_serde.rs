//! Saved credentials say whether they are for compliance checks or for production (issue 156).
use fatoora_core::api::{ComplianceCsid, ProductionCsid};
use fatoora_core::config::Environment;
use serde_json::{Value, json};

const ENV: Environment = Environment::Simulation;

fn saved(kind: Option<&str>) -> Value {
    let mut saved = json!({
        "env": "Simulation",
        "request_id": "1",
        "binary_security_token": "TOKEN",
        "secret": "SECRET",
    });
    if let Some(kind) = kind {
        saved["kind"] = json!(kind);
    }
    saved
}

#[test]
fn credentials_are_saved_with_their_kind_and_load_as_that_only() {
    let compliance = ComplianceCsid::new(ENV, Some("1".into()), "TOKEN", "SECRET");
    let production = ProductionCsid::new(ENV, Some("1".into()), "TOKEN", "SECRET");
    assert_eq!(
        serde_json::to_value(&compliance).unwrap(),
        saved(Some("compliance"))
    );
    assert_eq!(
        serde_json::to_value(&production).unwrap(),
        saved(Some("production"))
    );

    let text = serde_json::to_string(&compliance).unwrap();
    assert_eq!(
        serde_json::from_str::<ComplianceCsid>(&text).unwrap(),
        compliance
    );
    let error = serde_json::from_str::<ProductionCsid>(&text).unwrap_err();
    let message = error.to_string();
    assert!(
        message.contains("these are compliance credentials, not production credentials"),
        "{message}"
    );
    // The error never shows what the credentials are made of.
    assert!(!message.contains("TOKEN") && !message.contains("SECRET"));

    let text = serde_json::to_string(&production).unwrap();
    assert_eq!(
        serde_json::from_str::<ProductionCsid>(&text).unwrap(),
        production
    );
    assert!(serde_json::from_str::<ComplianceCsid>(&text).is_err());
}

#[test]
fn credentials_from_before_0_9_have_no_kind_and_still_load() {
    let old = saved(None);
    let compliance: ComplianceCsid = serde_json::from_value(old.clone()).unwrap();
    let production: ProductionCsid = serde_json::from_value(old).unwrap();
    assert_eq!(compliance.request_id(), Some("1"));
    assert_eq!(production.secret(), "SECRET");
    // Saving them again adds the kind.
    assert_eq!(
        serde_json::to_value(&production).unwrap()["kind"],
        "production"
    );
}

#[test]
fn an_unknown_kind_is_refused_without_repeating_it() {
    for kind in [json!("Production"), json!(""), json!("SECRET-LIKE")] {
        let mut record = saved(None);
        record["kind"] = kind;
        let error = serde_json::from_value::<ProductionCsid>(record).unwrap_err();
        assert!(!error.to_string().contains("SECRET"), "{error}");
    }
    let mut record = saved(None);
    record["kind"] = json!(7);
    assert!(serde_json::from_value::<ProductionCsid>(record).is_err());
    // An explicit null is the same as no kind.
    let mut record = saved(None);
    record["kind"] = Value::Null;
    assert!(serde_json::from_value::<ProductionCsid>(record).is_ok());
}
