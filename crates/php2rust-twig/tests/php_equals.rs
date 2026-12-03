//! PHPUnit's `assertEquals()` on two nodes: PHP compares every property
//! of the objects, recursively. [`Node::repr`] covers the class, tag,
//! documentation, attributes and children; this adds, for each node, the
//! line, the source context and the private flags the port exposes
//! (`MacroReferenceExpression::$hasCallParentheses`,
//! `SupportDefinedTestTrait::$definedTest`). Not compared:
//! `ArrayExpression::$index` (no getter; it follows from the keys) and
//! the attribute-name deprecation tables (not ported).
//!
//! Upstream: none

use twig::Node;

/// The properties of `node` and its descendants that [`Node::repr`] does
/// not show, one line per node, by path.
fn properties(node: &Node, path: &str, out: &mut Vec<String>) {
    let source = node
        .source_context()
        .map(|s| (s.name().to_owned(), s.code().to_vec()));
    out.push(format!(
        "{path}: line {}, source {source:?}, call parentheses {}, defined test {}",
        node.line(),
        node.has_call_parentheses(),
        node.is_defined_test_enabled()
    ));
    for (key, child) in node.children() {
        let name = String::from_utf8_lossy(&key.to_php_string()).into_owned();
        properties(&child, &format!("{path}/{name}"), out);
    }
}

/// `assertEquals($expected, $actual)` for nodes.
pub fn assert_php_equals(expected: &Node, actual: &Node, context: &str) {
    assert_eq!(
        String::from_utf8_lossy(&expected.repr()),
        String::from_utf8_lossy(&actual.repr()),
        "{context}"
    );
    let (mut e, mut a) = (Vec::new(), Vec::new());
    properties(expected, "", &mut e);
    properties(actual, "", &mut a);
    assert_eq!(e, a, "{context}");
}
