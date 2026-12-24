# Loopy architecture

Loopy separates algebraic state inference, Pi tool hooks, and multi-worktree execution into three layers.

> **Naming note:** Loopy was previously named Egg Mind. Internal file, binary, tool, and state-directory names (`egg_mind`, `egg_*`, `kernel/egg_mind.egg`, `.egg-memory/`) keep their original identifiers.

```mermaid
flowchart TB
    subgraph L3["Layer 3: Multi-Agent Swarm Topology (Subzero / Worktrees)"]
        Coord["Coordinator Agent (Main Repo)"]
        W1["Explorer / Builder Worktree 1 (SUBZERO_AGENT_NAME)"]
        W2["Builder / Critic Worktree 2 (SUBZERO_AGENT_NAME)"]
    end

    subgraph L2["Layer 2: Modular Pi Extension (extensions/pi/)"]
        Idx["index.mjs (13 Tools, /egg, Compaction & Settle Hooks)"]
        DSL["lib/dsl.mjs (Term/Type/Goal Parsing & Staged Validation)"]
        State["lib/state.mjs (Sidecars: handles, leases, interfaces, harnesses, failures)"]
        Run["lib/runner.mjs (egg_mind Binary Runner & Atomic Batching)"]
        Idx --> DSL
        Idx --> State
        Idx --> Run
    end

    subgraph L1["Layer 1: Rust + egglog 3.0.0 Engine (src/ + kernel/)"]
        CLI["src/bin/egg_mind.rs (CLI)"]
        Eng["src/engine.rs (EggMind, EggEvent, EggSnapshot, tick, CostModel, render_compact)"]
        Base["src/base.rs & src/types.rs (Shared Event/State Schema & DSL)"]
        K["kernel/egg_mind.egg (Unified Planes 1-8 + 7b + 6c Kernel)"]
        Store["OS-Locked .egg-memory/state.jsonl (+ state.jsonl.lock)"]
        CLI --> Eng
        Eng --> Base
        Eng --> K
        Eng --> Store
    end

    Coord --> Idx
    W1 -->|"SUBZERO_PROJECT_ROOT"| Idx
    W2 -->|"SUBZERO_PROJECT_ROOT"| Idx
    Run --> CLI
```

---

## Layer 1: Rust + `egglog 3.0.0` Engine

The engine compiles an append-only event log into an in-memory `egglog 3.0.0` e-graph on every `tick()` (typically completing in single-digit milliseconds) and extracts a canonical, Galois-sound snapshot.

### File Responsibilities

- **[`kernel/egg_mind.egg`](../kernel/egg_mind.egg):** Unified `egglog` kernel spanning Planes 1–8, Plane 7b Cycle Reachability and Inactive Detection (`plan_reach`, `inactive`), and Plane 6c Galois Hazards (`hazards`). Implements earned trust (`0`/`1`/`2`), facet-scoped taint and staleness, functorial `:no-merge` typing, bounded refinement rewrites, interval epistemics, partial evaluation, HTN and `OpenBestOf` goal combinators, canonical leasing, static choreography and slot checks (`proto`, `proto_strat`), patch hunk commutation and sheaf gluing (`patch_sheaf`, `merge_strat`), conservative `(max, min)` K-semiring (`semiring`), compositional liquid interval SLAs (`liquid`), algebraic divide-and-conquer (`decompose`, `dc_frontier`), Plane-8 replicate envelopes and metric-role guards, draft-inclusive `perf-sla-failed`, and the 6-bit `session-hazards` bitmask.
- **[`src/types.rs`](../src/types.rs) & [`src/base.rs`](../src/base.rs):** Shared domain enums (`CheckKind`, `Dir`, `Pred`, `RootStatus`), `TyExpr`, `TermExpr`, the Term DSL parser (`src/types.rs`), and the shared event/state schema & core goal/artifact structures (`src/base.rs`) — with zero redundant v4 runner.
- **[`src/engine.rs`](../src/engine.rs):** Primary engine (`EggMind`, `EggEvent`, `EggSnapshot`, `InterfaceCard`), OS-locked atomic JSONL persistence, zero-string-escaping typed interning, stratified fixed-point orchestration against `kernel/egg_mind.egg`, `DecomposedAwareCostModel`, and budgeted `render_compact(max_chars)`.
- **[`src/bin/egg_mind.rs`](../src/bin/egg_mind.rs):** Thin CLI entrypoint exposing all commands (`init`, `define-spec`, `decompose-spec`, `watch`, `set-sla`, `append`, `append-batch`, `next-step`, `interfaces`, `tick`, `schema`, `help`).

### Core Engine Mechanisms

1. **OS-Locked Append-Only Event Store (`state.jsonl` + `state.jsonl.lock`):**
   - Readers (`load_jsonl`) acquire a shared lock (`lock_shared`); writers (`append_batch_jsonl`) acquire an exclusive lock (`lock`) once per batch.
   - Every event in a batch is replayed and validated in memory (checking undefined specs, decomposition cycles, invalid hunks, unknown artifacts, confidence bounds, and `lo <= hi`) **before a single byte is appended**. If any event fails validation, the entire batch aborts with zero partial writes.
2. **Zero-String-Escaping Typed Interning:**
   - Events are never interpolated into s-expression strings. Phase 0 inserts every sort value and relation tuple directly through `egglog`'s Rust `FullState` API (`fs.add(...)` / `fs.set(...)`), eliminating injection/quoting bugs and parsing overhead.
3. **Stratified Fixed-Point Execution:**
   - Negation-as-failure (e.g., `valid-artifact`, `not-stale`, `slot-unbound`, `patch-merge-clean`, `sheaf-glued`, `artifact-unverified`, `goal-unleased`, `term-is-atomic`, `term-no-pending-verify`, `inactive-goal`) is computed explicitly in Rust between monotonic `egglog` saturation phases (Phases 0 -> 1 -> 2 -> 3 -> 3b -> 4/5 -> 5b -> 5c -> 6).
4. **`DecomposedAwareCostModel`:**
   - Standard tree-additive extraction would pick `(Spec (Atom "contender"))` (cost 10) over `(Compose (Proven "leaf_a") (Spec (Atom "leaf_b")))` (cost `2 + 3 + 1010`), hiding partial progress. `DecomposedAwareCostModel` penalizes `Spec` nodes inside `term-is-composite` e-classes with cost `1_000_000`, ensuring extracted plans always reflect real leaf progress.
5. **Budgeted `render_compact(1500)`:**
   - Fixed per-section budgets guarantee Priority 1 hard blockers (`proto_errors`, `patch/sheaf`, `sla_infeasible`/`type_errors`/`sig_mismatches`, `blocked_choices`, `contradictions`) render first, followed by Priority 2 `## Active Frontier` (`revise` hard-capped to max 2 items, `<= 120` chars/feedback, `<= 220` chars total), followed by Priority 3 (`## SLAs`, `## Proven Interfaces`, `## Watched Provenance`).
   - `egg_mind next-step` debug-asserts `(rendered_mask & snap.session_hazards) == snap.session_hazards` on every invocation.

---

## Layer 2: Modular Pi Extension (`extensions/pi/`)

The Pi extension bridges LLM tool calls and lifecycle hooks to the Rust `egg_mind` binary while maintaining lightweight JSON sidecars inside `<project_root>/.egg-memory/`.

### Module Structure

- **[`extensions/pi/index.mjs`](../extensions/pi/index.mjs):** Registers the 13 `egg_*` tools, the `/egg` slash command, and the Pi lifecycle hooks (`session_start`, `session_compact`, `context`, `before_agent_start`, and `subzero:turn-settled`).
- **[`extensions/pi/lib/dsl.mjs`](../extensions/pi/lib/dsl.mjs):** Parses Term DSL (`spec:a`, `compose(...)`, `and(...)`, `app(...)`), Type schemas (`Unit` / `Schema`), SLA predicates, and flat workflow/contender specs; validates `stages` + `shared_deps` type chaining before invoking Rust.
- **[`extensions/pi/lib/state.mjs`](../extensions/pi/lib/state.mjs):** Manages `.egg-memory/` sidecars, active-cycle handle pruning, non-starving `nextStepWithHandles(1500)` budget splitting, Proven Interface Map formatting, leaf size advisories, and post-compaction state card assembly.
- **[`extensions/pi/lib/runner.mjs`](../extensions/pi/lib/runner.mjs):** Resolves the `egg_mind` binary (`EGG_MIND_BIN` -> packaged platform bin -> extension bin -> workspace release target) and runs CLI commands with a 60s timeout guard and structured error propagation.
- **[`extensions/pi/lib/prompts.mjs`](../extensions/pi/lib/prompts.mjs):** Builds cache-stable role-specific invariant blocks (`coordinator`, `explorer`, `builder`, `critic`).

### Sidecar Files in `.egg-memory/`

| File | Purpose | Lifecycle / Hygiene |
|---|---|---|
| `state.jsonl` (+ `.lock`) | **Source of truth:** append-only OS-locked event log | Never edited in place; reset only on `egg_init` or `/egg reset`. |
| `handles.json` | Maps short lease handles (`leaf:*`, `explore:*`, `contender:*:*`, `want_dep:*`) to `Goal` JSON & metadata (`_active_plan`, `_slots`) | Automatically pruned on `SupersedePlan`, `CloseChoice`, `CapBranch`, and when leaves/explores become `Proven`. |
| `leases.json` | Active `worker_id -> Goal` lookup table | Updated on `egg_lease`; cleared at 0 tokens by `subzero:turn-settled`. |
| `failures.json` | Consecutive non-transient failure counts per `worker_id` | Reset on worker `completed`; drives smart `cap_on_fail` threshold. |
| `harnesses.json` | Tracks `kind: "harness"` artifacts and `oracle_verified` status | Enforces Oracle Feasibility Gate before `pass_critic`/`pass_both` when active `SetSla` bounds exist; cleared on `retract` / reset on `flag_flaw("*")`. |
| `interfaces.json` | Fast sidecar mirror of `RegisterInterface` exports & proven status | Promoted to `proven: true` when artifact earns Tier 2; cleaned on `retract`, `flag_flaw("*")`, and `supersede`. |
| `settles.jsonl` | Zero-token audit log of settled Subzero worker turns (status, duration, workspace, failureKind) | Append-only telemetry written by parent settle listener. |
| `rejections/<art_id>.md` | Full critic rejection feedback spilled automatically when `feedback.length > 120` | Keeps `RejectReview` concise (`<= 120` chars + file pointer) so snapshots never bloat. |

### Key Pi Extension Capabilities

- **Atomic Multi-Event Batching:** `egg_init`, `egg_plan_workflow` (with `supersedes_plan_id`), `egg_add_contender`, `egg_decompose`, `egg_submit` (with `topic` / `exports`), `egg_verify` (`pass_both` / `oracle_verified`), and settle cleanup all invoke `egg_mind append-batch`, eliminating half-applied states.
- **Non-Starving `nextStepWithHandles(1500)`:** Reserves up to `min(380, floor(maxChars * 0.3))` chars for active-cycle `## Lease Handles` (sorted `leaf:` -> `explore:` -> `contender:` -> `want_dep:`) and passes the exact remaining budget to `egg_mind next-step <stepBudget>` so handles are never clipped away.
- **Zero-Token Post-Compaction State Card:** Hooks `session_compact` and `before_agent_start` (parent coordinator only; opt-out via `EGG_DISABLE_COMPACT_CARD=1`). After every compaction, injects a `<= 1,500`-char deterministic state card containing:
  - Current `git branch@short-sha`
  - Fresh `nextStepWithHandles(850)` frontier + active handles
  - Compact `Proven Interfaces:` one-liner (`<= 200` chars)
  - Concise tool schema cheat sheet (`egg_submit`, `egg_verify`, `egg_close`)
  - Role guardrail reminding the coordinator to delegate coding/debugging to workers on `leaf:*` handles instead of solo-editing.
- **Zero-Token `subzero:turn-settled` Bus Listener:** Runs in the parent coordinator only (`!SUBZERO_TASK_ID`). Serialized via a promise queue (`pendingSettle`), it:
  1. Logs turn telemetry to `settles.jsonl`.
  2. Automatically appends `ReleaseWorker(worker_id)` at zero model tokens.
  3. Implements **smart `cap_on_fail`**: ignores transient failures (`timeout`, `cancelled`, `aborted`), increments non-transient failure counts, resets on `completed`, and appends `CapBranch(leasedGoal)` atomically with `ReleaseWorker` only when `count >= max_failures` (default `2`, or `1` if `cap_on_fail: "always"`). Sidecars update only **after** `egg_mind` exits cleanly.
- **Leaf Size Advisories:** `egg_add_contender`, `egg_decompose`, and `egg_submit` emit a non-blocking `Advisory (egg_decompose)` whenever `brief_chars > 4000`, `files > 4`, or `loc_estimate > 400`.

---

## Layer 3: Multi-agent swarm topology

Loopy turns a set of isolated git worktrees into one typed blackboard without shared mutable memory or coordinator polling loops.

```mermaid
sequenceDiagram
    participant C as Coordinator (Main Repo)
    participant B as Builder (Worktree A)
    participant R as Critic (Worktree B)
    participant E as Shared .egg-memory/state.jsonl

    C->>E: egg_lease(assign, w_leaf1, "leaf:router_core")
    C->>B: spawn subagent(meta: {worker_id: "w_leaf1", cap_on_fail: "true"})
    B->>E: egg_interfaces() [reads proven upstream contracts]
    B->>E: egg_submit({id: "router_r1", implements: "spec:router_core", exports: [...]})
    Note over B,E: SUBZERO_AGENT_NAME stamps author="builder"
    B-->>C: subzero:turn-settled (completed)
    C->>E: [0-token hook] ReleaseWorker("w_leaf1")
    C->>R: spawn critic subagent
    R->>E: egg_verify({action: "pass_both", art_id: "router_r1"})
    Note over R,E: SUBZERO_AGENT_NAME stamps actor="critic" (!= author) -> status=2 (Proven)
    E-->>C: egg_next_step() -> leaf proven, Proven Interface Map updated, frontier_integrate ready
```

### Environment Contract & Isolation Guarantees

| Env Variable | Set By | Effect in Loopy |
|---|---|---|
| `SUBZERO_PROJECT_ROOT` | Subzero host | Points every worker worktree at the shared parent repo's `.egg-memory/` directory (falls back to `ctx.cwd`). |
| `SUBZERO_AGENT_NAME` | Subzero host | Tamper-proof identity. Overrides `author` in `egg_submit` and `actor` in `egg_verify` (`pass_critic`, `pass_both`, `eval_perf`, `eval_replicate`), preventing self-verification even if a worker passes another actor string. |
| `SUBZERO_TASK_ID` | Subzero host | Identifies child workers: disables parent-only `subzero:turn-settled` subscription and post-compaction state card injection inside children, and defaults `content_sha` to `task:<id>`. |
| `EGG_MIND_BIN` | User / launcher | Explicit path override for the `egg_mind` release binary. |
| `EGG_DISABLE_COMPACT_CARD` | User (optional) | Set to `1` to disable automatic post-compaction state card injection. |
| `EGG_DISABLE_PROMPT_INJECT` | User (optional) | Set to `1` to disable role-aware invariant prompt injection. |

### Role-isolated toolsets

In a Subzero swarm configuration, each role receives only the Loopy tools it needs (`egg_next_step` is restricted to the coordinator so workers do not loop polling global frontier state):

- **Coordinator:** `egg_init`, `egg_plan_workflow`, `egg_add_contender`, `egg_decompose`, `egg_plan`, `egg_lease`, `egg_close`, `egg_observe`, `egg_next_step`, `egg_interfaces`, `egg_inspect`. Plans work, manages leases and cycles, delegates builds and reviews, and never solo-edits implementation leaves.
- **Explorer:** `egg_interfaces`, `egg_inspect`, `egg_submit` (with `topic` and `kind: "report"`), `egg_observe`. Produces reports tagged to `Explore(topic)` goals.
- **Builder:** `egg_interfaces`, `egg_inspect`, `egg_submit` (with `implements`, `exports`, `kind: "impl"|"harness"`), `egg_observe`, optional `egg_decompose`. Builds isolated leaves against proven upstream interfaces; cannot call `egg_verify`.
- **Critic:** `egg_interfaces`, `egg_inspect`, `egg_verify` (`pass_critic`, `pass_both`, `eval_perf`, `eval_replicate`, `reject`, `oracle_verified`), `egg_observe` (`flag_flaw`, `observe_ext`, `record_evidence`). Independently audits, runs oracle feasibility checks on harnesses, scores contenders, or emits concise `<= 120`-char rejections (with full reports spilled to disk).
