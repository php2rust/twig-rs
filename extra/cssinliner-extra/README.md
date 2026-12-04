# php2rust-twig-cssinliner-extra

A port of `twig/cssinliner-extra` (`extra/cssinliner-extra` of the
twig/twig v3.30.0 monorepo, `8c737079`) for the [php2rust-twig](../..)
compiler and runtime (library name `twig_cssinliner_extra`).
twig/cssinliner-extra is copyright (c) Fabien Potencier, MIT
([LICENSE](LICENSE)). Unofficial, not affiliated with or endorsed by Twig.

```twig
{% apply inline_css(source('email.css')) %}<p>Hello</p>{% endapply %}
```

## Backend

The filter calls `TijsVerkoyen\CssToInlineStyles\CssToInlineStyles`,
ported as php2rust-css-to-inline-styles in
[php2rust/tijsverkoyen--CssToInlineStyles-rs](https://github.com/php2rust/tijsverkoyen--CssToInlineStyles-rs)
(by git rev in the root `Cargo.toml`). That crate loads and saves the
HTML with this repository's `ext/dom` by git rev, **TEMPORARY** until the
parser moves to php2rust-compatibility-tools, so the build compiles
php2rust-dom-html twice for now (once from the path, once from git); only
bytes pass between them.

## Contract

| Contract | Source | Evidence |
|---|---|---|
| `CssInlinerExtension`: the `inline_css` filter, HTML-safe, pre-escaping its input as HTML; `inlineCss(string $body, string ...$css)` (scalars and `Stringable` coerced, otherwise the `TypeError`, which names a variadic argument by number), the style sheets joined by newlines, one inliner for the process | `CssInlinerExtension.php` | IntegrationTest (`inline_css.test`), FunctionalTest; 34 edge-case templates recorded from PHP 8.4.27 (escaping strategies, `raw`, several style sheets, argument types, errors) |
| `twig_inline_css()`: the deprecation, then `CssInlinerExtension::inlineCss()` | `Resources/functions.php` | LegacyFunctionsTest |

`tests/data/cssinliner_extra.json` is recorded by
`oracle/recorders/twig_cssinliner_extra.php`
(`scripts/record.sh twig-cssinliner-extra`).

## Known differences from PHP

| PHP | Here |
|---|---|
| CSS bytes that are not UTF-8 reaching a `style` attribute are written as they are | a `RuntimeException` naming the refusal (php2rust-css-to-inline-styles' `Error::NonUtf8Style`: php2rust-dom-html's attribute values are `String`s). Pending: when the parser moves to php2rust-compatibility-tools, its attribute values become bytes and this case matches PHP (the owner's decision) |
