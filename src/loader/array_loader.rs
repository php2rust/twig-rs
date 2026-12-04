//! `ArrayLoader`: templates given as a map of names to source code.
//!
//! Upstream: twig/twig src/Loader/ArrayLoader.php

use std::cell::RefCell;
use std::collections::HashMap;

use super::{Loader, not_defined};
use crate::error::Error;
use crate::source::Source;

/// Loads templates from a map of names to source code, as
/// `Twig\Loader\ArrayLoader` does.
#[derive(Debug, Clone, Default)]
pub struct ArrayLoader {
    templates: RefCell<HashMap<Vec<u8>, Vec<u8>>>,
}

impl ArrayLoader {
    /// `new ArrayLoader($templates)`.
    pub fn new<N: Into<Vec<u8>>, C: Into<Vec<u8>>>(
        templates: impl IntoIterator<Item = (N, C)>,
    ) -> Self {
        Self {
            templates: RefCell::new(
                templates
                    .into_iter()
                    .map(|(name, code)| (name.into(), code.into()))
                    .collect(),
            ),
        }
    }

    /// `setTemplate($name, $template)`.
    pub fn set_template(&self, name: impl Into<Vec<u8>>, template: impl Into<Vec<u8>>) {
        self.templates
            .borrow_mut()
            .insert(name.into(), template.into());
    }

    fn template(&self, name: &[u8]) -> Result<Vec<u8>, Error> {
        self.templates
            .borrow()
            .get(name)
            .cloned()
            .ok_or_else(|| not_defined(name))
    }
}

impl Loader for ArrayLoader {
    fn class(&self) -> &'static str {
        "Twig\\Loader\\ArrayLoader"
    }

    fn get_source_context(&self, name: &[u8]) -> Result<Source, Error> {
        let code = self.template(name)?;
        Ok(Source::new(code, String::from_utf8_lossy(name)))
    }

    fn exists(&self, name: &[u8]) -> bool {
        self.templates.borrow().contains_key(name)
    }

    /// `$name.':'.$template`.
    fn get_cache_key(&self, name: &[u8]) -> Result<Vec<u8>, Error> {
        let code = self.template(name)?;
        Ok([name, b":", &code].concat())
    }

    fn is_fresh(&self, name: &[u8], _time: i64) -> Result<bool, Error> {
        self.template(name).map(|_| true)
    }
}
