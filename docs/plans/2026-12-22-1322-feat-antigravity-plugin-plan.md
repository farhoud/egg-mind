---
title: Egg Mind Antigravity Plugin - Plan
type: feat
date: 2026-12-22
topic: antigravity-plugin
artifact_contract: ce-unified-plan/v1
product_contract_source: ce-brainstorm
execution: code
---

# Egg Mind Antigravity Plugin - Plan

## Goal Capsule

- **Objective:** Enable developers and data scientists to run Egg Mind swarms natively in Antigravity with full Pi feature parity across coordinator, Explorer, Critic, and Pi Builder roles, preserving earned trust, `critic != author`, compact state recovery, and zero-token lease cleanup.
- **Means:** Extract the 13 `egg_*` tool handlers and `applySettleEvent` from `extensions/pi/index.mjs` into shared host-agnostic `lib/` modules (KTD1), build a zero-dependency stdio MCP server exposing all 13 tools (KTD2), add Antigravity lifecycle hooks (`SessionStart`, `PreInvocation`, `Stop`) for compact state-card injection and durable cursor-based `.agents/subzero/settles.jsonl` reconciliation (KTD3, KTD4), and package the standalone Antigravity plugin bundle (KTD5).
- **Product authority:** This plan owns the `egg-mind` Antigravity plugin, MCP server, shared tool/settle extraction, role skills, and settle-log consumer in the `egg-mind` repository. Subzero's Antigravity parent plugin and `antigravity` child driver are separate plans (already implemented in `subzero`) and are not active scope here.
- **Execution profile:** Single PR in the `egg-mind` repository (Standard/Deep implementation plan, 5 dependency-ordered units).
- **Stop conditions:** Stop and ask the user if extracting `lib/tools.mjs` or `lib/settle.mjs` breaks any existing Pi extension test suite in `extensions/pi/test.mjs` or requires changing the Rust `egg_mind` CLI protocol.
- **Who finishes and ships:** Implementer (`ce-work` or human) executes U1–U5, passes the Verification Contract, and ships the PR.
- **Open blockers:** None.

---

## Product Contract

*Product Contract preservation: Product Contract unchanged.*

### Summary

Package Egg Mind as a standalone Antigravity plugin with one stdio MCP server exposing all 13 `egg_*` tools (including full Plane-8 DS/ML support, sidecars, Oracle Feasibility Gate, and rejection spill), all 5 role skills (including `/egg seed`), and Antigravity lifecycle hooks (`SessionStart`, `PreInvocation`, `Stop`). The plugin stays fully functional standalone and optionally consumes Subzero's generic turn-settled JSONL log to perform zero-token `ReleaseWorker` and smart `cap_on_fail` cleanup.

### Problem Frame

Egg Mind's Rust `egg_mind` engine is already host-agnostic, and its shared JavaScript modules (`extensions/pi/lib/{dsl,state,runner,prompts}.mjs`) have zero Pi SDK imports. However, the 13 `egg_*` tools, `/egg` workflow ergonomics, compaction state-card injection, and zero-token `subzero:turn-settled` listener currently live only in the Pi extension (`extensions/pi/index.mjs`). Without a first-class Antigravity plugin exposing the same tool surface and sidecar invariants, Antigravity agents cannot participate in Egg Mind swarms at parity with Pi builders.

### Key Decisions

- **Full feature parity with Pi in the first milestone** (session-settled: user-directed — chosen over a minimal Build-to-Spec-only loop first: delivers all 13 `egg_*` tools, `/egg seed`, compaction state cards, auto `cap_on_fail`, and Plane-8 DS/ML together). Governs R2, R3, R4.
- **Two separate plugins — standalone `egg-mind` plugin** (session-settled: user-directed — chosen over combining Egg Mind and Subzero into a single plugin: mirrors the existing Pi split and allows Egg Mind to run standalone). Governs R1, R8.
- **Single Egg Mind MCP server + lifecycle hooks + role skills (Approach A)** (session-settled: user-directed — chosen over 3 role-scoped MCP server instances and CLI-wrapper-only skills: reuses the existing engine and sidecar logic directly with full parity and minimal carrying cost). Governs R1, R2, R5, R6.
- **One-way settle-log reconciliation instead of in-process event coupling** (session-settled: user-directed — chosen over a Subzero webhook callback and coordinator-driven manual cleanup: preserves zero-token cleanup while keeping Subzero completely Egg Mind-agnostic). Governs R7, R8, R9.

<!-- ce-section: work-relationships -->
### How This Work Fits Together

This plan covers the `egg-mind` Antigravity plugin in the `egg-mind` repository only. The broader split-host setup is currently understood as three separately planned pieces:

- `egg-mind` — Antigravity Plugin (this plan): Exposes all 13 `egg_*` tools, role skills, state-card hooks, and optional settle-log reconciliation for Antigravity.
- `subzero` — Antigravity Parent Plugin (`subzero/docs/plans/2026-12-22-1322-feat-antigravity-parent-plugin-plan.md`): Implemented; supplies `.agents/subzero/settles.jsonl` that this plan optionally reconciles.
- `subzero` — Antigravity Child Driver (`subzero/docs/plans/2026-12-22-1322-feat-antigravity-child-driver-plan.md`): Implemented; supplies `SUBZERO_AGENT_NAME`, `SUBZERO_TASK_ID`, and `SUBZERO_PROJECT_ROOT` to Antigravity Explorer and Critic workers, matching Pi builders.

### Actors

- A1. **Developer / Data Scientist (Operator)** — Installs the Egg Mind Antigravity plugin, runs the seed workflow, and monitors swarms.
- A2. **Antigravity Main Session (Coordinator)** — Plans DAGs/bakeoffs, manages leases/cycles, delegates builds to Pi and reviews/exploration to Antigravity via Subzero.
- A3. **Explorer / Critic Workers** — Spawned via Subzero on `host: antigravity` with `SUBZERO_*` identity, calling Egg Mind MCP tools to submit reports or verify artifacts.
- A4. **Pi Builder Workers** — Spawned via Subzero on `host: pi` in isolated git worktrees, sharing the same `.egg-memory/state.jsonl` blackboard.

### Requirements

**Plugin packaging & tool parity**
- R1. Egg Mind packages a self-contained Antigravity plugin containing its plugin manifest, stdio MCP configuration, lifecycle `hooks.json`, rules, and all 5 role skills (`egg-mind-seed`, `egg-mind-coordinator`, `egg-mind-explorer`, `egg-mind-builder`, `egg-mind-critic`).
- R2. The single Egg Mind MCP server exposes all 13 `egg_*` tools (`egg_init`, `egg_plan_workflow`, `egg_add_contender`, `egg_plan`, `egg_submit`, `egg_verify`, `egg_observe`, `egg_lease`, `egg_close`, `egg_next_step`, `egg_decompose`, `egg_interfaces`, `egg_inspect`) with full behavioral parity with Pi.
- R3. The MCP server reuses the existing host-agnostic `egg_mind` Rust binary and shared `lib/` modules (`dsl`, `state`, `runner`, `prompts`) so sidecars (`handles.json`, `leases.json`, `harnesses.json`, `interfaces.json`, `failures.json`, `rejections/`), atomic `append-batch`, Oracle Feasibility Gate, and Plane-8 DS/ML semantics stay identical between Pi and Antigravity.
- R4. Role skills and plugin instructions support the full seed-to-start workflow (including Build-to-Spec and Bakeoff/DS-ML discovery) cleanly in Antigravity without relying on Pi-only slash-command APIs.

**State recovery & role invariants**
- R5. Lifecycle hooks (`SessionStart`, `PreInvocation`, `Stop`) remain strictly silent when `.egg-memory/state.jsonl` is absent, and when initialized inject the compact `<= 1,500`-char working-memory state card (frontier, lease handles, proven interfaces, tool cheat sheet, and role guardrails).
- R6. Identity resolution honors `SUBZERO_AGENT_NAME`, `SUBZERO_TASK_ID`, and `SUBZERO_PROJECT_ROOT` whenever present so `critic != author` enforcement and shared blackboard routing stay tamper-proof for both Pi builders and Subzero-spawned Antigravity workers.

**Optional zero-token settle-log reconciliation**
- R7. The plugin reconciles Subzero's generic persistent turn-settled JSONL log (when present) at zero model tokens during lifecycle hooks (`PreInvocation`, `Stop`, `SessionStart`), advancing a durable cursor so each settled turn is processed exactly once.
- R8. If Subzero or its settle log is absent, reconciliation is a silent no-op and all Egg Mind tools continue working standalone.
- R9. Reconciliation matches existing Pi `subzero:turn-settled` semantics: records telemetry to `.egg-memory/settles.jsonl`, appends `ReleaseWorker`, ignores transient failure kinds (`timeout`, `idle_timeout`, `cancelled`, `aborted`), increments `failures.json` on hard/runaway failures, and appends `CapBranch` atomically when `cap_on_fail` threshold is reached.

### Key Flows

- F1. **Seed and coordinate a split-host swarm**
  - **Trigger:** Operator starts a task using `egg-mind-seed` in Antigravity.
  - **Actors:** A1, A2, A3, A4
  - **Steps:** Coordinator initializes `.egg-memory/` via `egg_init`, plans DAG/bakeoff and leases via `egg_plan_workflow`/`egg_lease`, delegates coding leaves to Pi builders via Subzero, delegates exploration/critique to Antigravity workers via Subzero, and reads `egg_next_step`/`egg_interfaces` to integrate proven leaves.
  - **Outcome:** Proven artifacts satisfy `critic != author` across Pi and Antigravity workers using one shared blackboard.
  - **Covered by:** R1, R2, R3, R4, R5, R6

- F2. **Zero-token lease cleanup after a Pi builder settles**
  - **Trigger:** A Pi builder turn ends and Subzero appends a settle record to `.agents/subzero/`.
  - **Actors:** A2, A4
  - **Steps:** On the next Antigravity hook boundary (`PreInvocation` or `Stop`), the Egg Mind hook reads unseen records past its cursor, appends `ReleaseWorker` (and `CapBranch` when `cap_on_fail` triggers), updates sidecars only after `egg_mind` exits cleanly, and advances the cursor.
  - **Outcome:** Dead worker leases are released and failing branches are capped without spending coordinator LLM tokens.
  - **Covered by:** R7, R8, R9

### Acceptance Examples

- AE1. **Covers R2, R3.** Given an initialized `.egg-memory/state.jsonl`, when a Pi builder calls `egg_submit` and an Antigravity critic calls `egg_verify(pass_both)` via MCP, then the artifact upgrades to Tier 2 (`Proven`) and both see the same updated `egg_interfaces` map.
- AE2. **Covers R6.** Given `SUBZERO_AGENT_NAME=builder` is set on a worker calling `egg_verify(pass_critic)` on its own artifact, then Egg Mind rejects the self-verification even if the caller passes a different `actor` string.
- AE3. **Covers R5.** Given a workspace without `.egg-memory/state.jsonl`, when Antigravity fires `SessionStart` or `PreInvocation`, then Egg Mind hooks emit zero prompt injection.
- AE4. **Covers R7, R9.** Given `.agents/subzero/` records two consecutive non-transient failures for a worker with `cap_on_fail: "true"`, when the next hook reconciles the log, then `ReleaseWorker` and `CapBranch` are appended atomically and re-running the hook does not double-process those lines.
- AE5. **Covers R8.** Given a workspace without `.agents/subzero/`, when Antigravity runs Egg Mind hooks and tools, then zero errors or warnings occur.

### Scope Boundaries

- **Deferred for later:** Native Antigravity interactive UI panels for Egg Mind snapshots, Antigravity Marketplace publishing, and replacing Pi's existing `extensions/pi/index.mjs` extension (both share `lib/` and coexist).
- **Outside this plan's identity:** Subzero's Antigravity parent plugin or settle-log writer (separate plan), Subzero's `antigravity` child driver (separate plan), and changes to the core `egglog` kernel algebra.
- **Considered and not built:** Adding `@modelcontextprotocol/sdk` as an npm dependency — `egg-mind` currently has zero npm runtime dependencies, and a lightweight JSON-RPC 2.0 stdio MCP server (`initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`) fits in ~120 lines of Node ESM with zero `npm install` step required in `dist-antigravity-plugin/`.

---

## Planning Contract

### Key Technical Decisions

- KTD1. **Extract the 13 `egg_*` tool definitions/handlers and `applySettleEvent` into `extensions/pi/lib/tools.mjs` and `extensions/pi/lib/settle.mjs`** (session-settled: user-approved — chosen over duplicating ~2,200 lines of tool/settle logic into Antigravity: guarantees zero behavioral drift between Pi builders and Antigravity roles while keeping all 11 existing Pi test suites passing). Governs R2, R3, R9.
- KTD2. **Implement a zero-dependency JSON-RPC 2.0 stdio MCP server in `extensions/antigravity/mcp-server.mjs`** — speaks MCP protocol (`initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`), registers all 13 tools from `createEggTools()`, resolves project root strictly in precedence order `SUBZERO_PROJECT_ROOT` (tamper-proof child routing) -> per-call `params.project_root` (stripped before forwarding) -> `EGG_PROJECT_ROOT` -> `process.cwd()`, and maps `ok()`/`fail()` results directly to MCP `CallToolResult` (`content: [{ type: 'text', text }]`, `isError`). Governs R2, R3, R6.
- KTD3. **Implement durable cursor-based `.agents/subzero/settles.jsonl` reconciliation in `extensions/pi/lib/settle.mjs` (`reconcileSubzeroSettles`)** — keeps `applySettleEvent(root, event)` throwing on error so `reconcileSubzeroSettles` advances `.egg-memory/subzero-settles.cursor.json` (`{ offset, size }`; resets to `0` on truncation) only after each line succeeds, while `extensions/pi/index.mjs` keeps its `.catch(...)` logger and `pi._flushEggSettles` chain. Silently no-ops when `.agents/subzero/settles.jsonl` or `.egg-memory/state.jsonl` is absent or when `SUBZERO_TASK_ID` is set. Governs R7, R8, R9.
- KTD4. **Implement Antigravity lifecycle hooks in `extensions/antigravity/hook.mjs` adhering strictly to Antigravity's camelCase protojson contract** — reads stdin JSON (`hookEventName`, `cwd`, `workspacePaths`, `invocationNum`), resolves root from `SUBZERO_PROJECT_ROOT` -> `cwd` -> `workspacePaths[0]` -> `process.cwd()`, runs `reconcileSubzeroSettles(root)` on `SessionStart`, `PreInvocation`, and `Stop` (parent only, `!trustedChildTaskId()`), and returns `{}` when `.egg-memory/state.jsonl` is absent or when `invocationNum > 0`. On `SessionStart` or `PreInvocation` (`invocationNum === 0`) with an initialized `.egg-memory/state.jsonl`, emits `{"injectSteps":[{"systemMessage":{"systemMessage":"..."}}]}` carrying `buildCompactionStateCard(root, reason)` alone for the parent coordinator (already `<= 1,500` chars with role guardrails) or `buildRoleInvariants(detectEggRole())` alone for `SUBZERO_TASK_ID` child workers. Governs R5, R7, R8.
- KTD5. **Package the standalone Antigravity plugin into `dist-antigravity-plugin/` via `scripts/build-antigravity-plugin.mjs`** — mirrors `scripts/build-pi-package.mjs`, emitting native plugin root files (`plugin.json`, `package.json` with `{ "type": "module" }`, `mcp_config.json`, `hooks.json` at plugin root running `./extensions/antigravity/hook.mjs` from the `hooks.json` directory per Antigravity's hook CWD contract, `rules/AGENTS.md`, `skills/egg-mind-*/SKILL.md`, `extensions/pi/lib/`, `extensions/antigravity/`, Rust crate + `scripts/ensure-bin.mjs` + prebuilt native `bin/egg_mind-<platform>-<arch>` when present). Governs R1, R4.

### High-Level Technical Design

```mermaid
flowchart TB
  subgraph AGY["Antigravity Host"]
    MAIN["Main Session / Subzero agy Child"]
    MCP["extensions/antigravity/mcp-server.mjs (13 egg_* tools)"]
    HOOK["extensions/antigravity/hook.mjs (SessionStart / PreInvocation / Stop)"]
  end

  subgraph PI["Pi Host"]
    PIEXT["extensions/pi/index.mjs"]
  end

  subgraph SHARED["Shared Zero-Dep Core (extensions/pi/lib/)"]
    TOOLS["lib/tools.mjs (13 egg_* tool schemas & handlers)"]
    SETTLE["lib/settle.mjs (applySettleEvent + reconcileSubzeroSettles)"]
    CORE["lib/{dsl,state,runner,prompts}.mjs"]
  end

  BIN["Rust egg_mind CLI -> .egg-memory/state.jsonl"]
  SUBLOG[".agents/subzero/settles.jsonl (optional)"]

  MAIN -->|MCP stdio| MCP
  MAIN -->|hooks.json| HOOK
  MCP --> TOOLS
  PIEXT --> TOOLS
  PIEXT -->|pi.events| SETTLE
  HOOK -->|cursor read| SUBLOG
  HOOK --> SETTLE
  TOOLS --> CORE
  SETTLE --> CORE
  CORE --> BIN
```

**Expected Antigravity Plugin Output Structure (`dist-antigravity-plugin/`):**

```text
dist-antigravity-plugin/
├── plugin.json                     # Native Antigravity plugin manifest ("name": "egg-mind")
├── package.json                    # { "type": "module" } + scripts/ensure-bin.mjs
├── mcp_config.json                 # Stdio MCP server running node ./extensions/antigravity/mcp-server.mjs
├── hooks.json                      # SessionStart, PreInvocation, Stop -> node ./extensions/antigravity/hook.mjs
├── rules/
│   └── AGENTS.md                   # Egg Mind Antigravity rules (/egg workflow mapping, branch isolation, tool usage)
├── skills/
│   ├── egg-mind-seed/SKILL.md
│   ├── egg-mind-coordinator/SKILL.md
│   ├── egg-mind-explorer/SKILL.md
│   ├── egg-mind-builder/SKILL.md
│   └── egg-mind-critic/SKILL.md
├── extensions/
│   ├── pi/lib/                     # Shared dsl, state, runner, prompts, tools, settle
│   └── antigravity/
│       ├── mcp-server.mjs
│       └── hook.mjs
├── scripts/ensure-bin.mjs
├── bin/                            # Prebuilt native egg_mind-<platform>-<arch> (if compiled locally)
└── Cargo.toml, Cargo.lock, kernel/, src/  # Fallback source for `npm run build:bin`
```

### System-Wide Impact

- **Shared `extensions/pi/lib/` extraction:** Moving the 13 tool handlers and `applySettleEvent` out of `extensions/pi/index.mjs` reduces `index.mjs` to a thin Pi adapter while preserving every existing export and all 11 test suites in `extensions/pi/test.mjs` as well as `scripts/build-pi-package.mjs` (which already copies `extensions/pi/lib`).
- **Strict protojson hook output:** Antigravity's hook runner rejects unknown top-level keys on `stdout`; `extensions/antigravity/hook.mjs` must emit ONLY valid `SessionStart`/`PreInvocation`/`Stop` JSON (`{}` or `{ injectSteps: [{ systemMessage: { systemMessage: "..." } }] }`) and send any diagnostics strictly to `stderr` or `.egg-memory/settle-errors.log`.
- **Child worker isolation:** When Antigravity spawns Explorer/Critic children via Subzero (`SUBZERO_TASK_ID` set), `hook.mjs` skips settle-log reconciliation and coordinator compaction cards, while `mcp-server.mjs` honors `SUBZERO_AGENT_NAME` and `SUBZERO_PROJECT_ROOT` identically to Pi.

### Risks & Dependencies

- **Risk — Concurrent hook invocations reconciling `.agents/subzero/settles.jsonl`:** Rapid `PreInvocation` / `Stop` hooks could read the same byte offset simultaneously. Mitigated by using an atomic lock file (or exclusive lock / idempotent `ReleaseWorker` + atomic cursor write via temp+rename) in `reconcileSubzeroSettles`.
- **Risk — `egg_mind` binary resolution from installed plugin folder:** When `dist-antigravity-plugin/` is installed outside the repo, `resolveEggBin` in `extensions/pi/lib/runner.mjs` checks `EGG_MIND_BIN`, then `<pkgRoot>/bin/egg_mind-<platform>-<arch>`, then `target/release/egg_mind`. `build-antigravity-plugin.mjs` copies the built binary into `dist-antigravity-plugin/bin/` when available so it runs immediately without recompiling.
- **Dependency (optional at runtime):** `.agents/subzero/settles.jsonl` is produced by `subzero`'s Antigravity parent plugin; absent that file, `reconcileSubzeroSettles` is a silent no-op.

---

## Implementation Units

### U1. Extract `lib/settle.mjs` and `lib/tools.mjs` from `extensions/pi/index.mjs`

- **Goal:** Move `applySettleEvent` and all 13 `egg_*` tool schemas/handlers out of `extensions/pi/index.mjs` into shared, host-agnostic `extensions/pi/lib/settle.mjs` and `extensions/pi/lib/tools.mjs`, keeping `extensions/pi/index.mjs` as a thin Pi wrapper.
- **Requirements:** R2, R3, R6, R7, R8, R9 (KTD1, KTD3)
- **Dependencies:** None
- **Files:**
  - Create: `extensions/pi/lib/settle.mjs`, `extensions/pi/lib/tools.mjs`
  - Modify: `extensions/pi/index.mjs`
  - Test: Existing `extensions/pi/test.mjs` (11 suites — catches any behavioral regression in Pi tools, sidecars, Plane-8, Oracle Gate, compaction card, and `subzero:turn-settled` handling; misses MCP transport and cursor reconciliation, covered in U2/U3)
- **Approach:**
  1. Extract the settle-event processor (`applySettleEvent(root, event)`) into `extensions/pi/lib/settle.mjs` (throwing on failure so callers control error handling) — preserving exact audit logging to `.egg-memory/settles.jsonl`, `ReleaseWorker`, transient failure filtering (`timeout`, `idle_timeout`, `cancelled`, `aborted`), `failures.json` counting, atomic `CapBranch` on `cap_on_fail`, and post-`runEgg` sidecar updates.
  2. Add `reconcileSubzeroSettles(root)` to `extensions/pi/lib/settle.mjs` (KTD3): reads `.agents/subzero/settles.jsonl` past `.egg-memory/subzero-settles.cursor.json` byte offset, handles truncation/reset cleanly, processes each complete line via `applySettleEvent`, logs failures to `.egg-memory/settle-errors.log` without advancing past a failed line, and writes the updated cursor atomically.
  3. Extract `createEggTools({ getCwd, onInit })` into `extensions/pi/lib/tools.mjs`, returning all 13 `{ name, label, description, parameters, execute(params, ctx) }` tool specs resolving `resolveRoot(ctx, getCwd(ctx))` and invoking `onInit?.()` at the end of `egg_init` after `append-batch` succeeds, with zero Pi SDK coupling.
  4. Update `extensions/pi/index.mjs` to register each shared tool via `pi.registerTool({ ...tool, execute: (_id, args, _sig, _upd, ctx) => tool.execute(args, ctx) })`, pass `onInit` to preserve Pi's `pendingInitInvariants` logic, keep all 21 named re-exports + `pi._flushEggSettles`, and delegate `pi.events.on(SETTLE_CHANNEL, ...)` to `applySettleEvent` inside the existing `.catch(...)` logger chain.
- **Patterns to follow:** Existing ESM style and helpers in `extensions/pi/lib/{dsl,state,runner,prompts}.mjs`.
- **Test scenarios:**
  - Integration: All 11 suites in `EGG_MIND_BIN=./target/release/egg_mind node extensions/pi/test.mjs` pass unchanged after extraction.
  - Covers AE4, AE5: Unit tests for `reconcileSubzeroSettles` verify two consecutive non-transient failures with `cap_on_fail: "true"` append `ReleaseWorker` + `CapBranch` atomically, re-running does not double-process lines, truncated log resets cursor cleanly, and missing `.agents/subzero/settles.jsonl` is a silent no-op.
- **Verification:** `node extensions/pi/test.mjs` passes all 11 suites plus new settle-cursor tests.

### U2. Build zero-dependency stdio MCP server (`extensions/antigravity/mcp-server.mjs`)

- **Goal:** Expose all 13 `egg_*` tools over MCP stdio (JSON-RPC 2.0) backed directly by `createEggTools()` with full `SUBZERO_AGENT_NAME`, `SUBZERO_TASK_ID`, and `SUBZERO_PROJECT_ROOT` enforcement.
- **Requirements:** R2, R3, R6, F1, AE1, AE2 (KTD2)
- **Dependencies:** U1
- **Files:**
  - Create: `extensions/antigravity/mcp-server.mjs`, `extensions/antigravity/test.mjs` (catches MCP `initialize`, `tools/list` of all 13 tools, `tools/call` across Pi-builder + Antigravity-critic shared blackboard, and `SUBZERO_AGENT_NAME` anti-self-verification; misses Antigravity UI hook lifecycle, covered in U3/U4)
- **Approach:**
  1. Implement a clean JSON-RPC 2.0 stdio transport (line-delimited JSON with `StringDecoder('utf8')`) handling `initialize`, `notifications/initialized`, `ping`, `tools/list`, and `tools/call`.
  2. Expose each tool from `createEggTools({ getCwd: () => process.env.EGG_PROJECT_ROOT || process.cwd() })` with `inputSchema: tool.parameters`.
  3. In `tools/call`, extract and strip any optional `params.project_root`, pass `{ cwd: params.project_root }` as `ctx` into `tool.execute(cleanParams, ctx)` (where `resolveRoot(ctx, fallback)` guarantees `SUBZERO_PROJECT_ROOT` always takes precedence over `params.project_root`), and map `{ content, details, isError }` to MCP `CallToolResult`.
  4. Catch unexpected errors cleanly without crashing the stdio server.
- **Patterns to follow:** Standard MCP stdio JSON-RPC 2.0 protocol (`2024-11-05` / `2025-03-26`).
- **Test scenarios:**
  - Happy path: Spawning `extensions/antigravity/mcp-server.mjs` over stdio answers `initialize` and `tools/list` with all 13 exact `egg_*` tool names and JSON schemas.
  - Covers AE1: Initializing `.egg-memory/`, submitting an artifact with `SUBZERO_AGENT_NAME=builder`, and calling `egg_verify(pass_both)` via MCP with `SUBZERO_AGENT_NAME=critic` upgrades the artifact to Tier 2 (`Proven`) and updates `egg_interfaces`.
  - Covers AE2: Calling `egg_verify(pass_critic)` via MCP with `SUBZERO_AGENT_NAME=builder` on builder's own artifact is rejected even when `actor: "critic"` is passed in args.
- **Verification:** `EGG_MIND_BIN=./target/release/egg_mind node extensions/antigravity/test.mjs` passes all MCP server tests.

### U3. Implement Antigravity lifecycle hooks (`extensions/antigravity/hook.mjs`)

- **Goal:** Provide `SessionStart`, `PreInvocation`, and `Stop` hook execution that reconciles `.agents/subzero/settles.jsonl` at zero tokens and injects the compact `<= 1,500`-char working-memory state card + role invariants only when `.egg-memory/state.jsonl` exists.
- **Requirements:** R5, R7, R8, R9, F2, AE3, AE4, AE5 (KTD3, KTD4)
- **Dependencies:** U1
- **Files:**
  - Create: `extensions/antigravity/hook.mjs`
  - Modify: `extensions/antigravity/test.mjs` (add hook stdin/stdout protojson contract tests)
- **Approach:**
  1. Read stdin JSON (`hookEventName`, `cwd`, `workspacePaths`, `invocationNum`) and resolve project root from `SUBZERO_PROJECT_ROOT` -> `cwd` -> `workspacePaths[0]` -> `process.cwd()`.
  2. When `!hasState(root)`: emit `{}` and exit 0 immediately (strictly silent on uninitialized repos).
  3. When `!trustedChildTaskId()` (parent coordinator only): run `await reconcileSubzeroSettles(root)` on `SessionStart`, `PreInvocation`, and `Stop`, catching any error into `.egg-memory/settle-errors.log` so hooks never break the turn.
  4. For `SessionStart`, or `PreInvocation` with `invocationNum === 0` (debounced to turn start, not every tool round): if `!trustedChildTaskId()`, emit `{"injectSteps":[{"systemMessage":{"systemMessage":card}}]}` carrying `buildCompactionStateCard(root, reason)` alone (already `<= 1,500` chars with coordinator guardrails); if `trustedChildTaskId()` is set, emit `buildRoleInvariants(detectEggRole())` alone (skipping the coordinator state card). For `Stop` or `invocationNum > 0`, emit `{}`.
- **Patterns to follow:** Antigravity `hooks.md` strict camelCase protojson schema (`injectSteps` -> `systemMessage.systemMessage`).
- **Test scenarios:**
  - Covers AE3: Running `hook.mjs` on a workspace without `.egg-memory/state.jsonl` outputs `{}` for `SessionStart`, `PreInvocation`, and `Stop`.
  - Happy path: On an initialized workspace, `SessionStart` and `PreInvocation` (`invocationNum: 0`) emit valid `{ injectSteps: [{ systemMessage: { systemMessage: ... } }] }` containing the compact frontier under budget; `PreInvocation` (`invocationNum: 2`) emits `{}`.
  - Covers AE4, AE5: Running `PreInvocation` or `Stop` with `.agents/subzero/settles.jsonl` reconciles unseen lines once (updating `state.jsonl`, `leases.json`, `failures.json`, and cursor) and silently no-ops when `.agents/subzero/` is absent.
- **Verification:** Hook contract tests in `extensions/antigravity/test.mjs` pass.

### U4. Package standalone Antigravity plugin (`dist-antigravity-plugin/`) & rules

- **Goal:** Create Antigravity plugin rules (`antigravity-plugin/rules/AGENTS.md`) and build script (`scripts/build-antigravity-plugin.mjs`) bundling `plugin.json`, `mcp_config.json`, `hooks.json`, all 5 role skills, shared `lib/`, `extensions/antigravity/`, and the native `egg_mind` binary.
- **Requirements:** R1, R4, F1 (KTD5)
- **Dependencies:** U2, U3
- **Files:**
  - Create: `antigravity-plugin/rules/AGENTS.md`, `scripts/build-antigravity-plugin.mjs`
  - Modify: `package.json` (add `test:antigravity` and `release:antigravity:build` scripts), `.gitignore` (ignore `/dist-antigravity-plugin/`)
  - Test: `extensions/antigravity/test.mjs` (add bundle layout + external-cwd stdio smoke check against `dist-antigravity-plugin/`)
- **Execution note:** This unit is packaging/config; verify the built `dist-antigravity-plugin/` bundle with an out-of-repo stdio `tools/list` and `hooks.json` smoke check.
- **Approach:**
  1. Write `antigravity-plugin/rules/AGENTS.md` mapping `/egg` workflows (`egg-mind-seed`, `egg-mind-coordinator`, `egg_next_step`, `egg_inspect`) cleanly for Antigravity + Subzero split-host swarms (`explorer`/`critic` on `host: antigravity`, `builder` on `host: pi`).
  2. Write `scripts/build-antigravity-plugin.mjs` mirroring `scripts/build-pi-package.mjs`: emit `plugin.json`, `package.json` (`type: "module"` + `postinstall`/`build:bin`), `mcp_config.json`, root-level `hooks.json` (`SessionStart`, `PreInvocation`, `Stop`), `rules/AGENTS.md`, all 5 `skills/egg-mind-*/`, `extensions/pi/lib/`, `extensions/antigravity/`, Rust crate + `scripts/ensure-bin.mjs`, and copy the compiled native `egg_mind` binary into `bin/` if present.
  3. Add `test:antigravity` and `release:antigravity:build` to root `package.json`.
- **Patterns to follow:** `scripts/build-pi-package.mjs` and Antigravity native plugin layout (`plugin.json`, `mcp_config.json`, `hooks.json` at plugin root, `rules/AGENTS.md`, `skills/<name>/SKILL.md`).
- **Test scenarios:**
  - Happy path: `npm run release:antigravity:build` produces `dist-antigravity-plugin/` with valid `plugin.json`, `package.json`, `mcp_config.json`, `hooks.json`, `rules/AGENTS.md`, and all 5 `skills/egg-mind-*/SKILL.md`.
  - Integration: Spawning the `mcp_config.json` command from a temp directory outside the repo root responds to `initialize` and `tools/list` with all 13 `egg_*` tools.
- **Verification:** `npm run release:antigravity:build && npm run test:antigravity` passes cleanly.

### U5. End-to-end cross-host verification (Pi + Antigravity + Rust tests)

- **Goal:** Run the full Rust engine test suite, all 11 Pi extension suites, and all Antigravity MCP/hook/bundle tests to confirm zero regressions across both hosts.
- **Requirements:** R1–R9, AE1–AE5
- **Dependencies:** U1–U4
- **Files:**
  - Test: `cargo test --release --offline`, `npm run test:pi`, `npm run test:antigravity`
- **Approach:**
  1. Run `cargo test --release --offline` (if release binary needs build, `cargo build --release --offline --bin egg_mind` first).
  2. Run `EGG_MIND_BIN=./target/release/egg_mind npm run test:pi` (all 11 Pi suites).
  3. Run `npm run release:antigravity:build && EGG_MIND_BIN=./target/release/egg_mind npm run test:antigravity`.
- **Patterns to follow:** `README.md` Quickstart test commands.
- **Test scenarios:**
  - Regression: All 11 Pi suites in `extensions/pi/test.mjs` pass with zero regressions after extracting `lib/tools.mjs` and `lib/settle.mjs`.
  - Integration: Antigravity MCP + hook + bundle smoke tests pass cleanly.
- **Verification:** All three verification commands exit 0.

---

## Verification Contract

| Check | Command | Covers | Done Signal |
|---|---|---|---|
| Rust binary & engine tests | `cargo build --release --offline --bin egg_mind && cargo test --release --offline` | U1–U5 | Release binary builds and all Rust engine tests pass |
| Pi extension regression suite | `EGG_MIND_BIN=./target/release/egg_mind npm run test:pi` | U1, R2, R3, R9 | All 11 existing Pi suites pass |
| Antigravity plugin build | `npm run release:antigravity:build` | U4, R1, R4 | `dist-antigravity-plugin/` builds cleanly with valid manifests & skills |
| Antigravity MCP, hook & bundle suite | `EGG_MIND_BIN=./target/release/egg_mind npm run test:antigravity` | U2–U4, AE1–AE5 | All MCP 13-tool, anti-self-verify, hook protojson, and settle-cursor tests pass |

---

## Definition of Done

- All 5 implementation units (U1–U5) are complete and verified.
- `extensions/pi/lib/tools.mjs` and `extensions/pi/lib/settle.mjs` serve both Pi (`extensions/pi/index.mjs`) and Antigravity (`extensions/antigravity/{mcp-server,hook}.mjs`) with zero Pi SDK imports in `lib/`.
- All 13 `egg_*` tools are exposed over zero-dependency MCP stdio with full Plane-8, Oracle Feasibility Gate, sidecar, and `SUBZERO_AGENT_NAME` parity.
- `hooks.json` sits at the plugin root (`dist-antigravity-plugin/hooks.json`), emits strict camelCase protojson, stays silent on uninitialized workspaces, and reconciles `.agents/subzero/settles.jsonl` once per line via a durable cursor.
- All Verification Contract checks pass and any temporary/dead-end code is removed before commit.

---

## Sources / Research

- `extensions/pi/index.mjs:102,336-421` — existing `subzero:turn-settled` listener implementing `.egg-memory/settles.jsonl` audit, `ReleaseWorker`, transient failure filtering, `failures.json`, and atomic `CapBranch`.
- `extensions/pi/index.mjs:428,556,770,1073,1247,1604,1898,2156,2236,2290,2310,2500,2541` — all 13 `egg_*` tools to extract into `extensions/pi/lib/tools.mjs`.
- `extensions/pi/lib/{dsl,state,runner,prompts}.mjs` — verified zero Pi SDK imports.
- `scripts/build-pi-package.mjs` & `package.json` — zero-dependency ESM packaging and `scripts/ensure-bin.mjs` binary resolution.
- Antigravity `agy-customizations` docs (`docs/plugins.md`, `docs/hooks.md`, `docs/mcp_servers.md`) — verified root-level `hooks.json` requirement and strict camelCase protojson `injectSteps` -> `systemMessage.systemMessage` contract.
- Companion plans: `subzero/docs/plans/2026-12-22-1322-feat-antigravity-parent-plugin-plan.md` (implemented, `8a4ffe9`) and `subzero/docs/plans/2026-12-22-1322-feat-antigravity-child-driver-plan.md` (implemented, `bfbf502`).
