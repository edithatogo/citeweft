//! Track 02 DTO contract hardening, malformed-input refusal, and baseline fixture tests.

use citeweft::tabular::{
    TABULAR_GROUNDING_SCHEMA_VERSION, TabularGroundingResult, ground_markdown_tables,
};

#[test]
fn tabular_dto_roundtrips_and_rejects_unknown_fields() {
    let md = "| Region | Rate |\n| --- | --- |\n| Cairns — FNQ | 12.3% (95% CI 10.0–14.8) * |\r\n\n* Caution.\r\n";
    let res = ground_markdown_tables(md).expect("valid crlf markdown");
    let json = serde_json::to_string(&res).expect("serialize");
    let back: TabularGroundingResult = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, res);
    assert_eq!(back.schema_version, TABULAR_GROUNDING_SCHEMA_VERSION);

    let mut obj: serde_json::Value = serde_json::from_str(&json).expect("value");
    obj.as_object_mut()
        .expect("object")
        .insert("unexpected".to_owned(), serde_json::json!(true));
    assert!(
        serde_json::from_value::<TabularGroundingResult>(obj).is_err(),
        "unknown field must be rejected"
    );
}

#[test]
fn rejects_missing_required_fields() {
    let bad = r#"{"schema_version":"citeweft.tabular-grounding.v1"}"#;
    assert!(serde_json::from_str::<TabularGroundingResult>(bad).is_err());
}

#[test]
fn deterministic_baseline_is_repeatable() {
    let md = "| Metric | Value |\n| --- | --- |\n| A | 1.0 |\n| B | 2.0 (95% CI 1.5–2.5) |\n";
    let a = ground_markdown_tables(md).expect("first");
    let b = ground_markdown_tables(md).expect("second");
    assert_eq!(a, b);
    assert_eq!(a.source_sha256, b.source_sha256);
}
