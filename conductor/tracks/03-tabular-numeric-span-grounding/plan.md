# Implementation Plan

- [ ] Define neutral `TableCellSpan`, `NumericIntervalToken`, and `FootnoteMarkerLink` types in `citeweft`'s layout/token IR with exact UTF-8 byte-offset and header-lineage fields.
- [ ] Add deterministic table-cell and footnote-marker grounding across HTML, Markdown, and PDF-layout token streams without mutating raw source bytes.
- [ ] Add synthetic golden fixtures for multi-header statistical tables, confidence intervals, suppression/caution markers, and round-trip byte-span verification.
- [ ] Expose additive downstream contract fixtures for `sourceright` (`111-quantitative-table-claim-provenance`), `searchright` (`44-tobac-living-evidence-transport`), and `tobac` (`F01`).

## Optional local extraction challenger — 23 December 2026

Proposed refinement to Track 03, not a prerequisite for the existing deterministic span-grounding tasks. Reuse [models_lang C1–C7](https://github.com/edithatogo/models_lang/pull/33) and the proposed [Repository Standards qualification profile](https://github.com/edithatogo/repository-standards/pull/656). Consider LFM3-VL-2B with a separately qualified DFlash2 or DSpark drafter only after a measurable page/layout extraction gap and upstream runtime/rights acceptance.

- Compare deterministic layout/token extraction and the unaccelerated target against the optional accelerated arm on frozen synthetic or rights-cleared tables, footnotes, reading order and source-linked entities. Record field accuracy, span fidelity, omissions, abstentions, schema errors, latency and cost per correctly grounded field.
- Keep page coordinates, header ancestry, numeric units, uncertainty, suppression and byte-span evidence authoritative. Model-proposed content must remain explicitly labelled, independently checkable, and never rewrite source or infer missing values.
- Any admitted optional interface must be versioned, disabled by default, fail closed on unverified source evidence and missing runtime, and preserve existing downstream Sourceright/SearchRight/TOBAC contracts. Reuse upstream qualification receipts; do not bundle weights or duplicate the hardware harness.

Planning only. Existing acceptance, one-writer ownership and independent agent-panel review remain open; no model execution, new dependency or source/receiving acceptance is implied.
