//! `egg-mind`: Unified v6 `egglog 3.0.0` algebraic memory, HTN coordination, and
//! typed refinement engine for AI agent swarms.
//!
//! ## Architecture
//! - **Core Kernel (`kernel/core.egg`, Planes 1–3, [`base`])**:
//!   - **Plane 1 (Trust & Provenance)**: Immutable artifacts, facet-scoped taint,
//!     revision-safe `dep-uses`, independent two-tier verification (`mech` + `critic != author`)
//!     earning `artifact-status` (`0=Draft`, `1=Tested`, `2=Proven`), and independent `eval-perf`.
//!   - **Plane 2 (Cognitive Refinement E-Graph)**: Functorial `:no-merge` `dom`/`cod` typing,
//!     unified `Spec`/`Impl`/`Tested`/`Proven`/`Val` e-classes, sound partial evaluation,
//!     extensional `[lo, hi]` commutation falsification, and intensional per-artifact SLA metrics.
//!   - **Plane 3 (Open Coordination)**: Immutable HTN root, `Explore`, `RefineTerm`,
//!     `RequireTerm`, `WantDepTerm`, graded `Gate(ScopedHyp, k)`, lazy `Fallback`, complete `Then`,
//!     deterministic `OpenBestOf`, canonical e-class leasing, and orphan worker detection.
//! - **Extension Kernel (`kernel/extensions.egg`, Planes 4–7 + v6, [`engine`])**:
//!   - **Plane 4**: Static pre-spawn workflow protocol & slot-mismatch checking.
//!   - **Plane 5**: Pre-merge patch commutation & sheaf multi-worktree gluing.
//!   - **Plane 6**: Conservative provenance semiring `K` (`max`/`min`), compositional liquid
//!     interval SLA types, blocked-choice diagnostics, and Galois-sound hazard bitmasking.
//!   - **Plane 7**: Mid-run algebraic divide-and-conquer (`DecomposeSpec`), atomic leaf frontiers,
//!     and composite integration frontiers.
//!   - **v6 Cycle Algebra & Interface Map**: `SupersedePlan`, `RetractArtifact`,
//!     `TagExploreArtifact`, `RegisterInterface`, draft-inclusive SLA reporting, and
//!     starvation-free budgeted snapshot rendering (`render_compact`).

pub mod base;
pub mod engine;
pub mod types;

pub use base::*;
pub use engine::*;
pub use types::*;
