<?php
// twig/extra-bundle vectors (extra/twig-extra-bundle/tests/data/extra_bundle.json):
//
// - "catalog": Extensions::getClasses(), and getFilter(), getFunction()
//   and getTag() of every name the catalog lists and of names it does
//   not list;
// - "templates": the templates below compiled (Environment::compileSource())
//   by an environment with no extra extension and the callbacks that
//   Resources/config/suggestor.php and MissingExtensionSuggestorPass
//   register (MissingExtensionSuggestor's suggestFilter(), suggestFunction()
//   and suggestTag()), with "ok" or the exception.
//
// Strings are base64. Errors are "Class: message".
// Output: extra/twig-extra-bundle/tests/data/extra_bundle.json
// (scripts/record.sh twig-extra-bundle).

require '/work/upstream/symfony/deprecation-contracts/function.php';
spl_autoload_register(function (string $class): void {
    $roots = [
        'Twig\\Extra\\TwigExtraBundle\\' => '/work/upstream/twig/extra-bundle/',
        'Twig\\' => '/work/upstream/twig/twig/src/',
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

use Twig\Environment;
use Twig\Extra\TwigExtraBundle\Extensions;
use Twig\Extra\TwigExtraBundle\MissingExtensionSuggestor;
use Twig\Loader\ArrayLoader;
use Twig\Source;

$out = ['catalog' => [], 'templates' => []];

$out['catalog']['getClasses'] = Extensions::getClasses();
$listed = (new \ReflectionClass(Extensions::class))->getConstants()['EXTENSIONS'];
$names = ['', 'upper', 'nope', 'U', 'cache ', 'html_attr_merge'];
foreach ($listed as $entry) {
    array_push($names, ...$entry['filters'], ...$entry['functions'], ...$entry['tags']);
}
$names = array_values(array_unique($names));
foreach (['getFilter', 'getFunction', 'getTag'] as $method) {
    foreach ($names as $name) {
        $out['catalog'][$method][] = [$name, Extensions::$method($name)];
    }
}

$templates = [
    "{{ 'a'|markdown_to_html }}",
    "{{ 'a'|html_to_markdown }}",
    "{{ 'a'|u }}",
    "{{ 'a'|slug }}",
    "{{ 'a'|inline_css }}",
    "{{ 'a'|inky_to_html }}",
    "{{ 'a'|data_uri }}",
    "{{ 'FR'|country_name }}",
    "{{ 1|format_currency('EUR') }}",
    "{{ html_classes('a') }}",
    "{{ html_cva() }}",
    "{{ country_timezones('FR') }}",
    "{{ timezone_names() }}",
    "{% cache 'k' %}x{% endcache %}",
    "{{ 'a'|nope }}",
    "{{ nope() }}",
    "{% nope %}",
    "{{ 'a'|html_classes }}",
    "{{ country_name('FR') }}",
    "{{ 'a'|upper }}",
    "{{ 'a'|UPPER }}",
    "a\n\n{{ x|inline_css }}",
    "{% if true %}\n{{ html_attr() }}\n{% endif %}",
    "{{ 'a'|markdown_to_html|nope }}",
    "{{ 'a'|nope|markdown_to_html }}",
];
foreach ($templates as $template) {
    $twig = new Environment(new ArrayLoader(['index.twig' => $template]));
    $suggestor = new MissingExtensionSuggestor();
    $twig->registerUndefinedFilterCallback([$suggestor, 'suggestFilter']);
    $twig->registerUndefinedFunctionCallback([$suggestor, 'suggestFunction']);
    $twig->registerUndefinedTokenParserCallback([$suggestor, 'suggestTag']);
    $record = ['template' => base64_encode($template)];
    try {
        $twig->compileSource(new Source($template, 'index.twig'));
        $record['ok'] = true;
    } catch (\Throwable $e) {
        $record['error'] = base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
    }
    $out['templates'][] = $record;
}

echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
