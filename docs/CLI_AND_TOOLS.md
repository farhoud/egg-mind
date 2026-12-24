# Loopy CLI and Pi tools reference

This reference covers every subcommand of the native Rust `egg_mind` CLI, all 13 Pi tools registered by [`extensions/pi/index.mjs`](../extensions/pi/index.mjs), the `/egg` slash command, and an end-to-end swarm workflow cheat sheet.

> **Naming note:** Loopy was previously named Egg Mind. CLI, tool, slash command, and directory names (`egg_mind`, `egg_*`, `/egg`, `.egg-memory/`) keep their original identifiers for compatibility.

---

## 1. Native `egg_mind` CLI Reference

### Synopsis

```bash
egg_mind <log.jsonl> <command> [args...]
egg_mind <help [cmd] | schema [event]>
```

### Subcommands

| Command | Arguments | Behavior |
|---|---|---|
| `init` | `<root_idea>` | Removes any existing `<log.jsonl>` and initializes a fresh event log with `Init { root_idea }`. |
| `define-spec` | `<name> <dom> <cod>` | Atomically appends `DefineSpec`. Types accept `Unit` (or `()`) or any schema name (e.g., `FleetEnv`). |
| `decompose-spec` | `<spec_name> <term_dsl>` | Atomically validates (defined specs, acyclicity) and appends `DecomposeSpec`. |
| `watch` | `<name> <term_expr>` | Registers a named watched term (`WatchTerm`) for extraction and K-semiring provenance reporting. |
| `set-sla` | `<metric> <min_lo> <max_hi>` | Registers a hard performance SLA interval (`SetSla`) with `f64` bounds. |
| `append` | `'<json_event>'` | Acquires an OS exclusive lock, validates one `EggEvent` in memory, and appends it atomically. |
| `append-batch` | `'<json_array>'` | Acquires the OS lock **once**, validates every event in order in memory, and flushes all lines atomically (or rejects the entire batch with zero writes). |
| `next-step` | `[max_chars]` | Loads `<log.jsonl>`, runs `tick()`, renders a budgeted Galois-sound snapshot (default `max_chars=1500`), and debug-asserts `(rendered_mask & session_hazards) == session_hazards`. |
| `interfaces` | `[--compact]` | Prints proven, non-stale, non-retracted `InterfaceCard` entries as pretty JSON (default) or compact markdown lines (`--compact`). |
| `tick` | *(none)* | Runs `tick()` and dumps the complete `EggSnapshot` JSON (all frontier sets, hazards, SLAs, leases, provenance, interfaces, and `elapsed_ms`). |
| `schema` | `[event]` | Prints JSON shapes for all `EggEvent` variants (or filters case-insensitively by substring, e.g. `egg_mind schema supersede`). Also accepts `--schema`. |
| `help` | `[cmd]` | Prints general usage or focused help (`append`, `append-batch`, `next-step`, `interfaces`). Also accepts `-h` / `--help`. |

### Term & Type DSL Syntax

Used by `decompose-spec`, `watch`, and Pi tools (`egg_plan_workflow`, `egg_add_contender`, `egg_plan`, `egg_submit`, `egg_verify`, `egg_observe`, `egg_decompose`):

| Syntax | Meaning |
|---|---|
| `spec:<name>` | Abstract specification atom `Spec(Atom(name))` |
| `impl:<name>`, `tested:<name>`, `testedval:<name>`, `proven:<name>`, `val:<name>` | Concrete implementation / value terms |
| `id:Unit` or `id:<Schema>` | Identity morphism `Id(Ty)` |
| `compose(a, b, ...)` (alias `seq(...)`) | Left-associated sequential composition `Compose(a, b)` (`cod(a) = dom(b)`) |
| `and(a, b, ...)` | Left-associated parallel conjunction `And(a, b)` (matching `dom` & `cod`) |
| `app(f, x)` | Application `App(f, x)` (`cod(x) = dom(f)`) |
| Types (`dom`, `cod`) | `"Unit"` or `"()"` -> `Unit`; any other identifier -> `{"Schema": "<Name>"}` |

### Core Event JSON Shapes (`egg_mind schema`)

Run `egg_mind schema [filter]` at any time to inspect exact `EggEvent` JSON schemas. Highlights include:
- **Planes 1–3 (Trust, Refinement & Coordination):** `Init`, `DefineSpec`, `WatchTerm`, `SetSla`, `RegisterArtifact`, `RecordCheckPass`, `RecordEvalPerf`, `RejectReview`, `RecordExploreDone`, `SupersedeArtifact`, `AddRefinement`, `AddCandidate`, `CloseHtn`, `CloseChoice`, `CapBranch`, `UncapBranch`, `AssignWorker`, `ReleaseWorker`, `FlagFlaw`, `RecordEvidence`.
- **Planes 4–7 (Protocol, Sheaf, Semiring, Liquid SLAs & D&C):** `ProtoStep`, `ProtoBranchProj`, `ProtoWait`, `ProtoEnd`, `RegisterHunk`, `DeclareMergePair`, `AssertSection`, `SetArtConfidence`, `SetTermBounds`, `SetLiquidSla`, `DecomposeSpec`.
- **Cycle Algebra & Interfaces:** `SupersedePlan`, `RetractArtifact`, `TagExploreArtifact`, `RegisterInterface`.
- **Plane 8 — Empirical Data-Science & Replicate Algebra (`v0.7.0`):** `RecordReplicateEval` (envelope union + `Pred::MinSeeds` / `Pred::MaxSpread`), `DeclareMetric` (`Gold | Proxy | Diagnostic`, `noise_floor`, `min_sweep_points`), `UnifiedGoal::ResolveHyp` (valid negative/null findings), `AcquireResource` (exclusive compute-pool leasing, auto-released on `ReleaseWorker`), and `RecordEvidence` optional `(run_id, seed, split_hash)` lineage.

---

## 2. Pi Extension Tools (`extensions/pi/index.mjs`)

Every mutating tool validates inputs before invoking `egg_mind` and returns a non-starving `<= 1,500`-char `nextStepWithHandles` snapshot (frontier + active `## Lease Handles`).

### 1. `egg_init` — Initialize Memory
- **Purpose:** Creates a fresh `.egg-memory/state.jsonl`, wipes old sidecars, registers a bootstrap `ci_harness` artifact, and atomically defines initial specs, SLAs, and optional Plane-8 metric role declarations via `append-batch`.
- **Parameters:** `root_idea` *(required)*, `specs?: [{name, dom, cod}]`, `slas?: [{metric, min_lo?, max_hi?}]`, `metrics?: [{metric, role: "gold"|"proxy"|"diagnostic", noise_floor?, min_sweep_points?}]`.
- **When to use:** Once at project start (or when starting a clean slate).

### 2. `egg_plan_workflow` — Plan Sequential Workflow
- **Purpose:** Compiles a flat ordered `steps` array into right-nested `Then(step1, Then(step2, ...))` on an HTN task, registering clean string handles (`explore:<topic>`, `resolve_hyp:<claim>`, `refine:<term>`, `require:<tag>`, `want_dep:<slot>`, `gate:<claim>`). Validates `want_dep.slot` against preceding `best_of` slots upfront.
- **Parameters:**
  - `steps` *(required)*: array of `{ kind: "explore" | "parallel_explore" | "resolve_hyp" | "best_of" | "refine" | "require" | "want_dep" | "gate", ... }`
    - `explore`: `{topic}`
    - `parallel_explore`: `{topics: string[]}` (compiled into `GAnd`)
    - `resolve_hyp`: `{claim, scope?, min_tier?}` — compiles `UnifiedGoal::ResolveHyp`, which reduces to `$DONE` when either **supported OR refuted** at `>= min_tier` (first-class proven negative/null findings)
    - `best_of`: `{choice, metric, dir?: "max"|"min", slot?: "best_<choice>"}` (rejects `Proxy`/`Diagnostic` metrics via `[proxy-choice-metric]`)
    - `refine`: `{term}`
    - `require`: `{term, metric, op?: "ge"|"le"|"lt"|"min_seeds"|"max_spread", value, tag?}`
    - `want_dep`: `{term, slot}`
    - `gate`: `{claim, scope?, min_tier?}`
  - `htn_id?` (defaults to `root_idea`), `plan_id?` (default `"plan_1"`), `supersedes_plan_id?` (atomically batches `AddRefinement` + `SupersedePlan` and prunes old-plan handles), `support_art?` (default `"ci_harness"`).
- **When to use:** Starting Cycle 1 or transitioning to Cycle 2 (`supersedes_plan_id: "plan_1"`).

### 3. `egg_add_contender` — Add `OpenBestOf` Contender
- **Purpose:** Registers a competing contender on an `OpenBestOf` choice. Supports both Divide-and-Conquer **staged contenders** (defining leaf specs, emitting `DecomposeSpec`, watching the outer spec, and registering `leaf:<stage>` + `contender:<choice>:<approach_id>` handles atomically) and monolithic single-spec contenders.
- **Parameters:**
  - `choice` *(required)*, `approach_id` *(required)*, `sla_checks` *(required)*: `[{metric, op: "ge"|"le"|"lt"|"min_seeds"|"max_spread", value}]` (use `"le"` for inclusive `<= 0.0` bounds; use `"min_seeds"` and `"max_spread"` for stochastic multi-seed ML contenders).
  - **Staged path:** `stages: [{name, dom, cod, brief_chars?, files?, loc_estimate?}]`, `shared_deps?: string[]` (reuses already-defined specs for cross-contender congruence closure), `combinator?: "compose"|"and"`.
  - **Monolithic path:** `term?` (mutually exclusive with `stages`), `dom?` (default `"Unit"`), `cod?` (default `"Artifact"`).
  - `support_art?` (default `"ci_harness"`).
- **Side effects:** Emits non-blocking `Advisory (egg_decompose)` if any stage exceeds `brief_chars > 4000`, `files > 4`, or `loc_estimate > 400`.
- **When to use:** Setting up competing designs in an `OpenBestOf` bakeoff.

### 4. `egg_decompose` — Split Coarse Spec Mid-Run
- **Purpose:** Splits an existing atomic spec (`spec:<spec_name>`) into a typed `compose` (default) or `and` pipeline of `>= 2` leaf specs (preserving exact `dom -> cod`), emitting `DefineSpec`s + `DecomposeSpec` + `WatchTerm` atomically and registering `leaf:<stage>` handles.
- **Parameters:** `spec_name` *(required)*, `stages` *(required)*: `[{name, dom, cod, brief_chars?, files?, loc_estimate?}]`, `shared_deps?: string[]`, `combinator?: "compose"|"and"`, `watch_name?`.
- **When to use:** When an atomic contender or leaf is too large for a single worker (`> 400` LOC or `> 4` files).

### 5. `egg_plan` — Low-Level Plan, Spec, Watch, SLA, Metric Role & Plan Supersession
- **Purpose:** Direct escape hatch for defining standalone specs, watching composite terms, adding SLAs, declaring Plane-8 metric roles/noise floors, superseding an old plan standalone, or attaching custom combinator goals (`Fallback`, `Or`, `ResolveHyp`, etc.).
- **Parameters:** `action` *(required)*:
  - `define_spec`: `name`, `dom`, `cod`
  - `watch`: `name`, `term`
  - `set_sla`: `metric`, `min_lo?`, `max_hi?`
  - `declare_metric`: `metric`, `role: "gold"|"proxy"|"diagnostic"`, `noise_floor?`, `min_sweep_points?` — emits `DeclareMetric` (triggers `[proxy-choice-metric]` if a `Proxy`/`Diagnostic` metric is used in `OpenBestOf`, and noise-floor warnings when lifts fall inside `noise_floor`)
  - `supersede_plan`: `old_plan_id`, `new_plan_id`, `htn_id?` (also prunes stale handles)
  - `add_refinement`: `subgoal`, `htn_id?`, `plan_id?`, `support_art?`
  - `add_candidate`: `choice`, `approach_id`, `subgoal`, `target_tag?`, `support_art?`
- **When to use:** Defining shared specs before `egg_add_contender`, declaring metric roles mid-run, adding SLAs, or retiring a plan via `supersede_plan`.

### 6. `egg_submit` — Register Immutable Artifact
- **Purpose:** Registers an immutable artifact (code, harness, or report) with optional `implements` target (accepts Term DSL or a registered handle like `leaf:foo` / `contender:c:a`), explore `topic` tag, exported interface entries, provenance `uses`, and intensional `perf_metrics`.
- **Parameters:**
  - `id` *(required)*, `author?` (auto-overridden by `SUBZERO_AGENT_NAME` in child workers), `content_sha?` (defaults to `task:<SUBZERO_TASK_ID>` in children).
  - `kind?: "impl" | "harness" | "report"` — marking `"harness"` activates the Oracle Feasibility Gate in `egg_verify`.
  - `implements?`, `dom?`, `cod?`, `spec_name?`
  - `topic?` — atomically batches `TagExploreArtifact` so independent `pass_critic` auto-closes `Explore(topic)`.
  - `exports?: [{file, symbols? (or exports?), signature?}]` — atomically batches `RegisterInterface` and updates `interfaces.json`.
  - `uses?: [{parent, facet?}]`, `perf_metrics?: [{metric, lo, hi}]`
  - `brief_chars?`, `files?`, `loc_estimate?` (triggers non-blocking size advisory if oversized).
- **Side effects:** Warns loudly if `implements` is omitted while `leaves`/`integrate` are open.

### 7. `egg_verify` — Verify, Evaluate, or Reject Artifact
- **Purpose:** Records independent mechanical checks, critic reviews, deterministic performance metrics, stochastic multi-seed replicate evaluations, or bounded rejections. Inside a Subzero child, `SUBZERO_AGENT_NAME` overrides `actor` on `pass_critic`, `pass_both`, `eval_perf`, and `eval_replicate` so authors can never self-approve.
- **Parameters:** `action` *(required)*, `art_id` *(required)*, `actor?`, `harness_art?` (default `"ci_harness"`):
  - `pass_mech`: records mechanical test pass (`status = 1`).
  - `pass_critic`: records independent critic pass (closes `Explore(topic)` reports, or pairs with `pass_mech` for `status = 2`).
  - `pass_both`: atomically batches `Mech` + `Critic` in one call when the critic ran tests AND audited code.
  - `eval_perf`: deterministic interval intersection (`metric`, `lo`, optional `hi` defaulting to `lo`, optional `notes`).
  - `eval_replicate`: Plane-8 stochastic multi-seed evaluation emitting `RecordReplicateEval` (`metric`, `value`, `replicate_key` e.g. `"seed=42"`, optional `run_id`, optional `notes`). Merges across distinct replicate keys via **envelope union** (`[min, max]`) to satisfy `Pred::MinSeeds` and `Pred::MaxSpread` without falsely triggering `perf-contradicted`.
  - `reject`: optional `target` (auto-inferred from artifact `implements` or `Explore` topic) and `feedback`. Feedback `> 120` chars is automatically spilled to `report_path` (default `.egg-memory/rejections/<art_id>.md`) and compacted to `<= 120` chars with the file pointer.
  - **Oracle Feasibility Gate:** `oracle_verified?: boolean`, `oracle_evidence?: string`. When `art_id` was submitted with `kind: "harness"` and active `SetSla` bounds exist, `pass_critic` and `pass_both` **reject** unless `oracle_verified: true` is passed (atomically recording Tier-2 `oracle_feasible:<art_id>` evidence).
- **Side effects:** On independent Tier-2 proof, automatically prunes the proven `leaf:<spec>` / `explore:<topic>` handle and marks `interfaces.json[art_id].proven = true`.

### 8. `egg_observe` — Epistemics, Flaws, Supersession & Retraction
- **Purpose:** Updates epistemic observations, commutation assumptions, evidence tiers (with anti-pseudo-replication lineage), flaws, artifact revisions, or retractions.
- **Parameters:** `action` *(required)*:
  - `observe_ext`: `term`, `metric`, `lo`, `hi`
  - `assume_commute` / `drop_commute`: `term_a`, `term_b`
  - `record_evidence`: `claim`, `art_id`, `polarity?: "supports"|"refutes"`, `tier?: 1|2|3`, `scope?`, `facet?`, `ev_id?`, plus optional Plane-8 lineage `run_id?`, `seed?`, `split_hash?` (deduplicated into `effective_n` in `egg_inspect` so repeated cells from the same run cannot inflate sample size)
  - `flag_flaw`: `art_id`, `facet?` (default `"*"`), `reason?` (when `facet === "*"`, removes sidecar interface entry and clears `oracle_verified` on harnesses)
  - `supersede`: `old_art`, `new_art`, `breaking?: boolean` (removes old sidecar interface entry)
  - `retract`: `art_id`, `reason?` (appends `RetractArtifact`, removes sidecar interface & harness entries, clears `sig-mismatch` while tainting `dep-uses` dependents)

### 9. `egg_lease` — Claim or Release Worker Lease & Compute Pool
- **Purpose:** Claims or releases a canonical e-class lease on a Goal for a worker, with optional Plane-8 exclusive GPU/compute-pool leasing (`AcquireResource`).
- **Parameters:** `action: "assign" | "release"` *(required)*, `worker_id` *(required)*, `target?` (short handle string from `## Lease Handles`, e.g. `leaf:mock_fleet`, `explore:eda`, `contender:arch:a`, `want_dep:best_arch`, `resolve_hyp:<claim>`), `goal?` (legacy goal object), `resource_pool?` (e.g. `"gpu0"`), `pool_capacity?` (default `1`; concurrent active workers exceeding capacity trigger `[resource-contention]` proto-error).
- **Zero-token integration:** Pass the exact same `worker_id` in Subzero `subagent({ meta: { worker_id, cap_on_fail: "true" } })` so `subzero:turn-settled` releases both the goal lease and any held `resource_pool` automatically via `ReleaseWorker` at 0 tokens.

### 10. `egg_close` — Lifecycle Transitions
- **Purpose:** Closes an `Explore` topic (legacy/manual path), settles an `OpenBestOf` choice, closes an HTN task, or caps/uncaps a branch.
- **Parameters:** `action` *(required)*:
  - `explore_done`: `topic`, `report_art` *(note: prefer `egg_submit({topic})` for automatic closure on `pass_critic`)*
  - `close_choice`: `choice` (prunes choice contender & non-shared leaf handles)
  - `close_htn`: `htn_id`
  - `cap_branch` / `uncap_branch`: `target` (lease handle string; marks/unmarks `capped` in `handles.json`)

### 11. `egg_next_step` — Compact Canonical Snapshot
- **Purpose:** Saturates the e-graph and returns the `<= 1,500`-char Galois-sound snapshot + active `## Lease Handles`. Zero arguments. Safe to call at any time, after `/clear`, or in a fresh session.

### 12. `egg_interfaces` — Query Proven Interface Map
- **Purpose:** Returns per-entry budgeted (`<= 4,500`-char) Proven Interface Map cards (`file`, exported `symbols`, and `signature`) registered via `egg_submit({exports})`, with automatic draft fallback.
- **Parameters:** `spec?` (optional spec or `art_id` prefix filter, strips `"spec:"`/`"leaf:"`), `include_unproven?: boolean` (default `false`), `max_chars?` (default `4500`).
- **When to use:** At the start of every downstream Builder or Critic turn to avoid burning read/grep calls rediscovering upstream modules.

### 13. `egg_inspect` — Structured Read-Only Memory Inspector
- **Purpose:** Structured read-only inspection of `.egg-memory/state.jsonl`, spilled rejection notes (`.egg-memory/rejections/*.md`), SLA/`eval_perf`/replicate envelopes & noise-floor warnings, active flaws, evidence with deduplicated **`effective_n`** (across `(run_id, seed, split_hash)` lineage), harness oracle status, and full artifact pass/supersede lineage.
- **Parameters:** `section?: "all" | "rejections" | "slas" | "flaws" | "evidence" | "artifacts"` (default `"all"`), `art_id?`, `spec?`, `max_chars?` (default `3500`).
- **When to use:** Whenever auditing prior rejections, multi-seed replicate spreads, `effective_n` sample sizes, or artifact lineage — never scrape `.egg-memory/` raw files via shell/python.

### Slash command: `/egg`

Zero-token user inspection, seed discovery, and lifecycle command in Pi (verified by 11 Pi test suites in `extensions/pi/test.mjs`):
- `/egg` or `/egg status` — displays the current `nextStepWithHandles(1500)` snapshot.
- `/egg setup` — checks the native `egg_mind` binary and prints exact `subzero.yaml` paths for your machine.
- `/egg seed [idea/paths]` — launches interactive `/skill:egg-mind-seed` discovery, writing `.agents/egg-mind/seed.md` and `.agents/egg-mind/kickoff.md` without touching `README.md`.
- `/egg start [kickoff.md]` — launches the coordinator directly from `.agents/egg-mind/kickoff.md` (or a custom path).
- `/egg help` — prints the `/egg` command usage summary.
- `/egg init <idea>` — clears sidecars and initializes a fresh `.egg-memory/state.jsonl`.
- `/egg reset` — removes `.egg-memory/state.jsonl` and all sidecars.

---

## 3. End-to-End Swarm Workflow Cheat Sheet

### Stage 1: Initialize & Explore
```jsonc
// 1. Coordinator initializes memory with shared specs & SLAs
egg_init({
  root_idea: "router_v1",
  specs: [
    { name: "mock_fleet", dom: "Unit", cod: "FleetEnv" },
    { name: "final_pkg",  dom: "Unit", cod: "Release" }
  ],
  slas: [
    { metric: "p95_ms", min_lo: 0, max_hi: 25 },
    { metric: "speedup", min_lo: 1.25, max_hi: 100 }
  ]
})

// 2. Coordinator attaches sequential workflow: Explore -> OpenBestOf -> WantDep
egg_plan_workflow({
  plan_id: "cycle_1",
  steps: [
    { kind: "parallel_explore", topics: ["architecture", "benchmark_design"] },
    { kind: "best_of", choice: "router_arch", metric: "speedup", dir: "max", slot: "best_router" },
    { kind: "want_dep", term: "spec:final_pkg", slot: "best_router" }
  ]
})

// 3. Lease explore, researcher submits with `topic`, critic passes -> Explore closes automatically!
egg_lease({ action: "assign", worker_id: "w_exp1", target: "explore:architecture" })
// (Researcher child)
egg_submit({ id: "rep_arch", kind: "report", topic: "architecture" })
// (Critic child)
egg_verify({ action: "pass_critic", art_id: "rep_arch" })
```

### Stage 2: Register Staged Contenders with Shared Deps
```jsonc
// Register competing contenders sharing `mock_fleet` (congruence closure proves it once for all!)
egg_add_contender({
  choice: "router_arch",
  approach_id: "queue_aware",
  shared_deps: ["mock_fleet"],
  stages: [
    { name: "qa_telemetry", dom: "FleetEnv", cod: "Telemetry" },
    { name: "qa_scheduler", dom: "Telemetry", cod: "Router" }
  ],
  sla_checks: [
    { metric: "p95_ms", op: "lt", value: 25 },
    { metric: "speedup", op: "ge", value: 1.25 }
  ]
})
```
*If a leaf later proves too big (`> 400` LOC or `> 4` files), split it mid-run with `egg_decompose({ spec_name: "qa_scheduler", stages: [...] })`.*

### Stage 3: Parallel Leaf Build, Interface Map & Independent Verify
```jsonc
// 1. Lease shared harness leaf (one builder serves all contenders)
egg_lease({ action: "assign", worker_id: "w_mock", target: "leaf:mock_fleet" })
// (Builder child submits harness with exports)
egg_submit({
  id: "mock_fleet_v1",
  kind: "harness",
  implements: "leaf:mock_fleet",
  dom: "Unit",
  cod: "FleetEnv",
  exports: [{ file: "mock_fleet/bench.py", symbols: ["run_bench", "FleetEnv"], signature: "() -> FleetEnv" }]
})
// (Critic child verifies tests + oracle SLA satisfiability)
egg_verify({
  action: "pass_both",
  art_id: "mock_fleet_v1",
  oracle_verified: true,
  oracle_evidence: "Oracle router achieves p95_ms=8.2 (<25), speedup=1.62 (>=1.25)"
})

// 2. Downstream leaf builder calls egg_interfaces() first — zero repo rediscovery!
egg_interfaces({ spec: "mock_fleet" })
```

### Stage 4: Integrate, Score & Close Choice
```jsonc
// Once frontier shows `integrate: {"spec:router_arch__queue_aware"}`:
// (Builder submits integrated contender with FLAT spec name, never nested compose(...))
egg_submit({
  id: "qa_integrated_v1",
  implements: "spec:router_arch__queue_aware",
  dom: "Unit",
  cod: "Router",
  uses: [{ parent: "mock_fleet_v1" }, { parent: "qa_telem_v1" }, { parent: "qa_sched_v1" }]
})
// (Critic runs independent benchmark + audit)
egg_verify({ action: "eval_perf", art_id: "qa_integrated_v1", metric: "p95_ms", lo: 12.1, hi: 14.3 })
egg_verify({ action: "eval_perf", art_id: "qa_integrated_v1", metric: "speedup", lo: 1.48, hi: 1.54 })
egg_verify({ action: "pass_both", art_id: "qa_integrated_v1" })

// (Coordinator settles choice once contenders finish; cap disqualified contenders if needed)
egg_close({ action: "close_choice", choice: "router_arch" })
```

### Stage 5: Retract Mistakes or Supersede a Cycle
```jsonc
// Mistyped accidental artifact causing [sig-mismatch]? Retract cleanly:
egg_observe({ action: "retract", art_id: "bad_art_v1", reason: "wrong codomain" })

// Pivoting to Cycle 2 without Cycle-1 ghost leaves or stale revise noise?
egg_plan_workflow({
  plan_id: "cycle_2",
  supersedes_plan_id: "cycle_1",
  steps: [
    { kind: "explore", topic: "cycle2_fix" },
    { kind: "best_of", choice: "router_v2", metric: "speedup", dir: "max", slot: "best_router_v2" }
  ]
})
```

### Stage 6: Empirical Data-Science / ML Workflow (Plane 8, `v0.7.0`)
```jsonc
// 1. Declare gold vs proxy/diagnostic metric roles & empirical noise_floor
egg_init({
  root_idea: "tabular_churn_v1",
  specs: [
    { name: "eval_harness", dom: "Unit", cod: "FrozenSplit" },
    { name: "final_model",  dom: "Unit", cod: "ModelPkg" }
  ],
  slas: [{ metric: "val_auroc", min_lo: 0.82 }, { metric: "leakage_violations", max_hi: 0.0 }],
  metrics: [
    { metric: "val_auroc", role: "gold", noise_floor: 0.004, min_sweep_points: 3 },
    { metric: "train_loss", role: "proxy" }
  ]
})

// 2. Plan open hypothesis resolution (valid negative/null findings resolve to $DONE) + best_of
egg_plan_workflow({
  plan_id: "cycle_1",
  steps: [
    { kind: "resolve_hyp", claim: "temporal_features_lift_auroc", scope: "q4_cohort", min_tier: 2 },
    { kind: "best_of", choice: "model_family", metric: "val_auroc", dir: "max", slot: "best_model" },
    { kind: "want_dep", term: "spec:final_model", slot: "best_model" }
  ]
})

// 3. Require >= 3 seeds & bounded spread on contenders; lease GPU exclusively
egg_add_contender({
  choice: "model_family",
  approach_id: "gbdt_v1",
  shared_deps: ["eval_harness"],
  stages: [{ name: "gbdt_train", dom: "FrozenSplit", cod: "Model" }],
  sla_checks: [
    { metric: "val_auroc", op: "ge", value: 0.82 },
    { metric: "val_auroc", op: "min_seeds", value: 3 },
    { metric: "val_auroc", op: "max_spread", value: 0.015 },
    { metric: "leakage_violations", op: "le", value: 0.0 }
  ]
})
egg_lease({ action: "assign", worker_id: "w_gbdt", target: "leaf:gbdt_train", resource_pool: "gpu0", pool_capacity: 1 })

// 4. Critic records multi-seed replicates (envelope union) & lineage-tagged evidence (checked via egg_inspect effective_n)
egg_verify({ action: "eval_replicate", art_id: "gbdt_v1_r1", metric: "val_auroc", value: 0.841, replicate_key: "seed=42", run_id: "run_001" })
egg_verify({ action: "eval_replicate", art_id: "gbdt_v1_r1", metric: "val_auroc", value: 0.846, replicate_key: "seed=43", run_id: "run_002" })
egg_verify({ action: "eval_replicate", art_id: "gbdt_v1_r1", metric: "val_auroc", value: 0.839, replicate_key: "seed=44", run_id: "run_003" })
egg_observe({ action: "record_evidence", claim: "temporal_features_lift_auroc", scope: "q4_cohort", art_id: "gbdt_v1_r1", polarity: "supports", tier: 2, run_id: "run_001", seed: 42, split_hash: "sha256:abc123" })
egg_inspect({ section: "evidence" }) // reports deduplicated effective_n
```
