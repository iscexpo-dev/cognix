use std::path::PathBuf;

use super::search::{run_search_subprocess, Match, Submatch};

#[test]
fn test_submatch_construction_from_match() {
    // Submatch byte offsets are opaque; construct a Match with a submatch
    // by starting from an existing Match and modifying it is not possible,
    // so instead just verify the types are accessible and default values work.
    let mat = Match {
        file_path: PathBuf::from("/tmp/test.txt"),
        line_number: 42,
        line_text: "hello world".to_string(),
        submatches: vec![],
    };
    assert_eq!(mat.file_path, PathBuf::from("/tmp/test.txt"));
    assert_eq!(mat.line_number, 42);
    assert_eq!(mat.line_text, "hello world");
    assert!(mat.submatches.is_empty());
}

#[test]
fn test_match_clone() {
    let mat = Match {
        file_path: PathBuf::from("/tmp/test.txt"),
        line_number: 1,
        line_text: "hello".to_string(),
        submatches: vec![],
    };
    let cloned = mat.clone();
    assert_eq!(mat.file_path, cloned.file_path);
    assert_eq!(mat.line_number, cloned.line_number);
    assert_eq!(mat.line_text, cloned.line_text);
}

#[test]
fn test_match_debug() {
    let mat = Match {
        file_path: PathBuf::from("/tmp/test.txt"),
        line_number: 42,
        line_text: "hello world".to_string(),
        submatches: vec![],
    };
    let debug = format!("{mat:?}");
    assert!(!debug.is_empty());
}

#[test]
fn test_run_search_subprocess_no_patterns() {
    let result = run_search_subprocess(&[], vec![PathBuf::from("/tmp")], false, false, None);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), "No patterns specified");
}

#[test]
fn test_run_search_subprocess_no_paths() {
    let result = run_search_subprocess(&["pattern".to_string()], vec![], false, false, None);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), "No paths specified");
}
