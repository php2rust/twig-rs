//! The `NodeTestCase::testCompile` translations: one file per upstream
//! node test. Each renders the templates of its class in the
//! `node_compile*` sets and compares them with PHP's outcome.
//!
//! Upstream: none

use crate::findings_test::{
    compile_error_difference, environment, recorded, render_difference, sets,
};

mod add_test;
mod and_test;
mod array_test;
mod assign_context_variable_test;
mod auto_escape_test;
mod block_reference_test;
mod block_test;
mod concat_test;
mod conditional_ternary_test;
mod conditional_test;
mod constant_test;
mod context_variable_test;
mod deprecated_test;
mod div_test;
mod do_test;
mod embed_test;
mod expression_null_coalesce_test;
mod filter_test;
mod floor_div_test;
mod for_test;
mod function_test;
mod get_attr_test;
mod if_test;
mod import_test;
mod include_test;
mod macro_test;
mod macros_test;
mod mod_test;
mod module_test;
mod mul_test;
mod neg_test;
mod not_test;
mod null_coalesce_test;
mod object_destructuring_set_test;
mod or_test;
mod parent_test;
mod pos_test;
mod print_test;
mod raw_test;
mod sandbox_test;
mod sequence_destructuring_set_test;
mod set_test;
mod sub_test;
mod test_test;
mod text_test;
mod types_test;

/// Renders every template whose name starts with `prefix` in the
/// `node_compile*` sets and compares it with PHP's outcome (for a set
/// marked `compile_error`, the compilation error).
fn assert_renders_as_in_php(prefix: &str) {
    let recorded = recorded();
    let mut differences = Vec::new();
    let mut rendered = 0;
    for set in sets().into_iter().filter(|s| {
        s["name"]
            .as_str()
            .is_some_and(|n| n.starts_with("node_compile"))
    }) {
        let templates = set["templates"].as_object().expect("templates");
        if set["compile_error"].as_bool().unwrap_or(false) {
            if templates.keys().any(|n| n.starts_with(prefix)) {
                rendered += 1;
                differences.extend(compile_error_difference(&recorded, &set));
            }
            continue;
        }
        let env = environment(&set);
        for name in templates.keys().filter(|n| n.starts_with(prefix)) {
            rendered += 1;
            if let Some(difference) = render_difference(&recorded, &set, &env, name) {
                differences.push(difference);
            }
        }
    }
    assert!(rendered > 0, "no template starts with {prefix}");
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
