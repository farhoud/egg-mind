#!/usr/bin/env node
/**
 * Build a clean, self-contained Antigravity plugin bundle in `./dist-antigravity-plugin/`.
 *
 * Includes:
 *   - `plugin.json` (native Antigravity plugin manifest)
 *   - `package.json` (`type: "module"` + `postinstall` / `build:bin` binary builder)
 *   - `mcp_config.json` (zero-dependency stdio MCP server exposing all 13 `egg_*` tools)
 *   - `hooks.json` (root-level `SessionStart`, `PreInvocation`, `Stop` lifecycle hooks)
 *   - `rules/AGENTS.md` (Antigravity coordinator/worker guidance)
 *   - `skills/` (all 5 role skills: seed, coordinator, explorer, builder, critic)
 *   - `extensions/pi/lib/` (shared host-agnostic core: dsl, state, runner, prompts, settle, tools)
 *   - `extensions/antigravity/` (`mcp-server.mjs`, `hook.mjs`)
 *   - `bin/egg_mind-<platform>-<arch>` (copied from `target/release/egg_mind` when present)
 *   - `Cargo.toml`, `Cargo.lock`, `kernel/egg_mind.egg`, `src/`, `scripts/ensure-bin.mjs`
 */

import { execFileSync } from 'node:child_process';
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT = path.join(ROOT, 'dist-antigravity-plugin');

const rootPkg = JSON.parse(readFileSync(path.join(ROOT, 'package.json'), 'utf8'));
const version = rootPkg.version;

rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });

function copyRel(relPath, dstRelPath = relPath) {
  const src = path.join(ROOT, relPath);
  const dst = path.join(OUT, dstRelPath);
  if (!existsSync(src)) {
    throw new Error(`Missing required source path: ${relPath}`);
  }
  mkdirSync(path.dirname(dst), { recursive: true });
  cpSync(src, dst, { recursive: true });
}

// 1. Copy shared core + Antigravity runtime modules (excluding tests)
copyRel('extensions/pi/lib');
copyRel('extensions/antigravity/mcp-server.mjs');
copyRel('extensions/antigravity/hook.mjs');

// 2. Copy Antigravity rules and all 5 role skills
copyRel('antigravity-plugin/rules', 'rules');
copyRel('skills');

// 3. Copy Rust crate + Olog kernel + binary builder
copyRel('Cargo.toml');
copyRel('Cargo.lock');
copyRel('kernel/egg_mind.egg');
copyRel('src');
copyRel('scripts/ensure-bin.mjs');

// 4. Copy prebuilt native binary if available locally
const exeExt = process.platform === 'win32' ? '.exe' : '';
const builtBin = path.join(ROOT, 'target', 'release', `egg_mind${exeExt}`);
if (existsSync(builtBin)) {
  const binDir = path.join(OUT, 'bin');
  mkdirSync(binDir, { recursive: true });
  const dstBin = path.join(binDir, `egg_mind-${process.platform}-${process.arch}${exeExt}`);
  copyFileSync(builtBin, dstBin);
  if (process.platform !== 'win32') {
    chmodSync(dstBin, 0o755);
  }
}

// 5. Native Antigravity plugin manifest
writeFileSync(
  path.join(OUT, 'plugin.json'),
  `${JSON.stringify(
    {
      name: 'egg-mind',
      version,
      description:
        'Algebraic e-graph working memory for Antigravity and split-host subzero swarms (13 egg_* MCP tools, lifecycle hooks, and 5 role skills).',
    },
    null,
    2,
  )}\n`,
  'utf8',
);

// 6. Package manifest so Node loads ESM modules cleanly outside the repo root
writeFileSync(
  path.join(OUT, 'package.json'),
  `${JSON.stringify(
    {
      name: 'egg-mind-antigravity-plugin',
      version,
      private: true,
      type: 'module',
      description:
        'Algebraic e-graph working memory plugin for Antigravity (Rust/egglog 3.0 kernel, 13 MCP tools, lifecycle hooks, and 5 role skills).',
      scripts: {
        postinstall: 'node scripts/ensure-bin.mjs',
        'build:bin': 'node scripts/ensure-bin.mjs --force',
      },
      engines: {
        node: '>=20',
      },
    },
    null,
    2,
  )}\n`,
  'utf8',
);

// 7. Stdio MCP server config
writeFileSync(
  path.join(OUT, 'mcp_config.json'),
  `${JSON.stringify(
    {
      mcpServers: {
        'egg-mind': {
          command: 'node',
          args: ['./extensions/antigravity/mcp-server.mjs'],
        },
      },
    },
    null,
    2,
  )}\n`,
  'utf8',
);

// 8. Root-level Antigravity hooks.json (CWD is the directory containing hooks.json)
const hookHandler = {
  type: 'command',
  command: 'node ./extensions/antigravity/hook.mjs',
  timeout: 15,
};
writeFileSync(
  path.join(OUT, 'hooks.json'),
  `${JSON.stringify(
    {
      'egg-mind': {
        SessionStart: [hookHandler],
        PreInvocation: [hookHandler],
        Stop: [hookHandler],
      },
    },
    null,
    2,
  )}\n`,
  'utf8',
);

// 9. Validate JS syntax and skill frontmatter inside dist-antigravity-plugin/
const jsFiles = [
  'extensions/pi/lib/dsl.mjs',
  'extensions/pi/lib/state.mjs',
  'extensions/pi/lib/runner.mjs',
  'extensions/pi/lib/prompts.mjs',
  'extensions/pi/lib/settle.mjs',
  'extensions/pi/lib/tools.mjs',
  'extensions/antigravity/mcp-server.mjs',
  'extensions/antigravity/hook.mjs',
  'scripts/ensure-bin.mjs',
];
for (const rel of jsFiles) {
  execFileSync(process.execPath, ['--check', path.join(OUT, rel)], { stdio: 'inherit' });
}

for (const skill of [
  'egg-mind-seed',
  'egg-mind-coordinator',
  'egg-mind-explorer',
  'egg-mind-builder',
  'egg-mind-critic',
]) {
  const f = path.join(OUT, 'skills', skill, 'SKILL.md');
  const txt = readFileSync(f, 'utf8');
  const m = txt.match(/^---\n([\s\S]*?)\n---/);
  if (!m || !new RegExp(`^name:\\s*${skill}\\s*$`, 'm').test(m[1])) {
    throw new Error(`Invalid SKILL.md frontmatter in ${f}`);
  }
}

console.log(`[egg-mind] Built dist-antigravity-plugin/ (v${version}) cleanly.`);
