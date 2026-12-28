use std::path::PathBuf;

use super::{
    UrlAssetWithPersistence, UrlAssetWithoutPersistence, url_source, url_source_with_persistence,
};

#[test]
fn test_url_asset_without_persistence_is_unit_struct() {
    let _marker = UrlAssetWithoutPersistence;
}

#[test]
fn test_url_asset_with_persistence_is_unit_struct() {
    let _marker = UrlAssetWithPersistence;
}

#[test]
fn test_url_source_returns_async_asset_source() {
    let source = url_source("https://example.com/asset.js");
    assert!(matches!(
        source,
        cognixui_core::assets::asset_cache::AssetSource::Async { .. }
    ));
}

#[test]
fn test_url_source_with_persistence_returns_async_asset_source() {
    let cache_dir = PathBuf::from("/tmp/cache");
    let source = url_source_with_persistence("https://example.com/asset.js", &cache_dir);
    assert!(matches!(
        source,
        cognixui_core::assets::asset_cache::AssetSource::Async { .. }
    ));
}
