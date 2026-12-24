# Loopy

Loopy is a working-memory engine for multi-agent coding and data-science runs in Pi and Subzero. It stores every workflow event in an append-only JSONL log (`.egg-memory/state.jsonl`), compiles that log in Rust with `egglog 3.0.0`, and outputs a deterministic working-memory summary under 1,500 characters so long sessions do not lose track of tasks after context compaction.

> **Naming note:** Loopy was previously named Egg Mind. The compiled Rust binary (`egg_mind`), Pi tools (`egg_*`), slash command (`/egg`), bundled skill folders (`skills/egg-mind-*`), environment variables (`EGG_MIND_BIN`), and workspace state folder (`.egg-memory/`) keep those names so existing scripts and benchmarks continue to work.

## Get up and running in 5 minutes

### 1. Check prerequisites

You need Node.js 20+, Rust (`cargo`), Pi (`@earendil-works/pi-coding-agent`), and Subzero (if you run multi-agent swarms).

```bash
node -v        # v20 or newer
cargo --version # install from https://rustup.rs if missing
pi --version
```

### 2. Install Loopy in Pi

Install directly from the `pi` deployment branch:

```bash
pi install git:github.com/qoherent/loopy@pi
```

During installation, `postinstall` compiles the native `egg_mind` binary (`bin/egg_mind-<platform>-<arch>`) for your OS and CPU and registers two global skills in Pi: `/skill:egg-mind-seed` and `/skill:egg-mind-coordinator`.

If you prefer to work from a local clone:

```bash
git clone https://github.com/qoherent/loopy.git
cd loopy
cargo build --release --bin egg_mind
```

Then launch Pi in any target repository with the extension loaded:

```bash
EGG_MIND_BIN=/path/to/loopy/target/release/egg_mind \
  pi -e /path/to/loopy/extensions/pi/index.mjs
```

### 3. Connect Subzero worker roles once

Open Pi in your project and run:

```text
/egg setup
```

`/egg setup` verifies that your `egg_mind` binary works and prints the exact file paths for your machine. Copy those paths into:
- `~/.agents/subzero.yaml` (one-time global config registering the extension)
- `.agents/subzero.yaml` in your project (defines the `explorer`, `builder`, and `critic` roles)

Full copy-paste templates are in [docs/USAGE.md](./docs/USAGE.md#2-installation-and-first-time-setup) and [`extensions/pi/examples/`](./extensions/pi/examples/).

### 4. Run your first task

Inside Pi, use three slash commands:

1. **Scope the work:** `/egg seed` (or point it at existing docs, code, or data, such as `/egg seed check docs/requirements.md and data/`). Loopy asks short domain questions and writes `.agents/egg-mind/seed.md` and `.agents/egg-mind/kickoff.md` without modifying your project's `README.md`.
2. **Start the coordinator in a fresh context:** run `/new`, then `/egg start`.
3. **Check live progress at zero LLM tokens:** run `/egg` at any point to print the current `< 1,500`-character frontier and active worker leases.

See [docs/USAGE.md](./docs/USAGE.md) for a step-by-step walkthrough, examples of `/egg` output, and troubleshooting.

## How Loopy works

Multi-agent runs usually fail at coordination boundaries: a coordinator forgets what finished after compaction, two workers edit the same file, or a builder marks its own broken code as passing. Loopy prevents these failures in four ways:

- **Earned two-tier trust:** Artifacts move from `Draft (0)` to `Tested (1)` to `Proven (2)` only after mechanical checks pass and an independent reviewer (`critic != author`, enforced via Subzero's `SUBZERO_AGENT_NAME`) approves them. Taint and staleness propagate across `uses` dependencies by facet.
- **Typed divide-and-conquer:** Coarse specs split into typed `Compose`, `And`, or `App` leaf graphs (`DecomposeSpec`). Proving a shared dependency (such as `spec:mock_fleet`) upgrades every contender that references it through congruence closure.
- **Pre-spawn and pre-merge checks:** The Rust kernel catches `slot-mismatch`, `role-violation`, `deadlock`, `unprojectable-branch`, `inactive-goal-lease`, `inactive-spec-submit`, overlapping file hunks (`patch-conflict`), and worktree contract disagreements (`gluing-obstruction`) before workers spend tokens.
- **Fixed-budget compression:** `render_compact(1500)` renders hazards first, then the active frontier, then SLAs and proven interfaces. Every active hazard bit is guaranteed to appear in the 1,500-character snapshot.
- **Data-science and ML guards (Plane 8):** Separates multi-seed replicate envelopes (`RecordReplicateEval`, `Pred::MinSeeds`, `Pred::MaxSpread`) from deterministic point intervals (`RecordEvalPerf`), enforces metric roles (`Gold`, `Proxy`, `Diagnostic`, `noise_floor`, `min_sweep_points`), accepts proven negative results (`ResolveHyp`), leases exclusive GPUs (`AcquireResource`), updates SLA bounds in place (`SetSla`), and deduplicates evidence lineage into `effective_n`.
- **Pi and Subzero hooks:** Provides 13 Pi tools, 5 role skills (`seed`, `coordinator`, `explorer`, `builder`, `critic`), role-specific invariant prompts injected only when `.egg-memory/` is active, Turn-0 post-compaction state cards, `/egg` commands, and zero-token lease cleanup on `subzero:turn-settled`.

## Quick CLI test (no LLM required)

You can test the Rust engine directly on a temporary event log in 30 seconds:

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

$BIN "$LOG" next-step 1500
```

## Running tests

```bash
# Rust engine, algebra, divide-and-conquer, and 235/300/440/342-event replay tests
cargo test --release --offline

# Pi extension unit and lifecycle tests (11 suites)
EGG_MIND_BIN=./target/release/egg_mind node extensions/pi/test.mjs
```

To rebuild and publish the `pi` deployment branch from `main`:

```bash
npm run release:pi:publish
```

## Repository layout

```text
loopy/
├── Cargo.toml
├── package.json                       # Root Pi package manifest (extension + parent skills)
├── README.md
├── skills/
│   ├── egg-mind-seed/SKILL.md         # Interactive scoping -> .agents/egg-mind/{seed.md,kickoff.md}
│   ├── egg-mind-coordinator/SKILL.md  # Coordinator playbook (Build-to-Spec DAG, Bakeoff, Plane-8 DS/ML)
│   ├── egg-mind-explorer/SKILL.md     # Read-only explorer worker contract
│   ├── egg-mind-builder/SKILL.md      # Isolated worktree builder worker contract
│   └── egg-mind-critic/SKILL.md       # Independent critic and multi-seed evaluator contract
├── kernel/
│   └── egg_mind.egg                   # Unified egglog 3.0.0 kernel (Planes 1-8, 7b, 6c)
├── src/
│   ├── lib.rs                         # Crate root and re-exports
│   ├── types.rs                       # Domain enums, TyExpr, TermExpr, Pred, DSL parser
│   ├── base.rs                        # Shared event/state schema and goal/artifact structs
│   ├── engine.rs                      # EggMind, EggEvent, EggSnapshot, tick(), CostModel, render_compact
│   └── bin/
│       └── egg_mind.rs                # Native `egg_mind` CLI binary
├── tests/
│   ├── trust_and_refinement.rs        # Planes 1-3: trust, taint, typed refinement, HTN, OpenBestOf
│   ├── protocol_and_sheaf.rs          # Planes 4-6: protocol/slots, patch/sheaf, K-semiring, liquid SLAs
│   ├── divide_conquer.rs              # Plane 7: DecomposeSpec, leaf/integrate frontiers, CostModel
│   ├── cycles_and_replay.rs           # Cycle Algebra, Plane 7b, render_compact, 235/300/440/342 replay
│   ├── data_science_algebra.rs        # Plane 8: metric roles, replicates, ResolveHyp, compute pools
│   └── fixtures/                      # Real swarm replay logs (q_fleet_235/300/440, minitorch_342)
├── extensions/
│   └── pi/
│       ├── index.mjs                  # Pi extension entry point (13 tools, /egg, hooks)
│       ├── examples/                  # Starter global-subzero.yaml and project-subzero.yaml
│       ├── lib/                       # state.mjs, dsl.mjs, runner.mjs, prompts.mjs
│       └── test.mjs                   # 11-suite Node integration test suite
└── docs/
    ├── USAGE.md                       # Step-by-step setup and daily workflow guide
    ├── CLI_AND_TOOLS.md               # `egg_mind` CLI, DSL syntax, and Pi tool reference
    ├── ARCHITECTURE.md                # 3-layer engine, Pi extension, and worktree topology
    ├── OLOG.md                        # Formal v0.7.0 ontology and algebra specification (Planes 1-8)
    └── FORENSICS_AND_DESIGN.md        # Dogfood post-mortems and 235-prefix replay benchmarks
```

## Documentation

| Document | Contents |
| --- | --- |
| [`docs/USAGE.md`](./docs/USAGE.md) | Step-by-step setup, Subzero wiring, `/egg seed` to `/egg start` walkthrough, SE and ML recipes, snapshot decoding, and troubleshooting. |
| [`docs/CLI_AND_TOOLS.md`](./docs/CLI_AND_TOOLS.md) | Exact reference for every `egg_mind` CLI command, Term DSL syntax, all 13 Pi tools, `/egg` commands, and workflow examples. |
| [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) | How the Rust `egglog 3.0.0` engine, Pi extension sidecars, and Subzero git worktrees interact across compactions. |
| [`docs/OLOG.md`](./docs/OLOG.md) | Formal specification of all 11 sorts, typed relations, Planes 1–8, Cycle Algebra, soundness invariants, and the stratified execution schedule. |
| [`docs/FORENSICS_AND_DESIGN.md`](./docs/FORENSICS_AND_DESIGN.md) | Real swarm failure post-mortems from v4 through v6 and the 235-prefix replay results (77% starvation reduced to 0%). |
