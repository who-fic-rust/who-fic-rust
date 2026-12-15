//! Parse and display throughput for the four code types.
//!
//! Run with `make test-benchmarks` (`cargo bench --workspace`). Inputs are
//! individual codes used as factual examples elsewhere in the docs; no WHO
//! titles or lists.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use who_fic::icd::icd10::Icd10Code;
use who_fic::icd::icd11::Icd11Code;
use who_fic::icf::IcfCode;
use who_fic::ichi::IchiCode;

fn parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse");
    group.bench_function("icd10", |b| {
        b.iter(|| black_box("A00.0").parse::<Icd10Code>())
    });
    group.bench_function("icd11", |b| {
        b.iter(|| black_box("1A00.0").parse::<Icd11Code>())
    });
    group.bench_function("icf", |b| b.iter(|| black_box("b28010").parse::<IcfCode>()));
    group.bench_function("ichi", |b| {
        b.iter(|| black_box("KAB.DB.AD").parse::<IchiCode>())
    });
    group.bench_function("icd11_invalid", |b| {
        b.iter(|| black_box("1I00").parse::<Icd11Code>())
    });
    group.finish();
}

#[expect(
    clippy::expect_used,
    reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
)]
fn display(c: &mut Criterion) {
    let icd11: Icd11Code = "1A00.0".parse().expect("valid ICD-11 code");
    let ichi: IchiCode = "KAB.DB.AD".parse().expect("valid ICHI code");
    let mut group = c.benchmark_group("display");
    group.bench_function("icd11", |b| b.iter(|| black_box(&icd11).to_string()));
    group.bench_function("ichi", |b| b.iter(|| black_box(&ichi).to_string()));
    group.finish();
}

criterion_group!(benches, parse, display);
criterion_main!(benches);
