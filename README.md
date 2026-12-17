# Egg Mind

**Egg Mind** is an **Executable Olog** (Ontology + Algebra) built on Rust and `egglog 3.0.0` that keeps multi-agent engineering and data-science swarms coherent inside a `< 1,500`-character working-memory snapshot. Instead of letting coordinator context rot across compactions or letting parallel workers duplicate work, overwrite interfaces, or self-approve broken artifacts, Egg Mind stores every workflow transition in an append-only, OS-locked JSONL event log and compiles it via e-graph equality saturation, congruence closure, and stratified fixed-point logic into a deterministic, **Galois-sound** next-step frontier.

## Key Capabilities

- **Earned Two-Tier Trust & Anti-Self-Verification:** Artifacts earn `Draft (0)` -> `Tested (1)` -> `Proven (2)` strictly through mechanical tests plus independent `critic != author` review, with facet-scoped taint and revision-safe staleness propagation.
- **Typed Refinement E-Graph & Algebraic Divide-and-Conquer:** Decompose coarse specs into typed `Compose` / `And` / `App` leaf graphs (`DecomposeSpec`). Proving a shared leaf (e.g., `spec:mock_fleet`) upgrades every contender referencing it simultaneously via congruence closure.
- **Pre-Spawn & Pre-Merge Safety Planes:** Statically catches `slot-mismatch`, `role-violation`, `deadlock`, `unprojectable-branch`, `inactive-goal-lease`, `inactive-spec-submit`, overlapping file hunks (`patch-conflict`), and worktree contract disagreements (`gluing-obstruction`) before workers waste tokens.
- **Conservative Provenance & Liquid SLAs:** Propagates idempotent `(max, min)` K-semiring provenance (zero noisy-OR correlation inflation), compositional `latency` / `memory` / `throughput` interval bounds, inclusive upper-bound predicates (`Pred::Le`, `<=`), and draft-inclusive performance SLA failure diagnostics.
- **Plane 8 — Empirical Data-Science & Replicate Algebra (`v0.7.0` / `v0.7.1`):** Distinguishes multi-seed replicate envelope union (`RecordReplicateEval`, `Pred::MinSeeds`, `Pred::MaxSpread`) from deterministic interval intersection (`RecordEvalPerf`), enforces metric roles (`DeclareMetric`: `Gold | Proxy | Diagnostic`, `noise_floor`, `min_sweep_points`) with `[proxy-choice-metric]` proto-errors and noise-floor warnings, supports first-class valid negative/null findings (`UnifiedGoal::ResolveHyp`), exclusive GPU/compute-pool leasing (`AcquireResource`, auto-released on `ReleaseWorker`, `[resource-contention]` proto-error), in-place `SetSla` metric updates, and `(run_id, seed, split_hash)` evidence lineage with deduplicated `effective_n` in `egg_inspect`.
- **Cycle Algebra & Zero-Starvation Compression:** First-class `SupersedePlan`, `RetractArtifact`, `TagExploreArtifact`, `RegisterInterface` (Proven Interface Map with draft fallback), and fixed-budget `render_compact(1500)` guaranteeing every active hazard bit is rendered with 0% frontier starvation.
- **Pi + Subzero Multi-Agent Integration (`v0.7.1`):** Modular Pi extension providing 13 ergonomic tools (including `egg_interfaces` with draft fallback, `egg_inspect` with full artifact pass/supersede lineage and `effective_n`, explorer report `[inactive-spec-submit]` guard, and same-spec revision `uses` auto-upgrade to non-breaking `SupersedeArtifact`), 5 skills (`skills/`, including `Build-to-Spec` vs. `Bakeoff` workflow selection, strict branch isolation, and public API preservation), conditional cache-stable `before_agent_start` invariant injection, Turn-0 post-compaction state cards, `/egg` (`/egg seed`, `/egg start`, `/egg status`, `/egg init`, `/egg reset`) slash commands, and zero-token `subzero:turn-settled` lease + compute-pool cleanup.

## Repository Layout

```text
egg-mind/
├── Cargo.toml
├── package.json                  # Root Pi package manifest (exposes extension + 5 skills)
├── README.md
├── skills/
│   ├── egg-mind-seed/SKILL.md         # Interactive discovery -> .agents/egg-mind/{seed.md,kickoff.md} (Build-to-Spec & Bakeoff/DS v0.7.1)
│   ├── egg-mind-coordinator/SKILL.md  # Coordinator playbook (Build-to-Spec DAG & Bakeoff, Oracle Gate, Plane-8 DS/ML, branch isolation, subzero patterns)
│   ├── egg-mind-explorer/SKILL.md     # Read-only explorer worker contract
│   ├── egg-mind-builder/SKILL.md      # Isolated worktree builder worker contract
│   └── egg-mind-critic/SKILL.md       # Independent critic & multi-seed replicate evaluator contract
├── kernel/
│   └── egg_mind.egg              # Unified v0.7.1 kernel: Planes 1–8, Plane 7b reachability/inactive, Plane 6c hazards
├── src/
│   ├── lib.rs                    # Public crate root & re-exports
│   ├── types.rs                  # Core domain enums, TyExpr, TermExpr, Pred, DSL parser
│   ├── base.rs                   # Shared event/state schema & core goal/artifact structures
│   ├── engine.rs                 # Primary engine: EggMind, EggEvent, EggSnapshot, typed interning, stratified tick(), CostModel, render_compact
│   └── bin/
│       └── egg_mind.rs           # Production `egg_mind` CLI binary
├── tests/
│   ├── trust_and_refinement.rs   # Planes 1–3: trust/taint, typed refinement e-graph, epistemics & HTN/OpenBestOf
│   ├── protocol_and_sheaf.rs     # Planes 4–6: protocol/slots, patch/sheaf, K-semiring, liquid SLAs & hazards
│   ├── divide_conquer.rs         # Plane 7: DecomposeSpec, leaf/integrate frontiers & CostModel
│   ├── cycles_and_replay.rs      # v6 Cycle Algebra, Plane 7b reachability, budgeted render_compact & 235/300/440/342-prefix replay
│   └── fixtures/
│       ├── q_fleet_235.jsonl     # Real 235-event multi-day swarm replay fixture (v5.1)
│       ├── q_fleet_300.jsonl     # Real 300-event completed swarm replay fixture (v0.6.1)
│       ├── q_fleet_440.jsonl     # Real 440-event multi-contender swarm replay fixture (v0.6.3)
│       └── minitorch_342.jsonl   # Real 342-event Commit0 MiniTorch swarm replay fixture (v0.7.1)
├── extensions/
│   └── pi/
│       ├── package.json
│       ├── index.mjs             # Pi extension entry point (13 tools, /egg seed|start|status command, Turn-0 context card, prompt injection)
│       ├── lib/
│       │   ├── state.mjs         # Sidecar state, handle pruning, artifact resolution, JSONL readers
│       │   ├── dsl.mjs           # Term/Type/Goal DSL parsing & staged composite validation
│       │   ├── runner.mjs        # Binary resolution, egg_interfaces (draft fallback), egg_inspect (lineage + effective_n) & compaction cards
│       │   └── prompts.mjs       # Role-aware cache-stable invariant prompt builder
│       └── test.mjs              # 11-suite Node integration test suite for the Pi extension
└── docs/
    ├── USAGE.md                  # Practical end-to-end guide for Developers & Data Scientists (install, /egg seed|start, recipes, troubleshooting)
    ├── OLOG.md                   # Complete v0.7.0 Ontology + Algebra specification (Planes 1–8)
    ├── ARCHITECTURE.md           # 3-layer engine, Pi extension & swarm topology guide
    ├── CLI_AND_TOOLS.md          # Complete `egg_mind` CLI & Pi tool reference + workflow cheat sheet
    └── FORENSICS_AND_DESIGN.md   # Empirical dogfood history & 235-prefix replay results
```

## Quickstart

### 1. Build the Rust Binary

```bash
cargo build --release --offline --bin egg_mind
```

The release binary is written to `./target/release/egg_mind`.

### 2. Run All Tests

```bash
# Rust engine, algebra, divide-and-conquer, and 235/300/440/342-event replay tests (including minitorch_342.jsonl)
cargo test --release --offline

# Pi extension unit & lifecycle tests (11 suites)
EGG_MIND_BIN=./target/release/egg_mind node extensions/pi/test.mjs
```

### 3. 30-Second CLI Example

```bash
BIN=./target/release/egg_mind
LOG=/tmp/demo.jsonl

$BIN "$LOG" init demo_router
$BIN "$LOG" define-spec mock_env Unit Env
$BIN "$LOG" define-spec router_core Env Router
$BIN "$LOG" define-spec full_pipeline Unit Router
$BIN "$LOG" decompose-spec full_pipeline "compose(spec:mock_env, spec:router_core)"
$BIN "$LOG" watch pipeline "spec:full_pipeline"
$BIN "$LOG" set-sla p95_ms 0.0 25.0

# Inspect the Galois-sound compact working-memory frontier (<= 1500 chars)
$BIN "$LOG" next-step 1500
```

### 4. Install Directly in Pi (Recommended — macOS & Linux)

Install from the clean `pi` deployment branch:

```bash
pi install git:github.com/farhoud/egg-mind@pi
```

`postinstall` automatically compiles the native `egg_mind` binary (`bin/egg_mind-<platform>-<arch>`) with Rust `cargo` for your OS/architecture. Inside Pi, run `/egg setup` to print exact `subzero.yaml` paths for your machine, `/egg seed` to design a task, and `/egg start` to launch it.

To rebuild and publish the `pi` deployment branch from `main`:

```bash
npm run release:pi:publish
```

Or load the extension directly from a local checkout:

```bash
EGG_MIND_BIN=/path/to/egg-mind/target/release/egg_mind \
  pi -e /path/to/egg-mind/extensions/pi/index.mjs
```

When running multi-agent swarms under **Subzero**, child workers automatically inherit:
- `SUBZERO_PROJECT_ROOT` — routes every isolated git worktree to the same shared `.egg-memory/state.jsonl` blackboard.
- `SUBZERO_AGENT_NAME` — tamper-proof worker identity stamped on `egg_submit` and `egg_verify` to enforce `critic != author`.
- `SUBZERO_TASK_ID` — isolates parent-only `subzero:turn-settled` and post-compaction hooks from child workers.

## Documentation

| Document | Contents |
|---|---|
| **[`docs/USAGE.md`](./docs/USAGE.md)** | Practical end-to-end **Usage Guide** for developers & data scientists: installation (`pi install ...@pi`), `/egg setup`, `/egg seed` → `/egg start`, SE & Plane-8 DS recipes, reading snapshots, and troubleshooting. |
| **[`docs/OLOG.md`](./docs/OLOG.md)** | Formal v0.7.0 **Ontology + Algebra** specification: all 11 sorts, typed relations, Planes 1–8 (including Empirical Data-Science & Replicate Algebra) + Cycle Algebra, soundness invariants, stratified fixed-point schedule, and congruence-closure walkthrough. |
| **[`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md)** | How the **Rust + `egglog 3.0.0` Engine**, **Modular Pi Extension**, and **Multi-Agent Swarm Topology** fit together across git worktrees and compaction boundaries. |
| **[`docs/CLI_AND_TOOLS.md`](./docs/CLI_AND_TOOLS.md)** | Exact reference for every `egg_mind` CLI subcommand, Term DSL syntax, Pi tools, `/egg` command, and an end-to-end swarm workflow cheat sheet. |
| **[`docs/FORENSICS_AND_DESIGN.md`](./docs/FORENSICS_AND_DESIGN.md)** | Empirical engineering history from `test-egg` (v4) through the 10-idea lab (v5.0), `q-fleet-egg` post-mortem (v5.1), and the v6 235-prefix replay benchmark (77% starvation -> 0% starvation). |
