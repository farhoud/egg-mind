import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { reconcileSubzeroSettles } from '../pi/lib/settle.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '../..');
const MCP_SERVER = path.join(HERE, 'mcp-server.mjs');
const HOOK_SCRIPT = path.join(HERE, 'hook.mjs');
const DIST_PLUGIN = path.join(REPO_ROOT, 'dist-antigravity-plugin');

const EXPECTED_TOOLS = [
  'egg_init',
  'egg_plan_workflow',
  'egg_add_contender',
  'egg_plan',
  'egg_submit',
  'egg_verify',
  'egg_observe',
  'egg_lease',
  'egg_close',
  'egg_next_step',
  'egg_decompose',
  'egg_interfaces',
  'egg_inspect',
];

function startMcpClient({ script = MCP_SERVER, cwd = REPO_ROOT, env = {}, roots = null } = {}) {
  const child = spawn(process.execPath, [script], {
    cwd,
    env: { ...process.env, ...env },
    stdio: ['pipe', 'pipe', 'pipe'],
  });

  let stdoutBuf = '';
  let stderrBuf = '';
  let nextId = 1;
  const pending = new Map();

  child.stdout.setEncoding('utf8');
  child.stderr.setEncoding('utf8');
  child.stderr.on('data', (d) => {
    stderrBuf += d;
  });
  child.stdout.on('data', (chunk) => {
    stdoutBuf += chunk;
    let idx;
    while ((idx = stdoutBuf.indexOf('\n')) !== -1) {
      const line = stdoutBuf.slice(0, idx).trim();
      stdoutBuf = stdoutBuf.slice(idx + 1);
      if (!line) continue;
      const msg = JSON.parse(line);
      if (msg.method === 'roots/list' && msg.id !== undefined) {
        child.stdin.write(
          JSON.stringify({
            jsonrpc: '2.0',
            id: msg.id,
            result: {
              roots: (roots || []).map((r) => ({ uri: pathToFileURL(r).href, name: path.basename(r) })),
            },
          }) + '\n',
        );
        continue;
      }
      if (msg.id !== undefined && pending.has(msg.id)) {
        const { resolve } = pending.get(msg.id);
        pending.delete(msg.id);
        resolve(msg);
      }
    }
  });

  function request(method, params = {}) {
    const id = nextId++;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        pending.delete(id);
        reject(new Error(`MCP request ${method} timed out. stderr: ${stderrBuf}`));
      }, 15_000);
      pending.set(id, {
        resolve: (msg) => {
          clearTimeout(timer);
          resolve(msg);
        },
      });
      child.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n');
    });
  }

  function notify(method, params = {}) {
    child.stdin.write(JSON.stringify({ jsonrpc: '2.0', method, params }) + '\n');
  }

  async function close() {
    child.stdin.end();
    await new Promise((resolve) => {
      child.once('exit', resolve);
      setTimeout(() => {
        child.kill('SIGTERM');
        resolve();
      }, 2000);
    });
  }

  return { request, notify, close, getStderr: () => stderrBuf };
}

function runHook(payload, { script = HOOK_SCRIPT, cwd = REPO_ROOT, env = {} } = {}) {
  const cleanEnv = { ...process.env };
  delete cleanEnv.SUBZERO_TASK_ID;
  delete cleanEnv.SUBZERO_AGENT_NAME;
  delete cleanEnv.SUBZERO_PROJECT_ROOT;
  delete cleanEnv.EGG_DISABLE_COMPACT_CARD;
  delete cleanEnv.EGG_DISABLE_PROMPT_INJECT;
  Object.assign(cleanEnv, env);

  const out = execFileSync(process.execPath, [script], {
    cwd,
    env: cleanEnv,
    input: JSON.stringify(payload),
    encoding: 'utf8',
  });
  return JSON.parse(out.trim());
}

async function testMcpProtocolAndToolList() {
  const client = startMcpClient();
  try {
    const init = await client.request('initialize', {
      protocolVersion: '2024-11-05',
      capabilities: {},
      clientInfo: { name: 'test', version: '1.0' },
    });
    assert.equal(init.result.protocolVersion, '2024-11-05');
    assert.equal(init.result.serverInfo.name, 'egg-mind');
    assert.ok(init.result.capabilities.tools);

    client.notify('notifications/initialized', {});

    const ping = await client.request('ping');
    assert.deepEqual(ping.result, {});

    const listed = await client.request('tools/list');
    const names = listed.result.tools.map((t) => t.name);
    assert.deepEqual(names, EXPECTED_TOOLS);
    for (const t of listed.result.tools) {
      assert.equal(t.inputSchema.type, 'object');
      assert.ok(t.inputSchema.properties.project_root, `${t.name} missing optional project_root schema`);
    }

    const unknown = await client.request('tools/call', { name: 'egg_does_not_exist', arguments: {} });
    assert.equal(unknown.error.code, -32602);
  } finally {
    await client.close();
  }
  console.log('PASS [AGY Suite 1]: MCP stdio initialize, ping, tools/list (all 13 egg_* tools), unknown-tool error');
}

async function testCrossHostBlackboardAndAntiSelfVerify() {
  const ws = mkdtempSync(path.join(tmpdir(), 'egg-agy-ae1-'));
  const decoyWs = mkdtempSync(path.join(tmpdir(), 'egg-agy-decoy-'));
  try {
    // 1. Coordinator initializes & plans via MCP
    const coord = startMcpClient({ cwd: ws });
    try {
      await coord.request('initialize', { protocolVersion: '2024-11-05' });
      const initRes = await coord.request('tools/call', {
        name: 'egg_init',
        arguments: {
          root_idea: 'split_host_demo',
          specs: [{ name: 'AuthMod', dom: 'Unit', cod: 'AuthApi' }],
        },
      });
      assert.ok(!initRes.result.isError, initRes.result.content[0].text);

      const planRes = await coord.request('tools/call', {
        name: 'egg_plan_workflow',
        arguments: {
          plan_id: 'p1',
          steps: [{ kind: 'refine', term: 'spec:AuthMod' }],
        },
      });
      assert.ok(!planRes.result.isError, planRes.result.content[0].text);
    } finally {
      await coord.close();
    }

    // 2. Builder submits via MCP with SUBZERO_AGENT_NAME=builder and SUBZERO_PROJECT_ROOT=ws
    //    (even if it passes project_root: decoyWs, SUBZERO_PROJECT_ROOT must win!)
    const builder = startMcpClient({
      cwd: decoyWs,
      env: {
        SUBZERO_AGENT_NAME: 'builder',
        SUBZERO_TASK_ID: 'task-b1',
        SUBZERO_PROJECT_ROOT: ws,
      },
    });
    try {
      await builder.request('initialize', { protocolVersion: '2024-11-05' });
      const subRes = await builder.request('tools/call', {
        name: 'egg_submit',
        arguments: {
          project_root: decoyWs,
          id: 'auth_v1',
          implements: 'spec:AuthMod',
          content_sha: 'sha_auth_v1',
          exports: [{ file: 'src/auth.ts', symbols: ['login'], signature: 'login(user, pass) -> Token' }],
        },
      });
      assert.ok(!subRes.result.isError, subRes.result.content[0].text);
      assert.ok(!existsSync(path.join(decoyWs, '.egg-memory', 'state.jsonl')), 'decoyWs must remain untouched');

      // AE2: Builder attempts to self-verify by spoofing actor="critic" -> stamped as "builder" and NOT proven
      await builder.request('tools/call', {
        name: 'egg_verify',
        arguments: {
          action: 'pass_both',
          art_id: 'auth_v1',
          actor: 'critic',
          harness_art: 'ci_harness',
        },
      });
      const stateAfterSelf = readFileSync(path.join(ws, '.egg-memory', 'state.jsonl'), 'utf8');
      assert.match(stateAfterSelf, /"kind":"Critic","actor":"builder"/, 'SUBZERO_AGENT_NAME must override spoofed actor');
      assert.doesNotMatch(stateAfterSelf, /"kind":"Critic","actor":"critic"/, 'Spoofed actor must never be recorded');

      const nextAfterSelf = await builder.request('tools/call', { name: 'egg_next_step', arguments: {} });
      assert.doesNotMatch(nextAfterSelf.result.content[0].text, /Done/, 'Self-verified artifact must NOT satisfy goal');

      const ifaceAfterSelf = await builder.request('tools/call', { name: 'egg_interfaces', arguments: {} });
      assert.doesNotMatch(ifaceAfterSelf.result.content[0].text, /\[proven\]/i, 'Self-verified artifact must NOT be proven');
    } finally {
      await builder.close();
    }

    // 3. AE1: Antigravity critic verifies pass_both via MCP -> upgrades to Tier 2 Proven
    const critic = startMcpClient({
      cwd: ws,
      env: {
        SUBZERO_AGENT_NAME: 'critic',
        SUBZERO_TASK_ID: 'task-c1',
        SUBZERO_PROJECT_ROOT: ws,
      },
    });
    try {
      await critic.request('initialize', { protocolVersion: '2024-11-05' });
      const verRes = await critic.request('tools/call', {
        name: 'egg_verify',
        arguments: {
          action: 'pass_both',
          art_id: 'auth_v1',
          harness_art: 'ci_harness',
        },
      });
      assert.ok(!verRes.result.isError, verRes.result.content[0].text);

      const ifaceRes = await critic.request('tools/call', {
        name: 'egg_interfaces',
        arguments: {},
      });
      assert.ok(!ifaceRes.result.isError, ifaceRes.result.content[0].text);
      assert.match(ifaceRes.result.content[0].text, /auth_v1/);
      assert.match(ifaceRes.result.content[0].text, /login\(user, pass\) -> Token/);
    } finally {
      await critic.close();
    }

    // Regression: parent coordinator calling egg_next_step({ project_root: ws }) from a different CWD
    const remoteCoord = startMcpClient({ cwd: decoyWs });
    try {
      await remoteCoord.request('initialize', { protocolVersion: '2024-11-05' });
      const nextRes = await remoteCoord.request('tools/call', {
        name: 'egg_next_step',
        arguments: { project_root: ws },
      });
      assert.ok(!nextRes.result.isError, nextRes.result.content[0].text);
      assert.match(nextRes.result.content[0].text, /Done/);
      assert.match(nextRes.result.content[0].text, /AuthMod/);
    } finally {
      await remoteCoord.close();
    }
    // Regression: MCP client advertising capabilities.roots resolves workspace via roots/list
    // even when the MCP server's own process.cwd() is a plugin directory outside the workspace.
    const rootsWs = mkdtempSync(path.join(tmpdir(), 'egg-agy-roots-'));
    try {
      const rootsClient = startMcpClient({ cwd: decoyWs, roots: [rootsWs] });
      try {
        await rootsClient.request('initialize', {
          protocolVersion: '2024-11-05',
          capabilities: { roots: { listChanged: true } },
        });
        const initRes = await rootsClient.request('tools/call', {
          name: 'egg_init',
          arguments: { root_idea: 'roots_list_demo' },
        });
        assert.ok(!initRes.result.isError, initRes.result.content[0].text);
        assert.ok(existsSync(path.join(rootsWs, '.egg-memory', 'state.jsonl')), 'state.jsonl must be written to MCP root');
        assert.ok(!existsSync(path.join(decoyWs, '.egg-memory', 'state.jsonl')), 'plugin cwd must remain untouched');
      } finally {
        await rootsClient.close();
      }
    } finally {
      rmSync(rootsWs, { recursive: true, force: true });
    }
  } finally {
    rmSync(ws, { recursive: true, force: true });
    rmSync(decoyWs, { recursive: true, force: true });
  }
  console.log('PASS [AGY Suite 2]: Cross-host blackboard parity (AE1) & tamper-proof SUBZERO_AGENT_NAME anti-self-verify (AE2)');
}

async function testHookProtojsonContract() {
  const ws = mkdtempSync(path.join(tmpdir(), 'egg-agy-hook-'));
  try {
    // AE3: Uninitialized workspace -> strictly silent `{}` across all events
    for (const ev of [
      { hookEventName: 'SessionStart', cwd: ws },
      { hookEventName: 'PreInvocation', cwd: ws, invocationNum: 0 },
      { hookEventName: 'Stop', cwd: ws },
    ]) {
      const out = runHook(ev);
      assert.deepEqual(out, {}, `Expected silent {} on uninitialized workspace for ${ev.hookEventName}`);
    }

    // Initialize workspace via MCP
    const coord = startMcpClient({ cwd: ws });
    try {
      await coord.request('initialize', { protocolVersion: '2024-11-05' });
      await coord.request('tools/call', {
        name: 'egg_init',
        arguments: {
          root_idea: 'hook_demo',
          specs: [{ name: 'Core', dom: 'Unit', cod: 'Out' }],
        },
      });
    } finally {
      await coord.close();
    }

    // SessionStart -> valid protojson with <= 1500 char compact state card
    const ss = runHook({ hookEventName: 'SessionStart', cwd: ws });
    assert.deepEqual(Object.keys(ss), ['injectSteps']);
    assert.equal(ss.injectSteps.length, 1);
    const ssText = ss.injectSteps[0].systemMessage.systemMessage;
    assert.ok(ssText.length > 0 && ssText.length <= 1500, `State card length ${ssText.length} out of budget`);
    assert.match(ssText, /Egg Memory State Card/);

    // PreInvocation with invocationNum: 0 and omitted invocationNum (proto3 default) -> injects card
    const pi0 = runHook({ hookEventName: 'PreInvocation', cwd: ws, invocationNum: 0 });
    assert.deepEqual(Object.keys(pi0), ['injectSteps']);
    assert.ok(pi0.injectSteps[0].systemMessage.systemMessage.length <= 1500);

    const piOmitted = runHook({ hookEventName: 'PreInvocation', workspacePaths: [ws] });
    assert.deepEqual(Object.keys(piOmitted), ['injectSteps']);

    // PreInvocation with invocationNum > 0 -> silent `{}`
    const pi2 = runHook({ hookEventName: 'PreInvocation', cwd: ws, invocationNum: 2 });
    assert.deepEqual(pi2, {});

    // Stop -> silent `{}`
    const stopOut = runHook({ hookEventName: 'Stop', cwd: ws });
    assert.deepEqual(stopOut, {});

    // Child worker (SUBZERO_TASK_ID set) -> emits role invariants alone, not coordinator state card
    const childOut = runHook(
      { hookEventName: 'SessionStart', cwd: ws },
      { env: { SUBZERO_TASK_ID: 'child-1', SUBZERO_AGENT_NAME: 'critic', SUBZERO_PROJECT_ROOT: ws } },
    );
    assert.deepEqual(Object.keys(childOut), ['injectSteps']);
    const childText = childOut.injectSteps[0].systemMessage.systemMessage;
    assert.match(childText, /critic/i);
    assert.doesNotMatch(childText, /Egg Memory State Card/);
  } finally {
    rmSync(ws, { recursive: true, force: true });
  }
  console.log('PASS [AGY Suite 3]: Hook protojson contract (AE3 silent uninitialized, <=1500 card, invocationNum debounce, child invariants)');
}

async function testSettleCursorReconciliation() {
  const ws = mkdtempSync(path.join(tmpdir(), 'egg-agy-settle-'));
  try {
    // Initialize workspace + lease worker w1 on a branch goal
    const coord = startMcpClient({ cwd: ws });
    try {
      await coord.request('initialize', { protocolVersion: '2024-11-05' });
      await coord.request('tools/call', {
        name: 'egg_init',
        arguments: {
          root_idea: 'settle_demo',
          specs: [{ name: 'ModA', dom: 'Unit', cod: 'ResA' }],
        },
      });
      await coord.request('tools/call', {
        name: 'egg_plan_workflow',
        arguments: {
          plan_id: 'p1',
          steps: [{ kind: 'refine', term: 'spec:ModA' }],
        },
      });
      const leaseRes = await coord.request('tools/call', {
        name: 'egg_lease',
        arguments: {
          action: 'assign',
          worker_id: 'w1',
          target: 'refine:spec:ModA',
        },
      });
      assert.ok(!leaseRes.result.isError, leaseRes.result.content[0].text);
    } finally {
      await coord.close();
    }

    // AE5: Missing .agents/subzero/ -> silent no-op with zero errors
    const noopRes = await reconcileSubzeroSettles(ws);
    assert.equal(noopRes.processed, 0);
    assert.equal(noopRes.skipped, 'no_subzero_log');
    assert.ok(!existsSync(path.join(ws, '.egg-memory', 'settle-errors.log')));

    // AE4: Two consecutive non-transient failures with cap_on_fail: "true" -> ReleaseWorker + CapBranch
    const subzeroDir = path.join(ws, '.agents', 'subzero');
    mkdirSync(subzeroDir, { recursive: true });
    const logPath = path.join(subzeroDir, 'settles.jsonl');

    // First failure (non-transient) + transient timeout (ignored for failure counter)
    const f1 = {
      ts: new Date().toISOString(),
      taskId: 't-1',
      turn: 1,
      agent: 'builder',
      status: 'failed',
      failureKind: 'error',
      meta: { worker_id: 'w1', cap_on_fail: 'true', max_failures: '2' },
    };
    const fTransient = {
      ts: new Date().toISOString(),
      taskId: 't-2',
      turn: 1,
      agent: 'builder',
      status: 'failed',
      failureKind: 'timeout',
      meta: { worker_id: 'w1', cap_on_fail: 'true', max_failures: '2' },
    };
    writeFileSync(logPath, `${JSON.stringify(f1)}\n${JSON.stringify(fTransient)}\n`, 'utf8');

    // Reconcile via Stop hook
    const stop1 = runHook({ hookEventName: 'Stop', cwd: ws });
    assert.deepEqual(stop1, {});

    const failuresAfter1 = JSON.parse(readFileSync(path.join(ws, '.egg-memory', 'failures.json'), 'utf8'));
    assert.equal(failuresAfter1.w1, 1, 'Transient timeout must not increment failures.json');

    // Re-lease w1 so second failure has an active leasedGoal to CapBranch
    const coord2 = startMcpClient({ cwd: ws });
    try {
      await coord2.request('initialize', { protocolVersion: '2024-11-05' });
      const lease2 = await coord2.request('tools/call', {
        name: 'egg_lease',
        arguments: { action: 'assign', worker_id: 'w1', target: 'refine:spec:ModA' },
      });
      assert.ok(!lease2.result.isError, lease2.result.content[0].text);
    } finally {
      await coord2.close();
    }

    // Append second non-transient failure
    const f2 = {
      ts: new Date().toISOString(),
      taskId: 't-3',
      turn: 2,
      agent: 'builder',
      status: 'failed',
      failureKind: 'max_turns',
      meta: { worker_id: 'w1', cap_on_fail: 'true', max_failures: '2' },
    };
    writeFileSync(logPath, readFileSync(logPath, 'utf8') + `${JSON.stringify(f2)}\n`, 'utf8');

    runHook({ hookEventName: 'Stop', cwd: ws });

    const stateLines = readFileSync(path.join(ws, '.egg-memory', 'state.jsonl'), 'utf8');
    assert.match(stateLines, /"ReleaseWorker"/);
    assert.match(stateLines, /"CapBranch"/);
    const failuresAfter2 = JSON.parse(readFileSync(path.join(ws, '.egg-memory', 'failures.json'), 'utf8'));
    assert.equal(failuresAfter2.w1, 2);

    const settlesBefore = readFileSync(path.join(ws, '.egg-memory', 'settles.jsonl'), 'utf8').trim().split('\n');
    assert.equal(settlesBefore.length, 3);

    // Idempotency: re-running hook must NOT double-process lines
    runHook({ hookEventName: 'Stop', cwd: ws });
    const settlesAfter = readFileSync(path.join(ws, '.egg-memory', 'settles.jsonl'), 'utf8').trim().split('\n');
    assert.equal(settlesAfter.length, 3);

    // Truncation to 0 bytes must persist reset cursor so subsequent regrowth is read from byte 0
    writeFileSync(logPath, '', 'utf8');
    const zeroRes = await reconcileSubzeroSettles(ws);
    assert.equal(zeroRes.processed, 0);
    const savedZero = JSON.parse(readFileSync(path.join(ws, '.egg-memory', 'subzero-settles.cursor.json'), 'utf8'));
    assert.equal(savedZero.offset, 0);

    // Malformed line + partial trailing line without newline
    const fCompleted = {
      ts: new Date().toISOString(),
      taskId: 't-4',
      turn: 1,
      agent: 'builder',
      status: 'completed',
      meta: { worker_id: 'w1' },
    };
    const partialLine = JSON.stringify({
      ts: new Date().toISOString(),
      taskId: 't-5',
      turn: 1,
      agent: 'builder',
      status: 'completed',
      meta: { worker_id: 'w2' },
    });
    writeFileSync(logPath, `not-json\n123\n${JSON.stringify(fCompleted)}\n${partialLine}`, 'utf8');
    const truncRes = await reconcileSubzeroSettles(ws);
    assert.equal(truncRes.processed, 1, 'Should skip malformed/non-object lines and leave partial trailing line');
    const failuresAfterReset = JSON.parse(readFileSync(path.join(ws, '.egg-memory', 'failures.json'), 'utf8'));
    assert.equal(failuresAfterReset.w1, undefined, 'Completed turn must clear failure counter');

    // Completing the trailing newline processes t-5 on next reconcile
    writeFileSync(logPath, readFileSync(logPath, 'utf8') + '\n', 'utf8');
    const tailRes = await reconcileSubzeroSettles(ws);
    assert.equal(tailRes.processed, 1);
  } finally {
    rmSync(ws, { recursive: true, force: true });
  }
  console.log('PASS [AGY Suite 4]: Durable settle-log reconciliation (AE4 cap_on_fail + idempotency + truncation, AE5 standalone no-op)');
}

async function testDistPluginBundle() {
  assert.ok(existsSync(DIST_PLUGIN), 'dist-antigravity-plugin/ missing — run `npm run release:antigravity:build` first');
  const pluginManifest = JSON.parse(readFileSync(path.join(DIST_PLUGIN, 'plugin.json'), 'utf8'));
  assert.equal(pluginManifest.name, 'egg-mind');

  const pkg = JSON.parse(readFileSync(path.join(DIST_PLUGIN, 'package.json'), 'utf8'));
  assert.equal(pkg.type, 'module');

  const mcpCfg = JSON.parse(readFileSync(path.join(DIST_PLUGIN, 'mcp_config.json'), 'utf8'));
  assert.ok(mcpCfg.mcpServers['egg-mind']);
  const serverEntry = path.resolve(DIST_PLUGIN, mcpCfg.mcpServers['egg-mind'].args[0]);
  assert.ok(existsSync(serverEntry));

  const hooksCfg = JSON.parse(readFileSync(path.join(DIST_PLUGIN, 'hooks.json'), 'utf8'));
  assert.ok(Array.isArray(hooksCfg['egg-mind'].SessionStart));
  assert.ok(Array.isArray(hooksCfg['egg-mind'].PreInvocation));
  assert.ok(Array.isArray(hooksCfg['egg-mind'].Stop));
  assert.ok(existsSync(path.join(DIST_PLUGIN, 'rules', 'AGENTS.md')));

  for (const skill of [
    'egg-mind-seed',
    'egg-mind-coordinator',
    'egg-mind-explorer',
    'egg-mind-builder',
    'egg-mind-critic',
  ]) {
    assert.ok(existsSync(path.join(DIST_PLUGIN, 'skills', skill, 'SKILL.md')), `Missing bundled skill ${skill}`);
  }

  // Spawn bundled MCP server from an external temp workspace CWD
  const extWs = mkdtempSync(path.join(tmpdir(), 'egg-agy-dist-'));
  try {
    const client = startMcpClient({ script: serverEntry, cwd: extWs });
    try {
      await client.request('initialize', { protocolVersion: '2024-11-05' });
      const listed = await client.request('tools/list');
      assert.deepEqual(
        listed.result.tools.map((t) => t.name),
        EXPECTED_TOOLS,
      );
    } finally {
      await client.close();
    }

    // Run bundled hook from DIST_PLUGIN CWD (matching Antigravity's hooks.json CWD contract)
    const hookOut = runHook(
      { hookEventName: 'SessionStart', cwd: extWs },
      { script: path.join(DIST_PLUGIN, 'extensions/antigravity/hook.mjs'), cwd: DIST_PLUGIN },
    );
    assert.deepEqual(hookOut, {});
  } finally {
    rmSync(extWs, { recursive: true, force: true });
  }
  console.log('PASS [AGY Suite 5]: dist-antigravity-plugin/ bundle layout, manifests, skills, and out-of-repo MCP + hook smoke');
}

await testMcpProtocolAndToolList();
await testCrossHostBlackboardAndAntiSelfVerify();
await testHookProtojsonContract();
await testSettleCursorReconciliation();
await testDistPluginBundle();
console.log('ALL EGG-MIND ANTIGRAVITY PLUGIN TESTS PASSED!');
