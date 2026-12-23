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
        &[],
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
