# Twig parity work plan

This is an audit and implementation worklist for the pinned Twig 3.30.0 port, not a claim that unreviewed behavior is absent. Read `AUDIT.md` and the parity ledgers before implementing a feature. Preserve upstream behavior and assertions, and record any design boundary the Rust port cannot preserve. Finish the audit before implementation.

## Audit to finish

1. Complete review of mapped-but-partial source classes and their public APIs. The initial comparisons of the 59 unmapped core source rows are tracked in `parity/source-audit.tsv`; listed follow-up checks remain open.
2. Review the 482 pending core test methods and their providers using `parity/pending-test-audit.tsv`; classify real capability gaps, PHP-only syntax/runtime boundaries, and cases already covered elsewhere with evidence. Forty-seven inherited `NodeTestCase::testCompile` methods require review of the individual provider and translation of its assertion intent.
3. Review every integration fixture exclusion and confirm the PHP recorder and Rust harness preserve upstream expected output, errors and deprecations. Separate platform skips, unsupported data and known failures, and independently verify the upstream fixture inventory.
4. Complete source, tests and fixture audits for Twig extra packages, including all seven packages in the pinned upstream Twig repository and the separately pinned installed package checkouts. The four separate package test ledgers contain 44 pending methods; they do not include all extra-package fixtures.
5. Reconcile the test ledger, source maps, package inventory, crate contract and known differences with findings. Record open questions and prioritized dependencies without treating reviewed rows as passed tests.

## Implementation order after the audit

1. Strengthen parity evidence: ensure upstream fixture expectations, warnings and pending failures are checked; add non-vacuous tests for discovered sandbox and optimizer weaknesses.
2. Restore core template execution gaps, including template/environment APIs, blocks, macros, dynamic parents and `BlockChain`, with cross-environment ownership and sandbox isolation tested end to end.
3. Address compiler, nodes, extensions and dynamic callable discovery, including behavior of custom nodes, registration, argument metadata, deprecations and generated code. Use static specialization and monomorphization where they preserve the needed observable behavior.
4. Design and implement template loader, filesystem, cache and runtime-loader boundaries appropriate for ahead-of-time compilation; cover path confinement, cache invalidation, errors and Symfony DI integration.
5. Implement the sandbox bridge and output-strategy safety guarantees together with missing sandbox and escaping cases; verify error context and trusted-to-untrusted rendering boundaries.
6. Port profiler and legacy compatibility surfaces where required by the conversion contract, including profile trees/dumpers, old facades, deprecations and output/streaming APIs.
7. Port needed extra packages by upstream repository/package boundary, starting with the application's actual dependencies; explicitly handle HTML attribute safety, Markdown conversion and safe contexts, Intl/ICU dependencies, and Symfony extra-bundle wiring.
8. Re-run each component's upstream-mapped tests and PHP oracle comparisons, reconcile all pending and exclusion decisions, and verify the complete converted application against the intended runtime contract.
