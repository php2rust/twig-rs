<?php
// twig/extra-bundle compiler pass vectors
// (extra/twig-extra-bundle/tests/data/extra_bundle_passes.json): what
// MissingExtensionSuggestorPass and TwigCachePoolPass do to a container.
//
// - "classes": is_a($class, TagAwareAdapterInterface::class, true) of the
//   symfony/cache classes the scenarios name;
// - "scenarios": a ContainerBuilder built as described (parameters,
//   definitions with a class, a parent or neither, aliases), the pass's
//   process() run on it, then the definitions (class, parent, method calls)
//   and aliases it has, or the exception.
//
// Values are JSON; a PHP array is {"array": [[key, value], ...]}, a
// Reference {"ref": id}. Errors are "Class: message".
// Output: extra/twig-extra-bundle/tests/data/extra_bundle_passes.json
// (scripts/record.sh twig-extra-bundle-passes).

require '/work/upstream/symfony/deprecation-contracts/function.php';
require '/work/upstream/symfony/polyfill-deepclone/bootstrap.php';
spl_autoload_register(function (string $class): void {
    $roots = [
        'Twig\\Extra\\TwigExtraBundle\\' => '/work/upstream/twig/extra-bundle/',
        'Symfony\\Component\\DependencyInjection\\' => '/work/upstream/symfony/dependency-injection/',
        'Symfony\\Component\\Config\\' => '/work/upstream/symfony/config/',
        'Symfony\\Component\\Cache\\' => '/work/upstream/symfony/cache/',
        'Symfony\\Component\\VarExporter\\' => '/work/upstream/symfony/var-exporter/',
        'Symfony\\Polyfill\\DeepClone\\' => '/work/upstream/symfony/polyfill-deepclone/',
        'Symfony\\Contracts\\Cache\\' => '/work/upstream/symfony/cache-contracts/',
        'Symfony\\Contracts\\Service\\' => '/work/upstream/symfony/service-contracts/',
        'Psr\\Container\\' => '/work/upstream/psr/container/src/',
        'Psr\\Cache\\' => '/work/upstream/psr/cache/src/',
        'Psr\\Log\\' => '/work/upstream/psr/log/src/',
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

use Symfony\Component\Cache\Adapter\TagAwareAdapterInterface;
use Symfony\Component\DependencyInjection\ChildDefinition;
use Symfony\Component\DependencyInjection\ContainerBuilder;
use Symfony\Component\DependencyInjection\Definition;
use Symfony\Component\DependencyInjection\ParameterBag\ParameterBag;
use Symfony\Component\DependencyInjection\Reference;
use Twig\Extra\TwigExtraBundle\DependencyInjection\Compiler\MissingExtensionSuggestorPass;
use Twig\Extra\TwigExtraBundle\DependencyInjection\Compiler\TwigCachePoolPass;

const TAG_AWARE = 'Symfony\\Component\\Cache\\Adapter\\TagAwareAdapter';
const REDIS_TAG_AWARE = 'Symfony\\Component\\Cache\\Adapter\\RedisTagAwareAdapter';
const FILESYSTEM_TAG_AWARE = 'Symfony\\Component\\Cache\\Adapter\\FilesystemTagAwareAdapter';
const FILESYSTEM = 'Symfony\\Component\\Cache\\Adapter\\FilesystemAdapter';
const ARRAY_ADAPTER = 'Symfony\\Component\\Cache\\Adapter\\ArrayAdapter';
const REDIS = 'Symfony\\Component\\Cache\\Adapter\\RedisAdapter';

// The two services cache.php defines, over a parent of the given shape.
function cache(array $inner, array $more = []): array
{
    return ['twig.cache' => ['class' => TAG_AWARE], '.twig.cache.inner' => $inner] + $more;
}

// name => [pass, parameters, definitions (id => class/parent), aliases (id => target)]
function scenarios(): array
{
    $suggestor = 'MissingExtensionSuggestorPass';
    $pool = 'TwigCachePoolPass';

    return [
        'suggestor_debug' => [$suggestor, ['kernel.debug' => true], ['twig' => ['class' => 'Twig\\Environment']], []],
        'suggestor_debug_string' => [$suggestor, ['kernel.debug' => '1'], ['twig' => ['class' => 'Twig\\Environment']], []],
        'suggestor_no_debug' => [$suggestor, ['kernel.debug' => false], ['twig' => ['class' => 'Twig\\Environment']], []],
        'suggestor_no_twig' => [$suggestor, ['kernel.debug' => true], [], []],
        'suggestor_twig_alias' => [$suggestor, ['kernel.debug' => true], ['twig.env' => ['class' => 'Twig\\Environment']], ['twig' => 'twig.env']],
        'suggestor_no_parameter' => [$suggestor, [], ['twig' => ['class' => 'Twig\\Environment']], []],
        'pool_nothing' => [$pool, [], [], []],
        'pool_no_inner' => [$pool, [], ['twig.cache' => ['class' => TAG_AWARE]], []],
        'pool_no_twig_cache' => [$pool, [], ['.twig.cache.inner' => ['class' => REDIS_TAG_AWARE]], []],
        'pool_inner_tag_aware' => [$pool, [], cache(['class' => REDIS_TAG_AWARE]), []],
        'pool_inner_not_tag_aware' => [$pool, [], cache(['class' => FILESYSTEM]), []],
        'pool_parent_tag_aware' => [$pool, [], cache(['parent' => 'cache.app'], ['cache.app' => ['class' => FILESYSTEM_TAG_AWARE]]), []],
        'pool_parent_not_tag_aware' => [$pool, [], cache(['parent' => 'cache.app'], ['cache.app' => ['class' => FILESYSTEM]]), []],
        'pool_parent_chain' => [$pool, [], cache(['parent' => 'cache.app'], ['cache.app' => ['parent' => 'cache.adapter.redis_tag_aware'], 'cache.adapter.redis_tag_aware' => ['class' => REDIS_TAG_AWARE]]), []],
        'pool_parent_alias' => [$pool, [], cache(['parent' => 'cache.app'], ['cache.adapter' => ['class' => TAG_AWARE]]), ['cache.app' => 'cache.adapter']],
        'pool_parent_missing' => [$pool, [], cache(['parent' => 'cache.app']), []],
        'pool_parent_chain_missing' => [$pool, [], cache(['parent' => 'cache.app'], ['cache.app' => ['parent' => 'cache.nope']]), []],
        'pool_no_class' => [$pool, [], cache([]), []],
        'pool_parent_class_wins' => [$pool, [], cache(['parent' => 'cache.app', 'class' => ARRAY_ADAPTER], ['cache.app' => ['class' => REDIS_TAG_AWARE]]), []],
        'pool_unknown_class' => [$pool, [], cache(['class' => 'App\\Cache\\NoSuchAdapter']), []],
        'pool_parameter_class' => [$pool, ['adapter.class' => REDIS_TAG_AWARE], cache(['class' => '%adapter.class%']), []],
    ];
}

function value(mixed $value): mixed
{
    if ($value instanceof Reference) {
        return ['ref' => (string) $value];
    }
    if (\is_array($value)) {
        $pairs = [];
        foreach ($value as $k => $v) {
            $pairs[] = [$k, value($v)];
        }

        return ['array' => $pairs];
    }

    return $value;
}

$out = ['classes' => [], 'scenarios' => []];
foreach ([TAG_AWARE, REDIS_TAG_AWARE, FILESYSTEM_TAG_AWARE, FILESYSTEM, ARRAY_ADAPTER, REDIS] as $class) {
    $out['classes'][] = [$class, is_a($class, TagAwareAdapterInterface::class, true)];
}

foreach (scenarios() as $name => [$pass, $parameters, $definitions, $aliases]) {
    $record = ['name' => $name, 'pass' => $pass, 'parameters' => value($parameters), 'definitions_in' => value($definitions), 'aliases_in' => value($aliases)];
    $container = new ContainerBuilder(new ParameterBag($parameters));
    foreach ($definitions as $id => $shape) {
        $definition = isset($shape['parent']) ? new ChildDefinition($shape['parent']) : new Definition();
        if (isset($shape['class'])) {
            $definition->setClass($shape['class']);
        }
        $container->setDefinition($id, $definition);
    }
    foreach ($aliases as $id => $target) {
        $container->setAlias($id, $target);
    }

    try {
        $instance = 'MissingExtensionSuggestorPass' === $pass ? new MissingExtensionSuggestorPass() : new TwigCachePoolPass();
        $instance->process($container);
    } catch (\Throwable $e) {
        $record['error'] = sprintf('%s: %s', $e::class, $e->getMessage());
        $out['scenarios'][] = $record;
        continue;
    }

    $all = $container->getDefinitions();
    ksort($all);
    $record['definitions'] = [];
    foreach ($all as $id => $definition) {
        $record['definitions'][] = [
            'id' => $id,
            'class' => $definition->getClass(),
            'parent' => $definition instanceof ChildDefinition ? $definition->getParent() : null,
            'calls' => value($definition->getMethodCalls()),
        ];
    }
    $all = $container->getAliases();
    ksort($all);
    $record['aliases'] = [];
    foreach ($all as $id => $alias) {
        $record['aliases'][] = ['id' => $id, 'target' => (string) $alias, 'public' => $alias->isPublic()];
    }
    $out['scenarios'][] = $record;
}

echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
