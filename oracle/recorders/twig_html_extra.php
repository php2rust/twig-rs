<?php
// twig/html-extra vectors (crates/php2rust-twig-html-extra/tests/data/html_extra.json):
//
// - "cva", "cva_additional": the cases of Tests/CvaTest.php's
//   recipeProvider() and provideAdditionalClassesCases(), with what
//   Cva::apply() returned;
// - "merge": the cases of Tests/HtmlAttrMergeTest.php's provider, with
//   what HtmlExtension::htmlAttrMerge() returned;
// - "attr", "attr_value": the cases of Tests/HtmlAttrTest.php's
//   providers, with what HtmlExtension::htmlAttr() and htmlAttrValue()
//   returned;
// - "templates": the templates below (edge cases of every function and
//   filter: types, errors, escaping, MIME guessing), each rendered in its
//   own environment as IntegrationTestCase makes it, with the output or
//   the exception;
// - "fixtures": every case of Tests/Fixtures/*.test, run as
//   Twig\Test\IntegrationTestCase runs it with the extensions of
//   Tests/IntegrationTest.php.
//
// Values are typed trees: ["n"], ["b", bool], ["i", int], ["f", repr],
// ["s", base64], ["a", [[key, value], ...]] with int keys or ["s", base64]
// keys, ["e", class, case, value] for an enum case and ["o", class,
// properties] for an object (every property, private ones included, in
// declaration order). Strings are base64. Errors are "Class: message".
// Output: crates/php2rust-twig-html-extra/tests/data/html_extra.json
// (scripts/record.sh twig-html-extra).

namespace {
require '/work/upstream/symfony/deprecation-contracts/function.php';
spl_autoload_register(function (string $class): void {
    $roots = [
        'Twig\\Extra\\Html\\' => '/work/upstream/twig/html-extra/',
        'Twig\\' => '/work/upstream/twig/twig/src/',
        'Symfony\\Component\\Mime\\' => '/work/upstream/symfony/mime/',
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
require_once '/work/upstream/twig/html-extra/Resources/functions.php';
}

// PHPUnit's TestCase, as much of it as the test files declare.
namespace PHPUnit\Framework {
class TestCase
{
}
}

namespace {
use Twig\Environment;
use Twig\Extra\Html\Cva;
use Twig\Extra\Html\HtmlExtension;
use Twig\Extra\Html\Tests\CvaTest;
use Twig\Extra\Html\Tests\HtmlAttrMergeTest;
use Twig\Extra\Html\Tests\HtmlAttrTest;
use Twig\Loader\ArrayLoader;

require '/work/upstream/twig/html-extra/Tests/CvaTest.php';
require '/work/upstream/twig/html-extra/Tests/HtmlAttrMergeTest.php';
require '/work/upstream/twig/html-extra/Tests/HtmlAttrTest.php';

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
    if ($value instanceof \UnitEnum) {
        return ['e', $value::class, $value->name, $value instanceof \BackedEnum ? typed($value->value) : ['n']];
    }
    if ($value instanceof \ArrayIterator) {
        return ['o', \ArrayIterator::class, typed($value->getArrayCopy())];
    }
    $properties = $value instanceof \stdClass ? get_object_vars($value) : (fn () => get_object_vars($this))->call($value);

    return ['o', $value::class, typed($properties)];
}

function error(\Throwable $e): string
{
    return base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
}

// The test's assertion (assertEquals: ==, assertSame: ===) on what PHP
// returned.
$problems = [];
function check(bool $passes, string $test): void
{
    global $problems;
    if (!$passes) {
        $problems[] = "$test: PHP fails the assertion";
    }
}

$out = ['cva' => [], 'cva_additional' => [], 'merge' => [], 'attr' => [], 'attr_value' => [], 'templates' => [], 'fixtures' => []];

foreach (CvaTest::recipeProvider() as $name => [$recipe, $recipes, $expected]) {
    $cva = new Cva($recipe['base'] ?? '', $recipe['variants'] ?? [], $recipe['compounds'] ?? [], $recipe['defaultVariants'] ?? []);
    $output = $cva->apply($recipes);
    check($expected == $output, "CvaTest::testRecipes $name");
    $out['cva'][] = ['name' => $name, 'recipe' => typed($recipe), 'recipes' => typed($recipes), 'expected' => base64_encode($expected), 'output' => base64_encode($output)];
}
foreach (CvaTest::provideAdditionalClassesCases() as $name => [$base, $additionals, $expected]) {
    $cva = new Cva($base);
    $output = [] === $additionals ? $cva->apply([]) : $cva->apply([], ...(array) $additionals);
    check($expected == $output, "CvaTest::testAdditionalClasses $name");
    $out['cva_additional'][] = ['name' => $name, 'base' => typed($base), 'additionals' => typed($additionals), 'expected' => base64_encode($expected), 'output' => base64_encode($output)];
}
foreach (HtmlAttrMergeTest::htmlAttrProvider() as $name => [$expected, $inputs]) {
    $output = HtmlExtension::htmlAttrMerge(...$inputs);
    check($expected == $output, "HtmlAttrMergeTest::testMerge $name");
    $out['merge'][] = ['name' => $name, 'expected' => typed($expected), 'inputs' => typed($inputs), 'output' => typed($output)];
}
foreach (HtmlAttrTest::htmlAttrProvider() as $name => [$expected, $inputs]) {
    $output = HtmlExtension::htmlAttr(new Environment(new ArrayLoader()), ...$inputs);
    check($expected == $output, "HtmlAttrTest::testPrintingAttributes $name");
    $out['attr'][] = ['name' => $name, 'expected' => base64_encode($expected), 'inputs' => typed($inputs), 'output' => base64_encode($output)];
}
foreach (HtmlAttrTest::htmlAttrValueProvider() as $name => [$expected, $attribute, $value]) {
    $output = HtmlExtension::htmlAttrValue($attribute, $value);
    check($expected === $output, "HtmlAttrTest::testHtmlAttrValue $name");
    $out['attr_value'][] = ['name' => $name, 'expected' => typed($expected), 'attribute' => base64_encode($attribute), 'value' => typed($value), 'output' => typed($output)];
}

$templates = [
    // data_uri: guessed MIME types, parameters, coercion
    "{{ 'foo'|data_uri }}",
    "{{ ''|data_uri }}",
    "{{ 'a'|data_uri }}",
    "{{ '<?php echo 1;'|data_uri }}",
    "{{ '{\"a\": 1}'|data_uri }}",
    "{{ '<html><body>x</body></html>'|data_uri }}",
    "{{ 'GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x01D\x00;'|data_uri }}",
    "{{ \"%PDF-1.4\\n%\\xe2\\xe3\\xcf\\xd3\\n\"|data_uri }}",
    "{{ \"\\x00\\x01\\x02\\x03\\xff\\xfe\"|data_uri }}",
    "{{ 'x'|data_uri(mime='image/png') }}",
    "{{ 'x y'|data_uri('text/plain', {a: 'b c', 0: 'z'}) }}",
    "{{ 'x'|data_uri(parameters={a: ['x']}) }}",
    "{{ 'x'|data_uri(parameters={a: 1, b: true, c: null, d: 1.5}) }}",
    "{{ 1|data_uri }}",
    "{{ [1]|data_uri }}",
    "{{ null|data_uri }}",
    "{{ 'x'|data_uri(mime=1) }}",
    "{{ 'x'|data_uri(mime=[]) }}",
    "{{ 'x'|data_uri(parameters='a') }}",
    "{{ 'é ~-._*'|data_uri(mime='text/x') }}",
    // html_classes
    "[{{ html_classes() }}]",
    "{{ html_classes(1) }}",
    "{{ html_classes(null) }}",
    "{{ html_classes('a', 2) }}",
    "{{ html_classes('a b', 'a b', 'c') }}",
    "{{ html_classes({'a': 1, 'b': 0, 'c': '0', 'd': [], 'e': 'x', 'f': null, 'g': [0]}) }}",
    "{{ html_classes({0: true}) }}",
    "{{ html_classes({'a': true}, {5: true}) }}",
    "{{ html_classes('', {'': true}) }}",
    "{{ html_classes('a', 'a', {'a': true}) }}",
    "{% autoescape 'js' %}{{ html_classes('<a>') }}{% endautoescape %}",
    // html_cva and Cva::apply()
    "[{{ html_cva().apply({}) }}]",
    "{{ html_cva('a  b').apply({}) }}",
    "{{ html_cva(['a', null, 'b c']).apply({}) }}",
    "{{ html_cva(1).apply({}) }}",
    "{{ html_cva(null).apply({}) }}",
    "{{ html_cva('a', 'x') }}",
    "{{ html_cva('a', {c: {x: 'y'}}).apply({c: 'x'}, 'extra', null, 'y') }}",
    "{{ html_cva('a', {c: {'true': 'yes', 'false': 'no'}}).apply({c: true}) }} {{ html_cva('a', {c: {'true': 'yes', 'false': 'no'}}).apply({c: false}) }}",
    "{{ html_cva('a').apply('x') }}",
    "{{ html_cva('a').apply({}, ['x']) }}",
    "{{ html_cva('a').apply({}, 1, 1.5, true) }}",
    "{{ html_cva('a', {c: {1: 'one', '': 'empty'}}).apply({c: 1}) }} {{ html_cva('a', {c: {1: 'one', '': 'empty'}}).apply({c: '1'}) }} {{ html_cva('a', {c: {1: 'one', '': 'empty'}}).apply({c: null}) }}",
    "{{ html_cva('a', {c: {x: ['p', 'q r']}}, [{c: 'x', class: ['s', 't']}, {c: ['y', 'x'], class: 'u'}, {d: 'x', class: 'v'}]).apply({c: 'x'}) }}",
    "{{ html_cva('a', {c: {x: 'y'}}, [], {c: 'x', d: 'z'}).apply({}) }}",
    "{{ html_cva('a', {c: {x: 'y'}}, [], {c: 'x'}).apply({c: null}) }}",
    "{{ html_cva('a', {c: {'1': 'one'}}, [{c: [1], class: 'strict'}]).apply({c: '1'}) }}",
    "{{ html_cva('a', {c: {x: 'y'}}, [{c: 'x'}]).apply({c: 'x'}) }}",
    "{{ html_cva('a').base }}",
    "{{ html_cva('a').foo }}",
    "{{ html_cva('a') }}",
    "{{ html_cva(base='a', defaultVariant={}).apply({}) }}",
    // html_attr
    "[{{ html_attr() }}]",
    "{{ html_attr('x') }}",
    "{{ html_attr(1) }}",
    "{{ html_attr(true) }}",
    "{{ html_attr([1]) }}",
    "{{ html_attr({a: 1.5, b: 0.1 + 0.2, c: -0.0, d: 1e100}) }}",
    "{{ html_attr({a: 'x'}, {a: null}) }}",
    "{{ html_attr({a: null}, {a: 'x'}) }}",
    "{{ html_attr({a: ['x']}, {a: 'y'}) }}",
    "{{ html_attr({a: 'x'}, {a: ['y']}) }}",
    "{{ html_attr({class: 'a'|html_attr_type}, {class: 'b'}) }}",
    "{{ html_attr({class: ['a']|html_attr_type}, {class: ['b']|html_attr_type('cst')}) }}",
    "{{ html_attr({class: ['a']|html_attr_type('cst')}, {class: ['b']|html_attr_type('cst')}) }}",
    "{{ html_attr({class: ['a']}, {class: ['b']|html_attr_type('cst')}) }}",
    "{{ html_attr({class: 'a'}, {class: ['b']|html_attr_type}) }}",
    "{{ html_attr({style: {a: 'b'}|html_attr_type('style')}, {style: 'c: d'}) }}",
    "{{ html_attr({style: {a: 'b'}|html_attr_type('style')}, {style: {c: 'd', a: 'e'}}) }}",
    "{{ html_attr({style: {a: 'b'}}, {style: {c: 'd'}|html_attr_type('style')}) }}",
    "{{ html_attr({style: 'a: b'}, {style: {c: 'd'}|html_attr_type('style')}) }}",
    "{{ html_attr({style: ['x']|html_attr_type('style')}, {style: ['y']|html_attr_type('style')}) }}",
    "{{ html_attr({style: 'x'|html_attr_type('style')}) }}",
    "{{ 'x'|html_attr_type('foo') }}",
    "{{ html_attr({a: 1|html_attr_type}) }}",
    "{{ html_attr({a: null|html_attr_type}) }}",
    "{{ 'x'|html_attr_type }}",
    "{{ html_attr({x: [true, false, null, 'a', 1, 1.5, '']}) }}",
    "{{ html_attr({x: [false, null]}, {y: []}, {z: [' a ', ' ']}) }}",
    "{{ html_attr({style: ['a: b;', ' c: d ;  ', ';']}) }}",
    "{{ html_attr({style: {0: 'x', a: 0, b: '0', c: [], d: 1.5}}) }}",
    "{{ html_attr({style: {a: true}}) }}",
    "{{ html_attr({'data-x': {a: 1}, 'data-y': [1, 2], 'data-z': 1.0, 'data-w': [], 'data-v': {}, 'data-s': 'a\"b'}) }}",
    "{{ html_attr({'data-x': ['é', '/', '<']}) }}",
    "{{ html_attr({'aria-x': ['a', 'b'], 'aria-y': 0, 'aria-z': [true]}) }}",
    "{{ html_attr({'a\"b': 1, 'é': 2, '': 3, 'a=b': 4, 'a>b': 5, \"a\\tb\": 6}) }}",
    "{{ html_attr({a: \"\\xff\"}) }}",
    "{{ html_attr({\"\\xff\": 'a'}) }}",
    "{{ html_attr({a: '&amp; \\'\"'}) }}",
    "{% autoescape 'js' %}{{ html_attr({a: 'b'}) }}{% endautoescape %}",
    "{% autoescape false %}{{ html_attr({a: '<'}) }}{% endautoescape %}",
    "{{ html_attr({'1': 'x', 2: 'y'}) }}",
    "{{ html_attr({class: 'a'}, {class: 'b'}, {class: ['c']}) }}",
    "{{ html_attr({class: ['a', 'b']}, {class: {x: 'c', 0: 'd'}}) }}",
    // html_attr_merge
    "{{ {a: 1}|html_attr_merge(null, false, '', {b: 2})|json_encode }}",
    "{{ 'x'|html_attr_merge|json_encode }}",
    "{{ null|html_attr_merge|json_encode }}",
    "{{ {a: [1]}|html_attr_merge({a: {x: 2}}, {a: [3]})|json_encode }}",
    "{{ {a: 1}|html_attr_merge(2)|json_encode }}",
    "{{ {a: 1}|html_attr_merge(0)|json_encode }}",
    "{{ {a: 1}|html_attr_merge('0')|json_encode }}",
    "{{ {a: 1}|html_attr_merge(true)|json_encode }}",
    "{{ {a: 1}|html_attr_merge(1.5)|json_encode }}",
    "{{ {a: {x: 1}}|html_attr_merge({a: {x: 2, y: 3}})|json_encode }}",
    "{{ {a: true}|html_attr_merge({a: false})|json_encode }}",
    "{{ {a: false}|html_attr_merge({a: [1]})|json_encode }}",
    // argument types
    "{{ html_attr(html_cva('a')) }}",
    "{{ {a: 1}|html_attr_merge(html_cva('a'))|json_encode }}",
    "{{ html_cva('a').apply() }}",
    "{{ html_attr({a: ['a']|html_attr_type(1)}) }}",
    "{{ html_attr({a: ['a']|html_attr_type([])}) }}",
    "{{ html_attr({a: html_cva('a')}) }}",
    "{{ html_attr({'data-a': html_cva('a')}) }}",
];
function environment(array $templates): Environment
{
    $twig = new Environment(new ArrayLoader($templates), ['cache' => false, 'strict_variables' => true]);
    $twig->addGlobal('global', 'global');
    $twig->addExtension(new HtmlExtension());

    return $twig;
}
foreach ($templates as $template) {
    $record = ['template' => base64_encode($template)];
    try {
        $record['output'] = base64_encode(environment(['index.twig' => $template])->load('index.twig')->render([]));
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

function render_case(string $relative, int $i, array $sources, string $data, string $config, ?string $expected, ?string $exception, array &$problems): array
{
    $config = array_merge(['cache' => false, 'strict_variables' => true], $config ? eval($config.';') : []);
    $templates = [];
    foreach ($sources as $name => $source) {
        $templates[$name] = $source.str_repeat(' ', $i);
    }
    $twig = new Environment(new ArrayLoader($templates), $config);
    $twig->addGlobal('global', 'global');
    $twig->addExtension(new HtmlExtension());
    $data = eval($data.';');
    $record = [
        'file' => $relative,
        'case' => $i,
        'templates' => array_map(fn ($name) => [base64_encode($name), base64_encode($templates[$name])], array_keys($templates)),
        'data' => typed($data),
    ];
    try {
        $output = trim($twig->load('index.twig')->render($data), "\n ");
        $record['output'] = base64_encode($output);
        if (null === $expected || trim($expected, "\n ") !== $output) {
            $problems[] = "$relative #$i: output differs from --EXPECT--";
        }
    } catch (\Exception $e) {
        $message = sprintf('%s: %s', $e::class, $e->getMessage());
        $record['error'] = base64_encode($message);
        if (null === $exception || trim($exception) !== trim($message)) {
            $problems[] = "$relative #$i: ".$message;
        }
    }

    return $record;
}

$fixtures = '/work/upstream/twig/html-extra/Tests/Fixtures';
$files = glob($fixtures.'/*.test');
sort($files);
foreach ($files as $path) {
    $relative = substr($path, strlen($fixtures) + 1);
    $test = file_get_contents($path);
    if (preg_match('/--TEST--\s*(.*?)\s*(?:--CONDITION--\s*(.*))?\s*(?:--DEPRECATION--\s*(.*?))?\s*((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)\s*(?:--DATA--\s*(.*))?\s*--EXCEPTION--\s*(.*)/sx', $test, $match)) {
        $out['fixtures'][] = render_case($relative, 0, parse_templates($match[4]), $match[5] ?: 'return []', '', null, $match[6], $problems);
        continue;
    }
    if (!preg_match('/--TEST--\s*(.*?)\s*(?:--CONDITION--\s*(.*))?\s*(?:--DEPRECATION--\s*(.*?))?\s*((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)--DATA--.*?--EXPECT--.*/s', $test, $match)) {
        $problems[] = "$relative: not an output test";
        continue;
    }
    $sources = parse_templates($match[4]);
    preg_match_all('/--DATA--(.*?)(?:--CONFIG--(.*?))?--EXPECT--(.*?)(?=\-\-DATA\-\-|$)/s', $test, $outputs, \PREG_SET_ORDER);
    foreach ($outputs as $i => $case) {
        $out['fixtures'][] = render_case($relative, $i, $sources, $case[1], $case[2] ?? '', $case[3], null, $problems);
    }
}
if ($problems) {
    fwrite(\STDERR, implode("\n", $problems)."\n");
    exit(1);
}

echo json_encode($out, \JSON_UNESCAPED_SLASHES | \JSON_PRETTY_PRINT | \JSON_THROW_ON_ERROR), "\n";
}
