//! Port of Twig\Extension\SandboxBridgeExtension.php and
//! Twig\Runtime\SandboxBridgeRuntime.php: `render_sandboxed()`, which
//! renders a template of a [`Sandbox`] from a trusted template.
//!
//! The runtime is loaded through the environment's runtime loaders
//! (`addRuntimeLoader()`), only when the function runs. The output is
//! safe for the strategy that the template passes as a literal
//! (`output_strategy`), which the compiler checks and does not pass to the
//! runtime (`RenderSandboxedFunction`, in [`crate::compiler`]).
//! `getLastModified()` is not ported (there is no template cache).
//!
//! Upstream: twig/twig src/Extension/SandboxBridgeExtension.php src/Runtime/SandboxBridgeRuntime.php

use std::rc::Rc;

use super::Extension;
use crate::callable::TwigCallable;
use crate::error::Error;
use crate::node::{Attr, Key, Node, NodeClass};
use crate::sandbox::Sandbox;
use crate::template::Context;

/// The class of the runtime, for the runtime loaders.
pub const RUNTIME_CLASS: &str = "Twig\\Runtime\\SandboxBridgeRuntime";

/// The PHP callable of `render_sandboxed`.
pub const CALLABLE: &str = "Twig\\Runtime\\SandboxBridgeRuntime::render";

/// The message of the compile errors of an invalid `output_strategy`.
pub const INVALID_STRATEGY: &str = "The \"output_strategy\" argument of the \"render_sandboxed\" function must be a non-empty literal string other than \"all\".";

/// `SandboxBridgeExtension`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SandboxBridgeExtension;

impl Extension for SandboxBridgeExtension {
    fn name(&self) -> &'static str {
        "Twig\\Extension\\SandboxBridgeExtension"
    }

    fn functions(&self) -> Vec<TwigCallable> {
        vec![
            TwigCallable::function("render_sandboxed", Some(CALLABLE))
                .safe_callback(safe)
                .node_class(NodeClass::RenderSandboxedFunction),
        ]
    }
}

/// `SandboxBridgeRuntime`: renders the templates of a sandbox.
pub struct SandboxBridgeRuntime {
    sandbox: Rc<Sandbox>,
}

impl SandboxBridgeRuntime {
    /// `new SandboxBridgeRuntime($sandbox)`.
    #[must_use]
    pub const fn new(sandbox: Rc<Sandbox>) -> Self {
        Self { sandbox }
    }

    /// `render($name, $context)`.
    pub fn render(&self, name: &[u8], context: Context) -> Result<Vec<u8>, Error> {
        self.sandbox.render(name, context)
    }
}

/// `RenderSandboxedFunction::getOutputStrategyName()`: the key of the
/// `output_strategy` argument (the third positional one, or a name that is
/// `outputstrategy` without underscores, in any case).
#[must_use]
pub fn output_strategy_name(arguments: &Node) -> Option<Key> {
    arguments
        .children()
        .into_iter()
        .map(|(key, _)| key)
        .find(|key| match key {
            Key::Int(i) => *i == 2,
            Key::Str(name) => String::from_utf8_lossy(name)
                .replace('_', "")
                .eq_ignore_ascii_case("outputstrategy"),
        })
}

/// The `output_strategy` literal: a non-empty string other than `all`.
#[must_use]
pub fn output_strategy(argument: &Node) -> Option<Vec<u8>> {
    if !argument.is(NodeClass::ConstantExpression) {
        return None;
    }
    match argument.attr("value") {
        Some(Attr::Str(strategy)) if !strategy.is_empty() && strategy != b"all" => Some(strategy),
        _ => None,
    }
}

/// `RenderSandboxedFunction::getSafe()`: the declared strategy, if valid.
#[expect(
    clippy::unnecessary_wraps,
    reason = "an is_safe_callback: the callable option has a fixed signature"
)]
fn safe(arguments: &Node) -> Option<Vec<Vec<u8>>> {
    let strategy = output_strategy_name(arguments)
        .and_then(|name| arguments.node(name))
        .and_then(|argument| output_strategy(&argument));
    Some(strategy.into_iter().collect())
}
