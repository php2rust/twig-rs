//! Port of twig/extra-bundle's framework-independent classes: the catalog
//! of the Twig extra packages ([`Extensions`]) and the
//! [`MissingExtensionSuggestor`] whose callbacks name the package to
//! install when a template uses one of their filters, functions or tags.
//! The bundle itself (`TwigExtraBundle`, its DI extension, configuration
//! and compiler passes) needs symfony/framework-bundle and
//! symfony/twig-bundle, which are not ported (README).
//!
//! ```
//! use twig::{Environment, Source};
//! use twig_extra_bundle::{Extensions, MissingExtensionSuggestor};
//!
//! assert_eq!(
//!     Some(("MarkdownExtension", "twig/markdown-extra")),
//!     Extensions::get_filter(b"markdown_to_html")
//! );
//!
//! // What MissingExtensionSuggestorPass registers on the `twig` service.
//! let twig = Environment::new(Vec::new()).unwrap();
//! let suggestor = MissingExtensionSuggestor;
//!
//! twig.register_undefined_filter_callback(move |name| suggestor.suggest_filter(name).map(|_| None));
//! let error = twig
//!     .compile_source(Source::new("{{ 'a'|u }}", "index.twig"))
//!     .unwrap_err();
//! assert_eq!(
//!     r#"The "u" filter is part of the StringExtension, which is not installed/enabled; try running "composer require twig/string-extra" in "index.twig"."#,
//!     String::from_utf8_lossy(error.message())
//! );
//! ```
//!
//! Upstream: none

mod extensions;
mod missing_extension_suggestor;

pub use extensions::{CatalogEntry, Extensions};
pub use missing_extension_suggestor::MissingExtensionSuggestor;
