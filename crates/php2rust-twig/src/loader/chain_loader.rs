//! `ChainLoader`: asks several loaders in turn.
//!
//! Upstream: twig/twig src/Loader/ChainLoader.php

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::Loader;
use crate::error::{Error, ErrorKind};
use crate::source::Source;

/// Asks its loaders in order and takes the first that has the template,
/// as `Twig\Loader\ChainLoader` does.
///
/// PHP takes any iterable of loaders and reads it on first use; here the
/// loaders are collected when the chain is made.
#[derive(Default)]
pub struct ChainLoader {
    loaders: RefCell<Vec<Rc<dyn Loader>>>,
    /// `$hasSourceCache`: `exists()` by name.
    has_source_cache: RefCell<HashMap<Vec<u8>, bool>>,
}

impl ChainLoader {
    /// `new ChainLoader($loaders)`.
    pub fn new(loaders: impl IntoIterator<Item = Rc<dyn Loader>>) -> Self {
        Self {
            loaders: RefCell::new(loaders.into_iter().collect()),
            has_source_cache: RefCell::default(),
        }
    }

    /// `addLoader($loader)`.
    pub fn add_loader(&self, loader: Rc<dyn Loader>) {
        self.loaders.borrow_mut().push(loader);
        self.has_source_cache.borrow_mut().clear();
    }

    /// `getLoaders()`.
    #[must_use]
    pub fn loaders(&self) -> Vec<Rc<dyn Loader>> {
        self.loaders.borrow().clone()
    }

    /// The first result of `get` from a loader that has `name`;
    /// otherwise upstream's `Template "%s" is not defined%s.` with the
    /// messages of the loaders that failed (`label` writes each).
    fn first<T>(
        &self,
        name: &[u8],
        get: impl Fn(&dyn Loader) -> Result<T, Error>,
        label: impl Fn(&dyn Loader, &Error) -> Vec<u8>,
    ) -> Result<T, Error> {
        let mut exceptions = Vec::new();
        for loader in self.loaders() {
            if !loader.exists(name) {
                continue;
            }
            match get(loader.as_ref()) {
                Ok(value) => return Ok(value),
                Err(e) if e.kind() == ErrorKind::Loader => {
                    exceptions.push(label(loader.as_ref(), &e));
                }
                Err(e) => return Err(e),
            }
        }
        let mut message = [b"Template \"", name, b"\" is not defined"].concat();
        if !exceptions.is_empty() {
            message.extend_from_slice(b" (");
            message.extend_from_slice(&exceptions.join(&b", "[..]));
            message.push(b')');
        }
        message.push(b'.');
        Err(Error::loader(message, -1, None))
    }
}

fn message(_loader: &dyn Loader, e: &Error) -> Vec<u8> {
    e.message().to_vec()
}

fn class_and_message(loader: &dyn Loader, e: &Error) -> Vec<u8> {
    [loader.class().as_bytes(), b": ", e.message()].concat()
}

impl Loader for ChainLoader {
    fn class(&self) -> &'static str {
        "Twig\\Loader\\ChainLoader"
    }

    fn get_source_context(&self, name: &[u8]) -> Result<Source, Error> {
        self.first(name, |loader| loader.get_source_context(name), message)
    }

    fn exists(&self, name: &[u8]) -> bool {
        if let Some(&exists) = self.has_source_cache.borrow().get(name) {
            return exists;
        }
        let exists = self.loaders().iter().any(|loader| loader.exists(name));
        self.has_source_cache
            .borrow_mut()
            .insert(name.to_vec(), exists);
        exists
    }

    fn get_cache_key(&self, name: &[u8]) -> Result<Vec<u8>, Error> {
        self.first(name, |loader| loader.get_cache_key(name), class_and_message)
    }

    fn is_fresh(&self, name: &[u8], time: i64) -> Result<bool, Error> {
        self.first(
            name,
            |loader| loader.is_fresh(name, time),
            class_and_message,
        )
    }
}
