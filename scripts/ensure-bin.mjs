#!/usr/bin/env node
/**
 * Cross-platform binary builder for `egg-mind` Pi package installs (`postinstall` / `npm run build:bin`).
 *
 * Resolution order:
 *   1. `EGG_MIND_BIN` env var (if present and exists) -> skip build
 *   2. `bin/egg_mind-<platform>-<arch>` (already built/prebuilt) -> skip build unless `--force`
 *   3. `target/release/egg_mind` (already built locally) -> copy into `bin/egg_mind-<platform>-<arch>`
 *   4. Invoke `cargo build --release --bin egg_mind` (checks PATH and `~/.cargo/bin/cargo`)
 */

import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, mkdirSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const PKG_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const force = process.argv.includes('--force');
const exe = process.platform === 'win32' ? '.exe' : '';
const platformName = `egg_mind-${process.platform}-${process.arch}${exe}`;
const targetBin = path.join(PKG_ROOT, 'bin', platformName);
const releaseBin = path.join(PKG_ROOT, 'target', 'release', `egg_mind${exe}`);

if (process.env.EGG_SKIP_BINARY_BUILD === '1') {
  console.log('[egg-mind] Skipping native binary build (EGG_SKIP_BINARY_BUILD=1).');
  process.exit(0);
}

if (!force && process.env.EGG_MIND_BIN && existsSync(process.env.EGG_MIND_BIN)) {
  console.log(`[egg-mind] Using EGG_MIND_BIN=${process.env.EGG_MIND_BIN}`);
  process.exit(0);
}

if (!force && existsSync(targetBin)) {
  console.log(`[egg-mind] Native binary ready: ${targetBin}`);
  process.exit(0);
}

function installBinary(src) {
  mkdirSync(path.dirname(targetBin), { recursive: true });
  copyFileSync(src, targetBin);
  if (process.platform !== 'win32') {
    chmodSync(targetBin, 0o755);
  }
  console.log(`[egg-mind] Installed native binary: ${targetBin}`);
}

if (!force && existsSync(releaseBin)) {
  installBinary(releaseBin);
  process.exit(0);
}

function findCargo() {
  const candidates = [
    process.env.CARGO,
    'cargo',
    path.join(os.homedir(), '.cargo', 'bin', `cargo${exe}`),
  ].filter(Boolean);
  for (const cmd of candidates) {
    const probe = spawnSync(cmd, ['--version'], { stdio: 'ignore' });
    if (probe.status === 0) return cmd;
  }
  return null;
}

if (!existsSync(path.join(PKG_ROOT, 'Cargo.toml'))) {
  console.warn(
    `[egg-mind] Native binary not found at ${targetBin} and Cargo.toml is absent. Set EGG_MIND_BIN=/path/to/egg_mind.`
  );
  process.exit(0);
}

const cargo = findCargo();
if (!cargo) {
  console.warn(
    [
      `[egg-mind] Rust/cargo not found on PATH (or ~/.cargo/bin/cargo), so native \`egg_mind\` was not built yet.`,
      `  Install Rust (https://rustup.rs) and run:`,
      `    cd "${PKG_ROOT}" && npm run build:bin`,
      `  Or point EGG_MIND_BIN=/path/to/egg_mind.`,
    ].join('\n')
  );
  process.exit(0);
}

console.log(`[egg-mind] Building native release binary (${platformName}) via ${cargo}...`);
const buildArgs = ['build', '--release', '--bin', 'egg_mind'];
if (process.env.PI_OFFLINE === '1' || process.env.CARGO_NET_OFFLINE === 'true') {
  buildArgs.push('--offline');
}
const res = spawnSync(cargo, buildArgs, { cwd: PKG_ROOT, stdio: 'inherit' });
if (res.status !== 0 || !existsSync(releaseBin)) {
  console.warn(
    `[egg-mind] cargo build exited with status ${res.status}. Retry with \`cd "${PKG_ROOT}" && npm run build:bin\` or set EGG_MIND_BIN.`
  );
  process.exit(0);
}

installBinary(releaseBin);
