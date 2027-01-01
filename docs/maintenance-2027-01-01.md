# Selective upstream maintenance: 2027-01-01

## Scope

Reviewed upstream range `ca3da71e2d62c4a08c41539b24cbb854a0c85db5..7579374b5a6bc70ab6c6c7999efeb835c3417f41`. Adapt only `c56f8f375c776490b31b39cf1a47a26456148bae`: update the built-in Codex user agent from 0.154.0 to 0.180.0. This is not a full upstream synchronization. Existing shared-date prompt preservation remains in this maintenance branch.

## Preservation

Change only the default header; retain caller, OAuth-only configured default and credential-header precedence. HTTP and native WebSocket requests share the existing preparation path. Home still owns authentication, credential selection, scheduling, cooldowns and billing; no local OAuth refresh, plugin host or credential store is added. Branding, mTLS, durable outbox, payload policy and native-client behavior remain intact. No textual conflicts or wholesale source replacement.

Home schema remains 31; upstream Home schema is 22. No database or migration changes, no version bump or downgrade.

## Verification boundaries

The added header test is copied unchanged into an isolated exact origin/main baseline for comparison. Local toolchain is Rust 1.100.0; current CI reports Rust 1.101.0 Clippy failures, so local and CI gates must not be conflated. See PR for actual command results. Existing Clippy gate failure keeps this PR draft. No production database access, live provider claims, deployment, release, container build or restart.

Transient Antigravity 404 retries/cooldowns require coordinated Home policy adaptation; Claude continuity, compaction validation, SDK OAuth and plugin refresh are not covered by this header-only adaptation.
