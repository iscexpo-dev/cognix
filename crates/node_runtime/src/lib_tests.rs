use super::{NpmInfo, NpmInfoDistTags};

#[test]
fn test_npm_info_latest_version_some() {
    let info = NpmInfo {
        dist_tags: NpmInfoDistTags {
            latest: Some("1.2.3".to_string()),
        },
    };
    assert_eq!(info.latest_version(), Some("1.2.3"));
}

#[test]
fn test_npm_info_latest_version_none() {
    let info = NpmInfo {
        dist_tags: NpmInfoDistTags { latest: None },
    };
    assert_eq!(info.latest_version(), None);
}

#[test]
fn test_npm_info_dist_tags_default() {
    let tags = NpmInfoDistTags::default();
    assert_eq!(tags.latest, None);
}

#[test]
fn test_npm_info_default_via_fields() {
    let info = NpmInfo {
        dist_tags: NpmInfoDistTags { latest: None },
    };
    assert_eq!(info.latest_version(), None);
}

#[test]
fn test_npm_info_serde_deserialize() {
    let json = r#"{"dist-tags": {"latest": "2.0.0"}}"#;
    let info: NpmInfo = serde_json::from_str(json).unwrap();
    assert_eq!(info.latest_version(), Some("2.0.0"));
}

#[test]
fn test_npm_info_serde_deserialize_missing_dist_tags() {
    let json = r"{}" ;
    let info: NpmInfo = serde_json::from_str(json).unwrap();
    assert_eq!(info.latest_version(), None);
}
