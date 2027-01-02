# Implementation Plan

GitHub issue: https://github.com/edithatogo/citeweft/issues/3

- [x] Add CI for format, clippy, tests, locked check, audit, and deny.
- [x] Add independent package and release checks.
- [x] Add independent fixtures and benchmark baselines.
- [x] Rehearse a path-preserving split of the committed neutral slice and
  compare representative logs and file hashes. Older Sourceright history is
  not claimed because the neutral files were previously untracked.
- [ ] Publish an immutable candidate release with checksums and rollback notes.
- [ ] Migrate Sourceright adapters only after downstream compatibility proof. (`citeweft::tabular` consumption was qualified in `edithatogo/sourceright#195` at `b29648b11bd798183f586819e7234e1285cb332a` pinning `citeweft` `a189f5abeafdb1b3bcfc805e97bbfdead7014846` with zero duplicate deps and 26/26 green CI, and `citeweft::numeric_group` delegation was qualified earlier; full migration of remaining legacy Sourceright parsers remains open.)

## Bounded robustness candidate — 14 December 2026

Base: `58d2cec85d5c6c973ebc91fff64c3f6dce48c92c`. This slice rejects invalid
automatic-routing calibration values and exposes the existing numeric-callout
grammar for reuse by Sourceright. It does not qualify a release or a neural
model. Source and tests are synthetic and network-free.

- [x] Add source and regression tests rejecting non-finite/out-of-range scores and invalid automatic thresholds;
  preserve manual routing and explicit fallback behavior.
- [x] Add a shared numeric group API and regression tests with explicit member limits and em-dash
  policy; preserve CiteWeft's 256-member, hyphen/en-dash behavior and byte spans.
- [x] Run focused regressions and existing format, Clippy, locked test/check
  gates at the exact candidate head.
- [x] Qualify the actual Sourceright dependency lock and receiving checks before
  replacing its parser. Keep its 1,000-member bound and em-dash support explicit. (`sourceright` `b29648b11bd798183f586819e7234e1285cb332a`, `cargo deny`, `cargo audit`, and 3-OS CI passed.)

Open PR #24 owns additional Unicode/CRLF reference-span tests. This slice leaves
that test region intact. Sourceright PR #162 owns shared public-provider planning;
numeric extraction reuse remains a separate CiteWeft boundary. Rollback is a
revert of this slice and restoration of the prior exact consumer pin.

Execution evidence: Cargo and rustc are unavailable in the editing environment.
Ordinary [CI run 49297022859](https://github.com/edithatogo/citeweft/actions/runs/49297022859)
passed at `8eca252866de1b16ef9671309c84391ac0732309`: formatting, Clippy,
27 tests, locked check, candidate packaging, workflow harness and audit/deny.
The [privacy run](https://github.com/edithatogo/citeweft/actions/runs/49297022879)
also passed at that head. No dependency or lockfile changes are made.
Sourceright adoption is blocked on genuine locked qualification: this base uses
sha2 0.11, its consumer still uses sha2 0.10, and the consumer's existing duplicate
dependency gate must remain intact. Sourceright PR #166 owns that dependency
upgrade. The API remains a producer candidate until those consumer checks pass.

