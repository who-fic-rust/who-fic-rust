//! `who-fic check`.

use std::io::{self, BufRead, Read, Write};

use serde::Serialize;
use serde::ser::{SerializeSeq, Serializer};
use who_fic_fake::Kind;
use who_fic_icd::icd10::Icd10Code;
use who_fic_icd::icd11::Cluster;
use who_fic_icf::{IcfCode, QualifiedIcfCode};
use who_fic_ichi::IchiCode;

use crate::{CheckArgs, CliError, Format};

/// Longest accepted line, in bytes, without its line ending.
const MAX_LINE: usize = 65_536;
/// How much of a line to read: the longest one, its `\r\n`, and one byte more.
const LINE_LIMIT: u64 = 65_539;

/// Gives the canonical form of a code, or why it is invalid.
type Check = fn(&str) -> Result<String, String>;

const CHECKS: [(Kind, Check); 4] = [
    (Kind::Icd10, canonical::<Icd10Code>),
    (Kind::Icd11, canonical::<Cluster>),
    (Kind::Icf, icf),
    (Kind::Ichi, canonical::<IchiCode>),
];

fn canonical<T>(input: &str) -> Result<String, String>
where
    T: std::str::FromStr + ToString,
    T::Err: ToString,
{
    match input.parse::<T>() {
        Ok(code) => Ok(code.to_string()),
        Err(error) => Err(error.to_string()),
    }
}

fn icf(input: &str) -> Result<String, String> {
    if input.contains(['.', '+']) {
        canonical::<QualifiedIcfCode>(input)
    } else {
        canonical::<IcfCode>(input)
    }
}

#[derive(Serialize)]
struct Row<'a> {
    input: &'a str,
    kind: Option<&'a str>,
    code: Option<String>,
    error: Option<String>,
}

/// One row per kind that accepts `input`, or a single row with an error.
fn rows<'a>(input: &'a str, only: Option<Kind>) -> Vec<Row<'a>> {
    let mut valid = Vec::new();
    let mut reason = None;
    for (kind, check) in CHECKS {
        if only.is_none_or(|selected| selected == kind) {
            match check(input) {
                Ok(code) => valid.push(Row {
                    input,
                    kind: Some(kind.as_str()),
                    code: Some(code),
                    error: None,
                }),
                Err(error) => reason = Some(error),
            }
        }
    }
    if valid.is_empty() {
        let error = match (only, reason) {
            (Some(_), Some(reason)) => reason,
            _ => "not a valid ICD-10, ICD-11, ICF or ICHI code".to_owned(),
        };
        valid.push(Row {
            input,
            kind: only.map(|kind| kind.as_str()),
            code: None,
            error: Some(error),
        });
    }
    valid
}

/// Escapes what would break a TSV line or act on a terminal.
fn escape(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for c in input.chars() {
        if c.is_control() || c == '\\' {
            escaped.extend(c.escape_default());
        } else {
            escaped.push(c);
        }
    }
    escaped
}

/// The lines of `stdin` without their endings.
fn lines(stdin: &mut dyn BufRead) -> impl Iterator<Item = io::Result<String>> {
    (1_u64..).map_while(move |number| read_line(stdin, number).transpose())
}

fn read_line(stdin: &mut dyn BufRead, number: u64) -> io::Result<Option<String>> {
    let mut line = Vec::new();
    if stdin.take(LINE_LIMIT).read_until(b'\n', &mut line)? == 0 {
        return Ok(None);
    }
    if line.last() == Some(&b'\n') {
        line.pop();
        if line.last() == Some(&b'\r') {
            line.pop();
        }
    }
    let invalid = |reason: &str| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("input line {number} {reason}"),
        )
    };
    if line.len() > MAX_LINE {
        return Err(invalid("is longer than 65536 bytes"));
    }
    match String::from_utf8(line) {
        Ok(line) => Ok(Some(line)),
        Err(_) => Err(invalid("is not valid UTF-8")),
    }
}

pub(crate) fn run(
    args: &CheckArgs,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
) -> Result<(), CliError> {
    let only: Option<Kind> = args
        .kind
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(CliError::UnknownKind)?;
    let inputs: Box<dyn Iterator<Item = io::Result<String>>> = if args.codes.is_empty() {
        Box::new(lines(stdin))
    } else {
        Box::new(args.codes.iter().cloned().map(Ok))
    };
    let mut all_valid = true;
    match args.format {
        Format::Tsv => {
            writeln!(stdout, "input\tkind\tcode\terror")?;
            for input in inputs {
                let input = input.map_err(CliError::Input)?;
                for row in rows(&input, only) {
                    all_valid &= row.error.is_none();
                    writeln!(
                        stdout,
                        "{}\t{}\t{}\t{}",
                        escape(row.input),
                        row.kind.unwrap_or(""),
                        row.code.as_deref().unwrap_or(""),
                        row.error.as_deref().unwrap_or("")
                    )?;
                }
            }
        }
        Format::Json => {
            let mut json = serde_json::Serializer::pretty(&mut *stdout);
            let mut array = json.serialize_seq(None).map_err(io::Error::from)?;
            for input in inputs {
                let input = input.map_err(CliError::Input)?;
                for row in rows(&input, only) {
                    all_valid &= row.error.is_none();
                    array.serialize_element(&row).map_err(io::Error::from)?;
                }
            }
            array.end().map_err(io::Error::from)?;
            writeln!(stdout)?;
        }
    }
    stdout.flush()?;
    if all_valid {
        Ok(())
    } else {
        Err(CliError::InvalidCode)
    }
}
