/**
 * lib/prompts.mjs — Conditional role-aware invariant prompt blocks for `before_agent_start`.
 *
 * Kept intentionally short (~120-180 tokens) and 100% static/cache-stable so provider
 * prompt caches stay warm across turns.
 */

import { trustedChildAgent, trustedChildTaskId } from './state.mjs';

/**
 * Detect the active egg-mind role from trusted subzero child environment variables.
 * Returns `'coordinator'` in the parent session, or `'explorer' | 'builder' | 'critic' | 'worker'`
 * inside a `subzero` child worker (`SUBZERO_TASK_ID` set).
 */
export function detectEggRole() {
  if (!trustedChildTaskId()) return 'coordinator';
  const agent = (trustedChildAgent() || '').toLowerCase();
  if (agent.includes('explorer') || agent.startsWith('explore')) return 'explorer';
  if (agent.includes('builder') || agent.includes('build') || agent.includes('coder')) return 'builder';
  if (agent.includes('critic') || agent.includes('review') || agent.includes('audit') || agent.includes('verif')) {
    return 'critic';
  }
  return 'worker';
}

const ROLE_INVARIANTS = Object.freeze({
  coordinator: [
    '## egg-mind Active (Coordinator Invariants)',
    '- `.egg-memory` is active. Do NOT edit project source code or run ad-hoc verification scripts inline — delegate exploration, implementation, and verification via `subagent` (`explorer`, `builder`, `critic`), and always set a `timeout` on coordinator `bash` calls.',
    '- Follow `egg_next_step()` frontier order; claim a handle with `egg_lease(assign)` before dispatching a worker and pass matching `meta.worker_id`.',
    '- Use `egg_inspect()` and `egg_interfaces()` to read rejections, SLAs, flaws, evidence, and exports instead of scraping `.egg-memory/` with bash/python.',
    '- With `subzero`, use `wait_for: "any"`, stable `key`s, and `base` for fresh-context worktree handoffs. Once `critic` passes all SLAs and `egg_next_step()` is `Done`, discard worktrees and stop — do not run extra fix loops for Minor/unreachable findings.',
  ].join('\n'),

  explorer: [
    '## egg-mind Active (Explorer Invariants)',
    '- Role: read-only research & architecture discovery; do NOT edit project source files or self-verify artifacts.',
    '- Use `egg_inspect()` and `egg_interfaces()` read-only instead of scraping `.egg-memory/` with bash/python.',
    '- Write a concise, evidence-backed report for your assigned `explore:<topic>` citing concrete files, interfaces, and constraints — draft it early (by ~15-20 turns) so you never hit `max_turns` before submitting.',
    '- Submit your report via `egg_submit(id=..., kind="report", explore_topic="<topic>", content_sha="<report_path>")`; never call `egg_verify` on your own artifact.',
    '- Once `egg_submit` succeeds, stop immediately and reply concisely — never poll `egg_next_step`.',
  ].join('\n'),

  builder: [
    '## egg-mind Active (Builder Invariants)',
    '- Call `egg_interfaces()` first to reuse proven upstream exports and signatures instead of re-deriving them.',
    '- Implement ONE focused leaf spec in your worktree and run unit tests with bounded `timeout`s until green (read untracked `.agents/reports/` via `$SUBZERO_PROJECT_ROOT/.agents/reports/`).',
    '- Register your artifact with `egg_submit(id=..., implements="spec:<leaf>", files=[...], exports=[{file, symbols, signature}])` — never call `egg_verify` (critic verifies independently).',
    '- Artifact IDs are immutable: on revisions, bump the ID (`<id>_r2`) and link with `egg_observe(action="supersede", old_art="<prev>", new_art="<new>")`.',
    '- Once `egg_submit` succeeds, stop immediately and report back concisely — never poll `egg_next_step`.',
  ].join('\n'),

  critic: [
    '## egg-mind Active (Critic Invariants)',
    '- Call `egg_interfaces()` and `egg_inspect()` first for contracts, SLAs, rejections, and flaws instead of scraping `.egg-memory/`.',
    '- Run independent tests/edge-case probes with bounded `timeout`s; on `kind="report"` audits, verify read-only (`<= 10` turns) — never build `/tmp` prototypes.',
    '- On harnesses/SLA-guarded targets, pass `oracle_verified: true` + `oracle_evidence`. For stochastic/wall-clock metrics, use `eval_replicate` (`replicate_key`/`run_id`), never repeated point `eval_perf` on the same `art_id`.',
    '- Record verdicts with `egg_verify` (`pass_both`, `eval_perf`, `eval_replicate`, `reject`) or `egg_observe(action="flag_flaw")`, then stop immediately — never poll `egg_next_step`.',
  ].join('\n'),

  worker: [
    '## egg-mind Active (Worker Invariants)',
    '- `.egg-memory` is active. Use `egg_interfaces()` and `egg_inspect()` read-only instead of scraping `.egg-memory/`.',
    '- Stay within your assigned scope, submit immutable artifacts via `egg_submit(...)` (bump `<id>_r2` + `supersede` on revisions), never self-verify with `egg_verify`, and stop immediately after submitting — never poll `egg_next_step`.',
  ].join('\n'),
});

/**
 * Return a short, cache-stable (~120-180 tokens) role-specific invariant block.
 */
export function buildRoleInvariants(role) {
  return ROLE_INVARIANTS[role] || ROLE_INVARIANTS.worker;
}
