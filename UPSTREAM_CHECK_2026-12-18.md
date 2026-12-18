# Upstream check — 2026-12-18

Upstream `fronalabs/frona` `main` @ `55723c3` (release v2026.12.0, 2026-12-12).
Fork `origin/main` @ `611b8c5`. Merge base `259d3ef` (last upstream merge, `f80a5a7`, 2026-12-05).
Fork is **71 ahead / 28 behind**.

## What's new upstream (28 commits, 2026-11-26 → 2026-12-12)
1. **SDK sessions rework (the bulk, high risk)** — harness drives steerable sessions; chats, approvals,
   delegated tasks and signal evals run through SDK sessions; session history persisted in SurrealDB;
   task resume from recorded callback results; tool-call identity preserved across approval/recovery
   (`aa5724d`, `34e5e82`, `c786e8e`, `98d82fe`, `01418ea`, `52665c3`, `eff6b7e`, `bae40bb`, `71510b6`,
   `6ce19f6`, `7a7468d`, `ba4c233`, `170e4c8`, `6b9a72c`, `3d224ae`).
2. **Steer/follow-up UX (web + server)** — `0e5f857`, `d91ac65` (idempotent chat requests), `b28da01`,
   `d55e548`, `f509bd2`. Overlaps the fork's own `1bc3a09` "send a message to a running agent to steer it".
3. **Dependency / build refresh (low risk)** — `7627e35` Cargo lockfiles, `9e43f2e` SQLite bindings,
   `36c5b59` Presage/Signal, `eb841e7` web deps, `6f55a0e` Node 26.15.0, `ec05a46` container pins.
4. Release commits `e178687`, `55723c3` (version bumps only).

## Trial merge (`git merge upstream/main` on origin/main, aborted)
20 conflicted files:
- Lockfiles: `Cargo.lock`, two harness fixture `Cargo.lock`s — regenerate, don't hand-merge.
- Harness: `src/config.rs` (deleted upstream, modified in fork), `inference/config.rs`, `inference/provider/platform.rs`.
- Server: `agent/harness.rs`, `agent/task/executor.rs`, `api/routes/messages/mod.rs`, `api/routes/voice/websocket.rs`,
  `chat/{compactor,service,session}.rs`, `core/mod.rs`, `inference/{controls,tool_loop}.rs`, `tool/request_credentials.rs`,
  `tests/runtime_lifecycle.rs`.
- Web: `components/chat/frona-composer.tsx`, `lib/chat-store.ts`.

Fork-only features most at risk in these files: voice websocket, steering (`1bc3a09`), run-limit controls
(`9ff3875`, `699acef`), credential batching (`84e61fd`), harness config.

## Plan (keep the fork as close to upstream as possible)
1. **Merge, don't cherry-pick.** Branch `sync/upstream-2026-12` off `origin/main`; `git merge upstream/main`
   (history is shared, so this stays cheap next time). Do it in one sitting; conflicts are interrelated.
2. **Take upstream wholesale** where the fork has no unique behavior: lockfiles (regenerate with `cargo update -w`/`npm install`),
   `harness/src/config.rs` deletion (move fork additions into the new upstream location), build/dep commits.
3. **Rebase fork features onto the SDK-session model** instead of resolving textually:
   - steering: drop the fork's `1bc3a09` path in favor of upstream `c786e8e`/`0e5f857`; keep only fork-specific deltas.
   - voice websocket: reattach caller-aware streaming to the session API.
   - run limits / credentials batching: re-apply on top of new `tool_loop.rs`/`controls.rs`.
4. **Verify**: `cargo check --workspace --tests`, `cargo clippy -D warnings`, server integration tests
   (`runtime_lifecycle`, `task_executor`, `signal_service_e2e`), `npx tsc --noEmit`, `npx vitest run`, eslint.
5. **Then shrink the diff**: for each remaining fork-only commit, decide upstream-it (PR to fronalabs) vs keep.
   Fork-only features that are generic (Firecrawl/You.com search, space archive, per-agent memory) are PR candidates.
6. **Cadence**: run this check weekly; merge upstream within a few days of each release to avoid another 20-file conflict.

Housekeeping: `UPSTREAM_SYNC_PLAN.md` is marked superseded; consider deleting it once the merge lands.
