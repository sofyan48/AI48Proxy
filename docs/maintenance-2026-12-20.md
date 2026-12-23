# Daily upstream adaptation — 2026-12-20 WIB

Inspected upstream range `4bcc50d0f164888104a1b64a79bb95dd3a459965..bdfbde680ea9ab11d8d8565cf4dc451234caea05` (26 commits). This is selective semantic integration into the Rust worker, not a merge of upstream Go sources or a claim of full range coverage.

## Combined behavior

Adapt `ffbb016cba14a6140ef1184792e568b14e4ea0ea`: remove zero-length Claude text blocks only for the exact official `api.anthropic.com` host, after protocol translation and before operator payload rules. Remove assistant turns only when this cleanup newly empties their content. Preserve whitespace, pre-existing empty turns, user turns, tool inputs/results, thinking blocks, and third-party gateway payloads. Stream and nonstream execution share the normalization. Existing token-count implementation is not claimed to gain upstream remote CountTokens parity.

The existing draft branch retains Hub fallback, Grok sizing, request-scoped 405 handling, operator action precedence, Rust architecture, Home-owned credentials, mTLS/auth, durable usage and billing contracts. No blanket ours/theirs, source replacement, or new textual merge conflict. Existing open maintenance PR is reused to avoid duplicates; latest origin/main and remote branch were normally merged (already current).

Home schema stays **31 -> 31**; upstream Home is 22. No schema/migration changes, renumbering or production DB access. Home/UI wire contracts, branding and shadcn architecture are untouched.

## Verification

Exact fresh origin/main baseline is `1f2a5f93ece357b7726f16a83a3e4854758ad649`; integration is this commit on `maintenance/antigravity-hub-20261211`. Both use identical toolchain/environment and a source-refreshed shared target cache. Run `cargo test --locked --all-targets`, `cargo fmt --all --check`, and `cargo clippy --locked --all-targets -- -D warnings`. Added focused fixtures exercise official/third-party and lookalike hosts, stream/nonstream, mixed content and final payload-rule override. Strict Clippy remains a draft gate because baseline and integration report the same six existing diagnostics; see external daily check logs and PR for exact current outcomes. No production/live-provider acceptance claim.

## Explicit backlog and risks

The other 25 commits in the inspected range are not claimed ported: provider-specific image routing, Interactions tool-choice/schema/audio/error/usage translation, stale replay identity, Codex cache/cloaking/allocation changes, SIWC reauthorization, model metadata and TLS ClientHello configuration need architecture-specific integration and fixtures. Existing historical SDK/plugin/continuation backlog is also incomplete. Do not replace the Rust worker with Go code or alter transport security merely to reduce this backlog. No deploy, restart, auto-merge or push to main.
