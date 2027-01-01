//! Command-line interface for the WHO Family of International Classifications
//! (FIC). The binary is `who-fic`; this library holds its logic. See
//! `specs/who-fic-cli.md` in the repository.
//!
//! ```
//! use clap::Parser;
//!
//! let cli = who_fic_cli::Cli::parse_from(["who-fic", "fake", "-n", "1", "-s", "7"]);
//! let (mut out, mut err) = (Vec::new(), Vec::new());
//! who_fic_cli::run(&cli, &mut std::io::empty(), &mut out, &mut err).unwrap();
//! assert!(out.starts_with(b"kind\tcode\ttitle\n"));
//! ```

#![warn(missing_docs)]

mod check;

use std::fmt;
use std::io::{self, BufRead, Write};

use clap::{Args, Parser, Subcommand, ValueEnum, builder::PossibleValuesParser};
use who_fic_fake::{Fake, FakeError, Kind, MAX_COUNT, Record, UnknownKindError};

/// The `who-fic` command line.
///
/// ```
/// use clap::Parser;
///
/// assert!(who_fic_cli::Cli::try_parse_from(["who-fic", "fake"]).is_ok());
/// ```
#[derive(Debug, Parser)]
#[command(name = "who-fic", version, about, long_about = None)]
pub struct Cli {
    /// What to do.
    #[command(subcommand)]
    pub command: Command,
}

/// The subcommands.
///
/// ```
/// use clap::Parser;
/// use who_fic_cli::{Cli, Command};
///
/// let Command::Fake(args) = Cli::parse_from(["who-fic", "fake"]).command else {
///     unreachable!()
/// };
/// assert_eq!(args.count, 10);
/// ```
#[non_exhaustive]
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print fake codes with invented titles (no WHO content).
    Fake(FakeArgs),
    /// Check the syntax of codes (not whether WHO assigns them)
    Check(CheckArgs),
}

/// Options of `who-fic check`.
///
/// ```
/// use clap::Parser;
/// use who_fic_cli::{Cli, Command};
///
/// let Command::Check(args) = Cli::parse_from(["who-fic", "check", "A00.0"]).command else {
///     unreachable!()
/// };
/// assert_eq!(args.codes, ["A00.0"]);
/// ```
#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Codes to check [default: read from stdin, one per line]
    #[arg(value_name = "CODE")]
    pub codes: Vec<String>,

    /// Classification the codes must belong to [default: any]
    #[arg(short, long, value_parser = PossibleValuesParser::new(Kind::ALL.map(|k| k.as_str())))]
    pub kind: Option<String>,

    /// Output format
    #[arg(short, long, value_enum, default_value_t = Format::Tsv)]
    pub format: Format,
}

/// Options of `who-fic fake`.
///
/// ```
/// use clap::Parser;
/// use who_fic_cli::{Cli, Command};
///
/// let Command::Fake(args) = Cli::parse_from(["who-fic", "fake", "-k", "icf"]).command else {
///     unreachable!()
/// };
/// assert_eq!(args.kind.as_deref(), Some("icf"));
/// ```
#[derive(Debug, Args)]
pub struct FakeArgs {
    /// Classification to generate [default: all]
    #[arg(short, long, value_parser = PossibleValuesParser::new(Kind::ALL.map(|k| k.as_str())))]
    pub kind: Option<String>,

    /// Records per classification, 1 to 10000
    #[arg(
        short = 'n',
        long,
        default_value_t = 10,
        value_parser = clap::value_parser!(u32).range(1..=i64::from(MAX_COUNT))
    )]
    pub count: u32,

    /// Seed for reproducible output [default: random, reported on stderr]
    #[arg(short, long)]
    pub seed: Option<u64>,

    /// Output format
    #[arg(short, long, value_enum, default_value_t = Format::Tsv)]
    pub format: Format,
}

/// Output format.
///
/// ```
/// assert_ne!(who_fic_cli::Format::Tsv, who_fic_cli::Format::Json);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Tab-separated values with a header line.
    Tsv,
    /// A JSON array of objects.
    Json,
}

/// Why a command failed.
///
/// ```
/// let error = who_fic_cli::CliError::from(std::io::Error::other("disk full"));
/// assert_eq!(error.to_string(), "disk full");
/// ```
#[non_exhaustive]
#[derive(Debug)]
pub enum CliError {
    /// Fake data could not be generated.
    Fake(FakeError),
    /// Output could not be written to stdout.
    Io(io::Error),
    /// Reading stdin failed.
    Input(io::Error),
    /// Writing the random seed to stderr failed.
    SeedNotice(io::Error),
    /// `who-fic check` found an invalid code. The output says which.
    InvalidCode,
    /// A `kind` field passed to [`run`] was not `icd10`, `icd11`, `icf`, or `ichi`.
    UnknownKind(UnknownKindError),
    /// A `count` field passed to [`run`] was outside `1..=10_000`.
    InvalidCount {
        /// The rejected count.
        count: u32,
    },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Fake(error) => error.fmt(f),
            CliError::Io(error) | CliError::Input(error) => error.fmt(f),
            CliError::SeedNotice(error) => write!(f, "could not report seed: {error}"),
            CliError::InvalidCode => f.write_str("at least one code is not valid"),
            CliError::UnknownKind(error) => error.fmt(f),
            CliError::InvalidCount { count } => {
                write!(
                    f,
                    "count {count} is out of range; expected 1 to {MAX_COUNT}"
                )
            }
        }
    }
}

impl std::error::Error for CliError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CliError::Fake(error) => Some(error),
            CliError::Io(error) | CliError::Input(error) | CliError::SeedNotice(error) => {
                Some(error)
            }
            CliError::UnknownKind(error) => Some(error),
            CliError::InvalidCode | CliError::InvalidCount { .. } => None,
        }
    }
}

impl From<FakeError> for CliError {
    fn from(error: FakeError) -> Self {
        CliError::Fake(error)
    }
}

impl From<io::Error> for CliError {
    fn from(error: io::Error) -> Self {
        CliError::Io(error)
    }
}

/// Runs a parsed command line, reading codes from `stdin` when a command needs
/// them, and writing results to `stdout` and notices to `stderr`.
///
/// ```
/// use clap::Parser;
///
/// let cli = who_fic_cli::Cli::parse_from(["who-fic", "fake", "-s", "1", "-f", "json"]);
/// let (mut out, mut err) = (Vec::new(), Vec::new());
/// who_fic_cli::run(&cli, &mut std::io::empty(), &mut out, &mut err).unwrap();
/// assert!(out.starts_with(b"["));
/// assert!(err.is_empty());
/// ```
pub fn run(
    cli: &Cli,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), CliError> {
    match &cli.command {
        Command::Check(args) => check::run(args, stdin, stdout),
        Command::Fake(args) => fake(args, stdout, stderr),
    }
}

fn fake(args: &FakeArgs, stdout: &mut dyn Write, stderr: &mut dyn Write) -> Result<(), CliError> {
    let selected_kind: Option<Kind> = args
        .kind
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(CliError::UnknownKind)?;
    if !(1..=MAX_COUNT).contains(&args.count) {
        return Err(CliError::InvalidCount { count: args.count });
    }
    let seed = match args.seed {
        Some(seed) => seed,
        None => {
            let seed = who_fic_fake::random_seed();
            writeln!(stderr, "seed: {seed}").map_err(CliError::SeedNotice)?;
            seed
        }
    };
    let mut generator = Fake::from_seed(seed);
    let mut records: Vec<Record> = Vec::new();
    for kind in Kind::ALL {
        if selected_kind.is_none_or(|selected| selected == kind) {
            records.extend(generator.records(kind, args.count)?);
        }
    }
    match args.format {
        Format::Tsv => {
            writeln!(stdout, "kind\tcode\ttitle")?;
            for record in &records {
                writeln!(
                    stdout,
                    "{}\t{}\t{}",
                    record.kind(),
                    record.code(),
                    record.title()
                )?;
            }
        }
        Format::Json => {
            serde_json::to_writer_pretty(&mut *stdout, &records).map_err(io::Error::from)?;
            writeln!(stdout)?;
        }
    }
    stdout.flush()?;
    Ok(())
}
