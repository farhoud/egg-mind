# egg-mind Pi Extension (`egg-mind-pi`)

Modular Pi extension backed by the native Rust **`egg_mind`** binary (egglog 3.0, **v0.7.1**) for host-agnostic algebraic e-graph memory, Divide-and-Conquer task decomposition, Plane-8 empirical data-science & replicate algebra, active-cycle lease handles, proven interface maps, and zero-token `subzero` swarm coordination.

## Architecture

```text
extensions/pi/
├── index.mjs                  # Pi extension entry point (13 tools, Turn-0 context card, prompt injection, /egg command)
├── lib/
│   ├── dsl.mjs                # Input validators, TermExpr/UnifiedGoal builders, composite stage validator
│   ├── state.mjs              # Workspace root resolution, .egg-memory/ sidecars, JSONL readers, handle pruning & resolution
│   ├── runner.mjs             # Binary resolution, egg_mind runner, lease resolver, egg_interfaces (draft fallback), egg_inspect (lineage + effective_n) & compaction cards
│   └── prompts.mjs            # Role-aware cache-stable invariant prompt injection (`coordinator`, `explorer`, `builder`, `critic`)
├── examples/
│   ├── global-subzero.yaml    # Global ~/.agents/subzero.yaml example registering `egg-mind`
│   └── project-subzero.yaml   # Project .agents/subzero.yaml role-separated swarm config (`require_agent: true` + `skills:`)
├── package.json               # Pi package manifest exposing `./index.mjs` and `../../skills`
└── test.mjs                   # 11 self-contained end-to-end integration test suites
```

## Binary Resolution

`lib/runner.mjs` resolves the `egg_mind` binary in order:
1. `process.env.EGG_MIND_BIN` (if set)
2. `<EXT_DIR>/bin/egg_mind` (if present)
3. `<EXT_DIR>/../../target/release/egg_mind` (default `cargo build --release` output)
4. `<EXT_DIR>/../../target/debug/egg_mind` (fallback `cargo build` output)

## Setup

### 1. Build `egg_mind`

```sh
cd /Users/farhoud/Workspace/egg-mind
cargo build --release
```

### 2. Standalone Pi Usage

Load the extension directly in Pi:

```sh
pi -e /Users/farhoud/Workspace/egg-mind/extensions/pi/index.mjs
```

Use `/egg`, `/egg seed [idea/paths]`, `/egg start [kickoff.md]`, `/egg init <idea>`, or `/egg reset` inside Pi for interactive seed discovery (`.agents/egg-mind/{seed.md,kickoff.md}`), zero-copy-paste coordinator launch, status inspection, and lifecycle management.

### 3. Multi-Agent Swarm Usage with `subzero`

Register `egg-mind` in `~/.agents/subzero.yaml` (see [examples/global-subzero.yaml](./examples/global-subzero.yaml)):

```yaml
hosts:
  pi:
    named_extensions:
      egg-mind: /Users/farhoud/Workspace/egg-mind/extensions/pi/index.mjs
```

Then assign role-separated tools and worker skills per agent in `.agents/subzero.yaml` (see [examples/project-subzero.yaml](./examples/project-subzero.yaml), with `require_agent: true`; `egg_next_step` is coordinator-only so workers never poll global frontier state):
- **`explorer`** (`egg-mind-explorer` skill): read-only research (`egg_interfaces`, `egg_inspect`, `egg_submit`, `egg_observe`)
- **`builder`** (`egg-mind-builder` skill): isolated git worktree (`egg_interfaces`, `egg_inspect`, `egg_submit`, `egg_observe`, optional `egg_decompose`) — cannot self-verify
- **`critic`** (`egg-mind-critic` skill): independent reviewer/evaluator (`egg_interfaces`, `egg_inspect`, `egg_verify`, `egg_observe`)

## Tools (13)

| Tool | Purpose |
| :--- | :--- |
| `egg_init` | Initialize `.egg-memory/state.jsonl` with typed specs, SLAs, and Plane-8 `metrics` declarations (`role: "gold"\|"proxy"\|"diagnostic"`, `noise_floor`, `min_sweep_points`) via atomic `append-batch` |
| `egg_plan_workflow` | Attach sequential/parallel workflows (`explore`, `parallel_explore`, `resolve_hyp` for valid proven negative/null findings, `best_of`, `refine`, `require` with `ge`/`le`/`lt`/`min_seeds`/`max_spread`, `want_dep`, `gate`) with optional `supersedes_plan_id` |
| `egg_add_contender` | Register monolithic or multi-stage Divide-and-Conquer contenders (`shared_deps`, `stages`, `combinator`, `sla_checks` supporting `ge`/`le`/`lt`/`min_seeds`/`max_spread`) |
| `egg_decompose` | Split any coarse spec into typed leaf stages (`compose` or `and`) mid-run |
| `egg_plan` | Low-level `define_spec`, `watch`, `set_sla`, `declare_metric` (`Gold \| Proxy \| Diagnostic`, `noise_floor`, `min_sweep_points`), `supersede_plan`, `add_refinement`, `add_candidate` |
| `egg_submit` | Register immutable artifacts with optional `kind`, `topic`, `exports` (`[{file, symbols, signature?}]`), `implements` (auto-omitted on `kind: "report"` + `topic` to prevent `[inactive-spec-submit]`), `uses` (same-spec revisions auto-upgraded to non-breaking `SupersedeArtifact`), `perf_metrics` |
| `egg_verify` | Record `pass_mech`, `pass_critic`, `pass_both`, deterministic `eval_perf` (point values accepted: `hi` defaults to `lo`), stochastic multi-seed `eval_replicate` (`value`, `replicate_key`, `run_id`), or compact `reject` (spills >120 chars to `report_path`) + harness `oracle_verified` gate |
| `egg_observe` | Epistemic updates: `observe_ext`, `assume_commute`, `drop_commute`, `record_evidence` (with optional `(run_id, seed, split_hash)` lineage against pseudo-replication), `flag_flaw`, `supersede`, `retract` |
| `egg_lease` | Assign or release e-class worker leases using compact handles (`leaf:*`, `explore:*`, `contender:*`, `want_dep:*`, `resolve_hyp:*`) + optional exclusive compute-pool leasing (`resource_pool`, `pool_capacity`, auto-released on `ReleaseWorker` / `subzero:turn-settled`) |
| `egg_close` | Transition `explore_done`, `close_choice`, `close_htn`, `cap_branch`, `uncap_branch` |
| `egg_next_step` | Saturate e-graph and render a non-starving `<= 1500`-char canonical snapshot with prioritized lease handles, `[proxy-choice-metric]` / `[resource-contention]` proto-errors, and noise-floor warnings |
| `egg_interfaces` | Query budgeted (`<= 4500`-char, per-entry capped) Proven Interface Map cards matching `spec_name`, `implements`, or `art_id` prefix, with automatic draft fallback / `include_unproven` support |
| `egg_inspect` | Read-only inspection of rejection notes (`.egg-memory/rejections/*.md`), SLA/`eval_perf`/replicate envelopes & noise-floor warnings, active flaws, evidence with deduplicated `effective_n`, and full artifact pass/supersede lineage |

## Lifecycle Hooks & Environment Variables

- **`session_compact` + `context` + `before_agent_start` (Turn-0 State Card)**: Injects a zero-token `<= 1500`-char post-compaction state card immediately before Turn 0 (via `pi.sendMessage` when idle, or via Pi's `context` hook mid-loop with `before_agent_start` fallback and zero duplicates). Set `EGG_DISABLE_COMPACT_CARD=1` to disable.
- **`before_agent_start` (Role-Aware Invariant Injection)**: Strictly silent in workspaces without `.egg-memory/` (zero tokens added). When `.egg-memory/state.jsonl` exists or inside a `subzero` worker, appends a cache-stable ~120–160 token role-specific invariant block (`coordinator`, `explorer`, `builder`, `critic`). Set `EGG_DISABLE_PROMPT_INJECT=1` to disable.
- **`subzero:turn-settled`**: Logs worker settle audits to `.egg-memory/settles.jsonl`, auto-releases worker leases, and auto-caps branches after repeated non-transient failures.

## Verification

```sh
# Syntax check all modules
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/index.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/lib/dsl.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/lib/state.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/lib/runner.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/lib/prompts.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/test.mjs

# Run all 11 self-contained Pi test suites
npm --prefix /Users/farhoud/Workspace/egg-mind/extensions/pi test

# Run Rust engine & 235/300/440/342-event replay fixtures (including q_fleet_440.jsonl & minitorch_342.jsonl)
cargo test --release --offline --manifest-path /Users/farhoud/Workspace/egg-mind/Cargo.toml
```
