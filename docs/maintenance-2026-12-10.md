# Maintenance 2026-12-10

- Exact fork baseline: ce55f3bc06967d7b9c6422fa8f53a676d80436e1; prior PR #7 is actually merged.
- Inspected upstream range: 44c9b4e06f50259502dde8ff106c9614b35180b4..8aaf875c8dddf577d47f57b01206bdffa255ddbb. This is a partial semantic adaptation of 44c9b4e, not full upstream coverage.
- Combine existing structured Google failure classification with the Rust streaming lifecycle: preserve typed Antigravity failures at normal chunk processing and EOF flush, rather than replacing them with local 502. EOF completion retains an already established error status.
- Preserve Home-owned scheduling, billing, concurrency releases, sanitized scheduler feedback, database-backed credentials, RESP/mTLS and existing Rust architecture. No textual merge conflict; no wholesale source replacement.
- Schema: Home fork 31, upstream Home 21; unchanged 31 -> 31. No schema or migration edits, no database execution.
- Identical Rust 1.100 toolchain: `cargo test --locked --all-targets` passes on baseline (500 library tests + 36 other tests, one ignored) and integration (501 library tests + 36 other tests, one ignored). New split/coalesced and EOF error fixtures pass. `cargo fmt --all --check` passes.
- `cargo clippy --locked --all-targets -- -D warnings` fails identically on both trees: six pre-existing diagnostics in codex_catalog.rs, ws_recovery.rs (two), websocket.rs, codex_multiagent_tests.rs and gateway_client_tests.rs. Draft only; not a ready PR.
- Limitations: regression combines executable parser/report tests with a source wiring assertion, not live-provider acceptance. Generic Gemini/Vertex SSE wiring remains incomplete. New Google Ultra OAuth/executor needs Home-owned credential/catalog support and must not be implemented as worker-local OAuth. Signed replay and thinking/search changes require architecture-specific integration; none are claimed covered. No deployment or production writes.
