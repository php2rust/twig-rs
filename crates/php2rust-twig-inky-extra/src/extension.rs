//! Port of `InkyExtension`.
//!
//! The `inky_to_html` filter; the callable is in `callables.rs`, the
//! function it calls in `runtime.rs`.
//!
//! Upstream: twig/inky-extra extra/inky-extra/InkyExtension.php

use std::any::Any;

use twig::TwigCallable;
use twig::extension::Extension;

use crate::{callables, runtime};

/// The extension's class.
pub const EXTENSION: &str = "Twig\\Extra\\Inky\\InkyExtension";

/// `InkyExtension`.
#[derive(Debug, Default)]
pub struct InkyExtension;

impl InkyExtension {
    /// `new InkyExtension()`.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// `InkyExtension::inky($body)`: `Pinky\transformString($body)`'s
    /// `saveHTML()`.
    ///
    /// # Errors
    ///
    /// `DOMDocument::loadHTML()`'s `ValueError` for an empty body.
    pub fn inky(body: &[u8]) -> Result<Vec<u8>, twig::Error> {
        runtime::inky(body)
    }
}

impl Extension for InkyExtension {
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
