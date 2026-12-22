## What this changes

<!-- One or two sentences. Which crate(s), and why. -->

## Checklist

- [ ] `cargo fmt --all --check` (no diff)
- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- [ ] `cargo test --workspace --all-features`, `--no-default-features`, and default features
- [ ] `cargo hack check -p who-fic --feature-powerset --exclude-features full --group-features icd-api,fake,cli --all-targets`
- [ ] `cargo hack check -p who-fic --each-feature --all-targets`
- [ ] `cargo hack check -p who-fic-core --feature-powerset --all-targets`
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`
- [ ] `cargo audit --deny warnings`
- [ ] `cargo deny check`
- [ ] Rustdoc examples added/updated for new or changed public items
- [ ] Matching `specs/*.md` file updated, if this changes documented
      behavior
- [ ] No WHO classification *content* (titles, descriptions, full tabular
      lists) added — see [CONTRIBUTING.md](../CONTRIBUTING.md) and
      [specs/architecture.md](../specs/architecture.md)

## Related issue

<!-- Closes #... , or "n/a" -->
