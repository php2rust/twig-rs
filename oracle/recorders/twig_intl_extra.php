<?php
// twig/intl-extra vectors (extra/intl-extra/tests/data/intl_extra.json),
// recorded on PHP 8.4.27 with ICU 78.3 (scripts/record.sh twig-intl-extra,
// the php-icu78 service):
//
// - "templates": the templates below (edge cases of format_datetime and
//   the number filters,
//   format_date and format_time: date inputs, styles, patterns, time
//   zones, calendars, locales and errors), each rendered in its own
//   environment as IntegrationTestCase makes it, with the output or the
//   exception;
// - "fixtures": every case of Tests/Fixtures/*.test whose --CONDITION--
//   holds on ICU 78.3 and PHP 8.4, run as Twig\Test\IntegrationTestCase
//   runs it with the extensions of Tests/IntegrationTest.php;
// - "skipped": the fixtures whose --CONDITION-- does not hold.
//
// As phpunit.xml.dist and the fixtures' expectations have it: the
// default time zone is UTC and the default locale en_US.UTF-8 (LANG).
// Strings are base64. Errors are "Class: message".

namespace {
require '/work/upstream/symfony/deprecation-contracts/function.php';
spl_autoload_register(function (string $class): void {
    $roots = [
        'Twig\\Extra\\Intl\\' => '/work/upstream/twig/intl-extra/',
        'Twig\\' => '/work/upstream/twig/twig/src/',
        'Symfony\\Component\\Intl\\' => '/work/upstream/symfony/intl/',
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

use Twig\Environment;
use Twig\Extra\Intl\IntlExtension;
use Twig\Loader\ArrayLoader;

date_default_timezone_set('UTC');
putenv('LANG=en_US.UTF-8');
Locale::setDefault('en_US_POSIX' === Locale::getDefault() ? 'en_US' : Locale::getDefault());

function error(\Throwable $e): string
{
    return base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
}

$problems = [];
$out = ['icu' => INTL_ICU_VERSION, 'locale' => Locale::getDefault(), 'templates' => [], 'fixtures' => [], 'skipped' => []];

$d = "'2019-08-07 23:39:12'";
$templates = [];
// styles: every date type x time type
foreach (['none', 'short', 'medium', 'long', 'full'] as $date) {
    foreach (['none', 'short', 'medium', 'long', 'full'] as $time) {
        $templates[] = "{{ $d|format_datetime('$date', '$time') }}|{{ $d|format_datetime('$date', '$time', locale='de') }}";
    }
}
$templates = array_merge($templates, [
    // the filters' defaults and named arguments
    "{{ $d|format_datetime }}|{{ $d|format_date }}|{{ $d|format_time }}",
    "{{ $d|format_date('long') }}|{{ $d|format_time('short') }}|{{ $d|format_date(dateFormat='full') }}|{{ $d|format_time(timeFormat='full') }}",
    "{{ $d|format_datetime(dateFormat='short') }}|{{ $d|format_datetime(timeFormat='short') }}",
    "{{ $d|format_date(locale='ja') }}|{{ $d|format_time(locale='ar') }}|{{ $d|format_datetime(locale='zh_TW') }}",
    // patterns
    "{{ $d|format_datetime(pattern='yyyy-MM-dd HH:mm:ss') }}|{{ $d|format_date(pattern='EEEE d MMMM') }}|{{ $d|format_time(pattern='h:mm a') }}",
    "{{ $d|format_datetime('short', 'short', pattern='QQQ yyyy') }}|{{ $d|format_datetime(pattern='B h', locale='zh_Hant') }}",
    "{{ $d|format_datetime(pattern='') }}|{{ $d|format_datetime(pattern='zzzz', timezone='Europe/Paris') }}",
    // time zones: a name, a DateTimeZone, false (the date's own), null
    "{{ $d|format_datetime('long', 'long', timezone='America/New_York') }}|{{ $d|format_datetime('long', 'long', timezone='Asia/Kolkata', locale='hi') }}",
    "{{ $d|format_datetime('full', 'full', timezone=false) }}|{{ $d|format_datetime('full', 'full', timezone=null) }}",
    "{{ '2019-08-07 23:39:12 Europe/Berlin'|format_datetime('full', 'full') }}|{{ '2019-08-07 23:39:12 Europe/Berlin'|format_datetime('full', 'full', timezone=false) }}",
    "{{ '2019-08-07T23:39:12+05:30'|format_datetime('full', 'full') }}|{{ '2019-08-07T23:39:12+05:30'|format_datetime('full', 'full', timezone=false) }}",
    "{{ $d|format_datetime('short', 'full', timezone='GMT+03:00') }}|{{ $d|format_datetime('short', 'full', timezone='UTC') }}",
    "{{ date($d, 'Asia/Tokyo')|format_datetime('medium', 'full') }}|{{ date($d, 'Asia/Tokyo')|format_datetime('medium', 'full', timezone=false) }}",
    // date inputs: timestamps, DateTime objects, other strings
    "{{ 0|format_datetime('full', 'full') }}|{{ 1565221152|format_datetime }}|{{ '1565221152'|format_datetime }}|{{ (-86400)|format_date('full') }}|{{ 1565221152.5|format_datetime(pattern='HH:mm:ss.SSS') }}",
    "{{ date('2020-02-29 12:00:00')|format_date('full') }}|{{ '2020-02-29'|format_datetime }}|{{ '@1565221152'|format_datetime('full', 'full') }}",
    "{{ '1999-12-31 23:59:59.999'|format_datetime(pattern='yyyy-MM-dd HH:mm:ss.SSS') }}|{{ '2038-01-19 03:14:08'|format_datetime('full', 'full') }}",
    // calendars
    "{{ $d|format_datetime('full', 'none', calendar='gregorian') }}|{{ $d|format_datetime('full', 'none', calendar='traditional', locale='fr') }}",
    "{{ $d|format_datetime('full', 'none', calendar='other') }}",
    // locales
    "{{ $d|format_datetime(locale='fr_CA') }}|{{ $d|format_datetime(locale='pt-BR') }}|{{ $d|format_datetime(locale='sr_Latn') }}|{{ $d|format_datetime(locale='es_419') }}",
    "{{ $d|format_datetime(locale='ar_EG') }}|{{ $d|format_datetime(locale='fa') }}|{{ $d|format_datetime(locale='en@numbers=arab') }}",
    "{{ $d|format_datetime(locale='en_GB') }}|{{ $d|format_datetime(locale='fr_XX') }}|{{ $d|format_datetime(locale='') }}",
    // errors
    "{{ $d|format_datetime('huge') }}",
    "{{ $d|format_datetime('short', 'huge') }}",
    "{{ $d|format_date('relative_short', locale='fr') }}",
    "{{ $d|format_datetime(locale='xx') }}",
    "{{ $d|format_datetime(timezone='Mars/Base') }}",
    "{{ 'not a date'|format_datetime }}",
    "{{ $d|format_date(dateFormat=null) }}|{{ $d|format_time(timeFormat=null) }}",
    // IntlExtensionTest::testDateFormatterCacheIsBounded: 250 formatters
    "{% for i in 0..249 %}{{ $d|format_datetime('medium', 'medium', 'yyyy-MM-dd-'~i, 'UTC', 'gregorian', 'en_US') }} {% endfor %}",
    // escaping
    "{{ $d|format_datetime(pattern=\"'<b>' yyyy '&amp;'\") }}|{% autoescape false %}{{ $d|format_datetime(pattern=\"'<b>'\") }}{% endautoescape %}",    // numbers: inputs, locales, styles, types
    "{{ 12.345|format_number }}|{{ 12345.678|format_number }}|{{ -12.5|format_number }}|{{ 0|format_number }}|{{ 1234567|format_number }}",
    "{{ '12.345'|format_number }}|{{ '1e3'|format_number }}|{{ '-0'|format_number }}|{{ true|format_number }}|{{ false|format_number }}|{{ ' 12'|format_number }}",
    "{{ null|format_number }}",
    "{{ '12abc'|format_number }}",
    "{{ (1e308 * 10)|format_number }}|{{ (-1e308 * 10)|format_number }}|{{ (-1e308 * 10)|format_currency('EUR') }}",
    "{{ 12.345|format_number(locale='de') }}|{{ 12345.678|format_number(locale='fr') }}|{{ 1234567.891|format_number(locale='hi') }}|{{ 1234567.891|format_number(locale='ar_EG') }}|{{ 1234567.891|format_number(locale='de_CH') }}|{{ 1234.5|format_number(locale='') }}",
    "{{ 0.1234|format_number(style='percent') }}|{{ 0.1234|format_percent_number }}|{{ 0.1234|format_percent_number(locale='fr') }}|{{ 1234.5|format_number(style='currency') }}|{{ 1234.5|format_number(style='currency', locale='de_DE') }}|{{ 1234.5|format_currency_number(locale='ja_JP') }}|{{ 1234.5|format_currency_number(locale='fr') }}",
    "{{ 1234.5|format_decimal_number }}|{{ 12.5|format_number(type='int32') }}|{{ 2147483648|format_number(type='int32') }}|{{ 12.9|format_number(type='int64') }}|{{ 9007199254740993|format_number(type='double') }}|{{ '7.9'|format_decimal_number(type='int64') }}",
    // numbers: attributes
    "{{ 3.14159|format_number({fraction_digit: 2}) }}|{{ 3.14159|format_number({max_fraction_digit: 1}) }}|{{ 3|format_number({min_fraction_digit: 2}) }}|{{ 1234567|format_number({grouping_used: false}) }}|{{ 1234567|format_number({grouping_size: 2, secondary_grouping_size: 3}) }}",
    "{{ 2.5|format_number({rounding_mode: 'halfup', fraction_digit: 0}) }}|{{ 2.5|format_number({rounding_mode: 'halfeven', fraction_digit: 0}) }}|{{ -2.5|format_number({rounding_mode: 'floor', fraction_digit: 0}) }}|{{ 12.34|format_number({rounding_increment: 0.05}) }}|{{ 7|format_number({multiplier: 3}) }}",
    "{{ 5|format_number({format_width: 6}) }}|{{ 5|format_number({format_width: 6, padding_position: 'after_suffix'}) }}|{{ 1234.5678|format_number({significant_digits_used: true}) }}|{{ 1234.5678|format_number({max_significant_digits_used: 3}) }}|{{ 1.5|format_number({min_significant_digits_used: 4}) }}",
    "{{ 5|format_number({decimal_always_shown: true}) }}|{{ 1234.5|format_number({integer_digit: 2}) }}|{{ 5|format_number({min_integer_digit: 3}) }}|{{ 12345|format_number({max_integer_digit: 3}) }}|{{ 5|format_number({lenient_parse: true}) }}",
    "{{ '0.12'|format_percent_number({fraction_digit: '1'}) }}|{{ 2.5|format_number({fraction_digit: 0.9}) }}|{{ 2.5|format_number({fraction_digit: true}) }}|{{ 2.5|format_number({fraction_digit: null}) }}",
    "{{ 1|format_number({fraction_digit: 'x'}) }}",
    "{{ 1|format_number({fraction_digit: [1]}) }}",
    // numbers: currencies
    "{{ 1000000|format_currency('EUR') }}|{{ 1000000|format_currency('EUR', locale='de') }}|{{ 12.345|format_currency('JPY') }}|{{ 12.345|format_currency('BHD', locale='ar') }}|{{ (-5)|format_currency('USD', locale='en_CH') }}|{{ 5|format_currency('chf') }}",
    "{{ 12.345|format_currency('EUR', {rounding_mode: 'floor'}) }}|{{ 12.345|format_currency('EUR', {fraction_digit: 0}) }}|{{ 1234|format_currency('EUR', locale='pt_PT') }}|{{ 1234.5|format_currency('PTE', locale='pt_PT') }}|{{ 125000|format_currency('YEN') }}|{{ '12.5'|format_currency('EUR') }}",
    "{{ 1|format_currency('') }}",
    "{{ 1|format_currency('E1') }}",
    "{{ 'abc'|format_currency('EUR') }}",
    // numbers: errors
    "{{ 1|format_number(style='huge') }}",
    "{{ 1|format_number(type='huge') }}",
    "{{ 1|format_number({huge: 1}) }}",
    "{{ 1|format_number({rounding_mode: 'huge'}) }}",
    "{{ 1|format_number({padding_position: 'huge'}) }}",
    "{{ 1|format_number({rounding_mode: 4}) }}",
    "{{ 1|format_number(locale='xx') }}",
    "{{ 'abc'|format_number }}",
    "{{ [1]|format_number }}",
    "{{ 1|format_number(style='scientific') }}",
    "{{ 12|format_spellout_number }}",
    // names (symfony/intl's data)
    "{{ 'DE'|country_name }}|{{ 'DE'|country_name('de') }}|{{ 'ZZ'|country_name }}|{{ null|country_name }}|{{ 'de'|country_name }}|{{ 'NO'|country_name('nb') }}|{{ 'DE'|country_name('xx') }}|{{ 'DE'|country_name('') }}|{{ 12|country_name }}",
    "{{ 'EUR'|currency_name }}|{{ 'EUR'|currency_name('de') }}|{{ 'XYZ'|currency_name }}|{{ null|currency_name }}|{{ 'EUR'|currency_symbol }}|{{ 'USD'|currency_symbol('fr_CA') }}|{{ 'XYZ'|currency_symbol }}|{{ null|currency_symbol }}",
    "{{ 'en'|language_name }}|{{ 'en_AU'|language_name }}|{{ 'fr'|language_name('de') }}|{{ 'xx'|language_name }}|{{ null|language_name }}|{{ 'fr_CA'|locale_name }}|{{ 'zh_Hant_TW'|locale_name('de') }}|{{ 'xx_YY'|locale_name }}|{{ null|locale_name }}",
    "{{ 'Europe/Paris'|timezone_name }}|{{ 'Europe/Paris'|timezone_name('fr') }}|{{ 'Mars/Base'|timezone_name }}|{{ 'US/Pacific'|timezone_name }}|{{ null|timezone_name }}",
    "{{ country_timezones('FR')|join(',') }}|{{ country_timezones('DE')|join(',') }}|{{ country_timezones('ZZ')|length }}|{{ country_timezones('fr')|length }}",
    "{{ language_names('de')|length }}|{{ script_names('de')|length }}|{{ country_names('de')|length }}|{{ locale_names('de')|length }}|{{ currency_names('de')|length }}|{{ timezone_names('de')|length }}",
    "{{ country_names('de')|slice(0, 5)|join(',') }}|{{ country_names('xx')|slice(0, 3)|keys|join(',') }}|{{ script_names()|slice(0, 3)|keys|join(',') }}|{{ currency_names('ja')|slice(0, 3)|keys|join(',') }}",
    "{{ [1]|country_name }}",
    "{{ 'DE'|country_name([1]) }}",
    "{{ country_timezones(null)|length }}",
    "{{ language_names([1])|length }}",
    "{{ language_names('en_US_POSIX')|length }}",
    // IntlExtensionTest::testNumberFormatterCacheIsBounded: 250 formatters
    "{% for i in 0..249 %}{{ 1|format_number({multiplier: i + 1}, 'decimal', 'default', 'en_US') }} {% endfor %}",
]);

function environment(array $templates): Environment
{
    $twig = new Environment(new ArrayLoader($templates), ['cache' => false, 'strict_variables' => true]);
    $twig->addGlobal('global', 'global');
    $twig->addExtension(new IntlExtension());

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
    $twig->addExtension(new IntlExtension());
    $data = eval($data.';');
    $record = [
        'file' => $relative,
        'case' => $i,
        'templates' => array_map(fn ($name) => [base64_encode($name), base64_encode($templates[$name])], array_keys($templates)),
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

$fixtures = '/work/upstream/twig/intl-extra/Tests/Fixtures';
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
    if ('' !== trim($match[2]) && !eval('return '.$match[2].';')) {
        // Written for another ICU or PHP version: IntegrationTestCase skips it.
        $out['skipped'][] = $relative;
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
