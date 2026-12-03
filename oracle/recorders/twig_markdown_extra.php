<?php
// twig/markdown-extra vectors (crates/php2rust-twig-markdown-extra/tests/data/markdown_extra.json):
//
// - "converter": every assertHtmlGivesMarkdown() call of
//   league/html-to-markdown's tests/HtmlConverterTest.php (the library
//   that MarkdownExtension::htmlToMarkdown() uses), run on its pinned
//   checkout: the HTML, the options, the converters the test adds, the
//   expected Markdown and what HtmlConverter::convert() returned (or the
//   exception as "Class: message");
// - "extension": MarkdownExtension::htmlToMarkdown() on the inputs below
//   (fragments and options the Twig filter gets), in order, in one PHP
//   process (the extension caches one converter per options);
// - "fixtures": every case of twig/markdown-extra's Tests/Fixtures/*.test,
//   run as Twig\Test\IntegrationTestCase runs it with the extensions of
//   Tests/IntegrationTest.php: the templates, the --DATA-- context as a
//   typed tree, and the trimmed output or the exception.
//
// Strings are base64.
// Output: crates/php2rust-twig-markdown-extra/tests/data/markdown_extra.json
// (scripts/record.sh twig-markdown-extra).

namespace {
require '/work/upstream/symfony/deprecation-contracts/function.php';
spl_autoload_register(function (string $class): void {
    $roots = [
        'Twig\\Extra\\Markdown\\' => '/work/upstream/twig/markdown-extra/',
        'Twig\\' => '/work/upstream/twig/twig/src/',
        'League\\HTMLToMarkdown\\' => '/work/upstream/league/html-to-markdown/src/',
    ];
    foreach ($roots as $prefix => $dir) {
        if (str_starts_with($class, $prefix)) {
            $file = $dir.str_replace('\\', '/', substr($class, strlen($prefix))).'.php';
            if (is_file($file)) {
                require $file;
            }

            return;
        }
    }
});
require_once '/work/upstream/twig/twig/src/Resources/core.php';
require_once '/work/upstream/twig/twig/src/Resources/escaper.php';
require_once '/work/upstream/twig/markdown-extra/Resources/functions.php';
}

// PHPUnit's TestCase, as much of it as HtmlConverterTest uses.
namespace PHPUnit\Framework {
class TestCase
{
    public function assertSame($expected, $actual): void
    {
    }

    public function assertEquals($expected, $actual): void
    {
    }
}
}

namespace League\HTMLToMarkdown\Test {
// HtmlConverterTest with its private helper made overridable.
$source = file_get_contents('/work/upstream/league/html-to-markdown/tests/HtmlConverterTest.php');
$source = str_replace(['private function assertHtmlGivesMarkdown', 'declare(strict_types=1);'], ['protected function assertHtmlGivesMarkdown', ''], $source);
eval('?>'.$source);

final class RecordingHtmlConverterTest extends HtmlConverterTest
{
    public array $records = [];
    public string $test = '';

    protected function assertHtmlGivesMarkdown(string $html, string $expectedMarkdown, array $options = [], array $converters = []): void
    {
        $record = [
            'test' => $this->test,
            'html' => base64_encode($html),
            'options' => \typed($options),
            'converters' => array_map(fn ($c) => $c::class, $converters),
            'expected' => base64_encode($expectedMarkdown),
        ];
        try {
            $markdown = new \League\HTMLToMarkdown\HtmlConverter($options);
            foreach ($converters as $converter) {
                $markdown->getEnvironment()->addConverter($converter);
            }
            $record['output'] = base64_encode($markdown->convert($html));
        } catch (\Throwable $e) {
            $record['error'] = base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
        }
        $this->records[] = $record;
    }
}
}

namespace {
use Twig\Environment;
use Twig\Extra\Markdown\MarkdownExtension;
use Twig\Loader\ArrayLoader;

// A value as a typed tree: ["n"], ["b", bool], ["i", int], ["f", repr],
// ["s", base64], ["a", [[key, value], ...]] with int keys or ["s", base64]
// keys, ["o", class] for an object.
function typed($value)
{
    if (null === $value) {
        return ['n'];
    }
    if (is_bool($value)) {
        return ['b', $value];
    }
    if (is_int($value)) {
        return ['i', $value];
    }
    if (is_float($value)) {
        return ['f', var_export($value, true)];
    }
    if (is_string($value)) {
        return ['s', base64_encode($value)];
    }
    if (is_array($value)) {
        $pairs = [];
        foreach ($value as $k => $v) {
            $pairs[] = [is_int($k) ? $k : ['s', base64_encode($k)], typed($v)];
        }

        return ['a', $pairs];
    }

    return ['o', get_debug_type($value)];
}

$out = ['converter' => [], 'extension' => [], 'fixtures' => []];

// league/html-to-markdown's HtmlConverterTest
$test = new League\HTMLToMarkdown\Test\RecordingHtmlConverterTest();
foreach (get_class_methods($test) as $method) {
    if (str_starts_with($method, 'test')) {
        $test->test = $method;
        $test->$method();
    }
}
$out['converter'] = $test->records;

// MarkdownExtension::htmlToMarkdown(): the filter's defaults with the
// HTML forms a template gives (fragments, whole documents) and the options
// a template may pass, wrong types included.
$extension = [
    ['Great', []],
    ['1. foo', []],
    ['- item', []],
    ['# title', []],
    ['foo <b>bar</b> baz', []],
    ['<b>x</b> text', []],
    ["text\n\n<p>para</p>", []],
    ['text<div>block</div>after', []],
    ['<html>Great<br>Break</html>', ['hard_break' => false]],
    ['<html><body>1. Great</body></html>', []],
    ['<body>1. Great</body>', []],
    ['<p>a</p> <b>z</b>', []],
    ['<p>a</p> text', []],
    ['<hr> <b>x</b>', []],
    ['<p>a<br> <b>x</b></p>', []],
    ['<p>a<br> <b>x</b></p>', ['hard_break' => false]],
    ['<p>a<img src="i.png"> <b>x</b></p>', []],
    ['<table><tr><td>x</td></tr></table> <b>y</b>', []],
    ['<!-- c --><p>x</p>', ['preserve_comments' => true]],
    ['<p>x</p><!-- c -->', ['preserve_comments' => true]],
    ['<p>x</p><!-- c -->', ['preserve_comments' => ['c']]],
    ['<!-- c -->text', ['preserve_comments' => true]],
    ['<html><body>Hi</body></html>', ['strip_tags' => false]],
    ['<html><body><p>Hi</p></body></html>', ['strip_tags' => false, 'remove_nodes' => '']],
    ['<span>x</span>', ['strip_tags' => false]],
    ['<p><span class="b" id="a">x &amp; y</span></p>', ['strip_tags' => false]],
    ['<head><title>T</title></head><body><p>x</p></body>', []],
    ['<head><title>T</title></head><body><p>x</p></body>', ['remove_nodes' => '']],
    ['<head><title>T</title></head><body><p>x</p></body>', ['strip_tags' => false, 'remove_nodes' => '']],
    ['<html><head><style>p{}</style></head><body><p>x</p></body></html>', []],
    ['<ul><li>a</li><li>b</li></ul>', ['list_item_style_alternate' => '*']],
    ['<ul><li>a</li><li>b</li></ul>', ['list_item_style_alternate' => '*']],
    ['<ul><li>a</li></ul><ul><li>b</li></ul>', ['list_item_style_alternate' => '*']],
    ['<ul><li>a</li></ul>', ['list_item_style' => '+']],
    ['<ul><li>a</li></ul>', ['list_item_style' => ['x']]],
    ['<ol start="3"><li>a</li><li>b</li></ol>', []],
    ['<p>x</p>', ['remove_nodes' => ['p']]],
    ['<p>x</p>', ['remove_nodes' => 'p']],
    ['<p>x</p>', ['remove_nodes' => null]],
    ['<p>x</p>', ['remove_nodes' => 1.5]],
    ['<h1>T</h1>', ['header_style' => 'atx']],
    ['<h1>T</h1>', ['header_style' => null]],
    ['<h1>Héllo wörld</h1>', []],
    ['<b>x</b><b>y</b>', ['bold_style' => '__']],
    ['<i>x</i>', ['italic_style' => true]],
    ['<p>a&amp;b &lt;c&gt; "d" \'e\'</p>', []],
    ['<p>a&nbsp;&nbsp;b</p>', []],
    ["<p>a\u{2003}b</p>", []],
    ['<code>&lt;b&gt; &amp;amp;</code>', []],
    ['<pre><code class="language-php">x &lt; y &amp;&amp; z</code></pre>', []],
    ['<pre>a <b>b</b>  c</pre>', []],
    ['<pre></pre>', []],
    ['<code>a<br>b<!-- c --></code>', []],
    ['<p><code>a` `b</code></p>', []],
    ['<section>1. text</section>', []],
    ['<div>1. x</div>', []],
    ['<div>1. x</div>', ['strip_tags' => false]],
    ['<p>&lt;!DOCTYPE html&gt;</p>', []],
    ['<a href="mailto:a@b.co">a@b.co</a>', []],
    ['<a href="mailto:a@b">a@b</a>', []],
    ['<a href="mailto:a..b@c.com">a..b@c.com</a>', []],
    ['<a href="mailto:a.b+c@d-e.example">a.b+c@d-e.example</a>', []],
    ['<a href="mailto:a@[127.0.0.1]">a@[127.0.0.1]</a>', []],
    ['<a href="https://x.test">https://x.test</a>', []],
    ['<a href="https://x.test">https://x.test</a>', ['use_autolinks' => false]],
    ['<a href="a b">t</a>', []],
    ['<a>t</a>', []],
    ['<a>t</a>', ['strip_placeholder_links' => true]],
    ['<a name="n" href="">t</a>', ['strip_tags' => false]],
    ['<img src="a.png" alt="A" title="t">', []],
    ['<blockquote><p>a</p><p>b</p></blockquote>', []],
    ['<ul><li>a<ul><li>b</li><li>c</li></ul></li><li>d</li></ul>', []],
    ['<ul><li>a<br>- b</li></ul>', []],
    ["<p>x</p>\n\n", []],
    ['   ', []],
    ['<!-- only -->', []],
    ["\xff\xfe<p>x</p>", []],
    ['<p>*a* _b_ [c] \\d</p>', []],
    ['<div>*a* _b_</div>', []],
    ['<p>&lt;!-- x</p>', []],
    // misnested formatting elements (libxml closes them, an HTML5 parser reopens them)
    ['<p><b>x</p>y', []],
    ['<b>x<p>y</p>z</b>', []],
    ['<b>x<div>y</div>z</b>', []],
    ['<i><b>x</i>y</b>', []],
    ['<a href="u"><b>x</a>y', []],
    ['<p><em>x<p>y', []],
    ["<pre>
a
b</pre>", []],
    ["<pre class=\"x\">

code</pre>", []],
    ['<ul><li>a<li>b</ul>', []],
    ['<table><tr><td>a<td>b</table>', ['strip_tags' => false]],
    ['<script>var a = "<b>";</script><p>x</p>', []],
];
foreach ($extension as [$html, $options]) {
    $record = ['html' => base64_encode($html), 'options' => typed($options)];
    try {
        $record['output'] = base64_encode(MarkdownExtension::htmlToMarkdown($html, $options));
    } catch (\Throwable $e) {
        $record['error'] = base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
    }
    $out['extension'][] = $record;
}

// Tests/IntegrationTest.php: IntegrationTestCase over Tests/Fixtures.
function parse_templates(string $test): array
{
    $templates = [];
    preg_match_all('/--TEMPLATE(?:\((.*?)\))?--(.*?)(?=\-\-TEMPLATE|$)/s', $test, $matches, \PREG_SET_ORDER);
    foreach ($matches as $match) {
        $templates[$match[1] ?: 'index.twig'] = $match[2];
    }

    return $templates;
}

$fixtures = '/work/upstream/twig/markdown-extra/Tests/Fixtures';
$files = glob($fixtures.'/*.test');
sort($files);
$problems = [];
foreach ($files as $path) {
    $relative = substr($path, strlen($fixtures) + 1);
    $test = file_get_contents($path);
    if (!preg_match('/--TEST--\s*(.*?)\s*(?:--CONDITION--\s*(.*))?\s*(?:--DEPRECATION--\s*(.*?))?\s*((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)--DATA--.*?--EXPECT--.*/s', $test, $match)) {
        $problems[] = "$relative: not an output test";
        continue;
    }
    $sources = parse_templates($match[4]);
    preg_match_all('/--DATA--(.*?)(?:--CONFIG--(.*?))?--EXPECT--(.*?)(?=\-\-DATA\-\-|$)/s', $test, $outputs, \PREG_SET_ORDER);
    foreach ($outputs as $i => $case) {
        $config = array_merge(['cache' => false, 'strict_variables' => true], ($case[2] ?? null) ? eval($case[2].';') : []);
        $templates = [];
        foreach ($sources as $name => $source) {
            $templates[$name] = $source.str_repeat(' ', $i);
        }
        $twig = new Environment(new ArrayLoader($templates), $config);
        $twig->addGlobal('global', 'global');
        $twig->addExtension(new MarkdownExtension());
        $data = eval($case[1].';');
        $record = [
            'file' => $relative,
            'case' => $i,
            'templates' => array_map(fn ($name) => [base64_encode($name), base64_encode($templates[$name])], array_keys($templates)),
            'data' => typed($data),
        ];
        try {
            $output = trim($twig->load('index.twig')->render($data), "\n ");
            $record['output'] = base64_encode($output);
            if (trim($case[3], "\n ") !== $output) {
                $problems[] = "$relative #$i: output differs from --EXPECT--";
            }
        } catch (\Exception $e) {
            $record['error'] = base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
            $problems[] = "$relative #$i: ".$e->getMessage();
        }
        $out['fixtures'][] = $record;
    }
}
if ($problems) {
    fwrite(\STDERR, implode("\n", $problems)."\n");
    exit(1);
}

echo json_encode($out, \JSON_UNESCAPED_SLASHES | \JSON_PRETTY_PRINT | \JSON_THROW_ON_ERROR), "\n";
}
