# Loopy Pi extension (`egg-mind-pi`)

Pi extension backed by the native Rust `egg_mind` binary (`egglog 3.0.0`, v0.7.1) for algebraic e-graph working memory, divide-and-conquer task decomposition, Plane-8 data-science and replicate algebra, active-cycle lease handles, proven interface maps, and zero-token Subzero swarm coordination.

> **Naming note:** Loopy was previously named Egg Mind. Tool names (`egg_*`), the slash command (`/egg`), binary name (`egg_mind`), and state folder (`.egg-memory/`) keep their original identifiers for compatibility.

## Module layout

```text
extensions/pi/
├── index.mjs                  # Pi extension entry point (13 tools, Turn-0 context card, prompt injection, /egg command)
├── lib/
│   ├── dsl.mjs                # Input validators, TermExpr/UnifiedGoal builders, composite stage validator
│   ├── state.mjs              # Workspace root resolution, .egg-memory/ sidecars, JSONL readers, handle pruning
│   ├── runner.mjs             # Binary resolution, egg_mind runner, lease resolver, egg_interfaces, egg_inspect, compaction cards
│   └── prompts.mjs            # Role-aware cache-stable invariant prompts (`coordinator`, `explorer`, `builder`, `critic`)
├── examples/
│   ├── global-subzero.yaml    # Global ~/.agents/subzero.yaml example registering `egg-mind`
│   └── project-subzero.yaml   # Project .agents/subzero.yaml role-separated swarm config (`require_agent: true` + `skills:`)
├── package.json               # Pi package manifest exposing `./index.mjs` and `../../skills`
└── test.mjs                   # 11 self-contained integration test suites
```

## Binary resolution

`lib/runner.mjs` resolves the `egg_mind` binary in this order:
1. `process.env.EGG_MIND_BIN` (if set)
2. `<PKG_ROOT>/bin/egg_mind-<platform>-<arch>` (packaged `postinstall` build)
3. `<EXT_DIR>/bin/egg_mind` (if present)
4. `<PKG_ROOT>/target/release/egg_mind` (`cargo build --release` output)
5. `<PKG_ROOT>/target/debug/egg_mind` (`cargo build` fallback)

## Setup

### 1. Build `egg_mind`

```sh
cd /path/to/loopy
cargo build --release --bin egg_mind
```

### 2. Standalone Pi usage

Load the extension directly in Pi:

```sh
pi -e /path/to/loopy/extensions/pi/index.mjs
```

Inside Pi, use `/egg`, `/egg setup`, `/egg seed [idea/paths]`, `/egg start [kickoff.md]`, `/egg init <idea>`, or `/egg reset` to configure paths, scope tasks into `.agents/egg-mind/{seed.md,kickoff.md}`, launch the coordinator, and inspect state.

### 3. Multi-agent swarm usage with Subzero

Register the extension in `~/.agents/subzero.yaml` (see [examples/global-subzero.yaml](./examples/global-subzero.yaml)):

```yaml
hosts:
  pi:
    named_extensions:
      egg-mind: /path/to/loopy/extensions/pi/index.mjs
```

Then assign role-separated tools and worker skills per agent in `.agents/subzero.yaml` (see [examples/project-subzero.yaml](./examples/project-subzero.yaml), with `require_agent: true`; `egg_next_step` is coordinator-only so workers cannot poll global frontier state):
- **`explorer`** (`egg-mind-explorer` skill): read-only research (`egg_interfaces`, `egg_inspect`, `egg_submit`, `egg_observe`)
- **`builder`** (`egg-mind-builder` skill): isolated git worktree (`egg_interfaces`, `egg_inspect`, `egg_submit`, `egg_observe`, optional `egg_decompose`); cannot self-verify
- **`critic`** (`egg-mind-critic` skill): independent reviewer and evaluator (`egg_interfaces`, `egg_inspect`, `egg_verify`, `egg_observe`)

## Tools (13)

| Tool | Purpose |
| :--- | :--- |
| `egg_init` | Initialize `.egg-memory/state.jsonl` with typed specs, SLAs, and Plane-8 `metrics` declarations (`role: "gold"\|"proxy"\|"diagnostic"`, `noise_floor`, `min_sweep_points`) via atomic `append-batch` |
| `egg_plan_workflow` | Attach sequential or parallel workflows (`explore`, `parallel_explore`, `resolve_hyp`, `best_of`, `refine`, `require` with `ge`/`le`/`lt`/`min_seeds`/`max_spread`, `want_dep`, `gate`) with optional `supersedes_plan_id` |
| `egg_add_contender` | Register monolithic or multi-stage divide-and-conquer contenders (`shared_deps`, `stages`, `combinator`, `sla_checks`) |
| `egg_decompose` | Split any coarse spec into typed leaf stages (`compose` or `and`) mid-run |
| `egg_plan` | Low-level `define_spec`, `watch`, `set_sla`, `declare_metric`, `supersede_plan`, `add_refinement`, `add_candidate` |
| `egg_submit` | Register immutable artifacts with optional `kind`, `topic`, `exports` (`[{file, symbols, signature?}]`), `implements` (validates explicit `dom`/`cod` against declared specs, auto-omits on `kind: "report"` + `topic`), `uses` (auto-upgrades same-spec revisions to non-breaking `SupersedeArtifact`), and `perf_metrics` |
| `egg_verify` | Record `pass_mech`, `pass_critic`, `pass_both`, deterministic `eval_perf` (`hi` defaults to `lo`), stochastic multi-seed `eval_replicate` (`value`, `replicate_key`, `run_id`), or compact `reject` (spills >120 chars to `report_path`) + harness `oracle_verified` gate |
| `egg_observe` | Epistemic updates: `observe_ext`, `assume_commute`, `drop_commute`, `record_evidence` (with optional `(run_id, seed, split_hash)` lineage), `flag_flaw`, `supersede`, `retract` |
| `egg_lease` | Assign or release e-class worker leases using compact handles (`leaf:*`, `explore:*`, `contender:*`, `want_dep:*`, `resolve_hyp:*`) + optional exclusive compute-pool leasing (`resource_pool`, `pool_capacity`, auto-released on `ReleaseWorker` / `subzero:turn-settled`) |
| `egg_close` | Transition `explore_done`, `close_choice`, `close_htn`, `cap_branch`, `uncap_branch` |
| `egg_next_step` | Saturate the e-graph and render a non-starving `<= 1500`-char canonical snapshot with prioritized lease handles, `[proxy-choice-metric]` / `[resource-contention]` proto-errors, and noise-floor warnings |
| `egg_interfaces` | Query budgeted (`<= 4500`-char, per-entry capped) Proven Interface Map cards matching `spec_name`, `implements`, or `art_id` prefix, with automatic draft fallback and `include_unproven` support |
| `egg_inspect` | Read-only inspection of rejection notes (`.egg-memory/rejections/*.md`), SLA/`eval_perf`/replicate envelopes and noise-floor warnings, active flaws, evidence with deduplicated `effective_n`, and full artifact pass/supersede lineage |

## Lifecycle hooks and environment variables

- **`session_compact` + `context` + `before_agent_start` (Turn-0 state card):** Injects a zero-token `<= 1500`-char post-compaction state card before Turn 0 (via `pi.sendMessage` when idle, or Pi's `context` hook mid-loop with `before_agent_start` fallback and no duplicates). Set `EGG_DISABLE_COMPACT_CARD=1` to disable.
- **`before_agent_start` (role-aware invariant injection):** Silent in workspaces without `.egg-memory/` (0 tokens added). When `.egg-memory/state.jsonl` exists or inside a Subzero worker, appends a cache-stable ~120–160 token role block (`coordinator`, `explorer`, `builder`, `critic`). Set `EGG_DISABLE_PROMPT_INJECT=1` to disable.
- **`subzero:turn-settled`:** Logs worker settle audits to `.egg-memory/settles.jsonl`, releases worker leases automatically, and caps branches after repeated non-transient failures.

## Verification

```sh
# Syntax check all modules
node --check /path/to/loopy/extensions/pi/index.mjs
node --check /path/to/loopy/extensions/pi/lib/dsl.mjs
node --check /path/to/loopy/extensions/pi/lib/state.mjs
node --check /path/to/loopy/extensions/pi/lib/runner.mjs
node --check /path/to/loopy/extensions/pi/lib/prompts.mjs
node --check /path/to/loopy/extensions/pi/test.mjs

# Run all 11 Pi integration test suites
npm --prefix /path/to/loopy/extensions/pi test

# Run Rust engine and 235/300/440/342-event replay fixtures
cargo test --release --offline --manifest-path /path/to/loopy/Cargo.toml
```
