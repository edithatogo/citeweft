# P8 merge-conflict observer policy compatibility

Status: local native gates passed; hosted acceptance and receiving execution pending.

## Scope and acceptance contract

Add the read-only conflict observer and the smallest native policy adaptation needed to recognize its
already reviewed reusable job. No general trigger, timeout, permission or action-pin exclusion is
introduced.

Starting commit: `ab42daf5a68de93565d2ca2313e5cf4589ba4c50`

Starting tree: `318e08b6593caa07d6af82e87d0419ed7bcadef3`

- [x] Reserve the exact caller filename and require its immutable reviewed bytes.
- [x] Require the unchanged shared-source evidence and its 12-minute delegated timeout.
- [x] Reject changed jobs, steps, secrets, permissions, pins, trigger, concurrency, schedule, inputs and source evidence.
- [x] Run the actual native checker on positive and negative fixtures and compare the original workflow baseline.
- [ ] Pass all other applicable repository gates before integration.
- [ ] Observe a receiving-default-branch run before claiming this observer is deployed.

The native PowerShell harness previously required a local timeout in every workflow. It now accepts the
known delegated timeout only for the exact observer/source pair. The reserved observer filename rejects
all changed bytes before the original checks. Other workflow permission, concurrency,
persistent-credential and action-pin checks remain unchanged. The existing harness did not impose a
general pull_request_target ban; this change does not claim to add one.

## Exact source binding

- Standards revision: `815472862ddc38564816363f1d7d98a9a83306dd`.
- Caller: `.github/workflows/merge-conflict-reconcile.yml`.
- Caller SHA256: `dd7a3c925314a5f9ad4f33601e1b7963678e1dd56d84819a61847c69418ae530`.
- Shared source evidence: `.github/policy-evidence/merge-conflict-p8-reusable.yml` (1,998 bytes).
- Shared SHA256: `6d88a693cd681cbe03b426679deb68c1b780948c87e8467931eca636a46c90a4`.
- Shared Git blob: `8f05c4e0f48445c1c45da0027a9f3541a2dd49f2`.

[Reviewed central source](https://github.com/edithatogo/repository-standards/blob/815472862ddc38564816363f1d7d98a9a83306dd/.github/workflows/reusable-merge-conflict-reconcile.yml)

The source fixture is a byte-for-byte review capsule outside executable workflow discovery; the checker
reads and hashes it without executing it. Local digest agreement is not signature authentication or a new
central qualification. The exact caller has one reusable job, read-only contents and pull-request
permissions, no local checkout/steps and no inherited secrets. The shared job checks out only pinned
central source without persisted credentials, uses a 12-minute timeout and prepares at most two bounded
proposals. It grants no consumer execution, model, repository write, resolution publication or merge
authority.

Changing either source pin, any caller byte or the capsule requires explicit review and corresponding
tests; an updated runtime is never admitted just because its name matches. Existing event filters avoid
self-triggering. Serial concurrency can coalesce events and is not a guarantee of one run per event.

## Native verification

The genuine PowerShell 7.7.0 process ran 24 native positive/negative cases, then the complete
three-workflow harness passed. The original two-workflow baseline also passed. This is native execution,
not a reimplementation in Python.

```powershell
pwsh -NoLogo -NoProfile -NonInteractive -File scripts/test-merge-conflict-observer-policy.ps1
pwsh -NoLogo -NoProfile -NonInteractive -File scripts/check-workflow-harness.ps1
```

Portable PowerShell came from the official v7.7.0 release: the 76,881,682-byte Linux x64 archive SHA256
c89d9c682d2c403dfe726f3df948e359675235a5bd6fab535776de69729ca0cb agrees with both release metadata and
the official hashes.sha256 file. The version probe returned 7.7.0. This does not pin or replace the
repository hosted runner image.

Native command log SHA256 receipts:

- focused-regressions: `b050526f13687a3c00007ea2c8ea8dddc27a354edd49665c691f9105b3b10c7f` (exit 0).
- full-workflow-harness: `47294f784aa067290cb105220b02ab8403a75fae5188ff8b13c18ed2d60557f4` (exit 0).

Original checker failures were preserved before applying the compatibility fix. Negative cases include a
changed trigger plus a local timeout, which would otherwise satisfy the old generic checks; missing,
empty, oversized or altered shared evidence; inherited secrets; extra jobs/steps; write permissions;
mutable/noncentral pins; mismatched inputs; and unchanged unrelated policy controls. These fixtures
contain no consumer runtime or clinical/scientific inputs.

## Completed local Rust gate evidence

The full pinned checkout was tested with Rust/Cargo 1.100.1, rustfmt 1.11.0, clippy 0.1.100,
cargo-audit 0.23.0 and cargo-deny 0.22.2. Official distribution/archive checksums were verified before
using a disposable local prefix. No system installation or shell profile change was made; no
independent signature/build-provenance authentication is claimed.

- Native baseline/proposed receipt SHA256: `39c44226faf680e046314eb40e983d2a5ad1314d3ef0ca1062dc71517b6cee81`.
- Verified tool acquisition receipt SHA256: `48e4eb463a464f2d483db8437d9a61bde5b15453bb1ca66643a13c9889e8e41a`.
- Tested source tree: `acee8312e415fb679534f3c82bfa4f7065f77508`.

The subsequent source difference records these results in this maintenance note only. Rust sources,
tests, Cargo manifest/lock, policy code, caller and source capsule are unchanged. This is evidence for
local checks, not a production-accuracy, licence-clearance, release or deployment attestation.

## Ownership and remaining gates

Fresh default-head and complete open-PR head/file inventories matched the retained source snapshot. None
owns these prepared paths. Existing application, dependency, workflow-upgrade, scientific and shared
Conductor records retain their owners. This isolated record does not advance another task or waive any
gate.

All six CONTRIBUTING local gates now pass on both the unchanged base and the prepared caller/policy
source: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked`, `cargo check --locked`, `cargo audit` and `cargo deny check`. The Rust suite ran
21 local synthetic-fixture tests with zero failures and no ignored tests. The audit scanned 24 locked
crate dependencies against 1,596 RustSec advisories; cargo-deny passed advisories, bans, licences and
sources. Both security tools used RustSec database commit
`9f3c50ad6a9b0dd1c74c5a15e16df52c7e29604c`. No real model weights, external extraction backend or live
service request was used. This supplies the local prerequisites for a reviewable source proposal;
required hosted checks, independent source review and receiving execution remain integration gates.
Neutral extraction, GROBID compatibility, downstream migration and production-accuracy claims remain
unchanged.

The native policy regression scripts are retained as explicit commands. Closer also invokes its
regression from the existing Makefile contracts target. Citeweft and DNZ keep their existing
workflow-owned caller commands unchanged; the new regression commands are locally verified and are not
represented as already executed by hosted CI.

Rollback removes the observer caller and its narrow compatibility adaptation after normal source review.
No data publication, upstream transfer, production service, model deployment or release is performed by
this proposal.
