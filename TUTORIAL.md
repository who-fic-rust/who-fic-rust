# Tutorial: WHO-FIC-Rust

A guided walkthrough of the library crates, in the order you'd actually
reach for them. Each per-crate `README.md` has a terser "here's the API"
snippet; this ties them together with the reasoning in between. For the
authoritative details behind every example here, see the matching file in
[specs/](specs/index.md).

## 1. Pick your dependency

If you only need one classification, depend on its crate directly:

```toml
[dependencies]
who-fic-icd = "0.10"   # or who-fic-icf, who-fic-ichi
```

If you need more than one, or want the shared `Classification`/`FicError`
vocabulary, depend on `who-fic` instead. It is a thin wrapper: each crate
is re-exported behind a feature (`claml`, `linearization`, `icd-api`,
`fake`, `cli`, or `full`), and the shared types come from `who-fic-core`:

```toml
[dependencies]
who-fic = "0.10"   # icd + icf + ichi all enabled by default
```

```rust
use std::str::FromStr;
use who_fic::icd::icd11::Icd11Code;   // == who_fic_icd::icd11::Icd11Code
```

The rest of this tutorial uses each subcrate's own path
(`who_fic_icd::...`) for clarity; swap in `who_fic::icd::...` etc. if
you're using the umbrella crate.

## 2. Parse and validate a code

Every classification code type in this workspace follows the same shape:
construct only via `FromStr`/`TryFrom<&str>` (never a bare constructor —
an `Icd11Code` that exists is guaranteed syntactically valid), format back
via `Display`/`as_str()`.

```rust
use std::str::FromStr;
use who_fic_icd::icd11::Icd11Code;

let code = Icd11Code::from_str("8b20").unwrap();  // case-insensitive input
assert_eq!(code.as_str(), "8B20");                // canonical uppercase
assert_eq!(code.to_string(), "8B20");

// Malformed input is a typed error, not a panic:
let err = Icd11Code::from_str("8I20").unwrap_err();  // 'I' never appears in ICD-11
```

This is true for `who_fic_icd::icd10::Icd10Code`, `who_fic_icf::IcfCode`,
`who_fic_ichi::IchiCode`, and the smaller types each crate builds on top
of (`who_fic_icd::icd11::ExtensionCode`, `who_fic_ichi::{Target, Action,
Means}`, ...). See `specs/architecture.md`'s "Code-type conventions" for
the full, exact list of traits every code type implements.

## 3. Navigate hierarchy

ICF codes form an explicit chapter → fourth-level tree; navigate it
without any data file, since the hierarchy is encoded in the code's own
digit structure:

```rust
use std::str::FromStr;
use who_fic_icf::{Component, IcfCode};

let code = IcfCode::from_str("b28010").unwrap();   // fourth level
assert_eq!(code.component(), Component::BodyFunctions);
assert_eq!(code.parent().unwrap().as_str(), "b2801");  // third level
assert_eq!(code.chapter().as_str(), "b2");             // straight to chapter
assert!(code.chapter().is_ancestor_of(&code));
assert_eq!(
    code.ancestors().map(|c| c.as_str().to_owned()).collect::<Vec<_>>(),
    vec!["b2801", "b280", "b2"]
);
```

ICD-10 and ICD-11 codes carry chapter membership too, though the mapping
is a lookup table (WHO's chapter-to-category-range table) rather than
something derivable from the code's digits alone:

```rust
use std::str::FromStr;
use who_fic_icd::icd10::Icd10Code;

let code = Icd10Code::from_str("I63.9").unwrap();
let chapter = code.chapter();   // Option: some codes are in reserved,
                                 // unassigned ranges — see specs/who-fic-icd.md
```

## 4. Build richer codes: qualifiers and axes

ICF codes are usually paired with a qualifier — and the qualifier's
*shape* depends on which of the four components the code belongs to
(body functions get one digit; environmental factors get a barrier-or-
facilitator distinction via `.`/`+`). The type system enforces this, so a
malformed combination is a parse error, not a runtime surprise:

```rust
use std::str::FromStr;
use who_fic_icf::QualifiedIcfCode;

assert!(QualifiedIcfCode::from_str("b280.2").is_ok());   // one digit: fine for 'b'
assert!(QualifiedIcfCode::from_str("s730.357").is_ok()); // positional nature & location for 's'
assert!(QualifiedIcfCode::from_str("e150.2").is_ok());   // barrier
assert!(QualifiedIcfCode::from_str("e150+2").is_ok());   // facilitator
assert!(QualifiedIcfCode::from_str("b280+2").is_err());  // '+' invalid outside 'e'
```

ICHI codes are always three axes (Target, Action, Means) composed with
dots; build one from parts or parse the dotted form directly:

```rust
use std::str::FromStr;
use who_fic_ichi::{Action, IchiCode, Means, Target};

let code = IchiCode::from_str("KAB.DB.AD").unwrap();
assert_eq!(code.target().as_str(), "KAB");

let same_code = IchiCode::from_parts(
    Target::from_str("KAB").unwrap(),
    Action::from_str("DB").unwrap(),
    Means::from_str("AD").unwrap(),
);
assert_eq!(code, same_code);
```

## 5. Add titles: the data-loading features (optional)

Everything above works with zero data files — it's pure syntax. To answer
"what is `1A00` actually *called*," you need WHO's own data, which this
project deliberately does not bundle (see `specs/architecture.md`'s
licensing section). Instead, enable a crate's `linearization` or `claml`
feature, download the matching export yourself from WHO, and build an
in-memory index from it.

**Getting the file, for ICD-11/ICF/ICHI** (verified steps, as of this
writing):

1. Go to <https://icd.who.int/dev11/downloads> ("Download Area").
2. Download the "Simplified Linearization Output" ZIP for whichever
   classification you need: `LinearizationMiniOutput-MMS-en.zip` for
   ICD-11, `LinearizationMiniOutput-ICF-en.zip` for ICF,
   `LinearizationMiniOutput-ICHI-en.zip` for ICHI.
3. Unzip it — each contains a `.txt` (what `who-fic-linearization` parses)
   and an `.xlsx` (not something this crate reads; ignore it).

**Getting the file, for ICD-10**: ClaML exports are distributed by WHO
and by national classification authorities (e.g. Germany's BfArM), and
exactly where/how varies more than the ICD-11/ICF/ICHI case above — check
`specs/who-fic-claml.md` and WHO's own ICD-10 pages for current links
rather than trusting a fixed URL here, since this hasn't been verified as
precisely as the download-area steps above.

```toml
[dependencies]
who-fic-icd = { version = "0.10", features = ["linearization"] }
who-fic-linearization = "0.6"
```

```rust
use std::fs::File;
use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
use who_fic_linearization::LinearizationReader;

// Downloaded yourself from https://icd.who.int/dev11/downloads
// (LinearizationMiniOutput-MMS-en.zip -> the .txt inside it).
let file = File::open("LinearizationMiniOutput-MMS-en.txt").unwrap();
let reader = LinearizationReader::from_reader(file);
let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
// Or use `from_rows_checked(reader, |issue, row| { ... })` to inspect skipped/duplicate rows.

let code = "1A00".parse().unwrap();
println!("{:?}", index.title(&code));   // Some("Example category")
```

`who-fic-icd`'s `icd10::claml` module works the same way against a ClaML
XML file instead. All four data-loading index types across the three
classification crates share one shape — see `specs/architecture.md`'s
"Data-loading index conventions" for the full method list (`title`,
`get`, `iter`, `IntoIterator`, `len`, `is_empty`) and iteration-order
guarantee.

## 6. Ask WHO directly: the live API client (optional)

For anything the export-file approach can't answer — a code's current
status, a live search, WHO's postcoordination axis breakdown for a
cluster code — `who-fic-icd-api` talks to WHO's own ICD-API. This is the
only crate that makes network calls. For a local deployment, use
`IcdApiClient::local("http://localhost:8080").build()`. The hosted
example uses credentials from <https://icd.who.int/icdapi>.

```rust
use std::str::FromStr;
use who_fic_icd::icd11::Icd11Code;
use who_fic_icd_api::IcdApiClient;

async fn example() -> Result<(), Box<dyn std::error::Error>> {
    let code = Icd11Code::from_str("1A00").unwrap();   // validated locally, offline

    let client = IcdApiClient::builder("my-client-id", "my-client-secret").build();
    let info = client.code_info_typed("2024-01", "mms", &code).await?;
    println!("{:?}", info.id);
    Ok(())
}
```

The same example is available in
[`who-fic-icd-api/examples/lookup_code.rs`](who-fic-icd-api/examples/lookup_code.rs)
and also accepts a quoted cluster. Pass the MMS release as the second
argument or omit it to use `2024-01`. This also works with
[`search_and_traverse`](who-fic-icd-api/examples/search_and_traverse.rs),
which takes a quoted search query in place of a code.
Both API examples reject mixed settings. For hosted access, unset
`WHO_ICD_API_BASE_URL`. For an unauthenticated local deployment, unset
`WHO_ICD_API_CLIENT_ID` and `WHO_ICD_API_CLIENT_SECRET` first.

```sh
WHO_ICD_API_CLIENT_ID=... WHO_ICD_API_CLIENT_SECRET=... \
    cargo run --example lookup_code -p who-fic-icd-api -- 1A00
WHO_ICD_API_BASE_URL=http://localhost:8080 \
    cargo run --example lookup_code -p who-fic-icd-api -- 'DD51&XK8G/ME24.2&XT5R' 2025-01
```

The local parser checks the cluster's syntax. The API can still reject a
combination for the requested release. On success, the example prints
the resolved code and the axes the API returned.

## Where to go next

- [specs/index.md](specs/index.md) — the full specification, one file per
  crate.
- Each crate's own `README.md` — a shorter reference for that crate
  alone, and the fastest way to find its `examples/` directory (every
  crate has more than one runnable example beyond what's shown here —
  ICD-11 postcoordination clusters, ICF hierarchy walks, ICHI axis
  composition, streaming a linearization export, walking ClaML hierarchy
  by reference, searching the live API).
- [FAQ.md](FAQ.md) — answers to specific "does this crate do X" questions
  that don't fit a walkthrough.
- [CONTRIBUTING.md](CONTRIBUTING.md) — if you want to change one of these
  crates rather than just use it.

## Command line and fake data

The `who-fic` command prints fake records: valid code syntax with invented
titles, never WHO content.

macOS and Linux, with [Homebrew](https://brew.sh):

```sh
brew install who-fic-rust/tap/who-fic
```

Debian and Ubuntu (`amd64`, `arm64`), with APT:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://who-fic-rust.github.io/who-fic-rust/apt/who-fic.asc | sudo tee /etc/apt/keyrings/who-fic.asc >/dev/null
echo "deb [signed-by=/etc/apt/keyrings/who-fic.asc] https://who-fic-rust.github.io/who-fic-rust/apt stable main" | sudo tee /etc/apt/sources.list.d/who-fic.list >/dev/null
sudo chmod 0644 /etc/apt/keyrings/who-fic.asc /etc/apt/sources.list.d/who-fic.list
sudo apt update
sudo apt install who-fic
```

The APT repository currently serves who-fic 0.5.0. For 0.6.0, download the
`.deb` from the releases page and run `sudo apt install ./<FILE>.deb`.

Windows, with [winget](https://learn.microsoft.com/windows/package-manager/winget/):

```sh
winget install who-fic
```

The winget package is not in Microsoft's repository yet. Until it is, download
the Windows zip from the [releases page](https://github.com/who-fic-rust/who-fic-rust/releases)
or use the PowerShell installer below.

Windows (`x64` and `arm64`), with [Chocolatey](https://chocolatey.org):

```powershell
choco install who-fic
```

The Chocolatey package is not in Chocolatey's community repository yet. Until it
is, install the `.nupkg` attached to the [releases page](https://github.com/who-fic-rust/who-fic-rust/releases),
download the Windows zip, or use the PowerShell installer below.

Windows (`x64` and `arm64`), with [Scoop](https://scoop.sh) (SHA-256 verified):

```powershell
scoop bucket add who-fic-rust https://github.com/who-fic-rust/who-fic-rust
scoop install who-fic-rust/who-fic
```

Shell installer (macOS and Linux, `arm64` and `x86_64`, SHA-256 verified):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.sh | sh
```

PowerShell installer (Windows, `x64` and `arm64`):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.ps1 | iex"
```

This script does not verify checksums. For SHA-256 verification, use Scoop,
or download the `.zip` from the releases page and check it against its
`.sha256` file.

With [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall who-fic-cli
```

Any platform, with Rust 1.99 or later:

```sh
cargo install who-fic-cli
```

Check the syntax of codes, given as arguments or one per line on stdin:

```sh
who-fic check 8b20 KAB.DB.AD
cut -f1 codes.tsv | who-fic check --kind icd11
```

It prints the canonical form of each code, or why it is invalid, and exits with
status 1 if any is invalid. It cannot tell whether WHO assigns a code; for that,
load a WHO export as shown above.

Print fake records. Without `--seed` each run differs, and prints the seed that
repeats it:

```sh
who-fic fake --kind icd11 --count 3 --seed 42
```

The same generator is the `who-fic-fake` library
([specification](specs/who-fic-fake.md)).
