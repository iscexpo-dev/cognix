use prost_types::FieldMask;

#[test]
fn test_empty_mask_paths() {
    let mask = FieldMask { paths: vec![] };
    assert!(mask.paths.is_empty());
}

#[test]
fn test_mask_single_path() {
    let mask = FieldMask {
        paths: vec!["name".to_string()],
    };
    assert_eq!(mask.paths, vec!["name".to_string()]);
}

#[test]
fn test_mask_multiple_paths() {
    let mask = FieldMask {
        paths: vec!["name".to_string(), "nested.value".to_string()],
    };
    assert_eq!(
        mask.paths,
        vec!["name".to_string(), "nested.value".to_string()]
    );
}

#[test]
fn test_field_mask_error_display() {
    let err = super::FieldMaskError::Decode(
        prost::DecodeError::new("test decode error"),
    );
    let msg = format!("{err}");
    assert!(msg.contains("Failed to decode dynamic message"));
}

#[test]
fn test_field_mask_error_invalid_path_display() {
    let err = super::FieldMaskError::InvalidPath("some.field".to_string());
    let msg = format!("{err}");
    assert!(msg.contains("Expected message field for nested path: some.field"));
}

#[test]
fn test_field_mask_error_unsupported_append_display() {
    let err = super::FieldMaskError::UnsupportedAppend("some.Field".to_string());
    let msg = format!("{err}");
    assert!(msg.contains("Append is unsupported for field: some.Field"));
}

#[test]
fn test_field_mask_error_from_prost_decode() {
    let decode_err: prost::DecodeError = prost::DecodeError::new("wire error");
    let field_mask_err: super::FieldMaskError = decode_err.into();
    let msg = format!("{field_mask_err}");
    assert!(msg.contains("Failed to decode dynamic message"));
}

#[test]
fn test_operation_type_is_copy() {
    use super::OperationType;
    let op1 = OperationType::Update;
    let op2 = op1; // Copy, not move
    assert!(matches!(op1, OperationType::Update));
    assert!(matches!(op2, OperationType::Update));
}

#[test]
fn test_operation_type_debug() {
    use super::OperationType;
    let op = OperationType::Append;
    let debug = format!("{op:?}");
    assert_eq!(debug, "Append");
}

#[test]
fn test_operation_type_clone() {
    use super::OperationType;
    let op1 = OperationType::Update;
    let op2 = op1.clone();
    assert!(matches!(op1, OperationType::Update));
    assert!(matches!(op2, OperationType::Update));
}

#[test]
fn test_result_type_alias() {
    fn returns_result() -> super::Result<i32> {
        Ok(42)
    }
    assert_eq!(returns_result().unwrap(), 42);
}

#[test]
fn test_result_type_alias_err() {
    fn returns_err() -> super::Result<i32> {
        Err(super::FieldMaskError::InvalidPath("x".to_string()))
    }
    assert!(returns_err().is_err());
}
