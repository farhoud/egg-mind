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

function readEventLines(root) {
  const p = statePath(root);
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
    const first = readFileSync(statePath(root), 'utf8').split('\n')[0];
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
  return readJsonFile(interfacesPath(root), {});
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
          delete map[k];
          changed = true;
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
    const key = typeof rule.target === 'string' ? rule.target.trim() : '';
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
