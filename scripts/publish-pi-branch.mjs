#!/usr/bin/env node
/**
 * Build `./dist-pi-package/` and commit its contents cleanly onto the `pi` deployment branch
 * without modifying your current working branch (`main`).
 *
 * Usage:
 *   node scripts/publish-pi-branch.mjs           # updates local `pi` branch only
 *   node scripts/publish-pi-branch.mjs --push    # updates local `pi` branch and pushes `origin pi`
 */

import { execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DIST = path.join(ROOT, 'dist-pi-package');
const BRANCH = process.env.EGG_PI_BRANCH || 'pi';
const shouldPush = process.argv.includes('--push');

// 1. Rebuild dist-pi-package
execFileSync(process.execPath, [path.join(ROOT, 'scripts', 'build-pi-package.mjs')], {
  cwd: ROOT,
  stdio: 'inherit',
});

const pkg = JSON.parse(readFileSync(path.join(DIST, 'package.json'), 'utf8'));
const mainSha = execFileSync('git', ['-C', ROOT, 'rev-parse', '--short', 'HEAD'], { encoding: 'utf8' }).trim();

// 2. Stage dist-pi-package into an isolated temporary git worktree on branch `pi`
const tmpDir = mkdtempSync(path.join(os.tmpdir(), 'egg-mind-pi-branch-'));
let branchExists = false;
try {
  execFileSync('git', ['-C', ROOT, 'show-ref', '--verify', '--quiet', `refs/heads/${BRANCH}`]);
  branchExists = true;
} catch {
  branchExists = false;
}

try {
  if (branchExists) {
    execFileSync('git', ['-C', ROOT, 'worktree', 'add', '--no-checkout', tmpDir, BRANCH], { stdio: 'inherit' });
    execFileSync('git', ['-C', tmpDir, 'checkout', BRANCH], { stdio: 'inherit' });
    // Clear existing tracked/untracked files except .git
    for (const entry of readdirSync(tmpDir)) {
      if (entry === '.git') continue;
      rmSync(path.join(tmpDir, entry), { recursive: true, force: true });
    }
  } else {
    execFileSync('git', ['-C', ROOT, 'worktree', 'add', '--detach', tmpDir], { stdio: 'inherit' });
    execFileSync('git', ['-C', tmpDir, 'checkout', '--orphan', BRANCH], { stdio: 'inherit' });
    execFileSync('git', ['-C', tmpDir, 'rm', '-rf', '--quiet', '.'], { stdio: 'inherit' });
  }

  // Copy built package files into the temporary worktree
  for (const entry of readdirSync(DIST)) {
    cpSync(path.join(DIST, entry), path.join(tmpDir, entry), { recursive: true });
  }

  execFileSync('git', ['-C', tmpDir, 'add', '-A'], { stdio: 'inherit' });
  const diffStatus = execFileSync('git', ['-C', tmpDir, 'status', '--porcelain'], { encoding: 'utf8' }).trim();
  if (!diffStatus) {
    console.log(`[egg-mind] Branch \`${BRANCH}\` is already up to date with v${pkg.version} (${mainSha}).`);
  } else {
    const msg = `release(pi): egg-mind v${pkg.version} (from main@${mainSha})`;
    execFileSync('git', ['-C', tmpDir, 'commit', '-m', msg], { stdio: 'inherit' });
    console.log(`[egg-mind] Updated branch \`${BRANCH}\`: ${msg}`);
  }

  if (shouldPush) {
    execFileSync('git', ['-C', ROOT, 'push', 'origin', BRANCH], { stdio: 'inherit' });
    console.log(`[egg-mind] Pushed \`origin/${BRANCH}\`. Install via: pi install git:github.com/farhoud/egg-mind@${BRANCH}`);
  } else {
    console.log(`[egg-mind] Local branch \`${BRANCH}\` ready. Push with: git push origin ${BRANCH}`);
  }
} finally {
  try {
    execFileSync('git', ['-C', ROOT, 'worktree', 'remove', '--force', tmpDir], { stdio: 'ignore' });
  } catch {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}
