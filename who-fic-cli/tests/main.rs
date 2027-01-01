//! Runs the `who-fic` binary.

#![expect(clippy::unwrap_used, reason = "RCA-EXC-5: test code")]

use std::process::{Command, Output, Stdio};

fn who_fic(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_who-fic"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(args: &[&str]) -> String {
    let output = who_fic(args);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn fake_defaults_to_ten_of_every_kind_and_reports_a_replayable_seed() {
    let output = who_fic(&["fake"]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("kind\tcode\ttitle"));
    let kinds: Vec<&str> = lines.map(|l| l.split('\t').next().unwrap()).collect();
    let expected: Vec<&str> = ["icd10", "icd11", "icf", "ichi"]
        .into_iter()
        .flat_map(|k| std::iter::repeat_n(k, 10))
        .collect();
    assert_eq!(kinds, expected);

    let notice = String::from_utf8(output.stderr).unwrap();
    let seed = notice.trim().strip_prefix("seed: ").unwrap();
    assert_eq!(stdout(&["fake", "--seed", seed]), text);
}

#[test]
fn fake_honours_kind_count_and_json() {
    let text = stdout(&["fake", "-k", "ichi", "-n", "3", "-s", "9", "-f", "json"]);
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let records = value.as_array().unwrap();
    assert_eq!(records.len(), 3);
    for record in records {
        assert_eq!(record["kind"], "ichi");
        assert_eq!(record["code"].as_str().unwrap().len(), 9);
        assert!(record["title"].as_str().unwrap().starts_with("Fake "));
    }
}

#[test]
fn fake_accepts_the_largest_count() {
    let text = stdout(&["fake", "--kind", "icd10", "--count", "10000", "--seed", "1"]);
    assert_eq!(text.lines().count(), 10_001);
}

#[test]
fn invalid_arguments_exit_2_and_print_nothing_on_stdout() {
    for args in [
        &["fake", "--count", "0"][..],
        &["fake", "--count", "10001"],
        &["fake", "--count", "many"],
        &["fake", "--kind", "icd9"],
        &["fake", "--seed", "-1"],
        &["fake", "--format", "xml"],
        &["unknown"],
    ] {
        let output = who_fic(args);
        assert_eq!(output.status.code(), Some(2_i32), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn help_and_version_succeed() {
    assert!(stdout(&["--help"]).contains("fake"));
    assert!(stdout(&["--version"]).starts_with("who-fic "));
}

#[test]
fn no_arguments_prints_the_help_and_exits_0() {
    let output = who_fic(&[]);
    assert_eq!(output.status.code(), Some(0_i32), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let help = String::from_utf8(output.stdout).unwrap();
    assert_eq!(help, stdout(&["--help"]));
    // The library's rustdoc examples are not user help.
    assert!(!help.contains("```"), "{help}");
}

#[test]
fn errors_describe_themselves_and_chain_sources() {
    use std::error::Error;
    use who_fic_cli::CliError;
    use who_fic_fake::FakeError;

    let fake = CliError::from(FakeError::CountOutOfRange { count: 10_001 });
    assert_eq!(
        fake.to_string(),
        "count 10001 is above the maximum of 10000"
    );
    assert!(fake.source().is_some());
    let io = CliError::from(std::io::Error::other("disk full"));
    assert_eq!(io.to_string(), "disk full");
    assert!(io.source().is_some());
    let notice = CliError::SeedNotice(std::io::Error::other("closed"));
    assert_eq!(notice.to_string(), "could not report seed: closed");
    assert!(notice.source().is_some());
    let input = CliError::Input(std::io::ErrorKind::BrokenPipe.into());
    assert!(input.source().is_some());
    assert!(CliError::InvalidCode.source().is_none());
}

/// Writing to a socket that is connected to nothing fails, and not as a
/// closed pipe.
#[cfg(unix)]
#[test]
fn a_failed_write_is_reported_and_exits_1() {
    let unconnected = std::os::unix::net::UnixDatagram::unbound().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_who-fic"))
        .args(["fake", "--seed", "1"])
        .stdout(Stdio::from(std::os::fd::OwnedFd::from(unconnected)))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1_i32), "{output:?}");
    let notice = String::from_utf8(output.stderr).unwrap();
    assert!(notice.starts_with("who-fic: "), "{notice}");
}

#[test]
fn a_closed_stderr_pipe_fails_when_reporting_the_seed() {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = Command::new(env!("CARGO_BIN_EXE_who-fic"))
        .args(["fake", "-n", "1"])
        .stderr(writer)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1_i32), "{output:?}");
    assert!(output.stdout.is_empty());
}

#[test]
fn a_closed_pipe_is_success() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_who-fic"))
        .args(["fake", "--count", "10000", "--seed", "1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

/// Runs `who-fic check` as a library, returning the error text and stdout.
fn check(args: &[&str], mut stdin: &[u8]) -> (Option<String>, String) {
    use clap::Parser;
    let cli = who_fic_cli::Cli::parse_from(["who-fic", "check"].iter().chain(args));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = who_fic_cli::run(&cli, &mut stdin, &mut out, &mut err);
    assert!(err.is_empty());
    (
        result.err().map(|error| error.to_string()),
        String::from_utf8(out).unwrap(),
    )
}

const HEADER: &str = "input\tkind\tcode\terror\n";
const INVALID: &str = "at least one code is not valid";

#[test]
fn check_prints_the_canonical_form_for_each_kind() {
    let (error, out) = check(
        &[
            "a00.0",
            "8b20",
            "2a00.00&xh4xz9",
            "B280",
            "b280.3",
            "e310+2",
            "kab.db.ad",
        ],
        b"not read",
    );
    assert_eq!(error, None);
    assert_eq!(
        out,
        format!(
            "{HEADER}a00.0\ticd10\tA00.0\t\n8b20\ticd11\t8B20\t\n\
             2a00.00&xh4xz9\ticd11\t2A00.00&XH4XZ9\t\nB280\ticf\tb280\t\n\
             b280.3\ticf\tb280.3\t\ne310+2\ticf\te310+2\t\nkab.db.ad\tichi\tKAB.DB.AD\t\n"
        )
    );
}

#[test]
fn check_reports_every_input_and_the_reason() {
    let (error, out) = check(&["zz!", "A00"], b"");
    assert_eq!(error.as_deref(), Some(INVALID));
    assert_eq!(
        out,
        format!(
            "{HEADER}zz!\t\t\tnot a valid ICD-10, ICD-11, ICF or ICHI code\nA00\ticd10\tA00\t\n"
        )
    );

    let (error, out) = check(&["-k", "icd10", "8B20", "A00"], b"");
    assert_eq!(error.as_deref(), Some(INVALID));
    let reason = "8B20".parse::<who_fic_icd::icd10::Icd10Code>().unwrap_err();
    assert_eq!(
        out,
        format!("{HEADER}8B20\ticd10\t\t{reason}\nA00\ticd10\tA00\t\n")
    );
}

#[test]
fn check_reports_whole_cluster_positions_in_both_formats() {
    for (code, position) in [("8B20&XK!J", 7_usize), ("NA07.1/8!20", 8)] {
        let reason = format!("invalid character '!' at position {position}");
        let (error, tsv) = check(&["-k", "icd11", code], b"");
        assert_eq!(error.as_deref(), Some(INVALID));
        assert_eq!(tsv, format!("{HEADER}{code}\ticd11\t\t{reason}\n"));
        let (error, json) = check(&["-k", "icd11", "-f", "json", code], b"");
        assert_eq!(error.as_deref(), Some(INVALID));
        let rows: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(rows[0]["error"], reason);
    }
}

#[test]
fn check_reads_one_code_per_line_from_stdin() {
    let (error, out) = check(&["-k", "icf"], b"b280\r\nd450");
    assert_eq!(error, None);
    assert_eq!(
        out,
        format!("{HEADER}b280\ticf\tb280\t\nd450\ticf\td450\t\n")
    );

    // Nothing to check is success; an empty line is not a code.
    assert_eq!(check(&[], b""), (None, HEADER.to_owned()));
    let (error, out) = check(&[], b"b280\n\n");
    assert_eq!(error.as_deref(), Some(INVALID));
    assert_eq!(out.lines().count(), 3);
}

#[test]
fn check_keeps_a_record_on_one_line() {
    let (_, out) = check(&["a\tb\n\\\u{1b}[0mé"], b"");
    assert_eq!(out.lines().count(), 2);
    let row = out.lines().nth(1).unwrap();
    assert_eq!(row.split('\t').count(), 4);
    assert!(row.starts_with("a\\tb\\n\\\\\\u{1b}[0mé\t"), "{row}");
}

#[test]
fn a_broken_input_pipe_is_distinct_from_a_closed_output_pipe() {
    use clap::Parser;
    use std::io::{self, BufReader};
    use who_fic_cli::{Cli, CliError};

    struct BrokenInput;
    impl io::Read for BrokenInput {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }
    for format in ["tsv", "json"] {
        let cli = Cli::parse_from(["who-fic", "check", "-f", format]);
        let result = who_fic_cli::run(
            &cli,
            &mut BufReader::new(BrokenInput),
            &mut Vec::new(),
            &mut Vec::new(),
        );
        assert!(
            matches!(result, Err(CliError::Input(err)) if err.kind() == io::ErrorKind::BrokenPipe)
        );
    }
}

#[test]
fn check_stops_at_an_unreadable_line() {
    let (error, out) = check(&["-k", "icf"], b"b280\n\xff\nd450\n");
    assert_eq!(error.as_deref(), Some("input line 2 is not valid UTF-8"));
    assert_eq!(out, format!("{HEADER}b280\ticf\tb280\t\n"));

    let longest = vec![b'x'; 65_536];
    for ending in ["", "\n", "\r\n"] {
        let (error, _) = check(&["-k", "icf"], &[&longest, ending.as_bytes()].concat());
        assert_eq!(error.as_deref(), Some(INVALID), "{ending:?}");
        let (error, _) = check(
            &["-k", "icf"],
            &[&longest, &b"x"[..], ending.as_bytes()].concat(),
        );
        assert_eq!(
            error.as_deref(),
            Some("input line 1 is longer than 65536 bytes"),
            "{ending:?}"
        );
    }
}

#[test]
fn check_prints_json_with_null_for_absent_values() {
    let (error, out) = check(&["-f", "json", "A00", "?"], b"");
    assert_eq!(error.as_deref(), Some(INVALID));
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        value,
        serde_json::json!([
            {"input": "A00", "kind": "icd10", "code": "A00", "error": null},
            {"input": "?", "kind": null, "code": null,
             "error": "not a valid ICD-10, ICD-11, ICF or ICHI code"},
        ])
    );
    assert_eq!(check(&["-f", "json"], b""), (None, "[]\n".to_owned()));
}

#[test]
fn check_accepts_everything_fake_prints() {
    for kind in who_fic_fake::Kind::ALL {
        let fake = stdout(&["fake", "-k", kind.as_str(), "-n", "500", "-s", "3"]);
        let codes: Vec<&str> = fake
            .lines()
            .skip(1)
            .map(|l| l.split('\t').nth(1).unwrap())
            .collect();
        let (error, out) = check(&["-k", kind.as_str()], codes.join("\n").as_bytes());
        assert_eq!(error, None, "{kind}");
        assert_eq!(out.lines().count(), 501);
    }
}

#[test]
fn check_exits_1_for_an_invalid_code_and_2_for_an_invalid_kind() {
    let output = who_fic(&["check", "A00", "nope"]);
    assert_eq!(output.status.code(), Some(1_i32));
    assert_eq!(output.stderr, format!("who-fic: {INVALID}\n").as_bytes());
    assert!(!output.stdout.is_empty());
    assert_eq!(who_fic(&["check", "A00"]).status.code(), Some(0_i32));
    assert_eq!(
        who_fic(&["check", "-k", "icd9", "A00"]).status.code(),
        Some(2_i32)
    );
}

#[test]
fn run_validates_manually_constructed_args_before_io() {
    use std::error::Error;
    use who_fic_cli::{CheckArgs, Cli, CliError, Command, FakeArgs, Format, run};

    for (kind, count, expected_kind_err) in [
        (Some("icd9".to_owned()), 1_u32, true),
        (Some("icd10".to_owned()), 0_u32, false),
        (Some("icd10".to_owned()), 10_001_u32, false),
    ] {
        let cli = Cli {
            command: Command::Fake(FakeArgs {
                kind,
                count,
                seed: None,
                format: Format::Json,
            }),
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let error = run(&cli, &mut std::io::empty(), &mut out, &mut err).unwrap_err();
        assert!(out.is_empty());
        assert!(err.is_empty());
        if expected_kind_err {
            assert!(matches!(error, CliError::UnknownKind(_)));
            assert!(error.source().is_some());
            assert_eq!(
                error.to_string(),
                "unknown kind; expected icd10, icd11, icf or ichi"
            );
        } else {
            assert!(matches!(error, CliError::InvalidCount { count: c } if c == count));
            assert!(error.source().is_none());
            assert_eq!(
                error.to_string(),
                format!("count {count} is out of range; expected 1 to 10000")
            );
        }
    }

    let check_cli = Cli {
        command: Command::Check(CheckArgs {
            codes: vec!["A00".to_owned()],
            kind: Some("icd9".to_owned()),
            format: Format::Json,
        }),
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let error = run(&check_cli, &mut std::io::empty(), &mut out, &mut err).unwrap_err();
    assert!(matches!(error, CliError::UnknownKind(_)));
    assert!(out.is_empty());
    assert!(err.is_empty());
}
