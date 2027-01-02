# Release Candidate Checklist (`citeweft` Track 02)

## Pre-Release Verification

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo check --locked
cargo package --locked
sha256sum target/package/*.crate > target/package/SHA256SUMS
```

## Downstream Consumer Qualification (`sourceright`)

1. Pin `citeweft` in `sourceright/Cargo.toml` to the exact merged 40-char commit SHA.
2. Run `cargo update -p citeweft` and verify `cargo deny check` reports zero duplicate dependencies.
3. Run `sourceright` receiving tests (`cargo test --locked`) including `tests/quantitative_provenance.rs`.

## Rollback

Revert the consumer `Cargo.toml` and `Cargo.lock` commit to the prior exact `citeweft` revision SHA (`e9e85feee92ea12319e0c17d99b70129fa18dcbe`). No data migration or schema destruction is required.
