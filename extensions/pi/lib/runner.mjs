/**
 * lib/runner.mjs — `egg_mind` binary resolution, process execution, lease target resolver,
 * non-starving snapshot & handle formatters, Proven Interface Map renderer, and post-compaction state card.
 */

import { execFile } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { buildGoal, parseTermExpr } from './dsl.mjs';
import {
  findContenderHandleKey,
  handlePriority,
  hasState,
  normalizeSpecFilter,
  readEventLines,
  readJsonFile,
  sidecarPathReadOnly,
  statePath,
} from './state.mjs';

const execFileAsync = promisify(execFile);
export const EXT_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const PKG_ROOT = path.resolve(EXT_DIR, '..', '..');

/**
 * Resolve the native `egg_mind` binary in priority order:
 *   1. `process.env.EGG_MIND_BIN`
 *   2. `<PKG_ROOT>/bin/egg_mind-<platform>-<arch>` (pi-package postinstall binary)
 *   3. `<EXT_DIR>/bin/egg_mind`
 *   4. `<PKG_ROOT>/target/release/egg_mind`
 *   5. `<PKG_ROOT>/target/debug/egg_mind`
 */
export function resolveEggBin() {
  if (process.env.EGG_MIND_BIN && process.env.EGG_MIND_BIN.trim()) {
    return process.env.EGG_MIND_BIN.trim();
  }
  const exe = process.platform === 'win32' ? '.exe' : '';
  const platformBin = `egg_mind-${process.platform}-${process.arch}${exe}`;
  const candidates = [
    path.join(PKG_ROOT, 'bin', platformBin),
    path.join(EXT_DIR, 'bin', `egg_mind${exe}`),
    path.join(PKG_ROOT, 'target', 'release', `egg_mind${exe}`),
    path.join(PKG_ROOT, 'target', 'debug', `egg_mind${exe}`),
  ];
  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate;
  }
  return candidates[2];
}

export async function runEgg(root, args, { timeoutMs = 60_000 } = {}) {
  const bin = resolveEggBin();
  if (!existsSync(bin)) {
    throw new Error(
      `egg_mind binary not found at ${bin}. Run \`npm run build:bin\` inside ${PKG_ROOT} (requires Rust/cargo), or set EGG_MIND_BIN=/path/to/egg_mind.`
    );
  }
  try {
    const { stdout, stderr } = await execFileAsync(bin, [statePath(root), ...args], {
      cwd: root,
      maxBuffer: 4 * 1024 * 1024,
      timeout: timeoutMs,
    });
    return (stdout || stderr || 'ok').trim();
  } catch (err) {
    if (err.killed && err.signal === 'SIGTERM') {
      throw new Error(`egg_mind timed out after ${timeoutMs}ms (${args.join(' ')})`);
    }
    const detail = (err.stderr || err.stdout || err.message || String(err)).trim();
    throw new Error(detail);
  }
}

export async function runNextStep(root, stepBudget) {
  if (Number.isFinite(stepBudget) && stepBudget > 0) {
    try {
      return await runEgg(root, ['next-step', String(Math.floor(stepBudget))]);
    } catch (err) {
      const msg = String(err?.message || '');
      // Only fall back to bare `next-step` for legacy binaries that reject the numeric budget arg —
      // never retry blindly on timeouts, OOM kills, or engine errors.
      if (/usage|unknown|unexpected|too many arguments|invalid.*arg/i.test(msg)) {
        return await runEgg(root, ['next-step']);
      }
      throw err;
    }
  }
  return await runEgg(root, ['next-step']);
}

export function extractFrontierLeaves(snap) {
  const open = new Set();
  if (typeof snap !== 'string' || !snap) return open;
  const line = snap.split('\n').find((l) => /^- leaves\s*:/.test(l));
  if (!line) return open;
  for (const match of line.matchAll(/"([^"]+)"/g)) {
    const raw = match[1].trim();
    if (!raw) continue;
    open.add(raw.startsWith('spec:') ? raw.slice('spec:'.length) : raw);
  }
  return open;
}

export function formatHandlesSection(root, maxChars = Infinity, { frontierLeaves } = {}) {
  const map = readJsonFile(sidecarPathReadOnly(root, 'handles.json'), {});
  const activePlan = typeof map._active_plan === 'string' && map._active_plan.trim()
    ? map._active_plan.trim()
    : undefined;
  const openLeaves = frontierLeaves instanceof Set ? frontierLeaves : new Set();
  const entries = Object.entries(map)
    .filter(([k, v]) => {
      if (k.startsWith('_') || !v || typeof v !== 'object') return false;
      if (v.capped === true || v.closed === true) return false;
      if (activePlan && v.plan_id && v.plan_id !== activePlan) return false;
      return true;
    })
    .map(([k, v], idx) => {
      let prio = handlePriority(k);
      if (k.startsWith('leaf:') && openLeaves.size > 0) {
        const specName = typeof v.spec === 'string' && v.spec ? v.spec : k.slice('leaf:'.length);
        if (openLeaves.has(specName)) {
          prio = -1;
        }
      }
      return { k, v, idx, prio };
    })
    .sort((a, b) => a.prio - b.prio || a.idx - b.idx);
  if (entries.length === 0) return '';
  const maxShow = 12;
  const header = '## Lease Handles (for egg_lease target)';
  if (header.length > maxChars) return '';
  const lines = [header];
  let curLen = header.length;
  let shown = 0;

  for (const { k: handle, v: info } of entries.slice(0, maxShow)) {
    let line;
    if (info.staged === true) {
      const parts = ['integrate/cap only — lease `leaf:*` to build'];
      if (info.implements) parts.push(`implements: \`${info.implements}\``);
      if (info.dom && info.cod) parts.push(`type: \`${info.dom} -> ${info.cod}\``);
      line = `- \`${handle}\` (${parts.join(', ')})`;
    } else {
      const extra = [];
      if (info.implements) extra.push(`implements: \`${info.implements}\``);
      if (info.dom && info.cod) extra.push(`type: \`${info.dom} -> ${info.cod}\``);
      if (info.slot) extra.push(`slot: \`${info.slot}\``);
      line = `- \`${handle}\`${extra.length ? ' (' + extra.join(', ') + ')' : ''}`;
    }
    const remainingAfter = entries.length - (shown + 1);
    const moreReserve = remainingAfter > 0 ? `\n- (+${remainingAfter} more handles)`.length : 0;
    if (curLen + 1 + line.length + moreReserve > maxChars) {
      break;
    }
    lines.push(line);
    curLen += 1 + line.length;
    shown++;
  }
  const omitted = entries.length - shown;
  if (omitted > 0) {
    const moreLine = `- (+${omitted} more handles)`;
    if (curLen + 1 + moreLine.length <= maxChars) {
      lines.push(moreLine);
    }
  }
  return shown === 0 && omitted === entries.length && lines.length === 1 ? '' : lines.join('\n');
}

export async function nextStepWithHandles(root, maxChars = 1500) {
  const fullHandlesProbe = formatHandlesSection(root);
  if (!fullHandlesProbe) {
    const snap = await runNextStep(root, maxChars);
    if (snap.length <= maxChars) return snap;
    return snap.slice(0, Math.max(1, maxChars - 14)) + '\n…(truncated)';
  }
  const reservedHandlesBudget = Math.min(380, Math.floor(maxChars * 0.3));
  const minHandlesNeed = Math.min(fullHandlesProbe.length, reservedHandlesBudget);
  const stepBudget = Math.max(400, maxChars - minHandlesNeed - 2);
  let snap = await runNextStep(root, stepBudget);
  if (snap.length > stepBudget) {
    snap = snap.slice(0, Math.max(1, stepBudget - 14)) + '\n…(truncated)';
  }
  const remForHandles = maxChars - snap.length - 2;
  if (remForHandles <= 0) return snap.slice(0, maxChars);
  const frontierLeaves = extractFrontierLeaves(snap);
  const handlesStr = formatHandlesSection(root, remForHandles, { frontierLeaves });
  return handlesStr ? `${snap}\n\n${handlesStr}` : snap;
}

function formatInterfaceRow(r, entryBudget) {
  const status = r.proven ? 'proven' : 'draft';
  const prefix = `- **${r.spec_name}** (\`${r.art_id}\`, ${status}): `;
  const budget = Math.max(prefix.length + 16, entryBudget);

  // Tier 1: full paths + [symbols] + signatures
  const tier1 = r.entries
    .map((e) => {
      const syms = e.symbols?.length ? e.symbols.join(', ') : '*';
      const sig = e.signature ? ` — \`${e.signature}\`` : '';
      return `\`${e.file}\`: [${syms}]${sig}`;
    })
    .join('; ');
  if (prefix.length + tier1.length <= budget) {
    return prefix + tier1;
  }

  // Tier 2: trim verbose signatures first, keep file paths + [symbols]
  const tier2 = r.entries
    .map((e) => {
      const syms = e.symbols?.length ? e.symbols.join(', ') : '*';
      return `\`${e.file}\`: [${syms}]`;
    })
    .join('; ');
  if (prefix.length + tier2.length <= budget) {
    return prefix + tier2;
  }

  // Tier 3: prioritize file basenames + [exports], appending `…` inside the entry rather than dropping it
  const avail = Math.max(12, budget - prefix.length);
  const parts = [];
  let curLen = 0;
  let trimmed = false;
  for (let i = 0; i < r.entries.length; i++) {
    const e = r.entries[i];
    const base = path.basename(e.file || '');
    const syms = e.symbols?.length ? e.symbols.join(', ') : '*';
    const part = `\`${base}\`: [${syms}]`;
    const sep = parts.length > 0 ? '; ' : '';
    const needEllipsis = i < r.entries.length - 1 ? 1 : 0;
    if (curLen + sep.length + part.length + needEllipsis <= avail) {
      parts.push(part);
      curLen += sep.length + part.length;
    } else {
      if (parts.length === 0) {
        const room = Math.max(8, avail - 1);
        parts.push(part.slice(0, room).trimEnd() + '…');
        return prefix + parts[0];
      }
      trimmed = true;
      break;
    }
  }
  const body = parts.join('; ');
  if (trimmed) {
    return (prefix + body).slice(0, budget - 1).trimEnd() + '…';
  }
  return prefix + body;
}

export function formatInterfacesSection(
  root,
  { spec, includeUnproven = false, maxChars = 4500, maxEntryChars = 400, compact = false } = {}
) {
  const map = readJsonFile(sidecarPathReadOnly(root, 'interfaces.json'), {});
  const specFilter = normalizeSpecFilter(spec);
  const strippedFilter = specFilter ? specFilter.replace(/_r\d+(?:_\d+)?$/, '') : undefined;

  const matchesSpec = (item) => {
    if (!specFilter) return true;
    const itemSpec = normalizeSpecFilter(item.spec_name);
    const itemImpl = normalizeSpecFilter(item.implements);
    const artId = typeof item.art_id === 'string' ? item.art_id : '';
    const check = (f) =>
      Boolean(f) &&
      (itemSpec === f || itemImpl === f || artId === f || artId.startsWith(f));
    if (check(specFilter)) return true;
    if (strippedFilter && strippedFilter !== specFilter && check(strippedFilter)) return true;
    return false;
  };

  const candidates = Object.values(map).filter((item) => {
    if (!item || typeof item !== 'object') return false;
    if (!matchesSpec(item)) return false;
    return Array.isArray(item.entries) && item.entries.length > 0;
  });

  let draftFallback = false;
  let rows = candidates.filter((item) => includeUnproven || item.proven === true);
  if (rows.length === 0 && !compact && specFilter && !includeUnproven) {
    const draftRows = candidates.filter((item) => item.proven !== true);
    if (draftRows.length > 0) {
      rows = draftRows;
      draftFallback = true;
    }
  }

  if (rows.length === 0) {
    if (compact) return '';
    return specFilter
      ? `No ${includeUnproven ? '' : 'proven '}interfaces matching spec "${specFilter}".`
      : `No ${includeUnproven ? '' : 'proven '}interfaces registered.`;
  }
  if (compact) {
    const parts = [];
    let cur = 'Proven Interfaces: '.length;
    for (const r of rows) {
      const entryStr = r.entries
        .map((e) => `${path.basename(e.file || '')}${e.symbols?.length ? `(${e.symbols.join(',')})` : ''}`)
        .join(', ');
      const chunk = `${r.spec_name} [${r.art_id}]: ${entryStr}`;
      const sep = parts.length > 0 ? '; ' : '';
      if (cur + sep.length + chunk.length > maxChars - 4) {
        if (parts.length === 0) parts.push(chunk.slice(0, Math.max(10, maxChars - cur - 1)) + '…');
        else parts.push('…');
        break;
      }
      parts.push(chunk);
      cur += sep.length + chunk.length;
    }
    return `Proven Interfaces: ${parts.join('; ')}`;
  }

  const header = draftFallback
    ? `## Proven Interface Map (spec: ${specFilter} — draft fallback: no proven interface yet)`
    : `## Proven Interface Map${specFilter ? ` (spec: ${specFilter})` : ''}`;
  const lines = [header];
  let curLen = header.length;
  let shown = 0;

  for (let i = 0; i < rows.length; i++) {
    const remainingRowsAfter = rows.length - (i + 1);
    const moreReserve = remainingRowsAfter > 0 ? `\n…(+${remainingRowsAfter} more)`.length : 0;
    const avail = maxChars - curLen - 1 - moreReserve;
    if (shown > 0 && avail < 80) {
      const omitted = rows.length - shown;
      const moreLine = `…(+${omitted} more)`;
      if (curLen + 1 + moreLine.length <= maxChars) lines.push(moreLine);
      break;
    }
    const entryBudget =
      shown === 0
        ? Math.max(80, Math.min(maxEntryChars, maxChars - curLen - 1))
        : Math.min(maxEntryChars, avail);
    const line = formatInterfaceRow(rows[i], entryBudget);
    if (shown > 0 && curLen + 1 + line.length + moreReserve > maxChars) {
      const omitted = rows.length - shown;
      const moreLine = `…(+${omitted} more)`;
      if (curLen + 1 + moreLine.length <= maxChars) lines.push(moreLine);
      break;
    }
    lines.push(line);
    curLen += 1 + line.length;
    shown++;
  }
  const out = lines.join('\n');
  return out.length <= maxChars ? out : out.slice(0, Math.max(1, maxChars - 1)) + '…';
}

export const formatInterfacesCard = formatInterfacesSection;

const SLA_NEG_INF = -1e8;
const SLA_POS_INF = 1e8;

export function formatSlaBound(minLo, maxHi) {
  const hasLo = Number.isFinite(minLo) && minLo > SLA_NEG_INF;
  const hasHi = Number.isFinite(maxHi) && maxHi < SLA_POS_INF;
  if (hasLo && hasHi) {
    return minLo === maxHi ? `== ${minLo}` : `[${minLo}, ${maxHi}]`;
  }
  if (hasLo) return `>= ${minLo}`;
  if (hasHi) return `<= ${maxHi}`;
  return 'unbounded';
}

function checkSlaPass(lo, hi, bound) {
  if (!bound) return null;
  const hasLo = Number.isFinite(bound.min_lo) && bound.min_lo > SLA_NEG_INF;
  const hasHi = Number.isFinite(bound.max_hi) && bound.max_hi < SLA_POS_INF;
  if (hasLo && lo < bound.min_lo) return false;
  if (hasHi && hi > bound.max_hi) return false;
  return true;
}

function extractSpillFromText(root, text, fallbackArtId) {
  let reportPath = null;
  if (typeof text === 'string') {
    const m = text.match(/\[([^\]]+\.(?:md|txt))\]\s*$/i);
    if (m) reportPath = m[1].trim();
  }
  if (!reportPath && fallbackArtId) {
    const safeId = fallbackArtId.replace(/[^A-Za-z0-9_.-]/g, '_');
    const candidate = `.egg-memory/rejections/${safeId}.md`;
    if (existsSync(path.join(root, candidate))) {
      reportPath = candidate;
    }
  }
  if (!reportPath) return { reportPath: null, content: null };
  const absPath = path.isAbsolute(reportPath) ? reportPath : path.join(root, reportPath);
  if (!existsSync(absPath)) return { reportPath, content: null };
  try {
    const raw = readFileSync(absPath, 'utf8').trim();
    const cleaned = raw.replace(/^#\s*(?:Rejection|Flaw):[^\n]*\n+/i, '').trim();
    return { reportPath, content: cleaned || raw };
  } catch {
    return { reportPath, content: null };
  }
}

function termToDisplay(term) {
  if (!term || typeof term !== 'object') return '-';
  if (typeof term.SpecAtom === 'string') return `spec:${term.SpecAtom}`;
  if (Array.isArray(term.Compose)) return `compose(${termToDisplay(term.Compose[0])}, ${termToDisplay(term.Compose[1])})`;
  if (Array.isArray(term.And)) return `and(${termToDisplay(term.And[0])}, ${termToDisplay(term.And[1])})`;
  return JSON.stringify(term);
}

function fmtNum(n) {
  if (!Number.isFinite(n)) return String(n);
  return String(Number(n.toFixed(6)));
}

function collectResolveHyps(goal, out) {
  if (!goal || typeof goal !== 'object') return;
  if (goal.ResolveHyp && goal.ResolveHyp.hyp && typeof goal.ResolveHyp.hyp.claim === 'string') {
    const claim = goal.ResolveHyp.hyp.claim;
    const scope = typeof goal.ResolveHyp.hyp.scope === 'string' && goal.ResolveHyp.hyp.scope
      ? goal.ResolveHyp.hyp.scope
      : 'global';
    const minTier = Number.isFinite(Number(goal.ResolveHyp.min_tier)) ? Math.trunc(Number(goal.ResolveHyp.min_tier)) : 2;
    const key = `${claim}@${scope}`;
    const existing = out.get(key);
    if (!existing || minTier > existing.min_tier) {
      out.set(key, { claim, scope, min_tier: minTier });
    }
    return;
  }
  for (const field of ['Then', 'And', 'Or', 'Fallback']) {
    if (Array.isArray(goal[field])) {
      for (const child of goal[field]) collectResolveHyps(child, out);
    }
  }
}

function summarizeReplicateEnvelope(metric, obs) {
  const vals = obs.map((o) => o.value).filter((v) => Number.isFinite(v));
  const min = vals.length > 0 ? Math.min(...vals) : NaN;
  const max = vals.length > 0 ? Math.max(...vals) : NaN;
  const spread = vals.length > 0 ? max - min : NaN;
  const seedKeys = new Set(obs.map((o) => o.replicate_key).filter(Boolean));
  const seeds = seedKeys.size || obs.length;
  const runKeys = new Set(
    obs.map((o, idx) => (o.run_id ? `run:${o.run_id}` : `rep:${o.replicate_key || idx}`))
  );
  const effectiveN = runKeys.size;
  return {
    metric,
    min,
    max,
    spread,
    seeds,
    rawObs: obs.length,
    effectiveN,
  };
}

function formatReplicateEnvelope(env, slaBound) {
  const verdict = checkSlaPass(env.min, env.max, slaBound);
  const tag = verdict === true ? ' PASS' : verdict === false ? ' FAIL' : '';
  const pseudoFlag =
    env.rawObs > env.effectiveN
      ? ` [pseudo-replication: ${env.rawObs} obs > ${env.effectiveN} runs]`
      : '';
  return `${env.metric}=[${fmtNum(env.min)}..${fmtNum(env.max)}] (seeds=${env.seeds}, spread=${fmtNum(env.spread)}, effective_n = ${env.effectiveN} runs${pseudoFlag})${tag}`;
}

function truncateBlock(text, maxChars) {
  if (text.length <= maxChars) return text;
  if (maxChars <= 16) return text.slice(0, Math.max(1, maxChars - 1)) + '…';
  return text.slice(0, maxChars - 14).trimEnd() + '\n…(truncated)';
}

/**
 * Read-only structured inspection of `.egg-memory/state.jsonl`, `.egg-memory/rejections/*.md`,
 * and `.egg-memory/harnesses.json`.
 */
export function formatInspectReport(
  root,
  { section = 'all', artId, spec, maxChars = 3500 } = {}
) {
  if (!hasState(root)) {
    return 'egg-mind not initialized in this workspace — call egg_init first.';
  }
  const validSections = new Set(['all', 'rejections', 'slas', 'flaws', 'evidence', 'artifacts']);
  const sec = typeof section === 'string' && section.trim() ? section.trim().toLowerCase() : 'all';
  if (!validSections.has(sec)) {
    throw new Error(
      `egg_inspect: invalid section "${section}" (expected all|rejections|slas|flaws|evidence|artifacts)`
    );
  }
  const rawMax = Number(maxChars);
  const budget = Math.max(400, Math.min(12000, Number.isFinite(rawMax) ? Math.floor(rawMax) : 3500));
  const artFilter = typeof artId === 'string' && artId.trim() ? artId.trim() : undefined;
  const specFilter = normalizeSpecFilter(spec);

  const events = readEventLines(root);
  const harnesses = readJsonFile(sidecarPathReadOnly(root, 'harnesses.json'), {});

  const artifacts = new Map();
  const artifactOrder = [];
  const supersedesByNew = new Map();
  const slas = new Map();
  const metricDecls = new Map();
  const evalPerfByArt = new Map();
  const replicateEvalsByArt = new Map();
  const rejections = [];
  const flaws = [];
  const evidence = [];
  const adjudications = new Map();
  const resolveHyps = new Map();

  for (const ev of events) {
    if (ev.event === 'RegisterArtifact' && typeof ev.record?.id === 'string') {
      const id = ev.record.id;
      const specAtom =
        ev.record.implements && typeof ev.record.implements.SpecAtom === 'string'
          ? ev.record.implements.SpecAtom
          : undefined;
      const rec = {
        id,
        author: ev.record.author || 'unknown',
        contentSha: ev.record.content_sha || '',
        implementsSpec: specAtom,
        implementsStr: termToDisplay(ev.record.implements),
        uses: Array.isArray(ev.record.uses) ? ev.record.uses : [],
        retracted: false,
        retractReason: '',
        supersededBy: [],
        supersedes: [],
        hasMech: false,
        mechActors: new Set(),
        criticActors: new Set(),
        topics: new Set(),
      };
      artifacts.set(id, rec);
      artifactOrder.push(rec);
    } else if (ev.event === 'RetractArtifact' && typeof ev.art_id === 'string') {
      const a = artifacts.get(ev.art_id);
      if (a) {
        a.retracted = true;
        a.retractReason = ev.reason || '';
      }
    } else if (ev.event === 'SupersedeArtifact' && typeof ev.old_art === 'string') {
      const a = artifacts.get(ev.old_art);
      if (a && typeof ev.new_art === 'string') a.supersededBy.push(ev.new_art);
      if (typeof ev.new_art === 'string') {
        if (!supersedesByNew.has(ev.new_art)) supersedesByNew.set(ev.new_art, []);
        supersedesByNew.get(ev.new_art).push(ev.old_art);
      }
    } else if (ev.event === 'RecordCheckPass' && typeof ev.art_id === 'string') {
      const a = artifacts.get(ev.art_id);
      if (a) {
        if (ev.kind === 'Mech') {
          a.hasMech = true;
          if (typeof ev.actor === 'string') a.mechActors.add(ev.actor);
        } else if (ev.kind === 'Critic' && typeof ev.actor === 'string') {
          a.criticActors.add(ev.actor);
        }
      }
    } else if (
      (ev.event === 'TagExploreArtifact' && typeof ev.art_id === 'string') ||
      (ev.event === 'RecordExploreDone' && typeof ev.report_art === 'string')
    ) {
      const targetId = ev.event === 'TagExploreArtifact' ? ev.art_id : ev.report_art;
      const a = artifacts.get(targetId);
      if (a && typeof ev.topic === 'string') a.topics.add(ev.topic);
    } else if (ev.event === 'SetSla' && typeof ev.metric === 'string') {
      slas.set(ev.metric, { min_lo: Number(ev.min_lo), max_hi: Number(ev.max_hi) });
    } else if (ev.event === 'DeclareMetric' && typeof ev.metric === 'string') {
      metricDecls.set(ev.metric, {
        metric: ev.metric,
        role: typeof ev.role === 'string' && ev.role ? ev.role : 'Gold',
        noise_floor: Number.isFinite(Number(ev.noise_floor)) ? Number(ev.noise_floor) : 0,
        min_sweep_points: Number.isFinite(Number(ev.min_sweep_points)) ? Math.trunc(Number(ev.min_sweep_points)) : 0,
      });
    } else if (ev.event === 'RecordEvalPerf' && typeof ev.art_id === 'string') {
      if (!evalPerfByArt.has(ev.art_id)) evalPerfByArt.set(ev.art_id, new Map());
      evalPerfByArt.get(ev.art_id).set(ev.metric, {
        metric: ev.metric,
        lo: Number(ev.lo),
        hi: Number(ev.hi),
        actor: ev.actor || 'critic',
      });
    } else if (ev.event === 'RecordReplicateEval' && typeof ev.art_id === 'string' && typeof ev.metric === 'string') {
      if (!replicateEvalsByArt.has(ev.art_id)) replicateEvalsByArt.set(ev.art_id, new Map());
      const metricMap = replicateEvalsByArt.get(ev.art_id);
      if (!metricMap.has(ev.metric)) metricMap.set(ev.metric, []);
      metricMap.get(ev.metric).push({
        value: Number(ev.value),
        replicate_key: typeof ev.replicate_key === 'string' ? ev.replicate_key : '',
        run_id: typeof ev.run_id === 'string' && ev.run_id.trim() ? ev.run_id.trim() : undefined,
        actor: ev.actor || 'critic',
      });
    } else if (ev.event === 'RejectReview' && typeof ev.art_id === 'string') {
      const targetSpec =
        ev.target && typeof ev.target.SpecAtom === 'string' ? ev.target.SpecAtom : undefined;
      rejections.push({
        art_id: ev.art_id,
        targetSpec,
        targetStr: termToDisplay(ev.target),
        feedback: String(ev.feedback || ''),
      });
    } else if (ev.event === 'FlagFlaw' && typeof ev.art_id === 'string') {
      flaws.push({
        art_id: ev.art_id,
        facet: ev.facet || '*',
        reason: String(ev.reason || ''),
      });
    } else if (ev.event === 'RecordEvidence') {
      evidence.push({
        ev_id: ev.ev_id || '',
        claim: ev.hyp?.claim || '',
        scope: ev.hyp?.scope || 'global',
        polarity: ev.polarity || 'Supports',
        tier: ev.tier ?? 2,
        art_id: ev.art_id || '',
        facet: ev.facet || '*',
        run_id: typeof ev.run_id === 'string' && ev.run_id.trim() ? ev.run_id.trim() : undefined,
        seed: typeof ev.seed === 'string' && ev.seed.trim() ? ev.seed.trim() : undefined,
        split_hash: typeof ev.split_hash === 'string' && ev.split_hash.trim() ? ev.split_hash.trim() : undefined,
      });
    } else if (ev.event === 'RecordAdjudication' && ev.hyp?.claim) {
      const key = `${ev.hyp.claim}@${ev.hyp.scope || 'global'}`;
      adjudications.set(key, ev.outcome || 'Supports');
    } else if ((ev.event === 'AddRefinement' || ev.event === 'AddCandidate') && ev.subgoal) {
      collectResolveHyps(ev.subgoal, resolveHyps);
    }
  }

  const matchesFilter = (itemArtId, itemSpec) => {
    if (artFilter && itemArtId !== artFilter) return false;
    if (specFilter) {
      const art = itemArtId ? artifacts.get(itemArtId) : undefined;
      const specHit = itemSpec === specFilter || art?.implementsSpec === specFilter;
      const artPrefixHit = typeof itemArtId === 'string' && itemArtId.startsWith(specFilter);
      if (!specHit && !artPrefixHit) return false;
    }
    return true;
  };

  // Render individual sections
  const renderRejections = (secBudget) => {
    const filtered = rejections.filter((r) => matchesFilter(r.art_id, r.targetSpec));
    if (filtered.length === 0) return sec === 'rejections' ? '## Rejections\n(none)' : '';
    const perItemCap = Math.max(200, Math.floor((secBudget - 30) / filtered.length));
    const lines = [`## Rejections (${filtered.length})`];
    for (const r of filtered) {
      const spill = extractSpillFromText(root, r.feedback, r.art_id);
      const body = spill.content || r.feedback;
      const pathTag = spill.reportPath ? ` [${spill.reportPath}]` : '';
      const entryPrefix = `- **${r.art_id}** (${r.targetStr})${pathTag}: `;
      const maxBody = Math.max(80, perItemCap - entryPrefix.length);
      const trimmedBody =
        body.length <= maxBody ? body : body.slice(0, maxBody - 1).trimEnd() + '…';
      lines.push(entryPrefix + trimmedBody);
    }
    return truncateBlock(lines.join('\n'), secBudget);
  };

  const renderSlas = (secBudget) => {
    const slaEntries = [...slas.entries()];
    const declEntries = [...metricDecls.values()];
    const perfRows = [];
    for (const [id, metricMap] of evalPerfByArt.entries()) {
      if (!matchesFilter(id, undefined)) continue;
      perfRows.push([id, [...metricMap.values()]]);
    }
    const replicateRows = [];
    for (const [id, metricMap] of replicateEvalsByArt.entries()) {
      if (!matchesFilter(id, undefined)) continue;
      const envelopes = [];
      for (const [metric, obs] of metricMap.entries()) {
        envelopes.push(summarizeReplicateEnvelope(metric, obs));
      }
      if (envelopes.length > 0) replicateRows.push([id, envelopes]);
    }
    if (
      slaEntries.length === 0 &&
      declEntries.length === 0 &&
      perfRows.length === 0 &&
      replicateRows.length === 0
    ) {
      return sec === 'slas' ? '## SLAs & Eval Perf\n(none)' : '';
    }
    const lines = ['## SLAs & Eval Perf'];
    if (declEntries.length > 0) {
      const rolesStr = declEntries
        .map((d) => {
          const bits = [d.role];
          if (d.noise_floor > 0) bits.push(`noise_floor=${fmtNum(d.noise_floor)}`);
          if (d.min_sweep_points > 0) bits.push(`min_sweep_points=${d.min_sweep_points}`);
          return `${d.metric} (${bits.join(', ')})`;
        })
        .join(', ');
      lines.push(`- Metric Roles: ${rolesStr}`);
    }
    if (slaEntries.length > 0) {
      const boundsStr = slaEntries
        .map(([m, b]) => `\`${m}\` ${formatSlaBound(b.min_lo, b.max_hi)}`)
        .join(', ');
      lines.push(`- Targets: ${boundsStr}`);
    }
    for (const [id, metrics] of perfRows) {
      const parts = metrics.map((m) => {
        const valStr = m.lo === m.hi ? String(m.lo) : `[${m.lo}, ${m.hi}]`;
        const verdict = checkSlaPass(m.lo, m.hi, slas.get(m.metric));
        const tag = verdict === true ? ' PASS' : verdict === false ? ' FAIL' : '';
        return `${m.metric}=${valStr}${tag}`;
      });
      lines.push(`- \`${id}\`: ${parts.join(', ')}`);
    }
    for (const [id, envelopes] of replicateRows) {
      const parts = envelopes.map((env) => formatReplicateEnvelope(env, slas.get(env.metric)));
      lines.push(`- Replicates \`${id}\`: ${parts.join('; ')}`);
    }
    return truncateBlock(lines.join('\n'), secBudget);
  };

  const renderFlaws = (secBudget) => {
    const filtered = flaws.filter((f) => matchesFilter(f.art_id, undefined));
    if (filtered.length === 0) return sec === 'flaws' ? '## Active Flaws\n(none)' : '';
    const perItemCap = Math.max(160, Math.floor((secBudget - 30) / filtered.length));
    const lines = [`## Active Flaws (${filtered.length})`];
    for (const f of filtered) {
      const spill = extractSpillFromText(root, f.reason, undefined);
      const body = spill.content || f.reason;
      const pathTag = spill.reportPath ? ` [${spill.reportPath}]` : '';
      const entryPrefix = `- **${f.art_id}** (facet \`${f.facet}\`)${pathTag}: `;
      const maxBody = Math.max(60, perItemCap - entryPrefix.length);
      const trimmedBody =
        body.length <= maxBody ? body : body.slice(0, maxBody - 1).trimEnd() + '…';
      lines.push(entryPrefix + trimmedBody);
    }
    return truncateBlock(lines.join('\n'), secBudget);
  };

  const renderEvidence = (secBudget) => {
    const filteredEv = evidence.filter((e) => matchesFilter(e.art_id, undefined));
    const harnessRows = Object.values(harnesses).filter(
      (h) => h && typeof h === 'object' && typeof h.id === 'string' && matchesFilter(h.id, undefined)
    );
    const resolveHypRows = !artFilter && !specFilter ? [...resolveHyps.values()] : [];
    if (filteredEv.length === 0 && harnessRows.length === 0 && resolveHypRows.length === 0) {
      return sec === 'evidence' ? '## Evidence & Harnesses\n(none)' : '';
    }
    const lines = [`## Evidence & Harnesses (${filteredEv.length} evidence, ${harnessRows.length} harnesses)`];
    for (const h of harnessRows) {
      const ov = h.oracle_verified === true ? 'oracle_verified=true' : 'oracle_verified=false';
      const evNote = h.oracle_evidence ? ` — ${h.oracle_evidence}` : '';
      lines.push(`- Harness \`${h.id}\` (${ov})${evNote}`);
    }
    for (const rh of resolveHypRows) {
      const key = `${rh.claim}@${rh.scope}`;
      let maxSup = 0;
      let maxRef = 0;
      for (const e of evidence) {
        if (e.claim !== rh.claim || e.scope !== rh.scope) continue;
        const art = e.art_id ? artifacts.get(e.art_id) : undefined;
        if (art?.retracted) continue;
        const t = Number(e.tier || 0);
        if (e.polarity === 'Refutes') maxRef = Math.max(maxRef, t);
        else maxSup = Math.max(maxSup, t);
      }
      const adj = adjudications.get(key);
      let verdict;
      if (adj) {
        verdict = `ADJUDICATED: ${String(adj).toUpperCase()}`;
      } else if (maxSup >= rh.min_tier && maxRef >= rh.min_tier) {
        verdict = `CONTESTED (supports T${maxSup}, refutes T${maxRef})`;
      } else if (maxSup >= rh.min_tier) {
        verdict = `RESOLVED: SUPPORTED (T${maxSup} >= T${rh.min_tier})`;
      } else if (maxRef >= rh.min_tier) {
        verdict = `RESOLVED: REFUTED (T${maxRef} >= T${rh.min_tier})`;
      } else {
        verdict = `OPEN (supports T${maxSup}, refutes T${maxRef}, needs T${rh.min_tier})`;
      }
      lines.push(`- ResolveHyp \`${rh.claim}\` (${rh.scope}, min_tier=T${rh.min_tier}): ${verdict}`);
    }
    const hasAnyRunId = filteredEv.some((e) => Boolean(e.run_id));
    if (hasAnyRunId) {
      const distinctRunKeys = new Set(
        filteredEv.map((e, idx) => (e.run_id ? `run:${e.run_id}` : `ev:${e.ev_id || idx}`))
      );
      const distinctRuns = distinctRunKeys.size;
      const sharedNote =
        filteredEv.length > distinctRuns
          ? ` (${filteredEv.length} entries; shared run_id detected)`
          : ` (${filteredEv.length} entries)`;
      lines.push(`- Lineage: effective_n = ${distinctRuns} distinct runs${sharedNote}`);
    }
    for (const e of filteredEv) {
      const linBits = [];
      if (e.run_id) linBits.push(`run_id=${e.run_id}`);
      if (e.seed) linBits.push(`seed=${e.seed}`);
      if (e.split_hash) linBits.push(`split_hash=${e.split_hash}`);
      const linStr = linBits.length ? ` {${linBits.join(', ')}}` : '';
      lines.push(
        `- [${e.polarity} T${e.tier}] \`${e.art_id}\` (${e.scope}): ${e.claim}${linStr}`
      );
    }
    return truncateBlock(lines.join('\n'), secBudget);
  };

  for (const [newId, olds] of supersedesByNew.entries()) {
    const a = artifacts.get(newId);
    if (a) a.supersedes.push(...olds);
  }

  const formatSingleArtifactLineage = (a) => {
    const lines = [`## Artifact Lineage (${a.id})`];
    const shaBit = a.contentSha ? `, sha=${a.contentSha}` : '';
    lines.push(`- Registered: implements \`${a.implementsStr}\`, author=${a.author}${shaBit}`);
    if (a.uses.length > 0) {
      const useStr = a.uses
        .map((u) => (Array.isArray(u) ? `${u[0]}${u[1] && u[1] !== '*' ? `:${u[1]}` : ''}` : String(u)))
        .join(', ');
      lines.push(`- Uses: ${useStr}`);
    }
    const checks = [];
    if (a.hasMech) {
      const mActors = [...a.mechActors];
      checks.push(mActors.length ? `mech(${mActors.join(',')})` : 'mech');
    }
    if (a.criticActors.size > 0) {
      checks.push(`critic(${[...a.criticActors].join(',')})`);
    }
    lines.push(`- Checks: [${checks.length ? checks.join(', ') : 'none'}]`);
    const perfMap = evalPerfByArt.get(a.id);
    if (perfMap && perfMap.size > 0) {
      const perfStr = [...perfMap.values()]
        .map((m) => {
          const valStr = m.lo === m.hi ? String(m.lo) : `[${m.lo}, ${m.hi}]`;
          const verdict = checkSlaPass(m.lo, m.hi, slas.get(m.metric));
          const tag = verdict === true ? ' PASS' : verdict === false ? ' FAIL' : '';
          return `${m.metric}=${valStr}${tag}`;
        })
        .join(', ');
      lines.push(`- Eval Perf: ${perfStr}`);
    }
    const repMap = replicateEvalsByArt.get(a.id);
    if (repMap && repMap.size > 0) {
      const repStr = [...repMap.entries()]
        .map(([metric, obs]) => formatReplicateEnvelope(summarizeReplicateEnvelope(metric, obs), slas.get(metric)))
        .join('; ');
      lines.push(`- Replicates: ${repStr}`);
    }
    const artFlaws = flaws.filter((f) => f.art_id === a.id);
    if (artFlaws.length > 0) {
      const flawStr = artFlaws
        .map((f) => {
          const spill = extractSpillFromText(root, f.reason, undefined);
          const text = spill.content || f.reason;
          return `facet=${f.facet}: ${text.slice(0, 80)}${text.length > 80 ? '…' : ''}`;
        })
        .join('; ');
      lines.push(`- Flaws (${artFlaws.length}): ${flawStr}`);
    }
    const artRejects = rejections.filter((r) => r.art_id === a.id);
    if (artRejects.length > 0) {
      const rejStr = artRejects
        .map((r) => {
          const spill = extractSpillFromText(root, r.feedback, r.art_id);
          const text = spill.content || r.feedback;
          return `${text.slice(0, 80)}${text.length > 80 ? '…' : ''}`;
        })
        .join('; ');
      lines.push(`- Rejections (${artRejects.length}): ${rejStr}`);
    }
    const supBits = [];
    if (a.supersedes.length > 0) supBits.push(`supersedes=${a.supersedes.join(',')}`);
    if (a.supersededBy.length > 0) supBits.push(`superseded_by=${a.supersededBy.join(',')}`);
    if (supBits.length > 0) {
      lines.push(`- Revision: ${supBits.join(', ')}`);
    }
    if (a.retracted) {
      lines.push(`- Retracted: yes${a.retractReason ? ` (${a.retractReason})` : ''}`);
    }
    return lines.join('\n');
  };

  const renderLineage = (secBudget) => {
    if (!artFilter) return '';
    const a = artifacts.get(artFilter);
    if (!a) return '';
    return truncateBlock(formatSingleArtifactLineage(a), secBudget);
  };

  const renderArtifacts = (secBudget) => {
    const filtered = artifactOrder.filter((a) => matchesFilter(a.id, a.implementsSpec));
    if (filtered.length === 0) return sec === 'artifacts' ? '## Artifacts\n(none)' : '';
    const lines = [`## Artifacts (${filtered.length})`];
    for (const a of filtered) {
      const flags = [];
      let hasIndepCritic = false;
      for (const actor of a.criticActors) {
        if (!a.author || actor !== a.author) {
          hasIndepCritic = true;
          break;
        }
      }
      if (a.hasMech && hasIndepCritic) flags.push('proven');
      else {
        if (a.hasMech) flags.push('mech');
        if (hasIndepCritic) flags.push('critic');
      }
      if (a.topics.size > 0) flags.push(`explore:${[...a.topics].join(',')}`);
      if (harnesses[a.id]) {
        flags.push(harnesses[a.id].oracle_verified ? 'harness:oracle_ok' : 'harness:unverified');
      }
      if (a.retracted) flags.push('RETRACTED');
      if (a.supersededBy.length > 0) flags.push(`superseded->${a.supersededBy.join(',')}`);
      if (a.supersedes.length > 0) flags.push(`supersedes<-${a.supersedes.join(',')}`);
      const flagStr = flags.length ? ` [${flags.join(', ')}]` : '';
      lines.push(`- \`${a.id}\` (${a.implementsStr}, by ${a.author})${flagStr}`);
    }
    if (sec === 'artifacts' && (artFilter || specFilter)) {
      const lineageBlocks = filtered.map((a) => formatSingleArtifactLineage(a));
      return truncateBlock([lines.join('\n'), ...lineageBlocks].join('\n\n'), secBudget);
    }
    return truncateBlock(lines.join('\n'), secBudget);
  };

  if (sec !== 'all') {
    const renderers = {
      rejections: renderRejections,
      slas: renderSlas,
      flaws: renderFlaws,
      evidence: renderEvidence,
      artifacts: renderArtifacts,
    };
    return renderers[sec](budget);
  }

  const filterBits = [];
  if (artFilter) filterBits.push(`art_id=${artFilter}`);
  if (specFilter) filterBits.push(`spec=${specFilter}`);
  const title = `# egg-mind Inspect${filterBits.length ? ` (${filterBits.join(', ')})` : ''}`;

  const order = [
    ...(artFilter ? [['lineage', renderLineage]] : []),
    ['rejections', renderRejections],
    ['slas', renderSlas],
    ['flaws', renderFlaws],
    ['evidence', renderEvidence],
    ['artifacts', renderArtifacts],
  ];

  // Probe full blocks first to see which sections have content
  const probes = order
    .map(([name, fn]) => ({ name, fn, full: fn(budget) }))
    .filter((p) => p.full.length > 0);

  if (probes.length === 0) {
    return `${title}\n(no matching entries)`;
  }

  const totalFull = title.length + probes.reduce((acc, p) => acc + 2 + p.full.length, 0);
  if (totalFull <= budget) {
    return [title, ...probes.map((p) => p.full)].join('\n\n');
  }

  // Allocate budget fairly across non-empty sections so short sections keep full content and long ones share remainder
  const availForSections = Math.max(200, budget - title.length - 2 * probes.length);
  const allocations = new Map();
  let remainingBudget = availForSections;
  const remainingProbes = [...probes];
  while (remainingProbes.length > 0) {
    const share = Math.max(120, Math.floor(remainingBudget / remainingProbes.length));
    let progressed = false;
    for (let i = remainingProbes.length - 1; i >= 0; i--) {
      if (remainingProbes[i].full.length <= share) {
        allocations.set(remainingProbes[i].name, remainingProbes[i].full.length);
        remainingBudget -= remainingProbes[i].full.length;
        remainingProbes.splice(i, 1);
        progressed = true;
      }
    }
    if (!progressed) {
      const eqShare = Math.max(120, Math.floor(remainingBudget / remainingProbes.length));
      for (const p of remainingProbes) {
        allocations.set(p.name, eqShare);
      }
      break;
    }
  }

  const rendered = probes.map((p) => p.fn(allocations.get(p.name) || 200));
  return truncateBlock([title, ...rendered].join('\n\n'), budget);
}

export async function readGitSummary(root) {
  try {
    const [branchRes, shaRes] = await Promise.all([
      execFileAsync('git', ['rev-parse', '--abbrev-ref', 'HEAD'], { cwd: root, timeout: 1000 }),
      execFileAsync('git', ['rev-parse', '--short', 'HEAD'], { cwd: root, timeout: 1000 }),
    ]);
    const branch = (branchRes.stdout || '').trim() || 'unknown';
    const sha = (shaRes.stdout || '').trim() || 'unknown';
    return `${branch}@${sha}`;
  } catch {
    return 'unknown';
  }
}

export async function buildCompactionStateCard(root, reason = 'compact') {
  const [gitInfo, snap] = await Promise.all([
    readGitSummary(root),
    nextStepWithHandles(root, 850),
  ]);
  const header = `[Egg Memory State Card | reason=${reason} | git=${gitInfo}]`;
  const ifaceSlice = formatInterfacesSection(root, { maxChars: 200, compact: true });
  const toolsHint =
    'Tools: egg_inspect | egg_interfaces | egg_submit({id,implements,files?,exports?,kind?}) | egg_verify({action,art_id,oracle_verified?}) | egg_close({action,choice|target})';
  const guardrail =
    'Guardrail: Stay in coordinator role — delegate coding/debugging to workers on open leaf:* handles; avoid solo-editing implementation files.';

  const parts = [header, snap];
  if (ifaceSlice) parts.push(ifaceSlice);
  parts.push(toolsHint, guardrail);
  let card = parts.join('\n');
  if (card.length <= 1500) return card;

  const fixedLen = header.length + (ifaceSlice ? ifaceSlice.length + 1 : 0) + toolsHint.length + guardrail.length + 3;
  const maxSnapLen = Math.max(120, 1500 - fixedLen);
  const trimmedSnap = snap.length > maxSnapLen ? snap.slice(0, maxSnapLen - 14) + '\n…(truncated)' : snap;
  const rebuilt = [header, trimmedSnap, ...(ifaceSlice ? [ifaceSlice] : []), toolsHint, guardrail].join('\n');
  return rebuilt.length <= 1500 ? rebuilt : rebuilt.slice(0, 1486) + '\n…(truncated)';
}

export const buildPostCompactCard = buildCompactionStateCard;

/** Resolve a flat lease handle string (or legacy goal object) into a UnifiedGoal JSON object. */
export function resolveLeaseGoal(root, target, legacyGoal) {
  if (typeof target === 'string' && target.trim()) {
    const key = target.trim();
    const map = readJsonFile(sidecarPathReadOnly(root, 'handles.json'), {});
    // Direct handle lookup (intentionally resolves closed contenders too so cap_branch/uncap_branch work post-close_choice!)
    if (map[key]?.goal) return map[key].goal;

    // Contender alias lookup (`refine:spec:<name>`, `spec:<name>`, or bare contender spec name -> contender's exact RequireTerm goal)
    const contenderKey = findContenderHandleKey(map, key);
    if (contenderKey && map[contenderKey]?.goal) {
      return map[contenderKey].goal;
    }

    // Fallback: scan AddCandidate events in state.jsonl for contender goals if handles.json is missing/stale
    const events = readEventLines(root);
    let candSpec = null;
    if (key.startsWith('contender:')) {
      const parts = key.split(':');
      if (parts.length >= 3) {
        const ch = parts[1];
        const app = parts.slice(2).join(':');
        for (let i = events.length - 1; i >= 0; i--) {
          const ev = events[i];
          if (ev.event === 'AddCandidate' && ev.choice === ch && ev.approach_id === app && ev.subgoal) {
            return ev.subgoal;
          }
        }
      }
    } else if (key.startsWith('refine:')) {
      const inner = key.slice('refine:'.length).trim();
      candSpec = inner.startsWith('spec:') ? inner.slice('spec:'.length).trim() : inner;
    } else if (key.startsWith('spec:')) {
      candSpec = key.slice('spec:'.length).trim();
    } else if (!key.includes(':') && !key.includes('(')) {
      candSpec = key;
    }
    if (candSpec) {
      for (let i = events.length - 1; i >= 0; i--) {
        const ev = events[i];
        if (
          ev.event === 'AddCandidate' &&
          ev.subgoal &&
          (ev.target_tag === candSpec ||
            ev.subgoal?.RequireTerm?.term?.SpecAtom === candSpec ||
            ev.subgoal?.RequireTerm?.tag === candSpec)
        ) {
          return ev.subgoal;
        }
      }
    }

    const firstColon = key.indexOf(':');
    if (firstColon > 0) {
      const prefix = key.slice(0, firstColon);
      const rest = key.slice(firstColon + 1);
      if (prefix === 'leaf' && rest) {
        const specName = rest.startsWith('spec:') ? rest.slice('spec:'.length) : rest;
        if (specName) return { RefineTerm: { SpecAtom: specName } };
      }
      if (prefix === 'explore' && rest) return { Explore: rest };
      if (prefix === 'hyp' && rest) return { ResolveHyp: { hyp: { claim: rest, scope: 'global' }, min_tier: 2 } };
      if (prefix === 'htn' && rest) return { HtnTask: rest };
      if (prefix === 'refine' && rest) return { RefineTerm: parseTermExpr(rest) };
      if (prefix === 'want_dep' && rest) {
        const sep = rest.indexOf(':');
        if (sep > 0) {
          const slot = rest.slice(0, sep);
          const termStr = rest.slice(sep + 1);
          return { WantDepTerm: { term: parseTermExpr(termStr), slot } };
        }
      }
    }
    const known = Object.keys(map).filter((k) => !k.startsWith('_'));
    const hint = known.length ? ` Known handles: ${known.join(', ')}` : '';
    throw new Error(
      `unknown lease target "${key}". Use a registered handle (e.g. "leaf:<spec>", "explore:<topic>", "contender:<choice>:<approach>", "refine:spec:<name>").${hint}`
    );
  }
  if (legacyGoal && typeof legacyGoal === 'object') {
    return buildGoal(legacyGoal);
  }
  throw new Error('egg_lease(assign) requires "target" (string handle) or "goal" (goal object)');
}

export function ok(text) {
  return { content: [{ type: 'text', text }], details: {} };
}

export function fail(err) {
  return {
    content: [{ type: 'text', text: `egg-memory error: ${err?.message ?? String(err)}` }],
    details: {},
    isError: true,
  };
}
