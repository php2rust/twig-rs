# php2rust-twig-extra-bundle

A port of the framework-independent part of `twig/extra-bundle` v3.29.0
(`aaa2993e`) for the [php2rust-twig](../..) compiler and runtime (library
name `twig_extra_bundle`). twig/extra-bundle is copyright (c) Fabien
Potencier, MIT ([LICENSE](LICENSE)). Unofficial, not affiliated with or
endorsed by Twig or Symfony.

## Contract

| Contract | Source | Evidence |
|---|---|---|
| `Extensions`: the catalog of the seven Twig extra packages (name, class, short class name, Composer package, filters, functions, tags, in upstream's order); `getClasses()`; `getFilter()`, `getFunction()` and `getTag()` (the first package that lists the name, compared as bytes, else none) | `Extensions.php` | ExtensionsTest (2 ported, 1 n/a); `getClasses()` and the three lookups of every listed name and of names not listed, recorded from PHP |
| `MissingExtensionSuggestor`: `suggestFilter()`, `suggestFunction()` and `suggestTag()` throw upstream's `SyntaxError` for a listed name and give `false` otherwise; as the undefined-filter, -function and -tag callbacks of an environment, the error carries the template name as PHP's does | `MissingExtensionSuggestor.php` | 25 templates compiled with the callbacks registered (`compileSource()`), recorded from PHP 8.4.27 (`tests/data/extra_bundle.json`, `oracle/recorders/twig_extra_bundle.php`, `scripts/record.sh twig-extra-bundle`): all equal |

ExtensionsTest checks the catalog against the five extra packages this
repository ports (html, inky, intl, markdown, string). twig/cache-extra
and twig/cssinliner-extra are not ported, so their cases are skipped, as
upstream skips a package that is not installed.

## Not ported

The bundle itself is not ported: `TwigExtraBundle`, `TwigExtraExtension`,
`Configuration`, the `MissingExtensionSuggestorPass` and
`TwigCachePoolPass` compiler passes, `LeagueCommonMarkConverterFactory` and
the `Resources/config/*.php` service definitions. They are a Symfony
bundle: they need symfony/framework-bundle and symfony/twig-bundle (not
ported) and the bundle and DI extension classes of symfony/http-kernel and
symfony/dependency-injection (pending in php2rust/symfony--symfony-rs).
Their rows are `pending` in `parity/twig/extra-bundle.tsv` and
`parity/classes/twig/extra-bundle.tsv`. Without the container, register
the suggestor's callbacks on the environment yourself (the crate docs show
how).
