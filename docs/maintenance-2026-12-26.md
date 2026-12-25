# Upstream contract review — 2026-12-26 WIB

## Baseline and upstream scope

Exact freshly fetched origin/main baseline: `311fd2211b5d93a26c668cc3a6c47d8c526f8886`.
Original clean main successfully ran `git -c pull.rebase=false pull origin main --no-ff` (already up to date). Its local HEAD `955de0ef2308b7155487cda3794bb3dc4f380857` includes local merge history; origin/main ancestry was verified. No main push.

No open PR existed at start; previous #9 is verified MERGED. New isolated branch starts at exact origin/main, not the divergent local main. Ancestry and patch equivalence were checked. Upstream advanced from `8dbe34fb595ef135f4b025807eb35d9c857e0dba` to `41c5a700726273757b3b754fea054f6ebc31e68d`. Reviewed changes include passive quota preservation, caller-scoped Claude pins, Antigravity session extraction, observed targets, Unified OAuth, minimum native version, schema casing and SSE/refusal handling. Go patches are not automatically equivalent to Rust implementations.

## Narrow adaptation and retained behavior

Upstream `2dcb868ce5579c294e8891db7447e1214d4ee150` (#9303) prevents terminal SSE event headers overriding typed nonterminal JSON. The Rust Responses-to-chat translator already processes JSON `type`, ignoring transport event names. Add a focused regression, not an unnecessary runtime rewrite: all six upstream terminal header names paired with a typed delta preserve output, do not prematurely complete or emit DONE, accept the later real completion, and preserve final usage. Input is deliberately byte-fragmented with CRLF. A benign header cannot hide a typed failure.

This covers the narrow typed payload precedence contract only, not all Go framing repairs, untyped fallbacks or native Responses passthrough normalization. No textual conflicts. Preserve Rust/Tokio, Home-selected credentials/scheduling, API routes, mTLS, strict incomplete/failure handling, durable accounting/billing and branding. No provider implementation is replaced.

## Verification and limitations

Identical isolated synthetic environment, shared pinned toolchain/cache; no live credentials.

- `cargo test --locked --lib terminal_sse_headers_do_not_override_payload_type`: identical new fixture PASS on exact baseline (temporarily inserted and restored), also PASS within integration full suite.
- `cargo test --locked --all-targets`: PASS on baseline (508 library + 36 other, one ignored) and integration (509 library + 36 other, one ignored). Initial shared-cache integration invocation reused a stale baseline binary; an explicit focused invocation exposed zero selected tests. Touched only the integration crate root timestamp to force Cargo invalidation, then reran focused test (one selected, PASS), full suite, fmt and Clippy. Reported integration results are the corrected reruns; no source workaround or weakened assertion.
- `cargo fmt --all --check`: PASS on baseline and integration.
- `cargo clippy --locked --all-targets -- -D warnings`: FAIL on both, same six pre-existing diagnostics (four library, two additional test diagnostics). Locations/rules are unchanged; no new runtime code. PR must remain DRAFT.
- Home current origin/main `e50b96fe57d4e784b41440c828141cd24440f45c`: `go build -o test-output ./cmd/home && rm test-output`, focused projection/refresh/demotion/migration suite and `TestConfigV8ExecutionLifecycleAllProviders` PASS. Three focused user API tests still FAIL on the baseline; no Home integration change today.
- UI current origin/main `fd8238e5e32ba331204704608cf7b8a2aaf769fd`: `bun run test` PASS, 1644 tests, zero failures. No production build.

Exact commands/results/logs: external `.maintenance/checks-20261225.json`. Disk checked before builds; no ENOSPC. No deployment, restart, production writes, auto-merge or force push.

## Database and remaining compatibility backlog

Home actual schema fork **31**, upstream **22**; effective **31 -> 31**. No new schema or migrations; existing content/order retained, no daily bump/downgrade. Home migration fixtures use isolated SQLite databases. No independent worker schema change, PostgreSQL acceptance, browser or live-provider testing.

Upstream quota preservation and OAuth refresh are Home/control-plane ownership, not permission to add a worker-local scheduler or refresh fallback. Unified OAuth/account-track, new Antigravity session identity precedence, Claude fingerprint/native-version and refusal/schema changes still need separate coherent cross-project ports and fixtures. Full upstream coverage is NOT claimed. UI billing/diagnostics/session-tracing bundle remains only partially adapted; current Home has no transaction-details endpoint, so do not expose unsupported controls as functional.
