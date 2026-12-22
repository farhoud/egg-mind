/**
 * egg-mind Pi Extension (`egg-mind-pi` v0.7.1)
 *
 * Host-agnostic algebraic e-graph memory for Pi and `subzero` backed by native Rust `egg_mind` (egglog 3.0):
 *  - Atomic `append-batch` for multi-event tools (`egg_init`, `egg_plan_workflow`, `egg_submit`, `egg_verify`, `egg_add_contender`, `egg_decompose`, `egg_lease`).
 *  - Plane 8 Empirical Data-Science & Replicate Algebra: `DeclareMetric` (Gold/Proxy/Diagnostic roles + noise floors), `RecordReplicateEval` (`min_seeds` / `max_spread` envelopes + `effective_n`), `ResolveHyp`, `AcquireResource` pools, and `RecordEvidence` lineage (`run_id` / `seed` / `split_hash`).
 *  - Divide-and-Conquer via `egg_decompose` + staged contenders (`shared_deps`, `stages`, `combinator`) + non-blocking leaf size advisories.
 *  - `egg_interfaces`: per-entry budgeted Proven Interface Map (`<= 4500` chars) backed by `.egg-memory/interfaces.json` + `RegisterInterface`.
 *  - `egg_inspect`: read-only structured inspector for rejections (with spilled notes), SLAs/eval_perf/replicates/metric roles, flaws, evidence lineage + `ResolveHyp`, harnesses, and artifacts.
 *  - Pruned active-cycle `handles.json` (`_active_plan`, `SupersedePlan`, `CloseChoice`, `CapBranch`, proven leaves/explores) + non-starving `nextStepWithHandles`.
 *  - True Turn-0 post-compaction state card (`session_compact` + `context` hook + `before_agent_start` fallback, hard-capped `<= 1500` chars).
 *  - Conditional role-aware `before_agent_start` invariant prompt injection (strictly silent when uninitialized).
 *  - Compact `egg_verify(reject)` & `egg_observe(flag_flaw)` feedback (`<= 120` chars with unique non-clobbering spill to `report_path`) + Oracle Feasibility Gate on harness artifacts.
 *  - Works both standalone (single Pi agent) and integrated with `subzero` v0.2+ (`subzero:turn-settled` event bus).
 */

import { appendFileSync, existsSync, readFileSync, unlinkSync } from 'node:fs';
import path from 'node:path';
import {
  buildChecksPred,
  buildDeclareMetricEvent,
  buildGoal,
  buildPred,
  buildSizeAdvisory,
  normalizeTy,
  parseTermExpr,
  parseTy,
  validateAndBuildComposite,
  validateArtId,
  validateMetricName,
} from './lib/dsl.mjs';
import {
  clearSidecars,
  hasState,
  memoryDir,
  resolveRoot,
  statePath,
  trustedChildTaskId,
} from './lib/state.mjs';
import {
  EXT_DIR,
  PKG_ROOT,
  buildCompactionStateCard,
  extractFrontierLeaves,
  formatHandlesSection,
  formatInspectReport,
  formatInterfacesSection,
  formatSlaBound,
  nextStepWithHandles,
  resolveEggBin,
  runEgg,
} from './lib/runner.mjs';
import { buildRoleInvariants, detectEggRole } from './lib/prompts.mjs';
import { SETTLE_CHANNEL, applySettleEvent } from './lib/settle.mjs';
import { createEggTools } from './lib/tools.mjs';

export {
  buildChecksPred,
  buildCompactionStateCard,
  buildDeclareMetricEvent,
  buildGoal,
  buildPred,
  buildRoleInvariants,
  buildSizeAdvisory,
  detectEggRole,
  extractFrontierLeaves,
  formatHandlesSection,
  formatInspectReport,
  formatInterfacesSection,
  formatSlaBound,
  nextStepWithHandles,
  normalizeTy,
  parseTermExpr,
  parseTy,
  resolveEggBin,
  validateAndBuildComposite,
  validateArtId,
  validateMetricName,
};

export default function registerEggMemory(pi) {
  let cwd = process.cwd();
  let pendingSettle = Promise.resolve();
  let pendingCompactCard = null;
  let invariantsInjectedThisTurn = false;
  let pendingInitInvariants = false;

  pi.on?.('session_start', (_ev, ctx) => {
    if (ctx?.cwd) cwd = ctx.cwd;
    invariantsInjectedThisTurn = false;
    pendingInitInvariants = false;
  });

  pi.on?.('session_compact', async (event, ctx) => {
    try {
      if (trustedChildTaskId()) return;
      const root = resolveRoot(ctx, cwd);
      if (process.env.EGG_DISABLE_COMPACT_CARD === '1' || !hasState(root)) return;
      const reason = event?.reason || 'compact';
      if (ctx?.isIdle?.() && typeof pi.sendMessage === 'function') {
        pendingInitInvariants = false;
        const card = await buildCompactionStateCard(root, reason);
        try {
          pi.sendMessage(
            {
              customType: 'egg-memory:state-card',
              content: card,
              display: false,
              details: { reason },
            },
            { triggerTurn: false }
          );
          pendingCompactCard = null;
          return;
        } catch {
          pendingCompactCard = { reason };
          return;
        }
      }
      // Mid-loop (!ctx?.isIdle?.()) or hosts without pi.sendMessage:
      // Queue for true Turn-0 delivery via `context` hook (with `before_agent_start` fallback).
      pendingCompactCard = { reason };
    } catch {
      /* Never disrupt compaction if state card generation fails. */
    }
  });

  // Turn-0 compaction state card & post-egg_init coordinator invariant delivery: runs right before the next LLM call in-flight.
  pi.on?.('context', async (event, ctx) => {
    try {
      if (trustedChildTaskId()) return undefined;
      const root = resolveRoot(ctx, cwd);
      const appended = [];

      if (pendingInitInvariants) {
        pendingInitInvariants = false;
        if (process.env.EGG_DISABLE_PROMPT_INJECT !== '1' && hasState(root)) {
          invariantsInjectedThisTurn = true;
          appended.push({
            role: 'custom',
            customType: 'egg-memory:invariants',
            content: [{ type: 'text', text: buildRoleInvariants('coordinator') }],
            display: false,
            timestamp: Date.now(),
          });
        }
      }

      if (process.env.EGG_DISABLE_COMPACT_CARD === '1') {
        pendingCompactCard = null;
      } else if (pendingCompactCard) {
        const { reason } = pendingCompactCard;
        pendingCompactCard = null;
        if (hasState(root)) {
          const card = await buildCompactionStateCard(root, reason);
          appended.push({
            role: 'custom',
            customType: 'egg-memory:state-card',
            content: [{ type: 'text', text: card }],
            display: false,
            details: { reason },
            timestamp: Date.now(),
          });
        }
      }

      if (appended.length === 0) return undefined;
      return {
        messages: [...(Array.isArray(event?.messages) ? event.messages : []), ...appended],
      };
    } catch {
      return undefined;
    }
  });

  pi.on?.('before_agent_start', async (event, ctx) => {
    try {
      invariantsInjectedThisTurn = false;
      pendingInitInvariants = false;
      const root = resolveRoot(ctx, cwd);
      const isChild = Boolean(trustedChildTaskId());
      const stateExists = hasState(root);

      // Strictly silent in non-egg-mind parent sessions (zero token overhead).
      if (!stateExists && !isChild) {
        pendingCompactCard = null;
        return undefined;
      }

      const out = {};

      if (process.env.EGG_DISABLE_PROMPT_INJECT !== '1') {
        const role = detectEggRole();
        const invariants = buildRoleInvariants(role);
        const basePrompt = typeof event?.systemPrompt === 'string' ? event.systemPrompt : '';
        out.systemPrompt = basePrompt ? `${basePrompt}\n\n${invariants}` : invariants;
        invariantsInjectedThisTurn = true;
      }

      // Fallback delivery of post-compaction state card if the host did not fire `context`.
      if (!isChild) {
        if (process.env.EGG_DISABLE_COMPACT_CARD === '1') {
          pendingCompactCard = null;
        } else if (pendingCompactCard && stateExists) {
          const { reason } = pendingCompactCard;
          pendingCompactCard = null;
          const card = await buildCompactionStateCard(root, reason);
          out.message = {
            customType: 'egg-memory:state-card',
            content: card,
            display: false,
            details: { reason },
          };
        }
      }

      return Object.keys(out).length > 0 ? out : undefined;
    } catch {
      return undefined;
    }
  });

  // Zero-token parent integration with subzero v0.2's `subzero:turn-settled` event bus.
  // Never subscribes inside a child worker (`SUBZERO_TASK_ID` set), and no-ops if `.egg-memory/state.jsonl` is absent.
  if (!trustedChildTaskId() && typeof pi.events?.on === 'function') {
    pi.events.on(SETTLE_CHANNEL, (event) => {
      pendingSettle = pendingSettle
        .then(async () => {
          const root = resolveRoot(undefined, cwd);
          await applySettleEvent(root, event);
        })
        .catch((err) => {
          try {
            const root = resolveRoot(undefined, cwd);
            if (hasState(root)) {
              appendFileSync(
                path.join(memoryDir(root), 'settle-errors.log'),
                `${new Date().toISOString()} ${err?.message ?? String(err)}\n`
              );
            }
          } catch {
            /* Never disrupt the parent Pi session if background settle bookkeeping fails. */
          }
        });
    });
  }

  // Expose an await helper for deterministic unit tests (non-standard property ignored by Pi).
  pi._flushEggSettles = () => pendingSettle;

  // Register all 13 shared egg_* tools backed by extensions/pi/lib/tools.mjs
  const sharedTools = createEggTools({
    getCwd: () => cwd,
    onInit: () => {
      if (
        !trustedChildTaskId() &&
        !invariantsInjectedThisTurn &&
        process.env.EGG_DISABLE_PROMPT_INJECT !== '1'
      ) {
        pendingInitInvariants = true;
      }
    },
  });
  for (const tool of sharedTools) {
    pi.registerTool({
      name: tool.name,
      label: tool.label,
      description: tool.description,
      parameters: tool.parameters,
      execute: (_id, args, _signal, _update, ctx) => tool.execute(args, ctx),
    });
  }


  // Slash command `/egg` for zero-token inspection, seed discovery, kickoff launch, setup, init, & reset
  pi.registerCommand?.('egg', {
    description: 'Inspect or run egg-mind: /egg [status | seed [idea/paths] | start [kickoff.md] | setup | help | init <idea> | reset]',
    async handler(rawArgs, ctx) {
      const root = resolveRoot(ctx, cwd);
      const trimmed = (rawArgs || '').trim();
      const parts = trimmed.split(/\s+/).filter(Boolean);
      const sub = (parts[0] || 'status').toLowerCase();
      const notify = (msg, level = 'info') => {
        if (ctx?.hasUI && typeof ctx?.ui?.notify === 'function') {
          ctx.ui.notify(msg, level);
        } else {
          console.log(msg);
        }
      };
      try {
        if (sub === 'help' || sub === '-h' || sub === '--help') {
          notify(
            [
              'egg-mind slash command & tools:',
              '  /egg [status]            Show current egg-mind frontier & lease handles',
              '  /egg seed [idea/paths]   Start interactive /skill:egg-mind-seed discovery (-> .agents/egg-mind/)',
              '  /egg start [path]        Launch coordinator from .agents/egg-mind/kickoff.md (zero copy-paste)',
              '  /egg setup               Print resolved binary status & subzero.yaml paths for this install',
              '  /egg help                Show this usage summary',
              '  /egg init <idea>         Initialize fresh .egg-memory/state.jsonl',
              '  /egg reset               Remove .egg-memory/state.jsonl and sidecars',
              'Tools: egg_init, egg_plan_workflow, egg_add_contender, egg_decompose, egg_lease,',
              '       egg_submit, egg_verify, egg_observe, egg_close, egg_next_step, egg_interfaces, egg_inspect',
              'Skills: /skill:egg-mind-seed, /skill:egg-mind-coordinator',
            ].join('\n')
          );
        } else if (sub === 'setup') {
          const bin = resolveEggBin();
          const binOk = existsSync(bin);
          const extEntry = path.join(EXT_DIR, 'index.mjs');
          const skillsDir = path.join(PKG_ROOT, 'skills');
          notify(
            [
              `egg-mind package : ${PKG_ROOT}`,
              `native binary    : ${binOk ? `OK (${bin})` : `MISSING (${bin}) — run \`cd "${PKG_ROOT}" && npm run build:bin\``}`,
              '',
              'Global ~/.agents/subzero.yaml:',
              '  hosts:',
              '    pi:',
              '      named_extensions:',
              `        egg-mind: ${extEntry}`,
              '',
              'Project .agents/subzero.yaml skills:',
              '  require_agent: true',
              '  skills:',
              `    egg-mind-explorer: ${path.join(skillsDir, 'egg-mind-explorer')}`,
              `    egg-mind-builder:  ${path.join(skillsDir, 'egg-mind-builder')}`,
              `    egg-mind-critic:   ${path.join(skillsDir, 'egg-mind-critic')}`,
            ].join('\n'),
            binOk ? 'info' : 'warning'
          );
        } else if (sub === 'seed') {
          if (typeof ctx?.isIdle === 'function' && !ctx.isIdle()) {
            notify('Wait for the current turn to finish, then run /egg seed again.', 'warning');
            return;
          }
          if (typeof pi.sendUserMessage !== 'function') {
            notify('This Pi host does not support /egg seed auto-launch — invoke /skill:egg-mind-seed directly.', 'warning');
            return;
          }
          const rest = trimmed.replace(/^seed\b\s*/i, '').trim();
          const prompt = rest
            ? `Load /skill:egg-mind-seed and help me turn this into .agents/egg-mind/seed.md and .agents/egg-mind/kickoff.md:\n\n${rest}`
            : 'Load /skill:egg-mind-seed. Inspect the current workspace (existing docs, plans, code, or datasets) and help me build .agents/egg-mind/seed.md and .agents/egg-mind/kickoff.md.';
          pi.sendUserMessage(prompt);
        } else if (sub === 'start') {
          if (typeof ctx?.isIdle === 'function' && !ctx.isIdle()) {
            notify('Wait for the current turn to finish, then run /egg start again.', 'warning');
            return;
          }
          const customPath = trimmed.replace(/^start\b\s*/i, '').trim();
          const kickoffFile = customPath
            ? (path.isAbsolute(customPath) ? customPath : path.resolve(root, customPath))
            : path.join(root, '.agents', 'egg-mind', 'kickoff.md');
          if (!existsSync(kickoffFile)) {
            notify(`No kickoff prompt found at ${path.relative(root, kickoffFile) || kickoffFile} — run /egg seed first.`, 'warning');
            return;
          }
          const content = readFileSync(kickoffFile, 'utf8').trim();
          if (!content) {
            notify(`Kickoff prompt at ${path.relative(root, kickoffFile) || kickoffFile} is empty — run /egg seed first.`, 'warning');
            return;
          }
          if (typeof pi.sendUserMessage !== 'function') {
            notify(`This Pi host does not support /egg start auto-launch. Kickoff file: ${kickoffFile}`, 'warning');
            return;
          }
          pi.sendUserMessage(content);
        } else if (sub === 'init') {
          const idea = parts[1] || 'project_goal';
          clearSidecars(root);
          await runEgg(root, ['init', idea]);
          notify(`egg-mind initialized (${idea})`);
        } else if (sub === 'reset') {
          const p = statePath(root);
          if (existsSync(p)) unlinkSync(p);
          clearSidecars(root);
          notify('egg-mind cleared (.egg-memory/state.jsonl removed)');
        } else {
          if (!hasState(root)) {
            notify('egg-mind not initialized — run /egg seed to design a task, or /egg start if .agents/egg-mind/kickoff.md exists.');
            return;
          }
          const snap = await nextStepWithHandles(root, 1500);
          notify(snap);
        }
      } catch (err) {
        notify(`egg-memory error: ${err?.message ?? String(err)}`, 'error');
      }
    },
  });
}
