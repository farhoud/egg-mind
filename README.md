# Loopy (Pi deployment package v0.7.1)

Working-memory engine for Pi and Subzero multi-agent swarms (Rust + `egglog 3.0.0`).

> **Naming note:** Loopy was previously named Egg Mind. The binary (`egg_mind`), Pi tools (`egg_*`), slash command (`/egg`), skill directories (`skills/egg-mind-*`), and state folder (`.egg-memory/`) keep those names for compatibility.

## Install in Pi (macOS and Linux)

```sh
pi install git:github.com/qoherent/loopy@pi
```

During installation, `postinstall` builds the native `egg_mind` binary for your OS and CPU (`bin/egg_mind-<platform>-<arch>`) using Rust `cargo`.

> **Prerequisites:** Node.js >= 20 and Rust `cargo` (https://rustup.rs). If Rust was installed after `pi install`, run `npm run build:bin` inside the installed package folder, or set `EGG_MIND_BIN=/path/to/egg_mind`.

## Quick start inside Pi

1. **Print exact `subzero.yaml` paths for this machine:**
   `/egg setup`
2. **Scope a task (software engineering or data science):**
   `/egg seed` (or `/egg seed check docs/requirements.md`)
3. **Start the coordinator in a fresh context:**
   `/new` then `/egg start`
4. **Inspect working memory at zero tokens:**
   `/egg` (or `/egg help`)

## Included skills

- **Registered in Pi automatically (parent session):** `egg-mind-seed`, `egg-mind-coordinator`
- **Bundled under `skills/` for `subzero.yaml` workers:** `egg-mind-explorer`, `egg-mind-builder`, `egg-mind-critic`

## Full usage guide

See [`docs/USAGE.md`](./docs/USAGE.md) for step-by-step setup, software engineering and ML workflows, snapshot decoding, and troubleshooting.
