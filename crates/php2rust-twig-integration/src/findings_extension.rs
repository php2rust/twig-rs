//! The extension of the PLAN.md finding scenarios
//! (`tests/data/findings_templates.json`, run by `tests/findings_test.rs`;
//! the same scenarios in PHP: `oracle/recorders/twig_findings.php`).
//!
//! `calls()` returns how many times it was called (a side effect to
//! observe evaluation order), `boom()` throws a `DomainException`
//! (`TemplateWrapperTest`), the `evil` filter and function count their
//! calls and give their argument (`SandboxStateChangeTest`), the
//! `from_runtime_*` functions call `EnvironmentTest_Runtime::fromRuntime()`
//! through the runtime loaders (`EnvironmentTest::testAddRuntimeLoader`),
//! and a node visitor builds the deprecated
//! node classes a template cannot spell: in a template whose name starts
//! with `legacy_conditional`, each print `X` becomes
//! `ConditionalExpression(X, X, 'no')` (PHP's Elvis form); with
//! `legacy_null_coalesce`, `NullCoalesceExpression(X, 'fallback')`. The
//! build script includes this file too.
//!
//! Upstream: none

use twig::extension::Extension;
use twig::node::expression::{conditional_expression, constant, null_coalesce_expression};
use twig::node::statement::print;
use twig::node_visitor::NodeVisitor;
use twig::util::callable_arguments::Parameter;
use twig::{Attr, Environment, Error, Node, NodeClass, TwigCallable};

/// `calls()` and the legacy-node visitor.
pub struct FindingsExtension;

impl Extension for FindingsExtension {
    fn name(&self) -> &'static str {
        "Twig\\Tests\\FindingsExtension"
    }

    fn functions(&self) -> Vec<TwigCallable> {
        vec![
            TwigCallable::function("calls", Some("{closure}"))
                .rust("::twig_integration::findings::calls", Vec::new()),
            TwigCallable::function("boom", Some("{closure}"))
                .rust("::twig_integration::findings::boom", Vec::new()),
            TwigCallable::function(
                "from_runtime_array",
                Some("[Twig\\Tests\\EnvironmentTest_Runtime, fromRuntime]"),
            )
            .rust(
                "::twig_integration::findings::from_runtime",
                vec![Parameter::with_default("name", Attr::Str(b"bar".to_vec()))],
            ),
            TwigCallable::function(
                "from_runtime_string",
                Some("Twig\\Tests\\EnvironmentTest_Runtime::fromRuntime"),
            )
            .rust(
                "::twig_integration::findings::from_runtime",
                vec![Parameter::with_default("name", Attr::Str(b"bar".to_vec()))],
            ),
            TwigCallable::function("evil", Some("{closure}")).rust(
                "::twig_integration::findings::evil",
                vec![Parameter::required("v")],
            ),
            TwigCallable::function("array_access", Some("{closure}"))
                .rust("::twig_integration::findings::array_access", Vec::new()),
            TwigCallable::function("countable_array_access", Some("{closure}")).rust(
                "::twig_integration::findings::countable_array_access",
                Vec::new(),
            ),
            TwigCallable::function("log_iterator", Some("{closure}")).rust(
                "::twig_integration::findings::log_iterator",
                vec![Parameter::with_default("infinite", Attr::Bool(false))],
            ),
            TwigCallable::function("log_body", Some("{closure}")).rust(
                "::twig_integration::findings::log_body",
                vec![Parameter::required("it"), Parameter::required("text")],
            ),
            TwigCallable::function("iterator_log", Some("{closure}")).rust(
                "::twig_integration::findings::iterator_log",
                vec![Parameter::required("it")],
            ),
        ]
    }

    fn filters(&self) -> Vec<TwigCallable> {
        vec![TwigCallable::filter("evil", Some("{closure}")).rust(
            "::twig_integration::findings::evil",
            vec![Parameter::required("v")],
        )]
    }

    fn node_visitors(&self) -> Vec<Box<dyn NodeVisitor>> {
        vec![Box::new(LegacyNodesVisitor)]
    }
}

/// Wraps the print expressions of the `legacy_*` templates in a legacy
/// node, after the core visitors (priority 10).
struct LegacyNodesVisitor;

impl NodeVisitor for LegacyNodesVisitor {
    fn enter_node(&mut self, node: Node, _env: &Environment) -> Result<Node, Error> {
        Ok(node)
    }

    fn leave_node(&mut self, node: Node, _env: &Environment) -> Result<Option<Node>, Error> {
        if !node.is(NodeClass::PrintNode) {
            return Ok(Some(node));
        }
        let name = node.template_name().unwrap_or_default();
        let expr = node.get_node("expr")?;
        let line = node.line();
        let wrapped = if name.starts_with("legacy_conditional") {
            conditional_expression(expr.clone(), expr, constant("no", line), line)
        } else if name.starts_with("legacy_null_coalesce") {
            null_coalesce_expression(expr, constant("fallback", line), line)?
        } else {
            return Ok(Some(node));
        };
        Ok(Some(print(wrapped, line)))
    }

    fn priority(&self) -> i64 {
        10
    }
}
