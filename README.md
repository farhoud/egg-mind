# egg-mind (Pi Deployment Package v0.7.0)

Executable Olog working memory for **Pi** and **subzero** multi-agent swarms (Rust + `egglog 3.0.0`).

## Install in Pi (macOS & Linux)

```sh
pi install git:github.com/farhoud/egg-mind@pi
```

On install, `postinstall` automatically builds the native `egg_mind` binary for your OS/CPU (`bin/egg_mind-<platform>-<arch>`) using Rust `cargo`.

> **Prerequisites:** Node.js >= 20 and Rust `cargo` (https://rustup.rs). If Rust was not installed yet during `pi install`, install Rust and run `npm run build:bin` inside the installed package folder, or set `EGG_MIND_BIN=/path/to/egg_mind`.

## Quick Start Inside Pi

1. **Print exact `subzero.yaml` wiring for this machine:**
   `/egg setup`
2. **Design a task (Developer or Data Science):**
   `/egg seed` (or `/egg seed check docs/requirements.md`)
3. **Launch the autonomous coordinator in a fresh context:**
   `/new` then `/egg start`
4. **Inspect working memory at zero tokens anytime:**
   `/egg` (or `/egg help`)

## Included Skills

- **Registered in Pi automatically (parent session):** `egg-mind-seed`, `egg-mind-coordinator`
- **Bundled under `skills/` for `subzero.yaml` workers:** `egg-mind-explorer`, `egg-mind-builder`, `egg-mind-critic`

## Full Usage Guide

See [`docs/USAGE.md`](./docs/USAGE.md) for complete setup, Developer & Data Science recipes, snapshot decoding, and troubleshooting.
