# Audit follow-ups

Requirements that come from the [audit of 2026-12-22](../../docs/audits/2026-12-22.md). Tasks are in [tasks.md](../../tasks.md), Phase 21.

**Status:** all done. AUD-6 and AUD-7 change `who-fic-icd`, so their branch is merged after the 0.6.1 releases are published. The crate specifications in [specs/](../../specs/index.md) describe what the code does today and stay authoritative until a requirement ships. Whoever implements one updates the named crate specification in the same commit and marks the requirement done here.

## API client (`specs/who-fic-icd-api.md`)

- **AUD-1 (done). Timeouts (audit A1).** The default HTTP client MUST have a connect timeout and a total request timeout, both for API and token requests. The builder MUST let the caller change them. A client supplied through `http_client` keeps its own settings, and the rustdoc says so. *Test:* a server that accepts connections and never answers produces an error within the configured time, on the API endpoint and on the token endpoint.
- **AUD-2 (done). No token redirects (audit A2).** The token request MUST NOT follow a redirect. A 3xx response is `IcdApiError::Auth`. *Test:* a 307 to a second server leaves that server with no requests. *Decided:* the rule covers the default client. The rustdoc of `http_client` tells hosted callers to set `redirect::Policy::none()`.
- **AUD-3 (done). Rejected token (audit A3).** In hosted mode, a 401 from the API MUST discard the token that was sent, fetch a new one, and retry the request once. A second 401 is returned as `IcdApiError::Status`. The cached token is discarded only if it is still the rejected one. *Test:* a token rejected once leads to two token requests and a success; a permanent 401 leads to exactly one retry; concurrent rejections lead to one refresh. Local mode never retries.
- **AUD-4 (done). Simplified codes (audit A4).** `CodeInfo` MUST expose `simplifiedCode` and `simplifiedStemCode` as optional strings. The specification MUST state what happens to an array field that does not hold strings, and to a null `code`. *Test:* a synthetic response with both fields, with neither, and with null values.
- **AUD-5 (done). Path segments (audit A9).** An empty, `.` or `..` path segment MUST be rejected before any request is sent. *Test:* each value, for each public method that takes a path segment, sends nothing.

- **AUD-15 (done). Residual categories (audit A18).** The client MUST reach WHO's `other` and `unspecified` residual endpoints. *Test:* both paths.
- **AUD-16 (done). Search codes (audit A19).** A search hit MUST expose `theCode`. *Test:* present and absent.
- **AUD-17 (done). Null text (audit A20).** A null `@value` MUST NOT fail decoding. *Test:* null, absent and present.

## Import adapters and parsers

- **AUD-6 (done). Extension codes (audit A5; `specs/who-fic-icd.md`, `specs/who-fic-linearization.md`).** `Icd11LinearizationIndex::from_rows_checked` MUST report a valid `ExtensionCode` differently from a malformed code. A title lookup by `ExtensionCode` is a separate, optional step. *Test:* one stem row, one extension row and one malformed row give an entry, an extension report and an `InvalidCode` report.
- **AUD-7 (done). ICD-10 diagnostics (audit A11; `specs/who-fic-icd.md`, `specs/who-fic-claml.md`).** `Icd10ClamlIndex` MUST offer a checked constructor that reports skipped and duplicate codes. The ClaML specification MUST state one rule for `SuperClass`, `SubClass` and `ModifiedBy` elements that lack a `code`. *Test:* a block range, a compact code and a duplicate are each reported.
- **AUD-8 (done). Broken TSV line (audit A13; `specs/who-fic-linearization.md`).** After `UnterminatedQuotedField` the reader MUST end iteration. *Test:* a quoted title holding a line break yields one error and no rows after it.
- **AUD-9 (done). ClaML text blocks (audit A7; `specs/who-fic-claml.md`).** Text from adjacent block elements in a label MUST be separated. Inline elements add no separator. *Decided:* one space; the crate specification lists the blocks. *Test:* two `Para` elements, and inline markup inside a word.
- **AUD-10 (done). ClaML root (audit A10; `specs/who-fic-claml.md`).** A root element whose local name is not `ClaML` MUST be an error. This changes specified behavior, so it needs a minor release. *Test:* an HTML document is rejected; a namespaced `ClaML` root is accepted. *Decided:* input without a root is an error too.
- **AUD-11 (done). Input limits (audit A12; both parser specifications).** The TSV reader MUST limit line length, and the ClaML documentation MUST show how to limit input size. The limits are declared under the [checked arithmetic policy](../rust-checked-arithmetic/index.md). *Test:* a line at the limit passes and one byte more fails without buffering the rest.

## Checks

- **AUD-12 (done). Coverage floor (audit A6; `specs/architecture.md`).** Workspace line coverage MUST be at least 99%, measured with all features and without doctests, and CI MUST fail below that. Lines that cannot be reached are left uncovered rather than excluded.
- **AUD-13 (done). Fuzz targets (audit A8; [test optimizations](../tests/optimizations/index.md)).** CI MUST compile `fuzz/` on every push and run each target briefly on a schedule. `bin/ci-changes` MUST set `fuzz=true` when a crate that `fuzz/` depends on changes.
- **AUD-14 (done). Advisories (audit A14; `specs/architecture.md`).** `cargo audit` and `cargo deny check` MUST also run on a weekly schedule. Workflows MUST declare their permissions and pin actions to commit hashes. The release workflow MUST test the tagged commit before attaching binaries.
- **AUD-18 (done). Missing assertions (audit A21).** Tests MUST fail for each surviving mutant that audit A21 lists, unless the mutant behaves the same as the original.
- **AUD-19 (done). Commit signing (audit A22).** `bin/test-ci-local` MUST pass when the user's signing key is locked. *Test:* run it with an unusable signing key in the global Git configuration.
