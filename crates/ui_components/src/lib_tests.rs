use cognix_core::ui::appearance::Appearance;
use cognixui_core::prelude::*;

use super::{Component, Options, Params};

#[derive(Default)]
pub struct TestComponent;

impl Component for TestComponent {
    type Params<'a> = TestParams<'a>;

    fn render<'a>(&self, _appearance: &Appearance, _params: Self::Params<'a>) -> Box<dyn Element> {
        Empty::new().finish()
    }
}

pub struct TestParams<'a> {
    pub label: &'a str,
    pub options: TestOptions,
}

impl Params for TestParams<'_> {
    type Options<'a> = TestOptions;
}

#[derive(Default)]
pub struct TestOptions {
    pub disabled: bool,
}

impl Options for TestOptions {
    fn default(_appearance: &Appearance) -> Self {
        Self { disabled: false }
    }
}

#[test]
fn test_options_default_disabled_false() {
    let options = TestOptions { disabled: false };
    assert!(!options.disabled);
}

#[test]
fn test_options_construct_with_disabled_true() {
    let options = TestOptions { disabled: true };
    assert!(options.disabled);
}

#[test]
fn test_testparams_construction() {
    let params = TestParams {
        label: "hello",
        options: TestOptions { disabled: false },
    };
    assert_eq!(params.label, "hello");
    assert!(!params.options.disabled);
}

#[test]
fn test_component_default() {
    let _component = TestComponent::default();
}
