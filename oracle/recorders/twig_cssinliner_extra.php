<?php
// twig/cssinliner-extra vectors (extra/cssinliner-extra/tests/data/cssinliner_extra.json):
//
// - "templates": the templates below rendered as IntegrationTestCase
//   renders a fixture (the filter's pre-escaping, autoescape strategies,
//   argument types, errors, several style sheets);
// - "fixtures": every case of Tests/Fixtures/*.test, run as
//   Twig\Test\IntegrationTestCase runs it with the extensions of
//   Tests/IntegrationTest.php.
//
// Strings are base64. Errors are "Class: message".
// Output: extra/cssinliner-extra/tests/data/cssinliner_extra.json
// (scripts/record.sh twig-cssinliner-extra).

namespace {
require '/work/upstream/symfony/deprecation-contracts/function.php';
spl_autoload_register(function (string $class): void {
    $roots = [
        'Twig\\Extra\\CssInliner\\' => '/work/upstream/twig/twig/extra/cssinliner-extra/',
        'Twig\\' => '/work/upstream/twig/twig/src/',
        'TijsVerkoyen\\CssToInlineStyles\\' => '/work/upstream/tijsverkoyen/css-to-inline-styles/src/',
        'Symfony\\Component\\CssSelector\\' => '/work/upstream/symfony/css-selector/',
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
require_once '/work/upstream/twig/twig/extra/cssinliner-extra/Resources/functions.php';
}

namespace {
use Twig\Environment;
use Twig\Extra\CssInliner\CssInlinerExtension;
use Twig\Loader\ArrayLoader;

function error(\Throwable $e): string
{
    return base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
}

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

$problems = [];
$out = ['templates' => [], 'fixtures' => []];

// The filter in templates: pre-escaping, strategies, types, errors.
$templates = [
    ['{{ payload|inline_css }}', ['payload' => '<script>alert(1)</script>']],
    ["{% autoescape 'js' %}{% apply inline_css %}<p>x</p>{% endapply %}{% endautoescape %}", []],
    ['{{ "<p>x</p>"|inline_css }}', []],
    ['{{ "<p>x</p>"|raw|inline_css }}', []],
    ['{{ "<p>x</p>"|raw|inline_css("p { color: red }") }}', []],
    ['{{ "<p>x</p>"|raw|inline_css("p { color: red }", "p { color: blue }") }}', []],
    ['{{ "<p>x</p>"|raw|inline_css("p { color: red }", "p { margin: 0 }", "") }}', []],
    ['{{ "<p>x</p>"|raw|inline_css(css) }}', ['css' => 'p { color: "red" }']],
    ['{{ "<p>x</p>"|raw|inline_css("p { color: red }"|raw) }}', []],
    ['{{ "<p>x</p>"|raw|inline_css("<b>") }}', []],
    ['{{ html|inline_css("p { color: red }") }}', ['html' => '<p>a & b</p>']],
    ['{% apply inline_css("p { color: red }") %}<p>{{ "<b>" }}</p>{% endapply %}', []],
    ['{% apply inline_css("p { color: red }") %}<p>{{ "<b>"|raw }}</p>{% endapply %}', []],
    ['{% autoescape false %}{{ "<p>x</p>"|inline_css("p { color: red }") }}{% endautoescape %}', []],
    ['{% autoescape "js" %}{{ "<p>x</p>"|inline_css }}{% endautoescape %}', []],
    ['{% autoescape "html" %}{{ "<p>x</p>"|raw|inline_css }}{% endautoescape %}', []],
    ['{{ "<p>x</p>"|raw|inline_css|upper }}', []],
    ['{{ ""|inline_css }}', []],
    ['{{ null|inline_css }}', []],
    ['{{ " "|inline_css }}', []],
    ['{{ "<!-- c -->"|raw|inline_css }}', []],
    ['{{ 42|inline_css }}', []],
    ['{{ 1.5|inline_css }}', []],
    ['{{ true|inline_css }}', []],
    ['{{ [1]|inline_css }}', []],
    ['{{ "<p>x</p>"|raw|inline_css(null) }}', []],
    ['{{ "<p>x</p>"|raw|inline_css([1]) }}', []],
    ['{{ "<p>x</p>"|raw|inline_css("p { color: red }", [1]) }}', []],
    ['{{ "<p>x</p>"|raw|inline_css(42) }}', []],
    ['{{ "<p>é</p>"|raw|inline_css("p { color: red }") }}', []],
    ['{{ "<p class=\'a\'>x</p>"|raw|inline_css(".a { color: red } p { color: blue }") }}', []],
    ['{{ "<!DOCTYPE html><html><body><p>x</p></body></html>"|raw|inline_css("p { color: red }") }}', []],
    ['{{ "<style>p { color: red }</style><p>x</p>"|raw|inline_css("p { margin: 0 }") }}', []],
    ['{% set x = "<p>x</p>"|raw|inline_css("p { color: red }") %}{{ x }}', []],
    // CSS bytes that are not UTF-8 reach the style attribute as they are.
    ['{{ "<p>x</p>"|raw|inline_css(css) }}', ['css' => "p { font-family: \xE9t\xE9 }"]],
    ['{{ "<p>x</p>"|raw|inline_css(css) }}', ['css' => "p { content: \"\xFF\xC3\" }"]],
];
foreach ($templates as [$template, $data]) {
    $record = ['template' => base64_encode($template), 'data' => typed($data)];
    try {
        $twig = new Environment(new ArrayLoader(['index.twig' => $template]), ['cache' => false, 'strict_variables' => true]);
        $twig->addGlobal('global', 'global');
        $twig->addExtension(new CssInlinerExtension());
        $record['output'] = base64_encode($twig->load('index.twig')->render($data));
    } catch (\Throwable $e) {
        $record['error'] = error($e);
    }
    $out['templates'][] = $record;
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

$fixtures = '/work/upstream/twig/twig/extra/cssinliner-extra/Tests/Fixtures';
$files = glob($fixtures.'/*.test');
sort($files);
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
        $twig->addExtension(new CssInlinerExtension());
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
            $record['error'] = error($e);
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
