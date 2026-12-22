#!/usr/bin/env node
/**
 * Zero-dependency JSON-RPC 2.0 stdio MCP server for egg-mind in Antigravity.
 *
 * Exposes all 13 `egg_*` tools backed by `extensions/pi/lib/tools.mjs` with full
 * `SUBZERO_AGENT_NAME`, `SUBZERO_TASK_ID`, and `SUBZERO_PROJECT_ROOT` parity.
 */

import { StringDecoder } from 'node:string_decoder';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createEggTools } from '../pi/lib/tools.mjs';

const PKG_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

function readVersion() {
  try {
    const pkg = JSON.parse(readFileSync(path.join(PKG_ROOT, 'package.json'), 'utf8'));
    return typeof pkg?.version === 'string' ? pkg.version : '0.7.1';
  } catch {
    return '0.7.1';
  }
}

const SERVER_INFO = { name: 'egg-mind', version: readVersion() };
const DEFAULT_PROTOCOL_VERSION = '2024-11-05';

const tools = createEggTools({
  getCwd: () => process.env.EGG_PROJECT_ROOT || process.cwd(),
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
    return;
  }

  try {
    if (method === 'initialize') {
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

function enqueueLine(line) {
  const trimmed = line.trim();
  if (!trimmed) return;
  queue = queue
    .then(async () => {
      let msg;
      try {
        msg = JSON.parse(trimmed);
      } catch (err) {
        sendError(null, -32700, `Parse error: ${err?.message ?? String(err)}`);
        return;
      }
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
    enqueueLine(line);
  }
});

process.stdin.on('end', () => {
  buffer += decoder.end();
  if (buffer.trim()) enqueueLine(buffer);
});

process.stdin.resume();
