//! Compiled templates found through a source [`Loader`], as
//! `Environment::getTemplateClass()` finds a template's class through the
//! loader's cache key.
//!
//! A build step reads the templates through a loader (for a
//! [`super::FilesystemLoader`], the names [`super::FilesystemLoader::template_names`]
//! lists) and compiles each. At run time [`CompiledLoader`] asks the same
//! loader, with the same rules, which template a name means: the cache
//! key names the compiled template, so a loader that resolves a name to
//! another file gives another template, as PHP gives another class.
//!
//! Upstream: twig/twig src/Environment.php

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::{CompiledEntry, Loader, TemplateLoader};
use crate::error::Error;
use crate::source::Source;
use crate::template::CompiledTemplate;

/// A cache key and an embed index.
type TemplateKey = (Vec<u8>, Option<i64>);

/// The compiled templates of a source loader's templates.
pub struct CompiledLoader {
    loader: Rc<dyn Loader>,
    templates: Vec<CompiledEntry>,
    /// The compiled template of each cache key and embed index, as PHP
    /// keeps a class per cache key.
    by_key: RefCell<HashMap<TemplateKey, &'static dyn CompiledTemplate>>,
}

impl CompiledLoader {
    /// The compiled `templates` (name, embed index, template, source code)
    /// of the templates `loader` gives.
    pub fn new(loader: Rc<dyn Loader>, templates: impl IntoIterator<Item = CompiledEntry>) -> Self {
        Self {
            loader,
            templates: templates.into_iter().collect(),
            by_key: RefCell::default(),
        }
    }

    /// The source loader.
    #[must_use]
    pub fn loader(&self) -> &Rc<dyn Loader> {
        &self.loader
    }

    /// The compiled template of a source: the one compiled from the same
    /// code under the same name, else from the same code (PHP compiles a
    /// file once, under the first name it is loaded by). An embedded
    /// template (`index`) is listed after its template.
    fn find(&self, source: &Source, index: Option<i64>) -> Option<&'static dyn CompiledTemplate> {
        let same_code =
            |(_, (_, i, _, code)): &(usize, &CompiledEntry)| i.is_none() && *code == source.code();
        let (position, (name, ..)) = self
            .templates
            .iter()
            .enumerate()
            .filter(same_code)
            .find(|(_, (n, ..))| *n == source.name().as_bytes())
            .or_else(|| self.templates.iter().enumerate().find(same_code))?;
        let Some(index) = index else {
            return Some(self.templates[position].2);
        };
        self.templates[position + 1..]
            .iter()
            .take_while(|(n, i, ..)| i.is_some() && n == name)
            .find(|(_, i, ..)| *i == Some(index))
            .map(|(_, _, template, _)| *template)
    }
}

impl TemplateLoader for CompiledLoader {
    /// `getCacheKey($name)`, then the template compiled from
    /// `getSourceContext($name)`. A template whose source is not the one
    /// the build compiled is a `LoaderError`: templates are compiled
    /// ahead of time (T031), there is nothing to recompile.
    fn compiled(
        &self,
        name: &[u8],
        index: Option<i64>,
    ) -> Result<&'static dyn CompiledTemplate, Error> {
        let key = (self.loader.get_cache_key(name)?, index);
        if let Some(template) = self.by_key.borrow().get(&key) {
            return Ok(*template);
        }
        let source = self.loader.get_source_context(name)?;
        let template = self.find(&source, index).ok_or_else(|| {
            Error::loader(
                format!(
                    "Template \"{}\" was not compiled: its source is not the one the build read.",
                    String::from_utf8_lossy(name)
                ),
                -1,
                None,
            )
        })?;
        self.by_key.borrow_mut().insert(key, template);
        Ok(template)
    }

    fn exists(&self, name: &[u8]) -> bool {
        self.loader.exists(name)
    }

    fn source_context(&self, name: &[u8]) -> Result<Source, Error> {
        self.loader.get_source_context(name)
    }
}
