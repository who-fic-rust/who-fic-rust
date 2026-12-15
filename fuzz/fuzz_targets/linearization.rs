#![no_main]

use libfuzzer_sys::fuzz_target;
use std::io::Read;
use who_fic_linearization::LinearizationReader;

const HEADER: &[u8] = b"Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n";

fn check(reader: impl Read) {
    for result in LinearizationReader::from_reader(reader) {
        if let Err(error) = result {
            assert!(error.line() > 0);
        }
    }
}

fuzz_target!(|input: &[u8]| {
    check(input);
    check(HEADER.chain(input));
});
