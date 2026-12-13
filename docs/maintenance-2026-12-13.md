# Maintenance verification: 2026-12-13 UTC

- Original clean main merge-mode pull succeeded, already current; freshly fetched origin/main `1f2a5f93ece357b7726f16a83a3e4854758ad649` is an ancestor of local main `91007f13396341faee052448f86cbf41d898a027`. No local history discarded or main pushed.
- Reconciled existing draft #9 with latest origin/main by normal merge (already up to date). Integration before this documentation commit: `42e48f33e1c153dd915495adf091cd2bbd028864`. Keep the Hub 2.39 fallback adaptation, Home-owned auth/scheduling/billing, durable reporting, Rust architecture and user override precedence.
- Latest fetched upstream default main is `4481f79016da72643d06e06989b570cef92de95e`; new range since yesterday `60c4f9a7395c20c140d244740a766158137efbae..4481f79016da72643d06e06989b570cef92de95e` contains 39 patch-inequivalent non-merge commits. Full historical `git cherry` reports 4708 non-equivalent patches; this does not imply 4708 relevant Rust changes. Semantic ports already on fork are not patch-identical Go commits.
- Inspected new auth_kind/file-backed loader protection, shared credential SDK, opt-in Claude request gzip and Codex HTTP-to-WebSocket conversion. These are NOT covered by this Hub PR. File loaders/local token refresh are Home responsibilities, not a reason to add worker-local credential state. Claude gzip is absent from worker consumed settings: do not claim transport support. A proper port requires trusted-host-only compression after payload finalization and safe one-time encoding-rejection retry without duplicate billing or TTFT commits. Codex transport conversion requires preserving Home lease and per-turn accounting; do not enable it by copying Go execution architecture.
- No new textual conflict today. Previous semantic conflict resolution preserves Rust worker ownership rather than replacing it with upstream Go. Gemini partial-function streaming and Codex persistent/ultra continuation remain separate compatibility work. The complete upstream backlog is NOT covered or merged.

## Verification on exact baseline and integration

Rust 1.100.0; identical flags, credential-free mocks and common Cargo cache. Source timestamps were explicitly refreshed for the final integration rerun because cross-worktree shared-target reuse initially reported the baseline's test count; only the forced-refresh result is authoritative for integration.

- `cargo fmt --all --check`: PASS both.
- `cargo clippy --locked --all-targets -- -D warnings`: FAIL both, same six pre-existing diagnostics in codex_catalog.rs, ws_recovery.rs (two), websocket.rs, codex_multiagent_tests.rs and gateway_client_tests.rs. No warning suppression or unrelated refactor.
- `cargo test --locked --all-targets`: baseline 501 library tests + 36 other tests PASS, 1 ignored; forced-refresh integration 502 library tests + 36 other tests PASS, 1 ignored. No live-provider or deployment acceptance claim.
- Read-back CI on draft #9: Rust FAILURE; Windows x86_64/aarch64 SUCCESS; secret scan SUCCESS. Draft retained, not ready. Release build/full acceptance script not rerun after Clippy gate failure.
- `git diff --check`: PASS. Disk about 11 GiB available before builds, no ENOSPC.
- Home schema version fork 31 / upstream 21, effective 31 -> 31. No migration or production writes. Home migration/version SQLite tests pass on both Home revisions; dedicated ephemeral PostgreSQL checks reveal the same pre-existing query failures on both (see Home maintenance record).

No deployment, service restart, production database access, force push, direct main push or auto-merge.
