# Upstream review — 2026-12-18 WIB

Baseline: `1f2a5f93ece357b7726f16a83a3e4854758ad649`. Existing owned draft branch reconciled by normal merge with fresh origin/main and remote branch; both already up to date. All original clean main checkouts received `git -c pull.rebase=false pull origin main --no-ff`, and origin/main ancestry was verified.

Inspected upstream `b2b8f863e3a867de90e219f162b455b4d41f7bae..4bcc50d0f164888104a1b64a79bb95dd3a459965`. This is a selective Rust adaptation of `c59cd6c1` (HTTP 405 request-scoped feedback), not a complete upstream merge. Ancestry/patch comparison is not semantic parity across independent Go/Rust histories.

405 now reports `request_scoped` even when only headers are available. Existing retry status lists already exclude 405. Explicit operator rules still override this default, including force-cooldown and continue actions; no change to credential ownership or Home scheduling. The gateway regression verifies original-byte matching, explicit force-cooldown precedence and secret redaction. Home recognizes the existing request_scoped/force_cooldown contract. Preserve Rust/Tokio, Home-selected credentials/aliases, RESP/mTLS, durable usage and billing, Hub fallback and Grok sizing. No textual conflict or blanket ours/theirs selection.

## Same-environment verification

- `cargo test --locked --all-targets`: baseline 501 library + 36 other passes, integration 504 library + 36 other passes; one ignored each.
- Identical new gateway test temporarily applied to exact baseline fails (empty failure code vs request_scoped). Test restored out of baseline afterward. Integration focused rerun passes. Shared target cache source timestamps refreshed before switching revisions.
- `cargo fmt --all --check`: PASS / PASS.
- `cargo clippy --locked --all-targets -- -D warnings`: FAIL / FAIL, same six pre-existing diagnostics; not suppressed. Draft remains not ready.
- Home compile, focused registry/Home/config/Antigravity/RESP and lifecycle tests, isolated SQLite migration/version tests pass on both exact baseline and integration. Same three existing userapi failures on both. UI exact origin/main: frozen install and `bun run test`, 1640 pass / 0 fail. No production UI build.
- Home schema fork 31 / upstream 22: effective 31 -> 31, no new schema/migration change or version bump. Worker has no independent Home schema. No production DB access; PostgreSQL/live providers not tested today.

## Not covered

Cloudflare 1010 classification requires consistent retry, redacted feedback and downstream HTTP/SSE mapping, not merely changing a 403 status. Configurable cooldown codes must preserve Home-controlled rule precedence. Meta schema inlining must retain dynamic reference/identifier scope. Claude baseline 2.1.351 involves fingerprint/signing/device profile changes, not a blind UA replacement. Native plugin ABI/session restoration and hosted Codex video remain unsupported worker subsystems; guards remain intact. These and earlier SDK/continuation backlog are explicitly NOT covered by this PR.

No deployment/restart, force push, main push, auto-merge or production writes.
