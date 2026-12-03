# php2rust-twig-markdown-extra

A port of `twig/markdown-extra` (`8a8e3c28`, as installed by symfony/demo)
and of the library behind its `html_to_markdown` filter,
`league/html-to-markdown` 5.1.1 (`0b4066ee`), for the
[php2rust-twig](../php2rust-twig) compiler and runtime (library name
`twig_markdown_extra`). twig/markdown-extra is copyright (c) 2019-present
Fabien Potencier ([LICENSE-markdown-extra](LICENSE-markdown-extra));
league/html-to-markdown is copyright (c) 2015 Colin O'Dell, originally by
Nick Cernis ([LICENSE-html-to-markdown](LICENSE-html-to-markdown)); both
MIT. Unofficial, not affiliated with or endorsed by Twig, Symfony or The
PHP League.

## Backends

| PHP library | Rust | Why |
|---|---|---|
| league/commonmark (`CommonMarkConverter`, what `DefaultMarkdown` picks first) | [pulldown-cmark](https://crates.io/crates/pulldown-cmark) 0.13 with no extensions | CommonMark-compliant, as `CommonMarkConverter` with its default options is; comrak (AST-based, GFM-oriented) and markdown-rs (mdast) are also compliant but larger for a filter that needs only CommonMark to HTML |
| league/html-to-markdown | ported here, on [scraper](https://crates.io/crates/scraper) (html5ever) | the Rust HTML-to-Markdown crates (htmd, html2md, html-to-markdown-rs, h2m) each write their own Markdown dialect; none gives league's output, which the filter's users see. The converters are ported one by one over an arena DOM, and the libxml parse that `DOMDocument::loadHTML()` makes is emulated on top of html5ever's tree |

## Contract

| Contract | Source | Evidence |
|---|---|---|
| `MarkdownExtension`: the `markdown_to_html` filter (safe for `html` only, so it is escaped again in other contexts, such as `js`) and the `html_to_markdown` filter with its `$options` array | `MarkdownExtension.php` | IntegrationTest (both fixtures); FunctionalTest::testMarkdownToHtmlIsNotSafeInJsContext |
| `MarkdownRuntime`: common space/tab indentation removed, then the converter | `MarkdownRuntime.php` | FunctionalTest::testStripsCommonIndentation (7 cases) |
| `MarkdownInterface`, `LeagueMarkdown`, `DefaultMarkdown` | `MarkdownInterface.php`, `LeagueMarkdown.php`, `DefaultMarkdown.php` | FunctionalTest::testMarkdown (4 templates × 2 converters) |
| `htmlToMarkdown()`: the defaults `hard_break`, `strip_tags`, `remove_nodes 'head style'` under the given options; one converter for each `serialize()`d options array | `MarkdownExtension.php` | 91 filter vectors recorded from PHP (90 equal, 1 known difference) |
| The legacy `Twig\Extra\Markdown\html_to_markdown()` function and its deprecation (reported as `twig/intl-extra` 3.9.0, as upstream) | `Resources/functions.php` | LegacyFunctionsTest::testHtmlToMarkdown |
| `HtmlConverter`: options, `convert()` (sanitizing, every converter, `TableConverter`), its `InvalidArgumentException`s | league `src/*.php`, `src/Converter/*.php` | HtmlConverterTest (33 of 34; 199 of 199 recorded calls equal), CoerceTest (2) |

The PHP oracle (`scripts/record.sh twig-markdown-extra`) records every
`assertHtmlGivesMarkdown()` call of league's HtmlConverterTest, the filter
vectors and the two fixtures into `tests/data/markdown_extra.json`.

## Known differences from PHP

| Area | PHP | This port | Why |
|---|---|---|---|
| Markdown libraries | `DefaultMarkdown` takes league/commonmark, then michelf/php-markdown, erusev/parsedown, then tempest/markdown; `MichelfMarkdown`, `ErusevMarkdown` and `TempestMarkdown` exist | `LeagueMarkdown` and `DefaultMarkdown` only, both `CommonMark` | no Rust port of the other three dialects |
| `CommonMark` HTML | league/commonmark's renderer | pulldown-cmark's | both follow the CommonMark spec; they can differ in output details the spec leaves open |
| HTML parse | libxml2 2.9 (`DOMDocument::loadHTML()`, HTML 4 rules) | html5ever (HTML5 rules), with libxml's behaviour emulated: blank text in `html`/`head` dropped, comments moved into `body`, leading text wrapped in `<p>` when there is no `<body` tag, `tbody` only if written, misnested formatting elements closed, the first newline of `<pre>` kept, invalid UTF-8 read as Latin-1 | no Rust libxml-compatible HTML parser. Trees can still differ where HTML5 and libxml disagree: `<p><em>x<p>y` (libxml keeps the second `p` inside `em`; recorded as the one differing filter vector), HTML5 block elements that close a `<p>`, and foster-parented table content |
| E-mail links | `filter_var($href, FILTER_VALIDATE_EMAIL)` | an RFC 5321 check written from PHP's documentation (`src/html_to_markdown/email.rs`) | PHP's regular expression is not ported; addresses outside the recorded links may be judged differently |
| `HtmlConverter` environment | `new HtmlConverter(new Environment([...]))`, custom converters | the default converters, plus `TableConverter` | the filter never builds its own environment; HtmlConverterTest::testInstatiationWithEnvironment, EnvironmentTest and the `bin/` command tests are `n/a` |
| Converter cache | `static $converters`, for the request | a thread-local map, for the thread's life | as unbounded as PHP's; PHP clears it at the end of each request |
