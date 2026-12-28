use super::{AccountInfo, FirebaseError, GetAccountInfoResponse, GetAccountInfoResponsePayload};

#[test]
fn test_account_info_from_profile() {
    let info = AccountInfo::from_profile(
        "uid-123".to_string(),
        Some("https://photo.url".to_string()),
        Some("Display Name".to_string()),
        Some("user@example.com".to_string()),
    );
    assert_eq!(info.local_id, "uid-123");
    assert_eq!(info.photo_url, Some("https://photo.url".to_string()));
    assert_eq!(info.screen_name, Some("Display Name".to_string()));
    assert_eq!(info.display_name, Some("Display Name".to_string()));
    assert_eq!(info.email, Some("user@example.com".to_string()));
    assert!(info.provider_user_info.is_empty());
}

#[test]
fn test_account_info_display_name_from_profile() {
    let info = AccountInfo::from_profile(
        "uid-123".to_string(),
        None,
        Some("Profile Name".to_string()),
        None,
    );
    assert_eq!(info.display_name(), Some("Profile Name"));
}

#[test]
fn test_account_info_display_name_from_provider() {
    let info = AccountInfo {
        local_id: "uid-123".to_string(),
        photo_url: None,
        screen_name: None,
        display_name: None,
        email: None,
        provider_user_info: vec![super::ProviderUserInfo {
            display_name: Some("Provider Name".to_string()),
            email: None,
            provider_id: Some("oidc.workos".to_string()),
        }],
    };
    assert_eq!(info.display_name(), Some("Provider Name"));
}

#[test]
fn test_account_info_email_from_profile() {
    let info = AccountInfo::from_profile(
        "uid-123".to_string(),
        None,
        None,
        Some("user@example.com".to_string()),
    );
    assert_eq!(info.email().unwrap(), "user@example.com");
}

#[test]
fn test_account_info_email_from_provider() {
    let info = AccountInfo {
        local_id: "uid-123".to_string(),
        photo_url: None,
        screen_name: None,
        display_name: None,
        email: None,
        provider_user_info: vec![super::ProviderUserInfo {
            display_name: None,
            email: Some("provider@example.com".to_string()),
            provider_id: Some("oidc.workos".to_string()),
        }],
    };
    assert_eq!(info.email().unwrap(), "provider@example.com");
}

#[test]
fn test_account_info_email_missing_returns_error() {
    let info = AccountInfo {
        local_id: "uid-123".to_string(),
        photo_url: None,
        screen_name: None,
        display_name: None,
        email: None,
        provider_user_info: vec![],
    };
    assert!(info.email().is_err());
}

#[test]
fn test_account_info_has_sso_link_true() {
    let info = AccountInfo {
        local_id: "uid-123".to_string(),
        photo_url: None,
        screen_name: None,
        display_name: None,
        email: None,
        provider_user_info: vec![super::ProviderUserInfo {
            display_name: None,
            email: None,
            provider_id: Some("oidc.workos".to_string()),
        }],
    };
    assert!(info.has_sso_link());
}

#[test]
fn test_account_info_has_sso_link_false() {
    let info = AccountInfo {
        local_id: "uid-123".to_string(),
        photo_url: None,
        screen_name: None,
        display_name: None,
        email: None,
        provider_user_info: vec![super::ProviderUserInfo {
            display_name: None,
            email: None,
            provider_id: Some("google.com".to_string()),
        }],
    };
    assert!(!info.has_sso_link());
}

#[test]
fn test_account_info_has_sso_link_empty() {
    let info = AccountInfo {
        local_id: "uid-123".to_string(),
        photo_url: None,
        screen_name: None,
        display_name: None,
        email: None,
        provider_user_info: vec![],
    };
    assert!(!info.has_sso_link());
}

#[test]
fn test_firebase_error_display() {
    let err = FirebaseError {
        code: 400,
        message: "INVALID_EMAIL".to_string(),
    };
    let msg = format!("{err}");
    assert!(msg.contains("400"));
    assert!(msg.contains("INVALID_EMAIL"));
}

#[test]
fn test_get_account_info_response_payload_user_account_info() {
    let payload = GetAccountInfoResponsePayload {
        users: vec![AccountInfo::from_profile(
            "uid-123".to_string(),
            None,
            Some("Name".to_string()),
            Some("user@example.com".to_string()),
        )],
    };
    let info = payload.user_account_info().unwrap();
    assert_eq!(info.local_id, "uid-123");
}

#[test]
fn test_get_account_info_response_payload_user_account_info_empty() {
    let payload = GetAccountInfoResponsePayload { users: vec![] };
    assert!(payload.user_account_info().is_err());
}

#[test]
fn test_get_account_info_response_success_variant() {
    let payload = GetAccountInfoResponsePayload {
        users: vec![AccountInfo::from_profile(
            "uid-123".to_string(),
            None,
            None,
            None,
        )],
    };
    let response = GetAccountInfoResponse::Success(payload);
    match response {
        GetAccountInfoResponse::Success(_) => {}
        GetAccountInfoResponse::Error { error } => panic!("Expected Success, got Error: {error:?}"),
    }
}

#[test]
fn test_get_account_info_response_error_variant() {
    let error = FirebaseError {
        code: 400,
        message: "INVALID_EMAIL".to_string(),
    };
    let response = GetAccountInfoResponse::Error { error };
    match response {
        GetAccountInfoResponse::Success(_) => panic!("Expected Error, got Success"),
        GetAccountInfoResponse::Error { error } => {
            assert_eq!(error.code, 400);
        }
    }
}
