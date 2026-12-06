# Upstream maintenance — 2026-12-02

## Scope and history

- Exact fork baseline: `79953e3d92ca610a301123e1621d55949fee98e8`.
- Latest fetched upstream: `52532d8f3d082d21360a192c6d76c8783847de97`.
- Newly inspected upstream range: `dbe641f286a489ecb39e3c041c554371e6add864..52532d8f3d082d21360a192c6d76c8783847de97` (50 commits).
- Semantic adaptation only of `6101a906d3d0c7b222ddb283f058950607e81bd7`: incremental Claude tool arguments and empty-object fallback. Independent Rust and Go histories cannot be merged literally; patch IDs do not establish semantic coverage. This is NOT a complete upstream sync.

## Combination and retained features

The fork already forwards tool argument fragments immediately. Retain that implementation and empty opening argument delta, suppress empty fragments, and emit `{}` once at tool-block stop only if no nonempty argument fragment was emitted. Track argument presence by Claude block index independently of OpenAI tool indices. Regression coverage includes sparse block indices, two tool calls, byte-fragmented SSE, empty and split arguments, repeated stops, terminal framing.

No textual merge conflict. Upstream semantics are adapted into the existing Rust translator rather than replacing it with Go. Preserve bounded SSE parsing, reasoning/usage translation, Home-owned scheduling/authentication, RESP/mTLS, durable accounting, branding, and plugin restrictions. No Home/UI payload or database schema change. Home database remains version 31; no migration added.

## Verification

Same toolchain/environment, independent existing Cargo target caches:

- `cargo test --locked --lib claude_tool_arguments_stream_immediately_and_default_only_when_empty`: identical new fixture on exact baseline FAIL (missing `{}` fallback), integration PASS. Temporary fixture removed from detached baseline after comparison.
- `cargo test --locked --all-targets`: baseline 528 pass / 0 fail / 1 ignored; integration 529 pass / 0 fail / 1 ignored.
- `cargo fmt --all --check`: PASS.
- `bash -n install.sh scripts/test-install.sh && bash scripts/test-install.sh`: PASS (synthetic installer checks, not production deployment).
- `cargo clippy --locked --all-targets -- -D warnings`: baseline and integration both FAIL, exit 101, identical six diagnostics in unchanged codex_catalog, classifier, gateway and test code. Logs differ only in worktree path. This PR must remain DRAFT pending required lint gate resolution.
- Disk checked before builds: 3.7 GiB available; no ENOSPC encountered.

No deployment, restart, production DB access, force push, or main push. Docker/release/live-provider qualification not run. Broader upstream changes (Copilot Decisions, affinity routing, Claude cloaking, Antigravity replay/TTL) are NOT claimed implemented; they need contract-aware Rust ports, not replacement of Home-owned architecture.
