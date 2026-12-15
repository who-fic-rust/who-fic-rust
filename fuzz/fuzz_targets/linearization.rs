#![no_main]

use libfuzzer_sys::fuzz_target;
use std::io::Read;
use who_fic_icd::icd11::linearization::{Icd11LinearizationError, Icd11LinearizationIndex};
use who_fic_icf::linearization::{IcfLinearizationError, IcfLinearizationIndex};
use who_fic_ichi::linearization::{IchiLinearizationError, IchiLinearizationIndex};
use who_fic_linearization::LinearizationReader;

const HEADER: &[u8] = b"Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n";

fn check(reader: impl Read) {
    for result in LinearizationReader::from_reader(reader) {
        if let Err(error) = result {
            assert!(error.line() > 0);
        }
    }
}

fn check_bytes(bytes: &[u8]) {
    check(bytes);

    match Icd11LinearizationIndex::from_rows_checked(
        LinearizationReader::from_reader(bytes),
        |_, _| {},
    ) {
        Ok(index) => {
            for entry in &index {
                assert!(index.contains(entry.code()));
            }
        }
        Err(error) => match error {
            Icd11LinearizationError::Linearization(inner) => assert!(inner.line() > 0),
            _ => {}
        },
    }
    match IcfLinearizationIndex::from_rows_checked(
        LinearizationReader::from_reader(bytes),
        |_, _| {},
    ) {
        Ok(index) => {
            for entry in &index {
                assert!(index.contains(entry.code()));
            }
        }
        Err(error) => match error {
            IcfLinearizationError::Reader(inner) => assert!(inner.line() > 0),
            _ => {}
        },
    }
    match IchiLinearizationIndex::from_rows_checked(
        LinearizationReader::from_reader(bytes),
        |_, _| {},
    ) {
        Ok(index) => {
            for entry in &index {
                assert!(index.contains(entry.code()));
            }
        }
        Err(error) => match error {
            IchiLinearizationError::Read(inner) => assert!(inner.line() > 0),
            _ => {}
        },
    }
}

fuzz_target!(|input: &[u8]| {
    check_bytes(input);
    let mut with_header = Vec::with_capacity(HEADER.len() + input.len());
    with_header.extend_from_slice(HEADER);
    with_header.extend_from_slice(input);
    check_bytes(&with_header);
});
