use super::{encrypt_anthropic_api_key_secret, encrypt_raw_secret};

#[test]
fn test_encrypt_functions_are_accessible() {
    // Just verifying the function signatures exist
    let _ = encrypt_raw_secret;
    let _ = encrypt_anthropic_api_key_secret;
}
