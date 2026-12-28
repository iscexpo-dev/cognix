use super::{COMMAND_SIGNATURES_JS, CommandSignaturesJs};

#[test]
fn test_command_signatures_embedded_file_exists() {
    let file = CommandSignaturesJs::get("main.js");
    assert!(file.is_some());
    assert!(!file.unwrap().data.is_empty());
}

#[test]
fn test_command_signatures_iter_lists_main_js() {
    let files: Vec<_> = CommandSignaturesJs::iter()
        .map(|path| path.into_owned())
        .collect();
    assert!(files.iter().any(|path| path == "main.js"));
    assert_eq!(files.len(), 1);
}

#[test]
fn test_command_signatures_static_accessible() {
    let _ = &COMMAND_SIGNATURES_JS;
    assert!(CommandSignaturesJs::get("does-not-exist.js").is_none());
}
