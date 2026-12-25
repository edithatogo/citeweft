# Renovate single-updater migration — 17 December 2026

This bounded maintenance package implements CiteWeft's part of
[repository-standards #2](https://github.com/edithatogo/repository-standards/issues/2).
Its base is `9f3b7d50e291c0aa3a6893e79cb543dd2bb7e70f`.
It does not qualify an independent release, downstream migration, or the
account-wide provider entitlement and installation scope.

## Existing provider evidence and removal order

The Renovate-authored [dashboard #31](https://github.com/edithatogo/citeweft/issues/31)
was inspected on 17 December; its last provider update was
`2026-12-13T21:52:59Z`. It reports no onboarding, configuration or lookup errors.
Actual Renovate updates [#35](https://github.com/edithatogo/citeweft/pull/35),
[#36](https://github.com/edithatogo/citeweft/pull/36) and
[#37](https://github.com/edithatogo/citeweft/pull/37) were already merged on
12–13 December, before this proposed Dependabot configuration removal.

| Dependency surface | Existing bot observation |
| --- | --- |
| `Cargo.toml` and its lock | `cargo`, four declared dependencies |
| `.github/workflows/ci.yml` | `github-actions`, all 12 action references |
| `.github/workflows/privacy-secrets.yml` | `github-actions`, two of three action references and Ubuntu runner; managed exception below |
| `.gitmodules` | `git-submodules`, Conductor submodule |
| `rust-toolchain.toml` | `rust-toolchain`, stable Rust channel |

The removed `.github/dependabot.yml` declared only Cargo and GitHub Actions.
Renovate's hosted dashboard covers the Cargo declarations and 14 of 15 action
reference occurrences. The remaining action is an explicit centrally managed
pin, not an automatically tracked Renovate dependency:
`edithatogo/repository-standards/.github/actions/privacy-secrets@985503bc8eae58e7d6ef36a6e5427d0077e0193c`.

The [shared privacy standard at `f5ddb9438ee5fcd2583fb256549cc3a477a1d3af`](https://github.com/edithatogo/repository-standards/blob/f5ddb9438ee5fcd2583fb256549cc3a477a1d3af/docs/privacy-secrets-standard.md)
assigns its updates to behavioral tests, checksum/hash-lock review, a canary
and explicit consumer-pin updates. Its source blob is
`d070b010af277fde79d0afb7e8b253768e08411f`. That central qualification process
remains the owner of this immutable pin. Neither a floating branch annotation
nor a newly enabled automatic digest update is introduced here.

Renovate's [GitHub Actions manager](https://docs.renovatebot.com/modules/manager/github-actions/)
disables bare SHAs without version information by default. The pinned
44.166.0 extractor source records this as `unversioned-reference`, consistent
with the observed dashboard omission. A workflow appearing in the dashboard
does not establish coverage of every reference inside it. This bounded
retirement records the managed-pin exception and does not claim complete
automatic dependency coverage. The repository continues to inherit the
canonical `github>edithatogo/renovate-config` preset.

The earlier five-manifest inventory was incomplete: `.pre-commit-config.yaml`
also contains updateable hook revisions. This package explicitly enables the
optional `pre-commit` manager. Its first actual hosted extraction is a separate
receiving check; the historical dashboard is not evidence for that addition.
No dashboard update or complete manager coverage is claimed in advance.

## Coherent Cargo updates and existing PR disposition

Renovate [#40](https://github.com/edithatogo/citeweft/pull/40) and
[#41](https://github.com/edithatogo/citeweft/pull/41) independently fail the
unchanged duplicate-dependency gate: upgrading only one derive dependency
leaves both Syn 2 and Syn 3 in the lockfile. Their audits passed; the failure
is `cargo deny`'s duplicate ban, not a waived vulnerability.

The combined lockfile was generated with native Cargo:

```sh
cargo update -p serde --precise 1.0.230
cargo update -p thiserror --precise 2.0.21
```

It updates Serde/Core/Derive to 1.0.230, Thiserror/Impl to 2.0.21 and retains
one Syn at 3.0.10. No package name is added or removed relative to the base;
the Cargo manifest, extraction code and `deny.toml` remain unchanged.
The generated lock blob is `5ea0a2844f287d57668279b987a58bdfa1189e9c`.
Renovate groups these two direct dependencies for subsequent updates so the
same independently blocked pair is not repeatedly proposed.

Dependabot [#39](https://github.com/edithatogo/citeweft/pull/39) contains the
same lockfile as Renovate #40. Dependabot
[#13](https://github.com/edithatogo/citeweft/pull/13) updates Thiserror to the
same 2.0.21 but uses the older Syn 3.0.6; it is superseded by this qualified
combined resolution, not asserted to be byte-identical. All four existing
PRs remain open until this combined replacement is received and its lockfile
and successful checks are verified. Open #22, #24 and #30 retain their
independent owners and acceptance conditions.

## Validation and receiving acceptance

Local Rust 1.100.1: format, Clippy with warnings denied, locked check and all
27 tests passed. `cargo tree --locked --duplicates --target all` reports no duplicates.
`cargo package --locked --allow-dirty` built and verified the candidate.
Cargo Audit 0.23.0 loaded 1,651 advisories and passed over the 24 locked crate
dependencies; Cargo Deny 0.22.3 passed advisories, bans, licenses and sources.
The initial audit-tool compilation was interrupted by executor recovery.
The completed local checks used official release binaries whose archive
SHA-256 values were verified against GitHub's release metadata. That interrupted
build is preserved as an incomplete attempt, not a passing test.

The shared workflow's pinned Renovate 44.166.0 baseline accepts this candidate
with its strict repository-config validator. This does not establish the
current hosted Renovate version.
Its local optional RE2 module was unavailable and fell back to RegExp; no
new regular expression is introduced here, and regex qualification is not
claimed. The native pre-commit extractor also detected both declared hook
repositories and their revisions. The initial npm installation was killed
with exit 137 and its failed attempt is preserved. Native hosted provider
checks remain authoritative.

- [ ] Verify current candidate source through independent review.
- [ ] Pass all five native hosted checks at the exact receiving candidate.
- [ ] Verify the receiving lock blob and absence of Dependabot version-update configuration.
- [ ] Dispose each superseded PR using the receiving commit and its actual dependency resolution.
- [ ] Observe a fresh Renovate dashboard including the newly enabled hooks.

GitHub account settings, security alerts, App permissions, credentials and
paid services are not changed by this package. Account-wide acceptance stays
with repository-standards #2. Rollback restores the prior configuration and
lockfile from the recorded base through an ordinary reviewed revert.
