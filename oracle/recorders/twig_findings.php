<?php
// Real Twig's behavior in the scenarios of the PLAN.md findings that
// Phase 1 fixes (crates/php2rust-twig-integration/tests/data/findings.json,
// scripts/record.sh twig-findings): for each finding ID, the outcome of
// each step, as the output text or "Class: message" of the error.

require '/work/upstream/symfony/deprecation-contracts/function.php';
spl_autoload_register(function (string $class): void {
    if (str_starts_with($class, 'Twig\\')) {
        $file = '/work/upstream/twig/twig/src/'.str_replace('\\', '/', substr($class, 5)).'.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
require_once '/work/upstream/twig/twig/src/Resources/core.php';
require_once '/work/upstream/twig/twig/src/Resources/escaper.php';

use Twig\Environment;
use Twig\Extension\SandboxExtension;
use Twig\Loader\ArrayLoader;
use Twig\Sandbox\SecurityPolicy;

/** The output of $step, or its error as "Class: message". */
function outcome(callable $step): string
{
    try {
        return (string) $step();
    } catch (\Throwable $e) {
        return sprintf('%s: %s', $e::class, $e->getMessage());
    }
}

$out = [];

// T001: BlockChainTest::testImportedMacroNamespacesObserveSandboxPolicyChanges
// without BlockChain: render twice, change the policy, render again.
$twig = new Environment(new ArrayLoader([
    'theme' => '{% extends "layout" %}{% import "macros" as macros %}{% block field %}{{ macros.label(value) }}{% endblock %}',
    'layout' => '{{ block("field") }}',
    'macros' => '{% macro label(value) %}{{ value|upper }}{% endmacro %}',
]), ['autoescape' => false]);
$sandbox = new SandboxExtension(new SecurityPolicy(['extends', 'import', 'block', 'macro'], ['upper'], allowedFunctions: ['block']), true);
$twig->addExtension($sandbox);
$render = fn () => $twig->render('theme', ['value' => 'value']);
$out['T001'] = [outcome($render), outcome($render)];
$sandbox->setSecurityPolicy(new SecurityPolicy(['extends', 'import', 'block', 'macro'], allowedFunctions: ['block']));
$out['T001'][] = outcome($render);

echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
