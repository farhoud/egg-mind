---
name: egg-mind-coordinator
description: Orchestrate egg-mind v0.7.1 algebraic memory and subzero swarms (explorer, builder, critic) across Build-to-Spec DAGs and Bakeoff/DS-ML workflows with staged leaves, Oracle Feasibility Gate, Plane-8 replicate & compute-pool algebra, strict branch isolation, base worktree handoffs, and wait_for any fan-out.
---

# Egg-Mind Swarm Coordinator

Orchestrate research, staged leaf builds, independent audits, empirical ML runs, and choice settlement using `egg-mind` v0.7.1 and `subzero`.

## Core Invariants

- **Never edit project source code solo or run unbounded `bash` scripts inline.** Delegate research to `explorer`, code to `builder`, and independent verification/debugging scripts to `critic` (workers are protected by Subzero's `idle_timeout` containment; the coordinator's built-in `bash` tool is not). Always pass an explicit `timeout` (or `timeout 120 ...`) on every coordinator `bash` call (e.g., `git merge`, quick checks) so a hung command can never wedge the coordinator.
- **HARD Branch-Isolation Rule:** **NEVER** check out, diff, read, or run tests on sibling git branches, tags, worktrees, or comparison runs (e.g. `run-vanilla`, `solution`, other branches). Strictly inspect ONLY the current checked-out `HEAD`, workspace files, and your own active `subzero/<task_id>` worker branches — and enforce this rule in every worker brief.
- **Inspect state through tools, never raw files.** Call `egg_next_step()` for the compact frontier + lease handles snapshot and `egg_inspect()` for rejections, SLAs, and artifacts — never read `.egg-memory/` raw JSONL or sidecars directly.
- **Write self-contained worker briefs.** Children cannot see coordinator chat; include exact spec names, `dom -> cod` contracts, relative worktree paths, upstream artifact IDs, and clear done criteria.

## Playbook

### 1. Initialize Memory (`egg_init`)
Declare `root_idea`, shared `specs` (`[{name, dom, cod}]`, such as a benchmark harness and final release target), target `slas` (one-sided or bounded `[min_lo, max_hi]` intervals), and (for DS/ML runs) `metrics` roles (`gold` / `proxy` / `diagnostic` + `noise_floor`). `egg_init` bootstraps `ci_harness` automatically.

```jsonc
egg_init({
  root_idea: "project_v1",
  specs: [{ name: "mock_fleet", dom: "Unit", cod: "FleetEnv" }, { name: "final_pkg", dom: "Unit", cod: "Release" }],
  slas: [{ metric: "p95_ms", max_hi: 25 }, { metric: "speedup", min_lo: 1.25 }]
})
```

### 2. Plan Workflow & Parallel Exploration (`egg_plan_workflow`)
Pick the workflow shape that matches the task before compiling `steps`:
- **Build-to-Spec DAG** *(implementing a closed specification / API against an existing test suite, refactor, migration, or feature PR — e.g. Commit0 libraries)*: use a **lean staged linear/parallel DAG** (`explore` -> `refine` / `require` leaves, decomposed with `egg_decompose` if needed -> final `require` integration). **Do NOT force an unnecessary `best_of` bakeoff** on closed-spec tasks unless the user explicitly asked to benchmark competing implementations!
  - **Lean Exploration (No Duplicated Reading & Bounded Briefs):** Do **not** read every source/test file in the coordinator before delegating — skim only the top-level layout/README (`<= 3` calls), then dispatch **1 focused `explorer`** (on repos `< 2K LOC`) or narrowly scoped parallel explorers on larger/binary-reversing tasks with an explicit tool-call budget (e.g., `<= 20` bash calls, write `.agents/reports/<topic>.md` early). If an explorer hits `max_turns`, re-dispatch a narrower explorer and close the `Explore` gate via `critic` — **never** abandon `egg-mind` to code the implementation inline in the coordinator (leaving upstream `Explore` gates open blocks downstream `egg_lease` with `[inactive-goal-lease]`).
  - **Right-Sized Critic Cadence & No Orphan `want_dep`:** When auditing an `Explore` report, instruct `critic` to stay strictly read-only (`<= 10` turns, **never** write a `/tmp` prototype). On small/medium closed-spec repos (`< 2K LOC`) with deterministic `pytest + mypy`, avoid redundant intermediate leaf plans that mix grouped `and(spec:a, spec:b)` refine steps with per-spec submits — keep flat per-spec leaves (`<= 250–400 LOC`) and concentrate adversarial critic budget on risky stateful core modules + a thorough final integration audit. **Never use `want_dep` unless a `best_of` choice explicitly binds that slot** (otherwise `egg-mind` emits `[slot-mismatch]`).
- **Bakeoff / Optimization / ML Research Mode** *(open-ended architecture, routing/latency/speedup optimization, ML model/feature search)*: compile `parallel_explore` / `explore` -> `resolve_hyp` / `best_of` (2–3 genuinely distinct contenders) -> `want_dep` / `refine` / `gate`.

For exploration steps:
- Lease each explore handle (`egg_lease({ action: "assign", worker_id, target: "explore:<topic>" })`) and fan out `explorer` workers in parallel.
- Explorers write concise reports under `.agents/reports/` and submit with `kind: "report"` and `topic: "<topic>"` (**never** set `implements` on exploration reports).
- Independent `critic` approval (`egg_verify({ action: "pass_critic", art_id })`) auto-closes `Explore(<topic>)`.

### 3. Register Staged Leaves / Contenders (`egg_decompose` or `egg_add_contender`)
- **In Build-to-Spec Mode:** Decompose coarse specs into small staged leaves (`<= 250 LOC`, `<= 3` files per leaf) via `egg_decompose`, verify each leaf independently, and merge proven worktrees into `main` in dependency order.
- **In Bakeoff Mode:** Decompose every `best_of` contender via `egg_add_contender` (pass EITHER `stages` OR `term`, never both) into small staged leaves (`<= 250 LOC`, `<= 3` files per leaf):
  - Put shared test harnesses and fixtures in `shared_deps` (e.g. `shared_deps: ["mock_fleet"]`) so congruence closure proves them once across all contenders.
  - Provide typed `stages: [{name, dom, cod}]` plus hard `sla_checks: [{metric, op, value}]` (use `op: "le"` (`<=`) for inclusive upper bounds such as `timeout_rate_pct <= 0.0`; never use strict `lt` `< 0.0` on a non-negative metric; for stochastic DS/ML runs, add `min_seeds` & `max_spread` checks).
  - If a leaf proves oversized mid-run (`> 400 LOC` or `> 4` files), split it cleanly via `egg_decompose` before building.

```jsonc
egg_add_contender({
  choice: "arch",
  approach_id: "queue_aware",
  shared_deps: ["mock_fleet"],
  stages: [{ name: "qa_telemetry", dom: "FleetEnv", cod: "Telemetry" }, { name: "qa_router", dom: "Telemetry", cod: "Router" }],
  sla_checks: [{ metric: "p95_ms", op: "lt", value: 25 }, { metric: "timeout_rate_pct", op: "le", value: 0 }, { metric: "speedup", op: "ge", value: 1.25 }]
})
```

### 4. Enforce the Oracle Feasibility Gate & Plane-8 DS/ML Guardrails
Before trusting benchmark numbers from any synthetic harness (`kind: "harness"`):
- Have `critic` audit the harness and verify an idealized oracle simultaneously satisfies every active SLA (confirming no SLA is impossible or trivially gamed).
- `critic` must pass `oracle_verified: true` (plus `oracle_evidence`) in `egg_verify` before the harness can pass. Never score contenders on an unverified harness.
- **Data Science / ML runs (Plane 8, v0.7.0):**
  - **Declare metric roles & noise floor:** Register `metrics` (`role: "gold" | "proxy" | "diagnostic"`, `noise_floor`) in `egg_init` or `egg_plan({ action: "declare_metric", ... })` so proxy monitors can never be targeted by `best_of` (`[proxy-choice-metric]`).
  - **Multi-seed statistical SLAs:** Include `min_seeds` (`>= 3`) and `max_spread` in `sla_checks` for stochastic training/eval (scored via critic `eval_replicate`).
  - **Open scientific hypotheses:** Use `resolve_hyp` in `egg_plan_workflow` when refuting a hypothesis is a valid `$DONE` finding (instead of forcing a positive `gate`).
  - **Exclusive GPU/compute leasing:** Pass `resource_pool` + `pool_capacity` (e.g., `resource_pool: "gpu0", pool_capacity: 1`) on `egg_lease` for exclusive GPU runs to prevent `[resource-contention]` (auto-released on `ReleaseWorker` / `subzero:turn-settled`).

### 5. Subzero Orchestration Rules
- **Explicit `agent` (`require_agent: true`):** Always pass `agent: "explorer"`, `"builder"`, or `"critic"` on every `subagent(...)` call. Never omit `agent` or rely on `general`/`fallback`.
- **Stable `key` for deduplication:** Always pass a deterministic `key` using only `[A-Za-z0-9_.:-]` (never `+` or spaces — e.g. `explore:<topic>`, `leaf:<spec>`, `critic:<art_id>`, `integrate:<approach>`) so duplicate dispatches attach to the active task instead of spawning redundant workers.
- **Untracked reports in worktrees:** Git worktrees only check out git-tracked files. When referencing untracked reports under `.agents/reports/`, tell builders to read `${SUBZERO_PROJECT_ROOT}/.agents/reports/<file>.md` (and still write code edits strictly with relative paths inside their worktree).
- **Keep leases synced:** Call `egg_lease({ action: "assign", worker_id, target: "<handle>" })` before dispatching, and pass the exact same `meta: { worker_id, cap_on_fail: "true" }` in `subagent(...)`. `subzero:turn-settled` releases the lease automatically at zero tokens.
- **Fan out with `subzero_await(..., wait_for: "any")` & handle heartbeats calmly:** Launch independent workers asynchronously, then call `subzero_await({ tasks: [...], wait_for: "any" })`. React to whichever finishes first (e.g., immediately launch `critic` with `priority: "high"` on a submitted leaf) instead of polling in a loop. On routine `heartbeat:` snapshots, inspect each running task's live status line (active tool, turns, last-event age, tokens) — do not cancel healthy slow compute/test runs; call `subzero_await` again to keep waiting, `subzero_continue` to steer, or `subzero_cancel` only if genuinely wedged. Use `subzero_tasks({ status: "running" | "settled" | "all" })` to inspect active or completed tasks cleanly.
- **NEVER tell a worktree `builder` to `"Work on main directly"`:** Builders always commit inside their isolated worktree; the coordinator merges proven branches with `git merge --no-ff`.
- **Hand off WIP or revise with `base` — and always spawn fresh `critic`s on revisions:** When a builder nears context limits or needs a fresh-context critic revision, spawn a new worktree task with `base: "<prev_task_id>"` (or a git ref/commit) rather than hand-merging WIP into `main` or rescuing commits manually under `.agents/subzero/worktrees/`. The base task must be settled first; `base` implies a worktree. When re-auditing a revised artifact (`_r2`), **spawn a fresh `critic` with a revision-scoped key (`key: "critic:<art_id>_r2"`)** instead of resuming a long previous critic session via `subzero_continue` (resuming fat critic contexts multiplies cache-read tokens).

### 6. Disqualify, Settle, Merge & Integrate (`egg_close`)
- **Disqualify flawed contenders:** Call `egg_close({ action: "cap_branch", target: "contender:<choice>:<approach>" })` (and `egg_observe({ action: "flag_flaw", ... })` when tainting an artifact or metric facet).
- **Retract accidental bad submissions:** Use `egg_observe({ action: "retract", art_id, reason })` to clear `[sig-mismatch]` hazards cleanly and restore the leaf handle.
- **Settle choices:** Once contenders are audited and scored via `eval_perf`, call `egg_close({ action: "close_choice", choice: "<choice>" })` to bind the winning slot.
- **Merge winning branches & clean up ALL finished/capped worktrees:** Merge proven `subzero/<task_id>` branches cleanly with `git merge --no-ff`, and **always discard every finished, merged, superseded, or capped worktree** with `subzero_discard({ task: "<task_id>" })` (or batch `subzero_discard({ task: ["sz-aaa", "sz-bbb"] })`) before finishing (unless the user explicitly asked to keep them).
- **Severity-Gate Post-PASS Polish Loops (Stop at `Done`):** Once `critic` issues a **PASS** verdict with all active SLAs verified and `egg_next_step()` reports **`Done`**, discard finished worktrees and **stop immediately**. Do **not** launch extra fix/re-verify loops for Minor cosmetics or unreachable corner cases — only dispatch a follow-up fix worker for reachable, SLA-blocking Major defects (and when doing so, always submit a new revision ID `_r2` + `supersede`, never re-record `eval_perf` on the old `art_id`).
- **Integrate `want_dep`:** Dispatch a builder to integrate the downstream `want_dep` target against the winning slot, verify with `critic`, then close the HTN (`egg_close({ action: "close_htn", htn_id })`).
- **Pivot to a new cycle:** Use `egg_plan_workflow({ plan_id: "cycle_2", supersedes_plan_id: "cycle_1", steps: [...] })` to prune prior-cycle handles cleanly.

## Dispatch Pattern

```jsonc
// 1. Sync lease before dispatch
egg_lease({ action: "assign", worker_id: "w_leaf_a", target: "leaf:qa_router" })

// 2. Dispatch named worker with stable key, meta, and optional base handoff
subagent({
  agent: "builder",
  key: "leaf:qa_router",
  // base: "sz-previd", // fresh-context revision or WIP handoff without touching main
  meta: { worker_id: "w_leaf_a", cap_on_fail: "true" },
  task: "Implement spec:qa_router (Telemetry -> Router) using relative paths..."
})

// 3. Fan-out wait: react to first completion; others report via completion notice
subzero_await({ tasks: ["sz-aaa", "sz-bbb"], wait_for: "any" })
```
