<?php
// Real Twig's behavior in the scenarios of the PLAN.md findings that
// Phase 1 fixes (crates/php2rust-twig-integration/tests/data/findings.json,
// scripts/record.sh twig-findings): for each finding ID, the outcome of
// each step, as the output text or "Class: message" of the error; and
// under "renders", the outcome of each template of
// tests/data/findings_templates.json (rendered by tests/findings_test.rs,
// with the extension of src/findings_extension.rs).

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
use Twig\Extension\AbstractExtension;
use Twig\Extension\SandboxExtension;
use Twig\Loader\ArrayLoader;
use Twig\Node\Expression\ConditionalExpression;
use Twig\Node\Expression\ConstantExpression;
use Twig\Node\Expression\Filter\EscapeFilter;
use Twig\Node\Expression\NullCoalesceExpression;
use Twig\Node\Node;
use Twig\Node\Nodes;
use Twig\Node\PrintNode;
use Twig\NodeVisitor\NodeVisitorInterface;
use Twig\Sandbox\SecurityPolicy;
use Twig\TwigFilter;
use Twig\TwigFunction;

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

// T002: an EscapeFilter with its own callable. A visitor that runs after
// the escaper visitor (priority 10) wraps the print in it, so it stays
// unflagged and PHP calls the filter's callable; written in the template,
// the escaper visitor flags it and PHP calls the template's escaper.
$twig = new Environment(new ArrayLoader([
    'later_visitor' => '{{ "<br>" }}',
    'in_template' => '{% autoescape false %}{{ "<br>"|custom_escape }}{% endautoescape %}',
]), ['autoescape' => false]);
$twig->addExtension(new class extends AbstractExtension {
    public function getFilters(): array
    {
        return [new TwigFilter('custom_escape', static fn ($s, ...$rest) => 'custom('.$s.')', ['node_class' => EscapeFilter::class])];
    }

    public function getNodeVisitors(): array
    {
        return [new class implements NodeVisitorInterface {
            public function enterNode(Node $node, Environment $env): Node
            {
                return $node;
            }

            public function leaveNode(Node $node, Environment $env): ?Node
            {
                if (!$node instanceof PrintNode || 'later_visitor' !== $node->getTemplateName()) {
                    return $node;
                }
                $filter = $env->getFilter('custom_escape');

                return new PrintNode(new EscapeFilter($node->getNode('expr'), $filter, new Nodes([new ConstantExpression('html', 1)]), 1), 1);
            }

            public function getPriority(): int
            {
                return 10;
            }
        }];
    }
});
$out['T002'] = [outcome(fn () => $twig->render('later_visitor')), outcome(fn () => $twig->render('in_template'))];

// T040: resolveTemplate() with a wrapper made by another environment:
// load() checks the owner before returning it.
$a = new Environment(new ArrayLoader(['index' => 'a']));
$b = new Environment(new ArrayLoader(['index' => 'b']));
$out['T040'] = [
    outcome(fn () => $b->resolveTemplate([$a->load('index')])->getTemplateName()),
    outcome(fn () => $a->resolveTemplate([$a->load('index')])->getTemplateName()),
];

// The template sets of findings_templates.json, with the extension of
// src/findings_extension.rs: calls() counts its calls; a visitor (priority
// 10) wraps each print of a legacy_conditional* template in
// ConditionalExpression(X, X, 'no') and of a legacy_null_coalesce*
// template in NullCoalesceExpression(X, 'fallback').
final class FindingsExtension extends AbstractExtension
{
    public static int $calls = 0;

    public function getFunctions(): array
    {
        return [new TwigFunction('calls', static fn () => ++self::$calls)];
    }

    public function getNodeVisitors(): array
    {
        return [new class implements NodeVisitorInterface {
            public function enterNode(Node $node, Environment $env): Node
            {
                return $node;
            }

            public function leaveNode(Node $node, Environment $env): ?Node
            {
                if (!$node instanceof PrintNode) {
                    return $node;
                }
                $name = $node->getTemplateName();
                $expr = $node->getNode('expr');
                $line = $node->getTemplateLine();
                if (str_starts_with($name, 'legacy_conditional')) {
                    $expr = new ConditionalExpression($expr, $expr, new ConstantExpression('no', $line), $line);
                } elseif (str_starts_with($name, 'legacy_null_coalesce')) {
                    $expr = new NullCoalesceExpression($expr, new ConstantExpression('fallback', $line), $line);
                } else {
                    return $node;
                }

                return new PrintNode($expr, $line);
            }

            public function getPriority(): int
            {
                return 10;
            }
        }];
    }
}

set_error_handler(static fn (int $type) => \E_USER_DEPRECATED === $type);
$sets = json_decode(file_get_contents('/work/crates/php2rust-twig-integration/tests/data/findings_templates.json'), true, 512, JSON_THROW_ON_ERROR);
foreach ($sets as $set) {
    $twig = new Environment(new ArrayLoader($set['templates']), [
        'autoescape' => $set['autoescape'] ?? false,
        'strict_variables' => $set['strict_variables'] ?? false,
    ]);
    $twig->addExtension(new FindingsExtension());
    foreach (array_keys($set['templates']) as $name) {
        FindingsExtension::$calls = 0;
        $out['renders'][$set['name']][$name] = outcome(fn () => $twig->render($name, ['name' => 'x', 'nothing' => null]));
    }
}
restore_error_handler();

echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
