//! Backend-neutral table-cell, numeric/interval, and footnote-marker grounding.
//!
//! Zero network, zero source mutation, zero domain-specific epidemiology or
//! bibliographic policy. Every emitted byte span indexes directly into the
//! original UTF-8 input slice so downstream consumers (`sourceright`,
//! `searchright`, `tobac`) can verify exact source provenance.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::layout::{LayoutBox, LayoutDocument};

pub const TABULAR_GROUNDING_SCHEMA_VERSION: &str = "citeweft.tabular-grounding.v1";
pub const MAX_TABULAR_INPUT_BYTES: usize = 4 * 1024 * 1024;
const ROW_Y_TOLERANCE: f32 = 2.5;
const COL_X_TOLERANCE: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabularFormat {
    Markdown,
    Html,
    PdfLayout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuppressionKind {
    LessThanLoq,
    NotPublishable,
    NotAvailable,
    Suppressed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootnoteMarkerKind {
    Caution,
    HighRse,
    Suppression,
    SeriesBreak,
    General,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableCellSpan {
    pub table_index: usize,
    pub row_index: usize,
    pub col_index: usize,
    pub header_path: Vec<String>,
    pub raw_text: String,
    pub byte_start: usize,
    pub byte_end: usize,
    pub page_number: Option<u32>,
    pub page_bbox: Option<LayoutBox>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericIntervalToken {
    pub table_index: usize,
    pub row_index: usize,
    pub col_index: usize,
    pub point_value: Option<f64>,
    pub raw_number: String,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub confidence_level_pct: Option<f64>,
    pub rse_pct: Option<f64>,
    pub standard_error: Option<f64>,
    pub unit_or_denominator: Option<String>,
    pub censoring_or_suppression: Option<SuppressionKind>,
    pub byte_start: usize,
    pub byte_end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FootnoteMarkerLink {
    pub table_index: usize,
    pub row_index: usize,
    pub col_index: usize,
    pub symbol: String,
    pub kind: FootnoteMarkerKind,
    pub cell_byte_start: usize,
    pub cell_byte_end: usize,
    pub definition_text: Option<String>,
    pub definition_byte_start: Option<usize>,
    pub definition_byte_end: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabularGroundingResult {
    pub schema_version: String,
    pub source_sha256: String,
    pub format: TabularFormat,
    pub cells: Vec<TableCellSpan>,
    pub numeric_tokens: Vec<NumericIntervalToken>,
    pub footnotes: Vec<FootnoteMarkerLink>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TabularError {
    #[error("tabular input is empty")]
    EmptyInput,
    #[error("tabular input exceeds {limit} bytes")]
    OversizedInput { limit: usize },
    #[error("layout document contains invalid non-finite or negative box geometry")]
    InvalidLayout,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn check_bounds(raw: &str) -> Result<(), TabularError> {
    if raw.trim().is_empty() {
        return Err(TabularError::EmptyInput);
    }
    if raw.len() > MAX_TABULAR_INPUT_BYTES {
        return Err(TabularError::OversizedInput {
            limit: MAX_TABULAR_INPUT_BYTES,
        });
    }
    Ok(())
}

fn is_valid_box(b: LayoutBox) -> bool {
    b.x.is_finite()
        && b.y.is_finite()
        && b.width.is_finite()
        && b.height.is_finite()
        && b.width >= 0.0
        && b.height >= 0.0
}

fn classify_footnote_kind(symbol: &str, definition: Option<&str>) -> FootnoteMarkerKind {
    let def_lower = definition.map(str::to_ascii_lowercase).unwrap_or_default();
    let sym_lower = symbol.to_ascii_lowercase();
    if sym_lower == "np" || sym_lower == "n.a." || sym_lower == "<loq" {
        return FootnoteMarkerKind::Suppression;
    }
    if def_lower.contains("rse")
        || def_lower.contains("relative standard error")
        || def_lower.contains("25%")
    {
        return FootnoteMarkerKind::HighRse;
    }
    if def_lower.contains("series break")
        || def_lower.contains("methodological break")
        || def_lower.contains("redefinition")
    {
        return FootnoteMarkerKind::SeriesBreak;
    }
    if def_lower.contains("suppress")
        || def_lower.contains("not publishable")
        || def_lower.contains("below limit")
        || def_lower.contains("<loq")
    {
        return FootnoteMarkerKind::Suppression;
    }
    if def_lower.contains("caution") || def_lower.contains("interpret with care") {
        return FootnoteMarkerKind::Caution;
    }
    match symbol {
        "*" => FootnoteMarkerKind::Caution,
        "†" => FootnoteMarkerKind::SeriesBreak,
        _ => FootnoteMarkerKind::General,
    }
}

fn parse_f64_clean(s: &str) -> Option<f64> {
    let cleaned = s.trim().replace(',', "");
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn detect_unit(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    for unit in ["per 100,000", "per 1000", "mg/l", "μg/l", "ug/l", "kg"] {
        if lower.contains(unit) {
            return Some(unit.to_owned());
        }
    }
    if text.contains('%') && !lower.contains("95% ci") && !lower.contains("90% ci") {
        return Some("%".to_owned());
    }
    None
}

fn detect_suppression(text: &str) -> Option<SuppressionKind> {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("<loq") || lower == "< loq" || lower.contains("<loq") {
        return Some(SuppressionKind::LessThanLoq);
    }
    if lower == "np" || lower.starts_with("np ") || lower == "n.p." {
        return Some(SuppressionKind::NotPublishable);
    }
    if lower == "n.a." || lower == "n/a" || lower == "na" {
        return Some(SuppressionKind::NotAvailable);
    }
    if lower == "suppressed" || (trimmed.starts_with('<') && trimmed.len() <= 8) {
        return Some(SuppressionKind::Suppressed);
    }
    None
}

fn parse_ci_pair(text: &str) -> Option<(Option<f64>, f64, f64)> {
    let lower = text.to_ascii_lowercase();
    let conf = if lower.contains("99% ci") {
        Some(99.0)
    } else if lower.contains("95% ci") {
        Some(95.0)
    } else if lower.contains("90% ci") {
        Some(90.0)
    } else {
        None
    };
    let inside = if let Some(ci_idx) = lower.find("ci") {
        let after_ci = text[ci_idx + 2..].trim_start_matches([' ', ':', '=']);
        if let Some(rest) = after_ci.strip_prefix('(') {
            rest.split_once(')')?.0
        } else if let Some(rest) = after_ci.strip_prefix('[') {
            rest.split_once(']')?.0
        } else {
            after_ci
                .split_once([')', ']'])
                .map_or(after_ci, |(head, _)| head)
        }
    } else if let Some(open_idx) = text.find('(') {
        text[open_idx + 1..].split_once(')')?.0
    } else {
        let open_idx = text.find('[')?;
        text[open_idx + 1..].split_once(']')?.0
    };
    let inside = inside.trim();
    let split = inside
        .split_once('–')
        .or_else(|| inside.split_once('—'))
        .or_else(|| inside.split_once(','))
        .or_else(|| inside.split_once(" to "))
        .or_else(|| inside.split_once('-'))?;
    let lo = parse_f64_clean(split.0)?;
    let hi = parse_f64_clean(split.1)?;
    if lo > hi {
        return None;
    }
    Some((conf, lo, hi))
}

fn parse_prefixed_number(text: &str, labels: &[&str]) -> Option<f64> {
    let lower = text.to_ascii_lowercase();
    for label in labels {
        if let Some(pos) = lower.find(label) {
            let after = text[pos + label.len()..].trim_start_matches([' ', ':', '=']);
            let num_end = after
                .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',' || c == '-'))
                .unwrap_or(after.len());
            if let Some(val) = parse_f64_clean(&after[..num_end]) {
                return Some(val);
            }
        }
    }
    None
}

fn parse_leading_number(text: &str) -> Option<(f64, String)> {
    let trimmed = text.trim();
    let mut chars = trimmed.char_indices().peekable();
    let start = match chars.peek() {
        Some(&(i, c)) if c.is_ascii_digit() || c == '-' || c == '+' => i,
        _ => return None,
    };
    let mut end = start;
    for (i, c) in chars {
        if c.is_ascii_digit() || c == '.' || c == ',' || (i == start && (c == '-' || c == '+')) {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    let slice = &trimmed[start..end];
    let val = parse_f64_clean(slice)?;
    Some((val, slice.to_owned()))
}

fn extract_cell_tokens_and_footnotes(
    cell: &TableCellSpan,
    defs: &BTreeMap<String, (String, usize, usize)>,
    numeric_tokens: &mut Vec<NumericIntervalToken>,
    footnotes: &mut Vec<FootnoteMarkerLink>,
) {
    let text = cell.raw_text.trim();
    if text.is_empty() {
        return;
    }

    let suppression = detect_suppression(text);
    let leading = if suppression.is_some() && !text.starts_with('<') {
        None
    } else {
        parse_leading_number(text)
    };
    let ci = parse_ci_pair(text);
    let rse_pct = parse_prefixed_number(text, &["rse"]);
    let se = parse_prefixed_number(text, &["se ", "se:", "se=", "±"]);
    let unit = detect_unit(text);

    if suppression.is_some() || leading.is_some() || ci.is_some() || rse_pct.is_some() {
        let (point_value, raw_number) = if let Some((val, raw)) = leading {
            (
                if suppression == Some(SuppressionKind::LessThanLoq) {
                    None
                } else {
                    Some(val)
                },
                raw,
            )
        } else {
            (None, text.to_owned())
        };
        let (confidence_level_pct, lower, upper) = match ci {
            Some((conf, lo, hi)) => (conf, Some(lo), Some(hi)),
            None => (None, None, None),
        };
        numeric_tokens.push(NumericIntervalToken {
            table_index: cell.table_index,
            row_index: cell.row_index,
            col_index: cell.col_index,
            point_value,
            raw_number,
            lower,
            upper,
            confidence_level_pct,
            rse_pct,
            standard_error: se,
            unit_or_denominator: unit,
            censoring_or_suppression: suppression,
            byte_start: cell.byte_start,
            byte_end: cell.byte_end,
        });
    }

    let mut matched_symbols = Vec::new();
    for sym in ["*", "†", "‡", "§"] {
        if text.contains(sym) {
            matched_symbols.push(sym.to_owned());
        }
    }
    if let Some(sup) = suppression {
        let sym = match sup {
            SuppressionKind::LessThanLoq => "<LOQ",
            SuppressionKind::NotPublishable => "np",
            SuppressionKind::NotAvailable => "n.a.",
            SuppressionKind::Suppressed => "suppressed",
        };
        if !matched_symbols.iter().any(|s| s == sym) {
            matched_symbols.push(sym.to_owned());
        }
    }
    for symbol in matched_symbols {
        let def = defs.get(&symbol);
        let kind = classify_footnote_kind(&symbol, def.map(|(t, _, _)| t.as_str()));
        footnotes.push(FootnoteMarkerLink {
            table_index: cell.table_index,
            row_index: cell.row_index,
            col_index: cell.col_index,
            symbol,
            kind,
            cell_byte_start: cell.byte_start,
            cell_byte_end: cell.byte_end,
            definition_text: def.map(|(t, _, _)| t.clone()),
            definition_byte_start: def.map(|(_, s, _)| *s),
            definition_byte_end: def.map(|(_, _, e)| *e),
        });
    }
}

fn collect_markdown_footnote_defs(raw: &str) -> BTreeMap<String, (String, usize, usize)> {
    let mut defs = BTreeMap::new();
    let mut offset = 0usize;
    for line in raw.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        let lead_ws = trimmed.len() - trimmed.trim_start().len();
        let body = trimmed.trim_start();
        for sym in ["*", "†", "‡", "§", "<LOQ", "np", "n.a."] {
            if let Some(rest) = body.strip_prefix(sym) {
                let is_def = rest.starts_with(':')
                    || rest.starts_with(' ')
                    || rest.starts_with(')')
                    || rest.starts_with('.');
                if is_def && !body.starts_with('|') {
                    let clean = rest
                        .trim_start_matches([':', ' ', ')', '.'])
                        .trim()
                        .to_owned();
                    let start = offset + lead_ws;
                    let end = offset + trimmed.len();
                    defs.entry(sym.to_owned()).or_insert((clean, start, end));
                    break;
                }
            }
        }
        offset += line.len();
    }
    defs
}

fn is_md_separator_row(line: &str) -> bool {
    let t = line.trim();
    if !t.contains('|') {
        return false;
    }
    t.split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .all(|cell| {
            !cell.is_empty()
                && cell
                    .chars()
                    .all(|c| c == '-' || c == ':' || c.is_whitespace())
        })
}

fn split_md_cells(line: &str, line_offset: usize) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut pos = 0usize;
    while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
        pos += 1;
    }
    if pos < bytes.len() && bytes[pos] == b'|' {
        pos += 1;
    }
    let mut end_limit = bytes.len();
    while end_limit > pos && bytes[end_limit - 1].is_ascii_whitespace() {
        end_limit -= 1;
    }
    if end_limit > pos && bytes[end_limit - 1] == b'|' {
        end_limit -= 1;
    }
    let mut seg_start = pos;
    for (rel_idx, ch) in line[pos..end_limit].char_indices() {
        if ch == '|' {
            let abs_end = pos + rel_idx;
            let raw_seg = &line[seg_start..abs_end];
            let ltrim = raw_seg.len() - raw_seg.trim_start().len();
            let rtrim = raw_seg.len() - raw_seg.trim_end().len();
            let cs = seg_start + ltrim;
            let ce = abs_end - rtrim;
            out.push((line[cs..ce].to_owned(), line_offset + cs, line_offset + ce));
            seg_start = abs_end + 1;
        }
    }
    let raw_seg = &line[seg_start..end_limit];
    let ltrim = raw_seg.len() - raw_seg.trim_start().len();
    let rtrim = raw_seg.len() - raw_seg.trim_end().len();
    let cs = seg_start + ltrim;
    let ce = end_limit - rtrim;
    out.push((line[cs..ce].to_owned(), line_offset + cs, line_offset + ce));
    out
}

/// Ground Markdown pipe tables into exact UTF-8 byte spans, numeric tokens, and footnote links.
pub fn ground_markdown_tables(raw: &str) -> Result<TabularGroundingResult, TabularError> {
    check_bounds(raw)?;
    let defs = collect_markdown_footnote_defs(raw);
    let mut cells = Vec::new();
    let mut numeric_tokens = Vec::new();
    let mut footnotes = Vec::new();

    let mut lines: Vec<(&str, usize)> = Vec::new();
    let mut offset = 0usize;
    for chunk in raw.split_inclusive('\n') {
        lines.push((chunk.trim_end_matches(['\r', '\n']), offset));
        offset += chunk.len();
    }

    let mut i = 0usize;
    let mut table_index = 0usize;
    while i < lines.len() {
        let (line, line_off) = lines[i];
        if line.trim_start().starts_with('|') && i + 1 < lines.len() {
            // Find separator row within 2 lines (supports single or 2-row header)
            let sep_idx = if is_md_separator_row(lines[i + 1].0) {
                Some(i + 1)
            } else if i + 2 < lines.len() && is_md_separator_row(lines[i + 2].0) {
                Some(i + 2)
            } else {
                None
            };
            if let Some(sep) = sep_idx {
                let mut headers_by_col: Vec<Vec<String>> = Vec::new();
                for &(hdr_line, hdr_off) in &lines[i..sep] {
                    let hdr_cells = split_md_cells(hdr_line, hdr_off);
                    if headers_by_col.len() < hdr_cells.len() {
                        headers_by_col.resize_with(hdr_cells.len(), Vec::new);
                    }
                    let mut last_non_empty = String::new();
                    for (col, (txt, _, _)) in hdr_cells.into_iter().enumerate() {
                        if !txt.is_empty() {
                            last_non_empty = txt.clone();
                            headers_by_col[col].push(txt);
                        } else if !last_non_empty.is_empty() {
                            headers_by_col[col].push(last_non_empty.clone());
                        }
                    }
                }
                // Include header cells in output with row_index starting at 0 for data? Keep header rows 0..sep-i
                let mut row_index = 0usize;
                for &(hdr_line, hdr_off) in &lines[i..sep] {
                    for (col, (txt, cs, ce)) in
                        split_md_cells(hdr_line, hdr_off).into_iter().enumerate()
                    {
                        cells.push(TableCellSpan {
                            table_index,
                            row_index,
                            col_index: col,
                            header_path: headers_by_col.get(col).cloned().unwrap_or_default(),
                            raw_text: txt,
                            byte_start: cs,
                            byte_end: ce,
                            page_number: None,
                            page_bbox: None,
                        });
                    }
                    row_index += 1;
                }
                let _ = line_off;
                let mut j = sep + 1;
                while j < lines.len() && lines[j].0.trim_start().starts_with('|') {
                    let (data_line, data_off) = lines[j];
                    for (col, (txt, cs, ce)) in
                        split_md_cells(data_line, data_off).into_iter().enumerate()
                    {
                        let cell = TableCellSpan {
                            table_index,
                            row_index,
                            col_index: col,
                            header_path: headers_by_col.get(col).cloned().unwrap_or_default(),
                            raw_text: txt,
                            byte_start: cs,
                            byte_end: ce,
                            page_number: None,
                            page_bbox: None,
                        };
                        extract_cell_tokens_and_footnotes(
                            &cell,
                            &defs,
                            &mut numeric_tokens,
                            &mut footnotes,
                        );
                        cells.push(cell);
                    }
                    row_index += 1;
                    j += 1;
                }
                table_index += 1;
                i = j;
                continue;
            }
        }
        i += 1;
    }

    Ok(TabularGroundingResult {
        schema_version: TABULAR_GROUNDING_SCHEMA_VERSION.to_owned(),
        source_sha256: sha256_hex(raw.as_bytes()),
        format: TabularFormat::Markdown,
        cells,
        numeric_tokens,
        footnotes,
    })
}

fn parse_colspan(attrs: &str) -> usize {
    let lower = attrs.to_ascii_lowercase();
    if let Some(pos) = lower.find("colspan") {
        let rest = attrs[pos + 7..].trim_start_matches([' ', '=', '"', '\'']);
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(n) = digits.parse::<usize>()
            && n >= 1
        {
            return n.min(64);
        }
    }
    1
}

fn record_footnote_def_line(
    raw: &str,
    abs_offset: usize,
    raw_len: usize,
    defs: &mut BTreeMap<String, (String, usize, usize)>,
) {
    let seg = &raw[abs_offset..abs_offset + raw_len];
    let trimmed = seg.trim_end_matches(['\r', '\n']);
    let lead_ws = trimmed.len() - trimmed.trim_start().len();
    let body = trimmed.trim_start();
    for sym in ["*", "†", "‡", "§", "<LOQ", "np", "n.a."] {
        if let Some(rest) = body.strip_prefix(sym) {
            let is_def = rest.starts_with(':')
                || rest.starts_with(' ')
                || rest.starts_with(')')
                || rest.starts_with('.');
            if is_def && !body.starts_with('|') {
                let clean = rest
                    .trim_start_matches([':', ' ', ')', '.'])
                    .trim()
                    .to_owned();
                let start = abs_offset + lead_ws;
                let end = abs_offset + trimmed.len();
                defs.entry(sym.to_owned()).or_insert((clean, start, end));
                break;
            }
        }
    }
}

fn collect_html_footnote_defs(raw: &str, lower: &str) -> BTreeMap<String, (String, usize, usize)> {
    let mut defs = BTreeMap::new();

    // Scan cell text inside any <tfoot>...</tfoot> sections
    let mut search = 0usize;
    while let Some(rel_fs) = lower[search..].find("<tfoot") {
        let fstart = search + rel_fs;
        let Some(rel_fgt) = lower[fstart..].find('>') else {
            break;
        };
        let fbody = fstart + rel_fgt + 1;
        let Some(rel_fend) = lower[fbody..].find("</tfoot>") else {
            break;
        };
        let fend = fbody + rel_fend;
        let f_lower = &lower[fbody..fend];
        let mut c_search = 0usize;
        while c_search < f_lower.len() {
            let next_th = f_lower[c_search..].find("<th").map(|p| (p, "</th>"));
            let next_td = f_lower[c_search..].find("<td").map(|p| (p, "</td>"));
            let (rel_c, close_tag) = match (next_th, next_td) {
                (Some(a), Some(b)) => {
                    if a.0 <= b.0 {
                        a
                    } else {
                        b
                    }
                }
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => break,
            };
            let cstart = c_search + rel_c;
            let Some(rel_cgt) = f_lower[cstart..].find('>') else {
                break;
            };
            let body_start = cstart + rel_cgt + 1;
            let Some(rel_cend) = f_lower[body_start..].find(close_tag) else {
                break;
            };
            let abs_start = fbody + body_start;
            let abs_end = fbody + body_start + rel_cend;
            let mut line_off = abs_start;
            for line in raw[abs_start..abs_end].split_inclusive('\n') {
                record_footnote_def_line(raw, line_off, line.len(), &mut defs);
                line_off += line.len();
            }
            c_search = body_start + rel_cend + close_tag.len();
        }
        search = fend + "</tfoot>".len();
    }

    // Scan trailing lines after the last </table>
    if let Some(last_close) = lower.rfind("</table>") {
        let mut line_off = last_close + "</table>".len();
        for line in raw[line_off..].split_inclusive('\n') {
            record_footnote_def_line(raw, line_off, line.len(), &mut defs);
            line_off += line.len();
        }
    }

    defs
}

/// Ground HTML `<table>` elements into exact UTF-8 byte spans, numeric tokens, and footnote links.
pub fn ground_html_tables(raw: &str) -> Result<TabularGroundingResult, TabularError> {
    check_bounds(raw)?;
    let lower = raw.to_ascii_lowercase();
    let defs = collect_html_footnote_defs(raw, &lower);
    let mut cells = Vec::new();
    let mut numeric_tokens = Vec::new();
    let mut footnotes = Vec::new();

    let mut search = 0usize;
    let mut table_index = 0usize;
    while let Some(rel_tstart) = lower[search..].find("<table") {
        let tstart = search + rel_tstart;
        let Some(rel_tend) = lower[tstart..].find("</table>") else {
            break;
        };
        let tend = tstart + rel_tend + "</table>".len();
        let t_slice = &raw[tstart..tend];
        let t_lower = &lower[tstart..tend];

        let tfoot_ranges: Vec<(usize, usize)> = {
            let mut ranges = Vec::new();
            let mut fs = 0usize;
            while let Some(rel_s) = t_lower[fs..].find("<tfoot") {
                let s = fs + rel_s;
                let Some(rel_e) = t_lower[s..].find("</tfoot>") else {
                    break;
                };
                let e = s + rel_e + "</tfoot>".len();
                ranges.push((s, e));
                fs = e;
            }
            ranges
        };

        let mut headers_by_col: Vec<Vec<String>> = Vec::new();
        let mut row_search = 0usize;
        let mut row_index = 0usize;
        while let Some(rel_rstart) = t_lower[row_search..].find("<tr") {
            let rstart = row_search + rel_rstart;
            let in_tfoot = tfoot_ranges.iter().any(|&(s, e)| rstart >= s && rstart < e);
            let Some(rel_rgt) = t_lower[rstart..].find('>') else {
                break;
            };
            let rbody_start = rstart + rel_rgt + 1;
            let Some(rel_rend) = t_lower[rbody_start..].find("</tr>") else {
                break;
            };
            let rend = rbody_start + rel_rend;
            let r_slice = &t_slice[rbody_start..rend];
            let r_lower = &t_lower[rbody_start..rend];

            let mut c_search = 0usize;
            let mut col_index = 0usize;
            while c_search < r_lower.len() {
                let next_th = r_lower[c_search..].find("<th").map(|p| (p, true));
                let next_td = r_lower[c_search..].find("<td").map(|p| (p, false));
                let (rel_c, is_header) = match (next_th, next_td) {
                    (Some(a), Some(b)) => {
                        if a.0 <= b.0 {
                            a
                        } else {
                            b
                        }
                    }
                    (Some(a), None) => a,
                    (None, Some(b)) => b,
                    (None, None) => break,
                };
                let cstart = c_search + rel_c;
                let close_tag = if is_header { "</th>" } else { "</td>" };
                let Some(rel_cgt) = r_lower[cstart..].find('>') else {
                    break;
                };
                let attrs = &r_slice[cstart + 3..cstart + rel_cgt];
                let colspan = parse_colspan(attrs);
                let body_start = cstart + rel_cgt + 1;
                let Some(rel_cend) = r_lower[body_start..].find(close_tag) else {
                    break;
                };
                let body_end = body_start + rel_cend;
                let raw_inner = &r_slice[body_start..body_end];
                let ltrim = raw_inner.len() - raw_inner.trim_start().len();
                let rtrim = raw_inner.len() - raw_inner.trim_end().len();
                let abs_start = tstart + rbody_start + body_start + ltrim;
                let abs_end = tstart + rbody_start + body_end - rtrim;
                let cell_text = raw[abs_start..abs_end].to_owned();

                if is_header && !in_tfoot {
                    if headers_by_col.len() < col_index + colspan {
                        headers_by_col.resize_with(col_index + colspan, Vec::new);
                    }
                    for offset in 0..colspan {
                        headers_by_col[col_index + offset].push(cell_text.clone());
                    }
                }
                let cell = TableCellSpan {
                    table_index,
                    row_index,
                    col_index,
                    header_path: headers_by_col.get(col_index).cloned().unwrap_or_default(),
                    raw_text: cell_text,
                    byte_start: abs_start,
                    byte_end: abs_end,
                    page_number: None,
                    page_bbox: None,
                };
                if !is_header && !in_tfoot {
                    extract_cell_tokens_and_footnotes(
                        &cell,
                        &defs,
                        &mut numeric_tokens,
                        &mut footnotes,
                    );
                }
                cells.push(cell);
                col_index += colspan;
                c_search = body_end + close_tag.len();
            }
            row_index += 1;
            row_search = rend + "</tr>".len();
        }
        table_index += 1;
        search = tend;
    }

    Ok(TabularGroundingResult {
        schema_version: TABULAR_GROUNDING_SCHEMA_VERSION.to_owned(),
        source_sha256: sha256_hex(raw.as_bytes()),
        format: TabularFormat::Html,
        cells,
        numeric_tokens,
        footnotes,
    })
}

/// Ground PDF-layout token coordinates into deterministic table cells while preserving `LayoutBox`.
pub fn ground_layout_tables(doc: &LayoutDocument) -> Result<TabularGroundingResult, TabularError> {
    if doc.pages.is_empty() {
        return Err(TabularError::EmptyInput);
    }
    let defs = BTreeMap::new();
    let mut cells = Vec::new();
    let mut numeric_tokens = Vec::new();
    let mut footnotes = Vec::new();
    let mut canonical = String::new();

    for (table_index, page) in doc.pages.iter().enumerate() {
        let mut tokens = Vec::new();
        for block in &page.blocks {
            if !is_valid_box(block.box_) {
                return Err(TabularError::InvalidLayout);
            }
            for tok in &block.tokens {
                if !is_valid_box(tok.box_) {
                    return Err(TabularError::InvalidLayout);
                }
                tokens.push(tok);
            }
        }
        if tokens.is_empty() {
            continue;
        }
        tokens.sort_by(|a, b| {
            a.box_
                .y
                .total_cmp(&b.box_.y)
                .then_with(|| a.box_.x.total_cmp(&b.box_.x))
        });

        let mut rows: Vec<(f32, Vec<_>)> = Vec::new();
        for tok in tokens {
            if let Some((_, row)) = rows
                .iter_mut()
                .find(|(ry, _)| (tok.box_.y - *ry).abs() <= ROW_Y_TOLERANCE)
            {
                row.push(tok);
            } else {
                rows.push((tok.box_.y, vec![tok]));
            }
        }

        let mut col_anchors: Vec<f32> = Vec::new();
        for (_, row) in &rows {
            for tok in row {
                if !col_anchors
                    .iter()
                    .any(|&ax| (tok.box_.x - ax).abs() <= COL_X_TOLERANCE)
                {
                    col_anchors.push(tok.box_.x);
                }
            }
        }
        col_anchors.sort_by(f32::total_cmp);

        let mut headers_by_col: Vec<Vec<String>> = vec![Vec::new(); col_anchors.len()];
        for (row_index, (_, row)) in rows.into_iter().enumerate() {
            for tok in row {
                let col_index = col_anchors
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        (tok.box_.x - **a)
                            .abs()
                            .total_cmp(&(tok.box_.x - **b).abs())
                    })
                    .map_or(0, |(idx, _)| idx);
                let byte_start = canonical.len();
                canonical.push_str(&tok.text);
                let byte_end = canonical.len();
                canonical.push('\n');

                if row_index == 0 {
                    headers_by_col[col_index].push(tok.text.clone());
                }
                let cell = TableCellSpan {
                    table_index,
                    row_index,
                    col_index,
                    header_path: headers_by_col.get(col_index).cloned().unwrap_or_default(),
                    raw_text: tok.text.clone(),
                    byte_start,
                    byte_end,
                    page_number: Some(page.number),
                    page_bbox: Some(tok.box_),
                };
                if row_index > 0 {
                    extract_cell_tokens_and_footnotes(
                        &cell,
                        &defs,
                        &mut numeric_tokens,
                        &mut footnotes,
                    );
                }
                cells.push(cell);
            }
        }
    }

    Ok(TabularGroundingResult {
        schema_version: TABULAR_GROUNDING_SCHEMA_VERSION.to_owned(),
        source_sha256: sha256_hex(canonical.as_bytes()),
        format: TabularFormat::PdfLayout,
        cells,
        numeric_tokens,
        footnotes,
    })
}

pub const W3C_ANNOTATION_CONTEXT: &str = "http://www.w3.org/ns/anno.jsonld";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct W3cTextPositionSelector {
    #[serde(rename = "type")]
    pub kind: String,
    pub start: usize,
    pub end: usize,
    pub exact: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct W3cAnnotationTarget {
    pub source: String,
    pub selector: W3cTextPositionSelector,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct W3cAnnotationBody {
    #[serde(rename = "type")]
    pub kind: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct W3cAnnotation {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub motivation: String,
    pub body: W3cAnnotationBody,
    pub target: W3cAnnotationTarget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct W3cAnnotationPage {
    #[serde(rename = "@context")]
    pub context: String,
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub items: Vec<W3cAnnotation>,
}

/// Project grounded numeric tokens and footnote links as a W3C Web Annotation Data Model page.
///
/// Exact byte offsets match the source UTF-8 slice indexed by `TableCellSpan`.
pub fn to_w3c_web_annotations(
    result: &TabularGroundingResult,
    target_source_iri: &str,
) -> W3cAnnotationPage {
    let mut items = Vec::with_capacity(result.numeric_tokens.len() + result.footnotes.len());

    for (idx, tok) in result.numeric_tokens.iter().enumerate() {
        let exact = result
            .cells
            .iter()
            .find(|c| {
                c.table_index == tok.table_index
                    && c.row_index == tok.row_index
                    && c.col_index == tok.col_index
            })
            .map_or_else(|| tok.raw_number.clone(), |c| c.raw_text.clone());
        let label = match (tok.point_value, tok.lower, tok.upper) {
            (Some(p), Some(lo), Some(hi)) => format!("numeric:{p} [{lo}, {hi}]"),
            (Some(p), _, _) => format!("numeric:{p}"),
            _ => format!("numeric:{}", tok.raw_number),
        };
        items.push(W3cAnnotation {
            id: format!("{target_source_iri}#numeric-{idx}"),
            kind: "Annotation".to_owned(),
            motivation: "describing".to_owned(),
            body: W3cAnnotationBody {
                kind: "TextualBody".to_owned(),
                value: label,
            },
            target: W3cAnnotationTarget {
                source: target_source_iri.to_owned(),
                selector: W3cTextPositionSelector {
                    kind: "TextPositionSelector".to_owned(),
                    start: tok.byte_start,
                    end: tok.byte_end,
                    exact,
                },
            },
        });
    }

    for (idx, f) in result.footnotes.iter().enumerate() {
        let exact = result
            .cells
            .iter()
            .find(|c| {
                c.table_index == f.table_index
                    && c.row_index == f.row_index
                    && c.col_index == f.col_index
            })
            .map_or_else(|| f.symbol.clone(), |c| c.raw_text.clone());
        let value = match &f.definition_text {
            Some(def) => format!("footnote:{}:{def}", f.symbol),
            None => format!("footnote:{}", f.symbol),
        };
        items.push(W3cAnnotation {
            id: format!("{target_source_iri}#footnote-{idx}"),
            kind: "Annotation".to_owned(),
            motivation: "linking".to_owned(),
            body: W3cAnnotationBody {
                kind: "TextualBody".to_owned(),
                value,
            },
            target: W3cAnnotationTarget {
                source: target_source_iri.to_owned(),
                selector: W3cTextPositionSelector {
                    kind: "TextPositionSelector".to_owned(),
                    start: f.cell_byte_start,
                    end: f.cell_byte_end,
                    exact,
                },
            },
        });
    }

    W3cAnnotationPage {
        context: W3C_ANNOTATION_CONTEXT.to_owned(),
        id: format!("{target_source_iri}#tabular-grounding"),
        kind: "AnnotationPage".to_owned(),
        items,
    }
}
