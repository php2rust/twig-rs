//! Port of DependencyInjection/Compiler/TwigCachePoolPass.php: when the
//! pool `twig.cache` decorates is already tag-aware, `twig.cache` becomes
//! an alias of it instead of a `TagAwareAdapter` around it.
//!
//! `is_a($class, TagAwareAdapterInterface::class, true)` asks the
//! container's class registry.
//!
//! Twig source copyright (c) Fabien Potencier; distributed under MIT.
//!
//! Upstream: twig/extra-bundle DependencyInjection/Compiler/TwigCachePoolPass.php

use symfony_dependency_injection::compiler::CompilerPassInterface;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// `TagAwareAdapterInterface::class`.
pub const TAG_AWARE_ADAPTER_INTERFACE: &str =
    "Symfony\\Component\\Cache\\Adapter\\TagAwareAdapterInterface";

/// `TwigCachePoolPass`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TwigCachePoolPass;

impl TwigCachePoolPass {
    pub const CLASS: &'static str =
        "Twig\\Extra\\TwigExtraBundle\\DependencyInjection\\Compiler\\TwigCachePoolPass";
}

impl CompilerPassInterface for TwigCachePoolPass {
    fn class(&self) -> &str {
        Self::CLASS
    }

    /// `process($container)`.
    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        if !container.has_definition("twig.cache") || !container.has_definition(".twig.cache.inner")
        {
            return Ok(());
        }

        let mut definition = container.get_definition(".twig.cache.inner")?;
        let mut class = definition.class();

        // while (null === $class && $definition instanceof ChildDefinition)
        while class.is_none() {
            let Some(parent) = definition.parent() else {
                break;
            };

            if !container.has_definition(&parent) && !container.has_alias(&parent) {
                return Ok(());
            }

            definition = container.find_definition(&parent)?;
            class = definition.class();
        }

        if !container.class_registry().is_a(
            class.as_deref().unwrap_or_default(),
            TAG_AWARE_ADAPTER_INTERFACE,
        ) {
            return Ok(());
        }

        container.remove_definition("twig.cache");
        container.set_alias("twig.cache", ".twig.cache.inner")?;
        Ok(())
    }
}
