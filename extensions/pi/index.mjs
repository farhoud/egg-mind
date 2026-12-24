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

import { appendFileSync, existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import {
  MAX_REJECT_FEEDBACK_CHARS,
  buildChecksPred,
  buildDeclareMetricEvent,
  buildGoal,
  buildPred,
  buildSizeAdvisory,
  normalizeTy,
  parseTermExpr,
  parseTy,
  reqStr,
  stripSpecPrefix,
  validateAndBuildComposite,
  validateArtId,
  validateMetricName,
} from './lib/dsl.mjs';
import {
  clearSidecars,
  failuresPath,
  handlesPath,
  harnessesPath,
  hasState,
  interfacesPath,
  leasesPath,
  memoryDir,
  pruneHandles,
  readActivePlan,
  readActiveSlas,
  readArtifactMeta,
  readDefinedSpecs,
  readJsonFile,
  readRootIdea,
  registerHandle,
  registerHandles,
  resolveRoot,
  resolveTargetArtifact,
  statePath,
  trustedChildAgent,
  trustedChildTaskId,
  writeJsonFile,
} from './lib/state.mjs';
import {
  EXT_DIR,
  PKG_ROOT,
  buildCompactionStateCard,
  extractFrontierLeaves,
  fail,
  formatHandlesSection,
  formatInspectReport,
  formatInterfacesSection,
  formatSlaBound,
  nextStepWithHandles,
  ok,
  resolveEggBin,
  resolveLeaseGoal,
  runEgg,
} from './lib/runner.mjs';
import { buildRoleInvariants, detectEggRole } from './lib/prompts.mjs';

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

const SETTLE_CHANNEL = 'subzero:turn-settled';
const REPO_FILE_EXT_RE = /\.(?:md|py|ts|tsx|js|jsx|mjs|cjs|json|yaml|yml|txt|csv|rs|toml|sh)$/i;

function looksLikeRepoFilePath(s) {
  return s.includes('/') || s.includes('\\') || REPO_FILE_EXT_RE.test(s);
}

function allocateUniqueRejectionPath(root, safeArtId, suffixTag = '') {
  const baseName = `${safeArtId}${suffixTag}`;
  let candidate = `.egg-memory/rejections/${baseName}.md`;
  let idx = 2;
  while (existsSync(path.join(root, candidate))) {
    candidate = `.egg-memory/rejections/${baseName}_${idx}.md`;
    idx += 1;
  }
  return candidate;
}

function spillFeedbackToDisk(root, { artId, rawText, fallbackText, heading, customReportPath, suffixTag = '' }) {
  const raw = rawText === undefined || rawText === null ? fallbackText : String(rawText);
  const norm = raw.replace(/\s+/g, ' ').trim() || fallbackText;
  const hasCustomReport = typeof customReportPath === 'string' && customReportPath.trim().length > 0;
  const customTrimmed = hasCustomReport ? customReportPath.trim() : '';

  const absRoot = path.resolve(root);
  const absMemDir = path.resolve(root, '.egg-memory');
  const absCustom = hasCustomReport ? path.resolve(root, customTrimmed) : '';
  const relFromMem = hasCustomReport ? path.relative(absMemDir, absCustom) : '';
  const isInsideMem =
    hasCustomReport && (relFromMem === '' || (!relFromMem.startsWith('..') && !path.isAbsolute(relFromMem)));
  const relFromRoot = hasCustomReport ? path.relative(absRoot, absCustom) : '';
  const isInsideRoot =
    hasCustomReport && (relFromRoot === '' || (!relFromRoot.startsWith('..') && !path.isAbsolute(relFromRoot)));

  if (norm.length <= MAX_REJECT_FEEDBACK_CHARS && !(hasCustomReport && !isInsideRoot)) {
    return norm;
  }

  const safeArtId = artId.replace(/[^A-Za-z0-9_.-]/g, '_');
  let reportRef;

  if (hasCustomReport && isInsideMem) {
    reportRef = customTrimmed;
    if (!existsSync(absCustom)) {
      mkdirSync(path.dirname(absCustom), { recursive: true });
      writeFileSync(absCustom, `# ${heading}: ${artId}\n\n${raw}\n`, 'utf8');
    }
  } else if (hasCustomReport && isInsideRoot && existsSync(absCustom)) {
    reportRef = customTrimmed;
    const durableRel = allocateUniqueRejectionPath(root, safeArtId, suffixTag);
    const durableAbs = path.join(root, durableRel);
    mkdirSync(path.dirname(durableAbs), { recursive: true });
    let extra = '';
    try {
      const existingText = readFileSync(absCustom, 'utf8').trim();
      if (existingText) extra = `\n\n---\nSource (${customTrimmed}):\n\n${existingText}\n`;
    } catch {
      /* ignore */
    }
    writeFileSync(durableAbs, `# ${heading}: ${artId}\n\n${raw}${extra}\n`, 'utf8');
  } else {
    const durableRel = allocateUniqueRejectionPath(root, safeArtId, suffixTag);
    const durableAbs = path.join(root, durableRel);
    mkdirSync(path.dirname(durableAbs), { recursive: true });
    let content = `# ${heading}: ${artId}\n\n${raw}\n`;
    if (hasCustomReport && existsSync(absCustom)) {
      try {
        const extText = readFileSync(absCustom, 'utf8').trim();
        if (extText) {
          content = `# ${heading}: ${artId}\n\n${raw}\n\n---\nOriginal report (${customTrimmed}):\n\n${extText}\n`;
        }
      } catch {
        /* ignore */
      }
    }
    writeFileSync(durableAbs, content, 'utf8');
    reportRef = durableRel;
  }

  const suffix = ` [${reportRef}]`;
  if (norm.length + suffix.length <= MAX_REJECT_FEEDBACK_CHARS) {
    return `${norm}${suffix}`;
  }
  const maxSummary = MAX_REJECT_FEEDBACK_CHARS - suffix.length;
  if (maxSummary >= 10) {
    return norm.slice(0, maxSummary - 1).trimEnd() + '…' + suffix;
  }
  return `${norm.slice(0, 16)}…${suffix}`.slice(0, MAX_REJECT_FEEDBACK_CHARS);
}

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
          if (!hasState(root)) return;
          const workerId = event?.meta?.worker_id || event?.taskId;

          // 1. Append compact settle audit record (worktree branch/commit, usage, failureKind) at 0 model tokens
          const audit = {
            ts: new Date().toISOString(),
            taskId: event?.taskId,
            turn: event?.turn,
            agent: event?.agent,
            status: event?.status,
            ...(event?.failureKind ? { failureKind: event.failureKind } : {}),
            ...(event?.durationMs !== undefined ? { durationMs: event.durationMs } : {}),
            ...(event?.workspace ? { workspace: event.workspace } : {}),
            meta: event?.meta ?? {},
          };
          appendFileSync(path.join(memoryDir(root), 'settles.jsonl'), JSON.stringify(audit) + '\n');

          // 2. Smart auto-release + auto-cap bookkeeping (batched atomically; persist sidecars ONLY after runEgg succeeds!)
          const persistedLeases = readJsonFile(leasesPath(root), {});
          const leasedGoal = workerId ? persistedLeases[String(workerId)] : undefined;

          const batch = [];
          if (workerId) {
            batch.push({ event: 'ReleaseWorker', worker_id: String(workerId) });
          }

          const failures = readJsonFile(failuresPath(root), {});
          const fk = String(event?.failureKind || '').toLowerCase();
          // Transient stalls/cancels release the lease without incrementing branch auto-cap counters;
          // runaway trips (`max_turns`, `max_tokens`) and hard errors DO count toward `cap_on_fail`.
          const isTransient = fk === 'timeout' || fk === 'idle_timeout' || fk === 'cancelled' || fk === 'aborted';
          let shouldUpdateFailures = false;
          if (workerId) {
            if (event?.status === 'completed') {
              if (String(workerId) in failures) {
                delete failures[String(workerId)];
                shouldUpdateFailures = true;
              }
            } else if (event?.status === 'failed' && !isTransient) {
              const count = (failures[String(workerId)] || 0) + 1;
              failures[String(workerId)] = count;
              shouldUpdateFailures = true;
              const capMode = String(event?.meta?.cap_on_fail || '');
              const maxFail = capMode === 'always'
                ? 1
                : Math.max(1, Number(event?.meta?.max_failures || 2));
              if ((capMode === 'true' || capMode === 'always') && leasedGoal && count >= maxFail) {
                batch.push({ event: 'CapBranch', goal: leasedGoal });
              }
            }
          }

          if (batch.length === 1) {
            await runEgg(root, ['append', JSON.stringify(batch[0])]);
          } else if (batch.length > 1) {
            await runEgg(root, ['append-batch', JSON.stringify(batch)]);
          }

          if (workerId && String(workerId) in persistedLeases) {
            delete persistedLeases[String(workerId)];
            writeJsonFile(leasesPath(root), persistedLeases);
          }
          if (shouldUpdateFailures) {
            writeJsonFile(failuresPath(root), failures);
          }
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

  // 1. Initialize goal memory (with optional specs, SLAs, and bootstrap CI harness via atomic append-batch)
  pi.registerTool({
    name: 'egg_init',
    label: 'Init Egglog Memory',
    description:
      'Initialize a fresh compact egg-mind algebraic memory (.egg-memory/state.jsonl) for a high-level goal/idea, atomically defining typed specs and SLAs.',
    parameters: {
      type: 'object',
      properties: {
        root_idea: { type: 'string', description: 'Short identifier for the root goal/idea.' },
        specs: {
          type: 'array',
          description: 'Optional typed specs: [{name, dom, cod}] (use "Unit" or schema names).',
          items: {
            type: 'object',
            properties: {
              name: { type: 'string' },
              dom: { type: 'string' },
              cod: { type: 'string' },
            },
            required: ['name', 'dom', 'cod'],
          },
        },
        slas: {
          type: 'array',
          description:
            'Optional target metric bounds: [{metric, min_lo?, max_hi?}]. Provide at least one of min_lo or max_hi for one-sided or two-sided bounds.',
          items: {
            type: 'object',
            properties: {
              metric: { type: 'string' },
              min_lo: { type: 'number' },
              max_hi: { type: 'number' },
            },
            required: ['metric'],
          },
        },
        metrics: {
          type: 'array',
          description:
            'Optional metric role declarations: [{metric, role?: "gold"|"proxy"|"diagnostic", noise_floor?, min_sweep_points?}].',
          items: {
            type: 'object',
            properties: {
              metric: { type: 'string' },
              role: { type: 'string', enum: ['gold', 'proxy', 'diagnostic', 'Gold', 'Proxy', 'Diagnostic'] },
              noise_floor: { type: 'number' },
              min_sweep_points: { type: 'number' },
            },
            required: ['metric'],
          },
        },
      },
      required: ['root_idea'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const rootIdea = reqStr(args, 'root_idea', 'egg_init');
        const batch = [
          {
            event: 'RegisterArtifact',
            record: {
              id: 'ci_harness',
              author: 'ci_system',
              content_sha: 'bootstrap_harness',
              dom: null,
              cod: null,
              implements: null,
              uses: [],
              perf_metrics: [],
            },
          },
        ];
        for (let i = 0; i < (args.specs || []).length; i++) {
          const sp = args.specs[i];
          const lbl = `egg_init.specs[${i}]`;
          batch.push({
            event: 'DefineSpec',
            name: stripSpecPrefix(reqStr(sp, 'name', lbl), lbl),
            dom: parseTy(reqStr(sp, 'dom', lbl)),
            cod: parseTy(reqStr(sp, 'cod', lbl)),
          });
        }
        for (let i = 0; i < (args.slas || []).length; i++) {
          const sla = args.slas[i];
          const lbl = `egg_init.slas[${i}]`;
          const metric = validateMetricName(sla?.metric, lbl);
          const hasMin = sla?.min_lo !== undefined && sla?.min_lo !== null;
          const hasMax = sla?.max_hi !== undefined && sla?.max_hi !== null;
          if (!hasMin && !hasMax) {
            throw new Error(`${lbl}: provide at least one of min_lo or max_hi`);
          }
          const minLo = hasMin ? Number(sla.min_lo) : -1000000000;
          const maxHi = hasMax ? Number(sla.max_hi) : 1000000000;
          if (!Number.isFinite(minLo) || !Number.isFinite(maxHi)) {
            throw new Error(`${lbl}: min_lo and max_hi must be finite numbers`);
          }
          if (minLo > maxHi) {
            throw new Error(`${lbl}: min_lo (${minLo}) must be <= max_hi (${maxHi})`);
          }
          batch.push({
            event: 'SetSla',
            metric,
            min_lo: minLo,
            max_hi: maxHi,
          });
        }
        for (let i = 0; i < (args.metrics || []).length; i++) {
          batch.push(buildDeclareMetricEvent(args.metrics[i], `egg_init.metrics[${i}]`));
        }
        clearSidecars(root);
        await runEgg(root, ['init', rootIdea]);
        await runEgg(root, ['append-batch', JSON.stringify(batch)]);
        if (
          !trustedChildTaskId() &&
          !invariantsInjectedThisTurn &&
          process.env.EGG_DISABLE_PROMPT_INJECT !== '1'
        ) {
          pendingInitInvariants = true;
        }
        return ok(await nextStepWithHandles(root));
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 2. Flat Sequential Workflow Planner
  pi.registerTool({
    name: 'egg_plan_workflow',
    label: 'Plan Sequential Workflow',
    description:
      'Attach an ordered sequential workflow (compiled into Then(step1, Then(step2, ...))) to the root HTN task. Prefer this over egg_plan(add_refinement) for Explore -> OpenBestOf -> WantDep / Refine / Gate pipelines. Automatically registers clean string handles for egg_lease.',
    parameters: {
      type: 'object',
      properties: {
        htn_id: {
          type: 'string',
          description: 'HTN task ID to decompose (defaults to root_idea from egg_init if omitted).',
        },
        plan_id: { type: 'string', description: 'Unique plan name (default: "plan_1").' },
        supersedes_plan_id: {
          type: 'string',
          description: 'Optional prior plan_id superseded by this plan (atomically batches AddRefinement + SupersedePlan and prunes stale handles).',
        },
        support_art: { type: 'string', description: 'Backing artifact ID (default: "ci_harness").' },
        steps: {
          type: 'array',
          description: 'Ordered sequential steps to execute one after another.',
          items: {
            type: 'object',
            properties: {
              kind: {
                type: 'string',
                enum: ['explore', 'parallel_explore', 'best_of', 'refine', 'require', 'want_dep', 'gate', 'resolve_hyp'],
              },
              type: {
                type: 'string',
                enum: ['explore', 'parallel_explore', 'best_of', 'refine', 'require', 'want_dep', 'gate', 'resolve_hyp'],
                description: 'Alias for kind (e.g. { type: "resolve_hyp", claim, scope?, min_tier? }).',
              },
              topic: { type: 'string', description: 'For explore: topic name (creates handle "explore:<topic>").' },
              topics: {
                type: 'array',
                items: { type: 'string' },
                description: 'For parallel_explore: array of topic names run in parallel via GAnd(Explore(...), ...), creating handles "explore:<topic>" for each.',
              },
              choice: { type: 'string', description: 'For best_of: unique choice ID used by egg_add_contender.' },
              slot: { type: 'string', description: 'For best_of or want_dep: winner slot name (default: "best_<choice>").' },
              metric: { type: 'string', description: 'For best_of or require: metric name.' },
              dir: { type: 'string', enum: ['max', 'min'], description: 'For best_of: max or min (default: "max").' },
              term: { type: 'string', description: 'For refine/require/want_dep: Term DSL like "spec:integrated".' },
              tag: { type: 'string', description: 'For require: yield tag (optional).' },
              op: {
                type: 'string',
                enum: ['ge', 'le', 'lt', 'min_seeds', 'max_spread'],
                description: 'For require: "ge", "le" (inclusive upper bound, e.g. timeout_rate_pct <= 0.0), "lt", "min_seeds", or "max_spread" (default: "ge").',
              },
              value: { type: 'number', description: 'For require: threshold number.' },
              claim: { type: 'string', description: 'For gate / resolve_hyp: hypothesis claim.' },
              scope: { type: 'string', description: 'For gate / resolve_hyp: scope (default: "global").' },
              min_tier: { type: 'number', description: 'For gate / resolve_hyp: min evidence tier 1..3 (default: 2).' },
            },
          },
        },
      },
      required: ['steps'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const htnId = args.htn_id?.trim() || readRootIdea(root);
        if (!htnId) throw new Error('htn_id is required (or call egg_init first)');
        if (!Array.isArray(args.steps) || args.steps.length === 0) {
          throw new Error('steps must be a non-empty array');
        }

        const builtSteps = [];
        const newHandles = [];
        const planId = (args.plan_id && args.plan_id.trim()) || 'plan_1';
        const supersedesPlanId =
          args.supersedes_plan_id && args.supersedes_plan_id.trim()
            ? args.supersedes_plan_id.trim()
            : undefined;
        const existingHandles = readJsonFile(handlesPath(root), {});
        const knownSlots = new Set(existingHandles._slots || []);

        for (let i = 0; i < args.steps.length; i++) {
          const st = args.steps[i];
          const stepKind =
            typeof st?.kind === 'string' && st.kind.trim()
              ? st.kind.trim()
              : typeof st?.type === 'string' && st.type.trim()
                ? st.type.trim()
                : '';
          const lbl = `steps[${i}] (${stepKind || 'unknown'})`;
          let goal;
          if (stepKind === 'explore') {
            const topic = reqStr(st, 'topic', lbl);
            goal = { Explore: topic };
            newHandles.push([`explore:${topic}`, { goal, plan_id: planId, topic }]);
          } else if (stepKind === 'parallel_explore') {
            if (!Array.isArray(st.topics) || st.topics.length === 0) {
              throw new Error(`${lbl}: "topics" must be a non-empty array of topic strings`);
            }
            const expGoals = st.topics.map((raw, j) => {
              if (typeof raw !== 'string' || !raw.trim()) {
                throw new Error(`${lbl}.topics[${j}]: topic must be a non-empty string`);
              }
              const t = raw.trim();
              const g = { Explore: t };
              newHandles.push([`explore:${t}`, { goal: g, plan_id: planId, topic: t }]);
              return g;
            });
            goal = expGoals.reduceRight((acc, cur) => ({ And: [cur, acc] }));
          } else if (stepKind === 'best_of') {
            const choice = reqStr(st, 'choice', lbl);
            const metric = validateMetricName(st.metric, lbl);
            const slot = (st.slot && st.slot.trim()) || `best_${choice}`;
            knownSlots.add(slot);
            goal = {
              OpenBestOf: {
                dir: st.dir === 'min' || st.dir === 'Min' ? 'Min' : 'Max',
                metric,
                slot,
                choice,
              },
            };
          } else if (stepKind === 'refine') {
            const termStr = reqStr(st, 'term', lbl);
            goal = { RefineTerm: parseTermExpr(termStr) };
            newHandles.push([`refine:${termStr}`, { goal, implements: termStr, plan_id: planId }]);
          } else if (stepKind === 'require') {
            const termStr = reqStr(st, 'term', lbl);
            const metric = validateMetricName(st.metric, lbl);
            const op = String(st.op || 'ge').trim().toLowerCase();
            const pred = buildPred({ metric, op, value: st.value });
            const tag = (st.tag && st.tag.trim()) || termStr.replace(/[^A-Za-z0-9_]/g, '_');
            goal = { RequireTerm: { term: parseTermExpr(termStr), tag, pred } };
            newHandles.push([`require:${tag}`, { goal, implements: termStr, tag, plan_id: planId }]);
          } else if (stepKind === 'want_dep') {
            const termStr = reqStr(st, 'term', lbl);
            const slot = reqStr(st, 'slot', lbl);
            if (knownSlots.size > 0 && !knownSlots.has(slot)) {
              const avail = [...knownSlots].map((s) => `"${s}"`).join(', ');
              throw new Error(
                `${lbl}: slot "${slot}" does not match any preceding best_of slot (available: ${avail}). Set want_dep.slot to the exact slot bound by best_of.`
              );
            }
            goal = { WantDepTerm: { term: parseTermExpr(termStr), slot } };
            newHandles.push([`want_dep:${slot}`, { goal, implements: termStr, slot, plan_id: planId }]);
          } else if (stepKind === 'gate') {
            const claim = reqStr(st, 'claim', lbl);
            goal = {
              Gate: {
                hyp: { claim, scope: st.scope || 'global' },
                min_tier: st.min_tier ?? 2,
              },
            };
            newHandles.push([`gate:${claim}`, { goal, plan_id: planId }]);
          } else if (stepKind === 'resolve_hyp') {
            const claim = reqStr(st, 'claim', lbl);
            const scope = typeof st.scope === 'string' && st.scope.trim() ? st.scope.trim() : 'global';
            const rawTier = st.min_tier === undefined || st.min_tier === null ? 2 : Number(st.min_tier);
            if (!Number.isFinite(rawTier) || !Number.isInteger(rawTier) || rawTier < 1 || rawTier > 3) {
              throw new Error(`${lbl}: min_tier must be an integer 1..3`);
            }
            goal = {
              ResolveHyp: {
                hyp: { claim, scope },
                min_tier: Math.trunc(rawTier),
              },
            };
            newHandles.push([`hyp:${claim}`, { goal, claim, scope, min_tier: Math.trunc(rawTier), plan_id: planId }]);
          } else {
            throw new Error(`${lbl}: unknown step kind "${stepKind}"`);
          }
          builtSteps.push(goal);
        }

        const subgoal = builtSteps.reduceRight((acc, cur) => ({ Then: [cur, acc] }));
        const addRefEv = {
          event: 'AddRefinement',
          htn_id: htnId,
          plan_id: planId,
          subgoal,
          support_art: args.support_art || 'ci_harness',
        };
        if (supersedesPlanId) {
          const batch = [
            addRefEv,
            {
              event: 'SupersedePlan',
              htn_id: htnId,
              old_plan_id: supersedesPlanId,
              new_plan_id: planId,
            },
          ];
          await runEgg(root, ['append-batch', JSON.stringify(batch)]);
          pruneHandles(root, {
            type: 'supersede_plan',
            old_plan_id: supersedesPlanId,
            new_plan_id: planId,
          });
        } else {
          await runEgg(root, ['append', JSON.stringify(addRefEv)]);
        }
        const map = readJsonFile(handlesPath(root), {});
        map._active_plan = planId;
        if (knownSlots.size > 0) {
          map._slots = [...knownSlots];
        }
        for (const [h, info] of newHandles) map[h] = info;
        writeJsonFile(handlesPath(root), map);
        return ok(await nextStepWithHandles(root));
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 3. Flat Contender Registration for OpenBestOf (monolithic specs AND Divide-and-Conquer stages + shared_deps)
  pi.registerTool({
    name: 'egg_add_contender',
    label: 'Add OpenBestOf Contender',
    description:
      'Add a competing contender to an OpenBestOf choice. Pass `stages` (and optional `shared_deps` / `combinator`) to build a Divide-and-Conquer multi-stage contender atomically (registering `leaf:<stage>` handles for parallel workers + `contender:<choice>:<approach_id>` for integration/scoring). Or omit `stages` to auto-define a single spec (or use an explicit `term`).',
    parameters: {
      type: 'object',
      properties: {
        choice: { type: 'string', description: 'OpenBestOf choice ID from egg_plan_workflow.' },
        approach_id: { type: 'string', description: 'Unique short contender name (e.g. "egraph_native").' },
        term: {
          type: 'string',
          description: 'Optional existing Term DSL (e.g. "compose(spec:a, spec:b)"). Mutually exclusive with `stages`. If both omitted, auto-defines spec `<choice>__<approach_id>`.',
        },
        dom: { type: 'string', description: 'Input type schema when auto-defining spec (default: "Unit").' },
        cod: { type: 'string', description: 'Output type schema when auto-defining spec (default: "Artifact").' },
        combinator: {
          type: 'string',
          enum: ['compose', 'and'],
          description: 'When `stages` is provided: combine stages via typed pipeline ("compose", default) or parallel conjunction ("and").',
        },
        shared_deps: {
          type: 'array',
          items: { type: 'string' },
          description: 'When `stages` is provided: existing already-defined shared spec names (e.g. ["mock_fleet"]) prepended to the pipeline/conjunction (reused without re-defining so congruence closure fires across contenders).',
        },
        stages: {
          type: 'array',
          description: 'Optional Divide-and-Conquer leaf specs [{name, dom, cod, brief_chars?, files?, loc_estimate?}] to define and compose atomically for this contender.',
          items: {
            type: 'object',
            properties: {
              name: { type: 'string' },
              dom: { type: 'string' },
              cod: { type: 'string' },
              brief_chars: { type: 'number', description: 'Optional worker brief length estimate (advisory threshold: 4000).' },
              files: { description: 'Optional file count (number) or list of file paths (advisory threshold: 4).' },
              loc_estimate: { type: 'number', description: 'Optional LOC estimate (advisory threshold: 400).' },
            },
            required: ['name', 'dom', 'cod'],
          },
        },
        sla_checks: {
          type: 'array',
          description:
            'Required hard predicates this contender must satisfy: [{metric, op: "ge"|"le"|"lt"|"min_seeds"|"max_spread", value}]. Prefer "le" (<=) for inclusive upper bounds, "min_seeds" (>= N distinct replicates), and "max_spread" (max - min <= D).',
          items: {
            type: 'object',
            properties: {
              metric: { type: 'string' },
              op: { type: 'string', enum: ['ge', 'le', 'lt', 'min_seeds', 'max_spread'] },
              value: { type: 'number' },
            },
            required: ['metric', 'op', 'value'],
          },
        },
        support_art: { type: 'string', description: 'Backing artifact ID (default: "ci_harness").' },
      },
      required: ['choice', 'approach_id', 'sla_checks'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const choice = reqStr(args, 'choice', 'egg_add_contender');
        const approachId = reqStr(args, 'approach_id', 'egg_add_contender');
        const tag = `${choice}__${approachId}`;
        const supportArt = args.support_art || 'ci_harness';
        const pred = buildChecksPred(args.sla_checks, 'egg_add_contender');
        const handle = `contender:${choice}:${approachId}`;

        const hasStages = Array.isArray(args.stages) && args.stages.length > 0;
        if (hasStages) {
          if (args.term && args.term.trim()) {
            throw new Error(
              "egg_add_contender: Pass EITHER 'stages' (recommended for decomposed contenders) OR 'term' (monolithic), not both."
            );
          }
          const definedSpecs = readDefinedSpecs(root);
          const built = validateAndBuildComposite({
            stages: args.stages,
            sharedDeps: args.shared_deps || [],
            combinator: args.combinator || 'compose',
            definedSpecs,
            ctxLabel: 'egg_add_contender',
          });

          if (built.allNames.includes(tag)) {
            throw new Error(
              `egg_add_contender: outer contender spec "${tag}" cannot duplicate a stage or shared_deps name`
            );
          }

          const existingTagSpec = definedSpecs.get(tag);
          if (
            existingTagSpec &&
            (existingTagSpec.dom !== built.effectiveDom || existingTagSpec.cod !== built.effectiveCod)
          ) {
            throw new Error(
              `egg_add_contender: outer contender spec "${tag}" conflicts with existing spec signature "${existingTagSpec.dom} -> ${existingTagSpec.cod}" (got "${built.effectiveDom} -> ${built.effectiveCod}")`
            );
          }

          const subgoal = {
            RequireTerm: {
              term: { SpecAtom: tag },
              tag,
              pred,
            },
          };

          const batch = [
            ...built.stages.map((st) => ({
              event: 'DefineSpec',
              name: st.name,
              dom: parseTy(st.dom),
              cod: parseTy(st.cod),
            })),
            ...(existingTagSpec
              ? []
              : [
                  {
                    event: 'DefineSpec',
                    name: tag,
                    dom: parseTy(built.effectiveDom),
                    cod: parseTy(built.effectiveCod),
                  },
                ]),
            {
              event: 'DecomposeSpec',
              spec_name: tag,
              body: built.term,
            },
            {
              event: 'WatchTerm',
              name: tag,
              term: { SpecAtom: tag },
            },
            {
              event: 'AddCandidate',
              choice,
              approach_id: approachId,
              subgoal,
              target_tag: tag,
              support_art: supportArt,
            },
          ];
          await runEgg(root, ['append-batch', JSON.stringify(batch)]);

          // Register contender handle (flat `spec:<tag>`, staged: true) + stage leaf handles
          const existingMap = readJsonFile(handlesPath(root), {});
          const activePlan = typeof existingMap._active_plan === 'string' ? existingMap._active_plan : undefined;
          const overwriteEntries = [
            [
              handle,
              {
                goal: subgoal,
                implements: `spec:${tag}`,
                tag,
                spec: tag,
                choice,
                ...(activePlan ? { plan_id: activePlan } : {}),
                dom: built.effectiveDom,
                cod: built.effectiveCod,
                staged: true,
              },
            ],
            ...built.stages.map((st) => [
              `leaf:${st.name}`,
              {
                goal: { RefineTerm: { SpecAtom: st.name } },
                implements: `spec:${st.name}`,
                spec: st.name,
                choices: [choice],
                ...(activePlan ? { plan_id: activePlan } : {}),
                dom: st.dom,
                cod: st.cod,
              },
            ]),
          ];
          registerHandles(root, overwriteEntries, { overwrite: true });

          // Register shared_deps leaf handles only if not already present (merging choices/shared flag)
          if (built.sharedDeps.length > 0) {
            registerHandles(
              root,
              built.sharedDeps.map((dep) => {
                const sig = definedSpecs.get(dep);
                return [
                  `leaf:${dep}`,
                  {
                    goal: { RefineTerm: { SpecAtom: dep } },
                    implements: `spec:${dep}`,
                    spec: dep,
                    shared: true,
                    choices: [choice],
                    ...(activePlan ? { plan_id: activePlan } : {}),
                    ...(sig ? { dom: sig.dom, cod: sig.cod } : {}),
                  },
                ];
              }),
              { overwrite: false }
            );
          }

          const advisory = buildSizeAdvisory(
            args.stages.map((st, idx) => ({
              label: `leaf:${built.stages[idx]?.name || st?.name || idx}`,
              brief_chars: st?.brief_chars,
              files: st?.files,
              loc_estimate: st?.loc_estimate,
            }))
          );

          const leafSummary = [
            ...built.sharedDeps.map((dep) => {
              const sig = definedSpecs.get(dep);
              const tyStr = sig ? `\`${sig.dom} -> ${sig.cod}\`, ` : '';
              return `  - \`leaf:${dep}\` (shared dep, ${tyStr}implements \`spec:${dep}\`)`;
            }),
            ...built.stages.map(
              (st) => `  - \`leaf:${st.name}\` (\`${st.dom} -> ${st.cod}\`, implements \`spec:${st.name}\`)`
            ),
          ];
          const snap = await nextStepWithHandles(root);
          const note = [
            `Registered staged contender \`${handle}\` (\`spec:${tag}\` = \`${built.dsl}\`, type \`${built.effectiveDom} -> ${built.effectiveCod}\`):`,
            `- Build & prove leaves independently via \`leaf:<stage>\` handles:`,
            ...leafSummary,
            `- When ready to integrate, submit the integrated artifact with flat \`implements: "spec:${tag}"\` (never a nested \`compose(...)\` string; \`dom: "${built.effectiveDom}"\`, \`cod: "${built.effectiveCod}"\`), or use \`${handle}\` for integrate/cap only.`,
            ...(advisory ? ['', advisory] : []),
            '',
            snap,
          ].join('\n');
          return ok(note);
        }

        // Standard single-spec or explicit-term path
        const dom = (args.dom && args.dom.trim()) || 'Unit';
        const cod = (args.cod && args.cod.trim()) || 'Artifact';
        let termStr;
        const batch = [];
        if (args.term && args.term.trim()) {
          termStr = args.term.trim();
        } else {
          batch.push({
            event: 'DefineSpec',
            name: tag,
            dom: parseTy(dom),
            cod: parseTy(cod),
          });
          termStr = `spec:${tag}`;
        }

        const subgoal = {
          RequireTerm: {
            term: parseTermExpr(termStr),
            tag,
            pred,
          },
        };
        batch.push({
          event: 'AddCandidate',
          choice,
          approach_id: approachId,
          subgoal,
          target_tag: tag,
          support_art: supportArt,
        });

        if (batch.length === 1) {
          await runEgg(root, ['append', JSON.stringify(batch[0])]);
        } else {
          await runEgg(root, ['append-batch', JSON.stringify(batch)]);
        }

        const existingMap = readJsonFile(handlesPath(root), {});
        const activePlan = typeof existingMap._active_plan === 'string' ? existingMap._active_plan : undefined;
        registerHandle(root, handle, {
          goal: subgoal,
          implements: termStr,
          tag,
          spec: tag,
          choice,
          ...(activePlan ? { plan_id: activePlan } : {}),
          ...(args.term ? {} : { dom, cod }),
        });

        const snap = await nextStepWithHandles(root);
        const note = [
          `Registered contender \`${handle}\`:`,
          `- Builder submits with \`implements: "${termStr}"\`${args.term ? '' : `, \`dom: "${dom}"\`, \`cod: "${cod}"\``}`,
          `- Lease via \`egg_lease({ action: "assign", worker_id: "...", target: "${handle}" })\``,
          '',
          snap,
        ].join('\n');
        return ok(note);
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 4. Plan / Structure tool (specs, watched terms, SLAs, supersede_plan, and advanced custom combinators)
  pi.registerTool({
    name: 'egg_plan',
    label: 'Define Spec / Watch / SLA',
    description:
      'Define typed specs (`define_spec`), watch composite Terms (`watch`), set SLA targets (`set_sla`), declare metric roles & noise floors (`declare_metric`), supersede an old plan (`supersede_plan`), or attach advanced custom combinator goals (`add_refinement`, `add_candidate`). For standard Explore -> OpenBestOf -> WantDep workflows, prefer `egg_plan_workflow`, `egg_add_contender`, and `egg_decompose`.',
    parameters: {
      type: 'object',
      properties: {
        action: {
          type: 'string',
          enum: ['define_spec', 'watch', 'set_sla', 'declare_metric', 'add_refinement', 'add_candidate', 'supersede_plan'],
        },
        name: { type: 'string', description: 'Spec name or watch name.' },
        dom: { type: 'string' },
        cod: { type: 'string' },
        term: { type: 'string', description: 'Term DSL: spec:x, compose(a, b), and(a, b).' },
        metric: { type: 'string' },
        min_lo: { type: 'number' },
        max_hi: { type: 'number' },
        role: {
          type: 'string',
          enum: ['gold', 'proxy', 'diagnostic', 'Gold', 'Proxy', 'Diagnostic'],
          description: 'For declare_metric: metric role ("gold", "proxy", or "diagnostic"; default: "gold").',
        },
        noise_floor: {
          type: 'number',
          description: 'For declare_metric: empirical noise floor >= 0 (default: 0).',
        },
        min_sweep_points: {
          type: 'number',
          description: 'For declare_metric: minimum sweep points >= 0 (default: 0).',
        },
        htn_id: { type: 'string', description: 'HTN task ID (defaults to root_idea for add_refinement / supersede_plan).' },
        plan_id: { type: 'string' },
        old_plan_id: { type: 'string', description: 'For supersede_plan: superseded plan ID.' },
        new_plan_id: { type: 'string', description: 'For supersede_plan: replacement active plan ID.' },
        choice: { type: 'string' },
        approach_id: { type: 'string' },
        target_tag: { type: 'string' },
        support_art: { type: 'string', description: 'Backing artifact ID (default: "ci_harness").' },
        subgoal: {
          type: 'object',
          description:
            'Advanced Goal descriptor: {kind:"explore",topic} | {kind:"refine",term} | {kind:"require",term,tag,pred:{ge|le|lt|min_seeds|max_spread:{metric,value}}} | {kind:"want_dep",term,slot} | {kind:"gate"|"resolve_hyp",claim,scope?,min_tier?} | {kind:"open_best_of",dir:"max"|"min",metric,slot,choice} | {kind:"then",first,second} | {kind:"fallback",primary,backup}.',
        },
      },
      required: ['action'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const sup = args.support_art || 'ci_harness';
        switch (args.action) {
          case 'define_spec':
            await runEgg(root, [
              'define-spec',
              reqStr(args, 'name', 'define_spec'),
              reqStr(args, 'dom', 'define_spec'),
              reqStr(args, 'cod', 'define_spec'),
            ]);
            break;
          case 'watch':
            await runEgg(root, [
              'watch',
              reqStr(args, 'name', 'watch'),
              reqStr(args, 'term', 'watch'),
            ]);
            break;
          case 'set_sla': {
            const metric = validateMetricName(args.metric, 'set_sla');
            const hasMin = args.min_lo !== undefined && args.min_lo !== null;
            const hasMax = args.max_hi !== undefined && args.max_hi !== null;
            if (!hasMin && !hasMax) {
              throw new Error('set_sla: provide at least one of min_lo or max_hi');
            }
            const minLo = hasMin ? Number(args.min_lo) : -1000000000;
            const maxHi = hasMax ? Number(args.max_hi) : 1000000000;
            if (!Number.isFinite(minLo) || !Number.isFinite(maxHi)) {
              throw new Error('set_sla: min_lo and max_hi must be finite numbers');
            }
            if (minLo > maxHi) {
              throw new Error(`set_sla: min_lo (${minLo}) must be <= max_hi (${maxHi})`);
            }
            await runEgg(root, [
              'set-sla',
              metric,
              String(minLo),
              String(maxHi),
            ]);
            break;
          }
          case 'declare_metric': {
            const ev = buildDeclareMetricEvent(args, 'declare_metric');
            await runEgg(root, ['append', JSON.stringify(ev)]);
            break;
          }
          case 'add_refinement': {
            const htnId = args.htn_id?.trim() || readRootIdea(root);
            if (!htnId) throw new Error('add_refinement requires htn_id');
            const planId = (args.plan_id && args.plan_id.trim()) || 'plan_1';
            const built = buildGoal(args.subgoal);
            await runEgg(root, [
              'append',
              JSON.stringify({
                event: 'AddRefinement',
                htn_id: htnId,
                plan_id: planId,
                subgoal: built,
                support_art: sup,
              }),
            ]);
            const map = readJsonFile(handlesPath(root), {});
            map._active_plan = planId;
            writeJsonFile(handlesPath(root), map);
            break;
          }
          case 'add_candidate': {
            const choice = reqStr(args, 'choice', 'add_candidate');
            const approachId = reqStr(args, 'approach_id', 'add_candidate');
            const built = buildGoal(args.subgoal);
            const tag = args.target_tag || approachId;
            await runEgg(root, [
              'append',
              JSON.stringify({
                event: 'AddCandidate',
                choice,
                approach_id: approachId,
                subgoal: built,
                target_tag: tag,
                support_art: sup,
              }),
            ]);
            const map = readJsonFile(handlesPath(root), {});
            const activePlan = typeof map._active_plan === 'string' ? map._active_plan : undefined;
            registerHandle(root, `contender:${choice}:${approachId}`, {
              goal: built,
              tag,
              choice,
              ...(activePlan ? { plan_id: activePlan } : {}),
            });
            break;
          }
          case 'supersede_plan': {
            const htnId = args.htn_id?.trim() || readRootIdea(root);
            if (!htnId) throw new Error('supersede_plan requires htn_id (or call egg_init first)');
            const oldPlanId = reqStr(args, 'old_plan_id', 'supersede_plan');
            const newPlanId = reqStr(args, 'new_plan_id', 'supersede_plan');
            await runEgg(root, [
              'append',
              JSON.stringify({
                event: 'SupersedePlan',
                htn_id: htnId,
                old_plan_id: oldPlanId,
                new_plan_id: newPlanId,
              }),
            ]);
            pruneHandles(root, {
              type: 'supersede_plan',
              old_plan_id: oldPlanId,
              new_plan_id: newPlanId,
            });
            break;
          }
          default:
            throw new Error(`unknown action ${args.action}`);
        }
        return ok(await nextStepWithHandles(root));
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 5. Submit immutable artifact (stamps trusted SUBZERO_AGENT_NAME when inside a subzero child!)
  pi.registerTool({
    name: 'egg_submit',
    label: 'Submit Artifact',
    description:
      'Register an immutable artifact (draft code, harness, model, dataset, or report) with optional typed contract (dom/cod), target Term it implements, provenance uses, explore topic tag, exported interfaces, and measured intensional perf metrics. Inside a subzero child, author is automatically stamped from SUBZERO_AGENT_NAME.',
    parameters: {
      type: 'object',
      properties: {
        id: { type: 'string', description: 'Unique immutable artifact ID.' },
        author: {
          type: 'string',
          description: 'Author/role (defaults to "coordinator" in parent session; auto-overridden by SUBZERO_AGENT_NAME inside subzero children).',
        },
        content_sha: { type: 'string', description: 'File path, git SHA, or content hash (defaults to task:<SUBZERO_TASK_ID> in a child).' },
        kind: {
          type: 'string',
          enum: ['impl', 'harness', 'report'],
          description: 'Optional artifact kind ("impl", "harness", or "report"). Harness artifacts require oracle_verified: true on egg_verify when active SLAs exist.',
        },
        dom: { type: 'string', description: 'Optional input type schema (auto-inherited from implements spec if omitted).' },
        cod: { type: 'string', description: 'Optional output type schema (auto-inherited from implements spec if omitted).' },
        implements: {
          type: 'string',
          description:
            'Optional Term DSL (e.g. "spec:my_spec") or registered handle (e.g. "leaf:foo", "contender:choice:approach") this artifact refines.',
        },
        spec_name: {
          type: 'string',
          description: 'Optional explicit spec name for exported interfaces (defaults to implements spec or artifact id).',
        },
        topic: {
          type: 'string',
          description: 'Optional Explore topic name — atomically batches TagExploreArtifact so pass_critic auto-closes Explore(topic).',
        },
        explore_topic: {
          type: 'string',
          description: 'Alias for `topic` (Explore topic name).',
        },
        exports: {
          type: 'array',
          description: 'Optional exported interface entries: [{file, symbols (or exports): string[], signature?: string}].',
          items: {
            type: 'object',
            properties: {
              file: { type: 'string' },
              symbols: { type: 'array', items: { type: 'string' } },
              exports: { type: 'array', items: { type: 'string' } },
              signature: { type: 'string' },
            },
            required: ['file'],
          },
        },
        uses: {
          type: 'array',
          description: 'Optional provenance edges: [{parent, facet?}] or shorthand artifact ID strings (e.g. ["mock_fleet_r1"]; default facet "*"). Must be registered egg-mind artifact IDs, not repo file paths.',
          items: {
            anyOf: [
              { type: 'string' },
              {
                type: 'object',
                properties: { parent: { type: 'string' }, facet: { type: 'string' } },
                required: ['parent'],
              },
            ],
          },
        },
        perf_metrics: {
          type: 'array',
          description: 'Optional intensional metrics: [{metric, lo, hi}].',
          items: {
            type: 'object',
            properties: { metric: { type: 'string' }, lo: { type: 'number' }, hi: { type: 'number' } },
            required: ['metric', 'lo', 'hi'],
          },
        },
        brief_chars: { type: 'number', description: 'Optional worker brief length metadata.' },
        files: {
          type: 'array',
          items: { type: 'string' },
          description: 'Optional array of file path strings created or modified (e.g. ["src/foo.py"]).',
        },
        loc_estimate: { type: 'number', description: 'Optional LOC estimate metadata.' },
      },
      required: ['id'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const childAgent = trustedChildAgent();
        const childTask = trustedChildTaskId();
        const author =
          childAgent ||
          (typeof args.author === 'string' && args.author.trim() ? args.author.trim() : 'coordinator');
        const contentSha = args.content_sha || (childTask ? `task:${childTask}` : 'unspecified');
        const id = validateArtId(args.id, 'egg_submit.id');
        if (args.files !== undefined && args.files !== null) {
          if (
            !Array.isArray(args.files) ||
            args.files.some((f) => typeof f !== 'string' || !f.trim())
          ) {
            throw new Error('files must be an array of file path strings (e.g. ["src/foo.py"])');
          }
        }
        const rawTopic =
          typeof args.topic === 'string' && args.topic.trim()
            ? args.topic
            : typeof args.explore_topic === 'string' && args.explore_topic.trim()
              ? args.explore_topic
              : undefined;
        const topic = rawTopic ? rawTopic.trim() : undefined;
        const isExploreReport = args.kind === 'report' && Boolean(topic);
        const submitNotes = [];

        let resolvedImplements = null;
        if (args.implements !== undefined && args.implements !== null) {
          const rawImpl = String(args.implements).trim();
          if (rawImpl) {
            if (isExploreReport) {
              submitNotes.push(
                `Note: exploration reports close Explore(${topic}) via TagExploreArtifact and do not bind to downstream 'implements' specs — omitted 'implements' to prevent [inactive-spec-submit].`
              );
            } else {
              const handles = readJsonFile(handlesPath(root), {});
              let matched;
              if (
                !rawImpl.startsWith('_') &&
                Object.prototype.hasOwnProperty.call(handles, rawImpl) &&
                typeof handles[rawImpl]?.implements === 'string' &&
                handles[rawImpl].implements.trim()
              ) {
                matched = handles[rawImpl].implements.trim();
              } else if (rawImpl.startsWith('leaf:')) {
                matched = `spec:${stripSpecPrefix(rawImpl.slice('leaf:'.length), 'egg_submit.implements')}`;
              } else {
                matched = rawImpl;
              }
              resolvedImplements = parseTermExpr(matched);
            }
          }
        }
        let dom = typeof args.dom === 'string' && args.dom.trim() ? parseTy(args.dom) : null;
        let cod = typeof args.cod === 'string' && args.cod.trim() ? parseTy(args.cod) : null;
        const implementsLeaf =
          typeof resolvedImplements?.SpecAtom === 'string'
            ? stripSpecPrefix(resolvedImplements.SpecAtom, 'egg_submit.implements')
            : undefined;
        if (implementsLeaf) {
          const definedSpecs = readDefinedSpecs(root);
          const specSig = definedSpecs.get(implementsLeaf);
          if (specSig) {
            const expectedDom = parseTy(specSig.dom);
            const expectedCod = parseTy(specSig.cod);
            if (dom && JSON.stringify(dom) !== JSON.stringify(expectedDom)) {
              throw new Error(
                `egg_submit: dom mismatch for spec "${implementsLeaf}" — expected "${specSig.dom}" (spec signature "${specSig.dom} -> ${specSig.cod}"), got "${args.dom}". Omit dom/cod to auto-inherit the spec signature.`
              );
            }
            if (cod && JSON.stringify(cod) !== JSON.stringify(expectedCod)) {
              throw new Error(
                `egg_submit: cod mismatch for spec "${implementsLeaf}" — expected "${specSig.cod}" (spec signature "${specSig.dom} -> ${specSig.cod}"), got "${args.cod}". Omit dom/cod to auto-inherit the spec signature.`
              );
            }
            if (!dom) dom = expectedDom;
            if (!cod) cod = expectedCod;
          }
        }
        const normalizedUses = (args.uses || []).map((u, idx) => {
          const lbl = `egg_submit.uses[${idx}]`;
          if (typeof u === 'string') {
            const trimmed = u.trim();
            if (looksLikeRepoFilePath(trimmed)) {
              throw new Error(
                `${lbl}: uses expects registered egg-mind artifact IDs (e.g. "mock_fleet_r1"), not repo file paths like "${u}"`
              );
            }
            const parent = validateArtId(u, lbl);
            return [parent.trim(), '*'];
          }
          if (u && typeof u === 'object') {
            const rawParent = u.parent;
            if (typeof rawParent === 'string' && looksLikeRepoFilePath(rawParent.trim())) {
              throw new Error(
                `${lbl}.parent: uses expects registered egg-mind artifact IDs (e.g. "mock_fleet_r1"), not repo file paths like "${rawParent}"`
              );
            }
            const parent = validateArtId(rawParent, `${lbl}.parent`);
            const facet = typeof u.facet === 'string' && u.facet.trim() ? u.facet.trim() : '*';
            return [parent, facet];
          }
          throw new Error(`${lbl}: expected {parent, facet?} object or registered artifact ID string`);
        });

        const autoSupersededParents = [];
        const autoSupersededSet = new Set();
        let filteredUses = normalizedUses;
        if (resolvedImplements && normalizedUses.length > 0) {
          const resolvedImplJson = JSON.stringify(resolvedImplements);
          filteredUses = [];
          for (const [parentId, facet] of normalizedUses) {
            const parentMeta = readArtifactMeta(root, parentId);
            const sameSpec =
              parentMeta.found &&
              parentId !== id &&
              ((implementsLeaf && parentMeta.spec === implementsLeaf) ||
                (parentMeta.implements && JSON.stringify(parentMeta.implements) === resolvedImplJson));
            if (sameSpec) {
              if (!autoSupersededSet.has(parentId)) {
                autoSupersededSet.add(parentId);
                autoSupersededParents.push(parentId);
              }
            } else {
              filteredUses.push([parentId, facet]);
            }
          }
          if (autoSupersededParents.length > 0) {
            submitNotes.push(
              `Note: stripped same-spec parent(s) [${autoSupersededParents.join(', ')}] from runtime 'uses' and linked via non-breaking supersede instead of runtime 'uses'.`
            );
          }
        }

        const record = {
          id,
          author,
          content_sha: contentSha,
          dom,
          cod,
          implements: resolvedImplements,
          uses: filteredUses,
          perf_metrics: (args.perf_metrics || []).map((m, idx) => [
            validateMetricName(m?.metric, `egg_submit.perf_metrics[${idx}]`),
            Number(m.lo),
            Number(m.hi),
          ]),
        };

        const batch = [{ event: 'RegisterArtifact', record }];

        for (const parentId of autoSupersededParents) {
          batch.push({
            event: 'SupersedeArtifact',
            old_art: parentId,
            new_art: id,
            breaking: false,
          });
        }

        if (topic) {
          batch.push({ event: 'TagExploreArtifact', art_id: id, topic });
        }

        const explicitSpecName =
          typeof args.spec_name === 'string' && args.spec_name.trim()
            ? stripSpecPrefix(args.spec_name, 'egg_submit.spec_name')
            : undefined;
        const specNameForInterfaces = explicitSpecName || implementsLeaf || id;

        const normalizedExports = [];
        if (args.exports !== undefined && args.exports !== null) {
          if (!Array.isArray(args.exports)) {
            throw new Error(
              'egg_submit.exports: exports must be an array of { file, symbols, signature? } objects, e.g. [{ file: "src/ops.py", symbols: ["mul", "add"] }]'
            );
          }
          for (let i = 0; i < args.exports.length; i++) {
            const ex = args.exports[i];
            const lbl = `egg_submit.exports[${i}]`;
            if (!ex || typeof ex !== 'object' || Array.isArray(ex)) {
              throw new Error(
                `${lbl}: exports must be an array of { file, symbols, signature? } objects, e.g. [{ file: "src/ops.py", symbols: ["mul", "add"] }] (got ${typeof ex === 'string' ? JSON.stringify(ex) : typeof ex})`
              );
            }
            const file = reqStr(ex, 'file', lbl);
            const rawSyms = Array.isArray(ex?.symbols)
              ? ex.symbols
              : Array.isArray(ex?.exports)
                ? ex.exports
                : [];
            const symbols = rawSyms
              .map((s) => (typeof s === 'string' ? s.trim() : ''))
              .filter(Boolean);
            const signature = typeof ex?.signature === 'string' ? ex.signature.trim() : '';
            normalizedExports.push({ file, symbols, signature });
            batch.push({
              event: 'RegisterInterface',
              art_id: id,
              spec_name: specNameForInterfaces,
              file,
              exports: symbols,
              signature,
            });
          }
        }

        try {
          if (batch.length === 1) {
            await runEgg(root, ['append', JSON.stringify(batch[0])]);
          } else {
            await runEgg(root, ['append-batch', JSON.stringify(batch)]);
          }
        } catch (runErr) {
          const msg = runErr?.message ?? String(runErr);
          if (/toctou|duplicate|already\s+(?:exists|registered)/i.test(msg)) {
            const nextId = /_r(\d+)$/.test(id)
              ? id.replace(/_r(\d+)$/, (_, n) => `_r${Number(n) + 1}`)
              : `${id}_r2`;
            throw new Error(
              `${msg}\nHint: artifact IDs are immutable — bump the revision (e.g. '${nextId}') and link it with egg_observe(action='supersede', old_art_id='${id}', new_art_id='${nextId}').`
            );
          }
          throw runErr;
        }

        if (args.kind === 'harness') {
          const harnesses = readJsonFile(harnessesPath(root), {});
          harnesses[id] = {
            id,
            author,
            oracle_verified: false,
            submitted_at: new Date().toISOString(),
          };
          writeJsonFile(harnessesPath(root), harnesses);
        }

        if (autoSupersededParents.length > 0 || normalizedExports.length > 0) {
          const interfaces = readJsonFile(interfacesPath(root), {});
          let ifaceChanged = false;
          for (const oldArt of autoSupersededParents) {
            if (oldArt in interfaces) {
              delete interfaces[oldArt];
              ifaceChanged = true;
            }
          }
          if (normalizedExports.length > 0) {
            interfaces[id] = {
              art_id: id,
              spec_name: specNameForInterfaces,
              implements: implementsLeaf ?? null,
              author,
              proven: false,
              entries: normalizedExports,
            };
            ifaceChanged = true;
          }
          if (ifaceChanged) {
            writeJsonFile(interfacesPath(root), interfaces);
          }
        }

        const snap = await nextStepWithHandles(root);
        const banners = [...submitNotes];
        if (!resolvedImplements && !isExploreReport && (args.dom || args.cod) && /^- (?:leaves|integrate)\s*:/m.test(snap)) {
          banners.push(
            `⚠️ Registered \`${id}\` with implements=null while leaves/integrate are open. If this implements a leaf or contender integration, re-submit or register with implements: "spec:<name>" so RequireTerm/RefineTerm can advance.`
          );
        }
        if (explicitSpecName && implementsLeaf && explicitSpecName !== implementsLeaf) {
          banners.push(
            `⚠️ Note: spec_name ("${explicitSpecName}") differs from implements spec ("${implementsLeaf}"); indexed under both for egg_interfaces.`
          );
        }
        return ok(banners.length ? `${banners.join('\n')}\n\n${snap}` : snap);
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 6. Verify / Evaluate / Reject artifact (stamps trusted SUBZERO_AGENT_NAME on pass_critic, pass_both, eval_perf & eval_replicate!)
  pi.registerTool({
    name: 'egg_verify',
    label: 'Verify or Score Artifact',
    description:
      'Record verification checks or independent evaluation metrics: pass_mech (tests passed -> status=1), pass_critic (independent reviewer != author -> closes Explore reports, or pairs with pass_mech for status=2/Proven), pass_both (atomically records BOTH pass_mech + pass_critic in one call when critic ran tests AND audited code — still enforces critic != author), eval_perf (independent metric), eval_replicate (per-seed/per-fold replicate measurement with replicate_key & optional run_id), or reject (target optional — auto-inferred from artifact implements or Explore topic; Explore rejections cleanly taint via FlagFlaw). Inside a subzero child, actor is stamped from SUBZERO_AGENT_NAME to prevent self-verification.',
    parameters: {
      type: 'object',
      properties: {
        action: { type: 'string', enum: ['pass_mech', 'pass_critic', 'pass_both', 'eval_perf', 'eval_replicate', 'reject'] },
        art_id: { type: 'string' },
        actor: { type: 'string', description: 'Verifier identity (auto-overridden by SUBZERO_AGENT_NAME for pass_critic/pass_both/eval_perf/eval_replicate in children).' },
        harness_art: { type: 'string', description: 'Harness artifact ID (default: "ci_harness").' },
        metric: { type: 'string', description: 'Short metric identifier (letters, digits, _, ., - only; max 64 chars).' },
        value: { type: 'number', description: 'Measured numeric value for eval_replicate (falls back to lo if omitted).' },
        replicate_key: { type: 'string', description: 'Required replicate identifier for eval_replicate (e.g. "seed=42" or "fold=0").' },
        run_id: { type: 'string', description: 'Optional training/eval run ID for eval_replicate lineage & effective_n tracking.' },
        lo: { type: 'number', description: 'Lower bound (or point metric value when hi is omitted) for eval_perf; also alias for value in eval_replicate.' },
        hi: { type: 'number', description: 'Optional upper bound for eval_perf (defaults to lo for point metrics).' },
        notes: { type: 'string', description: 'Optional measurement notes/context (never put prose inside metric).' },
        target: {
          type: 'string',
          description:
            'Optional for reject (auto-inferred from artifact implements or Explore topic). Accepts Term DSL ("spec:foo"), bare spec name ("foo"), handle ("leaf:foo"), or "explore:<topic>".',
        },
        feedback: { type: 'string', description: 'Actionable revision feedback (for reject; auto-spilled to report_path if >120 chars).' },
        report_path: {
          type: 'string',
          description: 'Optional file path to spill long (>120 char) rejection feedback (existing files are referenced without overwriting).',
        },
        oracle_verified: {
          type: 'boolean',
          description: 'Required true for harness artifacts when active SetSla bounds exist, attesting all SLA bounds are simultaneously satisfiable.',
        },
        oracle_evidence: {
          type: 'string',
          description: 'Optional evidence summary proving SLA oracle feasibility for a harness artifact.',
        },
      },
      required: ['action', 'art_id'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const childAgent = trustedChildAgent();
        const harness =
          args.harness_art !== undefined && args.harness_art !== null
            ? validateArtId(args.harness_art, 'egg_verify.harness_art')
            : 'ci_harness';
        const artId = validateArtId(args.art_id, 'egg_verify.art_id');

        if (args.action === 'pass_both' || args.action === 'pass_critic') {
          const harnesses = readJsonFile(harnessesPath(root), {});
          const isHarness = Object.prototype.hasOwnProperty.call(harnesses, artId);
          if (isHarness && args.oracle_verified !== true) {
            const activeSlas = readActiveSlas(root);
            if (activeSlas.size > 0) {
              throw new Error(
                `egg_verify: harness artifact "${artId}" cannot pass ${args.action} while active SetSla bounds exist (${[...activeSlas.keys()].join(', ')}) without oracle_verified: true proving all active SetSla bounds are simultaneously satisfiable.`
              );
            }
          }

          const criticActor = childAgent || args.actor || 'critic';
          const batch = [];
          if (args.action === 'pass_both') {
            batch.push({
              event: 'RecordCheckPass',
              art_id: artId,
              kind: 'Mech',
              actor: childAgent ? `mech:${childAgent}` : (args.actor || 'ci_runner'),
              harness_art: harness,
            });
          }
          batch.push({
            event: 'RecordCheckPass',
            art_id: artId,
            kind: 'Critic',
            actor: criticActor,
            harness_art: harness,
          });
          if (args.oracle_verified === true) {
            batch.push({
              event: 'RecordEvidence',
              ev_id: `ev_oracle_${artId.replace(/[^A-Za-z0-9_.-]/g, '_')}_${Date.now()}`,
              hyp: { claim: `oracle_feasible:${artId}`, scope: 'global' },
              polarity: 'Supports',
              tier: 2,
              art_id: artId,
              facet: '*',
            });
          }

          if (batch.length === 1) {
            await runEgg(root, ['append', JSON.stringify(batch[0])]);
          } else {
            await runEgg(root, ['append-batch', JSON.stringify(batch)]);
          }

          if (args.oracle_verified === true && isHarness) {
            harnesses[artId] = {
              ...harnesses[artId],
              oracle_verified: true,
              oracle_evidence: typeof args.oracle_evidence === 'string' ? args.oracle_evidence.trim() : '',
              verified_at: new Date().toISOString(),
            };
            writeJsonFile(harnessesPath(root), harnesses);
          }

          const meta = readArtifactMeta(root, artId);
          const independentCritic = !meta.author || meta.author !== criticActor;
          if (independentCritic) {
            const fullyProven = args.action === 'pass_both' || meta.hasMech;
            const provenSpecs = [];
            if (meta.spec && fullyProven) {
              provenSpecs.push(meta.spec);
            }
            const provenTopics = [...meta.topics];
            if (provenSpecs.length > 0 || provenTopics.length > 0) {
              pruneHandles(root, { type: 'proven', specs: provenSpecs, topics: provenTopics });
            }
            if (fullyProven) {
              const interfaces = readJsonFile(interfacesPath(root), {});
              if (interfaces[artId] && interfaces[artId].proven !== true) {
                interfaces[artId].proven = true;
                writeJsonFile(interfacesPath(root), interfaces);
              }
            }
          }

          return ok(await nextStepWithHandles(root));
        }

        let ev;
        if (args.action === 'pass_mech') {
          ev = {
            event: 'RecordCheckPass',
            art_id: artId,
            kind: 'Mech',
            actor: args.actor || (childAgent ? `mech:${childAgent}` : 'ci_runner'),
            harness_art: harness,
          };
        } else if (args.action === 'eval_perf') {
          const metric = validateMetricName(args.metric, 'eval_perf');
          const lo = Number(args.lo);
          const hi = args.hi === undefined || args.hi === null ? lo : Number(args.hi);
          if (!Number.isFinite(lo) || !Number.isFinite(hi)) {
            throw new Error('eval_perf: lo (and optional hi) must be finite numbers');
          }
          ev = {
            event: 'RecordEvalPerf',
            art_id: artId,
            metric,
            lo,
            hi,
            actor: childAgent || args.actor || 'critic',
            harness_art: harness,
          };
        } else if (args.action === 'eval_replicate') {
          const metric = validateMetricName(args.metric, 'eval_replicate');
          const rawVal = args.value !== undefined && args.value !== null ? args.value : args.lo;
          if (rawVal === undefined || rawVal === null) {
            throw new Error('eval_replicate: value (or lo alias) is required');
          }
          const value = Number(rawVal);
          if (!Number.isFinite(value)) {
            throw new Error('eval_replicate: value (or lo alias) must be a finite number');
          }
          const replicateKey = reqStr(args, 'replicate_key', 'eval_replicate');
          const runId = typeof args.run_id === 'string' && args.run_id.trim() ? args.run_id.trim() : undefined;
          ev = {
            event: 'RecordReplicateEval',
            art_id: artId,
            metric,
            value,
            replicate_key: replicateKey,
            ...(runId ? { run_id: runId } : {}),
            actor: childAgent || args.actor || 'critic',
            harness_art: harness,
          };
        } else if (args.action === 'reject') {
          // Validate & resolve target BEFORE writing any spill file!
          // If caller passed target === artId (a bare artifact ID), auto-ignore target and infer goal from artId.
          const rawTargetRaw = typeof args.target === 'string' ? args.target.trim() : '';
          const hasTargetArg = rawTargetRaw.length > 0 && rawTargetRaw !== artId;
          const rawTarget = hasTargetArg ? rawTargetRaw : '';
          let rejectMode; // 'reject_review' | 'flag_flaw'
          let targetTerm = null;

          if (hasTargetArg) {
            if (rawTarget.startsWith('explore:')) {
              const topic = rawTarget.slice('explore:'.length).trim();
              if (!topic) {
                throw new Error('egg_verify(reject): explore target must include a topic (e.g. "explore:my_topic")');
              }
              rejectMode = 'flag_flaw';
            } else {
              const handles = readJsonFile(handlesPath(root), {});
              const definedSpecs = readDefinedSpecs(root);
              let resolvedStr;
              if (
                !rawTarget.startsWith('_') &&
                Object.prototype.hasOwnProperty.call(handles, rawTarget) &&
                typeof handles[rawTarget]?.implements === 'string' &&
                handles[rawTarget].implements.trim()
              ) {
                resolvedStr = handles[rawTarget].implements.trim();
              } else if (rawTarget.startsWith('leaf:')) {
                resolvedStr = `spec:${stripSpecPrefix(rawTarget.slice('leaf:'.length), 'reject.target')}`;
              } else if (!rawTarget.includes(':') && !rawTarget.includes('(') && definedSpecs.has(rawTarget)) {
                resolvedStr = `spec:${rawTarget}`;
              } else {
                resolvedStr = rawTarget;
              }
              targetTerm = parseTermExpr(resolvedStr);
              rejectMode = 'reject_review';
            }
          } else {
            const meta = readArtifactMeta(root, artId);
            if (meta.implements) {
              targetTerm = meta.implements;
              rejectMode = 'reject_review';
            } else if (meta.topics.size > 0) {
              rejectMode = 'flag_flaw';
            } else if (!meta.found) {
              throw new Error(
                `egg_verify(reject): artifact "${artId}" was not found in state.jsonl and no "target" was provided.`
              );
            } else {
              throw new Error(
                `egg_verify(reject): cannot auto-infer target for "${artId}" (no implements spec and not tagged as an Explore report). Pass "target" (e.g. "spec:<name>" or "explore:<topic>").`
              );
            }
          }

          const compactFeedback = spillFeedbackToDisk(root, {
            artId,
            rawText: args.feedback,
            fallbackText: 'needs revision',
            heading: 'Rejection',
            customReportPath: args.report_path,
          });

          if (rejectMode === 'flag_flaw') {
            ev = {
              event: 'FlagFlaw',
              art_id: artId,
              facet: '*',
              reason: compactFeedback,
            };
          } else {
            ev = {
              event: 'RejectReview',
              art_id: artId,
              target: targetTerm,
              feedback: compactFeedback,
            };
          }
        } else {
          throw new Error(`unknown verify action ${args.action}`);
        }
        await runEgg(root, ['append', JSON.stringify(ev)]);
        if (args.action === 'reject' && ev.event === 'FlagFlaw') {
          const interfaces = readJsonFile(interfacesPath(root), {});
          if (artId in interfaces) {
            delete interfaces[artId];
            writeJsonFile(interfacesPath(root), interfaces);
          }
          const harnesses = readJsonFile(harnessesPath(root), {});
          if (artId in harnesses && harnesses[artId]?.oracle_verified) {
            harnesses[artId] = { ...harnesses[artId], oracle_verified: false };
            writeJsonFile(harnessesPath(root), harnesses);
          }
        }
        if (args.action === 'pass_mech') {
          const meta = readArtifactMeta(root, artId);
          if (meta.hasIndependentCritic) {
            if (meta.spec) {
              pruneHandles(root, { type: 'proven', specs: [meta.spec], topics: [] });
            }
            const interfaces = readJsonFile(interfacesPath(root), {});
            if (interfaces[artId] && interfaces[artId].proven !== true) {
              interfaces[artId].proven = true;
              writeJsonFile(interfacesPath(root), interfaces);
            }
          }
        }
        return ok(await nextStepWithHandles(root));
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 7. Epistemic observations, commutation falsification, evidence, and flaws/taint
  pi.registerTool({
    name: 'egg_observe',
    label: 'Record Observation or Flaw',
    description:
      'Update epistemic memory: observe_ext (extensional output interval on a Term), assume_commute / drop_commute, record_evidence (supports/refutes a ScopedHyp), flag_flaw (facet taint), supersede (breaking or non-breaking revision), or retract (retract an artifact and clean sidecar entries).',
    parameters: {
      type: 'object',
      properties: {
        action: {
          type: 'string',
          enum: ['observe_ext', 'assume_commute', 'drop_commute', 'record_evidence', 'flag_flaw', 'supersede', 'retract'],
        },
        term: { type: 'string' },
        term_a: { type: 'string' },
        term_b: { type: 'string' },
        metric: { type: 'string' },
        lo: { type: 'number', description: 'Lower bound (or point metric value when hi is omitted) for eval_perf.' },
        hi: { type: 'number', description: 'Optional upper bound for eval_perf (defaults to lo for point metrics).' },
        ev_id: { type: 'string' },
        claim: { type: 'string' },
        scope: { type: 'string' },
        polarity: { type: 'string', enum: ['supports', 'refutes'] },
        tier: { type: 'number', description: '1=Exploratory, 2=Verified, 3=Replicated' },
        run_id: { type: 'string', description: 'Optional training/eval run ID for record_evidence lineage & effective_n tracking.' },
        seed: { type: 'string', description: 'Optional seed identifier for record_evidence lineage tracking.' },
        split_hash: { type: 'string', description: 'Optional dataset split hash for record_evidence lineage tracking.' },
        art_id: {
          type: 'string',
          description: 'Artifact ID (optional for flag_flaw / record_evidence when `term` is given, or for global record_evidence).',
        },
        old_art: { type: 'string' },
        new_art: { type: 'string' },
        old_art_id: { type: 'string', description: 'Alias for old_art (supersede).' },
        new_art_id: { type: 'string', description: 'Alias for new_art (supersede).' },
        breaking: { type: 'boolean' },
        facet: { type: 'string', description: 'Facet name or "*" (default "*").' },
        reason: { type: 'string', description: 'Flaw or retract reason (for flag_flaw, auto-spilled to .egg-memory/rejections/ if >120 chars).' },
        report_path: { type: 'string', description: 'Optional spill path for long (>120 char) flag_flaw reason.' },
      },
      required: ['action'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        let ev;
        const notes = [];
        switch (args.action) {
          case 'observe_ext': {
            let rawTerm = reqStr(args, 'term', 'observe_ext');
            if (rawTerm.startsWith('leaf:')) {
              const inner = stripSpecPrefix(rawTerm.slice('leaf:'.length), 'observe_ext.term');
              rawTerm = `spec:${inner}`;
            }
            let parsedTerm;
            try {
              parsedTerm = parseTermExpr(rawTerm);
            } catch (parseErr) {
              throw new Error(
                `observe_ext: invalid term "${args.term}" (${parseErr?.message ?? String(parseErr)}). Use "spec:<name>", "leaf:<name>", "compose(...)", or "and(...)".`
              );
            }
            const lo = Number(args.lo);
            const hi = args.hi === undefined || args.hi === null ? lo : Number(args.hi);
            if (!Number.isFinite(lo) || !Number.isFinite(hi)) {
              throw new Error('observe_ext: lo and hi must be finite numbers');
            }
            ev = {
              event: 'ObserveExtInterval',
              term: parsedTerm,
              metric: validateMetricName(args.metric, 'observe_ext'),
              lo,
              hi,
            };
            break;
          }
          case 'assume_commute':
            ev = { event: 'AssumeCommute', a: parseTermExpr(args.term_a), b: parseTermExpr(args.term_b) };
            break;
          case 'drop_commute':
            ev = { event: 'DropCommute', a: parseTermExpr(args.term_a), b: parseTermExpr(args.term_b) };
            break;
          case 'record_evidence': {
            const claim = reqStr(args, 'claim', 'record_evidence');
            const scope = args.scope || 'global';
            const explicitArtId =
              args.art_id !== undefined && args.art_id !== null && args.art_id !== ''
                ? validateArtId(args.art_id, 'record_evidence.art_id')
                : undefined;
            const hasTerm = typeof args.term === 'string' && args.term.trim().length > 0;
            const resolved = resolveTargetArtifact(root, {
              artId: explicitArtId,
              term: args.term,
              allowGlobalFallback: !hasTerm || scope === 'global',
              action: 'record_evidence',
            });
            if (resolved.autoResolved) {
              notes.push(`Bound evidence to artifact '${resolved.artId}'`);
            }
            const runId =
              typeof args.run_id === 'string' && args.run_id.trim() ? args.run_id.trim() : undefined;
            const seed =
              typeof args.seed === 'string' && args.seed.trim()
                ? args.seed.trim()
                : typeof args.seed === 'number' && Number.isFinite(args.seed)
                  ? String(args.seed)
                  : undefined;
            const splitHash =
              typeof args.split_hash === 'string' && args.split_hash.trim()
                ? args.split_hash.trim()
                : undefined;
            ev = {
              event: 'RecordEvidence',
              ev_id: args.ev_id || `ev_${Date.now()}`,
              hyp: { claim, scope },
              polarity: args.polarity === 'refutes' ? 'Refutes' : 'Supports',
              tier: Number(args.tier ?? 2),
              art_id: resolved.artId,
              facet: args.facet || '*',
              ...(runId ? { run_id: runId } : {}),
              ...(seed ? { seed } : {}),
              ...(splitHash ? { split_hash: splitHash } : {}),
            };
            break;
          }
          case 'flag_flaw': {
            const explicitArtId =
              args.art_id !== undefined && args.art_id !== null && args.art_id !== ''
                ? validateArtId(args.art_id, 'flag_flaw.art_id')
                : undefined;
            const resolved = resolveTargetArtifact(root, {
              artId: explicitArtId,
              term: args.term,
              allowGlobalFallback: false,
              action: 'flag_flaw',
            });
            if (resolved.autoResolved) {
              notes.push(`Resolved target artifact '${resolved.artId}'`);
            }
            const compactReason = spillFeedbackToDisk(root, {
              artId: resolved.artId,
              rawText: args.reason,
              fallbackText: 'flawed',
              heading: 'Flaw',
              customReportPath: args.report_path,
              suffixTag: '_flaw',
            });
            ev = {
              event: 'FlagFlaw',
              art_id: resolved.artId,
              facet: args.facet || '*',
              reason: compactReason,
            };
            break;
          }
          case 'supersede': {
            const oldArt =
              args.old_art !== undefined && args.old_art !== null
                ? validateArtId(args.old_art, 'supersede.old_art')
                : validateArtId(args.old_art_id, 'supersede.old_art_id');
            const newArt =
              args.new_art !== undefined && args.new_art !== null
                ? validateArtId(args.new_art, 'supersede.new_art')
                : validateArtId(args.new_art_id, 'supersede.new_art_id');
            ev = { event: 'SupersedeArtifact', old_art: oldArt, new_art: newArt, breaking: Boolean(args.breaking) };
            break;
          }
          case 'retract': {
            const artId = validateArtId(args.art_id, 'retract.art_id');
            ev = {
              event: 'RetractArtifact',
              art_id: artId,
              reason: (args.reason && args.reason.trim()) || 'retracted',
            };
            break;
          }
          default:
            throw new Error(`unknown observe action ${args.action}`);
        }
        await runEgg(root, ['append', JSON.stringify(ev)]);
        if (args.action === 'retract') {
          const artId = ev.art_id;
          const interfaces = readJsonFile(interfacesPath(root), {});
          if (artId in interfaces) {
            delete interfaces[artId];
            writeJsonFile(interfacesPath(root), interfaces);
          }
          const harnesses = readJsonFile(harnessesPath(root), {});
          if (artId in harnesses) {
            delete harnesses[artId];
            writeJsonFile(harnessesPath(root), harnesses);
          }
          const meta = readArtifactMeta(root, artId);
          const existingMap = readJsonFile(handlesPath(root), {});
          const activePlan =
            (typeof existingMap._active_plan === 'string' && existingMap._active_plan.trim()) ||
            readActivePlan(root);
          const restoredHandles = [];
          const specName = meta?.implements?.SpecAtom;
          if (typeof specName === 'string' && specName) {
            const definedSpecs = readDefinedSpecs(root);
            const sig = definedSpecs.get(specName);
            restoredHandles.push([
              `leaf:${specName}`,
              {
                goal: { RefineTerm: { SpecAtom: specName } },
                implements: `spec:${specName}`,
                spec: specName,
                ...(activePlan ? { plan_id: activePlan } : {}),
                ...(sig ? { dom: sig.dom, cod: sig.cod } : {}),
              },
            ]);
          }
          const topicsToRestore = new Set([...(meta?.topics || [])]);
          if (typeof meta?.topic === 'string' && meta.topic) {
            topicsToRestore.add(meta.topic);
          }
          for (const topic of topicsToRestore) {
            restoredHandles.push([
              `explore:${topic}`,
              {
                goal: { Explore: topic },
                topic,
                ...(activePlan ? { plan_id: activePlan } : {}),
              },
            ]);
          }
          if (restoredHandles.length > 0) {
            registerHandles(root, restoredHandles, { overwrite: false });
          }
        } else if (args.action === 'flag_flaw' && ev.facet === '*') {
          const artId = ev.art_id;
          const interfaces = readJsonFile(interfacesPath(root), {});
          if (artId in interfaces) {
            delete interfaces[artId];
            writeJsonFile(interfacesPath(root), interfaces);
          }
          const harnesses = readJsonFile(harnessesPath(root), {});
          if (artId in harnesses && harnesses[artId]?.oracle_verified) {
            harnesses[artId] = { ...harnesses[artId], oracle_verified: false };
            writeJsonFile(harnessesPath(root), harnesses);
          }
        } else if (args.action === 'supersede') {
          const oldArt = ev.old_art;
          const interfaces = readJsonFile(interfacesPath(root), {});
          if (oldArt in interfaces) {
            delete interfaces[oldArt];
            writeJsonFile(interfacesPath(root), interfaces);
          }
        }
        const snap = await nextStepWithHandles(root);
        return ok(notes.length ? `${notes.join('\n')}\n\n${snap}` : snap);
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 8. Worker Leases (accepts flat string target handles including `leaf:<name>` OR legacy goal object!)
  pi.registerTool({
    name: 'egg_lease',
    label: 'Lease or Release Worker Goal',
    description:
      'Claim or release a canonical e-class lease on a Goal for a subzero worker. Pass `target` using a short handle shown under "Lease Handles" (e.g. "leaf:<spec>", "explore:<topic>", "contender:<choice>:<approach>", "want_dep:<slot>"). Pass the same `worker_id` in `subagent({ meta: { worker_id, cap_on_fail: "true" } })` so `subzero:turn-settled` auto-releases the lease at 0 tokens.',
    parameters: {
      type: 'object',
      properties: {
        action: { type: 'string', enum: ['assign', 'release'] },
        worker_id: { type: 'string', description: 'Worker/lease ID matching subagent meta.worker_id.' },
        target: {
          type: 'string',
          description: 'Lease handle string (e.g. "leaf:mock_fleet", "explore:designs", "contender:best_arch:egraph", "refine:spec:foo"). Preferred over `goal`.',
        },
        goal: {
          type: 'object',
          description: 'Optional legacy goal descriptor object if not using `target`.',
        },
        resource_pool: {
          type: 'string',
          description: 'Optional bounded resource pool (e.g. "gpu:rtx3090", "gpu:0") to acquire atomically alongside assign; automatically released on ReleaseWorker.',
        },
        pool_capacity: {
          type: 'number',
          description: 'Positive integer capacity of resource_pool (default: 1).',
        },
      },
      required: ['action', 'worker_id'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const workerId = reqStr(args, 'worker_id', 'egg_lease');
        const persistedLeases = readJsonFile(leasesPath(root), {});
        if (args.action === 'assign') {
          const built = resolveLeaseGoal(root, args.target, args.goal);
          const resourcePool =
            typeof args.resource_pool === 'string' && args.resource_pool.trim()
              ? args.resource_pool.trim()
              : undefined;
          const assignEv = { event: 'AssignWorker', worker_id: workerId, goal: built };
          if (resourcePool) {
            const rawCap =
              args.pool_capacity === undefined || args.pool_capacity === null ? 1 : Number(args.pool_capacity);
            if (!Number.isFinite(rawCap) || !Number.isInteger(rawCap) || rawCap < 1) {
              throw new Error('egg_lease(assign): pool_capacity must be a positive integer >= 1');
            }
            const batch = [
              assignEv,
              {
                event: 'AcquireResource',
                worker_id: workerId,
                pool: resourcePool,
                capacity: Math.trunc(rawCap),
              },
            ];
            await runEgg(root, ['append-batch', JSON.stringify(batch)]);
          } else {
            await runEgg(root, ['append', JSON.stringify(assignEv)]);
          }
          persistedLeases[workerId] = built;
          writeJsonFile(leasesPath(root), persistedLeases);
        } else if (args.action === 'release') {
          await runEgg(root, [
            'append',
            JSON.stringify({ event: 'ReleaseWorker', worker_id: workerId }),
          ]);
          delete persistedLeases[workerId];
          writeJsonFile(leasesPath(root), persistedLeases);
        } else {
          throw new Error(`unknown lease action ${args.action}`);
        }
        return ok(await nextStepWithHandles(root));
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 9. Close / Complete lifecycle transitions
  pi.registerTool({
    name: 'egg_close',
    label: 'Close Choice / Explore / HTN / Branch',
    description:
      'Mark an Explore topic done (then have critic pass_critic on report_art to close Explore), close an OpenBestOf choice to select its winner, close an HTN node, or explicitly cap/uncap a branch using its lease handle (`target`).',
    parameters: {
      type: 'object',
      properties: {
        action: { type: 'string', enum: ['explore_done', 'close_choice', 'close_htn', 'cap_branch', 'uncap_branch'] },
        topic: { type: 'string' },
        report_art: { type: 'string' },
        choice: { type: 'string' },
        htn_id: { type: 'string' },
        target: { type: 'string', description: 'Lease handle string for cap_branch / uncap_branch.' },
      },
      required: ['action'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        let ev;
        if (args.action === 'explore_done') {
          ev = {
            event: 'RecordExploreDone',
            topic: reqStr(args, 'topic', 'explore_done'),
            report_art: reqStr(args, 'report_art', 'explore_done'),
          };
        } else if (args.action === 'close_choice') {
          ev = { event: 'CloseChoice', choice: reqStr(args, 'choice', 'close_choice') };
        } else if (args.action === 'close_htn') {
          ev = { event: 'CloseHtn', htn_id: reqStr(args, 'htn_id', 'close_htn') };
        } else if (args.action === 'cap_branch') {
          ev = { event: 'CapBranch', goal: resolveLeaseGoal(root, args.target, undefined) };
        } else if (args.action === 'uncap_branch') {
          ev = { event: 'UncapBranch', goal: resolveLeaseGoal(root, args.target, undefined) };
        } else {
          throw new Error(`unknown close action ${args.action}`);
        }
        await runEgg(root, ['append', JSON.stringify(ev)]);
        if (args.action === 'close_choice') {
          pruneHandles(root, { type: 'close_choice', choice: ev.choice });
        } else if (args.action === 'cap_branch') {
          pruneHandles(root, { type: 'cap_branch', target: args.target });
        } else if (args.action === 'uncap_branch') {
          pruneHandles(root, { type: 'uncap_branch', target: args.target });
        }
        return ok(await nextStepWithHandles(root));
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 10. Compact State / Context Compression Readout
  pi.registerTool({
    name: 'egg_next_step',
    label: 'Egglog Next Step',
    description:
      'Saturate the egg-mind e-graph and return a compact (~15-line) Galois-sound canonical snapshot of proven plans, unsolved frontier leaves & specs, lease handles, SLAs, orphans, and contradictions. Safe to call after /clear or in a fresh session.',
    parameters: { type: 'object', properties: {} },
    async execute(_id, _args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        if (!hasState(root)) {
          return ok('egg-mind is not initialized in this workspace — call egg_init first.');
        }
        return ok(await nextStepWithHandles(root));
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 11. Divide-and-Conquer Spec Decomposition (splits any coarse atomic spec into typed leaf stages!)
  pi.registerTool({
    name: 'egg_decompose',
    label: 'Decompose Spec into Leaf Stages',
    description:
      'Split any coarse atomic spec (`spec:<spec_name>`) into a typed pipeline (`compose`, default) or parallel conjunction (`and`) of small leaf specs, preserving dom/cod compatibility. Atomically defines leaf specs, emits DecomposeSpec, watches the decomposed spec, and registers per-leaf lease handles `leaf:<stage_name>` so workers can independently lease, implement, and verify each leaf.',
    parameters: {
      type: 'object',
      properties: {
        spec_name: {
          type: 'string',
          description: 'Existing atomic spec name to split (accepts "foo" or "spec:foo").',
        },
        combinator: {
          type: 'string',
          enum: ['compose', 'and'],
          description: 'Combinator joining the stages: "compose" (default typed pipeline) or "and" (parallel conjunction).',
        },
        shared_deps: {
          type: 'array',
          items: { type: 'string' },
          description: 'Optional existing already-defined shared spec names (e.g. ["mock_fleet"], strips optional "spec:") prepended to the pipeline/conjunction without re-defining so congruence closure fires across contenders.',
        },
        stages: {
          type: 'array',
          description: 'Required non-empty array of new leaf specs [{name, dom, cod, brief_chars?, files?, loc_estimate?}] to define and combine.',
          items: {
            type: 'object',
            properties: {
              name: { type: 'string' },
              dom: { type: 'string' },
              cod: { type: 'string' },
              brief_chars: { type: 'number', description: 'Optional worker brief length estimate (advisory threshold: 4000).' },
              files: { description: 'Optional file count (number) or list of file paths (advisory threshold: 4).' },
              loc_estimate: { type: 'number', description: 'Optional LOC estimate (advisory threshold: 400).' },
            },
            required: ['name', 'dom', 'cod'],
          },
        },
        watch_name: {
          type: 'string',
          description: 'Optional watch alias for the decomposed spec (defaults to `spec_name`).',
        },
      },
      required: ['spec_name', 'stages'],
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const specName = stripSpecPrefix(reqStr(args, 'spec_name', 'egg_decompose'), 'egg_decompose.spec_name');
        const watchName = (args.watch_name && args.watch_name.trim()) || specName;
        const definedSpecs = readDefinedSpecs(root);

        if (!definedSpecs.has(specName)) {
          throw new Error(
            `egg_decompose: spec "${specName}" is not defined in state.jsonl (define it first via egg_init, egg_plan, or egg_add_contender)`
          );
        }

        const built = validateAndBuildComposite({
          stages: args.stages,
          sharedDeps: args.shared_deps || [],
          combinator: args.combinator || 'compose',
          definedSpecs,
          ctxLabel: 'egg_decompose',
        });

        if (built.allNames.length < 2) {
          throw new Error(
            'egg_decompose: decomposition requires at least 2 combined specs (shared_deps + stages >= 2); cannot alias a spec 1-to-1'
          );
        }

        if (built.allNames.includes(specName)) {
          throw new Error(
            `egg_decompose: self-recursive decomposition — "${specName}" cannot appear in its own stages/shared_deps`
          );
        }

        const expected = definedSpecs.get(specName);
        if (expected.dom !== built.effectiveDom || expected.cod !== built.effectiveCod) {
          throw new Error(
            `egg_decompose: signature mismatch for "${specName}" — spec "${specName}" has signature "${expected.dom} -> ${expected.cod}", but your stages produce "${built.effectiveDom} -> ${built.effectiveCod}". Start stages[0].dom with "${expected.dom}" and end stages[last].cod with "${expected.cod}".`
          );
        }

        const batch = [
          ...built.stages.map((st) => ({
            event: 'DefineSpec',
            name: st.name,
            dom: parseTy(st.dom),
            cod: parseTy(st.cod),
          })),
          {
            event: 'DecomposeSpec',
            spec_name: specName,
            body: built.term,
          },
          {
            event: 'WatchTerm',
            name: watchName,
            term: { SpecAtom: specName },
          },
        ];
        await runEgg(root, ['append-batch', JSON.stringify(batch)]);

        const existingMap = readJsonFile(handlesPath(root), {});
        const activePlan = typeof existingMap._active_plan === 'string' ? existingMap._active_plan : undefined;
        let ownerChoice;
        for (const [k, v] of Object.entries(existingMap)) {
          if (k.startsWith('contender:') && v && (v.tag === specName || v.spec === specName || v.implements === `spec:${specName}`)) {
            ownerChoice = v.choice;
            break;
          }
        }

        registerHandles(
          root,
          built.stages.map((st) => [
            `leaf:${st.name}`,
            {
              goal: { RefineTerm: { SpecAtom: st.name } },
              implements: `spec:${st.name}`,
              spec: st.name,
              parent_spec: specName,
              ...(ownerChoice ? { choices: [ownerChoice] } : {}),
              ...(activePlan ? { plan_id: activePlan } : {}),
              dom: st.dom,
              cod: st.cod,
            },
          ]),
          { overwrite: true }
        );

        if (built.sharedDeps.length > 0) {
          registerHandles(
            root,
            built.sharedDeps.map((dep) => {
              const sig = definedSpecs.get(dep);
              return [
                `leaf:${dep}`,
                {
                  goal: { RefineTerm: { SpecAtom: dep } },
                  implements: `spec:${dep}`,
                  spec: dep,
                  shared: true,
                  ...(ownerChoice ? { choices: [ownerChoice] } : {}),
                  ...(activePlan ? { plan_id: activePlan } : {}),
                  ...(sig ? { dom: sig.dom, cod: sig.cod } : {}),
                },
              ];
            }),
            { overwrite: false }
          );
        }

        const advisory = buildSizeAdvisory(
          args.stages.map((st, idx) => ({
            label: `leaf:${built.stages[idx]?.name || st?.name || idx}`,
            brief_chars: st?.brief_chars,
            files: st?.files,
            loc_estimate: st?.loc_estimate,
          }))
        );

        const leafLines = [
          ...built.sharedDeps.map((dep) => {
            const sig = definedSpecs.get(dep);
            const tyStr = sig ? `\`${sig.dom} -> ${sig.cod}\`, ` : '';
            return `- \`leaf:${dep}\` (shared dep, ${tyStr}implements \`spec:${dep}\`)`;
          }),
          ...built.stages.map(
            (st) => `- \`leaf:${st.name}\` (\`${st.dom} -> ${st.cod}\`, implements \`spec:${st.name}\`)`
          ),
        ];
        const snap = await nextStepWithHandles(root);
        const note = [
          `Decomposed \`spec:${specName}\` = \`${built.dsl}\` (watched as \`${watchName}\`):`,
          ...leafLines,
          ...(advisory ? ['', advisory] : []),
          '',
          snap,
        ].join('\n');
        return ok(note);
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 12. Query Proven Interface Map (<= 4500 chars with per-entry budgeting)
  pi.registerTool({
    name: 'egg_interfaces',
    label: 'Query Proven Interfaces',
    description:
      'Return per-entry budgeted Proven Interface Map cards (<= 4500 chars) of verified exported files, symbols, and signatures registered via egg_submit({exports}). Matches by spec_name, implements spec, or art_id prefix.',
    parameters: {
      type: 'object',
      properties: {
        spec: {
          type: 'string',
          description: 'Optional spec name or art_id prefix filter (accepts "foo", "spec:foo", or "leaf:foo").',
        },
        include_unproven: {
          type: 'boolean',
          description: 'Include unproven draft interfaces alongside proven ones (default: false).',
        },
        max_chars: {
          type: 'number',
          description: 'Optional total character budget (default: 4500).',
        },
      },
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        const rawMax = Number(args?.max_chars);
        const maxChars = Number.isFinite(rawMax) && rawMax >= 200 ? Math.min(12000, Math.floor(rawMax)) : 4500;
        return ok(
          formatInterfacesSection(root, {
            spec: args?.spec,
            includeUnproven: Boolean(args?.include_unproven),
            maxChars,
          })
        );
      } catch (err) {
        return fail(err);
      }
    },
  });

  // 13. Read-only structured memory inspector (eliminates scraping .egg-memory/ via bash/python)
  pi.registerTool({
    name: 'egg_inspect',
    label: 'Inspect Egglog Memory',
    description:
      'Read-only structured inspection of .egg-memory/state.jsonl, rejections/*.md, and harnesses.json: rejections with spilled feedback, SLA & eval_perf ledger, active flaws, evidence + harness oracle status, and artifact registry. Prefer this over reading .egg-memory/ via bash or python.',
    parameters: {
      type: 'object',
      properties: {
        section: {
          type: 'string',
          enum: ['all', 'rejections', 'slas', 'flaws', 'evidence', 'artifacts'],
          description: 'Section to inspect (default: "all").',
        },
        art_id: {
          type: 'string',
          description: 'Optional artifact ID filter.',
        },
        spec: {
          type: 'string',
          description: 'Optional spec name filter (accepts "foo", "spec:foo", or "leaf:foo").',
        },
        max_chars: {
          type: 'number',
          description: 'Optional integer character budget (default: 3500, clamped 400..12000).',
        },
      },
    },
    async execute(_id, args, _signal, _update, ctx) {
      try {
        const root = resolveRoot(ctx, cwd);
        return ok(
          formatInspectReport(root, {
            section: args?.section,
            artId: args?.art_id,
            spec: args?.spec,
            maxChars: args?.max_chars,
          })
        );
      } catch (err) {
        return fail(err);
      }
    },
  });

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
