/**
 * Shared Subzero turn-settled reconciliation for egg-mind.
 *
 * Used by:
 *  - Pi extension (`extensions/pi/index.mjs`) via `pi.events.on('subzero:turn-settled', ...)`
 *  - Antigravity hooks (`extensions/antigravity/hook.mjs`) via durable cursor over `.agents/subzero/settles.jsonl`
 */

import { appendFileSync, existsSync, openSync, readSync, closeSync, statSync, renameSync, unlinkSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import {
  failuresPath,
  hasState,
  leasesPath,
  memoryDir,
  readJsonFile,
  trustedChildTaskId,
  writeJsonFile,
} from './state.mjs';
import { runEgg } from './runner.mjs';

export const SETTLE_CHANNEL = 'subzero:turn-settled';
const CURSOR_FILE = 'subzero-settles.cursor.json';
const LOCK_FILE = 'subzero-settles.lock';
const STALE_LOCK_MS = 30_000;

export function subzeroSettlesPath(root) {
  return path.join(root, '.agents', 'subzero', 'settles.jsonl');
}

export function settleCursorPath(root) {
  return path.join(memoryDir(root), CURSOR_FILE);
}

/**
 * Apply one generic Subzero settle event to egg-mind state and sidecars.
 * Throws on failure so cursor-based callers do not advance past an unprocessed line.
 */
export async function applySettleEvent(root, event) {
  if (!hasState(root)) return { applied: false };
  const workerId = event?.meta?.worker_id || event?.taskId;

  // 1. Prepare compact settle audit record (written AFTER runEgg succeeds so retries never duplicate audit lines)
  const audit = {
    ts: new Date().toISOString(),
    taskId: event?.taskId,
    turn: event?.turn,
    agent: event?.agent,
    status: event?.status,
    ...(event?.failureKind ? { failureKind: event.failureKind } : {}),
    ...(event?.durationMs !== undefined ? { durationMs: event.durationMs } : {}),
    ...(event?.workspace ? { workspace: event.workspace } : {}),
    meta: event?.meta ?? {},
  };

  // 2. Smart auto-release + auto-cap bookkeeping (batched atomically; persist sidecars ONLY after runEgg succeeds!)
  const persistedLeases = readJsonFile(leasesPath(root), {});
  const leasedGoal = workerId ? persistedLeases[String(workerId)] : undefined;

  const batch = [];
  if (workerId) {
    batch.push({ event: 'ReleaseWorker', worker_id: String(workerId) });
  }

  const failures = readJsonFile(failuresPath(root), {});
  const fk = String(event?.failureKind || '').toLowerCase();
  // Transient stalls/cancels release the lease without incrementing branch auto-cap counters;
  // runaway trips (`max_turns`, `max_tokens`) and hard errors DO count toward `cap_on_fail`.
  const isTransient = fk === 'timeout' || fk === 'idle_timeout' || fk === 'cancelled' || fk === 'aborted';
  let shouldUpdateFailures = false;
  if (workerId) {
    if (event?.status === 'completed') {
      if (String(workerId) in failures) {
        delete failures[String(workerId)];
        shouldUpdateFailures = true;
      }
    } else if (event?.status === 'failed' && !isTransient) {
      const count = (failures[String(workerId)] || 0) + 1;
      failures[String(workerId)] = count;
      shouldUpdateFailures = true;
      const capMode = String(event?.meta?.cap_on_fail || '');
      const parsedMax = Number(event?.meta?.max_failures);
      const maxFail = capMode === 'always'
        ? 1
        : Math.max(1, Number.isFinite(parsedMax) && parsedMax > 0 ? parsedMax : 2);
      if ((capMode === 'true' || capMode === 'always') && leasedGoal && count >= maxFail) {
        batch.push({ event: 'CapBranch', goal: leasedGoal });
      }
    }
  }

  if (batch.length === 1) {
    await runEgg(root, ['append', JSON.stringify(batch[0])]);
  } else if (batch.length > 1) {
    await runEgg(root, ['append-batch', JSON.stringify(batch)]);
  }

  appendFileSync(path.join(memoryDir(root), 'settles.jsonl'), JSON.stringify(audit) + '\n');

  if (workerId && String(workerId) in persistedLeases) {
    delete persistedLeases[String(workerId)];
    writeJsonFile(leasesPath(root), persistedLeases);
  }
  if (shouldUpdateFailures) {
    writeJsonFile(failuresPath(root), failures);
  }
  return { applied: true, workerId };
}

function writeCursorAtomic(cursorFile, cursor) {
  const tmp = `${cursorFile}.${process.pid}.${Date.now()}.tmp`;
  writeFileSync(tmp, JSON.stringify(cursor) + '\n', 'utf8');
  renameSync(tmp, cursorFile);
}

function acquireReconcileLock(root) {
  const lockPath = path.join(memoryDir(root), LOCK_FILE);
  for (let attempt = 0; attempt < 2; attempt++) {
    try {
      const fd = openSync(lockPath, 'wx');
      try {
        writeFileSync(fd, `${process.pid}\n`, 'utf8');
      } finally {
        closeSync(fd);
      }
      return lockPath;
    } catch (err) {
      if (err?.code !== 'EEXIST') return null;
      try {
        const st = statSync(lockPath);
        if (Date.now() - st.mtimeMs > STALE_LOCK_MS) {
          unlinkSync(lockPath);
          continue;
        }
      } catch {
        continue;
      }
      return null;
    }
  }
  return null;
}

/**
 * Reconcile unseen lines from `.agents/subzero/settles.jsonl` at zero model tokens using a durable byte-offset cursor.
 * Silent no-op when `.egg-memory/state.jsonl` or `.agents/subzero/settles.jsonl` is absent or inside a child worker.
 */
export async function reconcileSubzeroSettles(root) {
  if (trustedChildTaskId()) return { processed: 0, skipped: 'child' };
  if (!hasState(root)) return { processed: 0, skipped: 'uninitialized' };
  const logFile = subzeroSettlesPath(root);
  if (!existsSync(logFile)) return { processed: 0, skipped: 'no_subzero_log' };

  const lockPath = acquireReconcileLock(root);
  if (!lockPath) return { processed: 0, skipped: 'locked' };

  try {
    const stat = statSync(logFile);
    const cursorFile = settleCursorPath(root);
    const saved = readJsonFile(cursorFile, { offset: 0, size: 0 });
    let offset = typeof saved?.offset === 'number' && saved.offset >= 0 ? saved.offset : 0;
    const inodeChanged = typeof saved?.ino === 'number' && saved.ino !== stat.ino;
    let reset = false;
    // Reset cursor if log was truncated or rotated/recreated.
    if (inodeChanged || offset > stat.size) {
      offset = 0;
      reset = true;
    }
    if (offset === stat.size) {
      if (reset) {
        writeCursorAtomic(cursorFile, { offset: 0, size: stat.size, ino: stat.ino });
      }
      return { processed: 0 };
    }

    const bytesToRead = stat.size - offset;
    const buf = Buffer.alloc(bytesToRead);
    const fd = openSync(logFile, 'r');
    try {
      let totalRead = 0;
      while (totalRead < bytesToRead) {
        const n = readSync(fd, buf, totalRead, bytesToRead - totalRead, offset + totalRead);
        if (n <= 0) break;
        totalRead += n;
      }
      const slice = buf.subarray(0, totalRead);
      let pos = 0;
      let processed = 0;
      while (pos < slice.length) {
        const nl = slice.indexOf(0x0a, pos);
        if (nl === -1) break; // Leave incomplete trailing line for next reconciliation.
        const lineBuf = slice.subarray(pos, nl);
        const nextOffset = offset + nl + 1;
        const raw = lineBuf.toString('utf8').trim();
        if (raw.length > 0) {
          let event;
          try {
            event = JSON.parse(raw);
            if (!event || typeof event !== 'object' || Array.isArray(event)) {
              throw new Error('settle record must be a JSON object');
            }
          } catch (err) {
            appendFileSync(
              path.join(memoryDir(root), 'settle-errors.log'),
              `${new Date().toISOString()} malformed settle JSONL at offset ${offset + pos}: ${err?.message ?? String(err)}\n`
            );
            pos = nl + 1;
            writeCursorAtomic(cursorFile, { offset: nextOffset, size: stat.size, ino: stat.ino });
            continue;
          }
          try {
            await applySettleEvent(root, event);
          } catch (err) {
            appendFileSync(
              path.join(memoryDir(root), 'settle-errors.log'),
              `${new Date().toISOString()} settle reconcile failed at offset ${offset + pos}: ${err?.message ?? String(err)}\n`
            );
            return { processed, error: err?.message ?? String(err) };
          }
          processed += 1;
        }
        pos = nl + 1;
        writeCursorAtomic(cursorFile, { offset: nextOffset, size: stat.size, ino: stat.ino });
      }
      return { processed };
    } finally {
      closeSync(fd);
    }
  } finally {
    try {
      unlinkSync(lockPath);
    } catch {
      /* ignore */
    }
  }
}
