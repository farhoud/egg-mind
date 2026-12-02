# egg-mind Pi Extension (`egg-mind-pi`)

Modular Pi extension backed by the native Rust **`egg_mind`** binary (egglog 3.0) for host-agnostic algebraic e-graph memory, Divide-and-Conquer task decomposition, active-cycle lease handles, proven interface maps, and zero-token `subzero` swarm coordination.

## Architecture

```text
extensions/pi/
├── index.mjs                  # Pi extension entry point (12 tools, lifecycle hooks, /egg command, DSL re-exports)
├── lib/
│   ├── dsl.mjs                # Input validators, TermExpr/UnifiedGoal builders, composite stage validator, size advisories
│   ├── state.mjs              # Workspace root resolution, .egg-memory/ sidecars, JSONL event readers, handle pruning
│   └── runner.mjs             # Binary resolution, egg_mind runner, lease resolver, 1,500-char snapshot & compaction cards
├── examples/
│   ├── global-subzero.yaml    # Global ~/.agents/subzero.yaml example registering `egg-mind`
│   └── project-subzero.yaml   # Project .agents/subzero.yaml role-separated swarm config
├── package.json
└── test.mjs                   # 6 self-contained end-to-end integration test suites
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

Use `/egg`, `/egg init <idea>`, or `/egg reset` inside Pi for zero-token status inspection and lifecycle management.

### 3. Multi-Agent Swarm Usage with `subzero`

Register `egg-mind` in `~/.agents/subzero.yaml` (see [examples/global-subzero.yaml](./examples/global-subzero.yaml)):

```yaml
hosts:
  pi:
    named_extensions:
      egg-mind: /Users/farhoud/Workspace/egg-mind/extensions/pi/index.mjs
```

Then assign role-separated tools per agent in `.agents/subzero.yaml` (see [examples/project-subzero.yaml](./examples/project-subzero.yaml)):
- **`explorer`**: read-only research (`egg_next_step`, `egg_submit`, `egg_observe`)
- **`builder`**: isolated git worktree (`egg_next_step`, `egg_submit`, `egg_observe`, `egg_decompose`, `egg_interfaces`) — cannot self-verify
- **`critic`**: independent reviewer/evaluator (`egg_next_step`, `egg_verify`, `egg_observe`, `egg_interfaces`)

## Tools (12)

| Tool | Purpose |
| :--- | :--- |
| `egg_init` | Initialize `.egg-memory/state.jsonl` with typed specs and SLAs via atomic `append-batch` |
| `egg_plan_workflow` | Attach sequential/parallel workflows (`explore`, `parallel_explore`, `best_of`, `refine`, `require`, `want_dep`, `gate`) with optional `supersedes_plan_id` |
| `egg_add_contender` | Register monolithic or multi-stage Divide-and-Conquer contenders (`shared_deps`, `stages`, `combinator`) |
| `egg_decompose` | Split any coarse spec into typed leaf stages (`compose` or `and`) mid-run |
| `egg_plan` | Low-level `define_spec`, `watch`, `set_sla`, `supersede_plan`, `add_refinement`, `add_candidate` |
| `egg_submit` | Register immutable artifacts with optional `kind`, `topic`, `exports`, `implements`, `uses`, `perf_metrics` |
| `egg_verify` | Record `pass_mech`, `pass_critic`, `pass_both`, `eval_perf`, or compact `reject` (spills >120 chars to `report_path`) + harness `oracle_verified` gate |
| `egg_observe` | Epistemic updates: `observe_ext`, `assume_commute`, `drop_commute`, `record_evidence`, `flag_flaw`, `supersede`, `retract` |
| `egg_lease` | Assign or release e-class worker leases using compact handles (`leaf:*`, `explore:*`, `contender:*`, `want_dep:*`) |
| `egg_close` | Transition `explore_done`, `close_choice`, `close_htn`, `cap_branch`, `uncap_branch` |
| `egg_next_step` | Saturate e-graph and render a non-starving `<= 1500`-char canonical snapshot with prioritized lease handles |
| `egg_interfaces` | Query compact (`<= 1500`-char) Proven Interface Map cards registered via `egg_submit({ exports })` |

## Lifecycle Hooks & Environment Variables

- **`session_compact` + `before_agent_start`**: Injects a zero-token `<= 1500`-char post-compaction state card (git branch/SHA, live snapshot, proven interfaces, tool hints, coordinator guardrail). Set `EGG_DISABLE_COMPACT_CARD=1` to disable.
- **`subzero:turn-settled`**: Logs worker settle audits to `.egg-memory/settles.jsonl`, auto-releases worker leases, and auto-caps branches after repeated non-transient failures.

## Verification

```sh
# Syntax check all modules
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/index.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/lib/dsl.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/lib/state.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/lib/runner.mjs
node --check /Users/farhoud/Workspace/egg-mind/extensions/pi/test.mjs

# Run all 6 self-contained test suites
npm --prefix /Users/farhoud/Workspace/egg-mind/extensions/pi test
```
