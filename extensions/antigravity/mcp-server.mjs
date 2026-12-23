#!/usr/bin/env node
/**
 * Zero-dependency JSON-RPC 2.0 stdio MCP server for egg-mind in Antigravity.
 *
 * Exposes all 13 `egg_*` tools backed by `extensions/pi/lib/tools.mjs` with full
 * `SUBZERO_AGENT_NAME`, `SUBZERO_TASK_ID`, and `SUBZERO_PROJECT_ROOT` parity.
 *
 * Workspace root precedence:
 *   1. `SUBZERO_PROJECT_ROOT` (tamper-proof child routing)
 *   2. Per-call `params.project_root` (stripped before forwarding)
 *   3. `EGG_PROJECT_ROOT`
 *   4. Client-reported MCP `roots/list` (when client advertises `capabilities.roots`)
 *   5. `process.cwd()` (stripping `/.agents/plugins/<name>` if launched from a workspace plugin dir)
 */

import { StringDecoder } from 'node:string_decoder';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createEggTools } from '../pi/lib/tools.mjs';

const PKG_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const WORKSPACE_PLUGIN_SUFFIX_RE = /[\\/]\.agents[\\/]plugins[\\/][^\\/]+$/;

function readVersion() {
  try {
    const pkg = JSON.parse(readFileSync(path.join(PKG_ROOT, 'package.json'), 'utf8'));
    return typeof pkg?.version === 'string' ? pkg.version : '0.7.1';
  } catch {
    return '0.7.1';
  }
}

function fallbackCwd() {
  const cwd = process.cwd();
  if (WORKSPACE_PLUGIN_SUFFIX_RE.test(cwd)) {
    return cwd.replace(WORKSPACE_PLUGIN_SUFFIX_RE, '') || cwd;
  }
  return cwd;
}

const SERVER_INFO = { name: 'egg-mind', version: readVersion() };
const DEFAULT_PROTOCOL_VERSION = '2024-11-05';

let clientSupportsRoots = false;
let cachedWorkspaceRoot; // undefined = unqueried, null = queried & empty, string = resolved path
let nextServerReqId = 1;
const pendingServerRequests = new Map();

const tools = createEggTools({
  getCwd: () => process.env.EGG_PROJECT_ROOT || cachedWorkspaceRoot || fallbackCwd(),
});
const toolMap = new Map(tools.map((t) => [t.name, t]));

function withProjectRootSchema(schema) {
  if (!schema || typeof schema !== 'object') return { type: 'object', properties: {} };
  return {
    ...schema,
    properties: {
      ...(schema.properties || {}),
      project_root: {
        type: 'string',
        description:
          'Optional workspace directory containing .egg-memory/. Ignored when SUBZERO_PROJECT_ROOT is set.',
      },
    },
  };
}

process.stdout.on('error', (err) => {
  if (err?.code === 'EPIPE') process.exit(0);
});

function send(msg) {
  process.stdout.write(JSON.stringify(msg) + '\n');
}

function sendResult(id, result) {
  send({ jsonrpc: '2.0', id, result });
}

function sendError(id, code, message, data) {
  const err = { code, message };
  if (data !== undefined) err.data = data;
  send({ jsonrpc: '2.0', id, error: err });
}

function requestClientRoots() {
  if (!clientSupportsRoots) return Promise.resolve(null);
  const id = `egg-roots-${nextServerReqId++}`;
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      pendingServerRequests.delete(id);
      resolve(null);
    }, 3000);
    pendingServerRequests.set(id, (resp) => {
      clearTimeout(timer);
      const roots = resp?.result?.roots;
      if (Array.isArray(roots)) {
        for (const r of roots) {
          if (typeof r?.uri === 'string' && r.uri.startsWith('file://')) {
            try {
              resolve(fileURLToPath(r.uri));
              return;
            } catch {
              /* ignore malformed URI */
            }
          }
        }
      }
      resolve(null);
    });
    send({ jsonrpc: '2.0', id, method: 'roots/list' });
  });
}

async function handleRequest(msg) {
  const hasId = msg && Object.prototype.hasOwnProperty.call(msg, 'id') && msg.id !== undefined;
  const id = hasId ? msg.id : null;
  const method = msg?.method;

  if (typeof method !== 'string') {
    if (hasId) sendError(id, -32600, 'Invalid Request: missing method');
    return;
  }

  // Notifications carry no id and expect no response.
  if (!hasId || method.startsWith('notifications/')) {
    if (method === 'notifications/roots/list_changed') {
      cachedWorkspaceRoot = undefined;
    }
    return;
  }

  try {
    if (method === 'initialize') {
      clientSupportsRoots = Boolean(msg.params?.capabilities?.roots);
      cachedWorkspaceRoot = undefined;
      const clientVersion =
        typeof msg.params?.protocolVersion === 'string' && msg.params.protocolVersion.trim()
          ? msg.params.protocolVersion.trim()
          : DEFAULT_PROTOCOL_VERSION;
      sendResult(id, {
        protocolVersion: clientVersion,
        capabilities: { tools: {} },
        serverInfo: SERVER_INFO,
      });
      return;
    }

    if (method === 'ping') {
      sendResult(id, {});
      return;
    }

    if (method === 'tools/list') {
      sendResult(id, {
        tools: tools.map((t) => ({
          name: t.name,
          description: t.description,
          inputSchema: withProjectRootSchema(t.parameters),
        })),
      });
      return;
    }

    if (method === 'tools/call') {
      const name = msg.params?.name;
      const tool = typeof name === 'string' ? toolMap.get(name) : undefined;
      if (!tool) {
        sendError(id, -32602, `Unknown tool: ${String(name)}`);
        return;
      }

      const rawArgs =
        msg.params?.arguments && typeof msg.params.arguments === 'object' && !Array.isArray(msg.params.arguments)
          ? { ...msg.params.arguments }
          : {};
      let projectRoot;
      if (typeof rawArgs.project_root === 'string' && rawArgs.project_root.trim()) {
        projectRoot = rawArgs.project_root.trim();
      }
      delete rawArgs.project_root;

      if (
        !process.env.SUBZERO_PROJECT_ROOT &&
        !projectRoot &&
        !process.env.EGG_PROJECT_ROOT &&
        cachedWorkspaceRoot === undefined &&
        clientSupportsRoots
      ) {
        cachedWorkspaceRoot = await requestClientRoots();
      }

      const ctx = projectRoot ? { cwd: projectRoot } : undefined;
      const res = await tool.execute(rawArgs, ctx);
      const content = Array.isArray(res?.content)
        ? res.content
        : [{ type: 'text', text: String(res ?? '') }];
      const callResult = { content };
      if (res?.isError) callResult.isError = true;
      sendResult(id, callResult);
      return;
    }

    sendError(id, -32601, `Method not found: ${method}`);
  } catch (err) {
    sendError(id, -32603, err?.message ?? String(err));
  }
}

const decoder = new StringDecoder('utf8');
let buffer = '';
let queue = Promise.resolve();

function handleLine(line) {
  const trimmed = line.trim();
  if (!trimmed) return;
  let msg;
  try {
    msg = JSON.parse(trimmed);
  } catch (err) {
    queue = queue.then(() => sendError(null, -32700, `Parse error: ${err?.message ?? String(err)}`));
    return;
  }

  // Deliver client responses to server-initiated requests (e.g. roots/list) immediately
  // without waiting behind an in-flight tools/call in `queue`.
  if (
    msg &&
    Object.prototype.hasOwnProperty.call(msg, 'id') &&
    msg.method === undefined &&
    pendingServerRequests.has(msg.id)
  ) {
    const resolve = pendingServerRequests.get(msg.id);
    pendingServerRequests.delete(msg.id);
    resolve(msg);
    return;
  }

  queue = queue
    .then(async () => {
      await handleRequest(msg);
    })
    .catch((err) => {
      process.stderr.write(`[egg-mind mcp] unhandled error: ${err?.message ?? String(err)}\n`);
    });
}

process.stdin.on('data', (chunk) => {
  buffer += decoder.write(chunk);
  let idx;
  while ((idx = buffer.indexOf('\n')) !== -1) {
    const line = buffer.slice(0, idx);
    buffer = buffer.slice(idx + 1);
    handleLine(line);
  }
});

process.stdin.on('end', () => {
  buffer += decoder.end();
  if (buffer.trim()) handleLine(buffer);
});

process.stdin.resume();
