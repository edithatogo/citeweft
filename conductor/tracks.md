# Tracks

## [x] Track: Initial neutral extraction split

Implemented the audited neutral module inventory, independent crate metadata,
Conductor context, and local validation baseline.

Folder: `tracks/01-initial-neutral-extraction-split/`

---

## [ ] Track: Independent release and downstream compatibility

Prove independent CI/security/package/release evidence and migrate downstream
adapters only after an immutable candidate release and rollback plan.

Folder: `tracks/02-independent-release-and-downstream-compatibility/`

---

## [x] Track: Tabular numeric and footnote span grounding

Implemented neutral `src/tabular.rs` (`TableCellSpan`, `NumericIntervalToken`,
`FootnoteMarkerLink`) with Markdown, HTML, and PDF-layout token grounding,
exact UTF-8 byte spans, `fixtures/tabular-grounding-contract.v1.json`, and
integration tests.

Folder: `tracks/03-tabular-numeric-span-grounding/`
