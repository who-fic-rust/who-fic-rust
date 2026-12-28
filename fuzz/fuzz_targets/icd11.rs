#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_icd::icd11::{Cluster, ExtensionCode, Icd11Chapter, Icd11Code};

mod round_trip;

fuzz_target!(|input: &str| {
    if let Some(cluster) = round_trip::check::<Cluster>(input) {
        let lower = input.to_ascii_lowercase();
        assert_eq!(lower.parse::<Cluster>().ok().as_ref(), Some(&cluster));
        let formatted = cluster.to_string();
        assert_eq!(formatted, formatted.to_ascii_uppercase());
        if let [group] = cluster.groups() {
            if group.extensions().is_empty() {
                assert_eq!(
                    formatted.parse::<Icd11Code>().ok(),
                    Some(group.stem().clone())
                );
            }
        }
    }
    if let Some(ext) = round_trip::check_code::<ExtensionCode>(input) {
        let lower = input.to_ascii_lowercase();
        assert_eq!(lower.parse::<ExtensionCode>().ok().as_ref(), Some(&ext));
        assert!(ext.as_str().starts_with('X'));
        assert_eq!(ext.chapter(), Icd11Chapter::ChapterX);
    }
    if let Some(stem) = round_trip::check_code::<Icd11Code>(input) {
        let lower = input.to_ascii_lowercase();
        assert_eq!(lower.parse::<Icd11Code>().ok().as_ref(), Some(&stem));
        let first = stem.as_str().chars().next().expect("non-empty stem");
        let chapter = stem.chapter();
        assert_eq!(chapter, Icd11Chapter::from_leading_char(first));
        let expected_assigned = matches!(
            first,
            '1'..='9' | 'A'..='H' | 'J'..='N' | 'P'..='S' | 'V'
        );
        assert_eq!(chapter.is_some(), expected_assigned);
        if let Some(ch) = chapter {
            assert_eq!(ch.leading_char(), first);
            assert_ne!(ch, Icd11Chapter::ChapterX);
        }
        assert_eq!(
            stem.stem()
                .parse::<Icd11Code>()
                .expect("stem prefix is a valid code")
                .chapter(),
            chapter
        );
        let cluster = Cluster::try_from(stem.as_str()).expect("valid stem forms singleton cluster");
        assert_eq!(Cluster::from(stem.clone()), cluster);
        assert_eq!((&cluster).into_iter().count(), cluster.groups().len());
        assert_eq!(cluster.groups().len(), 1);
        assert_eq!(cluster.groups()[0].stem(), &stem);
        assert!(cluster.groups()[0].extensions().is_empty());
    }
});
