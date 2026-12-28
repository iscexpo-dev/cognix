use super::{LogConfig, LogDestination};

#[test]
fn test_log_destination_debug() {
    assert_eq!(format!("{:?}", LogDestination::File), "File");
    assert_eq!(format!("{:?}", LogDestination::Stderr), "Stderr");
}

#[test]
fn test_log_destination_clone() {
    let dest = LogDestination::File;
    let cloned = dest.clone();
    assert_eq!(cloned, LogDestination::File);
}

#[test]
fn test_log_destination_copy() {
    let dest = LogDestination::Stderr;
    let copied = dest; // Copy, not move
    assert_eq!(dest, LogDestination::Stderr);
    assert_eq!(copied, LogDestination::Stderr);
}

#[test]
fn test_log_destination_partial_eq() {
    assert_eq!(LogDestination::File, LogDestination::File);
    assert_eq!(LogDestination::Stderr, LogDestination::Stderr);
    assert_ne!(LogDestination::File, LogDestination::Stderr);
}

#[test]
fn test_log_config_default_values() {
    let config = LogConfig {
        is_cli: false,
        log_destination: None,
    };
    assert!(!config.is_cli);
    assert_eq!(config.log_destination, None);
}

#[test]
fn test_log_config_with_cli() {
    let config = LogConfig {
        is_cli: true,
        log_destination: Some(LogDestination::Stderr),
    };
    assert!(config.is_cli);
    assert_eq!(config.log_destination, Some(LogDestination::Stderr));
}

#[test]
fn test_log_config_clone() {
    let config = LogConfig {
        is_cli: true,
        log_destination: Some(LogDestination::File),
    };
    let cloned = config.clone();
    assert_eq!(cloned.is_cli, true);
    assert_eq!(cloned.log_destination, Some(LogDestination::File));
}

#[test]
fn test_log_config_copy() {
    let config = LogConfig {
        is_cli: false,
        log_destination: Some(LogDestination::Stderr),
    };
    let copied = config; // Copy, not move
    assert!(!config.is_cli);
    assert_eq!(copied.log_destination, Some(LogDestination::Stderr));
}

#[test]
fn test_log_config_debug() {
    let config = LogConfig {
        is_cli: true,
        log_destination: None,
    };
    let debug = format!("{config:?}");
    assert!(debug.contains("LogConfig"));
    assert!(debug.contains("is_cli: true"));
    assert!(debug.contains("log_destination: None"));
}
