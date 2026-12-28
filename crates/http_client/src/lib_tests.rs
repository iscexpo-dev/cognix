use super::headers;

#[test]
fn test_headers_client_release_version_header_key() {
    assert_eq!(
        headers::CLIENT_RELEASE_VERSION_HEADER_KEY,
        "X-Cognix-Client-Version"
    );
}

#[test]
fn test_headers_cognix_os_category() {
    assert_eq!(headers::COGNIX_OS_CATEGORY, "X-Cognix-OS-Category");
}

#[test]
fn test_headers_cognix_os_name() {
    assert_eq!(headers::COGNIX_OS_NAME, "X-Cognix-OS-Name");
}

#[test]
fn test_headers_cognix_os_version() {
    assert_eq!(headers::COGNIX_OS_VERSION, "X-Cognix-OS-Version");
}

#[test]
fn test_headers_cognix_os_linux_kernel_version() {
    assert_eq!(
        headers::COGNIX_OS_LINUX_KERNEL_VERSION,
        "X-Cognix-OS-Linux-Kernel-Version"
    );
}

#[test]
fn test_headers_cognix_client_id() {
    assert_eq!(headers::COGNIX_CLIENT_ID, "X-Cognix-Client-ID");
}
