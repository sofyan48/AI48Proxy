# Upstream review — 2026-12-23 WIB

## Scope and reconciliation

Fresh origin/main baseline `1f2a5f93ece357b7726f16a83a3e4854758ad649`; existing draft #9 normally merged with freshly fetched owned remote branch and origin/main (already current). Original clean main pull `git -c pull.rebase=false pull origin main --no-ff` succeeded; origin/main ancestry verified against local `91007f13396341faee052448f86cbf41d898a027`. No new local merge, no main push.

Reviewed upstream `fb3ba1e15de80ffc2465c635ce82f8e4fe70fe0d..49290bdec9e0eb8fb5b0f7c37300e1de2c404daa`: 11 non-merge patches plus one merge. They include deterministic model ordering, Claude 5.6 capabilities/tool thinking/native search, CLI fingerprint baseline changes, Antigravity unified OAuth/account track, logging ordering and Codex serialization improvements. Ancestry and patch equivalence were checked; Go/Rust semantic ports cannot be inferred from patch hashes.

## Preserved architecture and regression

Upstream 49290bde's deterministic `/v1/models` ordering already exists in the worker: `openai_models` uses a BTreeMap keyed by trimmed model ID. Added a regression exercising repeated reversed Home bucket order, whitespace normalization, metadata preservation and removal in a later authenticated snapshot. No runtime change is needed for this narrow contract. Home remains the owner of availability/expiry; the worker must not import an unscoped registry or cached removed models. This is NOT a claim that the entire upstream registry/expiry change is ported.

No textual merge conflicts. Existing Rust/Tokio, scoped Home credentials/scheduling, auth/mTLS, durable usage/billing, operator overrides and Hub/Grok/405/official-Anthropic cleanup remain untouched. No wholesale upstream executor replacement.

## Concrete remaining compatibility boundaries

- Unified Antigravity OAuth login/refresh belongs to Home. Current Home does not yet integrate that upstream release. A worker-only header patch cannot establish support without validating preserved credential metadata, trusted v1internal endpoint selection, explicit header precedence and excluding AICode requests. No local refresh fallback was added.
- Claude worker predicates and wire fingerprint still target older model/version contracts. New 5.6 adaptive thinking, forced tool normalization, signed-block binding, native search and Home-projected capabilities need coherent boundary/stream/count-token fixtures. Do not simply advertise 5.6 support or replace a UA while signing/fingerprint behavior remains older.
- Existing Codex Persistent/namespace and early-tool-finish backlog remains unported; strict terminal and fail-closed restrictions retained.

## Validation

Identical baseline/integration credential-free environment. Initial full suites before the new fixture pass: 501/507 library tests, plus 36 other tests each, one ignored each. The first new fixture run failed due to the fixture incorrectly expecting `owned_by: google` despite missing that field; the existing documented provider fallback is `gemini`. Corrected the fixture expectation, not production behavior. Corrected fixture PASS/PASS on exact baseline and integration (one test each). Final `cargo test --locked --all-targets` passes 508 library plus 36 other tests, one ignored; `cargo fmt --all --check` passes. Exact results are recorded externally in `.maintenance/order-comparison-20261222.json`. Strict Clippy fails on both with the same six existing diagnostics; do not treat tests as full acceptance. No live providers, production build, deployment or restart.

Home schema fork 31, upstream 22; effective **31 -> 31**. Worker has no independent Home schema. No migration changes, downgrade or daily bump; isolated Home SQLite migration tests pass on both revisions. PostgreSQL/browser/live acceptance not run. Keep PR DRAFT due to strict Clippy/CI gate failure and partial upstream coverage.
