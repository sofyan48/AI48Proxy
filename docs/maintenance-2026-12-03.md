# Daily upstream review — 2026-12-03 WIB

## Scope

- Exact origin/main baseline: `79953e3d92ca610a301123e1621d55949fee98e8`.
- Latest inspected upstream: `1c0d1cd5fea1cb2aeda5a06358bf74ae9277a3cd`.
- New upstream range: `52532d8f3d082d21360a192c6d76c8783847de97..1c0d1cd5fea1cb2aeda5a06358bf74ae9277a3cd` (22 commits).
- Existing draft branch already contains current origin/main; normal merge reports already up to date.

This is a partial semantic review, not a complete upstream merge. The fork is Rust and upstream is Go; patch equivalence alone cannot establish behavior coverage.

## Preserved stream behavior

Upstream `b5978ab210b63e7b2a45c9fb848456230efb398b` fixes premature Claude stream completion on mid-stream OpenAI usage-only chunks. The Rust translator already does not close on usage chunks: it requires a finish reason and `[DONE]`. Retain its incremental usage delivery rather than replacing it with the upstream buffering implementation.

Add a byte-fragmented regression covering mid-stream usage, subsequent tool arguments, clean truncated EOF, finish reason without premature message stop, authoritative trailing token counts including cache reads, and exactly one final message stop. The same fixture passes on exact origin/main, establishing existing semantic coverage for this translator scenario, not route-level or full upstream equivalence.

The previous draft's empty Claude tool argument fallback remains intact. Home-owned credentials/scheduling, RESP/mTLS, bounded parsing, durable accounting, plugin restrictions, branding, authentication and billing contracts are unchanged. No textual conflict or production implementation replacement was needed.

## Boundaries

- Upstream Devin cooling and AI Studio relay updates do not justify enabling those unsupported workers: Devin remains intentionally out of scope; AI Studio remains fail-closed.
- Antigravity hub/session/signature changes need a contract-aware Rust port; do not introduce a local scheduler or credential store.
- The Kimi truncated-EOF update needs provider/route-level investigation; this translator regression does not claim to cover that route.
- Existing strict Clippy errors block readiness. Keep the PR draft; do not weaken lint assertions or silently declare the gate passed.
- No database schema changes. Home fork schema stays 31 (upstream Home schema 21); no migration or version bump.

No deployment, restart, production database access, main push, force push or auto-merge.
