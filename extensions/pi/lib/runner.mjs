/**
 * lib/runner.mjs — `egg_mind` binary resolution, process execution, lease target resolver,
 * non-starving snapshot & handle formatters, Proven Interface Map renderer, and post-compaction state card.
 */

import { execFile } from 'node:child_process';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { buildGoal, parseTermExpr, stripSpecPrefix } from './dsl.mjs';
import {
  handlePriority,
  handlesPath,
  interfacesPath,
  readJsonFile,
  statePath,
} from './state.mjs';

const execFileAsync = promisify(execFile);
const EXT_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/**
 * Resolve the native `egg_mind` binary in priority order:
 *   1. `process.env.EGG_MIND_BIN`
 *   2. `<EXT_DIR>/bin/egg_mind`
 *   3. `<EXT_DIR>/../../target/release/egg_mind`
 *   4. `<EXT_DIR>/../../target/debug/egg_mind`
 */
export function resolveEggBin() {
  if (process.env.EGG_MIND_BIN && process.env.EGG_MIND_BIN.trim()) {
    return process.env.EGG_MIND_BIN.trim();
  }
  const candidates = [
    path.join(EXT_DIR, 'bin', 'egg_mind'),
    path.resolve(EXT_DIR, '..', '..', 'target', 'release', 'egg_mind'),
    path.resolve(EXT_DIR, '..', '..', 'target', 'debug', 'egg_mind'),
  ];
  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate;
  }
  return candidates[1];
}

export async function runEgg(root, args) {
  const bin = resolveEggBin();
  if (!existsSync(bin)) {
    throw new Error(
      `egg_mind binary not found at ${bin}. Set EGG_MIND_BIN or run \`cargo build --release\` in the egg-mind repository.`
    );
  }
  try {
    const { stdout, stderr } = await execFileAsync(bin, [statePath(root), ...args], {
      cwd: root,
      maxBuffer: 4 * 1024 * 1024,
    });
    return (stdout || stderr || 'ok').trim();
  } catch (err) {
    const detail = (err.stderr || err.stdout || err.message || String(err)).trim();
    throw new Error(detail);
  }
}

export async function runNextStep(root, stepBudget) {
  if (Number.isFinite(stepBudget) && stepBudget > 0) {
    try {
      return await runEgg(root, ['next-step', String(Math.floor(stepBudget))]);
    } catch {
      return await runEgg(root, ['next-step']);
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
  const map = readJsonFile(handlesPath(root), {});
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

export function formatInterfacesSection(root, { spec, includeUnproven = false, maxChars = 1500, compact = false } = {}) {
  const map = readJsonFile(interfacesPath(root), {});
  const specFilter = spec && String(spec).trim() ? stripSpecPrefix(String(spec), 'egg_interfaces.spec') : undefined;
  const rows = Object.values(map).filter((item) => {
    if (!item || typeof item !== 'object') return false;
    if (!includeUnproven && item.proven !== true) return false;
    if (specFilter && item.spec_name !== specFilter) return false;
    return Array.isArray(item.entries) && item.entries.length > 0;
  });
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
        .map((e) => `${e.file}${e.symbols?.length ? `(${e.symbols.join(',')})` : ''}`)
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

  const header = `## Proven Interface Map${specFilter ? ` (spec: ${specFilter})` : ''}`;
  const lines = [header];
  let curLen = header.length;
  for (const r of rows) {
    const status = r.proven ? 'proven' : 'draft';
    const detail = r.entries
      .map((e) => {
        const syms = e.symbols?.length ? e.symbols.join(', ') : '*';
        const sig = e.signature ? ` — \`${e.signature}\`` : '';
        return `\`${e.file}\`: [${syms}]${sig}`;
      })
      .join('; ');
    const line = `- **${r.spec_name}** (\`${r.art_id}\`, ${status}): ${detail}`;
    if (curLen + 1 + line.length > maxChars - 16) {
      lines.push('…(truncated)');
      break;
    }
    lines.push(line);
    curLen += 1 + line.length;
  }
  const out = lines.join('\n');
  return out.length <= maxChars ? out : out.slice(0, maxChars - 14) + '\n…(truncated)';
}

export const formatInterfacesCard = formatInterfacesSection;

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
    'Tools: egg_submit({id,implements,dom,cod,topic?,exports?,kind?}) | egg_verify({action,art_id,oracle_verified?,report_path?}) | egg_close({action,choice|target})';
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
    const map = readJsonFile(handlesPath(root), {});
    if (map[key]?.goal) return map[key].goal;

    const firstColon = key.indexOf(':');
    if (firstColon > 0) {
      const prefix = key.slice(0, firstColon);
      const rest = key.slice(firstColon + 1);
      if (prefix === 'leaf' && rest) {
        const specName = rest.startsWith('spec:') ? rest.slice('spec:'.length) : rest;
        if (specName) return { RefineTerm: { SpecAtom: specName } };
      }
      if (prefix === 'explore' && rest) return { Explore: rest };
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
