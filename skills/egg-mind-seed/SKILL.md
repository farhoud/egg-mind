---
name: egg-mind-seed
description: Interactive kickoff assistant that turns a developer's or data scientist's rough idea into a rigorous, anti-gaming SEED_IDEA.md and a ready-to-paste egg-mind + subzero coordinator first prompt—hiding all Olog typing, SLA boundary traps, and harness/oracle gate complexity.
---

# Egg-Mind Seed & First-Prompt Builder

Turn a user's plain-language idea into:
1. **`SEED_IDEA.md`** — a clean, human-readable specification with hidden anti-gaming, shared-harness, and feasibility guardrails baked in.
2. **First Coordinator Prompt** — a copy-pasteable kickoff prompt wired to `/skill:egg-mind-coordinator`, `egg_init`, `egg_plan_workflow`, exploration lenses, SLAs, and `subzero` roles.
3. *(Optional)* **`.agents/subzero.yaml`** — scaffolded only if missing and the user wants multi-agent swarm execution.

**Golden DX Rule:** Speak plain engineering or data-science language to the user. **Never** make the user choose Olog types (`Unit -> FleetEnv`), `RequireTerm` predicates, `want_dep` slots, `shared_deps`, or `egg_*` syntax—derive all of those silently behind the scenes.

---

## Step 1: Inspect Workspace & Classify Track (Silent)

Before asking a single question, briefly scan the current workspace (`ls`, existing `README.md`, `pyproject.toml`/`package.json`, `data/`, `src/`, `.agents/subzero.yaml`) so you never ask about facts already on disk.

Classify the project into one of three tracks:
- **Developer / Systems Track:** services, proxies, libraries, compilers, CLIs, schedulers, UI/backend apps, algorithms.
- **Data Science / ML Track:** forecasting, classification/regression, ranking, NLP/LLM evals, anomaly detection, optimization, feature pipelines, experimentation.
- **Hybrid Track:** ML/inference system with both model/data quality metrics AND serving/latency/reliability requirements (combine both guardrail sets).

---

## Step 2: Adaptive Multi-Turn Discovery

Interview the user in plain domain language with **no hard cap on total questions**. Keep going until every genuinely load-bearing *domain* ambiguity is resolved, OR until the user says *"that's enough, draft it"*:

- **Light per-turn cadence:** Ask **1–3 focused domain questions per turn** with concrete recommended defaults so easy choices take a quick *"yes"* while nuanced systems or data-science decisions get real back-and-forth.
- **Load-bearing domain areas to resolve (only ask what isn't already clear from the workspace/prompt):**
  - **Problem boundary & real users:** concrete deliverable (CLI/library/service/plugin or reproducible training+inference pipeline+report) and real workload or dataset.
  - **Target metric & guardrails:** the **one** primary metric that decides the winner, plus hard non-regression floors.
  - **Real failure modes & what counts as "cheating"/leakage:** adversarial faults, overhead isolation, or target/entity/temporal leakage traps specific to this problem.
  - **Evaluation & split validity:** stack/runtime constraints, real local data/mocks or protocols, naive baseline to beat, and valid split structure (temporal, grouped, stratified, or common benchmark geometry).
  - **Integration surface & competing approaches:** how the deliverable plugs into existing code/workflows, and whether specific competing approaches should be compared (otherwise propose 3–4 genuinely distinct lenses).
- **Fast exit for crystal-clear ideas:** If the workspace and user prompt already resolve everything, state your proposed defaults in a few lines and ask to confirm before writing files.
- **Zero `egg-mind` jargon:** Never ask the user about Olog types, `RequireTerm`, `want_dep`, `shared_deps`, or `subzero` internals — only domain questions!

---

## Step 3: Silently Compile the Tricky Parts (Never Push This Burden onto the User)

When drafting `SEED_IDEA.md` and the First Prompt, automatically engineer these six hidden failure-prevention layers:

### 1. Shared Verification / Evaluation Harness (Build Once, Reuse Everywhere)
Always design **one** self-contained shared harness spec (`Unit -> EvalEnv` / `Unit -> EvalSplit`) that every contender runs against so comparisons are apples-to-apples and zero harness code is duplicated:
- **Developer Track (`mock_harness` / `bench_harness`):**
  - Real protocols (real localhost sockets/HTTP/SSE/SQL/files—no fake in-memory mocks that bypass serialization or I/O).
  - Ephemeral ports (`port=0`) + `try/finally` process-group teardown (zero leaked servers/ports).
  - Deterministic seeded workloads + adversarial fault/saturation/cancellation injection.
- **Data Science Track (`eval_harness`):**
  - Frozen, reproducible split generator matching data structure (**temporal split** for time series, **group split** for user/patient/device entities, **stratified** for imbalanced labels—never naive random split when leakage is possible).
  - Leak-free preprocessing contract (scalers/encoders/imputers fit strictly inside train folds).
  - Single canonical scoring script + deterministic seeds + fixed held-out test set untouched during hyperparameter/feature tuning.

### 2. Mandatory Oracle / Baseline Feasibility Gate (`oracle_verified: true`)
Always include a dedicated **Feasibility Gate** section in `SEED_IDEA.md` that the critic must prove *before* any contender is built:
- **Developer Track (Oracle Feasibility Gate):** The harness MUST include an idealized/reference oracle test proving **all target SLAs are simultaneously satisfiable** on the exact benchmark harness, with strict measurement isolation (e.g., measure component/router overhead strictly excluding injected backend stalls; never hardcode a single target replica in cancellation tests).
- **Data Science Track (Baseline & Leakage Gate):** Before approving the harness, the critic MUST verify:
  1. **Automated Leakage Tests Pass:** shuffled-target sanity check scores near random chance; zero train/test entity or timestamp overlap; no post-outcome/future columns in features.
  2. **Verified Simple Baseline:** a fast, transparent baseline (e.g., Ridge/LogReg/majority/naive-last-value) runs end-to-end and establishes the real floor contenders must beat.
  3. **Achievability Check:** confirms the target metrics, runtime budget, and memory budget are mathematically well-defined and feasible on the actual data.

### 3. Safe, Non-Gameable SLA Design (Avoiding Algebraic Boundary Traps)
Translate the user's fuzzy goals into **3–5 crisp numeric SLAs**:
- Use **bare `snake_case` metric names** (no spaces, units only as suffix like `_ms`, `_pct`, `_mb`).
- Pick **exactly one** primary optimization metric (`dir: "max"` or `"min"`) for `best_of`.
- **Zero-bound safety rule (`v0.6.3` `op: "le"`):** For non-negative metrics that target zero (`timeout_rate_pct <= 0.0`, `error_rate_pct <= 0.0`, `leakage_violations <= 0`), specify `<= 0.0` / `<= 0` in prose and use inclusive **`op: "le"` (`<=`)** in `sla_checks` / `RequireTerm`. **Never** use strict `op: "lt"` (`< 0.0`) on a non-negative metric — `0.0 < 0.0` is mathematically impossible!
- **Recommended SLA templates:**
  - *Developer:* `tests_passed >= 10`, `timeout_rate_pct <= 0.0` / `error_rate_pct <= 0.0` (`op: "le"`), `p95_overhead_ms < 25`, `<primary_speedup_or_throughput> >= <floor>`.
  - *Data Science:* `leakage_violations <= 0` (`op: "le"`) or `leakage_checks_passed >= 5`, `cv_<primary_metric> >= <baseline + lift>` (or `<=` for error/RMSE), `calibration_ece < 0.05` (if probabilistic) or `worst_slice_<metric> >= <floor>`, `inference_p95_ms < <budget>`.

### 4. Genuine Exploration Lenses (3–4 Orthogonal Angles)
Never propose trivial tweaks of one idea. Design 3–4 orthogonal `parallel_explore` topics:
- *Developer:* (1) domain protocols & failure modes, (2) core algorithm / data structure trade-offs, (3) competing system architectures (e.g., embedded plugin vs. sidecar vs. control/data split), (4) edge cases & integration surface.
- *Data Science:* (1) EDA, data quality, missingness & leakage audit, (2) feature engineering & domain representations, (3) genuinely distinct model families (e.g., GBDT vs. linear/GAM/calibrated vs. neural/sequence/foundation), (4) calibration, slice robustness, and serving/deployment constraints.

### 5. Hidden Typed Spec Skeleton & Leaf Sizing
Silently map the project onto egg-mind's canonical 3-stage pipeline:
- Shared harness spec: `<harness_spec> : Unit -> <EnvType>`
- Final delivery spec: `<final_spec> : Unit -> <VerifiedType>`
- Contender decomposition rule in the prompt: shortlist **3 genuinely distinct contenders**, each split into **2–3 focused leaves (`<= 250–400 LOC` each)** sharing `shared_deps: ["<harness_spec>"]`, evaluated on a **common geometry / common frozen split** before settling `best_of`.

### 6. Clean `subzero` Orchestration Wiring
Bake into the First Coordinator Prompt (without cluttering `SEED_IDEA.md`):
- Start with: `Load /skill:egg-mind-coordinator and follow its workflow strictly.`
- Explicit `agent`, `key`, `wait_for: "any"`, and `base: "<prev_task_id>"` for fresh-context continuations.
- Never tell worktree builders to work on `main` directly; merge proven branches cleanly with `--no-ff`.

---

## Step 4: Write `SEED_IDEA.md` & Present the First Prompt

1. Write **`SEED_IDEA.md`** in the project root with these clean sections (no egglog jargon):
   - `# Seed Idea: <project_name> — <one-line subtitle>`
   - `## Problem Statement`
   - `## Core Requirements` (2–4 concise subsections)
   - `## Shared Verification / Evaluation Harness` (explicitly self-contained & reused across contenders)
   - `### Oracle / Baseline Feasibility Gate (Mandatory Before Building Contenders)`
   - `## Target SLAs (Measurable & Independently Audited)` (markdown table: `Metric | Target | Meaning`)
   - `## Quality & Anti-Gaming Guardrails` (track-specific invariants)
2. Output the **ready-to-paste First Coordinator Prompt** (and offer to save it to `README.md` alongside the `pi -e ...` launch command and scaffold `.agents/subzero.yaml` if absent):

```markdown
> Load `/skill:egg-mind-coordinator` and follow its workflow strictly.
>
> Read `SEED_IDEA.md`. Initialize `egg-mind` (`egg_init`) with:
> - `root_idea: "<root_idea_slug>"`
> - shared spec `<harness_spec> : Unit -> <EnvType>`
> - final spec `<final_spec> : Unit -> <VerifiedType>`
> - the target SLAs from `SEED_IDEA.md` (`<metric_1>`, `<metric_2>`, `<metric_3>`, `<metric_4>` — use `v0.6.3` `op: "le"` (`<=`) in `sla_checks` for non-negative zero-bound metrics like `timeout_rate_pct <= 0.0`, `error_rate_pct <= 0.0`, or `leakage_violations <= 0`; never strict `lt` `< 0.0`).
>
> Plan `cycle_1` in ONE `egg_plan_workflow` call:
> 1. `parallel_explore` with <3-4> distinct lenses:
>    - `<lens_1>`: <focused research question>
>    - `<lens_2>`: <focused research question>
>    - `<lens_3>`: <focused research question>
>    - `<lens_4>`: <focused research question>
> 2. `best_of` (`choice: "<choice_name>"`, `slot: "<winner_slot>"`, `metric: "<primary_metric>"`, `dir: "<max|min>"`).
> 3. `want_dep` (`term: "spec:<final_spec>"`, `slot: "<winner_slot>"`).
>
> Project milestones:
> - **Explore:** Fan out `explorer` workers in parallel (`key` + `wait_for: "any"`), have `critic` audit all reports, and shortlist 3 genuinely distinct contenders split into 2–3 focused leaves (`<= 250–400 LOC` each) sharing `shared_deps: ["<harness_spec>"]`.
> - **Feasibility-Gated Harness:** Build `<harness_spec>` ONCE (`kind: "harness"`), have `critic` prove the Oracle/Baseline Feasibility Gate passes (`oracle_verified: true`), and merge it into `main` before building contender leaves.
> - **Leaves -> Integrate -> Common Cross-Eval -> Winner:** Dispatch one `builder` per `leaf:<stage>` (always commit inside the worktree; use `base: "<prev_task_id>"` for fresh-context continuations), verify every leaf + integration with `critic` (including a common-benchmark / common-split cross-evaluation across all 3 contenders), settle `<choice_name>`, integrate the winner into `<final_spec>`, and verify until `egg_next_step` reports `Done`.
```

---

## Quick Self-Check Before Finishing
- [ ] Zero egglog/Olog jargon leaked into `SEED_IDEA.md`.
- [ ] Every SLA metric is bare `snake_case`, numeric, and independently verifiable by a critic.
- [ ] Zero-bound SLAs use inclusive `op: "le"` (`<= 0.0` / `<= 0`) and never strict `lt` (`< 0.0`).
- [ ] Shared harness + Oracle/Baseline Feasibility Gate are mandatory before contender work.
- [ ] Data-science seeds enforce split discipline, leakage tests, and a verified naive baseline; developer seeds enforce real protocols, overhead isolation, and clean port/process teardown.
- [ ] First Coordinator Prompt starts with `Load /skill:egg-mind-coordinator` and wires `egg_init`, `egg_plan_workflow`, lenses, `best_of`, and `want_dep` cleanly.
