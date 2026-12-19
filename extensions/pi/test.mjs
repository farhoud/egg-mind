import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import registerEggMemory, {
  buildChecksPred,
  buildGoal,
  buildPred,
  buildRoleInvariants,
  detectEggRole,
  formatInspectReport,
  formatInterfacesSection,
  formatSlaBound,
  parseTermExpr,
  parseTy,
  resolveEggBin,
  validateArtId,
  validateMetricName,
} from './index.mjs';

const EXT_DIR = path.dirname(fileURLToPath(import.meta.url));

function makeMockPi() {
  const tools = new Map();
  const commands = new Map();
  const events = new EventEmitter();
  const sentMessages = [];
  const pi = {
    events,
    _handlers: new Map(),
    _sentMessages: sentMessages,
    on(name, fn) { this._handlers.set(name, fn); },
    sendMessage(msg, opts) { sentMessages.push({ msg, opts }); },
    registerTool(t) { tools.set(t.name, t); },
    registerCommand(name, c) { commands.set(name, c); },
  };
  registerEggMemory(pi);
  return { pi, tools, commands, events, sentMessages };
}

async function call(tools, ctx, name, args = {}) {
  const res = await tools.get(name).execute('id', args, undefined, undefined, ctx);
  const text = res.content[0].text;
  assert.ok(!res.isError, `${name} failed: ${text}`);
  return text;
}

async function callExpectError(tools, ctx, name, args = {}) {
  const res = await tools.get(name).execute('id', args, undefined, undefined, ctx);
  assert.ok(res.isError, `${name} should have failed, got: ${res.content[0].text}`);
  return res.content[0].text;
}

function clearSubzeroEnv() {
  delete process.env.SUBZERO_AGENT_NAME;
  delete process.env.SUBZERO_TASK_ID;
  delete process.env.SUBZERO_PROJECT_ROOT;
}

// Sanity check re-exported DSL & binary resolution helpers from modular index.mjs
assert.deepEqual(parseTermExpr('compose(spec:a, spec:b)'), { Compose: [{ SpecAtom: 'a' }, { SpecAtom: 'b' }] });
assert.deepEqual(parseTy('Unit'), 'Unit');
assert.deepEqual(parseTy('FleetEnv'), { Schema: 'FleetEnv' });
assert.deepEqual(buildGoal({ kind: 'explore', topic: 'arch' }), { Explore: 'arch' });
assert.equal(validateMetricName('tests_passed', 'test'), 'tests_passed');
assert.ok(typeof resolveEggBin() === 'string' && resolveEggBin().length > 0, 'resolveEggBin() must return a path');

// ============================================================================
// Suite 1: v4 Backwards Compatibility (Flat Workflow + Subzero Integration)
// ============================================================================
async function testV4Compatibility() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-compat-'));
  const worktreeDir = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-wt-'));

  try {
    const { pi: parentPi, tools: parentTools, commands, events } = makeMockPi();
    assert.equal(parentTools.size, 13, 'expected 13 egg v0.6.2 tools (12 v0.6.1 + egg_inspect)');
    assert.ok(parentTools.has('egg_decompose'), 'expected egg_decompose tool');
    assert.ok(parentTools.has('egg_interfaces'), 'expected egg_interfaces tool');
    assert.ok(parentTools.has('egg_inspect'), 'expected egg_inspect tool');
    assert.ok(commands.has('egg'), 'expected /egg command');
    const parentCtx = { cwd: projectRoot, hasUI: false };
    parentPi._handlers.get('session_start')?.({}, parentCtx);

    const s0 = await call(parentTools, parentCtx, 'egg_init', {
      root_idea: 'egglog_agent_memory',
      specs: [{ name: 'integrated_memory', dom: 'Unit', cod: 'VerifiedEngine' }],
      slas: [{ metric: 'tests_passed', min_lo: 1, max_hi: 1000 }],
    });
    assert.match(s0, /decompose : \{"egglog_agent_memory"\}/);

    // Slot mismatch in egg_plan_workflow MUST be rejected immediately!
    const slotErr = await callExpectError(parentTools, parentCtx, 'egg_plan_workflow', {
      steps: [
        { kind: 'explore', topic: 'algebra_designs' },
        { kind: 'best_of', choice: 'design_choice', slot: 'best_design', metric: 'tests_passed', dir: 'max' },
        { kind: 'want_dep', term: 'spec:integrated_memory', slot: 'wrong_slot_name' },
      ],
    });
    assert.match(slotErr, /does not match any preceding best_of slot/);

    // Plan entire sequential workflow with `parallel_explore` in ONE flat call (omitting htn_id tests Init parsing!)
    const sPlan = await call(parentTools, parentCtx, 'egg_plan_workflow', {
      steps: [
        { kind: 'parallel_explore', topics: ['algebra_designs', 'telemetry_lenses'] },
        { kind: 'best_of', choice: 'design_choice', slot: 'best_design', metric: 'tests_passed', dir: 'max' },
        { kind: 'want_dep', term: 'spec:integrated_memory', slot: 'best_design' },
      ],
    });
    assert.match(sPlan, /"algebra_designs"/);
    assert.match(sPlan, /"telemetry_lenses"/);
    assert.match(sPlan, /`explore:algebra_designs`/);
    assert.match(sPlan, /`explore:telemetry_lenses`/);
    assert.match(sPlan, /`want_dep:best_design`/);

    // Self-recursive candidate MUST be rejected cleanly
    const cycleErr = await callExpectError(parentTools, parentCtx, 'egg_plan', {
      action: 'add_candidate',
      choice: 'design_choice',
      approach_id: 'bad_loop',
      subgoal: { kind: 'open_best_of', dir: 'max', metric: 'tests_passed', slot: 'best_design', choice: 'design_choice' },
    });
    assert.match(cycleErr, /self-recursive/);

    // Explorer submits design report + explore_done -> surfaces in frontier.verify -> critic closes WITHOUT mech!
    process.env.SUBZERO_PROJECT_ROOT = projectRoot;
    process.env.SUBZERO_AGENT_NAME = 'explorer';
    process.env.SUBZERO_TASK_ID = 'sz-exp1';
    const { tools: explorerTools } = makeMockPi();

    await call(explorerTools, parentCtx, 'egg_submit', { id: 'design_report_v1' });
    await call(explorerTools, parentCtx, 'egg_submit', { id: 'telemetry_report_v1' });
    clearSubzeroEnv();

    const sExpPending = await call(parentTools, parentCtx, 'egg_close', {
      action: 'explore_done',
      topic: 'algebra_designs',
      report_art: 'design_report_v1',
    });
    assert.match(sExpPending, /\("design_report_v1", "\(Explore \\"algebra_designs\\"\)" \[needs: critic\]\)/);
    await call(parentTools, parentCtx, 'egg_close', {
      action: 'explore_done',
      topic: 'telemetry_lenses',
      report_art: 'telemetry_report_v1',
    });

    // Independent critic approves BOTH explore reports -> unlocks OpenBestOf!
    process.env.SUBZERO_PROJECT_ROOT = projectRoot;
    process.env.SUBZERO_AGENT_NAME = 'critic';
    process.env.SUBZERO_TASK_ID = 'sz-c0';
    const { tools: criticTools } = makeMockPi();
    await call(criticTools, parentCtx, 'egg_verify', { action: 'pass_critic', art_id: 'design_report_v1' });
    const sExpDone = await call(criticTools, parentCtx, 'egg_verify', { action: 'pass_critic', art_id: 'telemetry_report_v1' });
    assert.doesNotMatch(sExpDone, /^- explore\s+:/m, 'both explore topics should be closed');
    clearSubzeroEnv();

    // Add 2 contenders via flat `egg_add_contender` + lease with string handles!
    const c1Out = await call(parentTools, parentCtx, 'egg_add_contender', {
      choice: 'design_choice',
      approach_id: 'egraph_v1',
      dom: 'Unit',
      cod: 'Engine',
      sla_checks: [
        { metric: 'tests_passed', op: 'ge', value: 1 },
        { metric: 'tick_ms', op: 'lt', value: 100 },
      ],
    });
    assert.match(c1Out, /contender:design_choice:egraph_v1/);

    await call(parentTools, parentCtx, 'egg_add_contender', {
      choice: 'design_choice',
      approach_id: 'datalog_v1',
      dom: 'Unit',
      cod: 'Engine',
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });

    // Lease BOTH contenders via string handles -> frontier.refine suppressed, leases active!
    await call(parentTools, parentCtx, 'egg_lease', {
      action: 'assign',
      worker_id: 'w_b1',
      target: 'contender:design_choice:egraph_v1',
    });
    const sBothLeased = await call(parentTools, parentCtx, 'egg_lease', {
      action: 'assign',
      worker_id: 'w_b2',
      target: 'contender:design_choice:datalog_v1',
    });
    assert.doesNotMatch(sBothLeased, /^- refine\s+:/m, 'all contenders leased -> refine frontier suppressed');
    assert.doesNotMatch(sBothLeased, /CONFLICTS/i);
    assert.match(sBothLeased, /leases\s*:/i);

    // Worktree builder submits + tamper-proof self-approval block
    process.env.SUBZERO_PROJECT_ROOT = projectRoot;
    process.env.SUBZERO_AGENT_NAME = 'builder';
    process.env.SUBZERO_TASK_ID = 'sz-b1';
    const { tools: builderTools } = makeMockPi();
    const worktreeCtx = { cwd: worktreeDir, hasUI: false };

    await call(builderTools, worktreeCtx, 'egg_submit', {
      id: 'impl_egraph_v1',
      author: 'spoofed_author',
      dom: 'Unit',
      cod: 'Engine',
      implements: 'spec:design_choice__egraph_v1',
    });
    assert.ok(!existsSync(path.join(worktreeDir, '.egg-memory')), 'worktree must NOT get its own isolated memory');
    await call(builderTools, worktreeCtx, 'egg_verify', { action: 'pass_mech', art_id: 'impl_egraph_v1' });
    await call(builderTools, worktreeCtx, 'egg_verify', { action: 'pass_critic', art_id: 'impl_egraph_v1', actor: 'critic' });
    clearSubzeroEnv();

    // Parent receives `subzero:turn-settled` (smart cap_on_fail: transient timeout ignored, 2 errors auto-cap)
    events.emit('subzero:turn-settled', {
      version: 1,
      sessionId: 'sess-1',
      taskId: 'sz-b1',
      turn: 1,
      agent: 'builder',
      status: 'completed',
      durationMs: 1234,
      workspace: { kind: 'worktree', branch: 'subzero/sz-b1', commit: 'abc1234', startCommit: '0000000', path: worktreeDir, changed: true },
      meta: { worker_id: 'w_b1', cap_on_fail: 'true' },
    });
    events.emit('subzero:turn-settled', {
      version: 1,
      sessionId: 'sess-1',
      taskId: 'sz-b2',
      turn: 1,
      agent: 'builder',
      status: 'failed',
      failureKind: 'timeout',
      meta: { worker_id: 'w_b2', cap_on_fail: 'true' },
    });
    await parentPi._flushEggSettles();

    const sAfterTimeout = await call(parentTools, parentCtx, 'egg_next_step');
    assert.match(sAfterTimeout, /design_choice__datalog_v1/, 'transient timeout must NOT cap contender');

    // Subzero 0.2.0-preview.3: `idle_timeout` is also transient (releases lease, does NOT cap contender),
    // whereas `max_turns` / `max_tokens` count as non-transient failures toward `cap_on_fail`.
    await call(parentTools, parentCtx, 'egg_lease', {
      action: 'assign',
      worker_id: 'w_b2',
      target: 'contender:design_choice:datalog_v1',
    });
    events.emit('subzero:turn-settled', {
      version: 1,
      sessionId: 'sess-1',
      taskId: 'sz-b2-idle',
      turn: 1,
      agent: 'builder',
      status: 'failed',
      failureKind: 'idle_timeout',
      meta: { worker_id: 'w_b2', cap_on_fail: 'true' },
    });
    await parentPi._flushEggSettles();
    const sAfterIdleTimeout = await call(parentTools, parentCtx, 'egg_next_step');
    assert.match(sAfterIdleTimeout, /design_choice__datalog_v1/, 'transient idle_timeout must NOT cap contender');

    for (const [attempt, fk] of [[1, 'max_turns'], [2, 'max_tokens']]) {
      await call(parentTools, parentCtx, 'egg_lease', {
        action: 'assign',
        worker_id: 'w_b2',
        target: 'contender:design_choice:datalog_v1',
      });
      events.emit('subzero:turn-settled', {
        version: 1,
        sessionId: 'sess-1',
        taskId: `sz-b2-err-${attempt}`,
        turn: attempt,
        agent: 'builder',
        status: 'failed',
        failureKind: fk,
        meta: { worker_id: 'w_b2', cap_on_fail: 'true' },
      });
      await parentPi._flushEggSettles();
    }
    const sAfter2Errors = await call(parentTools, parentCtx, 'egg_next_step');
    assert.doesNotMatch(sAfter2Errors, /design_choice__datalog_v1"\)/, '2 non-transient failures (max_turns + max_tokens) should cap datalog_v1');

    const sUncapped = await call(parentTools, parentCtx, 'egg_close', {
      action: 'uncap_branch',
      target: 'contender:design_choice:datalog_v1',
    });
    assert.match(sUncapped, /design_choice__datalog_v1/, 'uncap_branch should restore contender');
    await call(parentTools, parentCtx, 'egg_close', {
      action: 'cap_branch',
      target: 'contender:design_choice:datalog_v1',
    });

    const settlesLog = readFileSync(path.join(projectRoot, '.egg-memory', 'settles.jsonl'), 'utf8');
    assert.match(settlesLog, /subzero\/sz-b1/);

    // Critic uses atomic `pass_both` + `eval_perf` -> CloseChoice -> WantDep -> Root = Done!
    process.env.SUBZERO_PROJECT_ROOT = projectRoot;
    process.env.SUBZERO_AGENT_NAME = 'critic';
    process.env.SUBZERO_TASK_ID = 'sz-c1';
    const { tools: criticTools2 } = makeMockPi();

    await call(criticTools2, parentCtx, 'egg_verify', { action: 'eval_perf', art_id: 'impl_egraph_v1', metric: 'tests_passed', lo: 12, hi: 12 });
    await call(criticTools2, parentCtx, 'egg_verify', { action: 'eval_perf', art_id: 'impl_egraph_v1', metric: 'tick_ms', lo: 14, hi: 14 });
    await call(criticTools2, parentCtx, 'egg_verify', { action: 'pass_both', art_id: 'impl_egraph_v1' });
    clearSubzeroEnv();

    const sWon = await call(parentTools, parentCtx, 'egg_close', { action: 'close_choice', choice: 'design_choice' });
    assert.match(sWon, /"best_design": "impl_egraph_v1"/);

    await call(parentTools, parentCtx, 'egg_submit', {
      id: 'integrated_v1',
      author: 'builder',
      dom: 'Unit',
      cod: 'VerifiedEngine',
      implements: 'spec:integrated_memory',
      uses: [{ parent: 'impl_egraph_v1' }],
      perf_metrics: [{ metric: 'tick_ms', lo: 1.0, hi: 1.1 }],
    });
    await call(parentTools, parentCtx, 'egg_verify', { action: 'eval_perf', art_id: 'integrated_v1', metric: 'tick_ms', lo: 1.5, hi: 1.5, actor: 'critic' });
    const sDone = await call(parentTools, parentCtx, 'egg_verify', { action: 'pass_both', art_id: 'integrated_v1', actor: 'critic' });
    assert.match(sDone, /Root status : \*\*Done\*\*/);
    assert.doesNotMatch(sDone, /Flaky/i, 'self-reported perf_metrics must NOT collide with critic eval_perf');
    assert.ok(sDone.length <= 1500, `snapshot exceeded 1500 chars: ${sDone.length}`);

    console.log('PASS [Suite 1]: v4 backwards compatibility + subzero settle + atomic append-batch (snapshot:', sDone.length, 'chars)');
  } finally {
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
    rmSync(worktreeDir, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 2: v5 Divide-and-Conquer (`egg_add_contender(stages, shared_deps)` + `egg_decompose`)
// ============================================================================
async function testDivideAndConquer() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-dnc-'));

  try {
    const { pi: parentPi, tools } = makeMockPi();
    const ctx = { cwd: projectRoot, hasUI: false };
    parentPi._handlers.get('session_start')?.({}, ctx);

    // 1. Define shared spec `mock_fleet: Unit -> FleetEnv` and OpenBestOf workflow
    await call(tools, ctx, 'egg_init', {
      root_idea: 'fleet_router',
      specs: [{ name: 'mock_fleet', dom: 'Unit', cod: 'FleetEnv' }],
      slas: [{ metric: 'tests_passed', min_lo: 1, max_hi: 1000 }],
    });
    await call(tools, ctx, 'egg_plan_workflow', {
      steps: [
        { kind: 'best_of', choice: 'router_choice', slot: 'best_router', metric: 'tests_passed', dir: 'max' },
      ],
    });

    // Validation: mismatched consecutive stage types in `compose` MUST fail crisply!
    const stageErr = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'router_choice',
      approach_id: 'bad_types',
      shared_deps: ['mock_fleet'],
      stages: [
        { name: 'bad_a', dom: 'FleetEnv', cod: 'TypeA' },
        { name: 'bad_b', dom: 'TypeWrong', cod: 'RoutePlan' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(stageErr, /compose type mismatch/);

    // 2. Register 2 contenders sharing `mock_fleet` via upgraded `egg_add_contender(shared_deps, stages)`
    const c1 = await call(tools, ctx, 'egg_add_contender', {
      choice: 'router_choice',
      approach_id: 'fast_path',
      shared_deps: ['mock_fleet'],
      stages: [
        { name: 'parse_cfg', dom: 'FleetEnv', cod: 'Cfg' },
        { name: 'dispatch_fast', dom: 'Cfg', cod: 'RoutePlan' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(c1, /`leaf:mock_fleet`/);
    assert.match(c1, /`leaf:parse_cfg`/);
    assert.match(c1, /`leaf:dispatch_fast`/);
    assert.match(c1, /`contender:router_choice:fast_path`/);

    const c2 = await call(tools, ctx, 'egg_add_contender', {
      choice: 'router_choice',
      approach_id: 'safe_path',
      shared_deps: ['spec:mock_fleet'], // also accepts optional `spec:` prefix
      stages: [
        { name: 'validate_env', dom: 'FleetEnv', cod: 'SafeEnv' },
        { name: 'dispatch_safe', dom: 'SafeEnv', cod: 'RoutePlan' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(c2, /`leaf:validate_env`/);
    assert.match(c2, /`leaf:dispatch_safe`/);
    assert.match(c2, /leaves\s*:.*mock_fleet/i, 'shared leaf mock_fleet must appear in frontier leaves');

    // 3. Lease `leaf:mock_fleet`, submit `mock_fleet_v1`, verify it surfaces in frontier.verify, and `pass_both` ONCE!
    const sFleetLeased = await call(tools, ctx, 'egg_lease', {
      action: 'assign',
      worker_id: 'w_fleet',
      target: 'leaf:mock_fleet',
    });
    assert.match(sFleetLeased, /leases\s*:/i);

    const sFleetSubmitted = await call(tools, ctx, 'egg_submit', {
      id: 'mock_fleet_v1',
      author: 'builder_fleet',
      dom: 'Unit',
      cod: 'FleetEnv',
      implements: 'spec:mock_fleet',
    });
    assert.match(sFleetSubmitted, /verify\s*:.*mock_fleet_v1/, 'leaf artifact must immediately surface in frontier.verify');

    const sFleetProven = await call(tools, ctx, 'egg_verify', {
      action: 'pass_both',
      art_id: 'mock_fleet_v1',
      actor: 'critic',
    });
    // `mock_fleet` is now Proven ONCE and must disappear from frontier leaves for BOTH contenders!
    const leavesLineAfterFleet = sFleetProven.split('\n').find((l) => /^- leaves\s*:/.test(l)) || '';
    assert.doesNotMatch(leavesLineAfterFleet, /mock_fleet/, 'proven shared leaf mock_fleet must disappear from leaves for both contenders');
    assert.match(leavesLineAfterFleet, /parse_cfg/);
    assert.match(leavesLineAfterFleet, /validate_env/);

    await call(tools, ctx, 'egg_lease', { action: 'release', worker_id: 'w_fleet' });

    // 4. Register a 3rd monolithic contender and split it mid-run via `egg_decompose`!
    await call(tools, ctx, 'egg_add_contender', {
      choice: 'router_choice',
      approach_id: 'mono_path',
      dom: 'Unit',
      cod: 'RoutePlan',
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });

    // Type mismatch in `egg_decompose` MUST fail crisply!
    const decompErr = await callExpectError(tools, ctx, 'egg_decompose', {
      spec_name: 'router_choice__mono_path',
      stages: [
        { name: 'mono_bad_1', dom: 'Unit', cod: 'Foo' },
        { name: 'mono_bad_2', dom: 'Bar', cod: 'RoutePlan' },
      ],
    });
    assert.match(decompErr, /compose type mismatch/);

    const sDecomposed = await call(tools, ctx, 'egg_decompose', {
      spec_name: 'spec:router_choice__mono_path',
      shared_deps: ['mock_fleet'],
      stages: [
        { name: 'mono_stage_a', dom: 'FleetEnv', cod: 'MidState' },
        { name: 'mono_stage_b', dom: 'MidState', cod: 'RoutePlan' },
      ],
    });
    assert.match(sDecomposed, /`leaf:mono_stage_a`/);
    assert.match(sDecomposed, /`leaf:mono_stage_b`/);
    const leavesLineAfterDecomp = sDecomposed.split('\n').find((l) => /^- leaves\s*:/.test(l)) || '';
    assert.match(leavesLineAfterDecomp, /mono_stage_a/, 'new decomposed leaf mono_stage_a must appear in leaves');
    assert.match(leavesLineAfterDecomp, /mono_stage_b/, 'new decomposed leaf mono_stage_b must appear in leaves');
    assert.doesNotMatch(leavesLineAfterDecomp, /mock_fleet/, 'already-proven shared dep mock_fleet stays solved in decomposed contender');

    // Lease decomposed leaf via `leaf:mono_stage_a` and verify direct `leaf:` prefix fallback works
    await call(tools, ctx, 'egg_lease', { action: 'assign', worker_id: 'w_mono', target: 'leaf:mono_stage_a' });
    await call(tools, ctx, 'egg_lease', { action: 'release', worker_id: 'w_mono' });

    // 5. Prove all remaining leaves of Contender 1 -> verify `integrate` appears -> submit integration + eval_perf -> Done!
    await call(tools, ctx, 'egg_lease', { action: 'assign', worker_id: 'w_c1_a', target: 'leaf:parse_cfg' });
    await call(tools, ctx, 'egg_submit', {
      id: 'parse_cfg_v1',
      author: 'builder_a',
      dom: 'FleetEnv',
      cod: 'Cfg',
      implements: 'spec:parse_cfg',
      uses: [{ parent: 'mock_fleet_v1' }],
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'parse_cfg_v1', actor: 'critic' });
    await call(tools, ctx, 'egg_lease', { action: 'release', worker_id: 'w_c1_a' });

    await call(tools, ctx, 'egg_lease', { action: 'assign', worker_id: 'w_c1_b', target: 'leaf:dispatch_fast' });
    await call(tools, ctx, 'egg_submit', {
      id: 'dispatch_fast_v1',
      author: 'builder_b',
      dom: 'Cfg',
      cod: 'RoutePlan',
      implements: 'spec:dispatch_fast',
      uses: [{ parent: 'parse_cfg_v1' }],
    });
    const sReadyToIntegrate = await call(tools, ctx, 'egg_verify', {
      action: 'pass_both',
      art_id: 'dispatch_fast_v1',
      actor: 'critic',
    });
    await call(tools, ctx, 'egg_lease', { action: 'release', worker_id: 'w_c1_b' });

    assert.match(sReadyToIntegrate, /integrate\s*:/i, 'once all leaves of fast_path are proven, integrate frontier must appear');

    // Submit integrated contender artifact using flat outer spec `spec:router_choice__fast_path` + pass_both + eval_perf
    await call(tools, ctx, 'egg_submit', {
      id: 'fast_path_v1',
      author: 'builder_int',
      dom: 'Unit',
      cod: 'RoutePlan',
      implements: 'spec:router_choice__fast_path',
      uses: [
        { parent: 'mock_fleet_v1' },
        { parent: 'parse_cfg_v1' },
        { parent: 'dispatch_fast_v1' },
      ],
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'fast_path_v1', actor: 'critic' });
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'fast_path_v1',
      metric: 'tests_passed',
      lo: 24,
      hi: 24,
      actor: 'critic',
    });

    // Cap the other two contenders and close the choice -> Root status = Done!
    await call(tools, ctx, 'egg_close', { action: 'cap_branch', target: 'contender:router_choice:safe_path' });
    await call(tools, ctx, 'egg_close', { action: 'cap_branch', target: 'contender:router_choice:mono_path' });
    const sDone = await call(tools, ctx, 'egg_close', { action: 'close_choice', choice: 'router_choice' });

    assert.match(sDone, /"best_router": "fast_path_v1"/);
    assert.match(sDone, /Root status : \*\*Done\*\*/);
    assert.ok(sDone.length <= 1500, `snapshot exceeded 1500 chars: ${sDone.length}`);

    console.log('PASS [Suite 2]: v5 Divide-and-Conquer (shared_deps, stages, egg_decompose, leaves -> integrate -> Done; snapshot:', sDone.length, 'chars)');
  } finally {
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 3: Hardened Validation Regressions & `combinator: "and"` Support
// ============================================================================
async function testValidationAndAndCombinator() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-val-'));

  try {
    const { pi: parentPi, tools } = makeMockPi();
    const ctx = { cwd: projectRoot, hasUI: false };
    parentPi._handlers.get('session_start')?.({}, ctx);

    const stateFile = path.join(projectRoot, '.egg-memory', 'state.jsonl');
    const handlesFile = path.join(projectRoot, '.egg-memory', 'handles.json');

    // 1. Invalid `egg_init` SLA (`min_lo > max_hi`) MUST fail cleanly without creating state.jsonl!
    const badSlaErr = await callExpectError(tools, ctx, 'egg_init', {
      root_idea: 'bad_init_goal',
      specs: [{ name: 'ok_spec', dom: 'Unit', cod: 'Out' }],
      slas: [{ metric: 'latency_ms', min_lo: 500, max_hi: 100 }],
    });
    assert.match(badSlaErr, /min_lo.*must be <= max_hi/);
    assert.ok(!existsSync(stateFile), 'invalid egg_init SLA must not create half-initialized state.jsonl');

    // 2. Valid init with shared deps + target specs for both `compose` and `and`
    await call(tools, ctx, 'egg_init', {
      root_idea: 'validation_suite',
      specs: [
        { name: 'shared_a', dom: 'Unit', cod: 'EnvA' },
        { name: 'shared_b', dom: 'EnvA', cod: 'EnvB' },
        { name: 'shared_wrong', dom: 'OtherIn', cod: 'OtherOut' },
        { name: 'shared_and', dom: 'Unit', cod: 'Report' },
        { name: 'target_and', dom: 'Unit', cod: 'Report' },
        { name: 'target_compose', dom: 'Unit', cod: 'Final' },
      ],
      slas: [{ metric: 'tests_passed', min_lo: 1, max_hi: 100 }],
    });
    await call(tools, ctx, 'egg_plan_workflow', {
      steps: [
        { kind: 'best_of', choice: 'val_choice', slot: 'best_val', metric: 'tests_passed', dir: 'max' },
      ],
    });

    const snapshotBeforeBadCalls = readFileSync(stateFile, 'utf8');

    // 3. Undefined `shared_deps` rejected cleanly
    const undefShared1 = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'undef_dep',
      shared_deps: ['does_not_exist'],
      stages: [{ name: 's1', dom: 'EnvA', cod: 'Final' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(undefShared1, /is not defined in state\.jsonl/);

    // 4. Undefined `spec_name` in `egg_decompose` rejected cleanly
    const undefSpec = await callExpectError(tools, ctx, 'egg_decompose', {
      spec_name: 'ghost_spec',
      stages: [
        { name: 'g1', dom: 'Unit', cod: 'Mid' },
        { name: 'g2', dom: 'Mid', cod: 'Final' },
      ],
    });
    assert.match(undefSpec, /is not defined in state\.jsonl/);

    // 5. Duplicate entries in `shared_deps` rejected cleanly
    const dupShared = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'dup_dep',
      combinator: 'and',
      shared_deps: ['shared_and', 'spec:shared_and'],
      stages: [{ name: 's_and_extra', dom: 'Unit', cod: 'Report' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(dupShared, /duplicate spec "shared_and" in shared_deps/);

    // 6. Overlap between `shared_deps` and `stages` rejected cleanly
    const overlapErr = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'overlap_dep',
      shared_deps: ['shared_a'],
      stages: [{ name: 'shared_a', dom: 'Unit', cod: 'EnvA' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(overlapErr, /overlaps with shared_deps/);

    // 7. Bad `shared_deps[0] -> shared_deps[1]` chaining in `compose` rejected cleanly
    const badSharedChain = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'bad_shared_chain',
      shared_deps: ['shared_a', 'shared_wrong'],
      stages: [{ name: 's_tail', dom: 'OtherOut', cod: 'Final' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(badSharedChain, /compose type mismatch between "shared_a" \(cod="EnvA"\) and "shared_wrong" \(dom="OtherIn"\)/);

    // 8. Bad `shared_deps[last] -> stages[0]` chaining in `compose` rejected cleanly
    const badSharedToStage = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'bad_shared_to_stage',
      shared_deps: ['shared_a', 'shared_b'],
      stages: [{ name: 's_bad_dom', dom: 'WrongEnv', cod: 'Final' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(badSharedToStage, /compose type mismatch between "shared_b" \(cod="EnvB"\) and "s_bad_dom" \(dom="WrongEnv"\)/);

    // 9. `< 2` combined specs in `egg_decompose` rejected cleanly
    const singleStageErr = await callExpectError(tools, ctx, 'egg_decompose', {
      spec_name: 'target_compose',
      stages: [{ name: 'alias_only', dom: 'Unit', cod: 'Final' }],
    });
    assert.match(singleStageErr, /at least 2 combined specs/);

    // 10. Outer `(dom, cod)` mismatch in `egg_decompose` rejected cleanly
    const outerSigErr = await callExpectError(tools, ctx, 'egg_decompose', {
      spec_name: 'target_compose',
      shared_deps: ['shared_a'],
      stages: [{ name: 'wrong_final_cod', dom: 'EnvA', cod: 'NotFinal' }],
    });
    assert.match(outerSigErr, /signature mismatch for "target_compose"/);

    // 11. Conflicting spec redefinition in `stages` rejected cleanly
    const conflictRedef = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'redef_conflict',
      stages: [
        { name: 'shared_a', dom: 'Unit', cod: 'DifferentCod' },
        { name: 'tail_redef', dom: 'DifferentCod', cod: 'Final' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(conflictRedef, /conflicts with existing spec signature/);

    // 12. Mismatched `dom`/`cod` in `combinator: "and"` rejected cleanly for BOTH `egg_add_contender` and `egg_decompose`
    const badAndContender = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'bad_and',
      combinator: 'and',
      shared_deps: ['shared_and'],
      stages: [{ name: 'and_bad_cod', dom: 'Unit', cod: 'WrongReport' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(badAndContender, /and type mismatch/);

    const badAndDecomp = await callExpectError(tools, ctx, 'egg_decompose', {
      spec_name: 'target_and',
      combinator: 'and',
      stages: [
        { name: 'and_d1', dom: 'Unit', cod: 'Report' },
        { name: 'and_d2', dom: 'WrongIn', cod: 'Report' },
      ],
    });
    assert.match(badAndDecomp, /and type mismatch/);

    // Verify ZERO state.jsonl corruption across ALL 11 validation rejections above!
    assert.equal(
      readFileSync(stateFile, 'utf8'),
      snapshotBeforeBadCalls,
      'rejected validation calls must never append to or corrupt state.jsonl'
    );

    // 13. Valid `combinator: "and"` in `egg_add_contender` + `egg_decompose`, and `compose` with `shared_deps`
    const okAndContender = await call(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'good_and',
      combinator: 'and',
      shared_deps: ['shared_and'],
      stages: [
        { name: 'and_leaf_1', dom: 'Unit', cod: 'Report' },
        { name: 'and_leaf_2', dom: 'Unit', cod: 'Report' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(okAndContender, /and\(spec:shared_and, spec:and_leaf_1, spec:and_leaf_2\)/);
    assert.match(okAndContender, /`leaf:and_leaf_1`/);

    const okComposeContender = await call(tools, ctx, 'egg_add_contender', {
      choice: 'val_choice',
      approach_id: 'good_compose',
      combinator: 'compose',
      shared_deps: ['shared_a', 'shared_b'],
      stages: [{ name: 'compose_tail', dom: 'EnvB', cod: 'Final' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(okComposeContender, /compose\(spec:shared_a, spec:shared_b, spec:compose_tail\)/);

    const okAndDecomp = await call(tools, ctx, 'egg_decompose', {
      spec_name: 'target_and',
      combinator: 'and',
      shared_deps: ['shared_and'],
      stages: [{ name: 'target_and_branch', dom: 'Unit', cod: 'Report' }],
    });
    assert.match(okAndDecomp, /Decomposed `spec:target_and` = `and\(spec:shared_and, spec:target_and_branch\)`/);

    // Verify contender handles carry `dom`, `cod`, flat `spec:<choice>__<approach>`, and `staged: true`!
    const handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.equal(handles['contender:val_choice:good_and']?.dom, 'Unit');
    assert.equal(handles['contender:val_choice:good_and']?.cod, 'Report');
    assert.equal(handles['contender:val_choice:good_and']?.implements, 'spec:val_choice__good_and');
    assert.equal(handles['contender:val_choice:good_and']?.staged, true);
    assert.equal(handles['contender:val_choice:good_compose']?.dom, 'Unit');
    assert.equal(handles['contender:val_choice:good_compose']?.cod, 'Final');
    assert.equal(handles['contender:val_choice:good_compose']?.implements, 'spec:val_choice__good_compose');
    assert.equal(handles['contender:val_choice:good_compose']?.staged, true);
    assert.equal(handles['leaf:shared_a']?.dom, 'Unit');
    assert.equal(handles['leaf:shared_a']?.cod, 'EnvA');

    console.log('PASS [Suite 3]: Hardened validation + zero state corruption + `and` combinator + contender dom/cod');
  } finally {
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 4: v5.1 Dogfood Regression Tests (Flat Outer Spec, Handle Shortcuts,
//          implements=null Warning, Strict Metric Identifiers + notes, Handle Labels)
// ============================================================================
async function testV51DogfoodRegressions() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-dogfood-'));

  try {
    const { pi: parentPi, tools } = makeMockPi();
    const ctx = { cwd: projectRoot, hasUI: false };
    parentPi._handlers.get('session_start')?.({}, ctx);

    const stateFile = path.join(projectRoot, '.egg-memory', 'state.jsonl');
    const handlesFile = path.join(projectRoot, '.egg-memory', 'handles.json');

    // 1. Reject prose metric in `egg_init` before creating state.jsonl
    const badInitMetric = await callExpectError(tools, ctx, 'egg_init', {
      root_idea: 'fleet_v51',
      slas: [{ metric: 'tests_passed=50 (fresh run)', min_lo: 1, max_hi: 100 }],
    });
    assert.match(badInitMetric, /must be a short identifier.*put commentary in "notes" instead/);
    assert.ok(!existsSync(stateFile), 'bad metric in egg_init must not create state.jsonl');

    // 2. Valid init + workflow
    await call(tools, ctx, 'egg_init', {
      root_idea: 'fleet_v51',
      specs: [
        { name: 'mock_fleet', dom: 'Unit', cod: 'FleetEnv' },
        { name: 'fleet_arch__conflict_outer', dom: 'Unit', cod: 'WrongCod' },
      ],
      slas: [{ metric: 'tests_passed', min_lo: 1, max_hi: 1000 }],
    });
    await call(tools, ctx, 'egg_plan_workflow', {
      steps: [
        { kind: 'best_of', choice: 'fleet_arch', slot: 'best_fleet', metric: 'tests_passed', dir: 'max' },
      ],
    });

    // 3. Reject conflicting outer spec or stage name duplicating outer tag without corrupting state.jsonl
    const snapBeforeOuterErrs = readFileSync(stateFile, 'utf8');
    const conflictOuterErr = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'fleet_arch',
      approach_id: 'conflict_outer',
      shared_deps: ['mock_fleet'],
      stages: [{ name: 'co_stage', dom: 'FleetEnv', cod: 'FleetOut' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(conflictOuterErr, /outer contender spec "fleet_arch__conflict_outer" conflicts/);

    const dupOuterErr = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'fleet_arch',
      approach_id: 'dup_stage',
      stages: [{ name: 'fleet_arch__dup_stage', dom: 'Unit', cod: 'FleetOut' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(dupOuterErr, /outer contender spec "fleet_arch__dup_stage" cannot duplicate/);

    const badSlaMetric = await callExpectError(tools, ctx, 'egg_plan', {
      action: 'set_sla',
      metric: 'p99 latency (ms)',
      min_lo: 0,
      max_hi: 100,
    });
    assert.match(badSlaMetric, /must be a short identifier/);

    const badCheckMetric = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'fleet_arch',
      approach_id: 'bad_metric',
      shared_deps: ['mock_fleet'],
      stages: [{ name: 'bm_stage', dom: 'FleetEnv', cod: 'FleetOut' }],
      sla_checks: [{ metric: 'tests passed >= 10', op: 'ge', value: 10 }],
    });
    assert.match(badCheckMetric, /must be a short identifier/);

    const badObsMetric = await callExpectError(tools, ctx, 'egg_observe', {
      action: 'observe_ext',
      term: 'spec:mock_fleet',
      metric: 'score=100 (verified)',
      lo: 100,
      hi: 100,
    });
    assert.match(badObsMetric, /must be a short identifier/);

    assert.equal(readFileSync(stateFile, 'utf8'), snapBeforeOuterErrs, 'rejected calls must not corrupt state.jsonl');

    // 4. Register two staged contenders -> verify flat outer spec + DecomposeSpec + handle label formatting
    const sidecarOut = await call(tools, ctx, 'egg_add_contender', {
      choice: 'fleet_arch',
      approach_id: 'sidecar',
      shared_deps: ['mock_fleet'],
      stages: [
        { name: 'sc_cfg', dom: 'FleetEnv', cod: 'SidecarCfg' },
        { name: 'sc_run', dom: 'SidecarCfg', cod: 'FleetOut' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(sidecarOut, /implements: "spec:fleet_arch__sidecar"/);
    assert.match(
      sidecarOut,
      /`contender:fleet_arch:sidecar` \(integrate\/cap only — lease `leaf:\*` to build, implements: `spec:fleet_arch__sidecar`, type: `Unit -> FleetOut`\)/
    );

    await call(tools, ctx, 'egg_add_contender', {
      choice: 'fleet_arch',
      approach_id: 'proxy',
      shared_deps: ['mock_fleet'],
      stages: [
        { name: 'px_cfg', dom: 'FleetEnv', cod: 'ProxyCfg' },
        { name: 'px_run', dom: 'ProxyCfg', cod: 'FleetOut' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });

    const stateJsonl = readFileSync(stateFile, 'utf8');
    assert.match(stateJsonl, /"event":"DefineSpec","name":"fleet_arch__sidecar"/);
    assert.match(stateJsonl, /"event":"DecomposeSpec","spec_name":"fleet_arch__sidecar"/);

    const handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.equal(handles['contender:fleet_arch:sidecar']?.implements, 'spec:fleet_arch__sidecar');
    assert.equal(handles['contender:fleet_arch:sidecar']?.staged, true);

    const snapHandles = await call(tools, ctx, 'egg_next_step');
    assert.ok(snapHandles.length <= 1500, `snapshot with staged handles exceeded 1500 chars: ${snapHandles.length}`);
    assert.match(
      snapHandles,
      /- `contender:fleet_arch:sidecar` \(integrate\/cap only — lease `leaf:\*` to build, implements: `spec:fleet_arch__sidecar`, type: `Unit -> FleetOut`\)/
    );

    // 5. `egg_submit` with implements=null + typed dom/cod while leaves open -> emits ⚠️ reminder!
    const warnLeaves = await call(tools, ctx, 'egg_submit', {
      id: 'oops_missing_impl_leaf',
      author: 'builder',
      dom: 'Unit',
      cod: 'FleetEnv',
    });
    assert.match(warnLeaves, /⚠️ Registered `oops_missing_impl_leaf` with implements=null while leaves\/integrate are open\./);

    // Untyped exploration/report artifact with implements=null must NOT emit ⚠️ reminder!
    const noWarnReport = await call(tools, ctx, 'egg_submit', {
      id: 'notes_report_v1',
      author: 'explorer',
    });
    assert.doesNotMatch(noWarnReport, /⚠️/);

    // 6. Prove all leaves of `sidecar` and `proxy` (testing `leaf:` handle shortcut on `egg_submit` too!)
    await call(tools, ctx, 'egg_submit', {
      id: 'mock_fleet_v1',
      author: 'builder',
      dom: 'Unit',
      cod: 'FleetEnv',
      implements: 'leaf:mock_fleet',
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'mock_fleet_v1', actor: 'critic' });

    for (const [id, spec, dom, cod, parent] of [
      ['sc_cfg_v1', 'spec:sc_cfg', 'FleetEnv', 'SidecarCfg', 'mock_fleet_v1'],
      ['sc_run_v1', 'spec:sc_run', 'SidecarCfg', 'FleetOut', 'sc_cfg_v1'],
      ['px_cfg_v1', 'spec:px_cfg', 'FleetEnv', 'ProxyCfg', 'mock_fleet_v1'],
      ['px_run_v1', 'spec:px_run', 'ProxyCfg', 'FleetOut', 'px_cfg_v1'],
    ]) {
      await call(tools, ctx, 'egg_submit', {
        id,
        author: 'builder',
        dom,
        cod,
        implements: spec,
        uses: [{ parent }],
      });
      await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: id, actor: 'critic' });
    }

    // 7. `egg_submit` with implements=null + typed dom/cod while integrate open -> emits ⚠️ reminder!
    const warnIntegrate = await call(tools, ctx, 'egg_submit', {
      id: 'oops_missing_impl_int',
      author: 'builder',
      dom: 'Unit',
      cod: 'FleetOut',
    });
    assert.match(warnIntegrate, /⚠️ Registered `oops_missing_impl_int` with implements=null while leaves\/integrate are open\./);

    // 8. Integrate `sidecar` with flat `implements: "spec:fleet_arch__sidecar"`
    await call(tools, ctx, 'egg_submit', {
      id: 'sidecar_v1',
      author: 'builder',
      dom: 'Unit',
      cod: 'FleetOut',
      implements: 'spec:fleet_arch__sidecar',
      uses: [{ parent: 'mock_fleet_v1' }, { parent: 'sc_cfg_v1' }, { parent: 'sc_run_v1' }],
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'sidecar_v1', actor: 'critic' });

    // `eval_perf` rejects prose metric cleanly WITHOUT corrupting state.jsonl!
    const snapBeforeBadEval = readFileSync(stateFile, 'utf8');
    const badEvalErr = await callExpectError(tools, ctx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'sidecar_v1',
      metric: 'tests_passed=50 (fresh run)',
      lo: 50,
      hi: 50,
      actor: 'critic',
    });
    assert.match(badEvalErr, /eval_perf: metric "tests_passed=50 \(fresh run\)" must be a short identifier.*put commentary in "notes" instead/);
    assert.equal(readFileSync(stateFile, 'utf8'), snapBeforeBadEval, 'bad eval_perf metric must not corrupt state.jsonl');

    // `eval_perf` accepts clean identifier + optional `notes`!
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'sidecar_v1',
      metric: 'tests_passed',
      lo: 50,
      hi: 50,
      notes: 'fresh run',
      actor: 'critic',
    });

    // 9. Integrate `proxy` via handle shortcut `implements: "contender:fleet_arch:proxy"`!
    await call(tools, ctx, 'egg_submit', {
      id: 'proxy_v1',
      author: 'builder',
      dom: 'Unit',
      cod: 'FleetOut',
      implements: 'contender:fleet_arch:proxy',
      uses: [{ parent: 'mock_fleet_v1' }, { parent: 'px_cfg_v1' }, { parent: 'px_run_v1' }],
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'proxy_v1', actor: 'critic' });
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'proxy_v1',
      metric: 'tests_passed',
      lo: 42,
      hi: 42,
      notes: 'baseline run',
      actor: 'critic',
    });

    // 10. Close choice -> sidecar_v1 wins (50 > 42) and Root = Done!
    const sDone = await call(tools, ctx, 'egg_close', { action: 'close_choice', choice: 'fleet_arch' });
    assert.match(sDone, /"best_fleet": "sidecar_v1"/);
    assert.match(sDone, /Root status : \*\*Done\*\*/);
    assert.ok(sDone.length <= 1500, `snapshot exceeded 1500 chars: ${sDone.length}`);

    console.log('PASS [Suite 4]: v5.1 dogfood regressions (flat outer spec, handle shortcuts, implements=null warning, strict metrics + notes, staged labels; snapshot:', sDone.length, 'chars)');
  } finally {
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 5: v6 Upgrades (Handle Pruning, Non-Starving nextStepWithHandles,
//          Post-Compaction State Card, Compact Reject Spill, Harness Oracle Gate,
//          Size Advisory, TagExploreArtifact, RegisterInterface/egg_interfaces,
//          RetractArtifact, SupersedePlan)
// ============================================================================
async function testV6Upgrades() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v6-'));

  try {
    const { pi, tools, sentMessages } = makeMockPi();
    const idleCtx = { cwd: projectRoot, hasUI: false, isIdle: () => true };
    const busyCtx = { cwd: projectRoot, hasUI: false, isIdle: () => false };
    pi._handlers.get('session_start')?.({}, idleCtx);

    const stateFile = path.join(projectRoot, '.egg-memory', 'state.jsonl');
    const handlesFile = path.join(projectRoot, '.egg-memory', 'handles.json');
    const harnessesFile = path.join(projectRoot, '.egg-memory', 'harnesses.json');
    const interfacesFile = path.join(projectRoot, '.egg-memory', 'interfaces.json');

    // 1. Init with specs and SLAs
    await call(tools, idleCtx, 'egg_init', {
      root_idea: 'v6_lifecycle_goal',
      specs: [
        { name: 'shared_core', dom: 'Unit', cod: 'Core' },
        { name: 'coarse_spec', dom: 'Unit', cod: 'Final' },
      ],
      slas: [{ metric: 'tests_passed', min_lo: 1, max_hi: 1000 }],
    });

    // 2. Plan v1 -> supersede via egg_plan_workflow(supersedes_plan_id) -> verify old handles pruned!
    await call(tools, idleCtx, 'egg_plan_workflow', {
      plan_id: 'plan_v1',
      steps: [
        { kind: 'explore', topic: 'stale_topic_v1' },
        { kind: 'refine', term: 'spec:coarse_spec' },
      ],
    });
    let handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.equal(handles._active_plan, 'plan_v1');
    assert.ok('explore:stale_topic_v1' in handles);

    await call(tools, idleCtx, 'egg_plan_workflow', {
      plan_id: 'plan_v2',
      supersedes_plan_id: 'plan_v1',
      steps: [
        { kind: 'explore', topic: 'active_topic_v2' },
        { kind: 'best_of', choice: 'arch_v2', slot: 'best_arch', metric: 'tests_passed', dir: 'max' },
        { kind: 'want_dep', term: 'spec:coarse_spec', slot: 'best_arch' },
      ],
    });
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.equal(handles._active_plan, 'plan_v2');
    assert.ok(!('explore:stale_topic_v1' in handles), 'old plan_v1 handles must be pruned on supersede');
    assert.ok('explore:active_topic_v2' in handles);

    // 3. `egg_submit({ topic })` batches TagExploreArtifact -> pass_critic auto-closes Explore & prunes handle!
    await call(tools, idleCtx, 'egg_submit', {
      id: 'exp_report_v2',
      author: 'explorer',
      kind: 'report',
      topic: 'active_topic_v2',
    });
    const sAfterTopicPass = await call(tools, idleCtx, 'egg_verify', {
      action: 'pass_critic',
      art_id: 'exp_report_v2',
      actor: 'critic',
    });
    assert.doesNotMatch(sAfterTopicPass, /^- explore\s*:/m, 'TagExploreArtifact + pass_critic should auto-close Explore');
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.ok(!('explore:active_topic_v2' in handles), 'proven explore handle must be pruned');

    // 4. `egg_add_contender` with oversized stage triggers non-blocking size advisory!
    const advContender = await call(tools, idleCtx, 'egg_add_contender', {
      choice: 'arch_v2',
      approach_id: 'alpha',
      shared_deps: ['shared_core'],
      stages: [
        { name: 'alpha_s1', dom: 'Core', cod: 'MidA', brief_chars: 4500, files: 6, loc_estimate: 520 },
        { name: 'alpha_s2', dom: 'MidA', cod: 'Final' },
      ],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(advContender, /Advisory \(egg_decompose\):.*alpha_s1.*brief_chars=4500>4000.*files=6>4.*loc_estimate=520>400/);

    await call(tools, idleCtx, 'egg_add_contender', {
      choice: 'arch_v2',
      approach_id: 'beta',
      shared_deps: ['shared_core'],
      stages: [{ name: 'beta_s1', dom: 'Core', cod: 'Final' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });

    // 5. `cap_branch` hides handle from snapshot while keeping it resolvable; `uncap_branch` restores it!
    const sCapped = await call(tools, idleCtx, 'egg_close', {
      action: 'cap_branch',
      target: 'contender:arch_v2:beta',
    });
    assert.doesNotMatch(sCapped, /`contender:arch_v2:beta`/, 'capped handle must be hidden from Lease Handles');
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.equal(handles['contender:arch_v2:beta']?.capped, true);

    const sUncapped = await call(tools, idleCtx, 'egg_close', {
      action: 'uncap_branch',
      target: 'contender:arch_v2:beta',
    });
    assert.match(sUncapped, /`contender:arch_v2:beta`/, 'uncapped handle must reappear in Lease Handles');

    // 6. `egg_decompose` size advisory (non-blocking)
    const advDecomp = await call(tools, idleCtx, 'egg_decompose', {
      spec_name: 'alpha_s1',
      stages: [
        { name: 'alpha_s1_a', dom: 'Core', cod: 'SubMid', loc_estimate: 450 },
        { name: 'alpha_s1_b', dom: 'SubMid', cod: 'MidA' },
      ],
    });
    assert.match(advDecomp, /Advisory \(egg_decompose\):.*alpha_s1_a.*loc_estimate=450>400/);

    // 7. `egg_submit({ exports, brief_chars })` + `egg_interfaces` (unproven vs proven) + leaf handle pruning!
    // Post-submit no longer spams `Advisory (egg_decompose)` clutter after code is already written.
    const advSubmit = await call(tools, idleCtx, 'egg_submit', {
      id: 'shared_core_v1',
      author: 'builder',
      dom: 'Unit',
      cod: 'Core',
      implements: 'spec:shared_core',
      brief_chars: 4200,
      exports: [
        { file: 'src/core.mjs', symbols: ['initCore', 'CoreCtx'], signature: 'initCore(): CoreCtx' },
      ],
    });
    assert.doesNotMatch(advSubmit, /Advisory \(egg_decompose\):/, 'egg_submit must not spam post-submit size advisory');

    const ifacesBefore = await call(tools, idleCtx, 'egg_interfaces');
    assert.match(ifacesBefore, /No proven interfaces/);
    const ifacesDraft = await call(tools, idleCtx, 'egg_interfaces', { include_unproven: true });
    assert.match(ifacesDraft, /shared_core.*src\/core\.mjs.*initCore, CoreCtx/);

    await call(tools, idleCtx, 'egg_verify', { action: 'pass_both', art_id: 'shared_core_v1', actor: 'critic' });
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.ok(!('leaf:shared_core' in handles), 'proven leaf:shared_core handle must be pruned');

    const ifacesProven = await call(tools, idleCtx, 'egg_interfaces', { spec: 'spec:shared_core' });
    assert.match(ifacesProven, /shared_core.*proven.*src\/core\.mjs.*initCore, CoreCtx/);
    assert.ok(ifacesProven.length <= 1500);

    // 8. `egg_verify(reject)` > 120-char feedback spill + <= 120-char cap in state.jsonl!
    const longFeedback =
      'The implementation has multiple critical issues: ' +
      '1) missing boundary check on empty array input, ' +
      '2) unhandled promise rejection in retry loop, ' +
      '3) race condition when two workers flush concurrently.';
    assert.ok(longFeedback.length > 120);
    await call(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'shared_core_v1',
      target: 'spec:shared_core',
      feedback: longFeedback,
    });
    const spillFile = path.join(projectRoot, '.egg-memory', 'rejections', 'shared_core_v1.md');
    assert.ok(existsSync(spillFile), 'long rejection feedback must spill to .egg-memory/rejections/<art_id>.md');
    assert.match(readFileSync(spillFile, 'utf8'), /race condition when two workers flush concurrently/);
    const rejectLine = readFileSync(stateFile, 'utf8')
      .trim()
      .split('\n')
      .map((l) => JSON.parse(l))
      .find((e) => e.event === 'RejectReview' && e.art_id === 'shared_core_v1');
    assert.ok(rejectLine, 'RejectReview event must be recorded in state.jsonl');
    assert.ok(
      rejectLine.feedback.length <= 120,
      `RejectReview.feedback exceeded 120 chars: ${rejectLine.feedback.length} (${rejectLine.feedback})`
    );
    assert.match(rejectLine.feedback, /\[.egg-memory\/rejections\/shared_core_v1\.md\]$/);

    // Custom report_path spill
    const customReport = '.egg-memory/rejections/custom_report.md';
    await call(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'shared_core_v1',
      target: 'spec:shared_core',
      feedback: longFeedback,
      report_path: customReport,
    });
    assert.ok(existsSync(path.join(projectRoot, customReport)));

    // 9. Harness Oracle Feasibility Gate
    await call(tools, idleCtx, 'egg_submit', {
      id: 'bench_harness_v1',
      author: 'builder',
      kind: 'harness',
    });
    let harnesses = JSON.parse(readFileSync(harnessesFile, 'utf8'));
    assert.equal(harnesses.bench_harness_v1?.oracle_verified, false);

    const oracleGateErr = await callExpectError(tools, idleCtx, 'egg_verify', {
      action: 'pass_both',
      art_id: 'bench_harness_v1',
      actor: 'critic',
    });
    assert.match(oracleGateErr, /oracle_verified: true/);

    await call(tools, idleCtx, 'egg_verify', {
      action: 'pass_both',
      art_id: 'bench_harness_v1',
      actor: 'critic',
      oracle_verified: true,
      oracle_evidence: 'verified all SLA bounds satisfiable on baseline fixture',
    });
    harnesses = JSON.parse(readFileSync(harnessesFile, 'utf8'));
    assert.equal(harnesses.bench_harness_v1?.oracle_verified, true);
    const stateTextAfterOracle = readFileSync(stateFile, 'utf8');
    assert.match(stateTextAfterOracle, /"claim":"oracle_feasible:bench_harness_v1"/);

    // 10. Non-starving `nextStepWithHandles` under heavy contender/handle load
    for (let i = 1; i <= 8; i++) {
      await call(tools, idleCtx, 'egg_add_contender', {
        choice: 'arch_v2',
        approach_id: `stress_${i}`,
        dom: 'Unit',
        cod: 'Final',
        sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
      });
    }
    const snapHeavy = await call(tools, idleCtx, 'egg_next_step');
    assert.ok(snapHeavy.length <= 1500, `heavy snapshot exceeded 1500 chars: ${snapHeavy.length}`);
    assert.match(snapHeavy, /## Lease Handles \(for egg_lease target\)/, 'Lease Handles section must NEVER be starved');

    // 11. Zero-Token Post-Compaction State Card (immediate idle + Turn-0 mid-loop `context` hook + env guard)
    // 11a. Idle `/compact` with `pi.sendMessage` -> delivers IMMEDIATELY right after compaction, no duplicate message on context/before_agent_start
    await pi._handlers.get('session_compact')?.({ reason: 'manual' }, idleCtx);
    assert.equal(sentMessages.length, 1, 'idle session_compact with sendMessage must deliver immediately');
    assert.equal(sentMessages[0].opts?.triggerTurn, false);
    assert.equal(sentMessages[0].msg?.customType, 'egg-memory:state-card');
    assert.equal(sentMessages[0].msg?.display, false);
    assert.ok(sentMessages[0].msg.content.length <= 1500, `state card exceeded 1500 chars: ${sentMessages[0].msg.content.length}`);
    assert.match(sentMessages[0].msg.content, /Guardrail: Stay in coordinator role/);
    assert.match(sentMessages[0].msg.content, /Proven Interfaces:.*shared_core/);
    assert.match(sentMessages[0].msg.content, /## Lease Handles/);
    const afterIdleCtxHook = await pi._handlers.get('context')?.({ messages: [] }, idleCtx);
    assert.equal(afterIdleCtxHook, undefined, 'context hook must NOT double-inject after immediate idle sendMessage');
    const afterIdleCompact = await pi._handlers.get('before_agent_start')?.({}, idleCtx);
    assert.equal(afterIdleCompact?.message, undefined, 'before_agent_start must NOT double-inject state card after immediate sendMessage');

    // 11b. Mid-loop compaction -> queues pendingCompactCard (NO steer sendMessage), delivers on Turn 0 via `context` hook!
    await pi._handlers.get('session_compact')?.({ reason: 'threshold' }, busyCtx);
    assert.equal(sentMessages.length, 1, 'mid-loop session_compact must NOT send steer message via pi.sendMessage');
    const ctxTurn0 = await pi._handlers.get('context')?.({ messages: [{ role: 'user', content: 'continue' }] }, busyCtx);
    assert.ok(Array.isArray(ctxTurn0?.messages) && ctxTurn0.messages.length === 2, 'context hook must deliver Turn-0 state card');
    const injectedCard = ctxTurn0.messages[1];
    assert.equal(injectedCard.role, 'custom');
    assert.equal(injectedCard.customType, 'egg-memory:state-card');
    assert.equal(injectedCard.display, false);
    assert.ok(injectedCard.content[0].text.length <= 1500);
    assert.equal(await pi._handlers.get('context')?.({ messages: [] }, busyCtx), undefined, 'no duplicate on subsequent context hook');
    const afterMidLoop = await pi._handlers.get('before_agent_start')?.({}, busyCtx);
    assert.equal(afterMidLoop?.message, undefined, 'no double injection on before_agent_start after Turn-0 context card');

    // 11c. Env guard `EGG_DISABLE_COMPACT_CARD=1`
    process.env.EGG_DISABLE_COMPACT_CARD = '1';
    await pi._handlers.get('session_compact')?.({ reason: 'threshold' }, busyCtx);
    await pi._handlers.get('session_compact')?.({ reason: 'manual' }, idleCtx);
    const disabledCtx = await pi._handlers.get('context')?.({ messages: [] }, busyCtx);
    const disabledTurn = await pi._handlers.get('before_agent_start')?.({}, idleCtx);
    delete process.env.EGG_DISABLE_COMPACT_CARD;
    assert.equal(sentMessages.length, 1, 'EGG_DISABLE_COMPACT_CARD=1 must suppress sendMessage');
    assert.equal(disabledCtx, undefined, 'EGG_DISABLE_COMPACT_CARD=1 must suppress context hook card');
    assert.equal(disabledTurn?.message, undefined, 'EGG_DISABLE_COMPACT_CARD=1 must suppress before_agent_start card');

    // 12. `egg_observe(retract)` emits RetractArtifact + cleans interfaces.json and harnesses.json
    await call(tools, idleCtx, 'egg_observe', {
      action: 'retract',
      art_id: 'bench_harness_v1',
      reason: 'superseded by v2 harness',
    });
    harnesses = JSON.parse(readFileSync(harnessesFile, 'utf8'));
    assert.ok(!('bench_harness_v1' in harnesses), 'retract must clean harnesses.json');

    await call(tools, idleCtx, 'egg_observe', {
      action: 'retract',
      art_id: 'shared_core_v1',
      reason: 'retracted for redesign',
    });
    const ifacesAfterRetract = JSON.parse(readFileSync(interfacesFile, 'utf8'));
    assert.ok(!('shared_core_v1' in ifacesAfterRetract), 'retract must clean interfaces.json');

    // 13. `egg_close(close_choice)` prunes choice contenders + exclusive leaves
    await call(tools, idleCtx, 'egg_submit', {
      id: 'beta_v1',
      author: 'builder',
      dom: 'Unit',
      cod: 'Final',
      implements: 'spec:arch_v2__beta',
    });
    await call(tools, idleCtx, 'egg_verify', { action: 'pass_both', art_id: 'beta_v1', actor: 'critic' });
    await call(tools, idleCtx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'beta_v1',
      metric: 'tests_passed',
      lo: 10,
      hi: 10,
      actor: 'critic',
    });
    const snapAfterClose = await call(tools, idleCtx, 'egg_close', { action: 'close_choice', choice: 'arch_v2' });
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    const archContenders = Object.entries(handles).filter(([k]) => k.startsWith('contender:arch_v2:'));
    assert.ok(archContenders.length > 0, 'close_choice retains contender goal mappings for post-close cap_branch');
    assert.ok(archContenders.every(([, v]) => v?.closed === true), 'close_choice must mark choice contender handles closed=true');
    const leaseHandlesAfterClose = snapAfterClose.split('## Lease Handles (for egg_lease target)')[1] || '';
    assert.doesNotMatch(leaseHandlesAfterClose, /`contender:arch_v2:/, 'closed contender handles must be hidden from active Lease Handles');
    assert.ok(!('leaf:alpha_s2' in handles), 'close_choice must prune exclusive leaf handles');

    // 14. `egg_plan(supersede_plan)` emits SupersedePlan + prunes old plan handles
    await call(tools, idleCtx, 'egg_plan', {
      action: 'supersede_plan',
      old_plan_id: 'plan_v2',
      new_plan_id: 'plan_v3',
    });
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.equal(handles._active_plan, 'plan_v3');
    assert.ok(!('want_dep:best_arch' in handles), 'supersede_plan must prune old plan_v2 handles');

    console.log('PASS [Suite 5]: v6 upgrades (handle pruning, non-starving next-step, post-compact state card, reject spill, oracle gate, size advisory, topic/exports/egg_interfaces, retract, supersede_plan)');
  } finally {
    delete process.env.EGG_DISABLE_COMPACT_CARD;
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 6: Self-Contained q-fleet-egg 235-Event Replay + Zero Handle Starvation
// ============================================================================
async function testQFleetReplayHandlesZeroStarvation() {
  const qFleetFixturePath = path.resolve(EXT_DIR, '../../tests/fixtures/q_fleet_235.jsonl');
  assert.ok(existsSync(qFleetFixturePath), `missing self-contained fixture: ${qFleetFixturePath}`);

  const allLines = readFileSync(qFleetFixturePath, 'utf8')
    .split('\n')
    .map((l) => l.trim())
    .filter(Boolean);
  assert.equal(allLines.length, 235, `expected 235 events in q_fleet_235.jsonl, got ${allLines.length}`);

  const realisticHandles = {
    'explore:spread_algorithm': { goal: { Explore: 'spread_algorithm' }, topic: 'spread_algorithm' },
    'explore:live_control_plane': { goal: { Explore: 'live_control_plane' }, topic: 'live_control_plane' },
    'explore:honest_integration': { goal: { Explore: 'honest_integration' }, topic: 'honest_integration' },
    'contender:fleet_arch:cp_dp_scheduler': {
      goal: { RefineTerm: { SpecAtom: 'fleet_arch__cp_dp_scheduler' } },
      implements: 'spec:fleet_arch__cp_dp_scheduler',
      dom: 'Unit',
      cod: 'FleetSystem',
      staged: true,
    },
    'contender:fleet_arch:native_plugin': {
      goal: { RefineTerm: { SpecAtom: 'fleet_arch__native_plugin' } },
      implements: 'spec:fleet_arch__native_plugin',
      dom: 'Unit',
      cod: 'FleetSystem',
      staged: true,
    },
    'contender:fleet_arch:sidecar_proxy': {
      goal: { RefineTerm: { SpecAtom: 'fleet_arch__sidecar_proxy' } },
      implements: 'spec:fleet_arch__sidecar_proxy',
      dom: 'Unit',
      cod: 'FleetSystem',
      staged: true,
    },
    'leaf:fleet_control_plane': {
      goal: { RefineTerm: { SpecAtom: 'fleet_control_plane' } },
      implements: 'spec:fleet_control_plane',
      dom: 'Unit',
      cod: 'ControlPlane',
    },
    'leaf:streaming_admission_plane': {
      goal: { RefineTerm: { SpecAtom: 'streaming_admission_plane' } },
      implements: 'spec:streaming_admission_plane',
      dom: 'ControlPlane',
      cod: 'AdmissionPlane',
    },
    'leaf:litellm_bridge': {
      goal: { RefineTerm: { SpecAtom: 'litellm_bridge' } },
      implements: 'spec:litellm_bridge',
      dom: 'AdmissionPlane',
      cod: 'FleetSystem',
    },
    'leaf:mock_fleet': {
      goal: { RefineTerm: { SpecAtom: 'mock_fleet' } },
      implements: 'spec:mock_fleet',
      dom: 'Unit',
      cod: 'MockFleet',
    },
    'leaf:fleet_poller': {
      goal: { RefineTerm: { SpecAtom: 'fleet_poller' } },
      implements: 'spec:fleet_poller',
      dom: 'MockFleet',
      cod: 'FleetSnapshot',
    },
    'leaf:fleet_policy': {
      goal: { RefineTerm: { SpecAtom: 'fleet_policy' } },
      implements: 'spec:fleet_policy',
      dom: 'FleetSnapshot',
      cod: 'RoutingPolicy',
    },
    'leaf:plugin_admission': {
      goal: { RefineTerm: { SpecAtom: 'plugin_admission' } },
      implements: 'spec:plugin_admission',
      dom: 'RoutingPolicy',
      cod: 'FleetSystem',
    },
  };
  const handleCount = Object.keys(realisticHandles).filter((k) => !k.startsWith('_')).length;
  assert.ok(handleCount >= 10, `expected 10+ realistic handles, got ${handleCount}`);

  const checkpoints = [140, 156, 187, 213, 214, 235];
  let handlesStarved = 0;
  let leavesStarved = 0;
  let integrateStarved = 0;
  let maxLen = 0;

  for (const k of checkpoints) {
    const tmpRoot = mkdtempSync(path.join(os.tmpdir(), `egg-mind-pi-qfleet-k${k}-`));
    try {
      const memDir = path.join(tmpRoot, '.egg-memory');
      mkdirSync(memDir, { recursive: true });
      writeFileSync(path.join(memDir, 'state.jsonl'), `${allLines.slice(0, k).join('\n')}\n`, 'utf8');
      writeFileSync(path.join(memDir, 'handles.json'), JSON.stringify(realisticHandles, null, 2), 'utf8');

      const { pi, tools } = makeMockPi();
      const ctx = { cwd: tmpRoot, hasUI: false };
      pi._handlers.get('session_start')?.({}, ctx);

      // Production 1500-char budget call
      const snap = await call(tools, ctx, 'egg_next_step');
      assert.ok(snap.length <= 1500, `k=${k}: egg_next_step exceeded 1500 chars (${snap.length})`);
      if (snap.length > maxLen) maxLen = snap.length;

      if (!/## Lease Handles \(for egg_lease target\)/.test(snap)) {
        handlesStarved += 1;
      }
      // At all 6 checkpoints (140, 156, 187, 213, 214, 235) leaves are active; at 187, 213, 214, 235 integrate is active
      if (!/^- leaves\s*:/m.test(snap)) {
        leavesStarved += 1;
      }
      if ([187, 213, 214, 235].includes(k) && !/^- integrate\s*:/m.test(snap)) {
        integrateStarved += 1;
      }

      if (k === 187) {
        // Verify SLA failures are surfaced directly inside the 1,500-char snapshot at checkpoint 187
        assert.match(snap, /## SLAs/, 'k=187: expected ## SLAs in 1500-char snapshot');
        assert.match(snap, /FAIL /, 'k=187: expected SLA FAIL entries in 1500-char snapshot at checkpoint 187');
      }
      if (k === 213) {
        assert.match(snap, /\[sig-mismatch\]/, 'k=213: expected [sig-mismatch] surfaced in 1500-char snapshot');
      }
      if (k === 214) {
        assert.match(snap, /## Protocol Errors/, 'k=214: expected ## Protocol Errors in 1500-char snapshot');
        assert.match(snap, /\[inactive-goal-lease\]/, 'k=214: expected [inactive-goal-lease] proto-error at checkpoint 214');
      }
    } finally {
      clearSubzeroEnv();
      rmSync(tmpRoot, { recursive: true, force: true });
    }
  }

  assert.equal(handlesStarved, 0, `Lease Handles starved at ${handlesStarved} checkpoints`);
  assert.equal(leavesStarved, 0, `- leaves starved at ${leavesStarved} checkpoints`);
  assert.equal(integrateStarved, 0, `- integrate starved at ${integrateStarved} checkpoints`);
  console.log(
    `PASS [Suite 6]: q_fleet_235.jsonl checkpoints [${checkpoints.join(', ')}] with ${handleCount} handles -> 0% Lease Handles / leaves / integrate starvation (max ${maxLen}/1500 chars), proto-error@214 & SLA FAIL@187 verified`
  );
}

// ============================================================================
// Suite 7: v0.6.1 Fixes (Reject Auto-Infer & Explore FlagFlaw & No-Clobber Spill,
//          Submit Auto-Inherit dom/cod, Immediate Compaction Card + Fallback,
//          Frontier Leaf Handle Prioritization, Clear egg_decompose Signature Error,
//          Retract Restores Pruned leaf:* and explore:* Handles)
// ============================================================================
async function testV061Fixes() {
  const pkg = JSON.parse(readFileSync(path.join(EXT_DIR, 'package.json'), 'utf8'));
  assert.equal(pkg.version, '0.7.1', 'package.json version must be 0.7.1');
  assert.deepEqual(pkg.pi, { extensions: ['./index.mjs'], skills: ['../../skills'] });

  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v061-'));
  try {
    const { pi, tools, sentMessages } = makeMockPi();
    const idleCtx = { cwd: projectRoot, hasUI: false, isIdle: () => true };
    const busyCtx = { cwd: projectRoot, hasUI: false, isIdle: () => false };
    pi._handlers.get('session_start')?.({}, idleCtx);

    const stateFile = path.join(projectRoot, '.egg-memory', 'state.jsonl');
    const handlesFile = path.join(projectRoot, '.egg-memory', 'handles.json');
    const rejectionsDir = path.join(projectRoot, '.egg-memory', 'rejections');

    const readEvents = () =>
      readFileSync(stateFile, 'utf8')
        .trim()
        .split('\n')
        .filter(Boolean)
        .map((l) => JSON.parse(l));

    // Setup workflow with Explore + OpenBestOf + staged contender sharing `mock_fleet`
    await call(tools, idleCtx, 'egg_init', {
      root_idea: 'v061_goal',
      specs: [
        { name: 'mock_fleet', dom: 'Unit', cod: 'FleetEnv' },
        { name: 'router_stage', dom: 'FleetEnv', cod: 'FleetOut' },
      ],
      slas: [{ metric: 'tests_passed', min_lo: 1, max_hi: 1000 }],
    });
    await call(tools, idleCtx, 'egg_plan_workflow', {
      plan_id: 'plan_061',
      steps: [
        { kind: 'explore', topic: 'telemetry_and_engines' },
        { kind: 'best_of', choice: 'fleet_arch', slot: 'best_fleet', metric: 'tests_passed', dir: 'max' },
      ],
    });

    // --- Fix #1a: Reject Explore report WITHOUT target (auto-infers Explore -> FlagFlaw, Explore stays open!) ---
    await call(tools, idleCtx, 'egg_submit', {
      id: 'exp_telemetry_v1',
      author: 'explorer',
      kind: 'report',
      topic: 'telemetry_and_engines',
    });
    const sAfterExpReject = await call(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'exp_telemetry_v1',
      feedback: 'Missing live p99 latency breakdown across engine backends',
    });
    assert.match(sAfterExpReject, /^- explore\s*:.*telemetry_and_engines/m, 'Explore topic must stay open after rejection');
    const expFlawEv = readEvents().find((e) => e.event === 'FlagFlaw' && e.art_id === 'exp_telemetry_v1');
    assert.ok(expFlawEv, 'rejecting an Explore report without target must emit FlagFlaw');
    assert.equal(expFlawEv.facet, '*');
    assert.match(expFlawEv.reason, /Missing live p99 latency breakdown/);

    // Also test explicit `target: "explore:telemetry_and_engines"` on a second untagged draft report
    await call(tools, idleCtx, 'egg_submit', {
      id: 'exp_telemetry_v1b',
      author: 'explorer',
      kind: 'report',
    });
    const sAfterExplicitExpReject = await call(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'exp_telemetry_v1b',
      target: 'explore:telemetry_and_engines',
      feedback: 'Still missing queue depth telemetry',
    });
    assert.match(sAfterExplicitExpReject, /^- explore\s*:.*telemetry_and_engines/m);
    assert.ok(
      readEvents().some((e) => e.event === 'FlagFlaw' && e.art_id === 'exp_telemetry_v1b' && e.facet === '*'),
      'reject with target="explore:<topic>" must emit FlagFlaw'
    );

    // Close Explore with a revised v2 report so OpenBestOf opens
    await call(tools, idleCtx, 'egg_submit', {
      id: 'exp_telemetry_v2',
      author: 'explorer',
      kind: 'report',
      topic: 'telemetry_and_engines',
    });
    await call(tools, idleCtx, 'egg_verify', {
      action: 'pass_critic',
      art_id: 'exp_telemetry_v2',
      actor: 'critic',
    });

    // Register staged contender sharing `mock_fleet`
    await call(tools, idleCtx, 'egg_add_contender', {
      choice: 'fleet_arch',
      approach_id: 'alpha',
      shared_deps: ['mock_fleet'],
      stages: [{ name: 'alpha_engine', dom: 'FleetEnv', cod: 'FleetOut' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });

    // --- Fix #1b: Validation BEFORE writing spill files (zero spill files on failed reject!) ---
    const longRejectMsg =
      'Detailed critic rejection report that definitely exceeds one hundred and twenty characters so it would normally trigger a spill file on disk if validation did not run first.';
    assert.ok(longRejectMsg.length > 120);

    // Case D1: omitted target on unknown artifact -> fails BEFORE writing spill file!
    const ghostErr = await callExpectError(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'ghost_artifact_404',
      feedback: longRejectMsg,
    });
    assert.match(ghostErr, /not found in state\.jsonl/);
    assert.ok(
      !existsSync(path.join(rejectionsDir, 'ghost_artifact_404.md')),
      'failed reject on unknown artifact must write ZERO spill files'
    );

    // Case D2: omitted target on artifact with neither implements nor Explore topic -> fails BEFORE writing spill file!
    await call(tools, idleCtx, 'egg_submit', {
      id: 'untagged_misc_art',
      author: 'builder',
    });
    const noInferErr = await callExpectError(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'untagged_misc_art',
      feedback: longRejectMsg,
    });
    assert.match(noInferErr, /cannot auto-infer target/);
    assert.ok(
      !existsSync(path.join(rejectionsDir, 'untagged_misc_art.md')),
      'failed reject on non-implements/non-explore artifact must write ZERO spill files'
    );

    // Invalid bare target not in definedSpecs -> fails BEFORE writing spill file!
    const badBareErr = await callExpectError(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'untagged_misc_art',
      target: 'not_a_defined_spec',
      feedback: longRejectMsg,
    });
    assert.match(badBareErr, /bare identifier "not_a_defined_spec"/);
    assert.ok(
      !existsSync(path.join(rejectionsDir, 'untagged_misc_art.md')),
      'failed reject with invalid target must write ZERO spill files'
    );

    // --- Fix #2: `egg_submit` with `implements: "leaf:mock_fleet"` and OMITTED `dom`/`cod` auto-inherits `Unit -> FleetEnv`! ---
    await call(tools, idleCtx, 'egg_submit', {
      id: 'mock_fleet_v1',
      author: 'builder',
      implements: 'leaf:mock_fleet',
    });
    const regMockFleet = readEvents().find(
      (e) => e.event === 'RegisterArtifact' && e.record?.id === 'mock_fleet_v1'
    );
    assert.ok(regMockFleet, 'mock_fleet_v1 must be registered');
    assert.equal(regMockFleet.record.dom, 'Unit', 'dom must auto-inherit "Unit" from defined spec mock_fleet');
    assert.deepEqual(
      regMockFleet.record.cod,
      { Schema: 'FleetEnv' },
      'cod must auto-inherit { Schema: "FleetEnv" } from defined spec mock_fleet'
    );
    assert.deepEqual(regMockFleet.record.implements, { SpecAtom: 'mock_fleet' });

    // --- Fix #1c: Reject implementing leaf artifact WITHOUT target (auto-infers implements) + bare spec name + never clobber existing report_path! ---
    const existingAuditRel = 'docs/critic_audit_mock_fleet.md';
    const existingAuditAbs = path.join(projectRoot, existingAuditRel);
    const originalAuditContent = '# Full Critic Audit Report\n\nDo not clobber this detailed 50-line audit!\n';
    mkdirSync(path.dirname(existingAuditAbs), { recursive: true });
    writeFileSync(existingAuditAbs, originalAuditContent, 'utf8');

    await call(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'mock_fleet_v1',
      feedback: longRejectMsg,
      report_path: existingAuditRel,
    });
    // Existing file MUST NOT be overwritten!
    assert.equal(
      readFileSync(existingAuditAbs, 'utf8'),
      originalAuditContent,
      'egg_verify(reject) must NEVER overwrite an existing report_path file'
    );
    const autoInferRejectEv = readEvents().find(
      (e) => e.event === 'RejectReview' && e.art_id === 'mock_fleet_v1'
    );
    assert.ok(autoInferRejectEv, 'reject without target on leaf artifact must emit RejectReview');
    assert.deepEqual(autoInferRejectEv.target, { SpecAtom: 'mock_fleet' });
    assert.ok(autoInferRejectEv.feedback.length <= 120);
    assert.match(autoInferRejectEv.feedback, /\[docs\/critic_audit_mock_fleet\.md\]$/);

    // Bare spec name ("mock_fleet") auto-prefixes "spec:"!
    await call(tools, idleCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'mock_fleet_v1',
      target: 'mock_fleet',
      feedback: 'Fix timeout jitter handling',
    });
    const bareSpecRejectEv = readEvents().find(
      (e) =>
        e.event === 'RejectReview' &&
        e.art_id === 'mock_fleet_v1' &&
        e.feedback === 'Fix timeout jitter handling'
    );
    assert.ok(bareSpecRejectEv, 'bare spec name target must auto-prefix spec: and emit RejectReview');
    assert.deepEqual(bareSpecRejectEv.target, { SpecAtom: 'mock_fleet' });

    // Prove revised mock_fleet_v2 (also omitting dom/cod!) -> unions with Proven and disappears from frontier leaves!
    await call(tools, idleCtx, 'egg_submit', {
      id: 'mock_fleet_v2',
      author: 'builder',
      implements: 'leaf:mock_fleet',
    });
    const sMockFleetProven = await call(tools, idleCtx, 'egg_verify', {
      action: 'pass_both',
      art_id: 'mock_fleet_v2',
      actor: 'critic',
    });
    const leavesLineAfterAutoInherit = sMockFleetProven.split('\n').find((l) => /^- leaves\s*:/.test(l)) || '';
    assert.doesNotMatch(
      leavesLineAfterAutoInherit,
      /mock_fleet/,
      'auto-inherited dom/cod artifact must union with Proven and clear mock_fleet from leaves'
    );
    let handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.ok(!('leaf:mock_fleet' in handles), 'proven leaf:mock_fleet should be pruned before retract test');

    // --- Fix #6: `egg_observe(retract)` restores pruned `leaf:<spec>` AND `explore:<topic>` handles! ---
    await call(tools, idleCtx, 'egg_observe', {
      action: 'retract',
      art_id: 'mock_fleet_v2',
      reason: 'found flaky timing bug',
    });
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.ok('leaf:mock_fleet' in handles, 'retract must restore pruned leaf:mock_fleet handle');
    assert.deepEqual(handles['leaf:mock_fleet'].goal, { RefineTerm: { SpecAtom: 'mock_fleet' } });
    assert.equal(handles['leaf:mock_fleet'].implements, 'spec:mock_fleet');
    assert.equal(handles['leaf:mock_fleet'].dom, 'Unit');
    assert.equal(handles['leaf:mock_fleet'].cod, 'FleetEnv');
    assert.equal(handles['leaf:mock_fleet'].plan_id, 'plan_061');

    // Also verify retracting an Explore report restores pruned `explore:<topic>` handle!
    assert.ok(!('explore:telemetry_and_engines' in handles), 'proven explore handle was pruned');
    await call(tools, idleCtx, 'egg_observe', {
      action: 'retract',
      art_id: 'exp_telemetry_v2',
      reason: 'telemetry metrics outdated',
    });
    handles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    assert.ok(
      'explore:telemetry_and_engines' in handles,
      'retract must restore pruned explore:telemetry_and_engines handle'
    );
    assert.deepEqual(handles['explore:telemetry_and_engines'].goal, { Explore: 'telemetry_and_engines' });
    assert.equal(handles['explore:telemetry_and_engines'].plan_id, 'plan_061');

    // --- Fix #5b: Crystal-clear `expected dom -> cod` on `egg_decompose` signature mismatch ---
    const decompSigErr = await callExpectError(tools, idleCtx, 'egg_decompose', {
      spec_name: 'router_stage',
      stages: [
        { name: 'rs_a', dom: 'WrongStart', cod: 'MidStage' },
        { name: 'rs_b', dom: 'MidStage', cod: 'WrongEnd' },
      ],
    });
    assert.match(
      decompSigErr,
      /spec "router_stage" has signature "FleetEnv -> FleetOut", but your stages produce "WrongStart -> WrongEnd"\. Start stages\[0\]\.dom with "FleetEnv" and end stages\[last\]\.cod with "FleetOut"\./
    );

    // --- Fix #5a: Immediate idle post-compaction state card via `pi.sendMessage`, Turn-0 mid-loop via `context`, AND fallback when `pi.sendMessage` is absent ---
    // 1) With `pi.sendMessage` available: idle delivers immediately, mid-loop delivers via `context` hook, NO duplicate on before_agent_start!
    await pi._handlers.get('session_compact')?.({ reason: 'auto' }, idleCtx);
    assert.equal(sentMessages.length, 1, 'idle session_compact must immediately sendMessage when available');
    assert.equal(sentMessages[0].msg.customType, 'egg-memory:state-card');
    assert.equal(sentMessages[0].msg.display, false);
    assert.equal(sentMessages[0].opts.triggerTurn, false);
    assert.equal(
      (await pi._handlers.get('before_agent_start')?.({}, idleCtx))?.message,
      undefined,
      'before_agent_start must not duplicate state card after immediate sendMessage'
    );

    await pi._handlers.get('session_compact')?.({ reason: 'threshold' }, busyCtx);
    assert.equal(sentMessages.length, 1, 'mid-loop session_compact must NOT call sendMessage(steer)');
    const busyCtxRes = await pi._handlers.get('context')?.({ messages: [] }, busyCtx);
    assert.equal(busyCtxRes?.messages?.length, 1);
    assert.equal(busyCtxRes.messages[0].customType, 'egg-memory:state-card');
    assert.equal((await pi._handlers.get('before_agent_start')?.({}, busyCtx))?.message, undefined);

    // 2) Without `pi.sendMessage` (legacy / mock Pi where `context` wasn't called): falls back cleanly to `before_agent_start` (once only!)
    const noSendHandlers = new Map();
    const noSendPi = {
      events: new EventEmitter(),
      on(name, fn) { noSendHandlers.set(name, fn); },
      registerTool() {},
      registerCommand() {},
    };
    registerEggMemory(noSendPi);
    noSendHandlers.get('session_start')?.({}, idleCtx);
    await noSendHandlers.get('session_compact')?.({ reason: 'manual' }, idleCtx);
    const fallbackCard = await noSendHandlers.get('before_agent_start')?.({}, idleCtx);
    assert.ok(fallbackCard?.message, 'when pi.sendMessage is absent and context not called, before_agent_start must deliver state card');
    assert.equal(fallbackCard.message.customType, 'egg-memory:state-card');
    assert.equal(fallbackCard.message.display, false);
    assert.ok(fallbackCard.message.content.length <= 1500);
    assert.equal(
      (await noSendHandlers.get('before_agent_start')?.({}, idleCtx))?.message,
      undefined,
      'fallback state card must only fire once'
    );

    // --- Fix #5c: Open frontier `leaf:*` handles prioritized FIRST (never buried under `(+N more handles)`) ---
    // Re-close explore so `mock_fleet` and `alpha_engine` are active frontier leaves, then flood handles.json with 15 non-frontier leaves first!
    await call(tools, idleCtx, 'egg_submit', {
      id: 'exp_telemetry_v3',
      author: 'explorer',
      kind: 'report',
      topic: 'telemetry_and_engines',
    });
    await call(tools, idleCtx, 'egg_verify', { action: 'pass_critic', art_id: 'exp_telemetry_v3', actor: 'critic' });

    const flooded = { _active_plan: 'plan_061' };
    for (let i = 1; i <= 15; i++) {
      flooded[`leaf:decoy_leaf_${String(i).padStart(2, '0')}`] = {
        goal: { RefineTerm: { SpecAtom: `decoy_leaf_${String(i).padStart(2, '0')}` } },
        implements: `spec:decoy_leaf_${String(i).padStart(2, '0')}`,
        spec: `decoy_leaf_${String(i).padStart(2, '0')}`,
        plan_id: 'plan_061',
        dom: 'Unit',
        cod: 'DecoyOut',
      };
    }
    const curHandles = JSON.parse(readFileSync(handlesFile, 'utf8'));
    Object.assign(flooded, curHandles);
    writeFileSync(handlesFile, JSON.stringify(flooded, null, 2) + '\n', 'utf8');

    const snapPrioritized = await call(tools, idleCtx, 'egg_next_step');
    const handlesSection = snapPrioritized.split('## Lease Handles (for egg_lease target)')[1] || '';
    assert.match(handlesSection, /`leaf:mock_fleet`/, 'open frontier leaf:mock_fleet must be prioritized FIRST');
    assert.match(handlesSection, /`leaf:alpha_engine`/, 'open frontier leaf:alpha_engine must be prioritized FIRST');
    const mockIdx = handlesSection.indexOf('`leaf:mock_fleet`');
    const decoyIdx = handlesSection.indexOf('`leaf:decoy_leaf_01`');
    assert.ok(
      mockIdx !== -1 && (decoyIdx === -1 || mockIdx < decoyIdx),
      'open frontier leaf handles must appear strictly ahead of non-frontier leaf handles'
    );

    console.log('PASS [Suite 7]: v0.6.1 fixes (reject auto-infer/Explore FlagFlaw/no-clobber spill, submit auto-inherit dom/cod, immediate compact card + fallback, frontier leaf priority, clear egg_decompose signature error, retract handle restoration)');
  } finally {
    delete process.env.EGG_DISABLE_COMPACT_CARD;
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 8: v0.6.2 Fixes & Features (egg_interfaces Per-Entry Budget & Broad Match,
//          egg_inspect, egg_observe Auto-Resolve & Spill, Turn-0 Context Card,
//          cap_branch Aliasing, One-Sided SLAs, egg_submit/egg_verify/egg_next_step
//          Polish, Conditional Role-Aware before_agent_start & /egg Command)
// ============================================================================
async function testV062Features() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v062-'));
  const emptyRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-empty-'));

  try {
    const { pi, tools, commands, sentMessages } = makeMockPi();
    const notifications = [];
    const uiCtx = {
      cwd: projectRoot,
      hasUI: true,
      isIdle: () => true,
      ui: { notify: (msg, level) => notifications.push({ msg, level }) },
    };
    const busyCtx = { cwd: projectRoot, hasUI: false, isIdle: () => false };
    const emptyCtx = {
      cwd: emptyRoot,
      hasUI: true,
      isIdle: () => true,
      ui: { notify: (msg, level) => notifications.push({ msg, level }) },
    };
    pi._handlers.get('session_start')?.({}, uiCtx);

    // 1. Pre-init behavior: egg_next_step, egg_inspect, /egg, and before_agent_start (STRICTLY SILENT!)
    const preNextStep = await call(tools, emptyCtx, 'egg_next_step');
    assert.match(preNextStep, /not initialized.*egg_init/i);
    const preInspect = await call(tools, emptyCtx, 'egg_inspect');
    assert.equal(preInspect, 'egg-mind not initialized in this workspace — call egg_init first.');
    assert.ok(!existsSync(path.join(emptyRoot, '.egg-memory')), 'read-only pre-init tools must not create .egg-memory/');

    const silentStart = await pi._handlers.get('before_agent_start')?.({ systemPrompt: 'BASE' }, emptyCtx);
    assert.equal(silentStart, undefined, 'before_agent_start must be strictly silent in uninitialized non-child session');

    notifications.length = 0;
    await commands.get('egg').handler('', emptyCtx);
    assert.equal(notifications.length, 1);
    assert.match(notifications[0].msg, /egg-mind not initialized.*\/egg seed.*\/egg start/);

    notifications.length = 0;
    await commands.get('egg').handler('help', emptyCtx);
    assert.equal(notifications.length, 1);
    assert.match(notifications[0].msg, /\/egg \[status\]/);
    assert.match(notifications[0].msg, /egg_inspect/);
    assert.match(notifications[0].msg, /egg-mind-coordinator/);

    // 2. One-sided SLAs in egg_init (min_lo only, max_hi only, and reject neither!)
    const neitherErr = await callExpectError(tools, uiCtx, 'egg_init', {
      root_idea: 'bad_sla_none',
      slas: [{ metric: 'tests_passed' }],
    });
    assert.match(neitherErr, /provide at least one of min_lo or max_hi/);

    await call(tools, uiCtx, 'egg_init', {
      root_idea: 'v062_platform',
      specs: [
        { name: 'mock_fleet', dom: 'Unit', cod: 'FleetEnv' },
        { name: 'policy_core', dom: 'FleetEnv', cod: 'PolicyOut' },
      ],
      slas: [
        { metric: 'tests_passed', min_lo: 10 },
        { metric: 'p95_latency_ms', max_hi: 25 },
        { metric: 'accuracy', min_lo: 0.9, max_hi: 1.0 },
      ],
    });
    assert.equal(formatSlaBound(10, 1000000000), '>= 10');
    assert.equal(formatSlaBound(-1000000000, 25), '<= 25');
    assert.equal(formatSlaBound(0.9, 1.0), '[0.9, 1]');

    // /egg status after init shows live frontier snapshot
    notifications.length = 0;
    await commands.get('egg').handler('status', uiCtx);
    assert.equal(notifications.length, 1);
    assert.match(notifications[0].msg, /v062_platform/);

    // 3. Conditional role-aware before_agent_start prompt injection + opt-out
    const coordStart = await pi._handlers.get('before_agent_start')?.({ systemPrompt: 'BASE_PROMPT' }, uiCtx);
    assert.ok(coordStart?.systemPrompt?.startsWith('BASE_PROMPT\n\n'));
    assert.match(coordStart.systemPrompt, /Coordinator Invariants/);
    assert.match(coordStart.systemPrompt, /egg_inspect\(\)/);
    assert.match(coordStart.systemPrompt, /wait_for: "any"/);

    for (const [agentName, expectedRole, expectedRe] of [
      ['explorer', 'explorer', /Explorer Invariants/],
      ['builder', 'builder', /Builder Invariants/],
      ['critic', 'critic', /Critic Invariants/],
      ['custom_helper', 'worker', /Worker Invariants/],
    ]) {
      process.env.SUBZERO_TASK_ID = `sz-${agentName}`;
      process.env.SUBZERO_AGENT_NAME = agentName;
      process.env.SUBZERO_PROJECT_ROOT = projectRoot;
      assert.equal(detectEggRole(), expectedRole);
      const childStart = await pi._handlers.get('before_agent_start')?.({ systemPrompt: 'CHILD' }, uiCtx);
      assert.match(childStart?.systemPrompt || '', expectedRe, `expected ${expectedRole} invariants`);
    }
    clearSubzeroEnv();
    assert.equal(detectEggRole(), 'coordinator');
    assert.ok(buildRoleInvariants('coordinator').length < 900, 'role invariants must stay concise (~120-180 tokens)');

    process.env.EGG_DISABLE_PROMPT_INJECT = '1';
    const optOutStart = await pi._handlers.get('before_agent_start')?.({ systemPrompt: 'BASE' }, uiCtx);
    delete process.env.EGG_DISABLE_PROMPT_INJECT;
    assert.equal(optOutStart, undefined, 'EGG_DISABLE_PROMPT_INJECT=1 must suppress systemPrompt injection');

    // 4. Plan workflow + staged contender for cap_branch & interface tests
    await call(tools, uiCtx, 'egg_plan_workflow', {
      plan_id: 'plan_062',
      steps: [
        { kind: 'best_of', choice: 'sched_arch', slot: 'best_sched', metric: 'tests_passed', dir: 'max' },
      ],
    });
    await call(tools, uiCtx, 'egg_add_contender', {
      choice: 'sched_arch',
      approach_id: 'alpha',
      shared_deps: ['mock_fleet'],
      stages: [{ name: 'alpha_policy', dom: 'FleetEnv', cod: 'PolicyOut' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 10 }],
    });
    await call(tools, uiCtx, 'egg_add_contender', {
      choice: 'sched_arch',
      approach_id: 'beta',
      shared_deps: ['mock_fleet'],
      stages: [{ name: 'beta_policy', dom: 'FleetEnv', cod: 'PolicyOut' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 10 }],
    });

    // 5. egg_submit polish: default author='coordinator', files validation, spec_name mismatch warning, TOCTOU revision hint
    const badFilesErr = await callExpectError(tools, uiCtx, 'egg_submit', {
      id: 'bad_files_art',
      implements: 'spec:mock_fleet',
      files: 5,
    });
    assert.match(badFilesErr, /files must be an array of file path strings/);

    // Submit a huge 7-file (>2,800 chars!) interface artifact WITHOUT author (defaults to 'coordinator') and mismatched spec_name
    const hugeExports = Array.from({ length: 7 }, (_, idx) => ({
      file: `services/fleet/mock_fleet/module_${idx}_controller.py`,
      symbols: [
        `MockFleetServer_${idx}`,
        `ReplicaPool_${idx}`,
        `StreamController_${idx}`,
        `MetricsCollector_${idx}`,
      ],
      signature:
        `class MockFleetServer_${idx}(host: str, port: int, replica_configs: list[ReplicaConfig], timeout_s: float = 20.0, keepalive_s: float = 0.4) -> AsyncContextManager[FleetHandle]`,
    }));
    const rawHugeBytes = JSON.stringify(hugeExports).length;
    assert.ok(rawHugeBytes > 2000, `expected >2000B exports payload, got ${rawHugeBytes}`);

    const submitHugeOut = await call(tools, uiCtx, 'egg_submit', {
      id: 'mock_fleet_harness_r1',
      kind: 'harness',
      implements: 'spec:mock_fleet',
      spec_name: 'mock_fleet_harness',
      files: ['services/fleet/mock_fleet/module_0_controller.py'],
      exports: hugeExports,
    });
    assert.match(submitHugeOut, /spec_name \("mock_fleet_harness"\) differs from implements spec \("mock_fleet"\)/);

    const stateEvents = () =>
      readFileSync(path.join(projectRoot, '.egg-memory', 'state.jsonl'), 'utf8')
        .trim()
        .split('\n')
        .filter(Boolean)
        .map((l) => JSON.parse(l));
    const regHuge = stateEvents().find((e) => e.event === 'RegisterArtifact' && e.record?.id === 'mock_fleet_harness_r1');
    assert.equal(regHuge?.record?.author, 'coordinator', 'egg_submit outside child must default author to coordinator');

    // Duplicate-ID TOCTOU error returns actionable revision hint!
    const dupErr = await callExpectError(tools, uiCtx, 'egg_submit', {
      id: 'mock_fleet_harness_r1',
      implements: 'spec:mock_fleet',
    });
    assert.match(dupErr, /Hint: artifact IDs are immutable — bump the revision \(e\.g\. 'mock_fleet_harness_r2'\)/);
    assert.match(dupErr, /egg_observe\(action='supersede'/);

    // Prove mock_fleet_harness_r1 (harness requires oracle_verified: true!) + second proven interface
    await call(tools, uiCtx, 'egg_verify', {
      action: 'pass_both',
      art_id: 'mock_fleet_harness_r1',
      actor: 'critic',
      oracle_verified: true,
      oracle_evidence: 'oracle passes tests_passed=12, p95_latency_ms=8.5, accuracy=0.98',
    });
    await call(tools, uiCtx, 'egg_submit', {
      id: 'alpha_policy_r1',
      author: 'builder',
      implements: 'spec:alpha_policy',
      exports: [{ file: 'src/policy/alpha.py', symbols: ['select_replica', 'AlphaPolicy'], signature: 'select_replica(state) -> str' }],
    });
    await call(tools, uiCtx, 'egg_verify', { action: 'pass_both', art_id: 'alpha_policy_r1', actor: 'critic' });

    // 6. [P1] egg_interfaces per-entry budgeting & broader matching (NEVER drops entry #1!)
    const allIfaces = await call(tools, uiCtx, 'egg_interfaces');
    assert.match(allIfaces, /\*\*mock_fleet_harness\*\* \(`mock_fleet_harness_r1`, proven\):/, 'huge >2000B entry #1 must NEVER be dropped');
    assert.match(allIfaces, /\*\*alpha_policy\*\* \(`alpha_policy_r1`, proven\):/, 'entry #2 must also fit after per-entry cap on entry #1');
    assert.ok(allIfaces.length <= 4500);

    // Broader matching: by `implements` ("mock_fleet"), by `spec_name` ("mock_fleet_harness"), and by `art_id` prefix ("mock_fleet_harness_r")
    const byImplements = await call(tools, uiCtx, 'egg_interfaces', { spec: 'mock_fleet' });
    assert.match(byImplements, /mock_fleet_harness_r1/);
    const byLeafPrefix = await call(tools, uiCtx, 'egg_interfaces', { spec: 'leaf:mock_fleet' });
    assert.match(byLeafPrefix, /mock_fleet_harness_r1/);
    const byArtPrefix = await call(tools, uiCtx, 'egg_interfaces', { spec: 'mock_fleet_harness_r' });
    assert.match(byArtPrefix, /mock_fleet_harness_r1/);

    // 7. egg_verify(reject) ignores target === art_id + auto-infers implements!
    const longReject =
      'Detailed critic audit failure: replica health check skips empty model group, causing 503 cascade under burst load and violating p95_latency_ms SLA by 4x.';
    await call(tools, uiCtx, 'egg_verify', {
      action: 'reject',
      art_id: 'alpha_policy_r1',
      target: 'alpha_policy_r1',
      feedback: longReject,
    });
    const rejEv = stateEvents().find((e) => e.event === 'RejectReview' && e.art_id === 'alpha_policy_r1');
    assert.ok(rejEv, 'reject with target === art_id must auto-infer implements and emit RejectReview');
    assert.deepEqual(rejEv.target, { SpecAtom: 'alpha_policy' });

    // 8. egg_observe: auto-resolution from `term` and `scope="global"` + long `flag_flaw` unique non-clobbering spill!
    const longFlaw1 =
      'Flaw #1 on mock_fleet: non-stream decode branch double-sleeps and double-increments ttft_count, halving derived mean-TTFT telemetry under probe load.';
    const longFlaw2 =
      'Flaw #2 on mock_fleet: SSE keepalive loop leaks task handle when client resets TCP socket mid-prefill before first token arrives.';
    const flawOut1 = await call(tools, uiCtx, 'egg_observe', {
      action: 'flag_flaw',
      term: 'spec:mock_fleet',
      facet: 'non_stream',
      reason: longFlaw1,
    });
    assert.match(flawOut1, /Resolved target artifact 'mock_fleet_harness_r1'/);
    await call(tools, uiCtx, 'egg_observe', {
      action: 'flag_flaw',
      term: 'leaf:mock_fleet',
      facet: 'sse_reset',
      reason: longFlaw2,
    });
    const flawEvents = stateEvents().filter((e) => e.event === 'FlagFlaw' && e.art_id === 'mock_fleet_harness_r1');
    assert.equal(flawEvents.length, 2);
    assert.ok(flawEvents[0].reason.length <= 120, `flaw 1 reason exceeded 120 chars: ${flawEvents[0].reason.length}`);
    assert.ok(flawEvents[1].reason.length <= 120, `flaw 2 reason exceeded 120 chars: ${flawEvents[1].reason.length}`);
    const match1 = flawEvents[0].reason.match(/\[([^\]]+\.md)\]$/);
    const match2 = flawEvents[1].reason.match(/\[([^\]]+\.md)\]$/);
    assert.ok(match1 && match2 && match1[1] !== match2[1], 'second flag_flaw spill must use a unique filename without clobbering');
    assert.match(readFileSync(path.join(projectRoot, match1[1]), 'utf8'), /double-sleeps/);
    assert.match(readFileSync(path.join(projectRoot, match2[1]), 'utf8'), /leaks task handle/);

    // record_evidence auto-resolve from scope='global' (omitting art_id & term)
    const evGlobalOut = await call(tools, uiCtx, 'egg_observe', {
      action: 'record_evidence',
      claim: 'burst_timeout_ungameable',
      scope: 'global',
      polarity: 'supports',
      tier: 3,
    });
    assert.match(evGlobalOut, /Bound evidence to artifact 'alpha_policy_r1'/);

    // record_evidence auto-resolve from term
    const evTermOut = await call(tools, uiCtx, 'egg_observe', {
      action: 'record_evidence',
      term: 'spec:mock_fleet',
      claim: 'mock_fleet_determinism',
      scope: 'harness',
      polarity: 'supports',
      tier: 2,
    });
    assert.match(evTermOut, /Bound evidence to artifact 'mock_fleet_harness_r1'/);

    // record_evidence when NO artifacts exist -> helpful error!
    const noArtRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-noart-'));
    try {
      const noArtCtx = { cwd: noArtRoot, hasUI: false };
      mkdirSync(path.join(noArtRoot, '.egg-memory'), { recursive: true });
      writeFileSync(path.join(noArtRoot, '.egg-memory', 'state.jsonl'), `${JSON.stringify({ event: 'Init', root_idea: 'empty_run' })}\n`, 'utf8');
      const noArtErr = await callExpectError(tools, noArtCtx, 'egg_observe', {
        action: 'record_evidence',
        claim: 'nothing_here',
        scope: 'global',
      });
      assert.match(noArtErr, /at least one artifact must exist/i);
    } finally {
      rmSync(noArtRoot, { recursive: true, force: true });
    }

    // 9. Record eval_perf & test egg_inspect across all sections!
    await call(tools, uiCtx, 'egg_submit', {
      id: 'alpha_integrated_r1',
      author: 'builder',
      implements: 'spec:sched_arch__alpha',
    });
    await call(tools, uiCtx, 'egg_verify', { action: 'pass_both', art_id: 'alpha_integrated_r1', actor: 'critic' });
    await call(tools, uiCtx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'alpha_integrated_r1',
      metric: 'tests_passed',
      lo: 14,
      hi: 14,
      actor: 'critic',
    });
    await call(tools, uiCtx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'alpha_integrated_r1',
      metric: 'p95_latency_ms',
      lo: 40,
      hi: 40,
      actor: 'critic',
    });

    const inspectAll = await call(tools, uiCtx, 'egg_inspect');
    assert.match(inspectAll, /## Rejections/);
    assert.match(inspectAll, /503 cascade under burst load/, 'egg_inspect rejections must include spilled markdown content');
    assert.match(inspectAll, /## SLAs & Eval Perf/);
    assert.match(inspectAll, /`tests_passed` >= 10/);
    assert.match(inspectAll, /`p95_latency_ms` <= 25/);
    assert.match(inspectAll, /tests_passed=14 PASS/);
    assert.match(inspectAll, /p95_latency_ms=40 FAIL/);
    assert.match(inspectAll, /## Active Flaws/);
    assert.match(inspectAll, /## Evidence & Harnesses/);
    assert.match(inspectAll, /oracle_verified=true/);
    assert.match(inspectAll, /burst_timeout_ungameable/);
    assert.match(inspectAll, /## Artifacts/);
    assert.ok(inspectAll.length <= 3500);

    const inspectRejOnly = await call(tools, uiCtx, 'egg_inspect', {
      section: 'rejections',
      art_id: 'alpha_policy_r1',
      max_chars: 1200,
    });
    assert.match(inspectRejOnly, /503 cascade under burst load/);
    assert.ok(inspectRejOnly.length <= 1200);
    assert.equal(formatInspectReport(emptyRoot), 'egg-mind not initialized in this workspace — call egg_init first.');

    // 10. egg_close(cap_branch) handle aliasing: works via `refine:spec:<name>`, bare `<name>`, AND `contender:<choice>:<approach>` even AFTER `close_choice`!
    await call(tools, uiCtx, 'egg_close', { action: 'close_choice', choice: 'sched_arch' });
    const handlesAfterClose = JSON.parse(readFileSync(path.join(projectRoot, '.egg-memory', 'handles.json'), 'utf8'));
    assert.equal(handlesAfterClose['contender:sched_arch:beta']?.closed, true);

    // Cap closed contender via `contender:sched_arch:beta` -> targets exact RequireTerm goal!
    await call(tools, uiCtx, 'egg_close', { action: 'cap_branch', target: 'contender:sched_arch:beta' });
    const capEvents1 = stateEvents().filter((e) => e.event === 'CapBranch');
    assert.ok(capEvents1.length >= 1);
    assert.ok(capEvents1[capEvents1.length - 1].goal?.RequireTerm, 'cap_branch on closed contender must target RequireTerm goal');
    assert.equal(capEvents1[capEvents1.length - 1].goal.RequireTerm.tag, 'sched_arch__beta');

    // Cap via `refine:spec:sched_arch__alpha` and bare `sched_arch__alpha` -> resolves to contender's RequireTerm (NOT RefineTerm)!
    await call(tools, uiCtx, 'egg_close', { action: 'cap_branch', target: 'refine:spec:sched_arch__alpha' });
    let capEvents2 = stateEvents().filter((e) => e.event === 'CapBranch');
    assert.ok(capEvents2[capEvents2.length - 1].goal?.RequireTerm, 'refine:spec:<contender> must resolve to RequireTerm');
    assert.equal(capEvents2[capEvents2.length - 1].goal.RequireTerm.tag, 'sched_arch__alpha');

    await call(tools, uiCtx, 'egg_close', { action: 'uncap_branch', target: 'sched_arch__alpha' });
    const uncapEvents = stateEvents().filter((e) => e.event === 'UncapBranch');
    assert.ok(uncapEvents[uncapEvents.length - 1].goal?.RequireTerm, 'bare contender spec must resolve to RequireTerm');

    // 11. Turn-0 compaction card via `context` hook mid-loop + zero duplicates
    sentMessages.length = 0;
    await pi._handlers.get('session_compact')?.({ reason: 'overflow' }, busyCtx);
    assert.equal(sentMessages.length, 0, 'mid-loop compaction must NOT use sendMessage(steer)');
    const turn0 = await pi._handlers.get('context')?.({ messages: [{ role: 'user', content: 'next' }] }, busyCtx);
    assert.equal(turn0?.messages?.length, 2);
    assert.equal(turn0.messages[1].role, 'custom');
    assert.equal(turn0.messages[1].customType, 'egg-memory:state-card');
    assert.match(turn0.messages[1].content[0].text, /\[Egg Memory State Card \| reason=overflow/);
    assert.equal(await pi._handlers.get('context')?.({ messages: [] }, busyCtx), undefined, 'no duplicate on Turn 1');
    assert.equal((await pi._handlers.get('before_agent_start')?.({}, busyCtx))?.message, undefined, 'no duplicate on before_agent_start');

    console.log('PASS [Suite 8]: v0.6.2 features (per-entry egg_interfaces + broad match, egg_inspect, egg_observe auto-resolve & unique spill, Turn-0 context card, cap_branch aliasing, one-sided SLAs, role-aware prompt injection, /egg command)');
  } finally {
    delete process.env.EGG_DISABLE_PROMPT_INJECT;
    delete process.env.EGG_DISABLE_COMPACT_CARD;
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
    rmSync(emptyRoot, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 9: v0.6.3 Fixes (`Pred::Le` / `<=`, `egg_interfaces` Draft Fallback &
//          Suffix Stripping, `validateArtId` Hygiene, `egg_submit.uses` Coercion
//          & Path Guard, `observe_ext` `leaf:` Normalization, Optional `eval_perf`
//          `hi`, `egg_inspect` Artifact Lineage, Durable `/tmp` Rejection Spills,
//          Post-`egg_init` Coordinator Invariant Injection via `context` Hook)
// ============================================================================
async function testV063Fixes() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v063-'));
  const extTmpDir = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-ext-report-'));

  try {
    // 1. [P0] Unit assertions for buildPred & buildChecksPred supporting `le` / `<=` / `lte`
    assert.deepEqual(buildPred({ le: { metric: 'timeout_rate_pct', value: 0.0 } }), {
      Le: ['timeout_rate_pct', 0],
    });
    assert.deepEqual(buildPred({ metric: 'timeout_rate_pct', op: 'le', value: 0.0 }), {
      Le: ['timeout_rate_pct', 0],
    });
    assert.deepEqual(buildPred({ metric: 'timeout_rate_pct', op: '<=', value: 0.5 }), {
      Le: ['timeout_rate_pct', 0.5],
    });
    assert.deepEqual(buildPred({ metric: 'p95_ms', op: 'lte', value: 25 }), {
      Le: ['p95_ms', 25],
    });
    assert.deepEqual(buildPred({ metric: 'tests_passed', op: '>=', value: 1 }), {
      Ge: ['tests_passed', 1],
    });
    assert.deepEqual(buildPred({ metric: 'err_rate', op: '<', value: 0.01 }), {
      Lt: ['err_rate', 0.01],
    });
    assert.deepEqual(
      buildChecksPred(
        [
          { metric: 'tests_passed', op: 'ge', value: 1 },
          { metric: 'timeout_rate_pct', op: 'le', value: 0.0 },
          { metric: 'p99_ms', op: '<=', value: 50 },
        ],
        'test'
      ),
      {
        And: [
          { And: [{ Ge: ['tests_passed', 1] }, { Le: ['timeout_rate_pct', 0] }] },
          { Le: ['p99_ms', 50] },
        ],
      }
    );

    // 2. [P1] validateArtId unit checks
    assert.equal(validateArtId('sp_gateway_r1', 'id'), 'sp_gateway_r1');
    for (const bad of ['', 'sp_gateway_r1\n</parameter', 'art id', 'art\tid', 'art\x00id', 'bad<tag>', 'x>y']) {
      assert.throws(() => validateArtId(bad, 'art_id'), /Invalid art_id/);
    }

    const { pi, tools } = makeMockPi();
    const ctx = { cwd: projectRoot, hasUI: false, isIdle: () => true };
    pi._handlers.get('session_start')?.({}, ctx);

    // 3. [P2] Post-egg_init coordinator invariant injection (1-user-turn session, zero duplicates)
    // Turn 1 starts uninitialized -> before_agent_start is silent
    const preInitStart = await pi._handlers.get('before_agent_start')?.({ systemPrompt: 'BASE' }, ctx);
    assert.equal(preInitStart, undefined, 'before_agent_start must be silent before egg_init');

    await call(tools, ctx, 'egg_init', {
      root_idea: 'v063_platform',
      specs: [
        { name: 'mock_fleet', dom: 'Unit', cod: 'FleetEnv' },
        { name: 'sp_gateway', dom: 'FleetEnv', cod: 'GatewayOut' },
      ],
      slas: [
        { metric: 'tests_passed', min_lo: 1 },
        { metric: 'timeout_rate_pct', max_hi: 0.0 },
      ],
    });

    // Immediately after egg_init in same user turn, `context` hook injects coordinator invariants ONCE
    const postInitCtx = await pi._handlers.get('context')?.({ messages: [{ role: 'user', content: 'build it' }] }, ctx);
    assert.ok(Array.isArray(postInitCtx?.messages) && postInitCtx.messages.length === 2, 'context hook must inject coordinator invariants after egg_init');
    const invMsg = postInitCtx.messages[1];
    assert.equal(invMsg.role, 'custom');
    assert.equal(invMsg.customType, 'egg-memory:invariants');
    assert.equal(invMsg.display, false);
    assert.equal(typeof invMsg.timestamp, 'number');
    assert.match(invMsg.content[0].text, /Coordinator Invariants/);

    // Subsequent context hook in same turn -> ZERO duplicates
    const postInitCtx2 = await pi._handlers.get('context')?.({ messages: [] }, ctx);
    assert.equal(postInitCtx2, undefined, 'context hook must NOT duplicate post-egg_init invariants');

    // Already-initialized Turn 2: before_agent_start injects into systemPrompt -> re-running egg_init must NOT queue duplicate context invariants!
    const turn2Start = await pi._handlers.get('before_agent_start')?.({ systemPrompt: 'BASE2' }, ctx);
    assert.match(turn2Start?.systemPrompt || '', /Coordinator Invariants/);
    await call(tools, ctx, 'egg_init', {
      root_idea: 'v063_platform',
      specs: [
        { name: 'mock_fleet', dom: 'Unit', cod: 'FleetEnv' },
        { name: 'sp_gateway', dom: 'FleetEnv', cod: 'GatewayOut' },
      ],
      slas: [
        { metric: 'tests_passed', min_lo: 1 },
        { metric: 'timeout_rate_pct', max_hi: 0.0 },
      ],
    });
    const turn2Ctx = await pi._handlers.get('context')?.({ messages: [] }, ctx);
    assert.equal(turn2Ctx, undefined, 'must NOT inject duplicate context invariants when before_agent_start already injected them');

    // EGG_DISABLE_PROMPT_INJECT=1 suppresses post-egg_init invariant injection
    process.env.EGG_DISABLE_PROMPT_INJECT = '1';
    pi._handlers.get('session_start')?.({}, ctx);
    await call(tools, ctx, 'egg_init', {
      root_idea: 'v063_platform',
      specs: [
        { name: 'mock_fleet', dom: 'Unit', cod: 'FleetEnv' },
        { name: 'sp_gateway', dom: 'FleetEnv', cod: 'GatewayOut' },
      ],
      slas: [
        { metric: 'tests_passed', min_lo: 1 },
        { metric: 'timeout_rate_pct', max_hi: 0.0 },
      ],
    });
    const disabledInitCtx = await pi._handlers.get('context')?.({ messages: [] }, ctx);
    delete process.env.EGG_DISABLE_PROMPT_INJECT;
    assert.equal(disabledInitCtx, undefined, 'EGG_DISABLE_PROMPT_INJECT=1 must suppress post-egg_init invariants');

    // 4. Plan workflow + contender using `op: "le"` (inclusive upper bound timeout_rate_pct <= 0.0)
    await call(tools, ctx, 'egg_plan_workflow', {
      plan_id: 'plan_063',
      steps: [
        { kind: 'best_of', choice: 'gw_arch', slot: 'best_gw', metric: 'tests_passed', dir: 'max' },
      ],
    });
    const leContenderOut = await call(tools, ctx, 'egg_add_contender', {
      choice: 'gw_arch',
      approach_id: 'edge_le',
      shared_deps: ['mock_fleet'],
      stages: [{ name: 'sp_gateway', dom: 'FleetEnv', cod: 'GatewayOut' }],
      sla_checks: [
        { metric: 'tests_passed', op: 'ge', value: 1 },
        { metric: 'timeout_rate_pct', op: 'le', value: 0.0 },
      ],
    });
    assert.match(leContenderOut, /contender:gw_arch:edge_le/);

    const readEvents = () =>
      readFileSync(path.join(projectRoot, '.egg-memory', 'state.jsonl'), 'utf8')
        .trim()
        .split('\n')
        .filter(Boolean)
        .map((l) => JSON.parse(l));

    // Verify Pred::Le was persisted to state.jsonl
    const addCandEv = readEvents().find((e) => e.event === 'AddCandidate' && e.approach_id === 'edge_le');
    assert.ok(addCandEv, 'AddCandidate event for edge_le must exist');
    assert.deepEqual(addCandEv.subgoal?.RequireTerm?.pred, {
      And: [{ Ge: ['tests_passed', 1] }, { Le: ['timeout_rate_pct', 0] }],
    });

    // 5. [P1] art_id hygiene across egg_submit, egg_verify, egg_observe
    const badSubmitId = await callExpectError(tools, ctx, 'egg_submit', {
      id: 'sp_gateway_r1\n</parameter',
      implements: 'spec:sp_gateway',
    });
    assert.match(badSubmitId, /Invalid egg_submit\.id/);

    const badVerifyArt = await callExpectError(tools, ctx, 'egg_verify', {
      action: 'pass_mech',
      art_id: 'sp_gateway_r1\n</parameter',
    });
    assert.match(badVerifyArt, /Invalid egg_verify\.art_id/);

    const badVerifyHarness = await callExpectError(tools, ctx, 'egg_verify', {
      action: 'pass_mech',
      art_id: 'mock_fleet_r1',
      harness_art: 'bad harness<1>',
    });
    assert.match(badVerifyHarness, /Invalid egg_verify\.harness_art/);

    const badSupersede = await callExpectError(tools, ctx, 'egg_observe', {
      action: 'supersede',
      old_art: 'mock_fleet_r1',
      new_art: 'mock_fleet_r2\n</parameter',
    });
    assert.match(badSupersede, /Invalid supersede\.new_art/);

    const badRetract = await callExpectError(tools, ctx, 'egg_observe', {
      action: 'retract',
      art_id: 'bad<art>',
    });
    assert.match(badRetract, /Invalid retract\.art_id/);

    // 6. [P1] egg_submit.uses string shorthand coercion + repo file-path rejection
    await call(tools, ctx, 'egg_submit', {
      id: 'mock_fleet_r1',
      author: 'builder_fleet',
      content_sha: 'sha_fleet_1',
      implements: 'spec:mock_fleet',
      exports: [
        { file: 'src/fleet.py', symbols: ['MockFleet'], signature: 'class MockFleet' },
      ],
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'mock_fleet_r1', actor: 'critic' });

    // File path in uses -> clean error with actionable hint!
    const pathUseErr1 = await callExpectError(tools, ctx, 'egg_submit', {
      id: 'sp_gateway_bad_use',
      author: 'builder_gw',
      implements: 'spec:sp_gateway',
      uses: ['src/fleet.py'],
    });
    assert.match(pathUseErr1, /uses expects registered egg-mind artifact IDs.*not repo file paths like "src\/fleet\.py"/);

    const pathUseErr2 = await callExpectError(tools, ctx, 'egg_submit', {
      id: 'sp_gateway_bad_use2',
      author: 'builder_gw',
      implements: 'spec:sp_gateway',
      uses: ['README.md'],
    });
    assert.match(pathUseErr2, /uses expects registered egg-mind artifact IDs.*not repo file paths like "README\.md"/);

    // Valid string shorthand in uses -> coerced to ["mock_fleet_r1", "*"]!
    await call(tools, ctx, 'egg_submit', {
      id: 'sp_gateway_r1',
      author: 'builder_gw',
      content_sha: 'sha_gw_1',
      implements: 'spec:sp_gateway',
      uses: ['mock_fleet_r1'],
      exports: [
        { file: 'src/gateway.py', symbols: ['GatewayServer', 'route_req'], signature: 'route_req(req) -> Resp' },
      ],
    });
    const regGw1 = readEvents().find((e) => e.event === 'RegisterArtifact' && e.record?.id === 'sp_gateway_r1');
    assert.deepEqual(regGw1?.record?.uses, [['mock_fleet_r1', '*']], 'string shorthand in uses must coerce to [parent, "*"]');

    // 7. [P1] egg_interfaces draft fallback + `_rN` suffix stripping (and compact: true stays strictly proven-only!)
    // sp_gateway_r1 is currently UNPROVEN (draft).
    const draftFallbackExact = await call(tools, ctx, 'egg_interfaces', { spec: 'sp_gateway' });
    assert.match(
      draftFallbackExact,
      /^## Proven Interface Map \(spec: sp_gateway — draft fallback: no proven interface yet\)/
    );
    assert.match(draftFallbackExact, /sp_gateway_r1.*draft.*src\/gateway\.py.*GatewayServer/);

    // Query with `_r2` / `_r1_2` revision suffix AND `leaf:` prefix still matches via suffix stripping!
    const draftFallbackSuffix = await call(tools, ctx, 'egg_interfaces', { spec: 'leaf:sp_gateway_r2' });
    assert.match(
      draftFallbackSuffix,
      /^## Proven Interface Map \(spec: sp_gateway_r2 — draft fallback: no proven interface yet\)/
    );
    assert.match(draftFallbackSuffix, /sp_gateway_r1/);

    const draftFallbackSubRev = await call(tools, ctx, 'egg_interfaces', { spec: 'sp_gateway_r1_2' });
    assert.match(draftFallbackSubRev, /sp_gateway_r1/);

    // Compact mode for compaction state card remains strictly proven-only (shows mock_fleet_r1, NOT unproven sp_gateway_r1)
    const compactIfaces = formatInterfacesSection(projectRoot, { maxChars: 400, compact: true });
    assert.match(compactIfaces, /mock_fleet_r1/);
    assert.doesNotMatch(compactIfaces, /sp_gateway_r1/, 'compact state card must stay strictly proven-only');

    // 8. [P1] egg_observe(observe_ext) `leaf:` prefix normalization
    await call(tools, ctx, 'egg_observe', {
      action: 'observe_ext',
      term: 'leaf:sp_gateway',
      metric: 'p95_ms',
      lo: 12.5,
      hi: 12.5,
    });
    const obsEv = readEvents().find((e) => e.event === 'ObserveExtInterval' && e.metric === 'p95_ms');
    assert.deepEqual(obsEv?.term, { SpecAtom: 'sp_gateway' }, 'observe_ext must normalize leaf:<name> -> spec:<name>');

    const badObsTerm = await callExpectError(tools, ctx, 'egg_observe', {
      action: 'observe_ext',
      term: 'bare_spec_without_prefix',
      metric: 'p95_ms',
      lo: 10,
      hi: 10,
    });
    assert.match(badObsTerm, /spec:<name>/);

    // 9. [P1] egg_verify(eval_perf) optional `hi` defaults to `lo`
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'sp_gateway_r1',
      metric: 'timeout_rate_pct',
      lo: 0.0,
      actor: 'critic',
    });
    const evalEv = readEvents().find(
      (e) => e.event === 'RecordEvalPerf' && e.art_id === 'sp_gateway_r1' && e.metric === 'timeout_rate_pct'
    );
    assert.ok(evalEv, 'eval_perf with omitted hi must succeed');
    assert.equal(evalEv.lo, 0);
    assert.equal(evalEv.hi, 0, 'omitted hi must default to lo');

    // 10. [P2] Durable `.egg-memory/rejections/` spill when `/tmp/...` report_path is passed (reject AND flag_flaw)
    const extRejectFile = path.join(extTmpDir, 'critic_gw_reject.md');
    writeFileSync(extRejectFile, '# Ephemeral Critic Note\n\nConnection pool leaks sockets under 503 storms.\n', 'utf8');
    const longRejectBody =
      'Gateway fails burst retry test: connection pool leaks file descriptors when upstream returns 503 for 30s straight and never drains stale keepalive handles.';
    await call(tools, ctx, 'egg_verify', {
      action: 'reject',
      art_id: 'sp_gateway_r1',
      feedback: longRejectBody,
      report_path: extRejectFile,
    });
    const gwRejEv = readEvents().find((e) => e.event === 'RejectReview' && e.art_id === 'sp_gateway_r1');
    assert.ok(gwRejEv, 'RejectReview for sp_gateway_r1 must be recorded');
    const rejPathMatch = gwRejEv.feedback.match(/\[([^\]]+\.md)\]$/);
    assert.ok(rejPathMatch, `expected durable report path in feedback: ${gwRejEv.feedback}`);
    assert.ok(
      rejPathMatch[1].startsWith('.egg-memory/rejections/'),
      `expected durable .egg-memory/rejections/ path, got ${rejPathMatch[1]}`
    );
    const durableRejAbs = path.join(projectRoot, rejPathMatch[1]);
    assert.ok(existsSync(durableRejAbs), 'durable spill copy must exist inside .egg-memory/rejections/');

    // Also test flag_flaw with external `/tmp/...` report_path
    const extFlawFile = path.join(extTmpDir, 'critic_gw_flaw.md');
    writeFileSync(extFlawFile, 'Backpressure watermark ignored on streaming chunks.\n', 'utf8');
    await call(tools, ctx, 'egg_observe', {
      action: 'flag_flaw',
      art_id: 'sp_gateway_r1',
      facet: 'streaming',
      reason: 'Streaming backpressure watermark is ignored under slow consumers, causing unbounded memory growth over 2GB.',
      report_path: extFlawFile,
    });
    const gwFlawEv = readEvents().find((e) => e.event === 'FlagFlaw' && e.art_id === 'sp_gateway_r1');
    assert.ok(gwFlawEv);
    const flawPathMatch = gwFlawEv.reason.match(/\[([^\]]+\.md)\]$/);
    assert.ok(flawPathMatch && flawPathMatch[1].startsWith('.egg-memory/rejections/'), 'flag_flaw with /tmp path must spill durably into .egg-memory/rejections/');
    assert.ok(existsSync(path.join(projectRoot, flawPathMatch[1])));

    // Delete the ephemeral /tmp files -> durable copies inside .egg-memory/rejections/ STILL serve egg_inspect!
    rmSync(extTmpDir, { recursive: true, force: true });
    assert.ok(!existsSync(extRejectFile));
    const inspectAfterTmpGone = await call(tools, ctx, 'egg_inspect', {
      section: 'rejections',
      art_id: 'sp_gateway_r1',
    });
    assert.match(inspectAfterTmpGone, /connection pool leaks file descriptors/i);

    // 11. [P2] `egg_inspect` artifact lineage (`## Artifact Lineage (<art_id>)`)
    await call(tools, ctx, 'egg_submit', {
      id: 'sp_gateway_r2',
      author: 'builder_gw',
      content_sha: 'sha_gw_2',
      implements: 'spec:sp_gateway',
      uses: ['mock_fleet_r1'],
    });
    await call(tools, ctx, 'egg_observe', {
      action: 'supersede',
      old_art: 'sp_gateway_r1',
      new_art: 'sp_gateway_r2',
      breaking: false,
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'sp_gateway_r2', actor: 'critic' });
    await call(tools, ctx, 'egg_observe', { action: 'retract', art_id: 'sp_gateway_r1', reason: 'replaced by r2' });

    const lineageAll = await call(tools, ctx, 'egg_inspect', { art_id: 'sp_gateway_r1' });
    assert.match(lineageAll, /## Artifact Lineage \(sp_gateway_r1\)/);
    assert.match(lineageAll, /implements `spec:sp_gateway`, author=builder_gw, sha=sha_gw_1/);
    assert.match(lineageAll, /Eval Perf: timeout_rate_pct=0 PASS/);
    assert.match(lineageAll, /Flaws \(1\):/);
    assert.match(lineageAll, /Rejections \(1\):/);
    assert.match(lineageAll, /superseded_by=sp_gateway_r2/);
    assert.match(lineageAll, /Retracted: yes \(replaced by r2\)/);

    const lineageArtifactsSec = await call(tools, ctx, 'egg_inspect', {
      section: 'artifacts',
      art_id: 'sp_gateway_r2',
    });
    assert.match(lineageArtifactsSec, /## Artifact Lineage \(sp_gateway_r2\)/);
    assert.match(lineageArtifactsSec, /Checks: \[mech\(.*\), critic\(critic\)\]/);
    assert.match(lineageArtifactsSec, /supersedes=sp_gateway_r1/);

    // 12. [P0] End-to-end Rust `Pred::Le` verification: `timeout_rate_pct <= 0.0` with `lo: 0.0` (hi omitted) closes `gw_arch` cleanly!
    await call(tools, ctx, 'egg_submit', {
      id: 'edge_le_int_r1',
      author: 'builder_int',
      implements: 'spec:gw_arch__edge_le',
      uses: ['mock_fleet_r1', 'sp_gateway_r2'],
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'edge_le_int_r1', actor: 'critic' });
    await call(tools, ctx, 'egg_verify', { action: 'eval_perf', art_id: 'edge_le_int_r1', metric: 'tests_passed', lo: 12, actor: 'critic' });
    await call(tools, ctx, 'egg_verify', { action: 'eval_perf', art_id: 'edge_le_int_r1', metric: 'timeout_rate_pct', lo: 0.0, actor: 'critic' });
    const sLeWon = await call(tools, ctx, 'egg_close', { action: 'close_choice', choice: 'gw_arch' });
    assert.match(sLeWon, /"best_gw": "edge_le_int_r1"/, 'Pred::Le (timeout_rate_pct <= 0.0) must satisfy inclusive equality 0.0 <= 0.0');
    assert.match(sLeWon, /Root status : \*\*Done\*\*/);

    // 13. `/egg seed` and `/egg start` zero-copy-paste Pi command flow
    const sentUserMsgs = [];
    const cmdNotifies = [];
    const cmdMockPi = makeMockPi();
    cmdMockPi.pi.sendUserMessage = (msg) => sentUserMsgs.push(msg);
    const eggCmd = cmdMockPi.commands.get('egg');
    assert.ok(eggCmd, '/egg command must be registered');
    const idleCtx = { cwd: projectRoot, hasUI: true, isIdle: () => true, ui: { notify: (m, l) => cmdNotifies.push({ m, l }) } };
    const busyCtx = { cwd: projectRoot, hasUI: true, isIdle: () => false, ui: { notify: (m, l) => cmdNotifies.push({ m, l }) } };

    // `/egg start` before kickoff exists warns cleanly
    await eggCmd.handler('start', idleCtx);
    assert.equal(sentUserMsgs.length, 0);
    assert.match(cmdNotifies.at(-1)?.m || '', /No kickoff prompt found.*\/egg seed/);

    // `/egg seed` while busy refuses cleanly
    await eggCmd.handler('seed docs/requirements.md', busyCtx);
    assert.equal(sentUserMsgs.length, 0);
    assert.match(cmdNotifies.at(-1)?.m || '', /Wait for the current turn/);

    // `/egg seed <args>` triggers sendUserMessage with `/skill:egg-mind-seed`
    await eggCmd.handler('seed check docs/requirements.md', idleCtx);
    assert.equal(sentUserMsgs.length, 1);
    assert.match(sentUserMsgs[0], /\/skill:egg-mind-seed/);
    assert.match(sentUserMsgs[0], /check docs\/requirements\.md/);

    // `/egg start` reads `.agents/egg-mind/kickoff.md` and launches via sendUserMessage
    const eggAgentsDir = path.join(projectRoot, '.agents', 'egg-mind');
    mkdirSync(eggAgentsDir, { recursive: true });
    writeFileSync(path.join(eggAgentsDir, 'kickoff.md'), 'Load `/skill:egg-mind-coordinator` and run cycle_1.\n', 'utf8');
    await eggCmd.handler('start', idleCtx);
    assert.equal(sentUserMsgs.length, 2);
    assert.equal(sentUserMsgs[1], 'Load `/skill:egg-mind-coordinator` and run cycle_1.');

    // `/egg setup` prints resolved package root, binary status, and subzero.yaml snippets
    await eggCmd.handler('setup', idleCtx);
    const setupMsg = cmdNotifies.at(-1)?.m || '';
    assert.match(setupMsg, /egg-mind package\s*:/);
    assert.match(setupMsg, /native binary\s*: OK \(/);
    assert.match(setupMsg, /egg-mind-builder:/);

    console.log('PASS [Suite 9]: v0.6.3 fixes (Pred::Le, egg_interfaces draft fallback & suffix strip, validateArtId, uses coercion/path guard, observe_ext leaf:, optional eval_perf hi, artifact lineage, durable /tmp spill, post-egg_init context invariants, /egg seed/start/setup)');
  } finally {
    delete process.env.EGG_DISABLE_PROMPT_INJECT;
    delete process.env.EGG_DISABLE_COMPACT_CARD;
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
    rmSync(extTmpDir, { recursive: true, force: true });
  }
}

// ============================================================================
// Suite 10: v0.7.0 Plane 8 — Empirical Data-Science & Replicate Algebra
// ============================================================================
async function testV070Plane8EmpiricalDS() {
  // 1. Unit tests for v0.7.0 DSL helpers (`min_seeds`, `max_spread`, `resolve_hyp`, critic invariants)
  assert.deepEqual(buildPred({ metric: 'downstream_auc', op: 'min_seeds', value: 3 }), {
    MinSeeds: ['downstream_auc', 3],
  });
  assert.deepEqual(buildPred({ min_seeds: { metric: 'downstream_auc', value: 3 } }), {
    MinSeeds: ['downstream_auc', 3],
  });
  assert.deepEqual(buildPred({ metric: 'downstream_auc', op: 'max_spread', value: 0.05 }), {
    MaxSpread: ['downstream_auc', 0.05],
  });
  assert.deepEqual(buildPred({ max_spread: { metric: 'downstream_auc', value: 0.05 } }), {
    MaxSpread: ['downstream_auc', 0.05],
  });
  assert.throws(() => buildPred({ metric: 'downstream_auc', op: 'min_seeds', value: 0 }), /positive integer >= 1/);
  assert.throws(() => buildPred({ metric: 'downstream_auc', op: 'min_seeds', value: 1.5 }), /positive integer >= 1/);
  assert.throws(() => buildPred({ metric: 'downstream_auc', op: 'max_spread', value: -0.01 }), /finite number >= 0/);
  assert.deepEqual(
    buildChecksPred(
      [
        { metric: 'downstream_auc', op: 'ge', value: 0.75 },
        { metric: 'downstream_auc', op: 'min_seeds', value: 3 },
        { metric: 'downstream_auc', op: 'max_spread', value: 0.05 },
      ],
      'test_v070'
    ),
    {
      And: [
        { And: [{ Ge: ['downstream_auc', 0.75] }, { MinSeeds: ['downstream_auc', 3] }] },
        { MaxSpread: ['downstream_auc', 0.05] },
      ],
    }
  );
  assert.deepEqual(
    buildGoal({ type: 'resolve_hyp', claim: 'semi_hard_beats_ntxent', scope: 'contrastive_bench', min_tier: 2 }),
    { ResolveHyp: { hyp: { claim: 'semi_hard_beats_ntxent', scope: 'contrastive_bench' }, min_tier: 2 } }
  );
  assert.deepEqual(
    buildGoal({ kind: 'resolve_hyp', claim: 'null_result_claim' }),
    { ResolveHyp: { hyp: { claim: 'null_result_claim', scope: 'global' }, min_tier: 2 } }
  );
  const criticInv = buildRoleInvariants('critic');
  assert.match(criticInv, /eval_replicate/);
  assert.match(criticInv, /replicate_key/);
  assert.ok(criticInv.length < 900, `critic role invariants should stay tight (<900 chars), got ${criticInv.length}`);

  // 2. Proxy metric proto-error + egg_init(metrics) + egg_plan(declare_metric)
  const proxyRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v070-proxy-'));
  try {
    const { pi, tools } = makeMockPi();
    const ctx = { cwd: proxyRoot, hasUI: false };
    pi._handlers.get('session_start')?.({}, ctx);

    await call(tools, ctx, 'egg_init', {
      root_idea: 'contrastive_proxy_check',
      slas: [{ metric: 'downstream_auc', min_lo: 0.75 }],
      metrics: [
        { metric: 'downstream_auc', role: 'gold', noise_floor: 0.0173, min_sweep_points: 3 },
        { metric: 'knn_top1', role: 'proxy' },
      ],
    });

    await call(tools, ctx, 'egg_plan', {
      action: 'declare_metric',
      metric: 'val_proxy_loss',
      role: 'Proxy',
      noise_floor: 0.005,
    });

    const proxySnap = await call(tools, ctx, 'egg_plan_workflow', {
      steps: [
        { kind: 'best_of', choice: 'bad_proxy_choice', slot: 'best_proxy', metric: 'val_proxy_loss', dir: 'min' },
      ],
    });
    assert.match(proxySnap, /proxy-choice-metric/, 'OpenBestOf on Proxy metric must trigger [proxy-choice-metric]');

    const slasInspect = await call(tools, ctx, 'egg_inspect', { section: 'slas' });
    assert.match(slasInspect, /Metric Roles:/);
    assert.match(slasInspect, /downstream_auc \(Gold, noise_floor=0\.0173, min_sweep_points=3\)/);
    assert.match(slasInspect, /knn_top1 \(Proxy\)/);
    assert.match(slasInspect, /val_proxy_loss \(Proxy, noise_floor=0\.005\)/);
  } finally {
    clearSubzeroEnv();
    rmSync(proxyRoot, { recursive: true, force: true });
  }

  // 3. Multi-seed eval_replicate (`semi_hard` collapses on seed 2, `nt_xent` stable) + min_seeds & max_spread + resource_pool contention
  const repRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v070-rep-'));
  try {
    const { pi, tools } = makeMockPi();
    const ctx = { cwd: repRoot, hasUI: false };
    pi._handlers.get('session_start')?.({}, ctx);

    await call(tools, ctx, 'egg_init', {
      root_idea: 'contrastive_loss_bench',
      slas: [{ metric: 'downstream_auc', min_lo: 0.70 }],
      metrics: [
        { metric: 'downstream_auc', role: 'gold', noise_floor: 0.0173 },
        { metric: 'knn_top1', role: 'proxy' },
      ],
    });

    await call(tools, ctx, 'egg_plan_workflow', {
      steps: [
        { kind: 'best_of', choice: 'loss_fn', slot: 'best_loss', metric: 'downstream_auc', dir: 'max' },
      ],
    });

    await call(tools, ctx, 'egg_add_contender', {
      choice: 'loss_fn',
      approach_id: 'semi_hard',
      dom: 'Unit',
      cod: 'Encoder',
      sla_checks: [
        { metric: 'downstream_auc', op: 'ge', value: 0.75 },
        { metric: 'downstream_auc', op: 'min_seeds', value: 3 },
        { metric: 'downstream_auc', op: 'max_spread', value: 0.05 },
      ],
    });

    await call(tools, ctx, 'egg_add_contender', {
      choice: 'loss_fn',
      approach_id: 'nt_xent',
      dom: 'Unit',
      cod: 'Encoder',
      sla_checks: [
        { metric: 'downstream_auc', op: 'ge', value: 0.75 },
        { metric: 'downstream_auc', op: 'min_seeds', value: 3 },
        { metric: 'downstream_auc', op: 'max_spread', value: 0.05 },
      ],
    });

    // Resource pool contention test: 2 concurrent workers acquiring gpu:0 (capacity=1)
    const lease1 = await call(tools, ctx, 'egg_lease', {
      action: 'assign',
      worker_id: 'w_gpu_1',
      target: 'contender:loss_fn:semi_hard',
      resource_pool: 'gpu:0',
      pool_capacity: 1,
    });
    assert.doesNotMatch(lease1, /resource-contention/, 'single worker on capacity=1 pool must not contend');

    const lease2 = await call(tools, ctx, 'egg_lease', {
      action: 'assign',
      worker_id: 'w_gpu_2',
      target: 'contender:loss_fn:nt_xent',
      resource_pool: 'gpu:0',
      pool_capacity: 1,
    });
    assert.match(lease2, /resource-contention/, '2 concurrent workers on capacity=1 gpu:0 must emit [resource-contention]');

    const leaseReleased = await call(tools, ctx, 'egg_lease', {
      action: 'release',
      worker_id: 'w_gpu_1',
    });
    assert.doesNotMatch(leaseReleased, /resource-contention/, 'releasing worker 1 must clear [resource-contention]');
    await call(tools, ctx, 'egg_lease', { action: 'release', worker_id: 'w_gpu_2' });

    // Submit & verify both contenders
    await call(tools, ctx, 'egg_submit', {
      id: 'semi_hard_v1',
      author: 'builder_sh',
      implements: 'spec:loss_fn__semi_hard',
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'semi_hard_v1', actor: 'critic' });

    await call(tools, ctx, 'egg_submit', {
      id: 'nt_xent_v1',
      author: 'builder_nx',
      implements: 'spec:loss_fn__nt_xent',
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'nt_xent_v1', actor: 'critic' });

    // Record 3 seeds for semi_hard (seed 2 collapses -> spread=0.33 > 0.05, fails MaxSpread)
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'semi_hard_v1',
      metric: 'downstream_auc',
      value: 0.84,
      replicate_key: 'seed=0',
      run_id: 'sh_run_0',
      actor: 'critic',
    });
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'semi_hard_v1',
      metric: 'downstream_auc',
      value: 0.83,
      replicate_key: 'seed=1',
      run_id: 'sh_run_1',
      actor: 'critic',
    });
    const afterSemiHard = await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'semi_hard_v1',
      metric: 'downstream_auc',
      value: 0.51,
      replicate_key: 'seed=2',
      run_id: 'sh_run_2',
      actor: 'critic',
    });
    assert.doesNotMatch(afterSemiHard, /Flaky|perf-contradicted/i, 'distinct seeds must NOT trigger perf-contradicted');

    // Record 3 seeds for nt_xent (stable: 0.80, 0.81, 0.79 -> spread=0.02 <= 0.05; test `lo` alias on seed=2!)
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'nt_xent_v1',
      metric: 'downstream_auc',
      value: 0.80,
      replicate_key: 'seed=0',
      run_id: 'nx_run_0',
      actor: 'critic',
    });
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'nt_xent_v1',
      metric: 'downstream_auc',
      value: 0.81,
      replicate_key: 'seed=1',
      run_id: 'nx_run_1',
      actor: 'critic',
    });
    const afterNtXent = await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'nt_xent_v1',
      metric: 'downstream_auc',
      lo: 0.79,
      replicate_key: 'seed=2',
      run_id: 'nx_run_2',
      actor: 'critic',
    });
    assert.doesNotMatch(afterNtXent, /Flaky|perf-contradicted/i, 'nt_xent replicates must have zero perf-contradicted');

    // Also record pseudo-replicated proxy observations sharing one run_id on semi_hard_v1 to verify egg_inspect warning
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'semi_hard_v1',
      metric: 'knn_top1',
      value: 0.90,
      replicate_key: 'fold=0',
      run_id: 'shared_proxy_run',
      actor: 'critic',
    });
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_replicate',
      art_id: 'semi_hard_v1',
      metric: 'knn_top1',
      value: 0.91,
      replicate_key: 'fold=1',
      run_id: 'shared_proxy_run',
      actor: 'critic',
    });

    // Close choice: semi_hard fails MaxSpread (and Ge on collapsed seed 2), blocking until capped; then nt_xent wins cleanly!
    const sChoiceBlocked = await call(tools, ctx, 'egg_close', {
      action: 'close_choice',
      choice: 'loss_fn',
    });
    assert.match(
      sChoiceBlocked,
      /semi_hard_v1.*fails MaxSpread\(downstream_auc, 0\.05\): spread=0\.3300/,
      'semi_hard must explicitly fail MaxSpread(downstream_auc, 0.05)'
    );
    assert.doesNotMatch(sChoiceBlocked, /Flaky|perf-contradicted/i);

    // Disqualify collapsed semi_hard via cap_branch -> nt_xent wins cleanly -> Root status = Done!
    const sChoiceDone = await call(tools, ctx, 'egg_close', {
      action: 'cap_branch',
      target: 'contender:loss_fn:semi_hard',
    });
    assert.match(sChoiceDone, /"best_loss": "nt_xent_v1"/, 'stable nt_xent must win after disqualifying collapsed semi_hard');
    assert.match(sChoiceDone, /Root status : \*\*Done\*\*/);
    assert.doesNotMatch(sChoiceDone, /Flaky|perf-contradicted/i);

    // Inspect replicate envelopes + effective_n + pseudo-replication flag
    const slasReport = await call(tools, ctx, 'egg_inspect', { section: 'slas' });
    assert.match(slasReport, /Metric Roles: downstream_auc \(Gold, noise_floor=0\.0173\), knn_top1 \(Proxy\)/);
    assert.match(slasReport, /Replicates `semi_hard_v1`:/);
    assert.match(slasReport, /downstream_auc=\[0\.51\.\.0\.84\] \(seeds=3, spread=0\.33, effective_n = 3 runs\)/);
    assert.match(slasReport, /knn_top1=\[0\.9\.\.0\.91\] \(seeds=2, spread=0\.01, effective_n = 1 runs \[pseudo-replication: 2 obs > 1 runs\]\)/);
    assert.match(slasReport, /Replicates `nt_xent_v1`:/);
    assert.match(slasReport, /downstream_auc=\[0\.79\.\.0\.81\] \(seeds=3, spread=0\.02, effective_n = 3 runs\) PASS/);
  } finally {
    clearSubzeroEnv();
    rmSync(repRoot, { recursive: true, force: true });
  }

  // 4. `resolve_hyp` workflow step completing cleanly to Done on Tier-2 REFUTATION + record_evidence lineage & effective_n
  const hypRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v070-hyp-'));
  try {
    const { pi, tools } = makeMockPi();
    const ctx = { cwd: hypRoot, hasUI: false };
    pi._handlers.get('session_start')?.({}, ctx);

    await call(tools, ctx, 'egg_init', {
      root_idea: 'hypothesis_study',
    });

    const hypPlan = await call(tools, ctx, 'egg_plan_workflow', {
      steps: [
        { type: 'resolve_hyp', claim: 'semi_hard_beats_ntxent', scope: 'contrastive_bench', min_tier: 2 },
      ],
    });
    assert.match(hypPlan, /`hyp:semi_hard_beats_ntxent`/, 'resolve_hyp must register hyp:<claim> handle');

    await call(tools, ctx, 'egg_submit', {
      id: 'ablation_report_v1',
      author: 'explorer',
      kind: 'report',
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'ablation_report_v1', actor: 'critic' });

    const refutedSnap = await call(tools, ctx, 'egg_observe', {
      action: 'record_evidence',
      ev_id: 'ev_refute_1',
      claim: 'semi_hard_beats_ntxent',
      scope: 'contrastive_bench',
      polarity: 'refutes',
      tier: 2,
      art_id: 'ablation_report_v1',
      run_id: 'ablation_run_42',
      seed: '42',
      split_hash: 'sha256_split_v1',
    });
    assert.match(refutedSnap, /Root status : \*\*Done\*\*/, 'ResolveHyp must complete cleanly to Done on Tier-2 refutation');

    // Add a second evidence observation sharing the same run_id to verify effective_n = 1 distinct runs
    await call(tools, ctx, 'egg_observe', {
      action: 'record_evidence',
      ev_id: 'ev_refute_2',
      claim: 'semi_hard_beats_ntxent',
      scope: 'contrastive_bench',
      polarity: 'refutes',
      tier: 2,
      art_id: 'ablation_report_v1',
      run_id: 'ablation_run_42',
      seed: '42',
      split_hash: 'sha256_split_v1',
    });

    const evInspect = await call(tools, ctx, 'egg_inspect', { section: 'evidence' });
    assert.match(evInspect, /ResolveHyp `semi_hard_beats_ntxent` \(contrastive_bench, min_tier=T2\): RESOLVED: REFUTED/);
    assert.match(evInspect, /effective_n = 1 distinct runs.*shared run_id/);
    assert.match(evInspect, /run_id=ablation_run_42, seed=42, split_hash=sha256_split_v1/);

    const allInspect = await call(tools, ctx, 'egg_inspect', { section: 'all' });
    assert.match(allInspect, /ResolveHyp `semi_hard_beats_ntxent`/);
  } finally {
    clearSubzeroEnv();
    rmSync(hypRoot, { recursive: true, force: true });
  }

  console.log('PASS [Suite 10]: v0.7.0 Plane 8 (DeclareMetric Gold/Proxy, [proxy-choice-metric], eval_replicate + MinSeeds/MaxSpread, ResolveHyp refutation -> Done, AcquireResource [resource-contention], RecordEvidence lineage & effective_n)');
}

// ============================================================================
// Suite 11: v0.7.1 Fixes (Explorer report implements guard, same-spec uses
//           auto-supersede, actionable error hints, in-place set_sla update)
// ============================================================================
async function testV071Fixes() {
  const projectRoot = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-v071-'));

  try {
    const { pi, tools } = makeMockPi();
    const ctx = { cwd: projectRoot, hasUI: false };
    pi._handlers.get('session_start')?.({}, ctx);

    const stateFile = path.join(projectRoot, '.egg-memory', 'state.jsonl');
    const readEvents = () =>
      readFileSync(stateFile, 'utf8')
        .split('\n')
        .filter((l) => l.trim())
        .map((l) => {
          const parsed = JSON.parse(l);
          return parsed?.event === 'V4' ? parsed.inner : parsed;
        });

    // 1. Initialize with downstream specs and initial SLA `tests_passed >= 100`
    await call(tools, ctx, 'egg_init', {
      root_idea: 'commit0_lib',
      specs: [
        { name: 'dep', dom: 'Unit', cod: 'DepEnv' },
        { name: 'h', dom: 'DepEnv', cod: 'HarnessEnv' },
        { name: 'downstream', dom: 'Unit', cod: 'VerifiedLib' },
      ],
      slas: [{ metric: 'tests_passed', min_lo: 100, max_hi: 1000 }],
    });

    await call(tools, ctx, 'egg_plan_workflow', {
      steps: [
        { kind: 'parallel_explore', topics: ['eda', 'eda2'] },
        { kind: 'refine', term: 'spec:dep' },
        { kind: 'refine', term: 'spec:h' },
        { kind: 'refine', term: 'spec:downstream' },
      ],
    });

    // 2. Explorer submits report with BOTH `topic` (and `explore_topic`) AND downstream `implements`:
    //    MUST omit `implements`, emit clear note, and produce ZERO `[inactive-spec-submit]` proto-errors!
    const repOut1 = await call(tools, ctx, 'egg_submit', {
      id: 'rep_eda_r1',
      author: 'explorer',
      kind: 'report',
      topic: 'eda',
      implements: 'spec:downstream',
      content_sha: '.agents/reports/eda.md',
    });
    assert.match(
      repOut1,
      /Note: exploration reports close Explore\(eda\) via TagExploreArtifact and do not bind to downstream 'implements' specs — omitted 'implements' to prevent \[inactive-spec-submit\]\./,
      'explorer report submit must include exact omission note'
    );
    const repSnap1 = repOut1.split('\n\n').slice(1).join('\n\n');
    assert.doesNotMatch(repSnap1, /inactive-spec-submit|PROTO-ERRORS/i, 'omitting implements on explore report must prevent [inactive-spec-submit]');

    const repOut2 = await call(tools, ctx, 'egg_submit', {
      id: 'rep_eda2_r1',
      author: 'explorer',
      kind: 'report',
      explore_topic: 'eda2',
      implements: 'spec:downstream',
      content_sha: '.agents/reports/eda2.md',
    });
    assert.match(
      repOut2,
      /Note: exploration reports close Explore\(eda2\) via TagExploreArtifact and do not bind to downstream 'implements' specs — omitted 'implements' to prevent \[inactive-spec-submit\]\./
    );
    const repSnap2 = repOut2.split('\n\n').slice(1).join('\n\n');
    assert.doesNotMatch(repSnap2, /inactive-spec-submit|PROTO-ERRORS/i);

    const repEv1 = readEvents().find((e) => e.event === 'RegisterArtifact' && e.record?.id === 'rep_eda_r1');
    assert.ok(repEv1, 'rep_eda_r1 must be registered');
    assert.equal(repEv1.record.implements, null, 'rep_eda_r1 implements must be omitted (null)');
    const tagEv1 = readEvents().find((e) => e.event === 'TagExploreArtifact' && e.art_id === 'rep_eda_r1' && e.topic === 'eda');
    assert.ok(tagEv1, 'TagExploreArtifact must still be emitted for eda');

    // Critic closes both exploration topics cleanly -> unlocks spec:dep
    await call(tools, ctx, 'egg_verify', { action: 'pass_critic', art_id: 'rep_eda_r1', actor: 'critic' });
    const afterExplore = await call(tools, ctx, 'egg_verify', { action: 'pass_critic', art_id: 'rep_eda2_r1', actor: 'critic' });
    assert.doesNotMatch(afterExplore, /inactive-spec-submit/i);
    assert.doesNotMatch(afterExplore, /^- explore\s+:/m, 'both explore topics must close cleanly');

    // 3. Actionable error hints:
    //    3a. `egg_add_contender` rejecting BOTH `term` and `stages`
    const bothErr = await callExpectError(tools, ctx, 'egg_add_contender', {
      choice: 'dummy_choice',
      approach_id: 'bad_both',
      term: 'spec:downstream',
      stages: [{ name: 'st_1', dom: 'Unit', cod: 'VerifiedLib' }],
      sla_checks: [{ metric: 'tests_passed', op: 'ge', value: 1 }],
    });
    assert.match(
      bothErr,
      /Pass EITHER 'stages' \(recommended for decomposed contenders\) OR 'term' \(monolithic\), not both\./,
      'egg_add_contender must reject term + stages with actionable hint'
    );

    //    3b. `egg_submit` rejecting string `exports` with concrete example
    const badExportsErr = await callExpectError(tools, ctx, 'egg_submit', {
      id: 'bad_exports_r1',
      author: 'builder',
      implements: 'spec:dep',
      exports: ['foo'],
    });
    assert.match(
      badExportsErr,
      /exports must be an array of \{ file, symbols, signature\? \} objects, e\.g\. \[\{ file: "src\/ops\.py", symbols: \["mul", "add"\] \}\]/,
      'egg_submit must reject string exports with explicit example'
    );

    // 4. Same-spec revision `uses` auto-upgrade:
    //    Prove `dep_r1`, submit `h_r1` (spec:h), then submit `h_r2` (spec:h) with `uses: ['h_r1', 'dep_r1']`.
    //    `h_r1` MUST be stripped from `uses` and auto-linked via non-breaking SupersedeArtifact(h_r1 -> h_r2);
    //    retracting `h_r1` MUST NOT taint `h_r2`!
    await call(tools, ctx, 'egg_submit', {
      id: 'dep_r1',
      author: 'builder',
      implements: 'spec:dep',
      exports: [{ file: 'src/dep.py', symbols: ['init_dep'] }],
    });
    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'dep_r1', actor: 'critic' });

    await call(tools, ctx, 'egg_submit', {
      id: 'h_r1',
      author: 'builder',
      implements: 'spec:h',
      uses: ['dep_r1'],
      exports: [{ file: 'src/h.py', symbols: ['run_h_v1'] }],
    });

    const hR2Out = await call(tools, ctx, 'egg_submit', {
      id: 'h_r2',
      author: 'builder',
      implements: 'spec:h',
      uses: ['h_r1', 'dep_r1'],
      exports: [{ file: 'src/h.py', symbols: ['run_h_v2'] }],
    });
    assert.match(hR2Out, /non-breaking supersede instead of runtime 'uses'/i, 'h_r2 must report auto-upgrade to non-breaking supersede');

    const eventsAfterHR2 = readEvents();
    const hR2Reg = eventsAfterHR2.find((e) => e.event === 'RegisterArtifact' && e.record?.id === 'h_r2');
    assert.ok(hR2Reg, 'h_r2 must be registered');
    assert.deepEqual(
      hR2Reg.record.uses,
      [['dep_r1', '*']],
      'same-spec parent h_r1 must be stripped from runtime uses while keeping upstream dep_r1'
    );
    const autoSupEv = eventsAfterHR2.find(
      (e) => e.event === 'SupersedeArtifact' && e.old_art === 'h_r1' && e.new_art === 'h_r2' && e.breaking === false
    );
    assert.ok(autoSupEv, 'non-breaking SupersedeArtifact(h_r1 -> h_r2) must be emitted atomically');

    await call(tools, ctx, 'egg_verify', { action: 'pass_both', art_id: 'h_r2', actor: 'critic' });

    // Retract h_r1 -> h_r2 MUST NOT be tainted and downstream MUST stay unlocked!
    const afterRetract = await call(tools, ctx, 'egg_observe', {
      action: 'retract',
      art_id: 'h_r1',
      reason: 'superseded by h_r2',
    });
    assert.doesNotMatch(afterRetract, /taint|flaw|h_r2.*fail/i, 'retracting h_r1 must NOT taint h_r2');
    assert.match(afterRetract, /downstream/, 'spec:h remains proven via h_r2 so spec:downstream stays active');

    // 5. Re-calling `egg_plan({ action: 'set_sla', metric, min_lo, max_hi })` updates SLA in place
    //    instead of stacking duplicates (verified via Rust `tick`!).
    const afterUpdateSla = await call(tools, ctx, 'egg_plan', {
      action: 'set_sla',
      metric: 'tests_passed',
      min_lo: 50,
      max_hi: 1000,
    });
    assert.match(afterUpdateSla, /`tests_passed` \[50\.\.1000\]/, 'updated SLA [50..1000] must be active');
    assert.doesNotMatch(afterUpdateSla, /\[100\.\.1000\]/, 'old SLA [100..1000] must be replaced in place, not stacked');

    await call(tools, ctx, 'egg_submit', {
      id: 'downstream_r1',
      author: 'builder',
      implements: 'spec:downstream',
      uses: ['h_r2'],
    });
    await call(tools, ctx, 'egg_verify', {
      action: 'eval_perf',
      art_id: 'downstream_r1',
      metric: 'tests_passed',
      lo: 75,
      hi: 75,
      actor: 'critic',
    });
    const finalSnap = await call(tools, ctx, 'egg_verify', {
      action: 'pass_both',
      art_id: 'downstream_r1',
      actor: 'critic',
    });
    assert.doesNotMatch(finalSnap, /SLA FAIL/i, 'value 75 satisfies updated SLA [50..1000] with zero stale [100..1000] failure');
    assert.match(finalSnap, /Root status : \*\*Done\*\*/, 'workflow completes cleanly to Done');

    console.log('PASS [Suite 11]: v0.7.1 fixes (explorer report implements guard, same-spec uses auto-supersede, actionable error hints, in-place set_sla update)');
  } finally {
    clearSubzeroEnv();
    rmSync(projectRoot, { recursive: true, force: true });
  }
}

await testV4Compatibility();
await testDivideAndConquer();
await testValidationAndAndCombinator();
await testV51DogfoodRegressions();
await testV6Upgrades();
await testQFleetReplayHandlesZeroStarvation();
await testV061Fixes();
await testV062Features();
await testV063Fixes();
await testV070Plane8EmpiricalDS();
await testV071Fixes();
console.log('ALL EGG-MIND PI EXTENSION TESTS PASSED!');
