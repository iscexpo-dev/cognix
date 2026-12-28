use chrono::{TimeZone, Utc};

use super::scalars::time::ServerTimestamp;

#[test]
fn test_server_timestamp_new_and_timestamp_micros() {
    let dt = Utc.with_ymd_and_hms(2024, 1, 15, 10, 30, 0).unwrap();
    let ts = ServerTimestamp::new(dt);
    assert_eq!(ts.timestamp_micros(), dt.timestamp_micros());
    assert_eq!(ts.utc(), dt);
}

#[test]
fn test_server_timestamp_from_unix_timestamp_micros() {
    let micros: i64 = 1_705_312_200_000_000;
    let ts = ServerTimestamp::from_unix_timestamp_micros(micros).unwrap();
    assert_eq!(ts.timestamp_micros(), micros);
}

#[test]
fn test_server_timestamp_from_unix_timestamp_micros_invalid() {
    // A negative value far outside valid range should fail
    let result = ServerTimestamp::from_unix_timestamp_micros(i64::MIN);
    assert!(result.is_err());
}

#[test]
fn test_server_timestamp_from_datetime() {
    let dt = Utc::now();
    let ts: ServerTimestamp = dt.into();
    assert_eq!(ts.utc(), dt);
}

#[test]
fn test_server_timestamp_ord() {
    let early = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
    let late = Utc.with_ymd_and_hms(2024, 12, 31, 23, 59, 59).unwrap();
    let early_ts = ServerTimestamp::new(early);
    let late_ts = ServerTimestamp::new(late);
    assert!(early_ts < late_ts);
    assert!(late_ts > early_ts);
    assert_eq!(early_ts, early_ts);
}

#[test]
fn test_server_timestamp_partial_eq() {
    let dt = Utc.with_ymd_and_hms(2024, 6, 15, 12, 0, 0).unwrap();
    let ts1 = ServerTimestamp::new(dt);
    let ts2 = ServerTimestamp::new(dt);
    assert_eq!(ts1, ts2);
}

#[test]
fn test_server_timestamp_debug() {
    let dt = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
    let ts = ServerTimestamp::new(dt);
    let debug = format!("{ts:?}");
    assert!(!debug.is_empty());
}

#[test]
fn test_server_timestamp_clone_copy() {
    let dt = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
    let ts = ServerTimestamp::new(dt);
    let cloned = ts.clone();
    let copied = ts; // Copy, not move
    assert_eq!(cloned, copied);
}
