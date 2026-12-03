//! Port of Twig\Util\DeprecationCollector.php and
//! Twig\Util\TemplateDirIterator.php: the deprecations that parsing some
//! templates triggers.
//!
//! PHP installs an error handler that keeps each `E_USER_DEPRECATED`
//! message. Here [`symfony_deprecation_contracts::collect`] receives the
//! deprecations [`trigger_deprecation`](symfony_deprecation_contracts::trigger_deprecation)
//! raises on this thread while the templates are parsed.
//!
//! Upstream: twig/twig src/Util/DeprecationCollector.php src/Util/TemplateDirIterator.php

use std::path::{Path, PathBuf};
use std::{fs, io};

use symfony_deprecation_contracts::collect;

use crate::environment::Environment;
use crate::error::{Error, ErrorKind};
use crate::source::Source;

/// `DeprecationCollector`.
#[derive(Clone)]
pub struct DeprecationCollector<'a> {
    twig: &'a Environment,
}

/// Why [`DeprecationCollector::collect_dir`] failed.
#[derive(Debug)]
pub enum CollectDirError {
    /// The directory or a template could not be read: PHP's
    /// `UnexpectedValueException` from `RecursiveDirectoryIterator`, or a
    /// failed `file_get_contents()`.
    Io(io::Error),
    /// Parsing a template failed with an error other than a syntax error.
    Twig(Error),
}

impl<'a> DeprecationCollector<'a> {
    /// `new DeprecationCollector($twig)`.
    #[must_use]
    pub const fn new(twig: &'a Environment) -> Self {
        Self { twig }
    }

    /// `collectDir($dir, $ext)`: the deprecations of the templates under
    /// `dir` (recursively) whose path ends with `ext` (`.twig` in PHP's
    /// default). A template's name is its path: the directory, the
    /// platform's separator and the file name, as `RecursiveDirectoryIterator`
    /// gives it. Files come in the directory's own order.
    ///
    /// # Errors
    ///
    /// When a directory or file cannot be read, or parsing fails with an
    /// error other than a syntax error.
    pub fn collect_dir(
        &self,
        dir: impl AsRef<Path>,
        ext: &str,
    ) -> Result<Vec<Vec<u8>>, CollectDirError> {
        let mut paths = Vec::new();
        leaves(dir.as_ref(), ext.as_bytes(), &mut paths).map_err(CollectDirError::Io)?;
        let mut templates = Vec::with_capacity(paths.len());
        for path in paths {
            let contents = fs::read(&path).map_err(CollectDirError::Io)?;
            templates.push((path.to_string_lossy().into_owned(), contents));
        }
        self.collect(templates).map_err(CollectDirError::Twig)
    }

    /// `collect($iterator)`: the deprecation messages triggered while each
    /// template (a name and its contents) is tokenized and parsed. A
    /// template with a syntax error is skipped.
    ///
    /// # Errors
    ///
    /// The first error that is not a syntax error, as PHP lets any other
    /// exception through.
    pub fn collect<N, C>(
        &self,
        templates: impl IntoIterator<Item = (N, C)>,
    ) -> Result<Vec<Vec<u8>>, Error>
    where
        N: Into<String>,
        C: Into<Vec<u8>>,
    {
        let (result, deprecations) = collect(|| {
            for (name, contents) in templates {
                match self.twig.parse_source(Source::new(contents, name)) {
                    // ignore templates containing syntax errors
                    Ok(_) => {}
                    Err(error) if error.kind() == ErrorKind::Syntax => {}
                    Err(error) => return Err(error),
                }
            }
            Ok(())
        });
        result?;
        Ok(deprecations.into_iter().map(|d| d.message).collect())
    }
}

/// `RecursiveIteratorIterator(RecursiveDirectoryIterator($dir), LEAVES_ONLY)`
/// filtered by `RegexIterator('{'.preg_quote($ext).'$}')`: the files under
/// `dir` whose path ends with `ext` (or with `ext` and a newline, as `$`
/// allows). A directory is descended into, so it is never a leaf.
fn leaves(dir: &Path, ext: &[u8], out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        // a link to a directory is a leaf: no FOLLOW_SYMLINKS
        if entry.file_type()?.is_dir() {
            leaves(&path, ext, out)?;
        } else if matches_ext(path.as_os_str().as_encoded_bytes(), ext) {
            out.push(path);
        }
    }
    Ok(())
}

/// `preg_match('{'.preg_quote($ext).'$}', $path)`.
fn matches_ext(path: &[u8], ext: &[u8]) -> bool {
    path.ends_with(ext) || path.strip_suffix(b"\n").is_some_and(|p| p.ends_with(ext))
}

#[cfg(test)]
mod tests {
    use super::matches_ext;

    #[test]
    fn extension_matches_at_the_end_or_before_a_final_newline() {
        assert!(matches_ext(b"a/b.twig", b".twig"));
        assert!(matches_ext(b"a/b.twig\n", b".twig"));
        assert!(!matches_ext(b"a/b.twig.bak", b".twig"));
        assert!(matches_ext(b"a/b", b""));
    }
}
