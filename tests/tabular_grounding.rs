//! Integration tests for Track 03 tabular numeric and footnote span grounding.

use citeweft::layout::{
    LAYOUT_SCHEMA_VERSION, LayoutBlock, LayoutBox, LayoutDocument, LayoutPage, LayoutProvenance,
    LayoutStyle, LayoutToken,
};
use citeweft::tabular::{
    FootnoteMarkerKind, MAX_TABULAR_INPUT_BYTES, SuppressionKind, TABULAR_GROUNDING_SCHEMA_VERSION,
    TabularError, TabularFormat, W3C_ANNOTATION_CONTEXT, ground_html_tables, ground_layout_tables,
    ground_markdown_tables, to_w3c_web_annotations,
};

#[test]
fn grounds_markdown_multi_header_ci_rse_loq_and_footnotes() {
    let md = "\
| Group | Prevalence | Prevalence |
| Group | 2023 Estimate | 2024 Estimate |
| --- | --- | --- |
| Regional | 14.2% (95% CI 12.1–16.5) * | 11.8% (95% CI 9.9–13.9) † |
| Remote | <LOQ | np |
| Urban | 8.4% RSE 29.1% * | 7.9% SE 0.4 |

* High RSE (>25%); interpret with caution.
† Series break due to survey redefinition.
np Not publishable due to small cell count.
";
    let res = ground_markdown_tables(md).expect("valid markdown");
    assert_eq!(res.schema_version, TABULAR_GROUNDING_SCHEMA_VERSION);
    assert_eq!(res.format, TabularFormat::Markdown);
    assert_eq!(res.source_sha256.len(), 64);

    // Every byte span indexes exact raw source bytes
    for cell in &res.cells {
        assert_eq!(
            &md[cell.byte_start..cell.byte_end],
            cell.raw_text,
            "byte span mismatch at ({}, {})",
            cell.row_index,
            cell.col_index
        );
    }

    let prev_2023 = res
        .cells
        .iter()
        .find(|c| c.row_index == 2 && c.col_index == 1)
        .expect("regional 2023");
    assert_eq!(
        prev_2023.header_path,
        vec!["Prevalence".to_owned(), "2023 Estimate".to_owned()]
    );

    let tok_2023 = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 2 && t.col_index == 1)
        .expect("2023 numeric token");
    assert_eq!(tok_2023.point_value, Some(14.2));
    assert_eq!(tok_2023.lower, Some(12.1));
    assert_eq!(tok_2023.upper, Some(16.5));
    assert_eq!(tok_2023.confidence_level_pct, Some(95.0));

    let tok_loq = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 3 && t.col_index == 1)
        .expect("loq token");
    assert_eq!(
        tok_loq.censoring_or_suppression,
        Some(SuppressionKind::LessThanLoq)
    );
    assert_eq!(tok_loq.point_value, None);

    let fn_star = res
        .footnotes
        .iter()
        .find(|f| f.row_index == 2 && f.col_index == 1 && f.symbol == "*")
        .expect("star footnote");
    assert_eq!(fn_star.kind, FootnoteMarkerKind::HighRse);
    assert!(fn_star.definition_text.as_deref().unwrap().contains("25%"));

    let fn_dagger = res
        .footnotes
        .iter()
        .find(|f| f.row_index == 2 && f.col_index == 2 && f.symbol == "†")
        .expect("dagger footnote");
    assert_eq!(fn_dagger.kind, FootnoteMarkerKind::SeriesBreak);
}

#[test]
fn grounds_html_tables_with_colspan_and_exact_byte_spans() {
    let html = r#"<table>
<thead><tr><th>Area</th><th colspan="2">Rate per 100,000</th></tr></thead>
<tbody>
<tr><td>North</td><td>22.5 [20.1, 25.0] *</td><td>n.a.</td></tr>
</tbody>
</table>"#;
    let res = ground_html_tables(html).expect("valid html");
    assert_eq!(res.format, TabularFormat::Html);
    for cell in &res.cells {
        assert_eq!(&html[cell.byte_start..cell.byte_end], cell.raw_text);
    }
    let val = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 1 && t.col_index == 1)
        .expect("north rate");
    assert_eq!(val.point_value, Some(22.5));
    assert_eq!(val.lower, Some(20.1));
    assert_eq!(val.upper, Some(25.0));
    let na = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 1 && t.col_index == 2)
        .expect("n.a.");
    assert_eq!(
        na.censoring_or_suppression,
        Some(SuppressionKind::NotAvailable)
    );
}

#[test]
fn grounds_html_table_footnotes_with_exact_byte_spans() {
    let html = r#"<table>
<thead><tr><th>Area</th><th colspan="2">Rate per 100,000</th></tr></thead>
<tbody>
<tr><td>North</td><td>22.5 [20.1, 25.0] *</td><td>n.a.</td></tr>
</tbody>
<tfoot><tr><td colspan="3">* High RSE (>25%); interpret with caution.</td></tr></tfoot>
</table>
† Series break due to survey redefinition.
"#;
    let res = ground_html_tables(html).expect("valid html with tfoot");
    assert_eq!(res.format, TabularFormat::Html);
    for cell in &res.cells {
        assert_eq!(&html[cell.byte_start..cell.byte_end], cell.raw_text);
    }
    let star = res
        .footnotes
        .iter()
        .find(|f| f.row_index == 1 && f.col_index == 1 && f.symbol == "*")
        .expect("star footnote linked from tfoot");
    assert_eq!(star.kind, FootnoteMarkerKind::HighRse);
    assert_eq!(
        star.definition_text.as_deref(),
        Some("High RSE (>25%); interpret with caution.")
    );
    let ds = star.definition_byte_start.expect("def start");
    let de = star.definition_byte_end.expect("def end");
    assert_eq!(&html[ds..de], "* High RSE (>25%); interpret with caution.");
    // tfoot cells must not produce self-referencing footnote entries
    assert!(
        res.footnotes.iter().all(|f| f.row_index != 2),
        "tfoot row must not emit data footnote markers"
    );
}

#[test]
fn contract_fixture_v1_passes_all_expected_checks() {
    let raw = include_str!("../fixtures/tabular-grounding-contract.v1.json");
    let fixture: serde_json::Value = serde_json::from_str(raw).expect("valid contract fixture");
    let md = fixture["markdown_sample"]
        .as_str()
        .expect("markdown_sample");
    let expected = &fixture["expected_checks"];

    let res = ground_markdown_tables(md).expect("contract markdown grounds");
    assert_eq!(
        expected["byte_spans_exact"].as_bool(),
        Some(true),
        "expected byte_spans_exact=true"
    );
    for cell in &res.cells {
        assert_eq!(&md[cell.byte_start..cell.byte_end], cell.raw_text);
    }

    let reg_2023 = res
        .cells
        .iter()
        .find(|c| c.row_index == 2 && c.col_index == 1)
        .expect("regional 2023 cell");
    assert_eq!(
        reg_2023.header_path.len(),
        expected["multi_header_path_depth"].as_u64().unwrap() as usize
    );

    let tok_2023 = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 2 && t.col_index == 1)
        .expect("regional 2023 token");
    assert_eq!(
        tok_2023.point_value,
        expected["regional_2023_point"].as_f64()
    );
    let ci = expected["regional_2023_ci"].as_array().expect("ci array");
    assert_eq!(tok_2023.lower, ci[0].as_f64());
    assert_eq!(tok_2023.upper, ci[1].as_f64());

    let fn_2023 = res
        .footnotes
        .iter()
        .find(|f| f.row_index == 2 && f.col_index == 1 && f.symbol == "*")
        .expect("2023 footnote");
    assert_eq!(
        serde_json::to_value(fn_2023.kind).unwrap(),
        expected["regional_2023_footnote_kind"]
    );

    let fn_2024 = res
        .footnotes
        .iter()
        .find(|f| f.row_index == 2 && f.col_index == 2 && f.symbol == "†")
        .expect("2024 footnote");
    assert_eq!(
        serde_json::to_value(fn_2024.kind).unwrap(),
        expected["regional_2024_footnote_kind"]
    );

    let loq = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 3 && t.col_index == 1)
        .expect("remote loq");
    assert_eq!(
        serde_json::to_value(loq.censoring_or_suppression).unwrap(),
        expected["remote_loq_suppression"]
    );

    let np = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 3 && t.col_index == 2)
        .expect("remote np");
    assert_eq!(
        serde_json::to_value(np.censoring_or_suppression).unwrap(),
        expected["remote_np_suppression"]
    );
}

#[test]
fn grounds_pdf_layout_tables_and_rejects_invalid_geometry_or_bounds() {
    let style = LayoutStyle {
        font_family: None,
        font_size: Some(10.0),
        bold: false,
        italic: false,
    };
    let doc = LayoutDocument {
        schema_version: LAYOUT_SCHEMA_VERSION.to_owned(),
        provenance: LayoutProvenance {
            backend: "fixture".to_owned(),
            version: "1".to_owned(),
            configuration: "default".to_owned(),
        },
        pages: vec![LayoutPage {
            number: 2,
            width: 595.0,
            height: 842.0,
            blocks: vec![LayoutBlock {
                id: "b1".to_owned(),
                box_: LayoutBox {
                    x: 10.0,
                    y: 10.0,
                    width: 400.0,
                    height: 100.0,
                },
                column: None,
                confidence: Some(0.99),
                tokens: vec![
                    LayoutToken {
                        id: "t1".to_owned(),
                        text: "Metric".to_owned(),
                        box_: LayoutBox {
                            x: 10.0,
                            y: 10.0,
                            width: 60.0,
                            height: 10.0,
                        },
                        source_id: "src".to_owned(),
                        style: style.clone(),
                    },
                    LayoutToken {
                        id: "t2".to_owned(),
                        text: "Value".to_owned(),
                        box_: LayoutBox {
                            x: 120.0,
                            y: 10.0,
                            width: 60.0,
                            height: 10.0,
                        },
                        source_id: "src".to_owned(),
                        style: style.clone(),
                    },
                    LayoutToken {
                        id: "t3".to_owned(),
                        text: "Incidence".to_owned(),
                        box_: LayoutBox {
                            x: 10.0,
                            y: 30.0,
                            width: 60.0,
                            height: 10.0,
                        },
                        source_id: "src".to_owned(),
                        style: style.clone(),
                    },
                    LayoutToken {
                        id: "t4".to_owned(),
                        text: "4.5 mg/L".to_owned(),
                        box_: LayoutBox {
                            x: 120.0,
                            y: 30.0,
                            width: 60.0,
                            height: 10.0,
                        },
                        source_id: "src".to_owned(),
                        style,
                    },
                ],
            }],
        }],
        reading_order: vec!["b1".to_owned()],
        diagnostics: vec![],
    };
    let res = ground_layout_tables(&doc).expect("valid layout");
    assert_eq!(res.format, TabularFormat::PdfLayout);
    let val = res
        .numeric_tokens
        .iter()
        .find(|t| t.row_index == 1 && t.col_index == 1)
        .expect("incidence value");
    assert_eq!(val.point_value, Some(4.5));
    assert_eq!(val.unit_or_denominator.as_deref(), Some("mg/l"));

    let mut bad_doc = doc;
    bad_doc.pages[0].blocks[0].tokens[0].box_.x = f32::NAN;
    assert_eq!(
        ground_layout_tables(&bad_doc),
        Err(TabularError::InvalidLayout)
    );

    assert_eq!(ground_markdown_tables("   "), Err(TabularError::EmptyInput));
    let huge = "a".repeat(MAX_TABULAR_INPUT_BYTES + 1);
    assert_eq!(
        ground_markdown_tables(&huge),
        Err(TabularError::OversizedInput {
            limit: MAX_TABULAR_INPUT_BYTES
        })
    );
}

#[test]
fn published_json_schemas_and_w3c_web_annotations_are_valid() {
    for (name, raw) in [
        (
            "tabular-grounding",
            include_str!("../schemas/citeweft.tabular-grounding.v1.schema.json"),
        ),
        (
            "scholarly-document",
            include_str!("../schemas/citeweft.scholarly-document.v1.schema.json"),
        ),
    ] {
        let schema: serde_json::Value = serde_json::from_str(raw).expect(name);
        assert_eq!(
            schema["$schema"].as_str(),
            Some("https://json-schema.org/draft/2020-12/schema"),
            "{name} must declare Draft 2020-12"
        );
        assert!(schema["$id"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(schema["title"].as_str().is_some_and(|s| !s.is_empty()));
    }

    let md =
        "| Area | Rate |\n| --- | --- |\n| North | 12.4% (95% CI 10.0–15.0) * |\n\n* Caution.\n";
    let res = ground_markdown_tables(md).expect("valid markdown");
    let iri = format!("urn:sha256:{}", res.source_sha256);
    let page = to_w3c_web_annotations(&res, &iri);
    assert_eq!(page.context, W3C_ANNOTATION_CONTEXT);
    assert_eq!(page.kind, "AnnotationPage");
    assert_eq!(
        page.items.len(),
        res.numeric_tokens.len() + res.footnotes.len()
    );
    for item in &page.items {
        assert_eq!(item.kind, "Annotation");
        assert_eq!(item.target.source, iri);
        let sel = &item.target.selector;
        assert_eq!(sel.kind, "TextPositionSelector");
        assert_eq!(&md[sel.start..sel.end], sel.exact);
    }
}
