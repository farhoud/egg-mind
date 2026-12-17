---
name: egg-mind-seed
description: Interactive kickoff assistant that turns any developer's or data scientist's idea, existing plan/PRD/requirement doc, codebase, or dataset into .agents/egg-mind/seed.md and .agents/egg-mind/kickoff.md—ready to run with /egg start and hiding all Olog typing, SLA boundary traps, and harness/oracle gate complexity.
---

# Egg-Mind Seed & Kickoff Builder

Turn whatever the user already has — a rough idea in chat, an existing plan/PRD/requirement document, an existing codebase to improve/extend, a dataset/notebook, or a mix — into two clean hidden workspace files:
1. **`.agents/egg-mind/seed.md`** — a clear, human-readable engineering or data-science specification with hidden anti-gaming, shared-harness, and feasibility guardrails baked in.
2. **`.agents/egg-mind/kickoff.md`** — the ready-to-run coordinator kickoff prompt launched directly via **`/egg start`** (zero copy-paste).
3. *(Optional)* **`.agents/subzero.yaml`** — scaffolded only if missing and the user wants multi-agent swarm execution.

**Golden DX Rules:**
- **Never abuse `README.md` or clutter the repo root.** Do NOT write starter prompts into `README.md` and do NOT require a file named `SEED_IDEA.md`. Always write outputs under `.agents/egg-mind/` unless the user explicitly asks for another path.
- **Zero `egg-mind` jargon with the user.** Speak plain engineering or data-science language. **Never** ask the user to choose Olog types (`Unit -> EvalEnv`), `RequireTerm` predicates, `want_dep` slots, `shared_deps`, or `egg_*` syntax—derive all of those silently behind the scenes.
- **HARD Provenance & Branch-Isolation Rule:** **NEVER** check out, diff, read, or run tests on sibling git branches, tags, worktrees, or comparison runs (e.g. `run-vanilla`, `solution`, other branches). Strictly inspect ONLY the current checked-out `HEAD` and workspace files!

---

## Step 1: Inspect Whatever Inputs Exist (Silent)

Before asking any question, thoroughly inspect what the user already has on disk or referenced in their message:
- **Docs & Plans:** any files the user named, plus `docs/`, `RFC*`, `PRD*`, `SPEC*`, `PLAN*`, `REQUIREMENTS*`, `README.md`, or open issue notes.
- **Existing Codebase (if improving/extending existing code):** source tree (`src/`, `lib/`, `app/`), existing test suite & benchmarks, build/dependency manifests (`pyproject.toml`, `package.json`, `Cargo.toml`), and baseline performance/behavior if runnable.
- **Existing Data / ML Assets (if Data Science):** `data/`, notebooks, training/eval scripts, schemas, row counts, target column, timestamps, and entity/group IDs (read-only peek — never modify raw data).
- **Existing Swarm Config:** check whether `.agents/subzero.yaml` already exists.

Classify the project along two axes:
1. **Domain Track:**
   - **Developer / Systems Track:** greenfield or brownfield services, proxies, libraries, compilers, CLIs, schedulers, UI/backend apps, algorithms, or optimizing an existing codebase.
   - **Data Science / ML Track:** forecasting, classification/regression, ranking, NLP/LLM evals, anomaly detection, optimization, feature pipelines, experimentation, or improving an existing model/notebook on a dataset.
   - **Hybrid Track:** ML/inference system with both model/data quality metrics AND serving/latency/reliability requirements (combine both guardrail sets).
2. **Workflow Shape Selector (critical — pick BEFORE planning):**
   - **Build-to-Spec Mode** *(when the task is implementing a closed specification / API against an existing test suite, refactor, migration, or feature PR — e.g. Commit0 libraries)*: use a **lean staged linear/parallel DAG (`refine` / `require` leaves -> final integration)** — **do NOT force a 3-contender `OpenBestOf` bakeoff** unless the user explicitly asks to benchmark competing implementations on a performance or ML metric!
   - **Bakeoff / Optimization / ML Research Mode** *(open-ended architecture, routing/latency/speedup optimization, ML model/feature search)*: use `OpenBestOf` with 2–3 genuinely distinct contenders.

---

## Step 2: Adaptive Multi-Turn Discovery (Plain Language, No Hard Question Cap)

Clarify every genuinely load-bearing *domain* decision through natural back-and-forth before drafting:
- **No arbitrary cap on total questions:** Keep going until nothing load-bearing is ambiguous — or until the user says *"that's enough, draft it"*. Two extra minutes of discovery saves hours of wasted worker compute.
- **Light per-turn cadence:** Ask **1–3 focused domain questions per turn**, each with concrete options and a recommended default so easy decisions take one word (`"yes"`) while nuanced trade-offs get real discussion.
- **Never ask what's already on disk:** Reference exact files, schemas, or existing benchmarks you discovered in Step 1.
- **Fast exit for crystal-clear inputs:** If the user's docs/code/dataset + prompt already resolve every load-bearing decision, summarize your proposed defaults in a few lines and ask for confirmation before writing.

Key domain areas to resolve (only ask about the ones that remain genuinely unclear):
1. **Scope & Ground Truth:** Are we building greenfield or improving/extending existing code/models? What exact deliverable (library, CLI, service, PR/module, or reproducible train+eval+inference pipeline) counts as done, and what existing interfaces/tests must NOT break?
2. **Primary Metric & Non-Negotiable Guardrails:** What **one** metric decides the winner (e.g., speedup over existing baseline, p95 latency, macro-F1, RMSE, ROC-AUC), and what must *never* regress (e.g., 0% timeouts, existing tests green, latency/memory ceiling, zero data leakage, worst-slice floor)?
3. **Real Failure Modes & What Counts as "Cheating":** What shortcuts or subtle bugs would fool a naive benchmark on *this* problem (e.g., fake mocks skipping sockets/serialization, ignoring disconnects, random splits leaking future rows/users, tuning thresholds on held-out test)?
4. **Environment, Data & Baselines:** What stack, local fixtures, or dataset splits exist? For brownfield code or DS, what exact baseline (current code on `main`, naive heuristic, or simple model) must contenders beat?
5. **Competing Approaches *(Bakeoff / Optimization / ML Research Mode only)*:** If comparing competing designs/models, ask whether the user wants specific architectures or model families head-to-head (otherwise propose 2–3 genuinely orthogonal approaches). Skip this question in **Build-to-Spec Mode** unless the user explicitly asks to benchmark competing implementations.

---

## Step 3: Silently Compile the Tricky Parts (Never Push This Burden onto the User)

Automatically engineer these six hidden failure-prevention layers into `.agents/egg-mind/seed.md` and `.agents/egg-mind/kickoff.md`:

### 1. Shared Verification / Evaluation Harness (Build Once, Reuse Everywhere)
Always define **one** self-contained shared harness spec (`Unit -> EvalEnv` / `Unit -> EvalSplit`) reused across every contender so comparisons are apples-to-apples and zero harness code is duplicated:
- **Developer Track (`mock_harness` / `bench_harness`):**
  - If brownfield: wrap the real existing tests + add deterministic benchmark/stress harness comparing against the current baseline on `main`.
  - Exercise real protocols (real localhost sockets/HTTP/SSE/SQL/files—no fake in-memory mocks that bypass serialization or I/O).
  - Ephemeral ports (`port=0`) + `try/finally` process-group teardown (zero leaked servers/ports).
  - Deterministic seeded workloads + adversarial fault/saturation/cancellation injection.
- **Data Science Track (`eval_harness`):**
  - Frozen, reproducible split generator matching the actual data structure (**temporal split** for time series, **group split** for user/patient/device entities, **stratified** for imbalanced labels—never naive random split when leakage is possible) with a canonical `split_hash` recorded on every run.
  - Leak-free preprocessing contract (scalers/encoders/imputers fit strictly inside train folds).
  - Single canonical scoring script + explicit multi-seed protocol (`>= 3` seeds) + fixed held-out test set untouched during feature/hyperparameter tuning + step-matched compute budgets (or exclusive GPU access) so parallel contention never distorts comparisons.

### 2. Mandatory Oracle / Baseline Feasibility Gate (`oracle_verified: true`)
Always include a **Feasibility Gate** section in `.agents/egg-mind/seed.md` that the critic must verify *before* any contender is built:
- **Developer Track (Oracle Feasibility Gate):** Include an idealized/reference oracle test proving **all target SLAs are simultaneously satisfiable** on the exact benchmark harness, with strict measurement isolation (e.g., measure component overhead strictly excluding injected backend stalls; never hardcode a single target replica in cancellation tests).
- **Data Science Track (Baseline & Leakage Gate):** Before approving the harness, the critic MUST verify:
  1. **Automated Leakage Tests Pass:** shuffled-target sanity check scores near random chance; zero train/test entity or timestamp overlap; no post-outcome/future columns in features.
  2. **Verified Simple Baseline & Empirical Noise Floor:** a fast, transparent baseline (or the existing model on `main`) runs across multiple seeds (`>= 3`) to establish both the real floor contenders must beat and the empirical **noise floor** (seed-to-seed variance) separating real lift from noise.
  3. **Achievability & Metric-Role Check:** target metrics, runtime/step budget, and memory budget are mathematically well-defined and feasible on the actual dataset, with **gold** decision metrics clearly separated from fast **proxy** or **diagnostic** monitors.

### 3. Safe, Non-Gameable SLA Design (Avoiding Algebraic Boundary Traps)
Translate the user's goals into **3–5 crisp numeric SLAs**:
- Use **bare `snake_case` metric names** (no spaces; units only as suffix like `_ms`, `_pct`, `_mb`).
- Pick **exactly one** primary optimization metric (`dir: "max"` or `"min"`) for `best_of`.
- **Zero-bound safety rule (`egg-mind` v0.6.3+):** For non-negative metrics targeting zero (like `timeout_rate_pct`, `error_rate_pct`, `leakage_violations`), ALWAYS use inclusive **`op: "le"` (`<= 0.0`)** in `sla_checks` / `RequireTerm` — **never** strict `op: "lt"` (`< 0.0`), which is mathematically impossible for non-negative metrics!
- **Recommended SLA templates:**
  - *Developer:* `tests_passed >= 10`, `<failure>_rate_pct <= 0.0` (`op: "le"`), `p95_overhead_ms <= 25`, `<primary_speedup_or_throughput> >= <floor>`.
  - *Data Science:* `leakage_checks_passed >= 5`, `cv_<primary_metric> >= <baseline + lift>` (or `<=` for RMSE/MAE/log-loss), `calibration_ece <= 0.05` (if probabilistic) or `worst_slice_<metric> >= <floor>`, `inference_p95_ms <= <budget>`.
- **Data Science / ML Plane-8 Guardrails (`egg-mind` v0.7.0 — silently wire into `kickoff.md`):**
  - **Metric roles & noise floor:** Declare `metrics` roles (`gold` vs `proxy` vs `diagnostic`) + empirical `noise_floor` (and optional `min_sweep_points`) so fast proxy monitors (e.g., kNN probes, train loss, subsampled val proxy) can **never** be used as a `best_of` winner metric (`[proxy-choice-metric]`) and sub-noise lifts are surfaced automatically.
  - **Multi-seed replicate algebra:** For stochastic ML training/eval, require critic multi-seed `eval_replicate` (`replicate_key: "seed=..."`, `run_id`) and include `min_seeds` (`>= 3`) + `max_spread` checks in `sla_checks` instead of trusting a single-seed `eval_perf` score.
  - **First-class negative/null findings (`resolve_hyp`):** For open scientific hypotheses where **refuting** a hypothesis (e.g., *"dataset shard is unlearnable"* or *"scaling is flat"*) is a valid, completed finding, compile a `resolve_hyp` step in `egg_plan_workflow` so either a proven confirmation or a proven refutation resolves to `$DONE`.
  - **Compute isolation (`resource_pool`):** Whenever parallel GPU/compute contention could distort training curves or latency comparisons, wire `resource_pool` + `pool_capacity: 1` on `egg_lease` (or enforce step-matched training budgets instead of wall-clock budgets).
  - **Anti-pseudo-replication lineage:** Require `(run_id, seed, split_hash)` on `record_evidence` so repeated slices/cells from the same training run never inflate effective sample size (`16 cells from 2 runs != n=16`; critic audits `effective_n` via `egg_inspect`).

### 4. Genuine Exploration Lenses (3–4 Orthogonal Angles)
Design 3–4 genuinely orthogonal `parallel_explore` topics grounded in the user's real docs/code/dataset:
- *Developer:* (1) existing codebase/protocols & failure modes, (2) core algorithm / data structure trade-offs, (3) competing system architectures, (4) edge cases & integration/compatibility surface.
- *Data Science:* (1) EDA, data quality, missingness & leakage audit, (2) feature engineering & domain representations, (3) genuinely distinct model families (e.g., GBDT vs. linear/GAM/calibrated vs. neural/sequence/foundation), (4) calibration, slice robustness, and serving constraints.

### 5. Workflow Shape & Hidden Typed Spec Skeleton (`Build-to-Spec` vs. `Bakeoff`)
Silently map the project onto the workflow shape selected in Step 1:
- **Build-to-Spec Mode (closed specification / API / existing test suite / refactor / feature PR — e.g. Commit0 libraries):**
  - Compile a **lean staged linear/parallel DAG**: `parallel_explore` (1–3 focused codebase/spec lenses) -> shared verification harness (`refine` / `require` leaf `<harness_spec> : Unit -> <EnvType>`) -> modular implementation leaves (`refine` / `require` leaves, `<= 250–400 LOC` each, decomposed via `egg_decompose` if needed) -> final integration & full test-suite verification (`require` `<final_spec> : Unit -> <VerifiedType>`).
  - **Do NOT force a 3-contender `OpenBestOf` bakeoff** unless the user explicitly asked to benchmark competing implementations on a performance or ML metric.
  - Bake in the **Public API & Signature Preservation** requirement whenever stub/skeleton files or existing interfaces exist (never rename public methods/classes, drop parameters, or reorder baseline arguments).
- **Bakeoff / Optimization / ML Research Mode (open-ended architecture, latency/speedup optimization, ML model/feature search):**
  - Shared harness spec: `<harness_spec> : Unit -> <EnvType>`
  - Final delivery spec: `<final_spec> : Unit -> <VerifiedType>`
  - Contender decomposition rule: shortlist **2–3 genuinely distinct contenders** in `OpenBestOf` (`best_of` -> `want_dep`), each split into **2–3 focused leaves (`<= 250–400 LOC` each)** sharing `shared_deps: ["<harness_spec>"]`, evaluated on a **common geometry / common frozen split** before settling `best_of`.

### 6. Clean `subzero` Orchestration Wiring
Bake into `.agents/egg-mind/kickoff.md` (without cluttering `.agents/egg-mind/seed.md` or `README.md`):
- Start with: `Load /skill:egg-mind-coordinator and follow its workflow strictly.`
- Point the coordinator to `.agents/egg-mind/seed.md` AND any existing repo docs/code/datasets discovered in Step 1.
- Explicit `agent`, `key`, `wait_for: "any"`, `base: "<prev_task_id>"` for fresh-context continuations, and worktree commit + `--no-ff` merge discipline.

---

## Step 4: Write `.agents/egg-mind/{seed.md,kickoff.md}` & Offer Zero-Copy-Paste Launch

1. Write **`.agents/egg-mind/seed.md`** with clean, human-readable sections (zero egglog jargon):
   - `# Seed Spec: <project_name> — <one-line subtitle>`
   - `## Context & Existing Inputs` (exact paths to existing docs/plans/code/datasets referenced)
   - `## Problem Statement`
   - `## Core Requirements` (2–4 concise subsections)
   - `## Shared Verification / Evaluation Harness` (explicitly self-contained & reused across contenders)
   - `### Oracle / Baseline Feasibility Gate (Mandatory Before Building Contenders)`
   - `## Target SLAs (Measurable & Independently Audited)` (`Metric | Target | Meaning`)
   - `## Quality & Anti-Gaming Guardrails` (track-specific invariants)
2. Write **`.agents/egg-mind/kickoff.md`** (raw prompt text, no outer blockquote `>` so `/egg start` sends it directly):

```markdown
Load `/skill:egg-mind-coordinator` and follow its workflow strictly.

Read `.agents/egg-mind/seed.md` (and any referenced project docs, code, or datasets listed in its Context section). Initialize `egg-mind` (`egg_init`) with:
- `root_idea: "<root_idea_slug>"`
- shared spec `<harness_spec> : Unit -> <EnvType>`
- final spec `<final_spec> : Unit -> <VerifiedType>`
- the target SLAs from `.agents/egg-mind/seed.md` (`<metric_1>`, `<metric_2>`, `<metric_3>`, `<metric_4>` — use inclusive `op: "le"` for `<= 0.0` or upper-bound `sla_checks`, never strict `lt` on `0.0`).
- *(Data Science / ML track only)* `metrics` declarations separating `gold` vs `proxy` vs `diagnostic` roles with empirical `noise_floor` (so proxy monitors like kNN/train-loss can never be used as `best_of` winner metrics).

Plan `cycle_1` in ONE `egg_plan_workflow` call using the selected workflow shape:
- **If Build-to-Spec Mode** *(closed spec / API / existing test suite / refactor / feature PR — do NOT force a 3-contender `best_of` bakeoff)*:
  1. `parallel_explore` with <1-3> focused lenses (read-only on current `HEAD` only; NEVER pass `implements` on exploration reports).
  2. `refine` / `require` `<harness_spec>` (shared verification harness; `kind: "harness"`, `oracle_verified: true`).
  3. Ordered/decomposed `refine` / `require` implementation leaves (`<= 250–400 LOC` each; preserve all existing public API names & signatures).
  4. Final `require` (`term: "spec:<final_spec>"`, full test suite + SLA checks).
- **If Bakeoff / Optimization / ML Research Mode** *(competing architectures / perf / ML search)*:
  1. `parallel_explore` with <3-4> distinct lenses:
     - `<lens_1>`: <focused research question>
     - `<lens_2>`: <focused research question>
     - `<lens_3>`: <focused research question>
     - `<lens_4>`: <focused research question>
  2. *(Data Science / ML open-hypothesis tracks, when applicable)* `resolve_hyp` (`claim: "<falsifiable_hypothesis>"`, `scope: "<scope>"`, `min_tier: 2`) when **refuting** a hypothesis (e.g., unlearnable shard or flat scaling) is a valid completed finding.
  3. `best_of` (`choice: "<choice_name>"`, `slot: "<winner_slot>"`, `metric: "<primary_gold_metric>"`, `dir: "<max|min>"`).
  4. `want_dep` (`term: "spec:<final_spec>"`, `slot: "<winner_slot>"`).

Hard Provenance & Branch-Isolation Rule (applies to coordinator & ALL workers):
- **NEVER** check out, diff, read, or run tests on sibling git branches, tags, worktrees, or comparison runs (e.g. `run-vanilla`, `solution`, other branches). Inspect ONLY the current checked-out `HEAD` and workspace files!

Project milestones:
- **Explore:** Fan out `explorer` workers in parallel (`key` + `wait_for: "any"`), submit reports with `kind: "report"` + `topic` (never `implements`), and have `critic` audit all reports.
- **Feasibility-Gated Harness:** Build `<harness_spec>` ONCE (`kind: "harness"`), have `critic` prove the Oracle/Baseline Feasibility Gate passes (`oracle_verified: true`), and merge it into `main` before building downstream leaves.
- **Build & Verify -> Integrate -> Done:**
  - *Build-to-Spec Mode:* Dispatch one `builder` per `leaf:<stage>` (builders always commit inside their worktree—never work directly on `main`; preserve all baseline public API names/signatures; use `base: "<prev_task_id>"` for fresh-context continuations), verify every leaf with `critic`, merge proven worktrees (`git merge --no-ff`), discard finished worktrees (`subzero_discard`), and verify `<final_spec>` until `egg_next_step` reports `Done`.
  - *Bakeoff Mode:* Shortlist 2–3 genuinely distinct contenders split into 2–3 focused leaves (`<= 250–400 LOC` each) sharing `shared_deps: ["<harness_spec>"]`, verify every leaf + integration with `critic` (including a common-benchmark / common-split cross-evaluation across contenders), settle `<choice_name>`, integrate the winner into `<final_spec>`, discard all finished/capped worktrees cleanly, and verify until `egg_next_step` reports `Done`.
- *(Data Science / ML track only — Plane 8 empirical guardrails):*
  - Include `min_seeds` (`>= 3`) and `max_spread` predicates in contender `sla_checks`; have `critic` record per-seed results with `egg_verify({ action: "eval_replicate", art_id, metric, value, replicate_key: "seed=...", run_id })` instead of 1-seed `eval_perf`.
  - Pass `resource_pool` + `pool_capacity: 1` on `egg_lease` (or enforce step-matched training budgets instead of wall-clock budgets) whenever parallel GPU/compute contention could distort training comparisons.
  - Pass `(run_id, seed, split_hash)` on `egg_observe({ action: "record_evidence", ... })` to prevent pseudo-replication (`16 cells from 2 runs != n=16`), and audit `effective_n` via `egg_inspect`.
```

3. Present a concise summary of `.agents/egg-mind/seed.md` (SLAs, harness gate, exploration lenses) and ask the user how they want to launch:
   - **Option 1 (Fresh context — recommended):** Run `/new` then `/egg start` (launches `.agents/egg-mind/kickoff.md` automatically with zero copy-paste).
   - **Option 2 (Right here):** Say *"start now"* (or run `/egg start`) to begin immediately in this session.
   - *(Only if `.agents/subzero.yaml` is missing)*: offer to scaffold it cleanly for `explorer`/`builder`/`critic`.

---

## Quick Self-Check Before Finishing
- [ ] `README.md` was NOT modified; outputs live cleanly under `.agents/egg-mind/{seed.md,kickoff.md}`.
- [ ] Existing repo docs/plans/code/datasets were inspected and referenced directly (no artificial `SEED_IDEA.md` required).
- [ ] Zero egglog/Olog jargon leaked into `.agents/egg-mind/seed.md` or user questions.
- [ ] Every SLA metric is bare `snake_case`, numeric, independently verifiable, and uses `op: "le"` for `<= 0.0` bounds.
- [ ] For Data Science / ML tracks, `kickoff.md` wires `metrics` roles (`gold`/`proxy`/`diagnostic` + `noise_floor`), multi-seed `eval_replicate` + `min_seeds`/`max_spread`, `resolve_hyp` (if open hypothesis), `resource_pool`/`pool_capacity: 1` (if GPU/compute contention applies), and `(run_id, seed, split_hash)` on `record_evidence`.
- [ ] Correct workflow shape selected (`Build-to-Spec` lean staged DAG for closed-spec/API/test-suite tasks vs. `Bakeoff` `OpenBestOf` for open-ended architecture/perf/ML optimization) and the HARD Branch-Isolation Rule is baked into `kickoff.md`.
- [ ] Shared harness + Oracle/Baseline Feasibility Gate are mandatory before downstream/contender work.
- [ ] `.agents/egg-mind/kickoff.md` is ready to run directly via `/egg start` with zero copy-paste.
