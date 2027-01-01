# Claude shared currentDate prompt preservation

Selective adaptation of CLIProxyAPI `ca3da71e2d62c4a08c41539b24cbb854a0c85db5`, reviewed range `d7cf8b619..ca3da71e2`. This is not a full upstream synchronization.

A Claude text block beginning with a closed currentDate system reminder can also contain a trailing user prompt. The Rust worker now removes only complete leading date reminders, preserves trailing prompt indentation and block metadata, retains cache TTL, and derives the array-text billing fingerprint from the remaining user text. An unclosed reminder is preserved, never dropped. Tool-result ordering and repeated normalization remain stable.

The change is combined with the existing Rust/Tokio architecture, not a Go executor replacement. Home still owns credentials, refresh, scheduling, accounting and database state. Native-client bypass, payload-rule final barrier, provider restrictions, mTLS, durable reporting and AI48 branding remain unchanged. No DB schema changes (Home remains31), API shape changes or production operations.

Regression coverage exercises modern and legacy models, repeated closed reminders, trailing indentation/metadata/cache TTL, fingerprint identity, idempotence and unclosed reminders. These are local transformation tests, not live provider acceptance. The worker intentionally retains its existing client version pending a coherent continuity/header port; upstream2.1.354 alignment, thread handling, Gemini Interactions and plugin stream history are not claimed implemented.
