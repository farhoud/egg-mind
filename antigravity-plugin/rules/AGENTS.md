# Egg Mind — Antigravity Coordinator & Worker Rules

Egg Mind provides compact algebraic e-graph working memory (`.egg-memory/state.jsonl`) via 13 MCP tools (`egg_init`, `egg_plan_workflow`, `egg_add_contender`, `egg_plan`, `egg_submit`, `egg_verify`, `egg_observe`, `egg_lease`, `egg_close`, `egg_next_step`, `egg_decompose`, `egg_interfaces`, `egg_inspect`) and 5 role skills (`egg-mind-seed`, `egg-mind-coordinator`, `egg-mind-explorer`, `egg-mind-builder`, `egg-mind-critic`).

In Antigravity, plugin MCP tools are exposed as lazy MCP tools invoked via `call_mcp_tool` on server `egg-mind_egg-mind` (and `subzero_subzero` for Subzero) — they do not appear as top-level built-in tools.

## Workflow Mapping (No Pi Slash Commands Needed)

- **Design a task / kickoff (`/egg seed` equivalent):** Load the `egg-mind-seed` skill to interview the user in plain language and write `.agents/egg-mind/seed.md` and `.agents/egg-mind/kickoff.md`.
- **Run the swarm (`/egg start` equivalent):** Load `egg-mind-coordinator` and follow `.agents/egg-mind/kickoff.md`.
- **Inspect working memory (`/egg` / `/egg status` equivalent):** Call `egg_next_step` (compact frontier + lease handles) or `egg_inspect` (rejections, SLAs, flaws, evidence, harnesses, artifacts).

## Split-Host Swarm Topology (with Subzero)

When Subzero is installed alongside Egg Mind:
- **Coordinator (Antigravity main session):** Owns `egg_init`, `egg_plan_workflow`, `egg_add_contender`, `egg_decompose`, `egg_lease`, `egg_close`, `egg_next_step`, and `egg_interfaces`. Never writes implementation code directly when builders are configured.
- **Explorer & Critic (`host: antigravity` via Subzero):** Spawned with `SUBZERO_AGENT_NAME`, `SUBZERO_TASK_ID`, and `SUBZERO_PROJECT_ROOT`. Call `egg_submit` (reports/harnesses) and `egg_verify` / `egg_observe` against the shared `.egg-memory/state.jsonl` blackboard.
- **Builders (`host: pi` via Subzero in isolated git worktrees):** Implement code leaves and call `egg_submit` against the exact same `.egg-memory/state.jsonl` blackboard.
- **Zero-token settle cleanup:** Egg Mind's lifecycle hooks automatically reconcile `.agents/subzero/settles.jsonl` (when present) to release leases and apply `cap_on_fail` without spending coordinator tokens. If Subzero is not installed, Egg Mind works standalone with zero errors.

## Non-Negotiable Invariants

- **Earned trust (`critic != author`):** A worker can never pass its own artifact (`SUBZERO_AGENT_NAME` is enforced tamper-proof by the MCP server).
- **Strict branch isolation:** Never check out, diff, read, or run tests on sibling git branches, tags, or other worktrees. Inspect only the current checked-out `HEAD` and workspace files.
- **Compact memory:** Keep `egg_verify(reject)` and `egg_observe(flag_flaw)` notes concise (`<= 120` chars) and let Egg Mind spill detailed reports to `.egg-memory/rejections/`.
