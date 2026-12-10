# Security policy

## Reporting a vulnerability

Report privately through GitHub's private vulnerability reporting:
<https://github.com/who-fic-rust/who-fic-rust/security/advisories/new>.
Do not open a public issue for a suspected vulnerability.

Include the affected crate and version, what an attacker can do, and the
smallest input or steps that show it. Expect an acknowledgement within
7 days. A fix is released as a patch version of each affected crate and
announced in [CHANGELOG.md](CHANGELOG.md) and a GitHub security advisory.

## Supported versions

Only the latest published version of each crate receives fixes. The
crates are pre-1.0; see [CHANGELOG.md](CHANGELOG.md) for current versions.

## Scope

- The six parsing crates do no networking and no cryptography; malformed
  input that panics, hangs or exhausts memory is in scope.
- `who-fic-icd-api` talks to WHO's ICD-API over TLS (rustls with the
  `aws-lc-rs` provider; see "Cryptography" in
  [specs/architecture.md](specs/architecture.md)). Credential handling and
  response decoding are in scope; WHO's own services are not.
- Dependency advisories are tracked with `cargo audit` and `cargo deny`
  in CI.
