# Twig parity work plan

This is an audit and implementation worklist for the pinned Twig 3.30.0 port, not a claim that unreviewed behavior is absent. Read `AUDIT.md` and the parity ledgers before implementing a feature. Preserve upstream behavior and assertions, and record any design boundary the Rust port cannot preserve. Finish the audit before implementation.

## Audit to finish

1. Follow up the source comparisons of all 223 mapped source rows in `parity/mapped-source-audit.tsv`, including remaining detailed review of large components and their public APIs. All 75 public CoreExtension methods now have source-level comparisons in `parity/core-method-audit.tsv`; lexer and parser received additional targeted review. Comparisons of the 59 unmapped core source rows are in `parity/source-audit.tsv`; listed follow-up checks remain open. An initial comparison does not establish parity.
2. The 482 pending core test methods and their providers have received initial coverage review in `parity/pending-test-audit.tsv`. Follow up by classifying actual capability gaps, PHP-only boundaries, and cases already covered elsewhere with direct evidence; complete per-case Rust behavioral translations for the 47 inherited `NodeTestCase::testCompile` methods. Their 136 provider cases and PHP compiler diagnostic are indexed in `parity/node-compile-cases.tsv`, with individual proposed behavior checks. Expand synthetic-node, error and generated-code details as needed; no Rust cases have been executed.
3. Reconcile the fixture evidence: all 477 fixture files are represented; 13 skips and one pending case are inventoried. The recorded output/error and deprecation comparisons are in `AUDIT.md`, together with the compile-error and pending-failure assertion gaps. A fresh upstream PHPUnit run and harness repairs remain future verification work.
4. Reconcile the reviewed source, tests and fixture inventories for Twig extra packages, including all eight extra directories in the pinned upstream Twig repository and the separately pinned installed package checkouts. The four separate package test ledgers contain 44 pending methods; they do not include all extra-package fixtures.
5. Finish reconciling the test ledger, source maps, package inventory, crate contract and known differences with findings. Record open questions and prioritized dependencies without treating reviewed rows as passed tests.

## Implementation order after the audit

1. Strengthen parity evidence: ensure upstream fixture expectations, warnings and pending failures are checked; add non-vacuous tests for discovered sandbox and optimizer weaknesses.
2. Restore core template execution gaps, including template/environment APIs, blocks, macros, dynamic parents and `BlockChain`, with cross-environment ownership and sandbox isolation tested end to end.
3. Address compiler, nodes, extensions and dynamic callable discovery, including behavior of custom nodes, registration, argument metadata, deprecations and generated code. Use static specialization and monomorphization where they preserve the needed observable behavior.
4. Design and implement template loader, filesystem, cache and runtime-loader boundaries appropriate for ahead-of-time compilation; cover path confinement, cache invalidation, errors and Symfony DI integration.
5. Implement the sandbox bridge and output-strategy safety guarantees together with missing sandbox and escaping cases; verify error context and trusted-to-untrusted rendering boundaries.
6. Port profiler and legacy compatibility surfaces where required by the conversion contract, including profile trees/dumpers, old facades, deprecations and output/streaming APIs.
7. Port needed extra packages by upstream repository/package boundary, starting with the application's actual dependencies; explicitly handle HTML attribute safety, Markdown conversion and safe contexts, Intl/ICU dependencies, and Symfony extra-bundle wiring.
8. Re-run each component's upstream-mapped tests and PHP oracle comparisons, reconcile all pending and exclusion decisions, and verify the complete converted application against the intended runtime contract.
