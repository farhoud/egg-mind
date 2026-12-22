#!/usr/bin/env node
/**
 * Antigravity lifecycle hook runner for egg-mind (`SessionStart`, `PreInvocation`, `Stop`).
 *
 * Strictly emits Antigravity camelCase protojson on stdout:
 *   - `{}` when `.egg-memory/state.jsonl` is absent, on `Stop`, or on `PreInvocation` with `invocationNum > 0`.
 *   - `{"injectSteps":[{"systemMessage":{"systemMessage":"..."}}]}` on `SessionStart` or `PreInvocation` (`invocationNum === 0`)
 *     when initialized:
 *       - Parent coordinator (`!trustedChildTaskId()`): `buildCompactionStateCard(root, reason)` (<= 1,500 chars)
 *       - Subzero child worker (`trustedChildTaskId()`): `buildRoleInvariants(detectEggRole())`
 *
 * Also reconciles `.agents/subzero/settles.jsonl` at zero model tokens for the parent coordinator
 * on `SessionStart`, `PreInvocation`, and `Stop` (silent no-op if absent).
 */

import { appendFileSync } from 'node:fs';
import path from 'node:path';
import { hasState, memoryDir, trustedChildTaskId } from '../pi/lib/state.mjs';
import { buildCompactionStateCard } from '../pi/lib/runner.mjs';
import { buildRoleInvariants, detectEggRole } from '../pi/lib/prompts.mjs';
import { reconcileSubzeroSettles } from '../pi/lib/settle.mjs';

function readStdin() {
  return new Promise((resolve) => {
    const chunks = [];
    process.stdin.on('data', (chunk) => chunks.push(chunk));
    process.stdin.on('end', () => resolve(Buffer.concat(chunks).toString('utf8')));
    process.stdin.on('error', () => resolve(''));
    process.stdin.resume();
  });
}

function resolveHookRoot(payload) {
  if (process.env.SUBZERO_PROJECT_ROOT) return process.env.SUBZERO_PROJECT_ROOT;
  if (typeof payload?.cwd === 'string' && payload.cwd.trim()) return payload.cwd.trim();
  if (Array.isArray(payload?.workspacePaths)) {
    const first = payload.workspacePaths.find((p) => typeof p === 'string' && p.trim());
    if (first) return first.trim();
  }
  return process.cwd();
}

function logSettleError(root, err) {
  try {
    if (hasState(root)) {
      appendFileSync(
        path.join(memoryDir(root), 'settle-errors.log'),
        `${new Date().toISOString()} hook settle reconcile error: ${err?.message ?? String(err)}\n`
      );
    }
  } catch {
    /* Never disrupt hook stdout. */
  }
}

async function main() {
  const raw = (await readStdin()).trim();
  let payload = {};
  if (raw) {
    try {
      payload = JSON.parse(raw);
    } catch {
      process.stdout.write('{}\n');
      return;
    }
  }

  const root = resolveHookRoot(payload);
  if (!hasState(root)) {
    process.stdout.write('{}\n');
    return;
  }

  const eventName = typeof payload?.hookEventName === 'string' ? payload.hookEventName : '';
  const isChild = Boolean(trustedChildTaskId());

  if (!isChild && (eventName === 'SessionStart' || eventName === 'PreInvocation' || eventName === 'Stop')) {
    try {
      await reconcileSubzeroSettles(root);
    } catch (err) {
      logSettleError(root, err);
    }
  }

  const invNum = Number(payload?.invocationNum ?? 0);
  const shouldInject =
    eventName === 'SessionStart' || (eventName === 'PreInvocation' && Number.isFinite(invNum) && invNum === 0);

  if (!shouldInject) {
    process.stdout.write('{}\n');
    return;
  }

  let text = '';
  if (isChild) {
    if (process.env.EGG_DISABLE_PROMPT_INJECT !== '1') {
      text = buildRoleInvariants(detectEggRole());
    }
  } else {
    if (process.env.EGG_DISABLE_COMPACT_CARD !== '1') {
      text = await buildCompactionStateCard(root, eventName || 'PreInvocation');
    }
  }

  if (!text) {
    process.stdout.write('{}\n');
    return;
  }

  process.stdout.write(
    JSON.stringify({
      injectSteps: [
        {
          systemMessage: {
            systemMessage: text,
          },
        },
      ],
    }) + '\n'
  );
}

main().catch((err) => {
  process.stderr.write(`[egg-mind hook] ${err?.message ?? String(err)}\n`);
  process.stdout.write('{}\n');
});
