//! Port of Twig\RuntimeLoader\RuntimeLoaderInterface.php and
//! FactoryRuntimeLoader.php: the objects that a template's runtime
//! callables (`[SomeRuntime::class, 'method']`) run on, created on first
//! use.
//!
//! A runtime is an `Rc<dyn Any>`, which the Rust function of a callable
//! downcasts to its type ([`crate::Environment::runtime_of`]). PHP's
//! factories may throw; here they return a `Result`.
//!
//! Upstream: twig/twig src/RuntimeLoader/RuntimeLoaderInterface.php src/RuntimeLoader/FactoryRuntimeLoader.php

use std::any::Any;
use std::rc::Rc;

use crate::error::Error;

/// A runtime object.
pub type Runtime = Rc<dyn Any>;

/// A `FactoryRuntimeLoader` factory: makes the runtime of its class.
pub type RuntimeFactory = Box<dyn Fn() -> Result<Runtime, Error>>;

/// `RuntimeLoaderInterface`.
pub trait RuntimeLoaderInterface {
    /// `load($class)`: the runtime of this class, `None` when the loader
    /// does not know it.
    fn load(&self, class: &str) -> Result<Option<Runtime>, Error>;
}

/// `FactoryRuntimeLoader`: a factory for each class name.
#[derive(Default)]
pub struct FactoryRuntimeLoader {
    map: Vec<(String, RuntimeFactory)>,
}

impl FactoryRuntimeLoader {
    /// `new FactoryRuntimeLoader($map)`: class names and their factories.
    #[must_use]
    pub fn new(map: Vec<(String, RuntimeFactory)>) -> Self {
        Self { map }
    }

    /// One more class and its factory (`$map[$class] = $factory`): a
    /// class given twice keeps the last factory, as a PHP array does.
    #[must_use]
    pub fn with(
        mut self,
        class: &str,
        factory: impl Fn() -> Result<Runtime, Error> + 'static,
    ) -> Self {
        self.map.retain(|(c, _)| c != class);
        self.map.push((class.to_owned(), Box::new(factory)));
        self
    }
}

impl RuntimeLoaderInterface for FactoryRuntimeLoader {
    fn load(&self, class: &str) -> Result<Option<Runtime>, Error> {
        match self.map.iter().rev().find(|(c, _)| c == class) {
            Some((_, factory)) => factory().map(Some),
            None => Ok(None),
        }
    }
}
