//! Port of `IntlExtension`: its callables and its bounded caches of date
//! and number formatters.
//!
//! Upstream: twig/intl-extra IntlExtension.php

use std::any::Any;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use php_ext_intl::{IntlDateFormatter, NumberFormatter};
use twig::TwigCallable;
use twig::extension::Extension;

use crate::callables;

/// The extension's class.
pub const EXTENSION: &str = "Twig\\Extra\\Intl\\IntlExtension";

/// `MAX_CACHED_FORMATTERS`: the formatters kept, the oldest dropped first.
pub const MAX_CACHED_FORMATTERS: usize = 100;

/// `IntlExtension`. Upstream's constructor takes a date and a number
/// formatter prototype, which this port does not have (README, "Known
/// differences"): `new IntlExtension()`.
#[derive(Debug, Default)]
pub struct IntlExtension {
    /// `$dateFormatters`: by `locale|dateType|timeType|zone|calendar|pattern`.
    date_formatters: RefCell<VecDeque<(String, Rc<IntlDateFormatter>)>>,
    /// `$numberFormatters`: by `locale|style|attrs|textAttrs|symbols`.
    /// Each call sets its attributes on the cached formatter again.
    number_formatters: RefCell<VecDeque<NumberEntry>>,
}

/// A cached number formatter and its key.
type NumberEntry = (String, Rc<RefCell<NumberFormatter>>);

/// The cached value for a key, or a new one made by `make` and cached (the
/// oldest dropped once there are [`MAX_CACHED_FORMATTERS`]).
fn cached<T, E>(
    cache: &RefCell<VecDeque<(String, Rc<T>)>>,
    key: &str,
    make: impl FnOnce() -> Result<T, E>,
) -> Result<Rc<T>, E> {
    if let Some((_, f)) = cache.borrow().iter().find(|(k, _)| k == key) {
        return Ok(Rc::clone(f));
    }
    let formatter = Rc::new(make()?);
    let mut cache = cache.borrow_mut();
    if cache.len() >= MAX_CACHED_FORMATTERS {
        cache.pop_front();
    }
    cache.push_back((key.to_owned(), Rc::clone(&formatter)));
    Ok(formatter)
}

impl IntlExtension {
    /// `new IntlExtension()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The cached formatter for a key, or a new one made by `make` and
    /// cached (the oldest dropped once there are
    /// [`MAX_CACHED_FORMATTERS`]).
    ///
    /// # Errors
    ///
    /// What `make` returns.
    pub fn date_formatter<E>(
        &self,
        key: &str,
        make: impl FnOnce() -> Result<IntlDateFormatter, E>,
    ) -> Result<Rc<IntlDateFormatter>, E> {
        cached(&self.date_formatters, key, make)
    }

    /// The cached number formatter for a key, or a new one made by `make`
    /// and cached, as [`Self::date_formatter`].
    ///
    /// # Errors
    ///
    /// What `make` returns.
    pub fn number_formatter<E>(
        &self,
        key: &str,
        make: impl FnOnce() -> Result<NumberFormatter, E>,
    ) -> Result<Rc<RefCell<NumberFormatter>>, E> {
        cached(&self.number_formatters, key, || make().map(RefCell::new))
    }

    /// The number of cached number formatters.
    #[must_use]
    pub fn cached_number_formatters(&self) -> usize {
        self.number_formatters.borrow().len()
    }

    /// The number of cached date formatters.
    #[must_use]
    pub fn cached_date_formatters(&self) -> usize {
        self.date_formatters.borrow().len()
    }
}

impl Extension for IntlExtension {
    fn name(&self) -> &'static str {
        EXTENSION
    }

    fn filters(&self) -> Vec<TwigCallable> {
        callables::filters()
    }

    fn functions(&self) -> Vec<TwigCallable> {
        callables::functions()
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}
