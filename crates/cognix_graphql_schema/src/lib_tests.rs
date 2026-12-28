#[test]
fn test_schema_module_exists() {
    // Just verifying the generated schema module path resolves
    fn assert_schema_module() {
        use super::schema as _;
    }
    assert_schema_module();
}
