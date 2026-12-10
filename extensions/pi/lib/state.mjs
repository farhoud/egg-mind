/**
 * lib/state.mjs — Workspace root resolution, `.egg-memory/` sidecar I/O,
 * JSONL event-log readers, active-cycle handle lifecycle, and trusted child identity.
 */

import { existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { normalizeTy } from './dsl.mjs';

export function resolveRoot(ctx, fallbackCwd) {
  return process.env.SUBZERO_PROJECT_ROOT || ctx?.cwd || fallbackCwd;
}

export function memoryDir(root) {
  const dir = path.join(root, '.egg-memory');
  if (!existsSync(dir)) mkdirSync(dir, { recursive: true });
  return dir;
}

export function statePath(root) {
  return path.join(memoryDir(root), 'state.jsonl');
}

export function handlesPath(root) {
  return path.join(memoryDir(root), 'handles.json');
}

export function leasesPath(root) {
  return path.join(memoryDir(root), 'leases.json');
}

export function failuresPath(root) {
  return path.join(memoryDir(root), 'failures.json');
}

export function harnessesPath(root) {
  return path.join(memoryDir(root), 'harnesses.json');
}

export function interfacesPath(root) {
  return path.join(memoryDir(root), 'interfaces.json');
}

export function sidecarPathReadOnly(root, filename) {
  return path.join(root, '.egg-memory', filename);
}

export function hasState(root) {
  return existsSync(path.join(root, '.egg-memory', 'state.jsonl'));
}

export function readJsonFile(p, fallback) {
  try {
    if (!existsSync(p)) return fallback;
    return JSON.parse(readFileSync(p, 'utf8'));
  } catch {
    return fallback;
  }
}

export function writeJsonFile(p, data) {
  writeFileSync(p, JSON.stringify(data, null, 2) + '\n', 'utf8');
}

export function clearSidecars(root) {
  for (const p of [
    handlesPath(root),
    leasesPath(root),
    failuresPath(root),
    harnessesPath(root),
    interfacesPath(root),
  ]) {
    if (existsSync(p)) {
      try { unlinkSync(p); } catch { /* ignore */ }
    }
  }
}

export function readEventLines(root) {
  const p = sidecarPathReadOnly(root, 'state.jsonl');
  if (!existsSync(p)) return [];
  let content;
  try {
    content = readFileSync(p, 'utf8');
  } catch {
    return [];
  }
  const events = [];
  for (const line of content.split('\n')) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    try {
      const parsed = JSON.parse(trimmed);
      const ev = parsed?.event === 'V4' ? parsed.inner : parsed;
      if (ev && typeof ev === 'object') events.push(ev);
    } catch {
      /* skip malformed line */
    }
  }
  return events;
}

export function readRootIdea(root) {
  try {
    const p = sidecarPathReadOnly(root, 'state.jsonl');
    if (!existsSync(p)) return undefined;
    const first = readFileSync(p, 'utf8').split('\n')[0];
    if (!first) return undefined;
    const parsed = JSON.parse(first);
    if (parsed?.event === 'Init') return parsed.root_idea;
    if (parsed?.event === 'V4' && parsed?.inner?.event === 'Init') return parsed.inner.root_idea;
    return undefined;
  } catch {
    return undefined;
  }
}

export function readDefinedSpecs(root) {
  const specs = new Map();
  for (const ev of readEventLines(root)) {
    if (ev.event === 'DefineSpec' && typeof ev.name === 'string') {
      specs.set(ev.name, {
        dom: normalizeTy(ev.dom),
        cod: normalizeTy(ev.cod),
      });
    }
  }
  return specs;
}

export function readActiveSlas(root) {
  const slas = new Map();
  for (const ev of readEventLines(root)) {
    if (ev.event === 'SetSla' && typeof ev.metric === 'string') {
      slas.set(ev.metric, { min_lo: ev.min_lo, max_hi: ev.max_hi });
    }
  }
  return slas;
}

export function readActivePlan(root) {
  const map = readJsonFile(handlesPath(root), {});
  if (typeof map._active_plan === 'string' && map._active_plan.trim()) {
    return map._active_plan.trim();
  }
  let active;
  for (const ev of readEventLines(root)) {
    if (ev.event === 'AddRefinement' && typeof ev.plan_id === 'string') {
      active = ev.plan_id;
    } else if (ev.event === 'SupersedePlan' && typeof ev.new_plan_id === 'string') {
      active = ev.new_plan_id;
    }
  }
  return active;
}

export function readSupersededPlans(root) {
  const superseded = new Set();
  for (const ev of readEventLines(root)) {
    if (ev.event === 'SupersedePlan' && typeof ev.old_plan_id === 'string') {
      superseded.add(ev.old_plan_id);
    }
  }
  return superseded;
}

export function readRetractedArtifacts(root) {
  const retracted = new Set();
  for (const ev of readEventLines(root)) {
    if (ev.event === 'RetractArtifact' && typeof ev.art_id === 'string') {
      retracted.add(ev.art_id);
    }
  }
  return retracted;
}

export function readInterfaces(root) {
  return readJsonFile(sidecarPathReadOnly(root, 'interfaces.json'), {});
}

export function normalizeSpecFilter(raw) {
  if (typeof raw !== 'string') return undefined;
  let s = raw.trim();
  if (!s) return undefined;
  if (s.startsWith('leaf:')) s = s.slice('leaf:'.length).trim();
  if (s.startsWith('spec:')) s = s.slice('spec:'.length).trim();
  return s || undefined;
}

/**
 * Resolve an artifact ID for `egg_observe` (`flag_flaw`, `record_evidence`) when `art_id` is omitted.
 * - If `artId` is provided, returns it directly (`autoResolved: false`).
 * - If `term` is provided (e.g. `spec:mock_fleet`, `leaf:mock_fleet`, or bare `mock_fleet`), resolves to the
 *   latest non-retracted/non-superseded (preferring proven) artifact implementing that spec.
 * - If `allowGlobalFallback` is true (e.g. `record_evidence` with `scope === 'global'` or neither `art_id`
 *   nor `term`), resolves to the latest non-retracted artifact (or `ci_harness` if present).
 */
export function resolveTargetArtifact(root, { artId, term, allowGlobalFallback = false, action = 'egg_observe' } = {}) {
  if (typeof artId === 'string' && artId.trim()) {
    return { artId: artId.trim(), autoResolved: false };
  }
  const events = readEventLines(root);
  const interfaces = readInterfaces(root);
  const byId = new Map();
  const order = [];
  for (const ev of events) {
    if (ev.event === 'RegisterArtifact' && typeof ev.record?.id === 'string') {
      const id = ev.record.id;
      const entry = {
        id,
        author: ev.record.author,
        implementsSpec:
          ev.record.implements && typeof ev.record.implements.SpecAtom === 'string'
            ? ev.record.implements.SpecAtom
            : undefined,
        retracted: false,
        superseded: false,
        hasMech: false,
        criticActors: new Set(),
        idx: order.length,
      };
      byId.set(id, entry);
      order.push(entry);
    } else if (ev.event === 'RetractArtifact' && typeof ev.art_id === 'string') {
      const a = byId.get(ev.art_id);
      if (a) a.retracted = true;
    } else if (ev.event === 'SupersedeArtifact' && typeof ev.old_art === 'string') {
      const a = byId.get(ev.old_art);
      if (a) a.superseded = true;
    } else if (ev.event === 'RecordCheckPass' && typeof ev.art_id === 'string') {
      const a = byId.get(ev.art_id);
      if (a) {
        if (ev.kind === 'Mech') a.hasMech = true;
        else if (ev.kind === 'Critic' && typeof ev.actor === 'string') a.criticActors.add(ev.actor);
      }
    }
  }
  const isProven = (a) => {
    if (!a.hasMech) return false;
    for (const actor of a.criticActors) {
      if (!a.author || actor !== a.author) return true;
    }
    return false;
  };

  const specName = normalizeSpecFilter(term);
  if (specName) {
    const matches = order.filter((a) => {
      if (a.implementsSpec === specName) return true;
      const iface = interfaces[a.id];
      if (!iface || typeof iface !== 'object') return false;
      const iSpec = normalizeSpecFilter(iface.spec_name);
      const iImpl = normalizeSpecFilter(iface.implements);
      return iSpec === specName || iImpl === specName;
    });
    const active = matches.filter((a) => !a.retracted && !a.superseded);
    const pool = active.length > 0 ? active : matches.filter((a) => !a.retracted);
    if (pool.length === 0) {
      throw new Error(
        `${action}: no non-retracted artifact found implementing "${specName}". Pass "art_id" explicitly or submit an artifact first.`
      );
    }
    const provenPool = pool.filter(isProven);
    const chosenPool = provenPool.length > 0 ? provenPool : pool;
    const chosen = chosenPool[chosenPool.length - 1];
    return { artId: chosen.id, autoResolved: true };
  }

  if (allowGlobalFallback) {
    const active = order.filter((a) => !a.retracted && !a.superseded);
    const pool = active.length > 0 ? active : order.filter((a) => !a.retracted);
    if (pool.length === 0) {
      throw new Error(
        `${action}: no registered non-retracted artifact exists to bind evidence — at least one artifact must exist (call egg_init or egg_submit first).`
      );
    }
    const chosen = pool[pool.length - 1];
    return { artId: chosen.id, autoResolved: true };
  }

  throw new Error(`${action}: missing required "art_id" (or pass "term" like "spec:<name>" to auto-resolve).`);
}

export function findContenderHandleKey(map, rawTarget) {
  if (!map || typeof map !== 'object' || typeof rawTarget !== 'string') return undefined;
  const key = rawTarget.trim();
  if (!key || key.startsWith('_')) return undefined;
  if (Object.prototype.hasOwnProperty.call(map, key) && map[key] && typeof map[key] === 'object') {
    return key;
  }
  let cand;
  if (key.startsWith('refine:')) {
    const inner = key.slice('refine:'.length).trim();
    cand = inner.startsWith('spec:') ? inner.slice('spec:'.length).trim() : inner;
  } else if (key.startsWith('spec:')) {
    cand = key.slice('spec:'.length).trim();
  } else if (!key.includes(':') && !key.includes('(')) {
    cand = key;
  }
  if (!cand) return undefined;
  for (const [k, v] of Object.entries(map)) {
    if (!k.startsWith('contender:') || !v || typeof v !== 'object') continue;
    if (v.spec === cand || v.tag === cand || v.implements === `spec:${cand}` || v.implements === cand) {
      return k;
    }
  }
  return undefined;
}

export function readArtifactMeta(root, artId) {
  const meta = {
    found: false,
    author: undefined,
    spec: undefined,
    implements: null,
    topic: undefined,
    topics: new Set(),
    hasMech: false,
    hasIndependentCritic: false,
  };
  const criticActors = new Set();
  for (const ev of readEventLines(root)) {
    if (ev.event === 'RegisterArtifact' && ev.record?.id === artId) {
      meta.found = true;
      meta.author = ev.record.author;
      meta.implements = ev.record.implements ?? null;
      if (ev.record.implements && typeof ev.record.implements.SpecAtom === 'string') {
        meta.spec = ev.record.implements.SpecAtom;
      }
    } else if (ev.event === 'RecordExploreDone' && ev.report_art === artId && typeof ev.topic === 'string') {
      meta.topics.add(ev.topic);
      if (!meta.topic) meta.topic = ev.topic;
    } else if (ev.event === 'TagExploreArtifact' && ev.art_id === artId && typeof ev.topic === 'string') {
      meta.topics.add(ev.topic);
      if (!meta.topic) meta.topic = ev.topic;
    } else if (ev.event === 'RecordCheckPass' && ev.art_id === artId && ev.kind === 'Mech') {
      meta.hasMech = true;
    } else if (ev.event === 'RecordCheckPass' && ev.art_id === artId && ev.kind === 'Critic' && typeof ev.actor === 'string') {
      criticActors.add(ev.actor);
    }
  }
  for (const actor of criticActors) {
    if (!meta.author || actor !== meta.author) {
      meta.hasIndependentCritic = true;
      break;
    }
  }
  return meta;
}

export function registerHandles(root, entries, { overwrite = true } = {}) {
  const map = readJsonFile(handlesPath(root), {});
  for (const [handle, entry] of entries) {
    if (overwrite || !(handle in map)) {
      map[handle] = entry;
    } else if (handle.startsWith('leaf:') && entry && typeof entry === 'object') {
      const existing = map[handle];
      if (existing && typeof existing === 'object') {
        if (entry.shared) existing.shared = true;
        if (Array.isArray(entry.choices) && entry.choices.length > 0) {
          const merged = new Set([...(Array.isArray(existing.choices) ? existing.choices : []), ...entry.choices]);
          existing.choices = [...merged];
        }
      }
    }
  }
  writeJsonFile(handlesPath(root), map);
}

export function registerHandle(root, handle, entry) {
  registerHandles(root, [[handle, entry]], { overwrite: true });
}

export function pruneHandles(root, rule) {
  const p = handlesPath(root);
  if (!existsSync(p) && rule?.type !== 'supersede_plan') return;
  const map = readJsonFile(p, {});
  let changed = false;

  if (rule?.type === 'supersede_plan') {
    const oldPlan = rule.old_plan_id;
    const newPlan = rule.new_plan_id;
    if (oldPlan) {
      for (const [k, v] of Object.entries(map)) {
        if (k.startsWith('_')) continue;
        if (v && v.plan_id === oldPlan) {
          delete map[k];
          changed = true;
        }
      }
    }
    if (newPlan && map._active_plan !== newPlan) {
      map._active_plan = newPlan;
      changed = true;
    }
  } else if (rule?.type === 'close_choice') {
    const choice = rule.choice;
    if (choice) {
      for (const [k, v] of Object.entries(map)) {
        if (k.startsWith('_')) continue;
        if (k.startsWith(`contender:${choice}:`) || v?.choice === choice) {
          if (v && typeof v === 'object') {
            if (v.closed !== true) {
              v.closed = true;
              changed = true;
            }
          } else {
            delete map[k];
            changed = true;
          }
          continue;
        }
        if (k.startsWith('leaf:') && Array.isArray(v?.choices) && v.choices.includes(choice)) {
          const remaining = v.choices.filter((c) => c !== choice);
          if (remaining.length === 0 && !v.shared) {
            delete map[k];
          } else {
            v.choices = remaining;
          }
          changed = true;
        }
      }
    }
  } else if (rule?.type === 'cap_branch' || rule?.type === 'uncap_branch') {
    const rawKey = typeof rule.target === 'string' ? rule.target.trim() : '';
    const key = (rawKey && map[rawKey] ? rawKey : findContenderHandleKey(map, rawKey)) || rawKey;
    if (key && map[key] && typeof map[key] === 'object') {
      if (rule.type === 'cap_branch') {
        if (map[key].capped !== true) {
          map[key].capped = true;
          changed = true;
        }
      } else if ('capped' in map[key]) {
        delete map[key].capped;
        changed = true;
      }
    }
  } else if (rule?.type === 'proven') {
    for (const sp of rule.specs || []) {
      const k = `leaf:${sp}`;
      if (k in map) {
        delete map[k];
        changed = true;
      }
    }
    for (const tp of rule.topics || []) {
      const k = `explore:${tp}`;
      if (k in map) {
        delete map[k];
        changed = true;
      }
    }
  }

  if (changed) writeJsonFile(p, map);
}

export const pruneHandlesForActiveCycle = pruneHandles;

export function handlePriority(key) {
  if (key.startsWith('leaf:')) return 0;
  if (key.startsWith('explore:')) return 1;
  if (key.startsWith('contender:')) return 2;
  if (key.startsWith('want_dep:')) return 3;
  return 4;
}

export function trustedChildAgent() {
  const name = process.env.SUBZERO_AGENT_NAME?.trim();
  return name ? name : undefined;
}

export function trustedChildTaskId() {
  const id = process.env.SUBZERO_TASK_ID?.trim();
  return id ? id : undefined;
}
