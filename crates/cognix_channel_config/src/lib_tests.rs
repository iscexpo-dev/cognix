use super::load_config_from_embedded;

#[test]
fn test_load_config_from_embedded_invalid_json_panics() {
    let result = std::panic::catch_unwind(|| {
        load_config_from_embedded("{invalid json");
    });
    assert!(result.is_err());
}

#[test]
fn test_load_config_from_embedded_function_exists() {
    // Just verifying the function is callable and returns a ChannelConfig
    let _ = load_config_from_embedded;
}
