# The Egg Mind v0.7.0 Olog (Ontology + Algebra)

> **What this document is:** The formal and engineering specification of the **Egg Mind (v0.7.0)** working-memory calculus — implemented in Rust + `egglog 3.0.0` across the single unified kernel [`kernel/egg_mind.egg`](../kernel/egg_mind.egg) and [`src/engine.rs`](../src/engine.rs) (`EggMind`, `EggEvent`, `EggSnapshot`).
>
> An **Olog** (*Ontology Log*) fuses two halves into one executable calculus:
> 1. **Ontology** — the typed sorts (objects) and relations (arrows/facts) describing agents, artifacts, contracts, interfaces, worktrees, replicates, metric roles, compute pools, proofs, and goals.
> 2. **Algebra** — the constructors, equational rewrites, semilattice merges, semiring propagation, congruence closure, cycle retirement, empirical replicate envelopes, and cost-guided extraction that compress an entire multi-agent engineering or data-science run into a provably sound, budgeted `<= 1,500`-char frontier.

---

## 1. Architecture Overview (Planes 1–8 + Cycle Algebra)

```mermaid
flowchart TD
    Events["Append-Only Event Log (state.jsonl)"] --> Cyc["Cycle Algebra (SupersedePlan, RetractArtifact, TagExploreArtifact, RegisterInterface)"]
    Cyc -->|"active plans, non-retracted facts"| P1["Plane 1: Trust, Facet Taint & Staleness"]
    Cyc --> P4["Plane 4: Pre-Spawn Protocol & Slot Verification"]
    Cyc --> P5["Plane 5: Patch Commutation & Sheaf Gluing"]
    Cyc --> P8["Plane 8: Empirical DS & Replicate Algebra (Replicates, Metric Roles, ResolveHyp, Resource Pools, Lineage)"]
    P5 -->|"taints obstructed merges"| P1
    P8 -->|"proxy-choice-metric / resource-contention"| P4
    P8 -->|"replicate envelopes, MinSeeds/MaxSpread, ResolveHyp"| P3
    P1 -->|"earned status 0/1/2"| P2["Plane 2: Typed Refinement E-Graph & Epistemics"]
    P2 --> P6["Plane 6: Conservative K-Semiring & Liquid SLAs"]
    P2 --> P7["Plane 7: Algebraic Divide-and-Conquer"]
    P6 -->|"sla-infeasible raises epistemic-bad"| P2
    P2 -->|"RefineTerm / RequireTerm / WantDepTerm"| P3["Plane 3: Dynamic Coordination (HTN, OpenBestOf & ResolveHyp)"]
    P7 -->|"active-term, pending-verify filter, leaves, integrate"| P3
    P3 --> Reach["Plane 7b: Cycle Reachability & Inactive Detection (plan_reach / inactive)"]
    Reach -->|"inactive-goal-lease / inactive-spec-submit"| P4
    P3 -->|"Frontier + Hazards Bitmask"| Snap["Budgeted Galois-Sound Snapshot (<= 1500 chars)"]
    Cyc -->|"Proven Interface Map"| Snap
    P8 -->|"noise-floor warnings & effective_n"| Snap
    P4 --> Snap
    P5 --> Snap
    P6 --> Snap
```

---

## 2. The Ontology (Objects / Sorts & Arrows / Relations)

### 2.1 Sorts (Objects)

| Sort | Purpose | Constructors (with Extraction Cost where applicable) |
|---|---|---|
| **`Ty`** | Data/contract schema types | `(TUnit)`, `(TSchema String)` |
| **`Prop`** | Abstract specification propositions | `(Atom String :cost 1000)`, `(PAnd Prop Prop :cost 100)`, `(PSeq Prop Prop :cost 100)`, `(PTrue Ty :cost 10)` |
| **`Term`** | Executable & abstract plan morphisms (`dom -> cod`) | `(Spec Prop :cost 10)`, `(And Term Term :cost 2)`, `(Compose Term Term :cost 2)`, `(App Term Term :cost 2)`, `(Impl String :cost 100)`, `(Tested String :cost 20)`, `(TestedVal String :cost 10)`, `(StaleProven String :cost 8)`, `(Proven String :cost 3)`, `(Val String :cost 1)`, `(Id Ty :cost 1)` |
| **`Obs`** | Extensional output observables on `Term` e-classes | `(Metric String Term)`, `(OConst f64)`, `(OAdd Obs Obs)`, `(OScale f64 Obs)` |
| **`Artifact`** | Immutable work products (code, harness, report) | `(ArtId String)` |
| **`Hyp`** | Scoped scientific/engineering claims | `(ScopedHyp claim scope)` |
| **`Choice`** | Competing architecture bakeoff identifier | `(ChoiceId String)` |
| **`Dir`** | Optimization direction for `OpenBestOf` | `(Max)`, `(Min)` |
| **`Pred`** | Multi-objective hard SLA & replicate predicates | `(Ge metric f64)`, `(Le metric f64)`, `(Lt metric f64)`, `(MinSeeds metric i64)`, `(MaxSpread metric f64)`, `(PAndPred Pred Pred)` |
| **`Goal`** | Coordination & lifecycle combinators | `(Done)`, `(Dead)`, `(Explore topic)`, `(HtnTask id)`, `(RefineTerm t)`, `(RequireTerm t tag pred)`, `(WantDepTerm t slot)`, `(Gate hyp k)`, `(ResolveHyp hyp k)`, `(GAnd a b)`, `(GOr a b)`, `(Fallback a b)`, `(OpenBestOf dir metric slot choice)`, `(Then a b)` |
| **`K`** | Provenance semiring tokens | `(KZero)`, `(KOne)`, `(KTok art facet tier conf)`, `(KAdd K K)`, `(KMul K K)` |

### 2.2 Schema Graph (Core Typed Arrows / Relations)

```mermaid
erDiagram
    Goal ||--o{ Term : "RefineTerm / RequireTerm / WantDepTerm"
    Goal ||--o{ Choice : "OpenBestOf binds slot"
    Choice ||--o{ Goal : "candidate(aid, subgoal, tag)"
    Term }o--|| Ty : "dom / cod (:no-merge)"
    Term ||--o{ Term : "Compose / And / App / DecomposeSpec"
    Artifact ||--o{ Term : "implements"
    Artifact ||--o{ Artifact : "uses / dep-uses / superseded-by"
    Artifact ||--o{ Check : "check-pass(mech|critic, actor, harness)"
    Artifact ||--o{ Perf : "eval-perf(metric, lo, hi, actor != author)"
    Artifact ||--o{ Hunk : "art-hunk(file, sym, start, end)"
    Artifact ||--o{ Section : "worktree-section(region, key, val)"
    Artifact ||--o{ InterfaceCard : "RegisterInterface(spec_name, file, exports, signature)"
    Term ||--o{ K : "prov(Term) -> K"
```

### 2.3 Input Relations vs. Derived Relations

| Category | Key Input Relations / Events | Key Derived Relations / Functions |
|---|---|---|
| **Typing** | `atom-sig(name, dom, cod)`, `fn-sig(art, dom, cod)`, `val-type(val, ty)` | `dom(Term) :no-merge`, `cod(Term) :no-merge`, `well-typed(Term)`, `type-error`, `sig-mismatch` |
| **Trust & Taint** | `artifact-meta(art, author, sha)`, `uses`, `dep-uses`, `flawed`, `superseded-by(old, new, breaking)`, `check-pass`, `eval-perf`, `review-rejected` | `tainted-all`, `tainted-facet`, `stale`, `artifact-status(name) in {0,1,2}`, `artifact-verified`, `explore-verified`, `meets-pred`, `perf-sla-achieved`, `perf-sla-failed` (draft-inclusive) |
| **Epistemics** | `eval-obs`, `lo`/`hi` on `Obs`, `assume-commute`, `raw-evidence`, `adjudicated` | `epistemic-bad(Term) in {0,1}`, `contradicted`, `perf-contradicted`, `suspect-impl`, `suspect-commute`, `sup-tier`/`ref-tier` |
| **Coordination** | `root-goal`, `refines`, `candidate`, `htn-closed`, `choice-closed`, `branch-capped`, `worker-goal`, `want-sla` | `selected-winner(slot, art)`, `active(Goal)`, `worker-live`, `worker-orphaned`, `lease-conflict`, `frontier-*` |
| **Protocol (Plane 4)** | `proto-step`, `proto-branch-proj`, `proto-wait`, `proto-ends`, `DeclareMetric`, `AcquireResource` | `slot-bound`, `slot-wanted`, `proto-error(kind, target, detail)` — including `inactive-goal-lease`, `inactive-spec-submit`, `proxy-choice-metric`, and `resource-contention` |
| **Patch/Sheaf (Plane 5)** | `art-hunk`, `merge-pair`, `worktree-section` | `patch-conflict`, `gluing-obstruction`, `merge-ready`, `merge-blocked` |
| **Semiring & Liquid (Plane 6)** | `art-conf`, `t-lat`/`t-mem`/`t-tput` (`lo`/`hi`), `liquid-sla` | `prov(Term)`, `k-tier`, `k-conf`, `term-prov-zero`, `sla-infeasible`, `liquid-subty-ok`, `choice-blocked`, `session-hazards` |
| **Divide & Conquer (Plane 7)** | `spec-decomposed(spec_name, body)` | `term-is-composite`, `term-is-atomic`, `term-unleased`, `term-no-pending-verify`, `active-term`, `frontier-refine-leaf`, `frontier-integrate`, `undecomposed-contender` |
| **Cycle & Interfaces (Plane 7b)** | `SupersedePlan`, `RetractArtifact`, `TagExploreArtifact`, `RegisterInterface` | `plan-goal` (`plan_reach`), `inactive-goal`, `inactive-term` (`inactive`), `proven_interfaces` (`InterfaceCard` map keyed by `spec_name`) |
| **Empirical DS & Replicates (Plane 8)** | `RecordReplicateEval`, `DeclareMetric` (`Gold \| Proxy \| Diagnostic`, `noise_floor`, `min_sweep_points`), `UnifiedGoal::ResolveHyp`, `AcquireResource`, `RecordEvidence` (`run_id`, `seed`, `split_hash`) | Replicate envelope (`min`/`max`/`spread`/seed count) vs deterministic intersection, `Pred::MinSeeds`, `Pred::MaxSpread`, `proxy-choice-metric`, `resource-contention`, noise-floor warnings, `effective_n` lineage deduplication |

---

## 3. The Algebra (Equational Laws, Lattices & Semirings)

### Plane 1 — Earned Two-Tier Trust, Facet Taint & Staleness (`taint`, `trust`)

- **Facet-scoped taint:** `flawed(a, f, _)` taints facet `f` (or `"*"` for all). `superseded-by(old, new, 1)` (breaking) taints `old` completely; `superseded-by(old, new, 0)` (non-breaking) marks `old` `stale` without breaking green pipelines.
- **Revision-safe propagation:** Taint and staleness propagate across `dep-uses` (real dependencies), **never** across self-revision links (`v2 -> v1`).
- **Earned trust lattice** (`artifact-status(name) :merge (max old new)`):
  - **`0` (Draft / Tainted):** default or any tainted artifact.
  - **`1` (Tested):** valid artifact + `check-pass(a, "mech", _, harness)` on a valid harness.
  - **`2` (Proven):** Tier 1 + independent `check-pass(a, "critic", reviewer, _)` with **`reviewer != author`**.
  - **Explore exception:** `explore-verified(a)` requires only valid artifact + independent `critic != author` (research/design reports do not need unit tests).
- **Independent performance intervals:** `perf-lo` (`:merge max`) and `perf-hi` (`:merge min`) accept **only** independent `eval-perf` (`actor != author`, valid artifact & harness). Self-reported metrics never enter `perf-lo`/`perf-hi`.
- **Draft-inclusive SLA failure surfacing (`planning`):** `perf-sla-achieved` requires `artifact-status >= 2` (Proven), while `perf-sla-failed` fires for any valid artifact with `artifact-status >= 0` whose independent `eval-perf` interval violates `[t_lo, t_hi]` (`l < t_lo` or `h > t_hi`). This ensures failing Draft contenders surface immediately in `## SLAs` rather than hiding silently until `status >= 1`.

### Plane 2 — Typed Refinement E-Graph & Epistemics (`typing`, `algebra`, `verify`, `epistemic`, `peval`, `lattice`)

- **Functorial `:no-merge` typing:** `dom` and `cod` refuse to silently merge conflicting types.
  - `Compose(a, b)` requires `cod(a) = dom(b)` -> `dom(a) -> cod(b)` (else `type-error`).
  - `And(a, b)` requires `dom(a) = dom(b)` and `cod(a) = cod(b)` (else `type-error`).
  - `App(f, x)` requires `cod(x) = dom(f)` -> `dom(x) -> cod(f)` (else `type-error`).
- **Bounded categorical & lattice laws** (deliberately no bidirectional ACI blow-up):
  - `Spec(PAnd(p, q)) = And(Spec(p), Spec(q))`, `Spec(PSeq(p, q)) = Compose(Spec(p), Spec(q))`, `Spec(PTrue(ty)) = Id(ty)`.
  - `And` is commutative & idempotent (`And(a, b) = And(b, a)`, `And(a, a) = a`); `Compose` is associative with left/right identity `Id(ty)`.
  - Conditional commutation: `assume-commute(a, b)` unions `Compose(a, b) = Compose(b, a)` while recording causal blame `dep-commute`.
- **Refinement bridge (congruence closure):** When `implements(spec, a)` matches `dom` & `cod`:
  - `status >= 1` => `union(spec, Tested(name))`
  - `status >= 2` and `not-stale` => `union(spec, Proven(name))` (cost `3`)
  - `status >= 2` and `stale` => `union(spec, StaleProven(name))` (cost `8`, automatically flips to fresh `Proven` cost `3` when `v2` is proven)
- **Term status & epistemic-bad lattice:**
  - `status(Compose/And/App(a, b)) = min(status(a), status(b))` (`:merge max` across e-class).
  - `epistemic-bad(Compose/And/App(a, b)) = max(epistemic-bad(a), epistemic-bad(b))`.
  - Interval contradiction (`lo > hi`) on extensional `Obs` sets `epistemic-bad = 1` and traces causal blame (`suspect-impl`, `suspect-commute`). Same-artifact `perf-lo > perf-hi` raises `perf-contradicted`.
  - Sound partial evaluation (`peval`): `App(Proven(f), Val(x)) = Val(y)` fires **only** when `epistemic-bad == 0`.

### Plane 3 — Dynamic Coordination & Canonical Leasing (`reduce`, `rollup`, `close`, `frontier`)

- **Three bridges from `Term` to `Goal`:**
  1. `RefineTerm(t) -> $DONE` iff `well-typed(t)` and `status(t) = 2` and `epistemic-bad(t) = 0`.
  2. `RequireTerm(t, tag, pred) -> $DONE` (+ `tag-yield(tag, a)`) iff `t` is proven & clean AND verified `a` implements `t` and `meets-pred(a, pred)`.
  3. `WantDepTerm(t, slot) -> $DONE` iff `t` is proven & clean AND verified `a` implements `t` and `uses(a, selected-winner(slot))`.
- **Complete Goal combinator algebra:**
  - `GAnd` (identity `$DONE`, annihilator `$DEAD`, idempotent)
  - `GOr` (annihilator `$DONE`, identity `$DEAD`, idempotent)
  - `Fallback(a, b)`: `$DONE` if `a = $DONE`; lazily activates `b` **only** if `a = $DEAD`
  - `Then(a, b)`: `Then($DONE, g) = g`, `Then(g, $DONE) = g`, `Then($DEAD, _) = $DEAD`, `Then(_, $DEAD) = $DEAD`
- **Deterministic `OpenBestOf` settlement:** Scores settled contenders conservatively (`perf-lo` for `Max`, `-perf-hi` for `Min`), tie-broken deterministically by `artifact-rank`, and binds `selected-winner(slot, win_art)` once `choice-closed` and no active contenders remain (`(choice-state & 3) == 1`).
- **Canonical e-class leasing:** Workers lease `Goal` e-classes (`worker-goal(w, g)`). Equivalent goals collide automatically (`lease-conflict`); workers on `$DONE` or `$DEAD` goals become `worker-orphaned`.

### Plane 4 — Static Pre-Spawn Protocol, Slot & Reachability Verification (`proto`, `proto_strat`; Plane 7b `plan_reach`, `inactive`)

- **Slot-binding check:** Automatically checks `WantDepTerm(_, slot)` against all `OpenBestOf(_, _, slot, _)` at `t = 0` -> `proto-error("slot-mismatch", ...)`.
- **Explicit choreography checks:**
  - Self-handoff or builder forging `pass_critic` -> `role-violation`
  - Branch observation divergence on non-participating role -> `unprojectable-branch`
  - Transitive wait cycle `proto-wait-reach(pid, a, a)` -> `deadlock` (never confuses normal sequential round-trips)
  - Reaching `proto-ends` without `pass_mech` -> `missing-pass`
- **Plane 7b: Cycle Reachability & Inactive-Goal Detection (`plan_reach` + `inactive`):**
  - `plan_reach` traverses all goals structurally reachable from `root-goal` through `GAnd`, `GOr`, `Fallback`, `Then`, valid `refines`, and valid `candidate` edges into `plan-goal(g)`.
  - Any `plan-goal(g)` that is NOT `active(g)` and neither `$DONE` nor `$DEAD` is stratified into `inactive-goal(g)`, and `inactive` propagates `inactive-term(t)` recursively down `RefineTerm`/`RequireTerm`/`WantDepTerm` and `Compose`/`And`/`App`.
  - **Loud `proto-error` on dead-zone work (Phase 5c):**
    - `inactive-goal-lease`: emitted whenever a worker holds a lease on a non-`$DONE`/non-`$DEAD` goal and is not `worker-live` (e.g., leasing a `Then`-gated spec behind an unfinished `Explore` or retired plan).
    - `inactive-spec-submit`: emitted whenever a valid, non-stale artifact `implements` a term in `inactive-term` that is not in `active-term`.
  - Both set Hazard Bit 4 (`16`) so deadlocked cycles are caught immediately at `t = 0` instead of running blind.

### Plane 5 — Patch Commutation & Sheaf Multi-Worktree Gluing (`patch_sheaf`, `merge_strat`)

- Auto-discovers `merge-pair(a1, a2)` whenever an integrating artifact `uses` two distinct artifacts (plus explicit `DeclareMergePair`).
- **Idempotence:** `merge-pair(a, a)` is always `patch-merge-clean` and `sheaf-glued`.
- **Conflictor localization:** Overlapping half-open line hunks `[s1, e1) ∩ [s2, e2) != empty` on the same file emit `patch-conflict`.
- **Sheaf gluing obstruction:** Disagreement on `worktree-section(a, region, key, val)` across a merge pair emits `gluing-obstruction`.
- **Automatic gating:** Any integrating artifact blindly merging conflicted or sheaf-obstructed parents is **tainted before Phase 2 stratification**, blocking premature `$DONE`.

### Plane 6 — Conservative K-Semiring, Compositional Liquid SLAs & Plane 6c Galois Hazards (`semiring`, `liquid`, `hazards`)

- **Conservative idempotent provenance semiring** `([0, 1], max, min, 0, 1)`:
  - `KAdd` merges alternative paths via `(max tier, max conf)` — zero noisy-OR correlation inflation.
  - `KMul` combines sequential/conjunctive edges (`Compose`, `And`) via `(min tier, min conf)`.
  - Flawed/tainted artifacts annihilate their token to `KZero` (`KMul(KZero, k) = KZero`), while healthy parallel paths survive via `KAdd(KZero, k) = k`.
- **Compositional Liquid Interval SLAs** (`t-lat`, `t-mem`, `t-tput`):
  - `Compose(a, b)`: latency adds (`+`), memory takes `max`, throughput takes `min`.
  - `And(a, b)`: latency takes `max`, memory adds (`+`), throughput takes `min`.
  - Pre-test rejection: if best-case interval violates `liquid-sla(t, max_lat, max_mem, min_tput)`, immediately emits `sla-infeasible` and sets `epistemic-bad(t) = 1`.
- **Plane 6c Galois-sound hazard bitmask (`hazards`, `session-hazards(0)` with `:merge |`):**

| Bit | Mask | Hazard Class | Guaranteed Rendered Before Truncation |
|---|---|---|---|
| 0 | `1` (`0b000001`) | Open frontier (`explore`, `decompose`, `refine`, `leaves`, `integrate`, `verify`, `revise`) | Yes (`## Active Frontier`) |
| 1 | `2` (`0b000010`) | Contradiction or flaky perf (`contradicted`, `perf-contradicted`) | Yes (`## Contradictions`) |
| 2 | `4` (`0b000100`) | Liquid SLA infeasible, `type-error`, or `sig-mismatch` | Yes (`## Liquid SLA / Type Errors`) |
| 3 | `8` (`0b001000`) | `patch-conflict` or `gluing-obstruction` | Yes (`## Pre-Merge Obstructions`) |
| 4 | `16` (`0b010000`) | Static `proto-error` (`slot-mismatch`, `role-violation`, `deadlock`, `unprojectable-branch`, `missing-pass`, `inactive-goal-lease`, `inactive-spec-submit`, `proxy-choice-metric`, `resource-contention`) | Yes (`## Protocol Errors`) |
| 5 | `32` (`0b100000`) | `choice-blocked` (closed choice waiting on active contenders) | Yes (`## Blocked Closed Choices`) |

### Plane 7 — Algebraic Divide-and-Conquer (`decompose`, `dc_frontier`)

- **Type-safe mid-run splitting (`DecomposeSpec`):**
  - Validated at ingest: target `spec_name` and all child `SpecAtom`s must be defined; direct and transitive cycles are rejected.
  - Unions `Spec(Atom(s))` with `body` **only** when `well-typed` with identical `dom` and `cod` (else emits `sig-mismatch` without `:no-merge` panic).
- **Recursive `active-term` propagation:** Seeds from active non-`$DONE`/non-`$DEAD` `RefineTerm`/`RequireTerm`/`WantDepTerm` goals and descends recursively through `Compose`, `And`, and `App`.
- **Decomposed frontier relations (with v6 pending-verify exclusion):**
  - `frontier-refine-leaf(s)`: active atomic `Spec(Atom(s))` that is `term-is-atomic`, `status < 2`, `term-unleased`, AND **`term-no-pending-verify`**. A leaf with a valid, non-stale, unverified, non-rejected submission moves cleanly out of `leaves` into `verify` (preventing duplicate builder dispatches) and automatically re-enters `leaves` if rejected or retracted.
  - `frontier-verify(a, t)` & `frontier-revise(a, t, fb)`: fire on **any** active sub-term `t` (with `(not-stale a)` on verify, and `(< (status t) 2)` + `(not-stale a)` on sub-term revise to prevent stale ghost noise).
  - `frontier-integrate(t)`: active composite `RequireTerm`/`WantDepTerm` whose leaves are all Proven (`status == 2`) and clean (`epistemic-bad == 0`) — displays short `"spec:<name>"` when backed by `DecomposeSpec`.
  - `undecomposed-contender(s)`: non-blocking advisory for active atomic `OpenBestOf` contenders.
- **Leaf worker liveness:** `worker-goal(w, g)` where `g = RefineTerm(t)`, `g != $DONE`, `g != $DEAD`, `active-term(t)`, `status(t) < 2` => `worker-live(w)` (immune to `$DEAD` e-class contagion).
- **`DecomposedAwareCostModel`:** Assigns cost `1_000_000` to `Spec` e-nodes inside `term-is-composite` e-classes so extraction always surfaces hybrid progress like `(Compose (Proven "mock_fleet_r2") (Spec (Atom "scheduler")))` instead of collapsing back to opaque `(Spec (Atom "contender_a"))`.

### Plane 8 — Empirical Data-Science & Replicate Algebra (`v0.7.0`)

Plane 8 extends Egg Mind's deterministic verification calculus with first-class algebraic primitives for stochastic ML/scientific experiments — preventing single-seed luck, proxy-metric gaming, GPU contention distortion, pseudo-replication, and false failures on valid negative results:

- **Replicate Envelope Union vs. Deterministic Intersection (`RecordReplicateEval`, `Pred::MinSeeds`, `Pred::MaxSpread`):**
  - Deterministic `RecordEvalPerf` merges repeated observations of the same deterministic benchmark by **interval intersection** (`lo = max`, `hi = min`) so conflicting claims raise `perf-contradicted`.
  - Stochastic multi-seed `RecordReplicateEval` (`art_id`, `metric`, `value`, `replicate_key` e.g. `"seed=42"`, `run_id`, independent `actor != author`) merges distinct replicates by **envelope union** (`[min_i v_i, max_i v_i]`), preserving true cross-seed spread instead of falsely flagging seed variance as a contradiction.
  - `Pred::MinSeeds(metric, n)` requires at least `n` distinct independent replicate keys (typically `>= 3`) before `RequireTerm` can advance, while `Pred::MaxSpread(metric, max_delta)` bounds the empirical envelope width (`max - min <= max_delta`).
- **Metric Role Governance & Noise Floor (`DeclareMetric`):**
  - `DeclareMetric { metric, role: Gold | Proxy | Diagnostic, noise_floor, min_sweep_points }` classifies every metric explicitly:
    - **`Gold`**: canonical decision metric allowed in `OpenBestOf` choice settlement.
    - **`Proxy` / `Diagnostic`**: fast monitors (e.g., kNN probe, train loss, auxiliary diagnostics) that must **never** decide winners. Targeting a `Proxy` or `Diagnostic` metric in `OpenBestOf` emits a hard `[proxy-choice-metric]` `proto-error` (Hazard Bit 4).
  - **`noise_floor` warnings:** When contender scores or margins between competing approaches fall within the declared empirical `noise_floor` (or sweep cardinality falls below `min_sweep_points`), Egg Mind surfaces non-silenced noise-floor warnings so workers do not over-claim statistically indistinguishable lifts.
- **First-Class Valid Negative / Null Results (`UnifiedGoal::ResolveHyp`):**
  - Unlike `Gate(hyp, k)` (which reduces to `$DEAD` when a hypothesis is refuted), `ResolveHyp { hyp, min_tier }` reduces to **`$DONE`** as soon as the scoped hypothesis achieves sufficient uncontradicted evidence **either supporting OR refuting it** (or an explicit adjudication).
  - Scientifically valid negative findings (e.g., *"dataset shard is unlearnable"* or *"scaling is flat across 10x compute"*) therefore complete cleanly instead of deadlocking or pushing agents to p-hack positive results.
- **Exclusive Compute-Pool Leasing (`AcquireResource`):**
  - `AcquireResource { worker_id, resource_pool, capacity }` claims a slot in a named compute pool (e.g., `resource_pool: "gpu0", capacity: 1`) alongside a worker lease.
  - Compute-pool leases are **automatically released on `ReleaseWorker`** (including zero-token `subzero:turn-settled` cleanup).
  - Concurrent active workers exceeding a pool's `capacity` emit a hard `[resource-contention]` `proto-error` (Hazard Bit 4), preventing parallel GPU contention from silently corrupting training curves or latency comparisons.
- **Anti-Pseudo-Replication Evidence Lineage (`RecordEvidence` + `effective_n`):**
  - `RecordEvidence` carries optional experimental lineage `(run_id, seed, split_hash)`.
  - `egg_inspect` deduplicates evidence by independent experimental lineage to report **`effective_n`** alongside raw count — making pseudo-replication immediately visible (e.g., 16 slice rows from 2 training runs report `effective_n = 2`, never `n = 16`).

### v6 Cycle Algebra, Proven Interface Map & Budgeted Rendering

- **`SupersedePlan { htn_id, old_plan_id, new_plan_id }`:**
  - Retires `(htn_id, old_plan_id)` before Phase 0 `refines` interning. All old-cycle branches, leaves, ghost `revise` tuples, and stale `choice-blocked` alarms vanish cleanly without deleting append-only history.
- **`RetractArtifact { art_id, reason }`:**
  - Marks `art_id` as `flawed(art_id, "*", reason)` so downstream `dep-uses` dependents are safely tainted, while skipping `fn-sig`, `implements`, `check-pass`, `eval-perf`, `review-rejected`, `explore-done`, `eval-obs`, `art-hunk`, `merge-pair`, and `worktree-section` interning for the retracted artifact. Immediately clears accidental `sig-mismatch` or bogus submissions.
- **`TagExploreArtifact { art_id, topic }`:**
  - Binds an artifact to an `Explore(topic)` goal directly at submission time (emitting `explore-done(topic, art_id)`). As soon as an independent critic records `pass_critic` on `art_id`, `Explore(topic)` closes automatically — eliminating separate `explore_done` amnesia.
- **`RegisterInterface { art_id, spec_name, file, exports, signature }`:**
  - Attaches a compact interface card to an artifact. During Phase 6 extraction, `proven_interfaces` retains only cards whose artifact is `status >= 2`, valid, non-stale, and non-retracted, selecting the highest `artifact-rank` per `spec_name` (and falling back cleanly to `v1` if `v2` is retracted).
- **Budgeted `render_compact(max_chars)`:**
  - Emits Priority 1 hard blockers (`proto_errors`, `patch/sheaf`, `sla_infeasible`/`type_errors`/`sig_mismatches`, `blocked_choices`, `contradictions`), then Priority 2 `## Active Frontier` (`decompose`, `explore`, `leaves`, `integrate`, `refine`, `verify`, `revise`, `hint`, `merge_ok`, `leases`), then Priority 3 (`## SLAs`, `## Proven Interfaces`, `## Watched Provenance`).
  - Hard-caps every noisy field (notably `revise`: max 2 items, each `feedback <= 120` chars, entire line `<= 220` chars) so no single section can starve `leaves`, `integrate`, `verify`, `SLAs`, or `Proven Interfaces`.

---

## 4. Core Soundness Invariants

1. **No self-verification:** Neither `artifact-verified`, `explore-verified`, nor `eval-perf` can ever be earned when `actor == author`.
2. **Type-safety before union:** Every `union` on `Term` (`verify`, `algebra`, `decompose`) checks `dom`/`cod` compatibility first; `:no-merge` guarantees mismatched types can never collapse silently.
3. **Conservative scoring & provenance:** `OpenBestOf` scores worst-case guaranteed bounds (`perf-lo` for `Max`, `perf-hi` for `Min`); the `K`-semiring uses idempotent `max`/`min` so duplicate correlated evidence never inflates confidence.
4. **Galois-sound budgeted compression:** `render_compact(max_chars)` enforces `(rendered_mask & session_hazards) == session_hazards` (debug-asserted in `egg_mind next-step`), emits all hard blockers before frontier details, caps noisy sections, and truncates strictly on UTF-8 char boundaries.
5. **Atomic persistence:** `append_batch_jsonl` acquires an OS exclusive file lock (`state.jsonl.lock`) once, validates every event in memory before flushing a single byte, and rejects invalid batches with zero log corruption.
6. **Cycle isolation & safe retraction:** `SupersedePlan` retires superseded HTN plans without erasing audit history; `RetractArtifact` removes poisoned signature/frontier noise while still tainting any downstream `dep-uses` consumers.

---

## 5. Stratified Fixed-Point Schedule (`tick`)

```mermaid
flowchart LR
    P0["Phase 0: Typed Interning (skips superseded plans & retracted impl/sigs)"]
    P1["Phase 1: proto -> patch_sheaf -> taint"]
    P2["Phase 2: Rust Stratification (slot-unbound, merge-clean, valid-artifact, not-stale)"]
    P3["Phase 3: proto_strat, merge_strat, trust, repeat 6 (typing, decompose, algebra, verify, epistemic, peval, lattice, liquid, semiring), planning"]
    P3b["Phase 3b: Rust Stratification (artifact-unverified, artifact-not-rejected)"]
    P45["Phase 4-5: Loop <=8 (reduce -> rollup -> close) + final reduce"]
    P5b["Phase 5b: Rust Stratification (goal-unleased, htn-open, term-is-atomic, term-unleased, term-no-pending-verify) -> rollup, frontier, dc_frontier, plan_reach"]
    P5c["Phase 5c: Inactive Stratification (inactive-goal -> inactive -> inactive-goal-lease / inactive-spec-submit) -> hazards"]
    P6["Phase 6: Typed Extraction (DecomposedAwareCostModel + Blocked-Choice Diagnostics + Proven Interfaces)"]

    P0 --> P1 --> P2 --> P3 --> P3b --> P45 --> P5b --> P5c --> P6
```

---

## 6. Concrete Example: Congruence Closure Across 3 Contenders

Suppose 3 competing architectures (`fleet_a`, `fleet_b`, `fleet_c`) are registered with shared spec `mock_fleet : Unit -> FleetEnv`:

```text
DecomposeSpec("fleet_arch__fleet_a", Compose(mock_fleet, Compose(a_telem, a_router)))
DecomposeSpec("fleet_arch__fleet_b", Compose(mock_fleet, Compose(b_telem, b_router)))
DecomposeSpec("fleet_arch__fleet_c", Compose(mock_fleet, Compose(c_telem, c_router)))
```

1. **Initial frontier (`dc_frontier`):** `active-term` descends all 3 contenders and emits `leaves = {"spec:mock_fleet", "spec:a_telem", ...}`.
2. **One builder leases `leaf:mock_fleet`:** `spec:mock_fleet` drops out of `leaves` while other leaves stay open for parallel workers.
3. **Builder submits `mock_fleet_r2` (`implements: "spec:mock_fleet"`, `exports: [...]`):** `term-no-pending-verify` excludes `spec:mock_fleet` from `leaves`, and `frontier-verify` fires immediately (`[needs: mech+critic]`).
4. **Critic passes `mech + critic` (`critic != builder`):**
   - `verify` executes `(union (Spec (Atom "mock_fleet")) (Proven "mock_fleet_r2"))`.
   - **By congruence closure, all 3 contenders simultaneously upgrade** `spec:mock_fleet -> (Proven "mock_fleet_r2")` — `spec:mock_fleet` vanishes from `leaves` globally, and its `InterfaceCard` appears in `## Proven Interfaces` so downstream builders never rediscover its files or exports.
5. **All leaves of `fleet_c` become `Proven`:** `status(fleet_arch__fleet_c) = min(2, 2, 2) = 2` => `frontier_integrate` surfaces `"spec:fleet_arch__fleet_c"`.
6. **Integration + `eval_perf` + `CloseChoice`:** Submitting `art:fleet_c_integrated` with flat `implements: "spec:fleet_arch__fleet_c"` + independent `eval_perf` + `pass_both` settles `OpenBestOf`, binds `selected-winner("best_router", art:fleet_c_integrated)`, unblocks `WantDepTerm`, and reduces the root `HtnTask` to `(Done)`.
