//! Where templates come from.
//!
//! [`Loader`] is `LoaderInterface`: it gives template sources, as the
//! build step that compiles templates reads them ([`ArrayLoader`],
//! [`ChainLoader`]). [`TemplateLoader`] is its runtime counterpart, giving
//! compiled templates instead of sources (templates are compiled to Rust
//! ahead of time).
//!
//! Upstream: twig/twig src/Loader/LoaderInterface.php src/Loader/ArrayLoader.php

use crate::error::Error;
use crate::source::Source;
use crate::template::CompiledTemplate;

mod array_loader;
mod chain_loader;
mod compiled_loader;
mod filesystem_loader;

pub use array_loader::ArrayLoader;
pub use chain_loader::ChainLoader;
pub use compiled_loader::CompiledLoader;
pub use filesystem_loader::{FileSystem, FilesystemLoader, MAIN_NAMESPACE, NativeFileSystem};

/// `LoaderInterface`: the sources of templates by name.
pub trait Loader {
    /// The PHP class (`$loader::class`), which `ChainLoader` puts in its
    /// error messages.
    fn class(&self) -> &str;

    /// `getSourceContext($name)`: the source of a template, or a
    /// `LoaderError` when it is not defined.
    fn get_source_context(&self, name: &[u8]) -> Result<Source, Error>;

    /// `getCacheKey($name)`: the key that tells this template's compiled
    /// form apart, or a `LoaderError`.
    fn get_cache_key(&self, name: &[u8]) -> Result<Vec<u8>, Error>;

    /// `isFresh($name, $time)`: whether the template has not changed since
    /// `time` (a Unix timestamp), or a `LoaderError`.
    fn is_fresh(&self, name: &[u8], time: i64) -> Result<bool, Error>;

    /// `exists($name)`.
    fn exists(&self, name: &[u8]) -> bool;
}

/// The compiled templates an environment can load.
pub trait TemplateLoader {
    /// The compiled template of a name (`index`: an `embed` tag's
    /// template); an error as the loader reports it (`LoaderError`).
    fn compiled(
        &self,
        name: &[u8],
        index: Option<i64>,
    ) -> Result<&'static dyn CompiledTemplate, Error>;

    /// `exists($name)`.
    fn exists(&self, name: &[u8]) -> bool {
        self.compiled(name, None).is_ok()
    }

    /// `getSourceContext($name)` (the `source()` function).
    fn source_context(&self, name: &[u8]) -> Result<Source, Error>;
}

/// A fixed set of compiled templates with their sources, as
/// `ArrayLoader` gives templates: generated code lists them.
pub struct CompiledArrayLoader {
    /// Name, index, the compiled template, and the source code.
    pub templates: &'static [CompiledEntry],
}

/// A template of a [`CompiledArrayLoader`]: name, embed index, the
/// compiled template and the source code.
pub type CompiledEntry = (
    &'static [u8],
    Option<i64>,
    &'static dyn CompiledTemplate,
    &'static [u8],
);

pub(crate) fn not_defined(name: &[u8]) -> Error {
    Error::loader(
        format!(
            "Template \"{}\" is not defined.",
            String::from_utf8_lossy(name)
        ),
        -1,
        None,
    )
}

impl TemplateLoader for CompiledArrayLoader {
    fn compiled(
        &self,
        name: &[u8],
        index: Option<i64>,
    ) -> Result<&'static dyn CompiledTemplate, Error> {
        self.templates
            .iter()
            .find(|(n, i, _, _)| *n == name && *i == index)
            .map(|(_, _, t, _)| *t)
            .ok_or_else(|| not_defined(name))
    }

    fn source_context(&self, name: &[u8]) -> Result<Source, Error> {
        self.templates
            .iter()
            .find(|(n, i, _, _)| *n == name && i.is_none())
            .map(|(n, _, _, code)| {
                Source::new(code.to_vec(), String::from_utf8_lossy(n).into_owned())
            })
            .ok_or_else(|| not_defined(name))
    }
}
