//! `MissingExtensionSuggestor`: the undefined-filter, -function and -tag
//! callbacks that name the extra package to install.
//!
//! Upstream: twig/extra-bundle MissingExtensionSuggestor.php

use twig::Error;

use crate::Extensions;

/// `MissingExtensionSuggestor`.
///
/// In PHP, `MissingExtensionSuggestorPass`
/// registers its methods on the `twig` service in debug mode
/// (`registerUndefinedFilterCallback([$suggestor, 'suggestFilter'])` and
/// the function and tag callbacks); in Rust, register a closure that
/// calls the method and gives no callable (`false` in PHP), as the crate
/// docs show.
#[derive(Debug, Clone, Copy, Default)]
pub struct MissingExtensionSuggestor;

#[expect(
    clippy::unused_self,
    reason = "PHP's instance methods, which the container registers as callbacks"
)]
impl MissingExtensionSuggestor {
    /// `suggestFilter($name)`: `false` for a filter the catalog does not
    /// list.
    ///
    /// # Errors
    ///
    /// The `SyntaxError` that names the package of a listed filter.
    pub fn suggest_filter(self, name: &[u8]) -> Result<bool, Error> {
        match Extensions::get_filter(name) {
            Some((class_name, package)) => Err(suggestion("filter", name, class_name, package)),
            None => Ok(false),
        }
    }

    /// `suggestFunction($name)`, as [`Self::suggest_filter`].
    ///
    /// # Errors
    ///
    /// The `SyntaxError` that names the package of a listed function.
    pub fn suggest_function(self, name: &[u8]) -> Result<bool, Error> {
        match Extensions::get_function(name) {
            Some((class_name, package)) => Err(suggestion("function", name, class_name, package)),
            None => Ok(false),
        }
    }

    /// `suggestTag($name)`, as [`Self::suggest_filter`].
    ///
    /// # Errors
    ///
    /// The `SyntaxError` that names the package of a listed tag.
    pub fn suggest_tag(self, name: &[u8]) -> Result<bool, Error> {
        match Extensions::get_tag(name) {
            Some((class_name, package)) => Err(suggestion("tag", name, class_name, package)),
            None => Ok(false),
        }
    }
}

/// `new SyntaxError(sprintf('The "%s" %s is part of the %s, which is not
/// installed/enabled; try running "composer require %s".', ...))`.
fn suggestion(kind: &str, name: &[u8], class_name: &str, package: &str) -> Error {
    let mut message = b"The \"".to_vec();
    message.extend_from_slice(name);
    message.extend_from_slice(
        format!(
            "\" {kind} is part of the {class_name}, which is not installed/enabled; try running \"composer require {package}\"."
        )
        .as_bytes(),
    );
    Error::syntax(message, -1, None)
}
