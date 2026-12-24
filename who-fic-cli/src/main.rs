//! The `who-fic` binary.

use std::io::{self, BufWriter, ErrorKind, Write};
use std::process::ExitCode;

use clap::Parser;
use who_fic_cli::{Cli, CliError, run};

fn main() -> ExitCode {
    // `parse` prints help, version and usage errors itself (exit 0 or 2).
    let cli = Cli::parse();
    let mut stdout = BufWriter::new(io::stdout().lock());
    let mut stderr = io::stderr();
    match run(&cli, &mut io::stdin().lock(), &mut stdout, &mut stderr) {
        Ok(()) => ExitCode::SUCCESS,
        // The reader closed the pipe, as in `who-fic fake | head`.
        Err(CliError::Io(error)) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            // Nothing is left to report to if stderr fails too.
            let _ = writeln!(stderr, "who-fic: {error}");
            ExitCode::FAILURE
        }
    }
}
