#!/usr/bin/env node
/**
 * Build a clean, self-contained Pi deployment package in `./dist-pi-package/`.
 *
 * Includes:
 *   - `package.json` (Pi manifest exposing extension + parent skills + `postinstall` binary builder)
 *   - `extensions/pi/` (`index.mjs`, `lib/`, `examples/`, `README.md` — no test fixtures)
 *   - `skills/` (all 5 skills: parent `egg-mind-seed` & `egg-mind-coordinator` registered in `pi.skills`;
 *     worker `egg-mind-{explorer,builder,critic}` bundled cleanly for `subzero.yaml`)
 *   - `Cargo.toml`, `Cargo.lock`, `kernel/egg_mind.egg`, `src/` (compact Rust source so `postinstall`
 *     builds native `bin/egg_mind-<platform>-<arch>` cleanly on macOS and Linux)
 *   - `scripts/ensure-bin.mjs`
 *   - `README.md` (install + `/egg setup` quickstart)
 */

import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT = path.join(ROOT, 'dist-pi-package');

const rootPkg = JSON.parse(readFileSync(path.join(ROOT, 'package.json'), 'utf8'));
const version = rootPkg.version;

rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });

function copyRel(relPath) {
  const src = path.join(ROOT, relPath);
  const dst = path.join(OUT, relPath);
  if (!existsSync(src)) {
    throw new Error(`Missing required source path: ${relPath}`);
  }
  mkdirSync(path.dirname(dst), { recursive: true });
  cpSync(src, dst, { recursive: true });
}

// 1. Copy Pi extension (runtime modules + examples, excluding test.mjs & extensions/pi/package.json)
copyRel('extensions/pi/index.mjs');
copyRel('extensions/pi/lib');
copyRel('extensions/pi/examples');
copyRel('extensions/pi/README.md');
copyRel('docs/USAGE.md');

// 2. Copy all 5 skills (parent skills registered in pi.skills; worker skills ready for subzero.yaml)
copyRel('skills');

// 3. Copy Rust crate + Olog kernel (so `postinstall` compiles native `egg_mind` on any OS/arch)
copyRel('Cargo.toml');
copyRel('Cargo.lock');
copyRel('kernel/egg_mind.egg');
copyRel('src');
copyRel('scripts/ensure-bin.mjs');

// 4. Write deployment package.json
const deployPkg = {
  name: 'egg-mind-pi',
  version,
  private: true,
  type: 'module',
  description:
    'Algebraic e-graph working memory for Pi and subzero swarms (Rust/egglog 3.0 kernel, 13 tools, /egg commands, and role skills).',
  keywords: ['pi-package', 'egglog', 'subzero', 'multi-agent'],
  pi: {
    extensions: ['./extensions/pi/index.mjs'],
    skills: [
      './skills/egg-mind-seed',
      './skills/egg-mind-coordinator',
    ],
  },
  scripts: {
    postinstall: 'node scripts/ensure-bin.mjs',
    'build:bin': 'node scripts/ensure-bin.mjs --force',
  },
  engines: {
    node: '>=20',
  },
};
writeFileSync(path.join(OUT, 'package.json'), JSON.stringify(deployPkg, null, 2) + '\n', 'utf8');

// 5. Write .gitignore (root-anchored so `src/bin/egg_mind.rs` is NEVER ignored!)
writeFileSync(path.join(OUT, '.gitignore'), '/target/\n/bin/\n/node_modules/\n', 'utf8');

// 6. Write deployment README.md
const deployReadme = `# Loopy (Pi deployment package v${version})

Working-memory engine for Pi and Subzero multi-agent swarms (Rust + \`egglog 3.0.0\`).

> **Naming note:** Loopy was previously named Egg Mind. The binary (\`egg_mind\`), Pi tools (\`egg_*\`), slash command (\`/egg\`), skill directories (\`skills/egg-mind-*\`), and state folder (\`.egg-memory/\`) keep those names for compatibility.

## Install in Pi (macOS and Linux)

\`\`\`sh
pi install git:github.com/qoherent/loopy@pi
\`\`\`

During installation, \`postinstall\` builds the native \`egg_mind\` binary for your OS and CPU (\`bin/egg_mind-<platform>-<arch>\`) using Rust \`cargo\`.

> **Prerequisites:** Node.js >= 20 and Rust \`cargo\` (https://rustup.rs). If Rust was installed after \`pi install\`, run \`npm run build:bin\` inside the installed package folder, or set \`EGG_MIND_BIN=/path/to/egg_mind\`.

## Quick start inside Pi

1. **Print exact \`subzero.yaml\` paths for this machine:**
   \`/egg setup\`
2. **Scope a task (software engineering or data science):**
   \`/egg seed\` (or \`/egg seed check docs/requirements.md\`)
3. **Start the coordinator in a fresh context:**
   \`/new\` then \`/egg start\`
4. **Inspect working memory at zero tokens:**
   \`/egg\` (or \`/egg help\`)

## Included skills

- **Registered in Pi automatically (parent session):** \`egg-mind-seed\`, \`egg-mind-coordinator\`
- **Bundled under \`skills/\` for \`subzero.yaml\` workers:** \`egg-mind-explorer\`, \`egg-mind-builder\`, \`egg-mind-critic\`

## Full usage guide

See [\`docs/USAGE.md\`](./docs/USAGE.md) for step-by-step setup, software engineering and ML workflows, snapshot decoding, and troubleshooting.
`;
writeFileSync(path.join(OUT, 'README.md'), deployReadme, 'utf8');

// 7. Validate all JS modules & skill frontmatter inside dist-pi-package
const jsFiles = [
  'extensions/pi/index.mjs',
  'extensions/pi/lib/dsl.mjs',
  'extensions/pi/lib/state.mjs',
  'extensions/pi/lib/runner.mjs',
  'extensions/pi/lib/prompts.mjs',
  'scripts/ensure-bin.mjs',
];
for (const rel of jsFiles) {
  execFileSync(process.execPath, ['--check', path.join(OUT, rel)], { stdio: 'inherit' });
}

for (const skill of ['egg-mind-seed', 'egg-mind-coordinator', 'egg-mind-explorer', 'egg-mind-builder', 'egg-mind-critic']) {
  const f = path.join(OUT, 'skills', skill, 'SKILL.md');
  const txt = readFileSync(f, 'utf8');
  const m = txt.match(/^---\n([\s\S]*?)\n---/);
  if (!m || !new RegExp(`^name:\\s*${skill}\\s*$`, 'm').test(m[1])) {
    throw new Error(`Invalid SKILL.md frontmatter in ${f}`);
  }
}

console.log(`[loopy] Built dist-pi-package/ (v${version}).`);
