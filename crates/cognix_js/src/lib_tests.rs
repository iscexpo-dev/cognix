use super::js_function::JsFunction;

#[test]
fn test_js_function_type_exists() {
    // Just verify the type is accessible
    let _ = std::marker::PhantomData::<JsFunction>;
}
