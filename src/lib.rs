//! `egg-mind`: Unified v6 `egglog 3.0.0` algebraic memory, HTN coordination, and
//! typed refinement engine for AI agent swarms.
//!
//! ## Architecture
//! - **Unified Kernel (`kernel/egg_mind.egg`, Planes 1–7 + v6 Cycle Algebra)**:
//!   - **Plane 1 (Trust & Provenance)**: Immutable artifacts, facet-scoped taint,
//!     revision-safe `dep-uses`, independent two-tier verification (`mech` + `critic != author`)
//!     earning `artifact-status` (`0=Draft`, `1=Tested`, `2=Proven`), and independent `eval-perf`.
//!   - **Plane 2 (Cognitive Refinement E-Graph)**: Functorial `:no-merge` `dom`/`cod` typing,
//!     unified `Spec`/`Impl`/`Tested`/`Proven`/`Val` e-classes, sound partial evaluation,
//!     extensional `[lo, hi]` commutation falsification, and intensional per-artifact SLA metrics.
//!   - **Plane 3 (Open Coordination)**: Immutable HTN root, `Explore`, `RefineTerm`,
//!     `RequireTerm`, `WantDepTerm`, graded `Gate(ScopedHyp, k)`, lazy `Fallback`, complete `Then`,
//!     deterministic `OpenBestOf`, canonical e-class leasing, and orphan worker detection.
//!   - **Plane 4**: Static pre-spawn workflow protocol & slot-mismatch checking.
//!   - **Plane 5**: Pre-merge patch commutation & sheaf multi-worktree gluing.
//!   - **Plane 6**: Conservative provenance semiring `K` (`max`/`min`), compositional liquid
//!     interval SLA types, blocked-choice diagnostics, and Galois-sound hazard bitmasking.
//!   - **Plane 7**: Mid-run algebraic divide-and-conquer (`DecomposeSpec`), atomic leaf frontiers,
//!     composite integration frontiers, and cycle reachability / inactive goal detection.
//!   - **v6 Cycle Algebra & Interface Map**: `SupersedePlan`, `RetractArtifact`,
//!     `TagExploreArtifact`, `RegisterInterface`, draft-inclusive SLA reporting, and
//!     starvation-free budgeted snapshot rendering (`render_compact`).
//! - **Modules**:
//!   - [`base`]: Validated [`BaseState`] event store, goal/frontier ASTs, and `UnifiedEvent` wire types.
//!   - [`engine`]: Unified [`EggMind`] e-graph runner, [`EggEvent`] superset, and [`EggSnapshot`].
//!   - [`types`]: Shared domain types, functorial `TyExpr`/`TermExpr` AST, and term DSL parser.

pub mod base;
pub mod engine;
pub mod types;

pub use base::*;
pub use engine::*;
pub use types::*;
