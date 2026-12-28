use std::path::PathBuf;

use super::{construct_bundled_asset, construct_remote_asset, full_asset_path};

#[test]
fn test_full_asset_path_constructs_path() {
    let path = full_asset_path("test.txt", "async");
    let path_str = path.to_string_lossy();
    // CARGO_MANIFEST_DIR points to the crate directory during tests
    assert!(path_str.contains("asset_macro"));
    assert!(path_str.contains("assets/async/test.txt"));
}

#[test]
fn test_construct_bundled_asset_nonexistent_file() {
    let result = construct_bundled_asset("nonexistent_file.xyz", "bundled");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "file not found");
}

#[test]
fn test_construct_remote_asset_nonexistent_file() {
    let result = construct_remote_asset("nonexistent_file.xyz", "remote");
    assert!(result.is_err());
}

#[test]
fn test_macro_arguments_are_accessible() {
    // Just verify the module functions are accessible
    let _ = construct_bundled_asset;
    let _ = construct_remote_asset;
    let _ = full_asset_path;
    let _path: PathBuf = PathBuf::from("/tmp/test");
    let _ = _path;
}
