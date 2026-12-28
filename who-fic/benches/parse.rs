//! Parse and display throughput for code types and export parsers.
//!
//! Run with `make test-benchmarks` (`cargo bench --workspace`). Inputs are
//! individual codes used as factual examples elsewhere in the docs or small
//! synthetic export fixtures; no WHO titles or lists.

use std::hint::black_box;
use std::str::FromStr;

use criterion::{Criterion, criterion_group, criterion_main};
use who_fic::icd::icd10::Icd10Code;
use who_fic::icd::icd11::{Cluster, ExtensionCode, Icd11Code};
use who_fic::icf::{IcfCode, QualifiedIcfCode};
use who_fic::ichi::IchiCode;
use who_fic_claml::ClamlDocument;
use who_fic_linearization::{LinearizationError, LinearizationReader, LinearizationRow};

const CLAML_SYNTHETIC: &str = r#"
<ClaML version="2.0">
  <Class code="A00-A09" kind="block">
    <Rubric kind="preferred"><Label xml:lang="en">Example block</Label></Rubric>
  </Class>
  <Class code="A00" kind="category">
    <SuperClass code="A00-A09"/>
    <Rubric kind="preferred"><Label xml:lang="en">Example category</Label></Rubric>
  </Class>
</ClaML>
"#;

const LINEARIZATION_SYNTHETIC: &str = "\
Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n\
uri:chapter\turi:chapter\t\t\t\"Example chapter\"\tchapter\t1\tFalse\tTrue\t01\t\"link\"\tFalse\t1\n\
uri:cat\turi:cat\t1A00\t\t\"- Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\tTrue\tBlockL1-1A0\n";

fn parse(c: &mut Criterion) {
    assert!("A00.0".parse::<Icd10Code>().is_ok());
    assert!("1A00.0".parse::<Icd11Code>().is_ok());
    assert!("XA9HN5".parse::<ExtensionCode>().is_ok());
    assert!("DD51&XK8G/ME24.2&XT5R".parse::<Cluster>().is_ok());
    assert!("b28010".parse::<IcfCode>().is_ok());
    assert!("s730.357".parse::<QualifiedIcfCode>().is_ok());
    assert!("KAB.DB.AD".parse::<IchiCode>().is_ok());
    assert!("1I00".parse::<Icd11Code>().is_err());

    let mut group = c.benchmark_group("parse");
    group.bench_function("icd10", |b| {
        b.iter(|| black_box("A00.0").parse::<Icd10Code>())
    });
    group.bench_function("icd11", |b| {
        b.iter(|| black_box("1A00.0").parse::<Icd11Code>())
    });
    group.bench_function("icd11_extension", |b| {
        b.iter(|| black_box("XA9HN5").parse::<ExtensionCode>())
    });
    group.bench_function("icd11_cluster", |b| {
        b.iter(|| black_box("DD51&XK8G/ME24.2&XT5R").parse::<Cluster>())
    });
    group.bench_function("icf", |b| b.iter(|| black_box("b28010").parse::<IcfCode>()));
    group.bench_function("icf_qualified", |b| {
        b.iter(|| black_box("s730.357").parse::<QualifiedIcfCode>())
    });
    group.bench_function("ichi", |b| {
        b.iter(|| black_box("KAB.DB.AD").parse::<IchiCode>())
    });
    group.bench_function("icd11_invalid", |b| {
        b.iter(|| black_box("1I00").parse::<Icd11Code>())
    });
    group.bench_function("claml_doc", |b| {
        b.iter(|| ClamlDocument::from_str(black_box(CLAML_SYNTHETIC)))
    });
    group.bench_function("linearization_tsv", |b| {
        b.iter(|| {
            LinearizationReader::from_str(black_box(LINEARIZATION_SYNTHETIC))
                .collect::<Result<Vec<LinearizationRow>, LinearizationError>>()
        })
    });
    // Rows shaped like WHO's: long URIs and a link with escaped quotes.
    let export = linearization_export(1_000);
    // A rejected sample would time the error path instead.
    for (tsv, rows) in [(LINEARIZATION_SYNTHETIC, 2), (export.as_str(), 1_000)] {
        let parsed = LinearizationReader::from_str(tsv).filter(Result::is_ok);
        assert_eq!(parsed.count(), rows, "the sample export must parse");
    }
    assert!(
        ClamlDocument::from_str(CLAML_SYNTHETIC).is_ok(),
        "the sample ClaML must parse"
    );
    group.bench_function("linearization_tsv_1000_rows", |b| {
        b.iter(|| LinearizationReader::from_reader(black_box(export.as_bytes())).count())
    });
    let mut wide = linearization_export(0);
    wide.push('u');
    wide.push_str(&"\t".repeat(1_048_575));
    assert!(
        LinearizationReader::from_reader(wide.as_bytes())
            .next()
            .is_some_and(|row| row.is_ok())
    );
    group.bench_function("linearization_tsv_dense_tabs", |b| {
        b.iter(|| LinearizationReader::from_reader(black_box(wide.as_bytes())).next())
    });
    group.finish();
}

/// A synthetic export with `rows` category rows. Every title is invented.
fn linearization_export(rows: usize) -> String {
    let mut export: String = LINEARIZATION_SYNTHETIC
        .split_inclusive('\n')
        .take(1)
        .collect();
    for row in 0..rows {
        export.push_str(&format!(
            "http://example.org/entity/{row}\thttp://example.org/release/mms/{row}\t1A00\t\t\"- - Example category {row}\"\tcategory\t2\tFalse\tTrue\t01\t\"=hyperlink(\"\"http://example.org/browse/{row}\"\",\"\"browser\"\")\"\tTrue\t0\tTrue\tBlockL1-1A0\n"
        ));
    }
    export
}

#[expect(
    clippy::expect_used,
    reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
)]
fn hierarchy(c: &mut Criterion) {
    let chapter: IcfCode = "b2".parse().expect("valid ICF code");
    let leaf: IcfCode = "b28010".parse().expect("valid ICF code");
    assert!(chapter.is_ancestor_of(&leaf));
    c.bench_function("hierarchy/icf_is_ancestor_of", |b| {
        b.iter(|| black_box(&chapter).is_ancestor_of(black_box(&leaf)))
    });
}

#[expect(
    clippy::expect_used,
    reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
)]
fn display(c: &mut Criterion) {
    let icd10: Icd10Code = "I63.9".parse().expect("valid ICD-10 code");
    let icd11: Icd11Code = "1A00.0".parse().expect("valid ICD-11 code");
    let cluster: Cluster = "DD51&XK8G/ME24.2&XT5R".parse().expect("valid cluster");
    let icf_qualified: QualifiedIcfCode = "s730.357".parse().expect("valid qualified ICF code");
    let ichi: IchiCode = "KAB.DB.AD".parse().expect("valid ICHI code");
    let mut group = c.benchmark_group("display");
    group.bench_function("icd10", |b| b.iter(|| black_box(&icd10).to_string()));
    group.bench_function("icd11", |b| b.iter(|| black_box(&icd11).to_string()));
    group.bench_function("icd11_cluster", |b| {
        b.iter(|| black_box(&cluster).to_string())
    });
    group.bench_function("icf_qualified", |b| {
        b.iter(|| black_box(&icf_qualified).to_string())
    });
    group.bench_function("ichi", |b| b.iter(|| black_box(&ichi).to_string()));
    group.finish();
}

fn index_and_serde(c: &mut Criterion) {
    let _ = c;

    #[cfg(feature = "claml")]
    {
        #[expect(
            clippy::expect_used,
            reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
        )]
        let claml_doc = ClamlDocument::from_str(CLAML_SYNTHETIC).expect("valid ClaML");
        #[expect(
            clippy::expect_used,
            reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
        )]
        let a00: Icd10Code = "A00".parse().expect("valid ICD-10 code");
        #[expect(
            clippy::expect_used,
            reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
        )]
        let claml_index = who_fic::icd::icd10::claml::Icd10ClamlIndex::from_document(&claml_doc)
            .expect("valid ClaML index");
        assert!(claml_index.contains(&a00));
        assert_eq!(claml_index.title(&a00), Some("Example category"));

        let mut group = c.benchmark_group("index");
        group.bench_function("icd10_claml_build", |b| {
            b.iter(|| {
                who_fic::icd::icd10::claml::Icd10ClamlIndex::from_document(black_box(&claml_doc))
            })
        });
        group.bench_function("icd10_claml_lookup", |b| {
            b.iter(|| {
                (
                    claml_index.contains(black_box(&a00)),
                    claml_index.title(black_box(&a00)),
                )
            })
        });
        group.finish();
    }

    #[cfg(feature = "linearization")]
    {
        const ICF_SYNTHETIC: &str = "\
Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
uri:chapter\turi:chapter\t\t\t\"Example chapter\"\tchapter\t1\tFalse\tTrue\t\t\tFalse\t1\n\
uri:cat\turi:cat\tb110\t\t\"Example functions\"\tcategory\t2\tFalse\tTrue\t\t\tTrue\t0\n";
        const ICHI_SYNTHETIC: &str = "\
Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
uri:cat\turi:cat\tKAB.DB.AD\t\t\"Example intervention\"\tcategory\t1\tFalse\tTrue\t\t\tTrue\t0\n";

        let icd11 = who_fic::icd::icd11::linearization::Icd11LinearizationIndex::from_rows(
            LinearizationReader::from_str(LINEARIZATION_SYNTHETIC),
        );
        let icf = who_fic::icf::linearization::IcfLinearizationIndex::from_rows(
            LinearizationReader::from_str(ICF_SYNTHETIC),
        );
        let ichi = who_fic::ichi::linearization::IchiLinearizationIndex::from_rows(
            LinearizationReader::from_str(ICHI_SYNTHETIC),
        );
        assert!(
            icd11.is_ok_and(|index| index.iter().count() == 1)
                && icf.is_ok_and(|index| index.iter().count() == 1)
                && ichi.is_ok_and(|index| index.iter().count() == 1),
            "each sample export must give one entry"
        );

        let mut group = c.benchmark_group("index");
        group.bench_function("icd11_linearization_build", |b| {
            b.iter(|| {
                who_fic::icd::icd11::linearization::Icd11LinearizationIndex::from_rows(
                    LinearizationReader::from_str(black_box(LINEARIZATION_SYNTHETIC)),
                )
            })
        });
        group.bench_function("icf_linearization_build", |b| {
            b.iter(|| {
                who_fic::icf::linearization::IcfLinearizationIndex::from_rows(
                    LinearizationReader::from_str(black_box(ICF_SYNTHETIC)),
                )
            })
        });
        group.bench_function("ichi_linearization_build", |b| {
            b.iter(|| {
                who_fic::ichi::linearization::IchiLinearizationIndex::from_rows(
                    LinearizationReader::from_str(black_box(ICHI_SYNTHETIC)),
                )
            })
        });
        group.finish();
    }

    #[cfg(feature = "serde")]
    {
        #[expect(
            clippy::expect_used,
            reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
        )]
        let cluster: Cluster = "DD51&XK8G/ME24.2&XT5R".parse().expect("valid cluster");
        #[expect(
            clippy::expect_used,
            reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
        )]
        let icf_qualified: QualifiedIcfCode = "s730.357".parse().expect("valid qualified ICF code");
        #[expect(
            clippy::expect_used,
            reason = "RCA-SCOPE-4: fixed benchmark inputs must parse"
        )]
        let ichi: IchiCode = "KAB.DB.AD".parse().expect("valid ICHI code");
        #[expect(
            clippy::expect_used,
            reason = "RCA-SCOPE-4: fixed benchmark inputs must round-trip"
        )]
        {
            let cluster_json = serde_json::to_string(&cluster).expect("cluster json");
            assert_eq!(
                serde_json::from_str::<Cluster>(&cluster_json).expect("cluster parse"),
                cluster
            );
            let icf_json = serde_json::to_string(&icf_qualified).expect("icf json");
            assert_eq!(
                serde_json::from_str::<QualifiedIcfCode>(&icf_json).expect("icf parse"),
                icf_qualified
            );
            let ichi_json = serde_json::to_string(&ichi).expect("ichi json");
            assert_eq!(
                serde_json::from_str::<IchiCode>(&ichi_json).expect("ichi parse"),
                ichi
            );
        }

        let mut group = c.benchmark_group("serde");
        group.bench_function("icd11_cluster_json", |b| {
            b.iter(|| {
                let json = serde_json::to_string(black_box(&cluster));
                json.map(|s| serde_json::from_str::<Cluster>(&s))
            })
        });
        group.bench_function("icf_qualified_json", |b| {
            b.iter(|| {
                let json = serde_json::to_string(black_box(&icf_qualified));
                json.map(|s| serde_json::from_str::<QualifiedIcfCode>(&s))
            })
        });
        group.bench_function("ichi_json", |b| {
            b.iter(|| {
                let json = serde_json::to_string(black_box(&ichi));
                json.map(|s| serde_json::from_str::<IchiCode>(&s))
            })
        });
        group.finish();
    }
}

criterion_group!(benches, parse, hierarchy, display, index_and_serde);
criterion_main!(benches);
