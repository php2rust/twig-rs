//! Port of Twig\Extension\OptimizerExtension.php: the optimizer visitor
//! with the environment's `optimizations` mode.
//!
//! As in PHP, the constructor does not check the mode: the visitor's
//! constructor does, when the environment first asks for its visitors.
//! PHP throws there; [`Extension::node_visitors`] cannot fail, so an
//! invalid mode gives a visitor that fails the traversal with the error
//! (T016).
//!
//! Upstream: twig/twig src/Extension/OptimizerExtension.php

use super::Extension;
use crate::environment::Environment;
use crate::error::Error;
use crate::node::Node;
use crate::node_visitor::NodeVisitor;
use crate::node_visitor::optimizer::OptimizerNodeVisitor;

/// `OptimizerExtension`.
#[derive(Debug)]
pub struct OptimizerExtension {
    optimizers: i64,
}

impl OptimizerExtension {
    /// `new OptimizerExtension($optimizers)`.
    #[must_use]
    pub const fn new(optimizers: i64) -> Self {
        Self { optimizers }
    }
}

impl Extension for OptimizerExtension {
    fn name(&self) -> &'static str {
        "Twig\\Extension\\OptimizerExtension"
    }

    fn node_visitors(&self) -> Vec<Box<dyn NodeVisitor>> {
        match OptimizerNodeVisitor::new(self.optimizers) {
            Ok(visitor) => vec![Box::new(visitor)],
            Err(error) => vec![Box::new(InvalidMode(error))],
        }
    }
}

/// The visitor of an invalid mode: the constructor's error, before any
/// other visitor runs.
struct InvalidMode(Error);

impl NodeVisitor for InvalidMode {
    fn enter_node(&mut self, _node: Node, _env: &Environment) -> Result<Node, Error> {
        Err(self.0.clone())
    }

    fn leave_node(&mut self, node: Node, _env: &Environment) -> Result<Option<Node>, Error> {
        Ok(Some(node))
    }

    fn priority(&self) -> i64 {
        i64::MIN
    }
}
