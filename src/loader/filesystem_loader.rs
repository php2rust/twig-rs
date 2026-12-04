//! `FilesystemLoader`: templates found in directories, by namespace.
//!
//! The rules that decide which file a name means are upstream's:
//! `\` is `/`, repeated slashes are one, `@namespace/` selects the paths
//! of a namespace (`__main__` by default), a name cannot contain NUL nor
//! go above its directory with `..`, and the paths of a namespace are
//! searched in order. Where the files are read from is a [`FileSystem`]:
//! the disk ([`NativeFileSystem`]) when a build step resolves templates,
//! or any other table of files with the same rules.
//!
//! Upstream: twig/twig src/Loader/FilesystemLoader.php

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{MAIN_SEPARATOR_STR, Path};
use std::time::UNIX_EPOCH;
use std::{env, fs, io};

use super::Loader;
use crate::error::Error;
use crate::source::Source;

/// The files a [`FilesystemLoader`] looks into: PHP's `is_dir()`,
/// `is_file()`, `realpath()`, `file_get_contents()`, `filemtime()` and
/// `getcwd()`.
pub trait FileSystem {
    /// `is_dir($path)`.
    fn is_dir(&self, path: &str) -> bool;

    /// `is_file($path)`.
    fn is_file(&self, path: &str) -> bool;

    /// `realpath($path)`: the absolute path without `.`, `..` and links,
    /// or `None` (PHP's `false`) when it does not exist.
    fn realpath(&self, path: &str) -> Option<String>;

    /// `file_get_contents($path)`.
    ///
    /// # Errors
    ///
    /// When the file cannot be read: PHP's warning, as an
    /// `ErrorException`.
    fn read(&self, path: &str) -> Result<Vec<u8>, Error>;

    /// `filemtime($path)`: a Unix timestamp, or `None` (PHP's `false`).
    fn modified(&self, path: &str) -> Option<i64>;

    /// `getcwd()`.
    fn current_dir(&self) -> String;
}

/// The identifier of the main namespace (`MAIN_NAMESPACE`).
pub const MAIN_NAMESPACE: &str = "__main__";

/// The disk, through `std::fs`. `realpath()` has no `\\?\` prefix on
/// Windows, as PHP's.
#[derive(Debug, Clone, Copy, Default)]
pub struct NativeFileSystem;

impl FileSystem for NativeFileSystem {
    fn is_dir(&self, path: &str) -> bool {
        Path::new(path).is_dir()
    }

    fn is_file(&self, path: &str) -> bool {
        Path::new(path).is_file()
    }

    fn realpath(&self, path: &str) -> Option<String> {
        let path = dunce::canonicalize(path).ok()?;
        path.into_os_string().into_string().ok()
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, Error> {
        fs::read(path).map_err(|e| {
            Error::exception(
                "ErrorException",
                format!("file_get_contents({path}): Failed to open stream: {e}"),
            )
        })
    }

    fn modified(&self, path: &str) -> Option<i64> {
        let modified = fs::metadata(path).ok()?.modified().ok()?;
        let seconds = modified.duration_since(UNIX_EPOCH).ok()?.as_secs();
        i64::try_from(seconds).ok()
    }

    fn current_dir(&self) -> String {
        env::current_dir()
            .ok()
            .and_then(|dir| dir.into_os_string().into_string().ok())
            .unwrap_or_default()
    }
}

/// Loads templates from directories, as `Twig\Loader\FilesystemLoader`
/// does.
pub struct FilesystemLoader<F: FileSystem = NativeFileSystem> {
    files: F,
    /// `$paths`: the paths of each namespace, in the order the namespaces
    /// were first given.
    paths: RefCell<Vec<(String, Vec<String>)>>,
    /// `$cache`: the file of each normalized name found.
    cache: RefCell<HashMap<Vec<u8>, String>>,
    /// `$errorCache`: the error of each normalized name not found.
    error_cache: RefCell<HashMap<Vec<u8>, Vec<u8>>>,
    /// `$rootPath`, with a trailing directory separator.
    root_path: String,
}

impl FilesystemLoader {
    /// `new FilesystemLoader($paths, $rootPath)` on the disk.
    ///
    /// # Errors
    ///
    /// When a path is not a directory (see [`Self::add_path`]).
    pub fn new<P: Into<String>>(
        paths: impl IntoIterator<Item = P>,
        root_path: Option<&str>,
    ) -> Result<Self, Error> {
        Self::with_file_system(NativeFileSystem, paths, root_path)
    }
}

impl FilesystemLoader {
    /// The names of the templates in the paths, for a build step that
    /// compiles them all (as a cache warmer lists them): each file under a
    /// path of a namespace, as `relative/path` in the main namespace and
    /// `@namespace/relative/path` in another; sorted, without duplicates.
    /// Directories that are links are not followed.
    ///
    /// # Errors
    ///
    /// When a directory cannot be read.
    pub fn template_names(&self) -> io::Result<Vec<Vec<u8>>> {
        let mut names = Vec::new();
        for (namespace, paths) in self.paths.borrow().iter() {
            let prefix = if namespace == MAIN_NAMESPACE {
                String::new()
            } else {
                format!("@{namespace}/")
            };
            for path in paths {
                let dir = if is_absolute_path(path) {
                    path.clone()
                } else {
                    format!("{}{path}", self.root_path)
                };
                list_files(Path::new(&dir), &prefix, &mut names)?;
            }
        }
        names.sort();
        names.dedup();
        Ok(names)
    }
}

/// Adds `prefix` + the path of each file under `dir`, with `/`.
fn list_files(dir: &Path, prefix: &str, names: &mut Vec<Vec<u8>>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };
        let name = format!("{prefix}{file_name}");
        if file_type.is_dir() {
            list_files(&entry.path(), &format!("{name}/"), names)?;
        } else if entry.path().is_file() {
            names.push(name.into_bytes());
        }
    }
    Ok(())
}

impl<F: FileSystem> FilesystemLoader<F> {
    /// The identifier of the main namespace (`MAIN_NAMESPACE`).
    pub const MAIN_NAMESPACE: &'static str = MAIN_NAMESPACE;

    /// `new FilesystemLoader($paths, $rootPath)` over `files`. The root
    /// path is the current directory when `None`.
    ///
    /// # Errors
    ///
    /// When a path is not a directory (see [`Self::add_path`]).
    pub fn with_file_system<P: Into<String>>(
        files: F,
        paths: impl IntoIterator<Item = P>,
        root_path: Option<&str>,
    ) -> Result<Self, Error> {
        let mut root = match root_path {
            None => files.current_dir(),
            Some(path) => files.realpath(path).unwrap_or_else(|| path.to_owned()),
        };
        root.push_str(MAIN_SEPARATOR_STR);
        let loader = Self {
            files,
            paths: RefCell::default(),
            cache: RefCell::default(),
            error_cache: RefCell::default(),
            root_path: root,
        };
        let paths: Vec<String> = paths.into_iter().map(Into::into).collect();
        // `if ($paths)`: an empty list sets no namespace
        if !paths.is_empty() {
            loader.set_paths(paths, Self::MAIN_NAMESPACE)?;
        }
        Ok(loader)
    }

    /// `getPaths($namespace)`.
    #[must_use]
    pub fn paths(&self, namespace: &str) -> Vec<String> {
        self.namespace_paths(namespace).unwrap_or_default()
    }

    /// `getNamespaces()`.
    #[must_use]
    pub fn namespaces(&self) -> Vec<String> {
        self.paths
            .borrow()
            .iter()
            .map(|(ns, _)| ns.clone())
            .collect()
    }

    /// `setPaths($paths, $namespace)`.
    ///
    /// # Errors
    ///
    /// When a path is not a directory (see [`Self::add_path`]); the paths
    /// before it are kept, as in PHP.
    pub fn set_paths<P: Into<String>>(
        &self,
        paths: impl IntoIterator<Item = P>,
        namespace: &str,
    ) -> Result<(), Error> {
        self.with_namespace(namespace, Vec::clear);
        for path in paths {
            self.add_path(&path.into(), namespace)?;
        }
        Ok(())
    }

    /// `addPath($path, $namespace)`.
    ///
    /// # Errors
    ///
    /// A `LoaderError` when the path is not a directory.
    pub fn add_path(&self, path: &str, namespace: &str) -> Result<(), Error> {
        let path = self.checked_path(path)?;
        self.with_namespace(namespace, |paths| paths.push(path));
        Ok(())
    }

    /// `prependPath($path, $namespace)`.
    ///
    /// # Errors
    ///
    /// A `LoaderError` when the path is not a directory.
    pub fn prepend_path(&self, path: &str, namespace: &str) -> Result<(), Error> {
        let path = self.checked_path(path)?;
        self.with_namespace(namespace, |paths| paths.insert(0, path));
        Ok(())
    }

    /// The file a name means (`findTemplate($name)`), or the error that
    /// says why there is none.
    ///
    /// # Errors
    ///
    /// A `LoaderError` with upstream's message.
    pub fn find_template(&self, name: &[u8]) -> Result<String, Error> {
        self.find(name)
            .map_err(|message| Error::loader(message, -1, None))
    }

    /// Invalidates the caches (`$this->cache = $this->errorCache = []`),
    /// then the path as kept: without trailing slashes, once it is a
    /// directory.
    fn checked_path(&self, path: &str) -> Result<String, Error> {
        self.cache.borrow_mut().clear();
        self.error_cache.borrow_mut().clear();
        let check_path = if is_absolute_path(path) {
            path.to_owned()
        } else {
            format!("{}{path}", self.root_path)
        };
        if !self.files.is_dir(&check_path) {
            return Err(Error::loader(
                format!("The \"{path}\" directory does not exist (\"{check_path}\")."),
                -1,
                None,
            ));
        }
        Ok(path.trim_end_matches(['/', '\\']).to_owned())
    }

    fn namespace_paths(&self, namespace: &str) -> Option<Vec<String>> {
        self.paths
            .borrow()
            .iter()
            .find(|(ns, _)| ns == namespace)
            .map(|(_, paths)| paths.clone())
    }

    /// Changes the paths of a namespace, which is added if new.
    fn with_namespace(&self, namespace: &str, change: impl FnOnce(&mut Vec<String>)) {
        let mut all = self.paths.borrow_mut();
        if let Some((_, paths)) = all.iter_mut().find(|(ns, _)| ns == namespace) {
            change(paths);
        } else {
            let mut paths = Vec::new();
            change(&mut paths);
            all.push((namespace.to_owned(), paths));
        }
    }

    /// `findTemplate($name)`; the error is the `LoaderError` message.
    fn find(&self, name: &[u8]) -> Result<String, Vec<u8>> {
        let name = normalize_name(name);
        if let Some(path) = self.cache.borrow().get(&name) {
            return Ok(path.clone());
        }
        if let Some(message) = self.error_cache.borrow().get(&name) {
            return Err(message.clone());
        }

        let (namespace, shortname) = parse_name(&name)?;
        validate_name(shortname)?;

        let namespace = String::from_utf8_lossy(namespace);
        let Some(paths) = self.namespace_paths(&namespace) else {
            let message = format!("There are no registered paths for namespace \"{namespace}\".")
                .into_bytes();
            self.error_cache.borrow_mut().insert(name, message.clone());
            return Err(message);
        };

        let shortname = String::from_utf8_lossy(shortname);
        for path in &paths {
            let path = if is_absolute_path(path) {
                path.clone()
            } else {
                format!("{}{path}", self.root_path)
            };
            let file = format!("{path}/{shortname}");
            if self.files.is_file(&file) {
                let found = self.files.realpath(&file).unwrap_or(file);
                self.cache.borrow_mut().insert(name, found.clone());
                return Ok(found);
            }
        }

        let message = [
            b"Unable to find template \"".as_slice(),
            &name,
            b"\" (looked into: ",
            paths.join(", ").as_bytes(),
            b").",
        ]
        .concat();
        self.error_cache.borrow_mut().insert(name, message.clone());
        Err(message)
    }
}

impl<F: FileSystem> Loader for FilesystemLoader<F> {
    fn class(&self) -> &'static str {
        "Twig\\Loader\\FilesystemLoader"
    }

    fn get_source_context(&self, name: &[u8]) -> Result<Source, Error> {
        let path = self.find_template(name)?;
        let code = self.files.read(&path)?;
        Ok(Source::with_path(
            code,
            String::from_utf8_lossy(name),
            path.into_bytes(),
        ))
    }

    /// The file, relative to the root path when it is under it.
    fn get_cache_key(&self, name: &[u8]) -> Result<Vec<u8>, Error> {
        let path = self.find_template(name)?;
        Ok(path
            .strip_prefix(self.root_path.as_str())
            .unwrap_or(&path)
            .as_bytes()
            .to_vec())
    }

    fn exists(&self, name: &[u8]) -> bool {
        let name = normalize_name(name);
        if self.cache.borrow().contains_key(&name) {
            return true;
        }
        self.find(&name).is_ok()
    }

    /// `filemtime($path) < $time`; PHP's `false` is 0.
    fn is_fresh(&self, name: &[u8], time: i64) -> Result<bool, Error> {
        let path = self.find_template(name)?;
        Ok(self.files.modified(&path).unwrap_or(0) < time)
    }
}

/// `normalizeName()`: `\` is `/`, and repeated slashes are one.
fn normalize_name(name: &[u8]) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(name.len());
    for &b in name {
        let b = if b == b'\\' { b'/' } else { b };
        if b == b'/' && normalized.last() == Some(&b'/') {
            continue;
        }
        normalized.push(b);
    }
    normalized
}

/// `parseName()`: the namespace and the name in it.
fn parse_name(name: &[u8]) -> Result<(&[u8], &[u8]), Vec<u8>> {
    let Some(rest) = name.strip_prefix(b"@") else {
        return Ok((MAIN_NAMESPACE.as_bytes(), name));
    };
    let Some(pos) = rest.iter().position(|&b| b == b'/') else {
        return Err([
            b"Malformed namespaced template name \"".as_slice(),
            name,
            b"\" (expecting \"@namespace/template_name\").",
        ]
        .concat());
    };
    Ok((&rest[..pos], &rest[pos + 1..]))
}

/// `validateName()`: no NUL byte, and no `..` above the directory.
fn validate_name(name: &[u8]) -> Result<(), Vec<u8>> {
    if name.contains(&0) {
        return Err(b"A template name cannot contain NUL bytes.".to_vec());
    }
    let start = name.iter().position(|&b| b != b'/').unwrap_or(name.len());
    let name = &name[start..];
    let mut level = 0_i64;
    for part in name.split(|&b| b == b'/') {
        match part {
            b".." => level -= 1,
            b"." => {}
            _ => level += 1,
        }
        if level < 0 {
            return Err([
                b"Looks like you try to load a template outside configured directories ("
                    .as_slice(),
                name,
                b").",
            ]
            .concat());
        }
    }
    Ok(())
}

/// `isAbsolutePath()`: a leading slash, a drive (`C:\`), or a URL scheme
/// as `parse_url()` reads one.
fn is_absolute_path(file: &str) -> bool {
    let bytes = file.as_bytes();
    matches!(bytes.first(), Some(b'/' | b'\\'))
        || (bytes.len() > 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'/' | b'\\'))
        || has_url_scheme(bytes)
}

/// Whether `parse_url($file, PHP_URL_SCHEME)` is not null: a scheme
/// (`[A-Za-z0-9+.-]+`) before a `:` that is not a port (only digits up
/// to the end or a `/`).
fn has_url_scheme(bytes: &[u8]) -> bool {
    let Some(colon) = bytes.iter().position(|&b| b == b':') else {
        return false;
    };
    if colon == 0
        || !bytes[..colon]
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        return false;
    }
    let rest = &bytes[colon + 1..];
    let port_end = rest.iter().position(|&b| b == b'/').unwrap_or(rest.len());
    let port = &rest[..port_end];
    port.is_empty() || !port.iter().all(u8::is_ascii_digit)
}
