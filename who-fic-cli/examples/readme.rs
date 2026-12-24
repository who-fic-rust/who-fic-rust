//! The code sample from the README: the CLI used as a library.

use clap::Parser;
use who_fic_cli::{Cli, CliError, run};

fn main() -> Result<(), CliError> {
    let cli = Cli::parse_from([
        "who-fic", "fake", "--kind", "icd11", "--count", "3", "--seed", "42",
    ]);
    run(
        &cli,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    )
}
