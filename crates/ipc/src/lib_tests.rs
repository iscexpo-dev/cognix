use super::{ClientError, ConnectionAddress};
use crate::client::InitializationError;

#[test]
fn test_connection_address_from_string() {
    let addr: ConnectionAddress = "/tmp/test.sock".to_string().into();
    let display = format!("{addr}");
    assert_eq!(display, "/tmp/test.sock");
}

#[test]
fn test_connection_address_display() {
    let addr: ConnectionAddress = "/tmp/cognix-ipc-123.sock".to_string().into();
    assert_eq!(format!("{addr}"), "/tmp/cognix-ipc-123.sock");
}

#[test]
fn test_connection_address_clone() {
    let addr: ConnectionAddress = "/tmp/test.sock".to_string().into();
    let cloned = addr.clone();
    assert_eq!(format!("{addr}"), format!("{cloned}"));
}

#[test]
fn test_client_error_disconnected_display() {
    let err = ClientError::Disconnected;
    assert_eq!(format!("{err}"), "Connection was dropped.");
}

#[test]
fn test_client_error_response_channel_closed_display() {
    let err = ClientError::ResponseChannelClosed;
    assert_eq!(
        format!("{err}"),
        "The channel for receiving the response from the inbound message task is closed."
    );
}

#[test]
fn test_client_error_pending_request_channel_closed_display() {
    let err = ClientError::PendingRequestInfoChannelClosed;
    assert_eq!(
        format!("{err}"),
        "The channel for transmitting pending request info to the inbound message task is closed."
    );
}

#[test]
fn test_client_error_debug() {
    let err = ClientError::Disconnected;
    let debug = format!("{err:?}");
    assert!(debug.contains("Disconnected"));
}

#[test]
fn test_client_error_initialization_unsupported_platform() {
    let err = ClientError::Initialization(super::InitializationError::UnsupportedPlatform);
    let msg = format!("{err}");
    assert!(msg.contains("Failed to initialize client"));
    assert!(msg.contains("UnsupportedPlatform"));
}
