<?php
// twig/cache-extra vectors (extra/cache-extra/tests/data/cache_extra.json):
//
// - "functional": the templates of Tests/FunctionalTest.php, each in its
//   own environment as the test makes it (name "index", CacheExtension, a
//   runtime loader giving CacheRuntime over an ArrayAdapter), rendered
//   once, or the exception;
// - "templates": edge cases of the tag (keys of each type, invalid keys,
//   ttl and tags values, modifiers, the body's scope and errors,
//   escaping), rendered as IntegrationTestCase renders a fixture;
// - "fixtures": every case of Tests/Fixtures/*.test, run as
//   Twig\Test\IntegrationTestCase runs it with the extensions and runtime
//   loaders of Tests/IntegrationTest.php.
//
// Each record holds its templates ([name, source] pairs, the first one
// rendered). Strings are base64. Errors are "Class: message".
// Output: extra/cache-extra/tests/data/cache_extra.json
// (scripts/record.sh twig-cache-extra).

require '/work/upstream/symfony/deprecation-contracts/function.php';
require '/work/upstream/symfony/polyfill-deepclone/bootstrap.php';
spl_autoload_register(function (string $class): void {
    $roots = [
        'Twig\\Extra\\Cache\\' => '/work/upstream/twig/cache-extra/extra/cache-extra/',
        'Twig\\' => '/work/upstream/twig/twig/src/',
        'Symfony\\Component\\Cache\\' => '/work/upstream/symfony/cache/',
        'Symfony\\Contracts\\Cache\\' => '/work/upstream/symfony/cache-contracts/',
        'Symfony\\Contracts\\Service\\' => '/work/upstream/symfony/service-contracts/',
        'Symfony\\Component\\VarExporter\\' => '/work/upstream/symfony/var-exporter/',
        'Symfony\\Polyfill\\DeepClone\\' => '/work/upstream/symfony/polyfill-deepclone/',
        'Psr\\Cache\\' => '/work/upstream/psr/cache/src/',
        'Psr\\Log\\' => '/work/upstream/psr/log/src/',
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

use Symfony\Component\Cache\Adapter\ArrayAdapter;
use Twig\Environment;
use Twig\Extra\Cache\CacheExtension;
use Twig\Extra\Cache\CacheRuntime;
use Twig\Loader\ArrayLoader;
use Twig\RuntimeLoader\RuntimeLoaderInterface;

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

// Tests/IntegrationTest.php's runtime loader: a new ArrayAdapter for each
// environment (the environment keeps the runtime it loads).
function environment(array $templates, array $options): Environment
{
    $twig = new Environment(new ArrayLoader($templates), $options);
    $twig->addExtension(new CacheExtension());
    $twig->addRuntimeLoader(new class implements RuntimeLoaderInterface {
        public function load(string $class): ?object
        {
            return CacheRuntime::class === $class ? new CacheRuntime(new ArrayAdapter()) : null;
        }
    });

    return $twig;
}

function render(array $templates, array $data, array $options): array
{
    $record = [
        'templates' => array_map(fn ($name) => [base64_encode($name), base64_encode($templates[$name])], array_keys($templates)),
        'data' => typed($data),
    ];
    try {
        $twig = environment($templates, $options);
        if (isset($options['global'])) {
            $twig->addGlobal('global', 'global');
        }
        $record['output'] = base64_encode($twig->load(array_key_first($templates))->render($data));
    } catch (\Throwable $e) {
        $record['error'] = error($e);
    }

    return $record;
}

$problems = [];
$out = ['functional' => [], 'templates' => [], 'fixtures' => []];

// Tests/FunctionalTest.php's templates, in the order of its tests.
foreach ([
    '{% cache "city;v1" %}{{- city -}}{% endcache %}',
    '{% cache "ttl_no_args" ttl() %}{% endcache %}',
    '{% cache "ttl_too_many_args" ttl(0, 1) %}{% endcache %}',
    '{% cache "tags_no_args" tags() %}{% endcache %}',
    '{% cache "tags_too_many_args" tags(["foo"], 1) %}{% endcache %}',
] as $template) {
    $out['functional'][] = render(['index' => $template], ['city' => 'Paris'], []);
}

// The tag: keys, modifiers, the body's scope and errors, escaping.
$templates = [
    ['{% cache "a" %}x{% endcache %}', []],
    ['{% cache key %}{{ v }}{% endcache %}', ['key' => 'k', 'v' => 'value']],
    ['{% cache 1 %}int{% endcache %}', []],
    ['{% cache 1.5 %}float{% endcache %}', []],
    ['{% cache true %}bool{% endcache %}', []],
    ['{% cache false %}false{% endcache %}', []],
    ['{% cache null %}null{% endcache %}', []],
    ['{% cache [] %}array{% endcache %}', []],
    ['{% cache "" %}empty{% endcache %}', []],
    ['{% cache "a{b" %}reserved{% endcache %}', []],
    ['{% cache "a:b@c" %}reserved{% endcache %}', []],
    ['{% cache "é ü" %}utf8{% endcache %}', []],
    ['{% cache "a" ttl(10) %}x{% endcache %}', []],
    ['{% cache "a" ttl(null) %}x{% endcache %}', []],
    ['{% cache "a" ttl(0) %}x{% endcache %}', []],
    ['{% cache "a" ttl("10") %}x{% endcache %}', []],
    ['{% cache "a" ttl(1.5) %}x{% endcache %}', []],
    ['{% cache "a" ttl(true) %}x{% endcache %}', []],
    ['{% cache "a" ttl([]) %}x{% endcache %}', []],
    ['{% cache "a" ttl(1) ttl(2) %}x{% endcache %}', []],
    ['{% cache "a" tags(["t"]) %}x{% endcache %}', []],
    ['{% cache "a" tags("t") %}x{% endcache %}', []],
    ['{% cache "a" ttl(5) tags(["t"]) %}x{% endcache %}', []],
    ['{% cache "a" foo(1) %}x{% endcache %}', []],
    ['{% cache "a" ttl %}x{% endcache %}', []],
    ['{% cache "a" ttl(1 %}x{% endcache %}', []],
    ['{% cache "a" %}x', []],
    ['{% cache %}x{% endcache %}', []],
    ['{% cache "a" %}x{% endcache "a" %}', []],
    ['{% for i in 1..3 %}{% cache "loop" %}{{ i }}{% endcache %}{% endfor %}', []],
    ['{% for i in 1..3 %}{% cache "loop" ~ i %}{{ i }}{% endcache %}{% endfor %}', []],
    ['{% for i in 1..3 %}{% cache "loop" ttl(-1) %}{{ i }}{% endcache %}{% endfor %}', []],
    ['{% for i in 1..3 %}{% cache "loop" ttl(0) %}{{ i }}{% endcache %}{% endfor %}', []],
    ['{% cache "a" %}1{% endcache %}{% cache "a" %}2{% endcache %}', []],
    ['{% cache "a" %}{% cache "b" %}inner{% endcache %}outer{% endcache %}{% cache "b" %}other{% endcache %}', []],
    ['{% cache "a" %}{% set x = 1 %}{{ x }}{% endcache %}{{ x ?? "unset" }}', []],
    ['{% set x = 1 %}{% cache "a" %}{% set x = 2 %}{{ x }}{% endcache %}{{ x }}', []],
    ['{% cache "a" %}{{ "<b>" }}{% endcache %}', []],
    ['{% cache "a" %}{{ "<b>"|raw }}{% endcache %}', []],
    ['{% autoescape false %}{% cache "a" %}{{ "<b>" }}{% endcache %}{% endautoescape %}', []],
    ['{% autoescape "js" %}{% cache "a" %}{{ "<b>" }}{% endcache %}{% endautoescape %}', []],
    ['{% cache "a" %}{{ undefined }}{% endcache %}', []],
    ['{% cache "a" %}{{ x }}{% endcache %}', ['x' => 'first']],
    ['{% cache "a" %}{{ global }}{% endcache %}', []],
    ['{% cache "a" %}{{ include("other.twig") }}{% endcache %}', []],
    ['{% macro m(x) %}<{{ x }}>{% endmacro %}{% cache "a" %}{{ _self.m(1) }}{% endcache %}{{ _self.m(2) }}', []],
    ['{% cache "a" %}{{ [1, 2]|join(",") }}{% endcache %}', []],
    ['{% set v %}{% cache "a" %}captured{% endcache %}{% endset %}[{{ v }}]', []],
    ['{{ "before" }}{% cache "a" %}{% endcache %}{{ "after" }}', []],
];
foreach ($templates as [$template, $data]) {
    $out['templates'][] = render(
        ['index.twig' => $template, 'other.twig' => 'included {{ global }}'],
        $data,
        ['cache' => false, 'strict_variables' => true, 'global' => true],
    );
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

$fixtures = '/work/upstream/twig/cache-extra/extra/cache-extra/Tests/Fixtures';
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
        $twig = environment($templates, $config);
        $twig->addGlobal('global', 'global');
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
