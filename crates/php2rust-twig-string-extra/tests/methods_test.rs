//! The method tables of `src/methods.rs` against PHP's Reflection of the
//! three string classes (`data/string_extra.json`, "classes"): every
//! public method in `get_class_methods()` order, with its declaring class
//! and parameters, so that the calls templates make are checked and
//! coerced as PHP does and `getAttribute()` finds the same methods.
//!
//! Upstream: none

use serde_json::{Value as Json, json};
use twig_string_extra::methods::{
    BYTE, BYTE_STRING, CODE_POINT, CODE_POINT_STRING, Method, UNICODE, UNICODE_STRING,
};

use crate::data;

fn table(methods: &[Method]) -> Json {
    Json::Array(
        methods
            .iter()
            .map(|m| {
                json!([
                    m.name,
                    m.class,
                    m.is_static,
                    m.params
                        .iter()
                        .map(|p| json!([p.name, p.ty, p.default, p.variadic]))
                        .collect::<Vec<_>>()
                ])
            })
            .collect(),
    )
}

#[test]
fn method_tables_are_the_classes_methods() {
    let data = data();
    for (class, methods) in [
        (UNICODE, UNICODE_STRING),
        (CODE_POINT, CODE_POINT_STRING),
        (BYTE, BYTE_STRING),
    ] {
        assert_eq!(data["classes"][class], table(methods), "{class}");
    }
}
