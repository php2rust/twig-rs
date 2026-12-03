//! Port of `StringExtension`.
//!
//! The `u`, `slug`, `plural` and `singular` filters; the callables are in
//! `callables.rs`, the methods in `runtime.rs`. The inflectors keep no
//! state, so the extension holds none (upstream creates each once).
//!
//! Upstream: twig/string-extra extra/string-extra/StringExtension.php

use std::any::Any;

use twig::TwigCallable;
use twig::extension::Extension;

use crate::callables;

/// The extension's class.
pub const EXTENSION: &str = "Twig\\Extra\\String\\StringExtension";

/// `StringExtension`. Upstream's constructor takes the slugger of the
/// `slug` filter (an `AsciiSlugger` by default), which this port does not
/// have (README, "Known differences").
#[derive(Debug, Default)]
pub struct StringExtension;

impl StringExtension {
    /// `new StringExtension()`.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Extension for StringExtension {
    fn name(&self) -> &'static str {
        EXTENSION
    }

    fn filters(&self) -> Vec<TwigCallable> {
        callables::filters()
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}
