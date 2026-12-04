//! `ExtensionsTest`: the catalog against the extensions it names, for the
//! extra packages this repository ports (`twig/cache-extra` and
//! `twig/cssinliner-extra` are not: their cases are skipped, as upstream
//! skips a package that is not installed).
//!
//! Upstream: twig/extra-bundle Tests/ExtensionsTest.php

use std::rc::Rc;

use twig::Environment;
use twig::extension::Extension;
use twig_extra_bundle::{CatalogEntry, Extensions};

/// `provideCatalog()`: the entries of `EXTENSIONS`, by name.
fn provide_catalog() -> impl Iterator<Item = (&'static str, CatalogEntry)> {
    Extensions::EXTENSIONS.iter().map(|e| (e.name, *e))
}

/// `loadExtension()`: a new extension of the entry's class, `None` (the
/// test skipped) when its package is not ported. Its class is the one the
/// catalog names.
fn load_extension(entry: &CatalogEntry) -> Option<Rc<dyn Extension>> {
    let extension: Rc<dyn Extension> = match entry.name {
        "html" => Rc::new(twig_html_extra::HtmlExtension::new(None)),
        "markdown" => Rc::new(twig_markdown_extra::MarkdownExtension),
        "intl" => Rc::new(twig_intl_extra::IntlExtension::new()),
        "inky" => Rc::new(twig_inky_extra::InkyExtension::new()),
        "string" => Rc::new(twig_string_extra::StringExtension::new()),
        _ => {
            // markTestSkipped(sprintf('"%s" is not installed.', $package))
            return None;
        }
    };
    assert_eq!(entry.class, extension.name());
    Some(extension)
}

fn tags(extension: &dyn Extension) -> Vec<String> {
    extension
        .token_parsers()
        .iter()
        .map(|p| p.tag().to_owned())
        .collect()
}

fn names(callables: &[twig::TwigCallable]) -> Vec<String> {
    callables
        .iter()
        .map(|c| String::from_utf8_lossy(c.name()).into_owned())
        .collect()
}

/// `preg_grep('/^'.str_replace('\*', '\w+', preg_quote($name, '/')).'$/', $listed)`
/// is not empty: a listed name matches the dynamic name, each `*` one or
/// more word characters.
fn matches_dynamic(name: &str, listed: &str) -> bool {
    fn rest(pattern: &[&str], text: &str) -> bool {
        let Some((first, others)) = pattern.split_first() else {
            return text.is_empty();
        };
        let Some(text) = text.strip_prefix(first) else {
            return false;
        };
        if others.is_empty() {
            return text.is_empty();
        }
        let words = text
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        (1..=words).any(|n| rest(others, &text[n..]))
    }
    rest(&name.split('*').collect::<Vec<_>>(), listed)
}

/// `assertCatalogCovers()`.
fn assert_catalog_covers(listed: &[&str], declared: &[String], kind: &str, package: &str) {
    for name in declared {
        if name.contains('*') {
            assert!(
                listed.iter().any(|l| matches_dynamic(name, l)),
                "The \"{name}\" {kind} of \"{package}\" is dynamic but the catalog lists none of its variants."
            );
            continue;
        }
        assert!(
            listed.contains(&name.as_str()),
            "The \"{name}\" {kind} is declared by \"{package}\" but missing from the catalog, so nothing is suggested when a template uses it without the package installed."
        );
    }
}

#[test]
fn testCatalogOnlyListsDeclaredCallables() {
    for (_, entry) in provide_catalog() {
        let Some(extension) = load_extension(&entry) else {
            continue;
        };
        let twig = Environment::new(vec![Rc::clone(&extension)]).unwrap();
        for name in entry.filters {
            assert!(
                twig.filter(name.as_bytes()).unwrap().is_some(),
                "The \"{name}\" filter is listed for \"{}\" but the extension does not declare it, so the suggestor points to a filter that does not exist.",
                entry.package
            );
        }
        for name in entry.functions {
            assert!(
                twig.function(name.as_bytes()).unwrap().is_some(),
                "The \"{name}\" function is listed for \"{}\" but the extension does not declare it, so the suggestor points to a function that does not exist.",
                entry.package
            );
        }
        let tags = tags(extension.as_ref());
        for name in entry.tags {
            assert!(
                tags.iter().any(|t| t == name),
                "The \"{name}\" tag is listed for \"{}\" but the extension does not declare it, so the suggestor points to a tag that does not exist.",
                entry.package
            );
        }
    }
}

#[test]
fn testCatalogListsEveryDeclaredCallable() {
    for (_, entry) in provide_catalog() {
        let Some(extension) = load_extension(&entry) else {
            continue;
        };
        assert_catalog_covers(
            entry.filters,
            &names(&extension.filters()),
            "filter",
            entry.package,
        );
        assert_catalog_covers(
            entry.functions,
            &names(&extension.functions()),
            "function",
            entry.package,
        );
        assert_catalog_covers(entry.tags, &tags(extension.as_ref()), "tag", entry.package);
    }
}

#[test]
fn dynamic_names_match_as_preg_grep_does() {
    assert!(matches_dynamic("format_*_number", "format_decimal_number"));
    assert!(!matches_dynamic("format_*_number", "format__number"));
    assert!(!matches_dynamic("format_*_number", "format_a-b_number"));
    assert!(!matches_dynamic("format_*_number", "format_number"));
}
