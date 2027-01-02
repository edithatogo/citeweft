//! Track 02 DTO contract hardening, malformed-input refusal, and baseline fixture tests.

use citeweft::layout::{LAYOUT_SCHEMA_VERSION, LayoutDocument, LayoutProvenance};
use citeweft::tabular::{
    TABULAR_GROUNDING_SCHEMA_VERSION, TabularGroundingResult, ground_markdown_tables,
};

#[test]
fn tabular_dto_roundtrips_and_rejects_unknown_fields() {
    let md = "| Region | Rate |\n| --- | --- |\n| North — Regional | 12.3% (95% CI 10.0–14.8) * |\r\n\n* Caution.\r\n";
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
    assert!(serde_json::from_str::<LayoutDocument>(bad).is_err());
}

#[test]
fn layout_dto_roundtrips_cleanly() {
    let doc = LayoutDocument {
        schema_version: LAYOUT_SCHEMA_VERSION.to_owned(),
        provenance: LayoutProvenance {
            backend: "synthetic".to_owned(),
            version: "1".to_owned(),
            configuration: "default".to_owned(),
        },
        pages: vec![],
        reading_order: vec![],
        diagnostics: vec![],
    };
    let json = serde_json::to_string(&doc).expect("serialize layout");
    let back: LayoutDocument = serde_json::from_str(&json).expect("deserialize layout");
    assert_eq!(back, doc);
}

#[test]
fn deterministic_baseline_is_repeatable() {
    let mut md = String::from("| Metric | Value |\n| --- | --- |\n");
    for i in 0..200 {
        md.push_str(&format!(
            "| Row {i} | {:.1}% (95% CI {:.1}–{:.1}) |\n",
            10.0 + (i as f64) * 0.1,
            8.0 + (i as f64) * 0.1,
            12.0 + (i as f64) * 0.1
        ));
    }
    let a = ground_markdown_tables(&md).expect("first");
    let b = ground_markdown_tables(&md).expect("second");
    assert_eq!(a, b);
    assert_eq!(a.source_sha256, b.source_sha256);
    assert_eq!(a.cells.len(), 402); // 1 header row + 200 data rows, 2 cols each
    assert_eq!(a.numeric_tokens.len(), 200);
}
