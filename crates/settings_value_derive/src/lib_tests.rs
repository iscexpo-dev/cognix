use proc_macro2::Span;

use super::{
    file_variant_name, get_cfg_attrs, get_serde_rename, get_serde_rename_all, has_serde_default,
    has_serde_flag, has_serde_skip, is_option_type,
};

#[test]
fn test_file_variant_name_default_snake_case() {
    let ident = syn::Ident::new("MyVariant", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![];
    let name = file_variant_name(&ident, &attrs, None);
    assert_eq!(name, "my_variant");
}

#[test]
fn test_file_variant_name_pascal_case_to_snake() {
    let ident = syn::Ident::new("SomeLongName", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![];
    let name = file_variant_name(&ident, &attrs, None);
    assert_eq!(name, "some_long_name");
}

#[test]
fn test_file_variant_name_with_serde_rename() {
    let ident = syn::Ident::new("MyVariant", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(rename = "custom_name")])];
    let name = file_variant_name(&ident, &attrs, None);
    assert_eq!(name, "custom_name");
}

#[test]
fn test_file_variant_name_with_container_rename_all_snake_case() {
    let ident = syn::Ident::new("MyVariant", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![];
    let name = file_variant_name(&ident, &attrs, Some("snake_case"));
    assert_eq!(name, "my_variant");
}

#[test]
fn test_file_variant_name_with_container_rename_all_camel_case() {
    let ident = syn::Ident::new("MyVariant", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![];
    let name = file_variant_name(&ident, &attrs, Some("camelCase"));
    assert_eq!(name, "my_variant");
}

#[test]
fn test_file_variant_name_with_container_rename_all_screaming_snake() {
    let ident = syn::Ident::new("MyVariant", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![];
    let name = file_variant_name(&ident, &attrs, Some("SCREAMING_SNAKE_CASE"));
    assert_eq!(name, "my_variant");
}

#[test]
fn test_file_variant_name_with_container_rename_all_lowercase() {
    let ident = syn::Ident::new("MyVariant", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![];
    let name = file_variant_name(&ident, &attrs, Some("lowercase"));
    assert_eq!(name, "myvariant");
}

#[test]
fn test_file_variant_name_serde_rename_takes_priority_over_container() {
    let ident = syn::Ident::new("MyVariant", Span::call_site());
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(rename = "explicit_name")])];
    let name = file_variant_name(&ident, &attrs, Some("snake_case"));
    assert_eq!(name, "explicit_name");
}

#[test]
fn test_get_serde_rename() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(rename = "my_field")])];
    let name = get_serde_rename(&attrs);
    assert_eq!(name, Some("my_field".to_string()));
}

#[test]
fn test_get_serde_rename_none_when_no_rename() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(skip)])];
    let name = get_serde_rename(&attrs);
    assert_eq!(name, None);
}

#[test]
fn test_get_serde_rename_empty_attrs() {
    let attrs: Vec<syn::Attribute> = vec![];
    let name = get_serde_rename(&attrs);
    assert_eq!(name, None);
}

#[test]
fn test_get_serde_rename_all() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(rename_all = "camelCase")])];
    let name = get_serde_rename_all(&attrs);
    assert_eq!(name, Some("camelCase".to_string()));
}

#[test]
fn test_get_serde_rename_all_none() {
    let attrs: Vec<syn::Attribute> = vec![];
    let name = get_serde_rename_all(&attrs);
    assert_eq!(name, None);
}

#[test]
fn test_has_serde_skip_true() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(skip)])];
    assert!(has_serde_skip(&attrs));
}

#[test]
fn test_has_serde_skip_false() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(default)])];
    assert!(!has_serde_skip(&attrs));
}

#[test]
fn test_has_serde_default_true() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(default)])];
    assert!(has_serde_default(&attrs));
}

#[test]
fn test_has_serde_default_false() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(skip)])];
    assert!(!has_serde_default(&attrs));
}

#[test]
fn test_is_option_type_true() {
    let ty: syn::Type = syn::parse_quote!(Option<String>);
    assert!(is_option_type(&ty));
}

#[test]
fn test_is_option_type_false_for_plain_type() {
    let ty: syn::Type = syn::parse_quote!(String);
    assert!(!is_option_type(&ty));
}

#[test]
fn test_is_option_type_false_for_option_alias() {
    // is_option_type only checks if the last segment ident is "Option",
    // so type aliases won't be detected.
    let ty: syn::Type = syn::parse_quote!(MyOption<String>);
    assert!(!is_option_type(&ty));
}

#[test]
fn test_has_serde_flag_true() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(skip)])];
    assert!(has_serde_flag(&attrs, "skip"));
}

#[test]
fn test_has_serde_flag_false() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(default)])];
    assert!(!has_serde_flag(&attrs, "skip"));
}

#[test]
fn test_get_cfg_attrs() {
    let cfg_attr: syn::Attribute = syn::parse_quote!(#[cfg(unix)]);
    let other_attr: syn::Attribute = syn::parse_quote!(#[serde(rename = "foo")]);
    let attrs = vec![cfg_attr, other_attr];
    let cfg_attrs = get_cfg_attrs(&attrs);
    assert_eq!(cfg_attrs.len(), 1);
    assert!(cfg_attrs[0].path().is_ident("cfg"));
}

#[test]
fn test_get_cfg_attrs_none() {
    let attrs: Vec<syn::Attribute> = vec![syn::parse_quote!(#[serde(rename = "foo")])];
    let cfg_attrs = get_cfg_attrs(&attrs);
    assert!(cfg_attrs.is_empty());
}
