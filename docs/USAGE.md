# Egg Mind Usage Guide (`v0.7.0`)

A practical guide for developers and data scientists using **Egg Mind** with **Pi** and **Subzero** to run coherent, multi-hour engineering and ML research workflows.

---

## 1. When to Use Egg Mind (and When Not To)

| Use Egg Mind | Skip Egg Mind (Use Vanilla Pi) |
| --- | --- |
| Multi-module libraries, services, or systems that span hours and multiple compactions | Quick 5–15 minute single-file bugfixes or small edits |
| Open-ended problems where 2–3 genuinely different architectures or model families should compete on measurable SLAs | Purely mechanical tasks with one obvious edit |
| Data science / ML campaigns requiring strict split hygiene, multi-seed stability, leakage checks, and valid negative findings | One-off exploratory scripts or ad-hoc SQL/CLI queries |

---

## 2. Installation & First-Time Setup

### Prerequisites
- **Node.js >= 20**
- **Rust `cargo`** ([rustup.rs](https://rustup.rs)) — used once to compile the native `egg_mind` binary (`egglog 3.0.0`)
- **Pi** (`@earendil-works/pi-coding-agent`) + **Subzero** (for multi-agent swarms)

### Option A: Install from the `pi` Deployment Branch (Recommended)

```sh
pi install git:github.com/farhoud/egg-mind@pi
```

`postinstall` automatically compiles `bin/egg_mind-<platform>-<arch>` for your OS/CPU and registers two global parent skills in Pi:
- `/skill:egg-mind-seed` — interactive idea/doc/code/dataset → seed & kickoff builder
- `/skill:egg-mind-coordinator` — autonomous multi-agent coordinator playbook

*(If Rust was installed after `pi install`, run `npm run build:bin` inside the installed package folder or set `EGG_MIND_BIN=/path/to/egg_mind`.)*

### Option B: Load Directly from a Local Checkout (Ideal for Dev or A/B Testing)

```sh
# 1. Build native binary once
cd /path/to/egg-mind
cargo build --release --offline --bin egg_mind

# 2. Launch Pi in any target repository (cleanly isolated from global Pi settings)
cd /path/to/your-project
pi -e /path/to/egg-mind/extensions/pi/index.mjs \
   -e /path/to/subzero/dist-pi-package/dist/pi-extension.js
```

### Wire Subzero Roles Once (Global + Per-Project)

Inside Pi, run:

```text
/egg setup
```

`/egg setup` checks that your native binary exists and prints the exact paths for your machine:

1. **Global `~/.agents/subzero.yaml`** (register the `egg-mind` named extension once):
   ```yaml
   hosts:
     pi:
       named_extensions:
         egg-mind: /path/to/egg-mind/extensions/pi/index.mjs
   ```
2. **Project `.agents/subzero.yaml`** (enforce role separation + mount worker skills):
   ```yaml
   require_agent: true

   skills:
     egg-mind-explorer: /path/to/egg-mind/skills/egg-mind-explorer
     egg-mind-builder:  /path/to/egg-mind/skills/egg-mind-builder
     egg-mind-critic:   /path/to/egg-mind/skills/egg-mind-critic

   agents:
     explorer:
       description: Read-only researcher and data/code auditor.
       extensions: [egg-mind]
       skills: [egg-mind-explorer]
       tools: [read, bash, egg_next_step, egg_interfaces, egg_inspect, egg_submit, egg_observe]
       tier: small

     builder:
       description: Implements ONE focused leaf module in an isolated git worktree; cannot self-verify.
       workspace: worktree
       extensions: [egg-mind]
       skills: [egg-mind-builder]
       tools: [read, edit, write, bash, egg_next_step, egg_interfaces, egg_inspect, egg_submit, egg_observe]
       tier: medium

     critic:
       description: Independent verifier and benchmark evaluator; runs tests, multi-seed evals, and audits.
       extensions: [egg-mind]
       skills: [egg-mind-critic]
       tools: [read, bash, egg_next_step, egg_interfaces, egg_inspect, egg_verify, egg_observe]
       tier: medium
   ```

> **Why role separation matters:** `builder` does not have `egg_verify`, and `subzero` stamps tamper-proof `SUBZERO_AGENT_NAME` on every worker. The Rust kernel rejects self-verification (`critic == author`) algebraically—a builder can never mark its own work `Proven`.

---

## 3. Daily Workflow (3 Slash Commands, Zero Copy-Paste)

Egg Mind never pollutes your project's `README.md` and never requires a specially named `SEED_IDEA.md`. Start from whatever you already have: a chat idea, an existing PRD/plan doc, an existing codebase to improve, or a dataset.

### Step 1 — Design the Spec & Kickoff with `/egg seed`

```text
/egg seed
```
or point directly at existing files, code, or datasets:
```text
/egg seed check docs/requirements.md and data/
```
```text
/egg seed optimize src/router/ to cut p95 latency below 15 ms while keeping pytest green
```

What happens:
- `/skill:egg-mind-seed` inspects your workspace first (docs, code, tests, datasets) and asks **1–3 plain-language domain questions per turn** with concrete recommended defaults until all load-bearing ambiguities are settled (or you say *"that's enough, draft it"*).
- You never have to specify Olog types, `RequireTerm`, `want_dep`, or SLA boundary syntax—it compiles all of that silently into two hidden files:
  - `.agents/egg-mind/seed.md` — clean human-readable spec (shared harness, feasibility gate, SLAs, anti-gaming guardrails)
  - `.agents/egg-mind/kickoff.md` — coordinator launch prompt

### Step 2 — Launch the Autonomous Swarm with `/egg start`

For a clean coordinator context window (recommended):

```text
/new
/egg start
```

*(Or run `/egg start` immediately in the same session, or `/egg start path/to/custom-kickoff.md`.)*

`/egg start` reads `.agents/egg-mind/kickoff.md` and launches the coordinator automatically via Pi—zero copy-paste.

### Step 3 — Monitor & Manage Anytime at Zero Tokens

| Command | Effect |
| --- | --- |
| `/egg` or `/egg status` | Prints the live `<= 1,500`-char working-memory snapshot and active lease handles (0 LLM tokens) |
| `/egg setup` | Verifies the native binary and prints exact `subzero.yaml` paths |
| `/egg seed [idea/paths]` | Starts interactive `/skill:egg-mind-seed` discovery |
| `/egg start [path]` | Launches coordinator from `.agents/egg-mind/kickoff.md` |
| `/egg init <idea>` | Manually initializes an empty `.egg-memory/state.jsonl` |
| `/egg reset` | Clears `.egg-memory/state.jsonl` and sidecars to start fresh |
| `/egg help` | Shows command, tool, and skill summary |

---

## 4. Two End-to-End Recipes

### Recipe A — Software Engineering & Systems Projects

Typical lifecycle driven by `/skill:egg-mind-coordinator`:

1. **Initialize (`egg_init` + `egg_plan_workflow`):**
   - Declares shared harness spec (`mock_env : Unit -> Env`), final delivery spec (`integrated_app : Unit -> VerifiedApp`), and target SLAs (supports one-sided bounds like `tests_passed >= 10`, `timeout_rate_pct <= 0.0` via `op: "le"`, `p95_overhead_ms <= 25`).
   - Plans `parallel_explore` (3–4 orthogonal research lenses) → `best_of` (primary metric) → `want_dep` (final integration depends on the winning contender).
2. **Parallel Exploration (`explorer` + `critic`):**
   - Explorers write concise design reports under `.agents/reports/` and submit with `kind: "report"` + `topic`. Critic verification auto-closes each explore topic.
3. **Shared Verification Harness + Oracle Feasibility Gate:**
   - One `builder` builds the self-contained test/benchmark harness (`kind: "harness"`).
   - `critic` proves an idealized oracle satisfies all SLAs simultaneously (`egg_verify(..., oracle_verified: true, oracle_evidence: "...")`).
   - Coordinator merges the proven harness into `main` so every contender worktree inherits it via congruence closure.
4. **Divide-and-Conquer Leaves (`builder` + `critic`):**
   - Coordinator registers 2–3 genuinely distinct contenders (`egg_add_contender` with `shared_deps` and 2–3 focused `stages`, `<= 250–400 LOC` each).
   - Dispatches one `builder` per `leaf:<stage>` handle using `subagent({ agent: "builder", key: "...", meta: { worker_id } })` + `subzero_await(..., wait_for: "any")`.
   - Builders call `egg_interfaces()` first to read proven upstream signatures and commit inside their worktree (using `base: "<prev_task_id>"` for fresh-context continuations).
   - Critics run tests (`pass_both` / `eval_perf` / `reject` with automatic spill to `.egg-memory/rejections/`).
5. **Integrate, Settle & Ship:**
   - Once all leaves of a contender are `Proven`, `egg_next_step` moves its outer spec to `integrate`.
   - Coordinator merges proven leaves, integrates and cross-benchmarks contenders on common geometry, settles `egg_close(action="close_choice")` (disqualifying flawed contenders with `cap_branch` on `contender:<choice>:<approach>`), integrates the winner into `want_dep`, and verifies until `Root status : Done`.

### Recipe B — Data Science & ML Research (`v0.7.0` Plane 8)

All of Recipe A applies, plus five Plane-8 primitives that prevent classic ML research failure modes:

1. **Metric Roles & Noise Floor (`egg_init.metrics` / `egg_plan(action="declare_metric")`):**
   - Mark downstream evaluation metrics as `gold` (with an empirical `noise_floor`) and training monitors (like `knn_top1` or `ssl_loss`) as `proxy`.
   - Trying to run `best_of` on a `proxy` metric triggers a hard `[proxy-choice-metric]` protocol error before workers waste compute.
   - If the top two contenders' margin falls below `noise_floor`, Egg Mind surfaces an explicit `DS Warnings` alert.
2. **Baseline & Leakage Feasibility Gate (`oracle_verified: true`):**
   - Shared `eval_harness` freezes splits matching data structure (temporal, group/pass-disjoint, or stratified—never leaky random splits), runs automated leakage checks (e.g., shuffled-target sanity check), and establishes a verified simple baseline floor.
3. **Multi-Seed Replicate Envelopes (`egg_verify(action="eval_replicate")` + `min_seeds` / `max_spread`):**
   - Instead of collapsing stochastic runs into 1 seed, critics submit each seed/fold with `replicate_key: "seed=42"` and `run_id`.
   - Egg Mind computes the empirical `[min, max]` envelope across unique seeds (never triggering false `perf-contradicted`) and uses the conservative worst-case bound for `OpenBestOf`.
   - `sla_checks` with `{ metric, op: "min_seeds", value: 3 }` and `{ metric, op: "max_spread", value: 0.03 }` block 1-seed claims and seed-unstable losses automatically.
4. **Valid Negative / Null Results (`resolve_hyp` in `egg_plan_workflow`):**
   - For open scientific questions (e.g., *"Is shard X learnable?"* or *"Does source scaling beat noise?"*), use `{ type: "resolve_hyp", claim, scope, min_tier: 2 }`.
   - Unlike `gate` (which requires support), `resolve_hyp` completes to `Done` on **either** Tier-2 support **or** Tier-2 refutation, recording the proven verdict cleanly.
5. **Compute Parity & Pseudo-Replication Lineage:**
   - Pass `resource_pool: "gpu:0", pool_capacity: 1` on `egg_lease(action="assign")` when concurrent runs would distort wall-clock/step budgets (auto-released on worker settle; exceeding capacity raises `[resource-contention]`).
   - Pass `run_id`, `seed`, and `split_hash` on `egg_observe(action="record_evidence")` and audit `effective_n` via `egg_inspect` so 16 cells from 2 runs aren't mistaken for `n = 16`.

---

## 5. Reading the Working-Memory Snapshot (`/egg` / `egg_next_step`)

Every snapshot is guaranteed `<= 1,500` characters and renders sections in strict priority order so hard blockers are never truncated:

- **Header:** `Root status : Active | Done | Dead` and `hazards=0bXXXXXX` bitmask:
  - Bit 0 (`0b000001`): open work remaining
  - Bit 1 (`0b000010`): epistemic or performance contradiction
  - Bit 2 (`0b000100`): type error, signature mismatch, or infeasible liquid SLA
  - Bit 3 (`0b001000`): pre-merge patch conflict or sheaf gluing obstruction
  - Bit 4 (`0b010000`): protocol error (inactive goal, proxy choice metric, resource contention, role/slot violation)
  - Bit 5 (`0b100000`): closed choice blocked on unproven leaves or failing predicates
- **Blocked Closed Choices:** Shows the exact handle (`contender:<choice>:<approach>`) and exact failing leaf names or predicate/interval mismatch (e.g., `fails MaxSpread(auc, 0.03): spread=0.379`).
- **Active Frontier:** Actionable work queues—`explore`, `leaves`, `integrate`, `verify`, `revise`, `leases`, `conflicts`, `orphans`.
- **SLAs & DS Warnings:** Grouped met/unmet/failed SLA targets (`>=`, `<=`, `<`) plus any `within-noise-floor` warnings.
- **Proven Interfaces:** Compact `[exports]` + filenames for proven modules (query full details with `egg_interfaces()`).
- **Lease Handles:** Copy-pasteable handles (`explore:*`, `leaf:*`, `contender:*`, `want_dep:*`, `hyp:*`) prioritized by active frontier leaves.

---

## 6. Compactions, Retries, Inspection & Environment Variables

- **Post-Compaction State Card (Automatic):** When Pi compacts mid-run, Egg Mind injects a `<= 1,500`-char state card right before Turn 0 via Pi's `context` hook (git branch/SHA, live snapshot, proven interfaces, guardrails).
- **Role-Aware Invariants (Automatic):** Strictly silent (`0` tokens) in repositories without `.egg-memory/`. Once `.egg-memory/` is active (or inside a `subzero` worker), injects a cache-stable ~130–160 token invariant block tailored to `coordinator`, `explorer`, `builder`, or `critic`.
- **Never scrape `.egg-memory/` with bash/python:** Use `egg_inspect({ section, art_id, spec })` to read spilled rejection notes (`.egg-memory/rejections/*.md`), SLA/replicate ledgers, `effective_n`, active flaws, and full artifact pass/supersede lineage.
- **Immutable artifact IDs:** On revisions after rejection, bump `<id>_r2` / `<id>_r3` and link via `egg_observe({ action: "supersede", old_art, new_art })`.
- **Multi-cycle redesigns:** Retire a failed cycle cleanly with `egg_plan_workflow({ plan_id: "cycle_2", supersedes_plan_id: "cycle_1", ... })` so old handles and ghost tasks disappear cleanly.

### Environment Variables

| Variable | Purpose |
| --- | --- |
| `EGG_MIND_BIN` | Override path to native `egg_mind` binary |
| `EGG_DISABLE_COMPACT_CARD=1` | Disable automatic post-compaction state card |
| `EGG_DISABLE_PROMPT_INJECT=1` | Disable role-aware invariant prompt injection |

---

## 7. Quick Troubleshooting

| Symptom | Cause & Fix |
| --- | --- |
| `egg_mind binary not found` | Run `cd <egg-mind-pkg> && npm run build:bin` (or `cargo build --release`), or set `EGG_MIND_BIN`. Check with `/egg setup`. |
| `[proxy-choice-metric]` | `OpenBestOf` targets a metric declared as `Proxy`. Switch `best_of` to a `Gold` downstream metric. |
| `[resource-contention]` | More active workers hold a `resource_pool` than `pool_capacity`. Wait for `subzero_await` / `ReleaseWorker` before launching the next GPU run. |
| `[inactive-spec-submit]` / `[inactive-goal-lease]` | A worker targeted a spec gated behind an unfinished step (e.g., `want_dep` before `best_of` settled). Check `Blocked Closed Choices` in `/egg`. |
| `TOCTOU violation: artifact '<id>' already registered` | Artifact IDs are immutable. Submit `<id>_r2` and link with `egg_observe(action="supersede")`. |
| Worktree builder cannot find `.venv/bin/pytest` | Git worktrees exclude gitignored `.venv/`. Run `${SUBZERO_PROJECT_ROOT:-.}/.venv/bin/pytest` (or `uv run`). |
| Need exact parameter schemas or CLI syntax | See [CLI_AND_TOOLS.md](./CLI_AND_TOOLS.md) and [OLOG.md](./OLOG.md). |
