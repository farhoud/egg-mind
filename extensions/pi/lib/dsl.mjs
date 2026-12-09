/**
 * lib/dsl.mjs — Input/schema validators, TermExpr & UnifiedGoal DSL builders,
 * and Divide-and-Conquer composite contender/decomposition validator.
 */

export const MAX_LEAF_BRIEF_CHARS = 4000;
export const MAX_LEAF_FILES = 4;
export const MAX_LEAF_LOC = 400;
export const MAX_REJECT_FEEDBACK_CHARS = 120;

export const METRIC_IDENT_RE = /^[A-Za-z0-9_.-]{1,64}$/;
const INVALID_ART_ID_RE = /[\x00-\x1f\x7f\s<>]/;

export function validateArtId(val, fieldName = 'art_id') {
  if (typeof val !== 'string' || val.length === 0) {
    throw new Error(`Invalid ${fieldName}: must be a non-empty artifact ID string`);
  }
  if (INVALID_ART_ID_RE.test(val)) {
    const preview = JSON.stringify(val.slice(0, 60));
    throw new Error(
      `Invalid ${fieldName} ${preview}: artifact IDs must not contain whitespace, control characters, '<', or '>' (check for malformed tool arguments)`
    );
  }
  return val;
}

export function reqStr(obj, field, ctxLabel) {
  const v = obj?.[field];
  if (typeof v !== 'string' || !v.trim()) {
    throw new Error(`${ctxLabel}: missing required string field "${field}"`);
  }
  return v.trim();
}

export function validateMetricName(raw, ctxLabel) {
  if (typeof raw !== 'string' || !raw.trim()) {
    throw new Error(`${ctxLabel}: missing required string field "metric"`);
  }
  const trimmed = raw.trim();
  if (!METRIC_IDENT_RE.test(trimmed)) {
    throw new Error(
      `${ctxLabel}: metric "${trimmed.slice(0, 60)}" must be a short identifier (letters, digits, _, ., - only; max 64 chars) — put commentary in "notes" instead.`
    );
  }
  return trimmed;
}

export function stripSpecPrefix(raw, ctxLabel) {
  if (typeof raw !== 'string' || !raw.trim()) {
    throw new Error(`${ctxLabel}: expected non-empty spec name`);
  }
  const trimmed = raw.trim();
  const name = trimmed.startsWith('spec:') ? trimmed.slice('spec:'.length).trim() : trimmed;
  if (!name) throw new Error(`${ctxLabel}: spec name cannot be empty after "spec:"`);
  return name;
}

export function normalizeTyKey(t) {
  const s = String(t).trim();
  return s.toLowerCase() === 'unit' || s === '()' ? 'Unit' : s;
}

export function normalizeTy(ty) {
  if (ty === 'Unit' || ty === 'unit' || ty === '()') return 'Unit';
  if (ty && typeof ty === 'object' && typeof ty.Schema === 'string') {
    return normalizeTyKey(ty.Schema);
  }
  if (typeof ty === 'string') return normalizeTyKey(ty);
  return String(ty ?? '');
}

export function parseTy(t) {
  const s = String(t).trim();
  return s.toLowerCase() === 'unit' || s === '()' ? 'Unit' : { Schema: s };
}

/** Parse clean string DSL (`spec:a`, `compose(spec:a, spec:b)`, `and(a, b)`) into Rust TermExpr JSON. */
export function parseTermExpr(input) {
  if (typeof input !== 'string' || !input.trim()) {
    throw new Error('term must be a non-empty string like "spec:my_spec" or "compose(spec:a, spec:b)"');
  }
  const s = input.trim();
  let pos = 0;

  function skipWs() {
    while (pos < s.length && /\s/.test(s[pos])) pos++;
  }
  function ident() {
    skipWs();
    const start = pos;
    while (pos < s.length && /[A-Za-z0-9_.\-/]/.test(s[pos])) pos++;
    if (pos === start) throw new Error(`expected identifier at ${pos} in "${s}"`);
    return s.slice(start, pos);
  }
  function parseOne() {
    const head = ident();
    skipWs();
    if (s[pos] === ':') {
      pos++;
      const name = ident();
      switch (head) {
        case 'spec': return { SpecAtom: name };
        case 'impl': return { Impl: name };
        case 'tested': return { Tested: name };
        case 'testedval': return { TestedVal: name };
        case 'proven': return { Proven: name };
        case 'val': return { Val: name };
        case 'id': return { Id: parseTy(name) };
        default: throw new Error(`unknown prefix "${head}:"`);
      }
    }
    if (s[pos] === '(') {
      pos++;
      const args = [parseOne()];
      skipWs();
      while (s[pos] === ',') {
        pos++;
        args.push(parseOne());
        skipWs();
      }
      if (s[pos] !== ')') throw new Error(`expected ')' at ${pos} in "${s}"`);
      pos++;
      if (args.length < 2) throw new Error(`${head}(...) needs at least 2 args`);
      if (head === 'compose' || head === 'seq') {
        return args.reduce((a, b) => ({ Compose: [a, b] }));
      }
      if (head === 'and') {
        return args.reduce((a, b) => ({ And: [a, b] }));
      }
      if (head === 'app') {
        if (args.length !== 2) throw new Error('app(f, x) takes 2 args');
        return { App: [args[0], args[1]] };
      }
      throw new Error(`unknown combinator "${head}(...)"`);
    }
    throw new Error(`bare identifier "${head}" — use spec:${head}, compose(...), or and(...)`);
  }

  const out = parseOne();
  skipWs();
  if (pos < s.length) throw new Error(`unexpected trailing input "${s.slice(pos)}"`);
  return out;
}

function parseMinSeedsPred(metric, rawValue, ctxLabel) {
  const m = validateMetricName(metric, ctxLabel);
  const val = Number(rawValue);
  if (!Number.isFinite(val) || !Number.isInteger(val) || val < 1) {
    throw new Error(`${ctxLabel}: min_seeds value must be a positive integer >= 1`);
  }
  return { MinSeeds: [m, Math.trunc(val)] };
}

function parseMaxSpreadPred(metric, rawValue, ctxLabel) {
  const m = validateMetricName(metric, ctxLabel);
  const val = Number(rawValue);
  if (!Number.isFinite(val) || val < 0) {
    throw new Error(`${ctxLabel}: max_spread value must be a finite number >= 0`);
  }
  return { MaxSpread: [m, val] };
}

export function buildDeclareMetricEvent(item, ctxLabel = 'declare_metric') {
  const metric = validateMetricName(item?.metric, ctxLabel);
  const rawRole =
    item?.role === undefined || item?.role === null || item?.role === ''
      ? 'gold'
      : String(item.role).trim().toLowerCase();
  let role;
  if (rawRole === 'gold') role = 'Gold';
  else if (rawRole === 'proxy') role = 'Proxy';
  else if (rawRole === 'diagnostic') role = 'Diagnostic';
  else throw new Error(`${ctxLabel}: role must be "gold", "proxy", or "diagnostic", got "${item.role}"`);

  const noiseFloor =
    item?.noise_floor === undefined || item?.noise_floor === null ? 0 : Number(item.noise_floor);
  if (!Number.isFinite(noiseFloor) || noiseFloor < 0) {
    throw new Error(`${ctxLabel}: noise_floor must be a finite number >= 0`);
  }

  const rawSweep =
    item?.min_sweep_points === undefined || item?.min_sweep_points === null ? 0 : Number(item.min_sweep_points);
  if (!Number.isFinite(rawSweep) || !Number.isInteger(rawSweep) || rawSweep < 0) {
    throw new Error(`${ctxLabel}: min_sweep_points must be a non-negative integer`);
  }

  return {
    event: 'DeclareMetric',
    metric,
    role,
    noise_floor: noiseFloor,
    min_sweep_points: Math.trunc(rawSweep),
  };
}

export function buildPred(p) {
  if (!p || typeof p !== 'object') {
    throw new Error(
      'pred must be {ge|le|lt|min_seeds|max_spread:{metric,value}}, {metric,op,value}, or {and:[p1,p2]}'
    );
  }
  if (p.ge) {
    const val = Number(p.ge.value);
    if (!Number.isFinite(val)) throw new Error('pred.ge: value must be a finite number');
    return { Ge: [validateMetricName(p.ge.metric, 'pred.ge'), val] };
  }
  if (p.le) {
    const val = Number(p.le.value);
    if (!Number.isFinite(val)) throw new Error('pred.le: value must be a finite number');
    return { Le: [validateMetricName(p.le.metric, 'pred.le'), val] };
  }
  if (p.lt) {
    const val = Number(p.lt.value);
    if (!Number.isFinite(val)) throw new Error('pred.lt: value must be a finite number');
    return { Lt: [validateMetricName(p.lt.metric, 'pred.lt'), val] };
  }
  if (p.min_seeds) {
    return parseMinSeedsPred(p.min_seeds.metric, p.min_seeds.value, 'pred.min_seeds');
  }
  if (p.max_spread) {
    return parseMaxSpreadPred(p.max_spread.metric, p.max_spread.value, 'pred.max_spread');
  }
  if (p.and) return { And: [buildPred(p.and[0]), buildPred(p.and[1])] };
  if (typeof p.op === 'string' || typeof p.metric === 'string') {
    const m = validateMetricName(p.metric, 'pred');
    const op = String(p.op || 'ge').trim().toLowerCase();
    if (op === 'min_seeds') return parseMinSeedsPred(m, p.value, 'pred');
    if (op === 'max_spread') return parseMaxSpreadPred(m, p.value, 'pred');
    const val = Number(p.value);
    if (!Number.isFinite(val)) throw new Error('pred: value must be a finite number');
    if (op === 'ge' || op === '>=' || op === 'gte') return { Ge: [m, val] };
    if (op === 'le' || op === '<=' || op === 'lte') return { Le: [m, val] };
    if (op === 'lt' || op === '<') return { Lt: [m, val] };
    throw new Error(`pred: op must be "ge", "le", "lt", "min_seeds", or "max_spread", got "${p.op}"`);
  }
  throw new Error(
    'pred must have {ge|le|lt|min_seeds|max_spread:{metric,value}}, {metric,op,value}, or {and:[p1,p2]}'
  );
}

export function buildChecksPred(checks, ctxLabel) {
  if (!Array.isArray(checks) || checks.length === 0) {
    throw new Error(
      `${ctxLabel}: sla_checks must be a non-empty array of {metric, op: "ge"|"le"|"lt"|"min_seeds"|"max_spread", value}`
    );
  }
  const built = checks.map((c, idx) => {
    const itemCtx = `${ctxLabel}.sla_checks[${idx}]`;
    if (c && typeof c === 'object') {
      if (c.min_seeds) return parseMinSeedsPred(c.min_seeds.metric, c.min_seeds.value, itemCtx);
      if (c.max_spread) return parseMaxSpreadPred(c.max_spread.metric, c.max_spread.value, itemCtx);
    }
    const m = validateMetricName(c?.metric, itemCtx);
    const op = String(c?.op || 'ge').trim().toLowerCase();
    if (op === 'min_seeds') return parseMinSeedsPred(m, c?.value, itemCtx);
    if (op === 'max_spread') return parseMaxSpreadPred(m, c?.value, itemCtx);
    const val = Number(c?.value);
    if (!Number.isFinite(val)) {
      throw new Error(`${itemCtx}: value must be a finite number`);
    }
    if (op === 'ge' || op === '>=' || op === 'gte') return { Ge: [m, val] };
    if (op === 'le' || op === '<=' || op === 'lte') return { Le: [m, val] };
    if (op === 'lt' || op === '<') return { Lt: [m, val] };
    throw new Error(
      `${itemCtx}: op must be "ge", "le", "lt", "min_seeds", or "max_spread", got "${c?.op}"`
    );
  });
  return built.reduce((acc, p) => ({ And: [acc, p] }));
}

/** Build a UnifiedGoal JSON object from a compact LLM-friendly descriptor. */
export function buildGoal(g) {
  if (!g || typeof g !== 'object') throw new Error('goal descriptor must be an object with "kind" or "type"');
  const kind = typeof g.kind === 'string' && g.kind.trim()
    ? g.kind.trim()
    : (typeof g.type === 'string' && g.type.trim() ? g.type.trim() : undefined);
  switch (kind) {
    case 'explore':
      return { Explore: reqStr(g, 'topic', 'goal(explore)') };
    case 'htn':
      return { HtnTask: reqStr(g, 'id', 'goal(htn)') };
    case 'refine':
      return { RefineTerm: parseTermExpr(reqStr(g, 'term', 'goal(refine)')) };
    case 'require':
      return {
        RequireTerm: {
          term: parseTermExpr(reqStr(g, 'term', 'goal(require)')),
          tag: reqStr(g, 'tag', 'goal(require)'),
          pred: buildPred(g.pred),
        },
      };
    case 'want_dep':
      return {
        WantDepTerm: {
          term: parseTermExpr(reqStr(g, 'term', 'goal(want_dep)')),
          slot: reqStr(g, 'slot', 'goal(want_dep)'),
        },
      };
    case 'gate':
      return {
        Gate: {
          hyp: { claim: reqStr(g, 'claim', 'goal(gate)'), scope: g.scope || 'global' },
          min_tier: g.min_tier ?? 2,
        },
      };
    case 'resolve_hyp': {
      const claim = reqStr(g, 'claim', 'goal(resolve_hyp)');
      const scope = typeof g.scope === 'string' && g.scope.trim() ? g.scope.trim() : 'global';
      const rawTier = g.min_tier === undefined || g.min_tier === null ? 2 : Number(g.min_tier);
      if (!Number.isFinite(rawTier) || !Number.isInteger(rawTier) || rawTier < 1 || rawTier > 3) {
        throw new Error('goal(resolve_hyp): min_tier must be an integer 1..3');
      }
      return {
        ResolveHyp: {
          hyp: { claim, scope },
          min_tier: Math.trunc(rawTier),
        },
      };
    }
    case 'and':
      return { And: [buildGoal(g.left), buildGoal(g.right)] };
    case 'or':
      return { Or: [buildGoal(g.left), buildGoal(g.right)] };
    case 'fallback':
      return { Fallback: [buildGoal(g.primary), buildGoal(g.backup)] };
    case 'then':
      return { Then: [buildGoal(g.first), buildGoal(g.second)] };
    case 'open_best_of':
    case 'best_of': {
      const choice = reqStr(g, 'choice', 'goal(open_best_of)');
      return {
        OpenBestOf: {
          dir: g.dir === 'min' || g.dir === 'Min' ? 'Min' : 'Max',
          metric: validateMetricName(g.metric, 'goal(open_best_of)'),
          slot: (g.slot && String(g.slot).trim()) || `best_${choice}`,
          choice,
        },
      };
    }
    default:
      throw new Error(
        `unknown goal kind "${kind}" (expected explore|htn|refine|require|want_dep|gate|resolve_hyp|then|and|or|fallback|open_best_of)`
      );
  }
}

/**
 * Validate `stages`, `shared_deps`, and `combinator` against `definedSpecs`,
 * and build a left-associated `TermExpr` (`Compose` or `And`) plus its readable DSL string
 * and composite `(effectiveDom, effectiveCod)`.
 */
export function validateAndBuildComposite({ stages, sharedDeps = [], combinator = 'compose', definedSpecs, ctxLabel }) {
  const comb = (combinator || 'compose').trim().toLowerCase();
  if (comb !== 'compose' && comb !== 'and') {
    throw new Error(`${ctxLabel}: combinator must be "compose" or "and", got "${combinator}"`);
  }
  if (!Array.isArray(stages) || stages.length === 0) {
    throw new Error(`${ctxLabel}: stages must be a non-empty array of {name, dom, cod}`);
  }
  const specsMap = definedSpecs instanceof Map ? definedSpecs : new Map();

  const normShared = [];
  const seenShared = new Set();
  if (sharedDeps !== undefined && sharedDeps !== null) {
    if (!Array.isArray(sharedDeps)) {
      throw new Error(`${ctxLabel}: shared_deps must be an array of spec name strings`);
    }
    for (let i = 0; i < sharedDeps.length; i++) {
      const dep = stripSpecPrefix(sharedDeps[i], `${ctxLabel}.shared_deps[${i}]`);
      if (seenShared.has(dep)) {
        throw new Error(`${ctxLabel}: duplicate spec "${dep}" in shared_deps`);
      }
      if (!specsMap.has(dep)) {
        throw new Error(
          `${ctxLabel}: shared_deps[${i}] "${dep}" is not defined in state.jsonl (define it first via egg_init or egg_plan)`
        );
      }
      seenShared.add(dep);
      normShared.push(dep);
    }
  }

  const seenStage = new Set();
  const normStages = stages.map((st, idx) => {
    const lbl = `${ctxLabel}.stages[${idx}]`;
    const name = stripSpecPrefix(reqStr(st, 'name', lbl), lbl);
    const dom = normalizeTyKey(reqStr(st, 'dom', lbl));
    const cod = normalizeTyKey(reqStr(st, 'cod', lbl));
    if (seenShared.has(name)) {
      throw new Error(
        `${ctxLabel}: stage "${name}" overlaps with shared_deps (cannot be both a shared_dep and a newly defined stage)`
      );
    }
    if (seenStage.has(name)) {
      throw new Error(`${ctxLabel}: duplicate stage name "${name}"`);
    }
    if (specsMap.has(name)) {
      const existing = specsMap.get(name);
      if (existing.dom !== dom || existing.cod !== cod) {
        throw new Error(
          `${ctxLabel}: stage "${name}" conflicts with existing spec signature "${existing.dom} -> ${existing.cod}" (got "${dom} -> ${cod}")`
        );
      }
    }
    seenStage.add(name);
    return { name, dom, cod };
  });

  const fullSeq = [
    ...normShared.map((name) => {
      const sig = specsMap.get(name);
      return { name, dom: sig.dom, cod: sig.cod };
    }),
    ...normStages.map((s) => ({ name: s.name, dom: s.dom, cod: s.cod })),
  ];

  let effectiveDom;
  let effectiveCod;
  if (comb === 'compose') {
    for (let i = 0; i < fullSeq.length - 1; i++) {
      const prev = fullSeq[i];
      const next = fullSeq[i + 1];
      if (prev.cod !== next.dom) {
        throw new Error(
          `${ctxLabel}: compose type mismatch between "${prev.name}" (cod="${prev.cod}") and "${next.name}" (dom="${next.dom}")`
        );
      }
    }
    effectiveDom = fullSeq[0].dom;
    effectiveCod = fullSeq[fullSeq.length - 1].cod;
  } else {
    const ref = fullSeq[0];
    for (let i = 1; i < fullSeq.length; i++) {
      const cur = fullSeq[i];
      if (cur.dom !== ref.dom || cur.cod !== ref.cod) {
        throw new Error(
          `${ctxLabel}: and type mismatch — "${cur.name}" has "${cur.dom} -> ${cur.cod}", expected "${ref.dom} -> ${ref.cod}" (matching "${ref.name}")`
        );
      }
    }
    effectiveDom = ref.dom;
    effectiveCod = ref.cod;
  }

  const allNames = [...normShared, ...normStages.map((s) => s.name)];
  const atoms = allNames.map((n) => ({ SpecAtom: n }));
  const term = atoms.reduce((a, b) => (comb === 'compose' ? { Compose: [a, b] } : { And: [a, b] }));
  const dsl =
    allNames.length === 1
      ? `spec:${allNames[0]}`
      : `${comb}(${allNames.map((n) => `spec:${n}`).join(', ')})`;

  return {
    combinator: comb,
    sharedDeps: normShared,
    stages: normStages,
    allNames,
    term,
    dsl,
    effectiveDom,
    effectiveCod,
  };
}

/** Non-blocking leaf size advisory when brief, file count, or LOC exceeds recommended bounds. */
export function buildSizeAdvisory(items) {
  const flagged = [];
  for (const item of items) {
    if (!item || typeof item !== 'object') continue;
    const reasons = [];
    const bc = item.brief_chars !== undefined && item.brief_chars !== null ? Number(item.brief_chars) : NaN;
    const fc = Array.isArray(item.files)
      ? item.files.length
      : item.files !== undefined && item.files !== null
        ? Number(item.files)
        : NaN;
    const loc = item.loc_estimate !== undefined && item.loc_estimate !== null ? Number(item.loc_estimate) : NaN;
    if (Number.isFinite(bc) && bc > MAX_LEAF_BRIEF_CHARS) {
      reasons.push(`brief_chars=${bc}>${MAX_LEAF_BRIEF_CHARS}`);
    }
    if (Number.isFinite(fc) && fc > MAX_LEAF_FILES) {
      reasons.push(`files=${fc}>${MAX_LEAF_FILES}`);
    }
    if (Number.isFinite(loc) && loc > MAX_LEAF_LOC) {
      reasons.push(`loc_estimate=${loc}>${MAX_LEAF_LOC}`);
    }
    if (reasons.length > 0) {
      flagged.push(`${item.label || 'leaf'} (${reasons.join(', ')})`);
    }
  }
  if (flagged.length === 0) return '';
  return `Advisory (egg_decompose): Oversized leaf detected: ${flagged.join('; ')}. Consider splitting further with egg_decompose to keep worker leaves small and parallelizable.`;
}
