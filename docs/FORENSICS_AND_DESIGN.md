# Empirical Forensics & Design Evolution

Every algebraic plane in Egg Mind exists because a real multi-agent dogfood run hit a concrete failure mode that prompting alone could not fix. This document traces the empirical evolution from v4 through v6 and summarizes the 235-prefix replay benchmark that validated v6.

```mermaid
flowchart LR
    E1["Era 1: test-egg (v4) - Slot mismatch deadlock & monolithic specs"] --> E2["Era 2: 10-Ideas Algebra Lab (v5.0) - Planes 4-6 + Critic audit"]
    E2 --> E3["Era 3: q-fleet-egg (v5.0 -> v5.1) - Plane 7 Divide-and-Conquer"]
    E3 --> E4["Era 4: 2-Day q-fleet-egg Post-Mortem - 4 interlocking root causes"]
    E4 --> E5["Era 5: v6 Cycle Algebra & 235-Prefix Replay - 77% -> 0% starvation"]
```

---

## 1. Era 1: `test-egg` Overnight Run (v4 Baseline)

The v4 baseline (Planes 1–3, now integrated into [`kernel/egg_mind.egg`](../kernel/egg_mind.egg)) proved that an e-graph could track two-tier trust (`Draft`/`Tested`/`Proven`), facet-scoped taint, HTN plans, and `OpenBestOf` bakeoffs in milliseconds. However, an overnight autonomous `test-egg` run exposed three operational blind spots:

1. **Silent `WantDepTerm` Slot Mismatch:** `OpenBestOf` bound slot `"best_design"`, while a downstream `WantDepTerm` waited on `"integrated"`. Because v4 lacked static pre-spawn protocol checking, the swarm worked for hours before stalling permanently on an unsatisfiable slot.
2. **Silent `CloseChoice` Hangs:** Calling `CloseChoice` while a contender still lacked an independent `eval_perf` or matching `implements` artifact left the choice stuck with no actionable explanation of *which* contender was blocking settlement.
3. **Monolithic Specs:** Without mid-run decomposition, entire contenders had to be built as single opaque specs, forcing oversized worker edits and preventing cross-contender reuse of shared harnesses or infrastructure.

---

## 2. Era 2: The `10-Ideas` Algebra Lab (v5.0)

To fix v4 systematically rather than with ad-hoc prompt patches, we evaluated 10 algebraic ideas and built 3 runnable `egglog 3.0.0` contenders head-to-head:

- **Lab A (`SemiringCausal` + Liquid SLAs + Galois Hazards):** Provenance semiring `K`, compositional `lat`/`mem`/`tput` interval bounds across `Compose`/`And`, and a `session-hazards` bitmask checked against compact output.
- **Lab B (`SheafPatchProtocol` — top overall score 8.4):** Static pre-spawn choreography & slot verification, oriented patch hunk commutation, and sheaf worktree gluing obstructions.
- **Lab C:** Alternative constraint formulation benchmarked against Labs A & B.

Before fusing Lab A + Lab B into v5.0 (Planes 4–6), an independent Critic audit caught **four subtle algebraic bugs** that were fixed and locked down with regression tests:

| Bug Caught in Critic Audit | Algebraic Fix Locked into `kernel/egg_mind.egg` |
|---|---|
| Noisy-OR provenance combination inflated confidence on duplicate correlated evidence | Switched `K`-semiring homomorphism to conservative idempotent `([0, 1], max, min, 0, 1)` (`KAdd -> max`, `KMul -> min`). |
| Unprojectable protocol branches were silently ignored | Added `proto-branch-proj` check emitting explicit `proto-error("unprojectable-branch", pid, role)`. |
| Naive message-order cycle detection falsely flagged normal sequential `A -> B -> A` round-trips as deadlocks | Separated wait-edges (`proto-wait` / transitive `proto-wait-reach`) from sequential steps (`proto-step`) so only true wait cycles emit `deadlock`. |
| Self-merge `ParMerge(p, p)` triggered self-overlap conflicts | Enforced idempotence: `(merge-pair a a)` immediately derives `(patch-merge-clean a a)` and `(sheaf-glued a a)`. |

The resulting v5.0 engine also introduced **atomic `append_batch_jsonl`** (OS-locked in-memory batch validation) and the 6-bit **Plane 6c Galois hazard bitmask** (`0b000001` through `0b100000`), validated across 6 multi-plane dogfood scenarios (now in [`tests/protocol_and_sheaf.rs`](../tests/protocol_and_sheaf.rs)).

---

## 3. Era 3: `q-fleet-egg` Dogfooding (v5.0 -> v5.1)

Running v5.0 on a real multi-architecture systems benchmark (**`q-fleet-egg`**, a LiteLLM fleet router with 3 competing architectures sharing a `mock_fleet` test harness) motivated **Plane 7 (Algebraic Divide-and-Conquer)** and v5.1 polish:

- **Plane 7 (`DecomposeSpec`, `active-term`, `frontier-refine-leaf`, `frontier-integrate`, `DecomposedAwareCostModel`):** Enabled splitting contenders into small parallelizable leaves while sharing `spec:mock_fleet`. Proving `mock_fleet_r2` upgraded all 3 contenders simultaneously via congruence closure.
- **v5.1 Polish:** Cleared stale `verify`/`revise` ghosts (requiring `not-stale` and `status < 2`), displayed short `"spec:<name>"` integrate targets instead of raw `(Compose ...)` trees, added actionable per-contender `blocked_choice_details`, and capped `merge_ok` output to 4 entries.

---

## 4. Era 4: The 2-Day `q-fleet-egg` v5.1 Forensic Post-Mortem

A full 2-day local-LLM + Pi + Subzero run on `q-fleet-egg` produced a rich forensic dataset:
- **Main Coordinator:** `3.9 MB` session log, `853` entries, `10` context compactions.
- **Subzero Workers:** `13.3 MB` across `29` worker sessions, `32` tasks, `1,780` tool calls, **`0` worker crashes, `0` worker compactions**.
- **Blackboard Event Log:** `235` events in `.egg-memory/state.jsonl` (preserved verbatim in [`tests/fixtures/q_fleet_235.jsonl`](../tests/fixtures/q_fleet_235.jsonl)).

Forensic analysis uncovered **four interlocking root causes** — none of which were worker crashes, and all of which pointed to exact algebraic and lifecycle fixes for v6:

| Root Cause | Empirical Failure Observed in `q-fleet-egg` v5.1 | Concrete v6 Architectural Fix |
|---|---|---|
| **A. Impossible Benchmark Harness** | All 4 contenders (Cycle 1 A/B/C + Cycle 2 `spreading_router`) missed 3–4 SLAs because `mock_fleet` had an impossible `20s` connect budget on a `>25s` burst (`70.8%` timeouts even for an oracle), logged `12.2–13.1s` burst lock time as router overhead, and hardcoded a slow node in cancellation tests. | **Oracle Feasibility Gate** (`kind: "harness"` + mandatory `oracle_verified: true` on `egg_verify` whenever active `SetSla` bounds exist, recording Tier-2 `oracle_feasible:<art_id>` evidence). |
| **B. Truncation Blackout & Silent Cycle-2 Deadlock** | **77% (`181/235`)** of snapshots truncated at `1,500` chars because critics wrote `2,100–3,525`-char `RejectReview.feedback` strings printed verbatim, starving **100%** of `Lease Handles`, **100%** of `merge_ok`, and **83%** of `Watched Provenance` from event `[139]` onward. `handles.json` bloated to `26` handles (`8.9 KB`). Cycle 2 left Cycle-1 ghosts active; forgotten `explore_done` left `OpenBestOf("spreading_router")` permanently inactive while leases/submissions succeeded silently for **15 hours (`446` entries / `6` compactions)**. Draft SLA failures and `art_cycle2_design` `[sig-mismatch]` were invisible or permanent. | 1. **Budgeted `render_compact(1500)`** (`revise` capped `<= 220` chars total, `<= 120` chars/item, full text spilled to `.egg-memory/rejections/<art_id>.md`) + non-starving `nextStepWithHandles`.<br>2. **Cycle Algebra:** `SupersedePlan` (retires old plans & prunes handles), `RetractArtifact` (clears accidental `sig-mismatch`), `TagExploreArtifact` (`egg_submit({topic})` auto-closes `Explore` on `pass_critic`).<br>3. **Plane 7b Cycle Reachability (`plan_reach` / `inactive`):** loud `proto-error` (`inactive-goal-lease` & `inactive-spec-submit`, Hazard Bit 4).<br>4. **Draft-inclusive `perf-sla-failed`** + `## SLAs` rendering.<br>5. **Pending-verify leaf exclusion** (`term-no-pending-verify`) preventing duplicate builder dispatch. |
| **C. Coordinator Compaction Rot** | Across `10` compactions, rolling summaries snowballed **`7.8 KB -> 24.1 KB`** while kept recent entries shrank **`43 -> 12`**. After cancelling an overloaded 10-file critic (`5.9M` tokens), **Epochs 6–10 (`284` entries, `33%` of session) had ZERO `subagent` and ZERO `egg_*` calls** — pure solo inline debugging with tool error rate jumping **`1.2% -> 21.4%`**, re-reading `bench.py` `13x`, and hallucinating symbol names within minutes of compactions #6–#8. | **Zero-Token Post-Compaction State Card** (`session_compact` + `before_agent_start` hooks injecting a deterministic `<= 1,500`-char card with git `branch@sha`, fresh frontier + active handles, compact Proven Interfaces, tool schemas, and a "delegate, don't solo-edit" coordinator guardrail). |
| **D. Codebase-Growth Friction in Workers** | Small Cycle-1 leaves thrived (`2.5 KB` briefs, `38.6m` active, `94k` peak ctx), while Cycle-2 leaves ballooned (`7.1 KB` briefs `+180%`, `175k` peak ctx, `755` LOC). Cycle-2 builders suffered a **37.2% rediscovery tax** (`~41` read/explore calls/worker) re-reading prior leaves; `egg_decompose` was used `0/17` times. | **Proven Interface Map** (`RegisterInterface` + `egg_submit({exports})` + `egg_interfaces` + `## Proven Interfaces` in snapshots) + non-blocking **leaf size advisories** (`brief_chars > 4000`, `files > 4`, `loc_estimate > 400`). |

---

## 5. Era 5: v6 235-Prefix Replay Benchmark

To prove v6 eliminates the real-world `q-fleet-egg` failure modes without synthetic cherry-picking, the replay suite ([`tests/cycles_and_replay.rs`](../tests/cycles_and_replay.rs)) replays **every single prefix `k = 1..235`** of [`tests/fixtures/q_fleet_235.jsonl`](../tests/fixtures/q_fleet_235.jsonl) through `EggMind::tick()` and `render_compact(1500)`, plus two synthetic counterfactual augmentations at exact failure points.

### Quantitative Before/After Comparison

| Metric Across All 235 Real Prefixes (`q_fleet_235.jsonl`) | v5.1 (Observed in Production) | v6 (Verified on 235-Prefix Replay) |
|---|---|---|
| **Snapshot Starvation / Truncation Blackout** | **77% (`181/235`)** truncated; `100%` of handles & `merge_ok` lost after `[139]` | **0% (`0/235`)** starvation on `leaves`, `integrate`, and `verify`; every prefix `<= 1,500` chars |
| **Galois Hazard Soundness Violations** | Dropped downstream context under multi-KB `revise` | **0 (`0/235`)** violations (`(rendered_mask & session_hazards) == session_hazards` holds at every prefix) |
| **`revise` Line Length at Checkpoints `k = 140, 141, 156`** | `2,100–3,525` chars (blew past entire `1,500`-char budget) | Hard-capped **`<= 220` chars** (`<= 120` chars/item) while `leaves`, `integrate`, and `verify` all remain visible |
| **Draft SLA Failures at Checkpoints `k = 155, 170, 186`** | Invisible (`perf-sla-failed` required `status >= 1` & omitted from snapshot) | Immediately rendered under `## SLAs` (`FAIL ...` + `Unmet: ...`) |
| **Cycle-2 Deadlock Detection at Checkpoint `k = 214`** | Silent for **15 hours** (`446` entries, `0` errors) | Loud **`[inactive-goal-lease]`** in `## Protocol Errors` (Hazard Bit 4 = `16`) at the exact first misplaced lease (`t = 0`) |
| **Augmentation A: `SupersedePlan("plan_1" -> "fix_v2")` at `0..=186`** | Cycle-1 leaves and multi-KB `revise` ghosts lingered forever | **`0` Cycle-1 leaves, `0` Cycle-1 `revise` ghosts**; frontier cleanly shows only the 3 Cycle-2 `explore` topics |
| **Augmentation B: `RetractArtifact("art_cycle2_design")` at `0..=212`** | Permanent un-clearable `[sig-mismatch]` (Hazard Bit 2 = `4`) | **`0` `sig_mismatches`**, Hazard Bit 2 cleared to `0`, downstream dependents safely tainted |

### Key Design Takeaway

Multi-agent swarms rarely fail because individual coding workers crash — in `q-fleet-egg`, `29/29` worker sessions completed with **zero crashes and zero internal compactions**. Swarms fail at the **coordination and memory boundary**: silent state transitions, unbounded feedback starving the frontier, stale handles outliving cycle pivots, and coordinator compaction amnesia. By encoding those boundaries into a stratified e-graph with budgeted Galois-sound compression and zero-token lifecycle hooks, Egg Mind keeps both the coordinator and every worktree worker aligned on the exact ground truth in `< 1,500` characters.
