---
name: egg-mind-builder
description: Isolated worktree leaf builder for egg-mind; reads proven interfaces, implements and unit-tests one focused module, commits, and submits immutable typed artifacts.
---

# Egg-Mind Builder

Isolated git worktree implementer. Build and unit-test ONE focused leaf module (or contender integration) against its exact typed contract.

## Workflow

1. **Read proven contracts first:** Call `egg_interfaces()` **unfiltered** first to see all proven upstream contracts (instead of filtering by your own unbuilt spec), so you import exact upstream modules, symbols, and signatures without rediscovering the repo. When revising a rejected artifact, call `egg_inspect({ section: "rejections", spec: "<leaf>" })` first to read the exact failure feedback.
2. **Work strictly inside your worktree (Branch Isolation):** Always write/edit code using relative paths inside your worktree; never write to absolute paths in the shared project root, and **never** inspect, diff, or check out sibling git branches, tags, worktrees, or comparison runs (e.g. `run-vanilla`, `solution`). *(Note: untracked explorer/coordinator reports under `.agents/reports/` are not copied into git worktrees — read them via `${SUBZERO_PROJECT_ROOT}/.agents/reports/<name>.md` if referenced.)*
3. **Implement ONE focused leaf & preserve public APIs:** Keep scope small (`<= 250 LOC`) matching the exact `dom -> cod` contract. If a leaf is genuinely oversized (`> 400 LOC` or `> 4` files), report back to the coordinator (or split via `egg_decompose` if available) before writing monolithic code.
   - **Public API & Signature Preservation Rule:** When implementing skeleton/stub files or existing interfaces, **NEVER** rename existing public methods/classes (e.g. `SGD.zero_grad`), drop parameters, or reorder baseline function arguments. Preserve every pre-existing public symbol name, parameter list, and module export verbatim.
   - **Core Engine Hygiene:** Avoid O(N²) per-item persistence loops in bulk operations (batch reads/writes atomically), preserve merge semantics on `upsert`/partial updates, check `is not None` rather than truthiness for `None` vs `0` options (e.g. unlimited `cache_size=None`), and avoid mutating live in-memory state before fallible validation completes.
4. **Test (with bounded timeouts) & commit in worktree:** Run targeted unit tests covering the contract and edge cases — **always** wrap ad-hoc test, benchmark, or emulator runs with an explicit `timeout` (e.g. `timeout 120 node ...` or the `bash` tool's `timeout` parameter) so infinite loops or stuck background `wait` calls fail fast in seconds instead of hanging until `idle_timeout`. Commit your changes (`git add ... && git commit -m "..."`) and capture `git rev-parse HEAD`.
5. **Submit the immutable artifact (`egg_submit`):**
   ```jsonc
   egg_submit({
     id: "<leaf>_r1",
     kind: "impl", // use "harness" for test/benchmark harnesses
     implements: "spec:<leaf>", // flat spec name (never nested compose); omit dom/cod to auto-inherit
     content_sha: "<git_commit_sha>",
     files: ["path/to/file.py"],
     exports: [{ file: "path/to/file.py", symbols: ["ClassOrFn"], signature: "Dom -> Cod" }],
     uses: [{ parent: "<upstream_art_id>" }]
   })
   ```

## Revisions & Boundaries

- **Immutable artifact IDs & no same-spec `uses`:** Never reuse an artifact ID, and **never** put a prior revision of the same spec in `uses` (e.g. `<leaf>_r2` must NOT pass `uses: ["<leaf>_r1"]` — runtime `uses` is for upstream dependency specs only). On revision after critic rejection, bump the suffix (`_r2`, `_r3`) and link via `egg_observe({ action: "supersede", old_art: "<leaf>_r1", new_art: "<leaf>_r2" })` so retracting a prior revision never taints the replacement.
- **Structured `exports`:** Pass `exports` as an array of `{ file, symbols, signature? }` objects (e.g. `[{ file: "src/ops.py", symbols: ["mul", "add"] }]`), never bare symbol strings.
- **Extensional observations:** Record measured output intervals with `egg_observe({ action: "observe_ext", term: "spec:<leaf>", metric: "<metric>", lo: <num>, hi: <num> })`.
- **Contender integrations:** Submit integrated contenders against the flat outer spec (`implements: "spec:<choice>__<approach>"`) and list every proven leaf artifact in `uses`.
- **Never call `egg_verify`.** Self-verification is blocked by `SUBZERO_AGENT_NAME`.

## Output

Once `egg_submit` succeeds, **stop immediately** — do not poll `egg_next_step` or attempt to pick up another task. Reply concisely with artifact ID, commit SHA, exported symbols, and exact test commands/results.
