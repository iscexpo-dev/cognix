use super::HttpServer;

#[test]
fn test_http_server_port_constant() {
    assert_eq!(super::PORT, 9277);
}

#[test]
fn test_http_server_exports_entity_and_singleton() {
    // Verify HttpServer implements Entity and SingletonEntity traits.
    fn assert_entity<T: cognixui_core::Entity>() {}
    fn assert_singleton<T: cognixui_core::SingletonEntity>() {}
    assert_entity::<HttpServer>();
    assert_singleton::<HttpServer>();
}
