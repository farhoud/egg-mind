# Egg Mind

**Egg Mind** is an **Executable Olog** (Ontology + Algebra) built on Rust and `egglog 3.0.0` that keeps multi-agent engineering and data-science swarms coherent inside a `< 1,500`-character working-memory snapshot. Instead of letting coordinator context rot across compactions or letting parallel workers duplicate work, overwrite interfaces, or self-approve broken artifacts, Egg Mind stores every workflow transition in an append-only, OS-locked JSONL event log and compiles it via e-graph equality saturation, congruence closure, and stratified fixed-point logic into a deterministic, **Galois-sound** next-step frontier.

## Key Capabilities

- **Earned Two-Tier Trust & Anti-Self-Verification:** Artifacts earn `Draft (0)` -> `Tested (1)` -> `Proven (2)` strictly through mechanical tests plus independent `critic != author` review, with facet-scoped taint and revision-safe staleness propagation.
- **Typed Refinement E-Graph & Algebraic Divide-and-Conquer:** Decompose coarse specs into typed `Compose` / `And` / `App` leaf graphs (`DecomposeSpec`). Proving a shared leaf (e.g., `spec:mock_fleet`) upgrades every contender referencing it simultaneously via congruence closure.
- **Pre-Spawn & Pre-Merge Safety Planes:** Statically catches `slot-mismatch`, `role-violation`, `deadlock`, `unprojectable-branch`, `inactive-goal-lease`, `inactive-spec-submit`, overlapping file hunks (`patch-conflict`), and worktree contract disagreements (`gluing-obstruction`) before workers waste tokens.
- **Conservative Provenance & Liquid SLAs:** Propagates idempotent `(max, min)` K-semiring provenance (zero noisy-OR correlation inflation), compositional `latency` / `memory` / `throughput` interval bounds, and draft-inclusive performance SLA failure diagnostics.
- **Cycle Algebra & Zero-Starvation Compression:** First-class `SupersedePlan`, `RetractArtifact`, `TagExploreArtifact`, `RegisterInterface` (Proven Interface Map), and fixed-budget `render_compact(1500)` guaranteeing every active hazard bit is rendered with 0% frontier starvation.
- **Pi + Subzero Multi-Agent Integration:** Modular Pi extension providing 12 ergonomic tools, `/egg` inspection, zero-token post-compaction state cards, and zero-token `subzero:turn-settled` lease cleanup.

## Repository Layout

```text
egg-mind/
├── Cargo.toml
├── README.md
├── kernel/
│   ├── core.egg                  # Planes 1–3: Trust/taint, typed refinement e-graph, HTN & OpenBestOf
│   └── extensions.egg            # Planes 4–7 + v6: Protocol, patch/sheaf, K-semiring, liquid SLAs, D&C, plan reachability
├── src/
│   ├── lib.rs                    # Public crate root & re-exports
│   ├── types.rs                  # Core domain enums, TyExpr, TermExpr, Pred, DSL parser
│   ├── base.rs                   # Base event log state & core goal/artifact structures
│   ├── engine.rs                 # Full engine: events, typed interning, stratified tick(), CostModel, budgeted render_compact
│   └── bin/
│       └── egg_mind.rs           # Production `egg_mind` CLI binary
├── tests/
│   ├── core_suite.rs             # Planes 1–3 core trust, typing, epistemics & HTN/OpenBestOf suite
│   ├── v5_planes_suite.rs        # Planes 4–6 protocol, patch/sheaf, K-semiring, liquid SLA & dogfood suite
│   ├── divide_conquer_suite.rs   # Plane 7 DecomposeSpec, leaf frontier & CostModel suite
│   ├── replay_and_v6_suite.rs    # v6 Cycle Algebra, budgeted render_compact & 235-prefix replay suite
│   └── fixtures/
│       └── q_fleet_235.jsonl     # Real 235-event multi-day swarm replay fixture
├── extensions/
│   └── pi/
│       ├── package.json
│       ├── index.mjs             # Pi extension entry point (12 tools, /egg command, lifecycle hooks)
│       ├── lib/
│       │   ├── state.mjs         # Sidecar state, handle pruning, interface cards, post-compaction card
│       │   ├── dsl.mjs           # Term/Type/Goal DSL parsing & staged composite validation
│       │   └── runner.mjs        # Binary resolution & atomic CLI execution helpers
│       └── test.mjs              # Node integration test suite for the Pi extension
└── docs/
    ├── OLOG.md                   # Complete v6 Ontology + Algebra specification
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
# Rust engine, algebra, divide-and-conquer, and 235-prefix replay tests
cargo test --release --offline

# Pi extension unit & lifecycle tests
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

### 4. Launch with Pi + Subzero

Load the Pi extension in your target project repository (pointing `EGG_MIND_BIN` to the compiled `egg_mind` binary):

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
| **[`docs/OLOG.md`](./docs/OLOG.md)** | Formal v6 **Ontology + Algebra** specification: all 11 sorts, typed relations, Planes 1–7 + v6 Cycle Algebra, soundness invariants, stratified fixed-point schedule, and congruence-closure walkthrough. |
| **[`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md)** | How the **Rust + `egglog 3.0.0` Engine**, **Modular Pi Extension**, and **Multi-Agent Swarm Topology** fit together across git worktrees and compaction boundaries. |
| **[`docs/CLI_AND_TOOLS.md`](./docs/CLI_AND_TOOLS.md)** | Exact reference for every `egg_mind` CLI subcommand, Term DSL syntax, all 12 Pi tools, `/egg` command, and an end-to-end swarm workflow cheat sheet. |
| **[`docs/FORENSICS_AND_DESIGN.md`](./docs/FORENSICS_AND_DESIGN.md)** | Empirical engineering history from `test-egg` (v4) through the 10-idea lab (v5.0), `q-fleet-egg` post-mortem (v5.1), and the v6 235-prefix replay benchmark (77% starvation -> 0% starvation). |
