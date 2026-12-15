#![cfg(feature = "serde")]

#[cfg(feature = "icd")]
mod icd_serde {
    use std::str::FromStr;

    #[test]
    fn icd11_round_trips_through_umbrella_crate() {
        let code = who_fic::icd::icd11::Icd11Code::from_str("8B20").unwrap();
        let json = serde_json::to_string(&code).unwrap();
        assert_eq!(json, "\"8B20\"");
        let back: who_fic::icd::icd11::Icd11Code = serde_json::from_str(&json).unwrap();
        assert_eq!(back, code);
    }

    #[test]
    fn cluster_and_cluster_stem_round_trip_through_umbrella_crate() {
        use who_fic::icd::icd11::{Cluster, ClusterStem};

        let cluster = Cluster::from_str("DD51&XK8G/ME24.2&XT5R").unwrap();
        let json = serde_json::to_string(&cluster).unwrap();
        assert_eq!(json, "\"DD51&XK8G/ME24.2&XT5R\"");
        let back: Cluster = serde_json::from_str(&json).unwrap();
        assert_eq!(back, cluster);

        let group = &cluster.groups()[0];
        let group_json = serde_json::to_string(group).unwrap();
        assert_eq!(group_json, "\"DD51&XK8G\"");
        let group_back: ClusterStem = serde_json::from_str(&group_json).unwrap();
        assert_eq!(&group_back, group);
    }
}

#[cfg(feature = "icf")]
mod icf_serde {
    use std::str::FromStr;

    #[test]
    fn icf_round_trips_through_umbrella_crate() {
        let code = who_fic::icf::IcfCode::from_str("b280").unwrap();
        let json = serde_json::to_string(&code).unwrap();
        assert_eq!(json, "\"b280\"");
        let back: who_fic::icf::IcfCode = serde_json::from_str(&json).unwrap();
        assert_eq!(back, code);

        let qualified = who_fic::icf::QualifiedIcfCode::from_str("s730.357").unwrap();
        let q_json = serde_json::to_string(&qualified).unwrap();
        assert_eq!(q_json, "\"s730.357\"");
        let q_back: who_fic::icf::QualifiedIcfCode = serde_json::from_str(&q_json).unwrap();
        assert_eq!(q_back, qualified);

        let payload = qualified.qualifiers();
        let p_json = serde_json::to_string(&payload).unwrap();
        let p_back: who_fic::icf::QualifierPayload = serde_json::from_str(&p_json).unwrap();
        assert_eq!(p_back, payload);
    }
}

#[cfg(feature = "ichi")]
mod ichi_serde {
    use std::str::FromStr;

    #[test]
    fn ichi_round_trips_through_umbrella_crate() {
        let code = who_fic::ichi::IchiCode::from_str("KAB.DB.AD").unwrap();
        let json = serde_json::to_string(&code).unwrap();
        assert_eq!(json, "\"KAB.DB.AD\"");
        let back: who_fic::ichi::IchiCode = serde_json::from_str(&json).unwrap();
        assert_eq!(back, code);
    }
}
