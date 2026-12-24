# Loopy usage guide (v0.7.1)

This guide walks through installing Loopy, wiring it to Pi and Subzero, running your first multi-agent task, reading the status output, and fixing common errors.

> **Why commands still say `egg`:** Loopy was previously named Egg Mind. The Rust binary (`egg_mind`), Pi tools (`egg_*`), slash command (`/egg`), bundled skills (`skills/egg-mind-*`), and log directory (`.egg-memory/`) keep those names for backwards compatibility.

## 1. When to use Loopy (and when to skip it)

| Use Loopy | Use plain Pi instead |
| --- | --- |
| Multi-module libraries, services, or systems that take hours and cross multiple context compactions | 5–15 minute single-file bugfixes or small edits |
| Problems where 2–3 distinct architectures or model families should compete on measurable SLAs | Mechanical tasks with one clear implementation |
| Data science and ML runs that require strict split hygiene, multi-seed stability, leakage checks, and valid negative findings | One-off exploratory scripts or ad-hoc queries |

## 2. Installation and first-time setup

### Prerequisites

Confirm these tools work in your terminal before installing:

```sh
node -v          # Node.js 20 or newer
cargo --version  # Rust toolchain (install from https://rustup.rs if missing)
pi --version     # Pi coding agent (@earendil-works/pi-coding-agent)
```

For multi-agent swarms (separate `explorer`, `builder`, and `critic` workers), you also need Subzero installed in Pi.

### Option A: Install from the `pi` deployment branch (recommended)

```sh
pi install git:github.com/qoherent/loopy@pi
```

The `postinstall` script compiles the native binary at `bin/egg_mind-<platform>-<arch>` for your OS and CPU, and registers two global skills in Pi:
- `/skill:egg-mind-seed`: turns a chat idea, spec doc, codebase, or dataset into a seed and launch prompt
- `/skill:egg-mind-coordinator`: runs the multi-agent coordinator workflow

If you installed Rust after running `pi install`, rebuild the binary once from the installed package directory with `npm run build:bin` (or set `EGG_MIND_BIN=/path/to/egg_mind`).

### Option B: Run from a local git clone

Use this option when developing Loopy itself or running benchmarks against a feature branch:

```sh
# 1. Clone and compile the native binary once
git clone https://github.com/qoherent/loopy.git
cd loopy
cargo build --release --bin egg_mind

# 2. Launch Pi inside your target project
cd /path/to/your-project
EGG_MIND_BIN=/path/to/loopy/target/release/egg_mind \
  pi -e /path/to/loopy/extensions/pi/index.mjs \
     -e /path/to/subzero/dist-pi-package/dist/pi-extension.js
```

### Wire Subzero roles once

Start Pi and run:

```text
/egg setup
```

`/egg setup` checks that your `egg_mind` binary is executable and prints the exact paths on your machine. Add them to two Subzero config files:

1. **Global `~/.agents/subzero.yaml`** (do this once per machine so any project can reference `egg-mind` by name):

```yaml
hosts:
  pi:
    named_extensions:
      egg-mind: /path/to/loopy/extensions/pi/index.mjs
```

2. **Project `.agents/subzero.yaml`** (put this in each repository where you run swarms; see [`extensions/pi/examples/project-subzero.yaml`](../extensions/pi/examples/project-subzero.yaml) for a full copy):

```yaml
require_agent: true

await:
  heartbeat: 600

skills:
  egg-mind-explorer: /path/to/loopy/skills/egg-mind-explorer
  egg-mind-builder:  /path/to/loopy/skills/egg-mind-builder
  egg-mind-critic:   /path/to/loopy/skills/egg-mind-critic

agents:
  explorer:
    description: Read-only researcher and data/code auditor.
    extensions: [egg-mind]
    skills: [egg-mind-explorer]
    tools: [read, bash, egg_inspect, egg_interfaces, egg_submit, egg_observe]
    idle_timeout: 900
    max_turns: 70
    max_tokens: 20000000
    tier: small

  builder:
    description: Implements one focused leaf module in an isolated git worktree; cannot self-verify.
    workspace: worktree
    extensions: [egg-mind]
    skills: [egg-mind-builder]
    tools: [read, edit, write, bash, egg_inspect, egg_interfaces, egg_submit, egg_observe, egg_decompose]
    idle_timeout: 1200
    max_turns: 100
    max_tokens: 40000000
    tier: medium

  critic:
    description: Independent verifier and benchmark evaluator; runs tests, multi-seed evals, and audits.
    extensions: [egg-mind]
    skills: [egg-mind-critic]
    tools: [read, bash, egg_inspect, egg_interfaces, egg_verify, egg_observe]
    idle_timeout: 1200
    max_turns: 80
    max_tokens: 30000000
    tier: medium
```

Notice two intentional guardrails in that config:
- `builder` has no `egg_verify` tool, and Subzero sets `SUBZERO_AGENT_NAME` on every worker. The Rust kernel rejects self-verification (`critic == author`), so a builder cannot mark its own code `Proven`.
- `egg_next_step` is omitted from all worker `tools` lists. Only the coordinator reads the global frontier so workers do not loop polling state.

*(If you run an older Subzero build before `0.2.0-preview.3`, omit `await`, `idle_timeout`, `max_turns`, and `max_tokens`.)*

## 3. Your first run in 3 commands

Loopy does not modify your project's `README.md` and does not require a special `SEED_IDEA.md` file. Start from a chat prompt, an existing requirements doc, existing code, or a dataset.

### Step 1: Scope the task with `/egg seed`

```text
/egg seed
```

Or pass files, code paths, or goals right away:

```text
/egg seed check docs/requirements.md and data/
```

```text
/egg seed optimize src/router/ to keep p95 latency under 15 ms with pytest green
```

`/skill:egg-mind-seed` inspects your workspace first, then asks 1–3 plain-language questions per turn with recommended defaults until ambiguities are settled (or until you say "that's enough, draft it"). You do not write any Loopy DSL or SLA syntax by hand. It writes two files inside your repo:
- `.agents/egg-mind/seed.md`: human-readable specification (shared harness, feasibility gate, SLAs, anti-gaming rules)
- `.agents/egg-mind/kickoff.md`: launch prompt for the coordinator

### Step 2: Launch the coordinator with `/egg start`

Start a clean coordinator context window (recommended):

```text
/new
/egg start
```

You can also run `/egg start` in the same session, or point at another file with `/egg start path/to/kickoff.md`. `/egg start` loads `.agents/egg-mind/kickoff.md` and starts the coordinator automatically.

As the coordinator runs, Loopy stores all state in `.egg-memory/state.jsonl` (with lightweight JSON sidecars beside it) and spawns `explorer`, `builder`, and `critic` workers in isolated git worktrees.

### Step 3: Monitor progress anytime at zero tokens

| Command | What it does |
| --- | --- |
| `/egg` or `/egg status` | Prints the current `<= 1,500`-char working-memory snapshot and active lease handles (uses 0 LLM tokens) |
| `/egg setup` | Checks the native `egg_mind` binary and prints exact `subzero.yaml` paths |
| `/egg seed [idea/paths]` | Starts interactive `/skill:egg-mind-seed` scoping |
| `/egg start [path]` | Starts the coordinator from `.agents/egg-mind/kickoff.md` |
| `/egg init <idea>` | Manually creates a fresh `.egg-memory/state.jsonl` |
| `/egg reset` | Deletes `.egg-memory/state.jsonl` and sidecars to start over |
| `/egg help` | Prints the command, tool, and skill summary |

## 4. Two end-to-end workflows

### Workflow A: Software engineering and systems projects

For a closed specification (such as implementing a library against an existing test suite), `/skill:egg-mind-coordinator` builds a staged Build-to-Spec DAG without an unnecessary bakeoff. For open-ended architecture or optimization work, it runs a 2–3 contender bakeoff:

1. **Initialize (`egg_init` and `egg_plan_workflow`):** Declares shared specs (`mock_env : Unit -> Env`, `integrated_app : Unit -> VerifiedApp`), target SLAs (including inclusive upper bounds via `op: "le"` such as `timeout_rate_pct <= 0.0`), and workflow steps (`explore` or `parallel_explore`, optional `best_of`, `refine`/`require`, and `want_dep`).
2. **Parallel exploration (`explorer` + `critic`):** Explorers write reports under `.agents/reports/` and submit them with `kind: "report"` and `topic`. Independent critic approval (`pass_critic`) closes each explore gate automatically.
3. **Shared harness and Oracle Feasibility Gate:** One `builder` implements the test or benchmark harness (`kind: "harness"`). Before any contender is scored, a `critic` must verify that an idealized oracle satisfies every active SLA simultaneously (`egg_verify(..., oracle_verified: true, oracle_evidence: "...")`). The coordinator merges the proven harness into `main` so every contender inherits it via congruence closure.
4. **Divide-and-conquer leaves (`builder` + `critic`):** The coordinator breaks work into small leaves (`<= 250–400 LOC`, `<= 3` files each) via `egg_decompose` or `egg_add_contender`, claims handles with `egg_lease`, and dispatches builders in isolated worktrees using `subzero_await(..., wait_for: "any")`. Builders call `egg_interfaces()` first to read proven upstream signatures. Critics audit each leaf and either pass (`pass_both` / `eval_perf`) or reject (long feedback spills to `.egg-memory/rejections/<art_id>.md`).
5. **Integrate, settle, and stop:** Once all leaves of a contender or spec are `Proven`, `egg_next_step` promotes the outer spec to `integrate`. The coordinator merges proven branches with `git merge --no-ff`, settles `egg_close(action="close_choice")` if running a bakeoff, verifies the final integration, discards finished worktrees, and stops once `Root status` is `Done`.

### Workflow B: Data science and ML research (Plane 8)

Workflow A applies here too, plus five Plane-8 safeguards for empirical ML experiments:

1. **Metric roles and noise floor (`egg_init.metrics` / `egg_plan(action="declare_metric")`):** Mark primary evaluation metrics as `gold` (with an empirical `noise_floor`) and training monitors (such as `knn_top1` or `train_loss`) as `proxy`. Running `best_of` on a `proxy` metric raises a `[proxy-choice-metric]` error immediately. When top contenders are separated by less than `noise_floor`, Loopy prints a `DS Warnings` notice.
2. **Split and leakage gate (`oracle_verified: true`):** The shared `eval_harness` freezes splits matching the data structure (temporal, group-disjoint, or stratified), runs leakage checks (such as a shuffled-target check), and records a simple baseline score.
3. **Multi-seed replicate envelopes (`egg_verify(action="eval_replicate")`):** Critics record each seed or fold with `replicate_key: "seed=42"` and `run_id`. Loopy tracks the `[min, max]` envelope across unique seeds without raising false `perf-contradicted` errors, and uses the conservative worst-case bound for `OpenBestOf`. Adding `{ metric, op: "min_seeds", value: 3 }` and `{ metric, op: "max_spread", value: 0.03 }` to `sla_checks` blocks single-seed or unstable claims.
4. **Valid negative results (`resolve_hyp`):** For open questions ("does feature group X improve validation score?"), use `{ kind: "resolve_hyp", claim, scope, min_tier: 2 }` in `egg_plan_workflow`. Unlike `gate`, `resolve_hyp` completes to `Done` on either Tier-2 support or Tier-2 refutation.
5. **Exclusive GPU leasing and `effective_n`:** Pass `resource_pool: "gpu0", pool_capacity: 1` on `egg_lease(action="assign")` when concurrent training runs would distort timings (`subzero:turn-settled` releases the pool automatically; exceeding capacity raises `[resource-contention]`). Pass `run_id`, `seed`, and `split_hash` on `egg_observe(action="record_evidence")` and inspect deduplicated `effective_n` via `egg_inspect`.

## 5. Reading the `/egg` snapshot

Every snapshot fits inside 1,500 characters and prints blockers first so important errors are never cut off.

Example output:

```text
# Unified v6 Egglog Mind (17.2 ms)
- Root status : **Active** (`(HtnTask "router_v1")`) | hazards=0b000001

## Active Frontier
- leaves    : ["spec:qa_telemetry", "spec:qa_scheduler"]
- verify    : {("mock_fleet_v1", "spec:mock_fleet" [needs: critic])}

## SLAs
- Unmet: `p95_ms` <= 25.00, `speedup` >= 1.25

## Lease Handles
- leaf:qa_telemetry | leaf:qa_scheduler
```

### Decoding `hazards=0bXXXXXX`

| Bit | Mask | Meaning |
| --- | --- | --- |
| Bit 0 | `0b000001` | Open work remains in the active frontier |
| Bit 1 | `0b000010` | Epistemic or performance contradiction (such as two conflicting point `eval_perf` values on the same artifact) |
| Bit 2 | `0b000100` | Type error, signature mismatch, or infeasible liquid SLA |
| Bit 3 | `0b001000` | Pre-merge patch conflict or sheaf gluing obstruction |
| Bit 4 | `0b010000` | Protocol error (`inactive-goal-lease`, `inactive-spec-submit`, `proxy-choice-metric`, `resource-contention`, or role/slot violation) |
| Bit 5 | `0b100000` | Closed choice blocked on unproven leaves or failing predicates |

### Snapshot sections

- **Blocked Closed Choices:** Lists the contender handle (`contender:<choice>:<approach>`) and the exact unproven leaf or failing predicate (for example, `fails MaxSpread(auc, 0.03): spread=0.379`).
- **Active Frontier:** Actionable queues (`explore`, `leaves`, `integrate`, `verify`, `revise`, `leases`, `conflicts`, `orphans`).
- **SLAs and DS Warnings:** Met, unmet, and failed SLA bounds plus any `within-noise-floor` warnings.
- **Proven Interfaces:** Compact `[exports]` and file paths for proven modules (query full signatures with `egg_interfaces()`).
- **Lease Handles:** Short handles (`explore:*`, `leaf:*`, `contender:*`, `want_dep:*`, `hyp:*`) ordered by active frontier priority.

## 6. Compactions, inspection, and environment variables

- **Automatic post-compaction state card:** When Pi compacts a long coordinator session, Loopy injects a `<= 1,500`-char state card before Turn 0 with the current git branch/SHA, live frontier, proven interfaces, and delegation rules.
- **Automatic role invariants:** Silent (0 tokens) in repos without `.egg-memory/`. Once `.egg-memory/state.jsonl` exists or inside a Subzero worker, Loopy appends a static ~130–160 token role block (`coordinator`, `explorer`, `builder`, or `critic`).
- **Inspect through tools, not raw JSONL:** Use `egg_inspect({ section, art_id, spec })` to read spilled rejection notes (`.egg-memory/rejections/*.md`), SLA/replicate ledgers, `effective_n`, active flaws, and artifact lineage.
- **Immutable artifact IDs:** After a rejection, submit a new ID (`<id>_r2`, `<id>_r3`) and link it with `egg_observe({ action: "supersede", old_art, new_art })`. Spawn a fresh `critic` (`key: "critic:<art_id>_r2"`) rather than resuming an old multi-turn critic session.
- **Multi-cycle redesigns:** Retire an earlier plan cleanly with `egg_plan_workflow({ plan_id: "cycle_2", supersedes_plan_id: "cycle_1", ... })` so stale handles are pruned.

### Environment variables

| Variable | Purpose |
| --- | --- |
| `EGG_MIND_BIN` | Override the path to the native `egg_mind` binary |
| `EGG_DISABLE_COMPACT_CARD=1` | Disable automatic post-compaction state cards |
| `EGG_DISABLE_PROMPT_INJECT=1` | Disable automatic role-aware invariant prompt injection |

## 7. Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| `egg_mind binary not found` | Run `npm run build:bin` inside the installed Loopy package (or `cargo build --release --bin egg_mind` in a local clone), or set `EGG_MIND_BIN`. Verify with `/egg setup`. |
| `dom mismatch` or `cod mismatch` on `egg_submit` | The submitted `dom`/`cod` did not match the declared spec signature. Omit `dom` and `cod` on `egg_submit` to inherit them automatically from the spec. |
| `[proxy-choice-metric]` | `OpenBestOf` targets a metric declared as `Proxy` or `Diagnostic`. Switch `best_of` to a `Gold` metric. |
| `[resource-contention]` | More active workers hold a `resource_pool` than `pool_capacity`. Wait for `subzero_await` / `ReleaseWorker` before launching the next GPU worker. |
| `[inactive-spec-submit]` or `[inactive-goal-lease]` | A worker targeted a step gated behind unfinished prerequisites (such as `want_dep` before `best_of` settled). Check `/egg` to see which step is currently active. |
| `TOCTOU violation: artifact '<id>' already registered` | Artifact IDs are immutable. Submit `<id>_r2` and call `egg_observe(action="supersede")`. |
| Worktree builder cannot find `.venv/bin/pytest` | Git worktrees exclude gitignored `.venv/`. Run `${SUBZERO_PROJECT_ROOT:-.}/.venv/bin/pytest` (or `uv run pytest`). |
| Need exact tool schemas or CLI subcommands | Read [CLI_AND_TOOLS.md](./CLI_AND_TOOLS.md) and [OLOG.md](./OLOG.md). |
