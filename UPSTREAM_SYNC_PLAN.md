# Upstream check — 2027-01-01

No merge needed. `fronalabs/frona` has only `main`, still at `55723c3`
(v2026.12.0, 2026-12-12), which fork `main` (`3d6cff8`) fully contains:
0 behind, 81 ahead. Nothing from upstream is deleted in the fork. The difference
is 303 modified and 134 added files (+38,827 / -2,525).

## Keeping the difference small

1. **On each upstream change, merge** `upstream/main` with a merge commit (never
   squash or rebase a sync, including when merging its pull request). Do it per
   release at the latest.
2. **Test the behaviour ported into `agent/harness/managed_chat.rs`** (run
   limits, shared agents and credential delegation, text-only image handling,
   voice-note transcription, push notifications). The next upstream rewrite of
   this path could drop them without a merge conflict.
3. **Move large fork additions out of upstream files**, leaving small hooks:
   `api/routes/voice/websocket.rs` (+1186), `tool/mcp/service.rs` (+927),
   `notification/service.rs` (+454), `request_credentials.rs` (+371). Do one per
   pull request, when that area is next being changed.
4. **New fork features go in new files.**
5. **Offer general fixes upstream** (PWA, mobile layout, build fixes), so they
   stop being fork differences once accepted.

---

# Upstream merge — v2026.12.0 (2026-12-25)

`upstream/main` (`55723c3`) is merged on `claude/sweet-mccarthy-trobwe`. The
plan below is what it was merged against. Ported into upstream's new chat path
(`agent/harness/managed_chat.rs`): configured run limits, shared agents and
credential delegation, images for text-only models, voice-note transcription,
reply and approval push notifications. The fork's own steering UI is retired in
favour of upstream's steer/queue.

Still to check:

- The ported behaviours in the new chat path have no dedicated tests yet.
- Verification: 4106 of 4109 Rust tests passed; two failures were then fixed and
  rerun. `test_sandbox_allows_write_to_tmp` fails only because of the build
  container's own `rm` wrapper. The Docker image was not built.
- A provider rejecting image input is no longer retried within an ordinary chat
  turn; set `text_only_models` for any such model.
- Back up the database before deploying; existing transcripts are imported into
  new session tables.

---

# Upstream sync plan — 2026-12-25

`fronalabs/frona` `main` is at `55723c3` (v2026.12.0, 2026-12-12). Fork `main`
(`359c6df`) is **28 commits behind, 84 ahead** (merge base `259d3efc`,
2026-11-25). Histories are shared, so this is a real `git merge`. Nothing has
been merged yet; this is the plan.

## What upstream added

| Area | Commits | Notes |
|---|---|---|
| SDK sessions + steer/queue follow-ups | `aa5724d`..`f509bd2` (20) | Harness API rewrite (`98d82fe`, 309 files); ordinary chats, approvals and tasks run in persisted SDK sessions |
| Dependencies and build | `7627e35`..`ec05a46` (6) | Lockfiles, Presage, published SQLite bindings, frontend deps, Node 26.15.0, container pins |
| Releases | `e178687`, `55723c3` | v2026.12.0, harness 0.3.0 |

## Trial merge (`git merge-tree`): 21 conflicted paths

- **Lockfiles (3):** take upstream's, then let cargo re-add fork dependencies.
- **`frona-harness/src/config.rs`:** deleted upstream, modified here. Move the
  fork's `vision_models`, `text_only_models`, `transcribe_when_vision_unknown`,
  `max_model_calls`, `max_tool_calls`, `max_run_tokens`, `budget_limits()` and
  tests into `inference/config.rs`.
- **Harness (2):** `inference/config.rs`, `provider/platform.rs` (keep BytePlus
  and the fork's extra providers).
- **Server (12):** `agent/harness.rs`, `agent/task/executor.rs`,
  `api/routes/messages/mod.rs`, `api/routes/voice/websocket.rs`,
  `chat/{compactor,service,session}.rs`, `core/mod.rs`,
  `inference/{controls,tool_loop}.rs`, `tool/request_credentials.rs`,
  `tests/runtime_lifecycle.rs`.
- **Web (3):** `frona-composer.tsx`, its attachments test, `chat-store.ts`.

## The real risk: fork features that drop out without a conflict

Upstream's new `agent/harness/managed_chat.rs` runs ordinary chats without going
through `run_loop` / `tool_loop.rs`. It merges cleanly, so these need porting:

1. **Run limits.** It uses `DefaultBudget::default()` for tasks and chats
   (`unwrap_or_default()`), i.e. 64 calls / 256 tools / 1M tokens, not the
   fork's 500 / 2000 / 50M. Long turns would fail again with "budget exhausted".
2. **Image handling for text-only models** (history adaptation and the retry in
   `tool_loop.rs`). No equivalent seen in the managed path; verify and port.
3. **To verify in the managed path:** shared-agent owner handle and credential
   delegation, voice-note transcription, push notifications and approval
   buttons, usage/billing snapshot, task citations.

## Order of work

1. Branch from fork `main`; `git merge upstream/main` (a merge commit, **not**
   squash or rebase, so the next sync stays this cheap).
2. Resolve build files and lockfiles. Take upstream's versions; keep the fork's
   `FRONA_VERSION`, ontology source and poppler-utils. Bump `node-version` in
   `.github/workflows/ci.yml` from 24 to 26.
3. Resolve harness conflicts, including the config move; `cargo check -p frona-harness`.
4. Resolve server conflicts, preferring upstream's structure, then port items
   1-3 above with a test for each.
5. Steering: **adopt upstream's steer/queue and retire the fork's version**
   (`1bc3a09e`: composer button, interrupt test). Re-apply the fork's
   Enter-for-newline, Ctrl/Cmd+Enter-to-send behaviour (`50b4827f`) and the
   voice-note controls on upstream's composer.
6. `cargo fmt --check`, `cargo clippy --workspace --locked -- -D warnings`,
   the nextest suite, `tsc`, `vitest`, `eslint`, then a Docker build.
7. Before deploying, **back up the database**. Upstream adds session tables and
   imports existing transcripts into them; test on a copy of real data, and
   treat downgrade as restore-from-backup.

To stay close afterwards: merge on each upstream release, and keep fork changes
in separate modules with small hook points in upstream files.

---

# Earlier plans (history)

> **Superseded by the rebuild (2026-11).** This branch (`claude/rebuild-on-upstream`)
> is based directly on upstream `fronalabs/frona` history, so upstream can be
> merged (`git merge upstream/main`) instead of ported by content. The audit
> below is kept as history of the old content-porting approach (Groups A–P);
> Groups Q and R were applied here by cherry-pick (PR #175). The commits still
> not taken from upstream are the ones that need the crash-repair harness APIs
> (`06bde2b`) and the Rig/Bedrock bump (`f3d53f5`) plus `adb41b3`, `f128084`,
> `96b6e8e`, `0eba58e`; take them with the next upstream merge.

# Upstream sync plan — `fronalabs/frona`

Status as of **2026-09-24**. This fork tracks upstream by *porting content*, not by
merging history (`main` and `upstream/main` share no common ancestor — see prior
upstream PRs #104, #111, #112, #113). So "how far behind" is not a `git log
a..b` count; it's which upstream commits' changes are, and aren't, present in
this tree. This document is that audit, plus a proposed order of work to close
the gap while keeping this fork's own features intact.

Upstream remote used for this audit: `https://github.com/fronalabs/frona`
(`main` @ `ac847fc9`, 2026-09-22). Baseline: the last commit a prior port PR
confirmed applied, `04c59d0` / fork commit `247da2d` (PR #113, merged
2026-09-18). 66 upstream commits exist after that point; this plan accounts
for all 66.

## Already covered — no action

Confirmed by finding a matching fork-side commit with the same content, not
just by date:

- The four SSE/task-stream fixes from Sep 3–4 (`0107ad0d`, `ec3772b7`,
  `05976267`, `e2055115`) — ported as `27afd8b9`, `7e651751`, `05976267`(fork),
  `c8e6970e` in PR #104.
- `18c591f1` "clarify task result continuation" — ported as `9e9b003`.
- `88641e05` "repair JSON text in structured submissions" — covered by
  `a857804c` (PR #104's title calls out fixing this exact area; worth a
  one-commit diff check before closing, but not a gap in behavior).
- The seven-commit memory/PKM cluster and the eight tool-view/activity/files
  commits from PR #112 and #113 (`b537c83`, `63297a5`, `0eedfca`, `d7761c1`,
  `652c3e0`, `7cd838e`, `07c3247`, `3bf1277`, `cfe0665`, `c89e25f`, `8e0b37d`,
  `9811c71`, `2dac0a9`, `6960ac9`, `04c59d0`).
- `f69cf35f` "release: v2026.9.0" — a version tag commit, nothing to port.
- `22210fe9` "exclude non-chat usage from top chats" — already present verbatim,
  including the regression test, at `inference_usage.rs:326`.
- `98cc7742` "configure development web search" — covered by fork's own
  `083cd3b`, which explicitly backports it alongside `e3ad1c4`.

## Ported this session (2026-09-25)

Six of Group A's nine commits, verified against `cargo check --lib --tests`,
`npx tsc --noEmit`, `npx vitest run`, and `npx eslint`:

- `058b8ba4` "fall back to the chat model for memory compaction" — adapted to
  the fork's actual `ModelProviderRegistry` API (`get_model_group` returning
  `&ModelGroup`, not upstream's post-Group-C `resolve(&ModelRef)`); added a
  unit test in the new `memory::basic::tests` module covering the
  most-recent-chat / explicit-group-override behavior.
- `ae403078` "require the installed skill directory at construction" — ported
  plus fixed every fork-added call site upstream's commit didn't know about
  (`tool/skills.rs`, three MCP integration tests) on top of the four upstream
  touched.
- `ea7cbb0d` "centralize administrator authorization" — ported as-is
  (self-contained `AdminUser` extractor + `AuthUser::require_admin`); existing
  ad-hoc admin checks (e.g. `api/routes/skills.rs`) were left alone since
  upstream's commit didn't migrate them either.
- `a444b12a` "describe handle constraints in configuration schemas" — ported
  as-is.
- `137de6e2` + `5aee1ead` (settings field label/reset-control fixes) —
  hand-merged onto the fork's already-diverged `field.tsx`/`combobox.tsx`
  (different internal state management, an extra fork-only `disabled` prop
  upstream didn't have yet); ported the accompanying `combobox.test.tsx`
  unchanged.

## Ported this session (2026-09-25, continued)

Two of Group B's ten commits, verified against `cargo fmt --check`,
`cargo clippy --workspace --locked -- -D warnings`, and the relevant unit
tests; a smoke-run of the third confirms it works but it's not wired
anywhere yet:

- `557dd9b6` "isolate config tests from environment overrides" — adapted to
  this fork's flat `core/config.rs` (upstream had already refactored config
  into a `core/config/` submodule with a `ConfigService` struct in a commit
  this fork never had; here it's `Config::load()` /
  `try_build_effective_config()`). Added `*_with_env` variants taking the
  environment as a `HashMap` instead of reading `std::env::vars()` directly;
  pointed the six `FRONA_*` override tests at them instead of mutating
  process-global env vars with `unsafe set_var`/`remove_var`.
- `b3052bd2` "add a low disk Rust integration test runner" — ported
  verbatim as `build/validate-rust-integration.mjs`. Smoke-tested against
  this workspace: disk stayed flat (~3.3–4.5G free) across several targets
  where a normal `cargo test` run on this same workspace has exhausted the
  session container's ~38G writable allowance more than once. Not wired
  into CI or `mise.toml` — upstream's own CI wiring for this script isn't
  visible in-repo (this fork's `.github/workflows/ci.yml` is fork-only;
  upstream has no `.github/` at all), so wiring it in is a fork decision,
  not part of the port.

## Genuine gaps

### Group A — small, independent, low-risk

Eight of nine landed. Two (`22210fe9`, `98cc7742`) were already covered; six
more landed in an earlier session (see "Ported this session" above); the
final two landed 2026-09-28, corrected from this section's earlier
"reclassify as its own effort" call:

| Commit | Date | What |
|---|---|---|
| ~~`d4186276`~~ | 09-14 | Persist structured message processing errors (chat) — fork commit `16cd9c2` |
| ~~`c5e95988`~~ | 09-14 | Display structured failures in chat replies (web) — fork commit `2c8f892` |

**Correction (2026-09-28):** the blocker this section described — this fork's
`InferenceError::AllFallbacksFailed(Vec<(String, String)>)` vs. upstream's
`Vec<InferenceError>` — no longer held by the time this was actually
attempted. By this date this fork's `InferenceError` already carried
`AllFallbacksFailed(Vec<InferenceError>)` and `ModelFailed { provider, model,
retry_count, source }` (apparently picked up as part of Group C's provider
rework, independent of upstream's own redesign), and `ModelConfig` already had
the exact `catalog_provider`/`provider_handle: Handle`/`model_id`/`provider`/
`request_settings` shape upstream's unit test assumed. Re-scoping found the
port was tractable as-is: `AppError::Inference(String)` → `Inference(InferenceError)`
was still a real prerequisite step (3 call sites, not 4 — `inference/retry.rs`
never constructed it), but `chat/message/error.rs` ported essentially verbatim
once that one variant-type change landed. See `16cd9c2`'s and `2c8f892`'s
commit messages for the full port detail, including one real gap the upstream
diff didn't cover: a fork-only test (`tests/api/security.rs`) constructing
`AppError::Inference` directly, caught by `cargo check --tests` and fixed
alongside.

### Group B — build/test/CI infrastructure (do when convenient, low urgency)

Ten commits from 09-17 through 09-22. Two landed this session (see "Ported
this session" above: `557dd9b6`, `b3052bd2`). The other eight, by why they
haven't:

**Blocked on Group C — not portable until the provider-adapter rewrite lands:**

| Commit | Date | Why it's blocked |
|---|---|---|
| `385e5dd6` | 09-17 | Dockerfile stage builds and runs `frona-model-catalog` — the crate now exists in this fork (Step 2, see above), but the commit itself is a Docker build stage this sandbox has no Podman/build validation for, same gap as the four Group B commits held back below. |
| `38d4f5a5` | 09-17 | `validate-provider-artifact.mjs` also invokes `frona-model-catalog` — same crate-now-exists-but-unvalidatable-Docker-change situation as `385e5dd6`. |
| ~~`f104bd85`~~ | 09-18 | Was blocked on `inference::credential::store::CredentialMethod`/`inference::provider::platform::ProviderPlatform`, both of which exist now — unblocked and in progress as of 2026-09-28 (see below). |
| `2b9dfe28` | 09-19 | Still blocked, for a sharper reason than "Bedrock isn't a fork provider yet": Bedrock *is* now a recognized brand in `provider/platform.rs` (recipe, protocols, auth methods, attribute validation all wired), but its actual adapter `build()` deliberately returns `Err(InferenceError::ConfigError("Provider 'bedrock' is not yet available in this build"))` (`platform.rs:772`) — scaffolded, not implemented. This commit's test also assumes a `crates/frona-server/tests/provider_workflow.rs` integration-test file this fork doesn't have at all. Porting it requires first building a real Bedrock adapter (AWS SDK integration, live foundation-model discovery) — a standalone effort, not covered by this plan's existing scope. |

**Held back — real, but I can't validate them in this sandbox:**

| Commit | Date | What |
|---|---|---|
| `341280b7` | 09-20 | Reorganizes build output into mount-safe paths (`web/out` → `web/target/out`, a new `.dv/workspace.yaml`) across Dockerfile, docker-compose, `container.sh`, `mise.toml`, `next.config.ts`, `tsconfig.json`, `vitest.config.ts`, and the example configs. |
| `047c9920` | 09-20 | Shares dev compiler artifacts through Kache (`build/dev/kache.toml`, `install-kache.sh`), reworks `.cargo/config.toml` and the dev docker-compose profile. |
| `2fcf37c5` | 09-21 | Builds missing Podman images with parallel stages (`build/dev/test-container.py`). |
| `ac847fc9` | 09-22 | Coordinates stopping dev watchers and containers together. |

This fork's `build/container.sh` already does Podman-first runtime detection
matching upstream, and its `docker-compose.yml` volume names still match
upstream's *pre*-Group-B baseline exactly, so these four would likely apply
close to verbatim rather than needing deep reconciliation. But they compound
(each edits the Dockerfile/docker-compose/`container.sh` again on top of the
last) and touch a dev-container tool (`.dv/`) this fork shows no other
evidence of using. This sandbox has `docker` but no `podman` daemon and no
`dv` tool, so none of it can be build-tested here — only read for plausibility.
Land these once someone can actually run `build/container.sh` against the
result before merging, not on read-through confidence alone.

### Group C — the big one: managed credentials, vault, and a provider-adapter rewrite (needs a design decision, not just a port)

This is the substantial finding of this audit. Between 09-05 and 09-16,
upstream landed a **~20-commit, architecture-level rewrite** of exactly the
subsystem this fork has invested the most unique work in (see README's "Fork
Enhancements": Azure, generic OpenAI-compatible, Z.ai/Venice/MiniMax,
llamafile, BytePlus, OpenRouter routing/caching/cost accounting, the
cost-analyst agent). Commits:

`fcd3d16f`, `b31f3382` (new `frona-model-catalog` crate + derived model
metadata) → `86f9f346`, `5836a602`, `a1c35f0a`, `9f74cd9b`, `62026d73`,
`610d1e3c`, `67a0995c` (a **managed-credential vault**: encrypted storage,
interactive OAuth-style login flows, and key rotation, for ChatGPT
subscription, GitHub Copilot, and OpenRouter accounts) → `13aadef9`,
`35d82d28`, `645a383e`, `3268c03e`, `0f9d74bf`, `76f52a0b`, `92efd2bf`,
`ff4f9c8f`, `3f510307` (provider logic split into a new
`inference/provider/adapter/{azure,bedrock,chatgpt,copilot,cohere,together,
hyperbolic,huggingface,perplexity}.rs` structure — one file per provider,
replacing a flat module) → `7c1392f9` (**119 files, +15858/-3721** — the
adapter split lands everywhere: "named provider connections" and model
groups resolve through the new structure) → `915dc5bb`, `9a352152`,
`74f28d06`, `d3bf621e`, `f13693f2` (vault wiring into app state, provider
validation/credential-admin APIs) → `a908db4c`, `99db1d24`, `ee6ab0b1`,
`7e745ac4` (settings UI: connect named providers, manage vault logins,
configure model groups from live provider directories).

**Why this needs a decision before any porting starts:**

1. **Structural collision.** This fork's provider code is one flat
   `crates/frona-server/src/inference/provider.rs` with the fork's own
   `azure`, `generic`, `byteplus`, `zai`, `venice`, `minimax`, `llamafile`
   entries inline in it. Upstream deleted that shape entirely in favor of
   `provider/adapter/*.rs`.
2. **Feature overlap, not just structure.** Upstream's `13aadef9` adds its own
   Azure OpenAI adapter — this fork already has one.
3. **A second, different vault.** This fork already has
   `credential/vault/` (its own provider API-key vault) and `credential/
   share/`. Upstream's new `credential/managed/` is a *different* kind of
   credential — OAuth login sessions for subscription accounts (ChatGPT,
   Copilot, OpenRouter), not API keys.
4. **Bedrock and GitHub Copilot and ChatGPT-subscription are entirely new
   capability**, not currently in the fork at all.

**Step 1 (scoping spike) is done** — see
[`GROUP_C_PROVIDER_SCOPING.md`](GROUP_C_PROVIDER_SCOPING.md) for the full
analysis, built from actually reading both trees rather than the surface-level
concerns above. The short version: concerns 1 and 3 turned out to be much
smaller than they looked. Upstream's `provider/adapter/*` structure is a
generalization of the same rig-based approach this fork already uses — the
"generic" provider *is* upstream's dynamic-adapter mechanism, just hand-rolled
once instead of built as a general path, and five of this fork's six other
additions (byteplus, zai, venice, minimax, llamafile) are one
`Recipe::openai_compatible(FactoryKind::X)` line each once the structure is
adopted, matching eleven recipes upstream already carries the same way.
Concern 3 (the vault) isn't a naming conflict at all: upstream's
`credential/managed/` is a new sibling directory, and this fork's
`credential/vault/`/`credential/share/` are untouched by it. Only concern 2
(Azure) is real reconciliation work — and even there, upstream hit the same
`AzureOpenAIAuth::ApiKey` footgun this fork's code comments describe and fixed
it identically, so it reads as independent convergence rather than two
designs to merge from scratch.

**Steps 2–5**, revised with the scoping doc's findings (see the doc for full
detail):

- **Step 2:** port `frona-model-catalog` extraction, the core `provider/*.rs`
  files, and the adapter files for the six brands upstream and the fork
  already share (azure, cohere, huggingface, hyperbolic, perplexity,
  together). Reconcile Azure per the doc (likely close to a straight take).
  Merge `ModelProviderConfig`'s schema, preserving this fork's `billing`
  field, which upstream's version doesn't have.
- **Step 3:** port the managed-credential vault (`86f9f346` through
  `67a0995c`) and the new-capability adapters (Bedrock, ChatGPT subscription,
  GitHub Copilot) — additive, no fork equivalent to reconcile, confirmed no
  naming collision with the fork's existing vault.
- **Step 4:** add five one-line recipe entries (byteplus, zai, venice,
  minimax, llamafile) and drop the fork's `generic` special case in favor of
  upstream's dynamic-adapter path — mechanical, not a redesign.
- **Step 5:** port the settings-UI commits (`a908db4c`, `99db1d24`,
  `ee6ab0b1`, `7e745ac4`) last, since they're written against the finished
  structure and touch the same settings page the fork's voice/cost-analyst
  settings live in.

**Status as of 2026-09-28: Steps 2–4 done.** PR #131 ("Group C:
managed-credential vault + provider-adapter rewrite (Steps 2-3, unified)")
landed the full `inference/provider/{mod,registry,group,platform,service,
validation}.rs` + `provider/adapter/*.rs` structure (Step 2, including the
six shared-brand adapters and the `ModelProviderConfig` schema merge with
`billing` preserved), `credential/managed/*` (Step 3, no naming collision
confirmed), and the five one-line `byteplus`/`zai`/`venice`/`minimax`/
`llamafile` recipe entries plus the `generic` case dropped in favor of
`dynamic_recipe()` (Step 4) — all verified present in
`crates/frona-server/src/inference/provider/platform.rs` and
`credential/managed/`. This document and `GROUP_C_PROVIDER_SCOPING.md`
weren't updated when that PR merged; they still read as if only the
catalog-crate half of Step 2 had landed. Corrected here.

**One caveat found on closer inspection (2026-09-28):** Step 3's "new-capability
adapters" line names Bedrock alongside ChatGPT-subscription and GitHub Copilot,
but only the latter two actually got a working adapter
(`provider/adapter/{chatgpt,copilot}.rs` exist; there is no `bedrock.rs`).
Bedrock is a recognized brand in `platform.rs` — recipe, protocols
(`ApiSurface::AmazonBedrockConverse`), auth methods, and attribute validation
(`aws_profile`/`aws_region`) are all wired — but its adapter `build()` is a
deliberate stub: `Err(InferenceError::ConfigError("Provider 'bedrock' is not
yet available in this build"))` (`platform.rs:772`). So "Bedrock ... entirely
new capability" (this document's Group C intro, below) is still true in
practice; only the scaffolding landed. See `2b9dfe28`'s corrected entry in the
Group B table above — that commit, and real Bedrock support generally, needs
its own effort (AWS SDK integration, live foundation-model discovery), not
covered by anything currently planned here.

**Step 5 (settings UI) is now done**, all four commits ported:

- `99db1d24` ("manage account logins from vault settings" — the "Managed"
  vault-provider option in `vault-section.tsx`, wired to
  `VaultConnectionConfig::Managed{}`) — ported before PR #131 merged (fork
  commit `f30bac1`).
- `a908db4c` ("configure named provider connections in settings" — fork
  commit `fb47936`) — `web/src/lib/provider-admin.ts` and `provider-drafts.ts`
  are new; `providers-section.tsx` is catalog-driven (add/edit/validate/
  accept/login flows against `/api/config/providers/{handle}/...`) rather
  than editing the old flat `providers: Record<string, ModelProviderConfig>`
  shape directly; `config-types.ts`/`api-client.ts` carry the
  `persisted_revision`-aware `updateConfig`/`getConfigDocument` the commit
  depends on. Adapted from upstream where the fork's actual Rust types
  required it: `GET /api/config` didn't return a `persisted_revision` at all
  (needed for the provider edit/delete routes' mandatory
  `expected_persisted_revision`) — added via `ConfigService::active_revision()`
  plus a small change to `api/routes/config.rs::get_config`, matching the
  shape `PUT /api/config` already returned; `PUT /api/config` requires the
  `{patch, expected_persisted_revision}` envelope unconditionally (no
  bare-patch fallback, unlike upstream's own backend); this fork's
  `ModelProviderConfig` already has `billing`, `credential_id`, `provider`,
  `adapter`, `aws_*`, and a flattened `attributes` bag, all preserved and
  round-tripped through the new UI's `BillingFields`/generic field renderer.
- `ee6ab0b1` + `7e745ac4` ("configure model groups from live provider
  directories" + "edit custom request parameters in a separate accordion" —
  fork commit `68e0cfe`, one commit for both since the second is a direct
  continuation of the first's new file) — `models-section.tsx`/
  `model-selector.tsx` rewritten onto the live per-connection directories
  (`GET`/`POST /api/config/providers/{handle}/models`); new
  `model-authoring.ts` (schema-lite validation, patch diffing) and
  `use-model-directories.ts` (per-connection directory cache); new
  `model-settings.tsx` for the schema-driven typed/extra-params split,
  including the second commit's "Custom request parameters" accordion.
  Preserved fork-only features with no upstream equivalent: OpenRouter's
  `route`/`provider_routing`/`prompt_caching` fields (confirmed via
  `inference/protocol/parameters.rs` that the backend's live
  `ModelSettingInfo` directory can't describe these — `OpenRouterParams`
  wraps its base params via `#[serde(flatten)]`, which the `ParameterMetadata`
  derive doesn't support — so they'd have silently disappeared without manual
  preservation, the same class of gap `billing` was in `a908db4c`), and this
  fork's permissive (not lowercase-only) group-rename validation, since
  `models: HashMap<String, ModelGroupConfig>` has no `Handle`-style casing
  constraint server-side.

All three ported commits' verification: `npx tsc --noEmit` clean, `npx eslint`
clean, full `npx vitest run` passing throughout (503 → 546 tests as each
commit added its own), `cargo check --workspace` clean. `cargo test` was
deliberately not run for these — see Group B's disk-allowance note below;
`cargo check`/`clippy -D warnings`/`fmt --check` is the verification ceiling
used here for Rust-touching frontend work in this sandbox.

This was materially larger than any prior upstream-port PR in this fork's
history (PR #112/#113 together were ~5,400 lines across 15 commits; Group C
alone is ~20 commits with one single commit at +15,858/-3,721), landed across
several PRs as its own multi-PR effort rather than one, per the original plan.
With Step 5 done, Group C's full scope (Steps 1–5) is closed.

## Suggested order

1. ~~Group A~~ — done. All nine commits landed, including `d4186276`/`c5e95988`
   (fork commits `16cd9c2`/`2c8f892`, 2026-09-28), which this document
   previously reclassified as needing a design decision first — see the
   correction in Group A's section above. **Group A is complete.**
2. ~~Group B, the two portable commits~~ — done (`557dd9b6`, `b3052bd2`).
3. ~~Group C Step 1 (scoping spike)~~ — done, see
   [`GROUP_C_PROVIDER_SCOPING.md`](GROUP_C_PROVIDER_SCOPING.md). Unblocks
   Group C Steps 2–5 below and Group B's four Group-C-dependent commits
   (`385e5dd6`, `38d4f5a5`, `f104bd85`, `2b9dfe28`).
4. ~~Group C Steps 2–5~~ — done. Steps 2–4 landed in PR #131; Step 5's four
   commits landed as `f30bac1`, `fb47936`, and `68e0cfe` (see "Status as of
   2026-09-28" above). **Group C is complete.**
5. ~~`f104bd85`~~ — done, fork commit `afda223` (2026-09-28): unblocked once
   Group C landed the `credential::managed`/`ProviderPlatform` types it
   imports; ported verbatim, all 6 tests pass.
6. Group B's three remaining Group-C-dependent commits (`385e5dd6`,
   `38d4f5a5`, `2b9dfe28`) — still blocked. The first two need Podman/Docker
   build validation this sandbox can't do (no daemon: `docker info` fails to
   connect). `2b9dfe28` needs a real Bedrock adapter built first — see the
   caveat in the Group C status note above; Bedrock's `build()` is still a
   deliberate stub, so this is its own effort, not just an unblock.
7. Group B's remaining four Podman/Kache dev-container commits (`341280b7`,
   `047c9920`, `2fcf37c5`, `ac847fc9`) — whenever someone has a Podman/`dv`
   environment to actually build-test them in; not blocked by anything else,
   but shouldn't land on read-through confidence alone.

## Audit update — 2026-10-02

Upstream `fronalabs/frona` `main` @ `53d0062` (v2026.10.0, 2026-10-01). 18 commits
landed after `ac847fc9` (the previous audit's head). None are present in this
fork yet (checked by subject/content search). Proposed order, smallest and
most valuable first:

**Group D — app behavior (port next, low risk)**

| Commit | Date | What | Notes |
|---|---|---|---|
| `60c3582` | 09-27 | channels: preserve paragraph breaks in structured results | 1 file, +27/-3. Verbatim port likely. |
| `e2c8dc9` | 09-23 | inference: default OpenAI requests to the Responses API | 5 files, +151/-32. Touches `provider/adapter`; check against fork's generic/OpenAI-compatible recipes so third-party OpenAI-compatible backends (Z.ai, Venice, llamafile, etc.) are NOT switched to the Responses API. |
| `e52ec79` | 09-23 | config: save only changed settings and preserve explicit overrides | 10 files, +462/-66. Overlaps the fork's `persisted_revision`/`ConfigService` + settings UI work (PR #131 follow-ups); hand-merge. |
| `8c46631` | 09-24 | web: save and retry local vault credential edits | 2 files; vault-section.tsx is fork-diverged. |
| `bfab16c` | 09-25 | web: search connected vaults through a shared credential picker | 5 files, +638/-322; depends on `8c46631`. |
| `a1c746b` | 09-25 | test: avoid startup timeouts in login revocation checks | Test-only; port with Group D. |
| `f5171cb` | 09-26 | web: suppress the SSO navigation lint warning | 1 file, +2. |
| `ed8c89c` | 09-26 | build: show embedded commit revision in server info | 4 files; small, check `build.rs`. |

**Group E — build/toolchain (low urgency, validate with CI)**

`f9efb19` (Rust 1.98.1), `1e06a0d` (dependency refresh with compat pins;
Cargo.lock will conflict, regenerate with cargo rather than hand-merge and
keep the fork's git pins for presage/curve25519/rusqlite), `cd02522` (staged
native-CI releases; touches release workflows the fork has customized for
`ghcr.io/mpercy-git`), `6e51320`, `81ed651`, `2b85e84`, `05872c0` (Syd sandbox
build/metadata fix — worth taking with the fork's sandboxed PDF-render work),
`e2abe3f`, `0e81b09` (Bacon replaces cargo-watch). These join the pending
Group B Podman/Kache commits (`341280b7`, `047c9920`, `2fcf37c5`, `ac847fc9`);
land Group B first, since E builds on it. Needs a Podman/Docker environment.

**Release marker:** `53d0062` (v2026.10.0) is a version bump only; fork is at
`2026.8.5` in `Cargo.toml`. Bump after Groups D/E land, not before.

**Suggested next step:** one PR for Group D's first three commits
(`60c3582`, `e2c8dc9`, `e52ec79`), then the vault UI pair, then Group B+E in
a PR validated by CI.

**Divergence control:** fork-only work (inbound voice, MCP SSE client, PDF
render, Android paste fix) lives in files upstream rarely touches; keep new
fork features in separate modules where possible, and keep the README fork
section current so each audit can skip them quickly.

### Status update — 2026-10-02 (port of Group D and part of E)

Landed in `c377789` / `44e08fb`: `60c3582`, `e2c8dc9`, `e52ec79` (partial),
`8c46631`, `bfab16c`, `ed8c89c`, `f5171cb`, `f9efb19`.
Verified: `cargo check --workspace --tests`, `cargo fmt`, 125 targeted lib tests
(core::config, inference::config/directory/protocol, channel render),
web `tsc`, `eslint`, full `vitest`. Not run: full `cargo test`/clippy on test
targets (pre-existing clippy findings in tests), Rust 1.98.1 itself (sandbox has
1.97), Docker builds.

Deviations: `e52ec79`'s `GET/PUT /api/config` env-override response
(`response_with_env`) not ported; `bfab16c` inline Save/Discard dropped (the
settings page already has a Save bar) and its tests adapted to the fork's
batched `GrantedMany` credential grants.

Skipped: `05872c0` (fork already allows `stat /`), `a1c746b` (target test file
absent in fork).

Still open: `1e06a0d` (dependency refresh; pins surrealdb `=3.2.4`, keepass
`=0.13.22`, RMCP 3.4.1 — check against the fork's MCP SSE client),
`cd02522` (staged release scripts; not validatable here), `2b85e84`,
and the Podman/dev-container commits (`6e51320`, `81ed651`, `0e81b09`,
`e2abe3f`, plus Group B) deliberately excluded. Version bump to 2026.10.0 after
those land.

## Audit update — 2026-11-06

Upstream `fronalabs/frona` `main` @ `f6bb78f` (v2026.11.0 tagged `4b7db3c`,
2026-11-02; latest merge 2026-11-04). **90 commits** landed after `53d0062`
(the 2026-10-02 audit head). Fork `main` @ `d5f8668` (2026-10-13) has not
ported anything from this range; no upstream subject appears verbatim in the
fork log. Note the fork independently built several equivalents (OpenRouter /
Gemini key validation, Android paste, streamed-turn context, model-group
fallback, Gemini thought signatures, auth/token hardening). Before porting any
commit marked "overlap", diff the fork's version first and take only the delta
— do not blindly overwrite fork work.

**Group F — security hardening (port first; highest value)**

Oct 8–18 upstream auth/files/MCP fixes. Fork has partial equivalents from
`8ab5292`/`9b1c26c`/`e13d0ca`-era work (overlap), so audit each:
`0335b4e` (OAuth state expiry), `e9c3369` (login lockouts), `d5fd55a` (atomic
refresh-token pairs), `b8b6644` (token types per entry point), `db96dff`
(presigned downloads bound to user), `b5b2843`/`b4067ca`/`2174e72` (workspace
root/path/download constraints), `0338a27` (preview isolation, 17 files),
`f0174d3` (MCP log ownership), `ec5dc6d` (authorize task deletion before
cancel), `f6b7b3b` (tool approvals bound to chat). Land as one PR with tests.

**Group G — chat/inference correctness (port second; large, hand-merge)**

Overlaps the fork's recent compaction/context commits (`00b6cfd`, `42fd63d`):
`10b92aa` (+2791, compaction w/o losing active requests), `313fe97`,
`1740e85`, `e4104b4`, `aef08a6`, `6673e1c`, `0391654`, `f3b02d8` (SSE
reconnect), `d5d8c1e` (agent context snapshots, 63 files/+4847 — biggest; do
last and only after the others settle), `28a7e68` + `529861f` (tool-call
identity/signature replay), `b938d1e` (auto Anthropic prompt caching),
`218abc8`/`2124482`/`08b77b9`/`6fdef67` (cache-write pricing, token counts —
check against the fork's OpenRouter cost accounting), `b2d9f63`, `badcd10`
(provider reconnect / agent model-group fallback), `17565f2`, `d20ae9e`,
`3272471` (provider errors/key validation; likely already covered).

**Group H — tools/MCP/browser**

`888dd91`, `8b70cdc`, `fb98264` (MCP direct backend/tool refresh — verify
against the fork's MCP SSE client), `4afc6a9`, `7c9e629`, `6dd83b3`,
`75079bc`, `6122618` (file/edit/image tool fixes), `e82098f`, `8dfb847`,
`3f6a31b`, `8720192`, `2c6817e`, `c09cf49` (browser sessions, debugger auth,
shared preview), `b490f7c` (Keenable web search; touches
`tool/web_search.rs`, config types, search-section.tsx — small, port soon).

**Group I — web UI fixes (small, mostly independent)**

`625d65b` (paste normalization — overlaps fork's Android paste fix; compare),
`461d8df`, `b2d13ba`, `5de6a81`, `5349cf9`, `3d5006a`, `aeed500`, `35b7b5d`,
`3e47019`, `3f0ab54`, `eec6584`, `e293020`, `f1af946`, `1c4f47a`, `1055458`,
`f0c22b4`, `f1edae5`, `b5354c4`, `f1933ff`, `c3ece71`, `295f8d0` (web deps).

**Group J — build/deps/test (last; needs CI/Podman)**

`f55f2b0` (Presage upgrade — small, but fork pins presage; check Signal
channel + fork pin), `981905a`, `2226111`, `ced1656`, `e3cd601`, `55793b3`,
`ecd9272`, `055fe02`, `a09efd8`, `08213a2`, `ae88dfe`, `f104c28`, `4bc1d4d`,
`af0491e`, `fd1a253`, `5da5694`, `072d158`, `30852f7` (tests; port with the
code they cover). Regenerate Cargo.lock with cargo; keep the fork's git pins.
Release marker `4b7db3c` (v2026.11.0): bump the fork version only after F–I.

**Suggested order:** (1) Group F as one PR; (2) `b490f7c` + Group I small
fixes; (3) Group G in dependency order (`1740e85` → `10b92aa` → `313fe97` →
`e4104b4`/`aef08a6` → streaming fixes → caching/pricing → `d5d8c1e` last);
(4) Group H; (5) Group J plus the pending Group B/E Podman commits, validated
in CI. Keep the history-free port approach (no shared ancestor).

**Divergence control:** keep fork-only features (voice, MCP SSE client, PDF
render, Android paste, OpenRouter routing/cost, extra providers) in separate
modules; when a fork fix duplicates an upstream one, prefer adopting upstream's
shape so future ports apply cleanly.

### Status update — 2026-11-06 (Group F landed, Keenable)

Landed in `132a3ea` / `a28013f` and the Keenable commit: `0335b4e` (OAuth state
expiry, with upstream's tests), `d5fd55a` (atomic refresh-pair consume),
`db96dff` (presign key/subject binding), `b4067ca` + `b5b2843` (symlink-safe
path resolution, workspace-root alias rejection), `2174e72` + `0338a27`
(pinned agent downloads, sandboxed previews, explicit `?download=true`, web
`file-transfer`), the `verify_password` error mapping from `e9c3369`, and
`b490f7c` (Keenable search; README hunks applied by hand).

Already present in the fork (no change): lockout normalization/duration
(`e9c3369` remainder), `b8b6644` token-type restriction, `f0174d3` MCP log
ownership, `ec5dc6d` task-delete authorization, `f6b7b3b` tool-approval binding.

Deviations: fork keeps its HTTP Range support and stricter user-subpath check;
`tool::files::resolve_path` now normalizes `..` and defers to the sandbox policy
(upstream behavior), with its unit test updated.
Verified: `cargo check --tests`, lib tests for storage/auth/presign/tool::files/
web_search/config, web tsc/eslint/vitest on touched files. Not ported: upstream's
API-level integration tests for these commits; `tests/api` not run.

Next: Group G (start with `1740e85` -> `10b92aa`), then H, I, J.

### Status update — 2026-11-07 (Group I landed, Group G deferred)

Landed in `750176a`..`ee05b31` + follow-up: upload size limits (`461d8df`),
previewable-file classification (`5349cf9`, fork keeps its own media MIME map),
MCP env validation (`c3ece71`), `f1933ff`, composer/upload failure handling
(`b2d13ba`, `3d5006a`, `5de6a81`), `35b7b5d`, `3e47019` (fork already had an
error boundary), `aeed500`, `eec6584`, `e293020`, `1c4f47a`, `1055458`,
`f1edae5`, `3f0ab54`, `b5354c4`, `f0c22b4`, `f1af946`, `aef08a6` (docs only).

Deviations: `625d65b` (paste normalization) NOT ported - fork's Android paste
plugin kept; upstream's `error.test.tsx` and `message_compatibility.rs` dropped
(need Next upgrade / Group G helpers); test-only hunks for MCP/vault/upload
integration tests dropped.
Verified: web tsc/eslint clean, vitest 968 pass; cargo check --tests; lib tests
for storage::content, core::config, tool::mcp. `tests/api` not run.

Group G (compaction/history rework) deferred as its own PR: fork `compactor.rs`
is 778 lines vs upstream 430 and overlaps `00b6cfd`/`42fd63d`.
Next: Group H, then J.

### Status update — 2026-11-07 (Group H landed)

Landed in `cf4001d`, `4ece290`, `b327b25` + follow-up: `75079bc`/`6122618` (edit
matching now in `frona-text`), `6dd83b3`, `7c9e629`, `4afc6a9`, `888dd91`,
`8b70cdc` (mcpctl tool), `e82098f`, `2c6817e`, `c09cf49`, and the non-route
parts of `8dfb847`/`3f6a31b`/`8720192`.

Deviations: `fb98264` skipped (fork's `McpTool` already holds the client's live
tool cache, so `tools/list_changed` works); debugger-takeover proxy routes
(`/api/auth/browser/*`, `/api/browser/debugger/*`) NOT ported - fork keeps its own
`live.rs` live view; fork's edit-drift note dropped. Upstream tests
`mcpctl.rs`, `mcp_tool_updates.rs`, `mcp_images.rs`, `browser_sessions.rs`,
`tests/api/browser.rs` dropped (need `helpers::app_state` etc. from Group G).
Verified: `cargo check --workspace --tests`; tests for frona-text/-browser/
-cli-mcp and server `tool::` (340). `tests/api` and ignored real-browser tests not run.

Next: Group J (deps/build/tests, Presage `f55f2b0`), then Group G as its own PR.

### Status update — 2026-11-07 (Group J, code/deps part)

Landed in `5934370`, `8175369`: `f55f2b0` (Presage b79321f1), `981905a` (argon2 0.6,
keepass 0.17, minijinja 3, jsonschema 0.59, horned-owl 4, struct-patch 0.14,
slack-morphism via lock; SurrealDB pinned `=3.2.4` as upstream; lock updated
surgically with `cargo update -p`, fork git pins untouched), `295f8d0` (web deps;
lexical held at 0.49 because `@assistant-ui/react-lexical` pins it), `fd1a253`,
`5da5694`, `4bc1d4d`. Verified: full server lib tests (2064 pass), web tsc/eslint/
vitest (980 pass).

Not ported (needs Podman/Docker/CI): `2226111`, `ced1656`, `e3cd601`, `55793b3`,
`ecd9272`, `055fe02`, `a09efd8`, `08213a2`, `ae88dfe`, `f104c28` and Group B/E
dev-container work; `af0491e`, `30852f7`, `072d158` (target test files absent).
Version bump to 2026.11.0 deferred until Group G.

## Audit update — 2026-11-13

Upstream `fronalabs/frona` `main` @ `e9095623` (2026-11-12). **49 commits**
landed after `f6bb78f` (the 2026-11-06 audit head); 659 files, +84k/-29k. The
fork (`703f3d9b`, v2026.11.0 example tags, Groups F–J and G already ported)
has none of them. No shared ancestor, so keep porting by content.

This range is dominated by one architectural change, not many small fixes:
upstream extracted a portable agent runtime into **new crates `frona-harness`
and `frona-pkm`** and rebuilt the server on top of them. The fork has neither
crate (`frona-text`, `frona-model-catalog` only), and pins `rig-core 0.42`
(upstream: 0.46).

**Group K — dependencies/stability (port first; small, independent)**
`47eafcf6` (SurrealDB upgrade + concurrent persistence fixes; fork pins
`=3.2.4`), `47afabd2` (Cargo refresh), `74369f6f` (Signal/WhatsApp deps — keep
fork git pins for presage), `b3cd197a` (toolchain components). Regenerate
Cargo.lock with `cargo update -p`; do not hand-merge it.

**Group L — `frona-text` additions (small, prerequisite for M/N)**
`b6dff1e5`, `559d2a2f`, `63904012`, `a0704eb3` (shared prompt loading/rendering,
redaction, default context), `0ce3ae28` (publish prep). Fork already has
`frona-text`; these extend it. Check fork's prompt-loading call sites.

**Group M — harness extraction (large; needs a go/no-go decision first)**
`e2991065`, `4b0d7967` (+12k, creates `frona-harness`), `d6f934d7`, `9206c96d`,
`e33f5827`, `b0d1d7ee`, `3d7e7597`, `67137f28`, `802f7967`, `1343aa70`,
`5ea2e93e`, `1e11256c`, `db675e10`, `0f419c28`, `2c56acbd` (Rig 0.46 migration,
119 files), `66793b75`, `a0ab8cf5`, `58c6a9fe`, plus layout/test commits
(`3a854e4d`, `d0a95995`, `38c287cf`, `bd098b5a`, `822e5b1a`, `9b23a916`,
`2f2edc8f`). The server's inference/chat/tool dispatch now routes through the
harness. This collides with the fork's `inference/provider/*` (Group C),
OpenRouter routing/cost accounting, Azure/generic providers, and the Group G
compaction/history port just landed. Recommendation: spike first (as Group C
did — `GROUP_M_HARNESS_SCOPING.md`): confirm the fork's provider recipes and
`billing` field fit the harness's "Rig provider connections"
(`a0ab8cf5`), then port in the order above as one multi-PR effort, Rig 0.46
bump (`2c56acbd`) before the execution-unification commits.

**Group N — PKM extraction (depends on L and M)**
`5e2ea29e`, `f673cee7`, `5d2ea2cc`, `d3b25b2c`, `0db678f4`, `e63a1813`,
`8041d4f0`, `2347080e` (202 files, -40k: server `memory/pkm/*` collapses into
the new `frona-pkm` crate). Port last. Fork PKM changes since the 2026-09
memory port must be diffed against upstream's old `memory/pkm` first so fork
fixes aren't lost when that tree is replaced.

**Group O — build/release (needs Podman/CI; low urgency)**
`6f7f4ab2`, `9dcf037e` (Kache/dev container; joins Group B), `9886ec7d`,
`8eb48d8a`, `284e7d40`, `c56baa50`, `e9095623` (crates.io library release
automation: `build/release-crates.sh`, `build/RELEASE.md`, docs). The release
automation is optional for a fork — skip unless publishing crates.

**Suggested order:** K → L → Group M spike → M → N; O opportunistically.
If M is judged too costly, the fallback is to freeze at the current baseline,
take only K/L plus targeted bug fixes, and note the intentional divergence at
the top of this file. Bump version past 2026.11.0 only after M or that freeze
decision.

**Divergence control:** the harness/PKM extraction makes future upstream
commits land in new crates the fork lacks, so each month of delay raises
porting cost. Decide M soon.

### Status update — 2026-11-13 (Group K landed, Group L partial)

**Group K:** `47eafcf6` (SurrealDB 3.3.5, concurrent-write fixes, rewritten
ontology CAS test) and `74369f6f` (Presage `4b817406`, wa-rs on `homun-app`,
`libcrux-ml-kem` opt-level 3 in the root `Cargo.toml` profile) landed.
Lock updated with `cargo update -p`. Verified: `cargo check --workspace
--tests`; `db::repo` lib tests (50 pass). Skipped: `b3cd197a` (bumps toolchain
to Rust 1.99.1/Node 24.22; fork stays on 1.98.1 until CI can validate);
`47afabd2` (general Cargo refresh) still open. Upstream's `.cargo/config.toml`
(`47eafcf6`, `74369f6f`) belongs to Group O's dev-container work.

**Group L:** the `frona-text` crate itself is ported wholesale from upstream
(`prompt` module behind the `prompts` feature, `redaction` behind
`redaction`, README/LICENSE, publish metadata): `b6dff1e5` (crate part),
`559d2a2f`, `63904012`, `a0704eb3`, `0ce3ae28`. 144 tests pass with
`--all-features`. **Server migration (2026-11-15):** `agent::prompt::PromptLoader` is now a
re-export of `frona_text::prompt::PromptLoader`. The fork's read cache was
added upstream-side as an opt-in `with_file_cache()` (new unit test) and is
enabled where `AppState` builds the loader, so runtime behavior is unchanged;
`From<PromptError> for AppError` added. `core::template` is left in place (still
used by other callers; the loader no longer needs it). Verified:
`cargo check -p frona-server --tests`, frona-text tests (145), server
`agent::`/voice/task_control/skills/compactor lib tests. Remaining from L:
nothing. Upstream has since added 10 more commits (through `05332fd0`:
Sigma 4 memory graph, frontend dependency upgrades, tool-batch concurrency,
streaming-stall fix, sandbox grant resolution) — fold into the next audit.

### Status update — 2026-11-15 (`47afabd2` ported)

Ported the non-harness parts of `47afabd2`: sysinfo 0.40 (fallible
`System::new()` in `/api/system/info` and the sandbox resource monitor),
jsonschema 0.61 (server, model-catalog), similar 3 (browser), and a full
`cargo update` (lock only; SurrealDB `=3.3.5` and the presage/wa-rs git pins
held by their manifests). Harness/Bedrock manifest hunks skipped (no harness
crate in the fork). Verified: `cargo check --workspace --tests`, `cargo fmt
--check`; targeted lib tests (sandbox, core::config, db::repo, api::: 217) pass.

### Audit update — 2026-11-18 (upstream through `05332fd0`)

Eleven upstream commits after `e9095623`. Ported (Group P, small fixes):
`a4841cea` (dispatcher releases the session read guard before cleanup, fixing
a streaming stall; test kept, harness-based neighbor test dropped),
`2f3c822e` (unconditional Cedar connect forbid overrides permits; unit and
e2e tests), `4d9dad5d` (memory graph on Sigma 4), `e88cb403` (frontend
dependency upgrades incl. lexical 0.53 / assistant-ui 0.15.36 — this lifts the
earlier lexical hold; lock taken from upstream and pruned of
`sparql-formatter`, which the fork doesn't use; trigger-adapter serialization
change ported with it). Verified: web tsc/eslint clean, vitest 1014 pass;
`policy::sandbox` + `chat::broadcast` lib tests, `policy_sandbox_e2e` (19).

Not ported: `f7774c1e`, `2fc32f41`, `576be457` (sandbox/harness extraction,
bounded tool-batch concurrency — Group M territory; `f7774c1e` is another new
crate-extraction, 60 files), `1e230ba9`, `c27d6fc7`, `05332fd0`, `2428d4e9`
(release automation, container pins, crate docs — Group O).
