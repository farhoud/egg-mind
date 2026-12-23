//! Unified v6 Egglog Mind Engine (`kernel/egg_mind.egg`).
//!
//! Runs all 7 algebraic planes and the v6 cycle algebra in ONE unified egglog kernel
//! over [`BaseState`]:
//!   - **Planes 1–3**: Earned two-tier trust, facet-scoped taint, typed refinement e-graph,
//!     extensional/intensional epistemics, HTN/OpenBestOf coordination, and canonical leasing
//!   - **Plane 4**: Static Pre-Spawn Protocol & Slot-Mismatch Checking
//!   - **Plane 5**: Pre-Merge Patch Commutation & Sheaf Multi-Worktree Gluing
//!   - **Plane 6**: Conservative Provenance Semiring `K` (`max`/`min`), Compositional Liquid
//!     Interval SLA Types across `Compose` & `And`, `blocked_choices`, and Galois-sound `session_hazards`
//!   - **Plane 7**: Mid-run Algebraic Divide-and-Conquer (`DecomposeSpec`), atomic leaf & integration frontiers
//!   - **v6**: `SupersedePlan`, `RetractArtifact`, `TagExploreArtifact`, `RegisterInterface`,
//!     draft-inclusive SLA reporting, and starvation-free budgeted snapshot rendering (`render_compact`).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write as IoWrite};
use std::path::Path;
use std::time::Instant;

use egglog::extract::{CostModel, DefaultCost, Extractor, TreeAdditiveCostModel};
use egglog::prelude::{Core, FullState, Read, Write};
use egglog::{EGraph, Enode, Error as EggError, Function, TermDag, Value};
use serde::{Deserialize, Serialize};

use crate::base::{
    BaseState, UnifiedEvent, UnifiedFrontier, UnifiedGoal, WatchedTermView,
};
use crate::types::{CheckKind, Dir, MetricRole, Pred, RootStatus, TermExpr, TyExpr};

const KERNEL_EGG: &str = include_str!("../kernel/egg_mind.egg");

/// Backwards-compatible alias for [`EggMind`].
pub type V5Memory = EggMind;
/// Backwards-compatible alias for [`EggEvent`].
pub type V5Event = EggEvent;
/// Backwards-compatible alias for [`EggSnapshot`].
pub type V5Snapshot = EggSnapshot;

// ============================================================================
// 1. EggEvent (Superset of UnifiedEvent via `V4 { inner: UnifiedEvent }`)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event")]
pub enum EggEvent {
    // Re-export every v4 event transparently via tagged wrapper or direct v5 extensions
    V4 { inner: UnifiedEvent },
    // Plane 4: Explicit choreography steps
    ProtoStep {
        pid: String,
        from_role: String,
        to_role: String,
        msg_kind: String,
        payload: String,
    },
    ProtoBranchProj {
        pid: String,
        role: String,
        branch_a_obs: String,
        branch_b_obs: String,
    },
    ProtoWait {
        pid: String,
        waiter_role: String,
        waited_role: String,
    },
    ProtoEnd {
        pid: String,
    },
    // Plane 5: Pre-merge patch hunks, explicit merge pairs, and Sheaf local sections
    RegisterHunk {
        art_id: String,
        file: String,
        symbol: String,
        start: i64,
        end: i64,
    },
    DeclareMergePair {
        art1: String,
        art2: String,
    },
    AssertSection {
        art_id: String,
        region: String,
        key: String,
        val: String,
    },
    // Plane 6a: Provenance confidence on artifact
    SetArtConfidence {
        art_id: String,
        confidence: f64,
    },
    // Plane 6b: Liquid interval bounds & target SLA on Terms
    SetTermBounds {
        term: TermExpr,
        lat_lo: f64,
        lat_hi: f64,
        mem_lo: f64,
        mem_hi: f64,
        tput_lo: f64,
        tput_hi: f64,
    },
    SetLiquidSla {
        term: TermExpr,
        max_lat: f64,
        max_mem: f64,
        min_tput: f64,
    },
    // Plane 7: Algebraic Divide-and-Conquer mid-run spec decomposition
    DecomposeSpec {
        spec_name: String,
        body: TermExpr,
    },
    // v6 Cycle Algebra: plan superseding, artifact retraction, explore tagging
    SupersedePlan {
        htn_id: String,
        old_plan_id: String,
        new_plan_id: String,
    },
    RetractArtifact {
        art_id: String,
        reason: String,
    },
    TagExploreArtifact {
        art_id: String,
        topic: String,
    },
    // v6 Proven Interface Map
    RegisterInterface {
        art_id: String,
        spec_name: String,
        file: String,
        #[serde(default)]
        exports: Vec<String>,
        #[serde(default)]
        signature: String,
    },
    // Plane 8: Empirical Data-Science & Replicate Algebra
    RecordReplicateEval {
        art_id: String,
        metric: String,
        value: f64,
        replicate_key: String,
        #[serde(default)]
        run_id: Option<String>,
        actor: String,
        harness_art: String,
    },
    DeclareMetric {
        metric: String,
        #[serde(default)]
        role: MetricRole,
        #[serde(default)]
        noise_floor: f64,
        #[serde(default)]
        min_sweep_points: i64,
    },
    AcquireResource {
        worker_id: String,
        pool: String,
        capacity: i64,
    },
}

impl From<UnifiedEvent> for EggEvent {
    fn from(inner: UnifiedEvent) -> Self {
        Self::V4 { inner }
    }
}

// ============================================================================
// 2. EggSnapshot (Unified Planes 1–7 + v6 Diagnostics)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterfaceCard {
    pub art_id: String,
    pub spec_name: String,
    pub file: String,
    #[serde(default)]
    pub exports: Vec<String>,
    #[serde(default)]
    pub signature: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TermProvView {
    pub term: String,
    pub tier: i64,
    pub confidence: f64,
    pub poisoned_zero: bool,
}

fn serialize_pair_map<S, V>(
    map: &BTreeMap<(String, String), V>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
    V: Serialize,
{
    use serde::ser::SerializeMap;
    let mut m = serializer.serialize_map(Some(map.len()))?;
    for ((a, b), v) in map {
        m.serialize_entry(&format!("{a}:{b}"), v)?;
    }
    m.end()
}

#[derive(Debug, Clone, Serialize)]
pub struct EggSnapshot {
    // Core Planes 1–3 fields
    pub root_status: RootStatus,
    pub root_expr: String,
    pub watched_terms: BTreeMap<String, WatchedTermView>,
    pub artifact_statuses: BTreeMap<String, i64>,
    pub tainted_all: BTreeSet<String>,
    pub tainted_facets: BTreeSet<(String, String)>,
    pub stale_artifacts: BTreeSet<String>,
    pub hyp_tiers: BTreeMap<String, (i64, i64)>, // "claim@scope" -> (sup_tier, ref_tier)
    pub selected_winners: BTreeMap<String, String>,
    pub verify_missing_checks: BTreeMap<String, String>,
    pub type_errors: Vec<String>,
    pub sig_mismatches: Vec<String>,
    pub contradicted_terms: Vec<String>,
    pub perf_contradicted: BTreeSet<(String, String)>,
    pub suspect_impls: BTreeSet<String>,
    pub suspect_commutes: BTreeSet<(String, String)>,
    pub perf_slas_achieved: Vec<(String, f64, f64, String)>,
    pub perf_slas_failed: Vec<(String, f64, f64, String, f64, f64)>,
    pub unmet_slas: Vec<(String, f64, f64)>,
    pub frontier: UnifiedFrontier,
    pub active_leases: BTreeMap<String, String>,
    pub orphaned_workers: BTreeSet<String>,
    pub lease_conflicts: BTreeSet<(String, String, String)>,
    // Planes 4–6 algebraic diagnostics
    pub proto_errors: BTreeSet<(String, String, String)>,
    pub patch_conflicts: BTreeSet<(String, String, String, String, i64, i64)>,
    pub gluing_obstructions: BTreeSet<(String, String, String, String, String, String)>,
    pub merge_ready: BTreeSet<(String, String)>,
    pub merge_blocked: BTreeSet<(String, String, String)>,
    pub sla_infeasible: BTreeSet<(String, String)>,
    pub liquid_subty_ok: BTreeSet<String>,
    pub term_provenance: BTreeMap<String, TermProvView>,
    pub blocked_choices: BTreeSet<String>,
    pub blocked_choice_details: BTreeMap<String, Vec<String>>,
    // Plane 7: Algebraic Divide-and-Conquer frontiers & advisory
    pub frontier_refine_leaves: BTreeSet<String>,
    pub frontier_integrate: BTreeSet<String>,
    pub undecomposed_contenders: BTreeSet<String>,
    // v6 Proven Interface Map (keyed by spec_name)
    pub proven_interfaces: BTreeMap<String, InterfaceCard>,
    // Plane 8: Empirical Data-Science & Replicate Algebra
    #[serde(serialize_with = "serialize_pair_map")]
    pub replicate_envelopes: BTreeMap<(String, String), (f64, f64, i64, i64)>,
    pub metric_specs: BTreeMap<String, (MetricRole, f64, i64)>,
    pub ds_warnings: Vec<String>,
    pub resolved_hyps: BTreeMap<String, String>,
    pub active_resources: BTreeMap<String, Vec<String>>,
    pub session_hazards: i64,
    pub elapsed_ms: f64,
}

fn trunc_oneline(s: &str, max_chars: usize) -> String {
    let mut clean = String::with_capacity(s.len().min(max_chars.saturating_add(4)));
    let mut prev_space = false;
    for ch in s.chars() {
        let c = match ch {
            '\r' | '\n' | '\t' => ' ',
            other => other,
        };
        if c == ' ' {
            if !prev_space && !clean.is_empty() {
                clean.push(' ');
                prev_space = true;
            }
        } else {
            clean.push(c);
            prev_space = false;
        }
    }
    while clean.ends_with(' ') {
        clean.pop();
    }
    if clean.chars().count() <= max_chars {
        return clean;
    }
    if max_chars == 0 {
        return String::new();
    }
    if max_chars == 1 {
        return "…".to_string();
    }
    let mut out: String = clean.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

fn format_sla_bound(lo: f64, hi: f64) -> String {
    if lo <= -1e8 && hi >= 1e8 {
        "any".to_string()
    } else if lo <= -1e8 {
        format!("<= {hi}")
    } else if hi >= 1e8 {
        format!(">= {lo}")
    } else {
        format!("[{lo}..{hi}]")
    }
}

fn compact_interface_files(file_list: &str) -> String {
    let parts: Vec<&str> = file_list
        .split(", ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() <= 1 {
        return file_list.to_string();
    }
    parts
        .into_iter()
        .map(|p| {
            Path::new(p)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(p)
        })
        .collect::<Vec<&str>>()
        .join(", ")
}

impl EggSnapshot {
    /// Render a compact, Galois-sound snapshot with fixed per-section budgets so no single
    /// noisy section (such as `revise`) can starve `leaves`, `integrate`, `verify`, `leases`,
    /// `SLAs`, or `interfaces`, while ALWAYS surfacing every active hazard bit (bits 0..5).
    pub fn render_compact(&self, max_chars: usize) -> (String, i64) {
        let mut out = String::new();
        let mut rendered_mask: i64 = 0;

        out.push_str(&format!("# Unified v6 Egglog Mind ({:.2} ms)\n", self.elapsed_ms));
        out.push_str(&format!(
            "- Root status : **{:?}** (`{}`) | hazards=0b{:06b}\n",
            self.root_status, self.root_expr, self.session_hazards
        ));
        if !self.selected_winners.is_empty() {
            let winners = trunc_oneline(&format!("{:?}", self.selected_winners), 110);
            out.push_str(&format!("- Winners     : `{winners}`\n"));
        }

        // Priority 1: Always emit hard blockers FIRST (bits 16, 8, 4, 32, 2) so truncation can NEVER drop them!
        if !self.proto_errors.is_empty() {
            rendered_mask |= 16;
            out.push_str("\n## Protocol Errors (Pre-Spawn)\n");
            for (k, t, d) in self.proto_errors.iter().take(4) {
                let line = trunc_oneline(&format!("[{k}] `{t}`: {d}"), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.proto_errors.len() > 4 {
                out.push_str(&format!("- (+{} more)\n", self.proto_errors.len() - 4));
            }
        }
        if !self.patch_conflicts.is_empty() || !self.gluing_obstructions.is_empty() {
            rendered_mask |= 8;
            out.push_str("\n## Pre-Merge Obstructions (Patch / Sheaf)\n");
            for (a1, a2, f, s, l, h) in self.patch_conflicts.iter().take(3) {
                let line = trunc_oneline(
                    &format!("[patch-conflict] `{a1}` vs `{a2}` at `{f}:{s}[{l}..{h})`"),
                    110,
                );
                out.push_str(&format!("- {line}\n"));
            }
            if self.patch_conflicts.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more patch conflicts)\n",
                    self.patch_conflicts.len() - 3
                ));
            }
            for (r, a1, a2, k, v1, v2) in self.gluing_obstructions.iter().take(3) {
                let line = trunc_oneline(
                    &format!("[sheaf-obstruction] `{r}.{k}`: `{a1}`=`{v1}` vs `{a2}`=`{v2}`"),
                    110,
                );
                out.push_str(&format!("- {line}\n"));
            }
            if self.gluing_obstructions.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more sheaf obstructions)\n",
                    self.gluing_obstructions.len() - 3
                ));
            }
        }
        if !self.sla_infeasible.is_empty()
            || !self.type_errors.is_empty()
            || !self.sig_mismatches.is_empty()
        {
            rendered_mask |= 4;
            out.push_str("\n## Liquid SLA / Type Errors\n");
            for (t, r) in self.sla_infeasible.iter().take(4) {
                let line = trunc_oneline(&format!("[sla-infeasible:{r}] `{t}`"), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.sla_infeasible.len() > 4 {
                out.push_str(&format!(
                    "- (+{} more sla-infeasible)\n",
                    self.sla_infeasible.len() - 4
                ));
            }
            for e in self.type_errors.iter().take(3) {
                let line = trunc_oneline(&format!("[type-error] {e}"), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.type_errors.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more type errors)\n",
                    self.type_errors.len() - 3
                ));
            }
            for e in self.sig_mismatches.iter().take(3) {
                let line = trunc_oneline(&format!("[sig-mismatch] {e}"), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.sig_mismatches.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more sig mismatches)\n",
                    self.sig_mismatches.len() - 3
                ));
            }
        }
        if !self.blocked_choices.is_empty() {
            rendered_mask |= 32;
            out.push_str("\n## Blocked Closed Choices\n");
            for c in self.blocked_choices.iter().take(3) {
                let details = match self.blocked_choice_details.get(c) {
                    Some(items) if !items.is_empty() => {
                        let shown: Vec<String> = items
                            .iter()
                            .take(3)
                            .map(|item| {
                                if let Some((aid, rest)) = item.split_once(": ") {
                                    format!("`contender:{c}:{aid}`: {rest}")
                                } else {
                                    item.clone()
                                }
                            })
                            .collect();
                        let extra = items.len().saturating_sub(3);
                        if extra > 0 {
                            format!("{}; (+{extra} more)", shown.join("; "))
                        } else {
                            shown.join("; ")
                        }
                    }
                    _ => "waiting on active contender(s)".to_string(),
                };
                out.push_str(&format!(
                    "- Choice `{c}` blocked: {details} (fix above — only cap_branch contenders you want to disqualify)\n"
                ));
            }
            if self.blocked_choices.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more blocked choices)\n",
                    self.blocked_choices.len() - 3
                ));
            }
        }
        if !self.contradicted_terms.is_empty() || !self.perf_contradicted.is_empty() {
            rendered_mask |= 2;
            out.push_str("\n## Contradictions\n");
            for c in self.contradicted_terms.iter().take(3) {
                let line = trunc_oneline(&format!("`{c}`"), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.contradicted_terms.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more contradictions)\n",
                    self.contradicted_terms.len() - 3
                ));
            }
            for (a, m) in self.perf_contradicted.iter().take(3) {
                let line = trunc_oneline(&format!("Flaky `{a}` on `{m}`"), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.perf_contradicted.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more flaky metrics)\n",
                    self.perf_contradicted.len() - 3
                ));
            }
        }

        // Priority 2: Active frontier (bit 1) — actionability order with fixed caps
        let has_open = !self.frontier.explore.is_empty()
            || !self.frontier.decompose.is_empty()
            || !self.frontier.refine_terms.is_empty()
            || !self.frontier_refine_leaves.is_empty()
            || !self.frontier_integrate.is_empty()
            || !self.frontier.verify.is_empty()
            || !self.frontier.revise.is_empty();
        if has_open {
            rendered_mask |= 1;
        }
        let mut frontier_body = String::new();
        if !self.frontier.decompose.is_empty() {
            if self.frontier.decompose.len() > 4 {
                let shown: Vec<&String> = self.frontier.decompose.iter().take(4).collect();
                let extra = self.frontier.decompose.len() - 4;
                frontier_body.push_str(&format!("- decompose : {:?} (+{extra} more)\n", shown));
            } else {
                frontier_body.push_str(&format!("- decompose : {:?}\n", self.frontier.decompose));
            }
        }
        if !self.frontier.explore.is_empty() {
            if self.frontier.explore.len() > 4 {
                let shown: Vec<&String> = self.frontier.explore.iter().take(4).collect();
                let extra = self.frontier.explore.len() - 4;
                frontier_body.push_str(&format!("- explore   : {:?} (+{extra} more)\n", shown));
            } else {
                frontier_body.push_str(&format!("- explore   : {:?}\n", self.frontier.explore));
            }
        }
        if !self.frontier_refine_leaves.is_empty() {
            if self.frontier_refine_leaves.len() > 8 {
                let shown: Vec<&String> = self.frontier_refine_leaves.iter().take(8).collect();
                let extra = self.frontier_refine_leaves.len() - 8;
                frontier_body.push_str(&format!("- leaves    : {:?} (+{extra} more)\n", shown));
            } else {
                frontier_body.push_str(&format!("- leaves    : {:?}\n", self.frontier_refine_leaves));
            }
        }
        if !self.frontier_integrate.is_empty() {
            if self.frontier_integrate.len() > 6 {
                let shown: Vec<&String> = self.frontier_integrate.iter().take(6).collect();
                let extra = self.frontier_integrate.len() - 6;
                frontier_body.push_str(&format!("- integrate : {:?} (+{extra} more)\n", shown));
            } else {
                frontier_body.push_str(&format!("- integrate : {:?}\n", self.frontier_integrate));
            }
        }
        if !self.frontier.refine_terms.is_empty() {
            let has_dc_frontier = !self.frontier_refine_leaves.is_empty()
                || !self.frontier_integrate.is_empty()
                || !self.frontier.verify.is_empty()
                || !self.frontier.revise.is_empty()
                || !self.active_leases.is_empty();
            let filtered_refine: Vec<&String> = self
                .frontier
                .refine_terms
                .iter()
                .filter(|t| {
                    !self.frontier_integrate.contains(*t)
                        && !(has_dc_frontier
                            && (t.starts_with("(Compose ")
                                || t.starts_with("(And ")
                                || t.starts_with("(App ")))
                })
                .collect();
            if !filtered_refine.is_empty() {
                if filtered_refine.len() > 4 {
                    let shown: Vec<&String> = filtered_refine.iter().take(4).copied().collect();
                    let extra = filtered_refine.len() - 4;
                    frontier_body.push_str(&format!("- refine    : {:?} (+{extra} more)\n", shown));
                } else {
                    frontier_body.push_str(&format!("- refine    : {:?}\n", filtered_refine));
                }
            }
        }
        if !self.frontier.verify.is_empty() {
            let items: Vec<String> = self
                .frontier
                .verify
                .iter()
                .take(6)
                .map(|(art, tgt)| {
                    let need = self
                        .verify_missing_checks
                        .get(art)
                        .map(String::as_str)
                        .unwrap_or("mech+critic");
                    format!("({art:?}, {tgt:?} [needs: {need}])")
                })
                .collect();
            let extra = self.frontier.verify.len().saturating_sub(6);
            if extra > 0 {
                frontier_body.push_str(&format!(
                    "- verify    : {{{}, (+{extra} more)}}\n",
                    items.join(", ")
                ));
            } else {
                frontier_body.push_str(&format!("- verify    : {{{}}}\n", items.join(", ")));
            }
        }
        if !self.frontier.revise.is_empty() {
            // HARD CAP: max 2 items, each feedback capped to 120 chars, total section <= 220 chars
            let total = self.frontier.revise.len();
            let mut parts: Vec<String> = Vec::new();
            let mut used_chars = 0usize;
            for (art, tgt, fb) in self.frontier.revise.iter().take(2) {
                let short_fb = trunc_oneline(fb, 120);
                let item = format!("({art:?}, {tgt:?}, {short_fb:?})");
                if !parts.is_empty() && used_chars + item.chars().count() + 2 > 185 {
                    break;
                }
                used_chars += item.chars().count() + 2;
                parts.push(item);
            }
            let extra = total.saturating_sub(parts.len());
            let body = if extra > 0 {
                format!("{{{}, (+{extra} more)}}", parts.join(", "))
            } else {
                format!("{{{}}}", parts.join(", "))
            };
            frontier_body.push_str("- revise    : ");
            frontier_body.push_str(&trunc_oneline(&body, 206));
            frontier_body.push('\n');
        }
        if !self.undecomposed_contenders.is_empty() {
            let body = trunc_oneline(
                &format!(
                    "undecomposed contenders {:?} (consider egg_decompose)",
                    self.undecomposed_contenders
                ),
                116,
            );
            frontier_body.push_str("- hint      : ");
            frontier_body.push_str(&body);
            frontier_body.push('\n');
        }
        if !self.merge_ready.is_empty()
            && (self.root_status != RootStatus::Done || !self.merge_blocked.is_empty())
        {
            let n = self.merge_ready.len();
            let body = if n <= 2 {
                let shown: Vec<String> = self
                    .merge_ready
                    .iter()
                    .map(|(a, b)| format!("({a:?}, {b:?})"))
                    .collect();
                format!("{{{}}}", shown.join(", "))
            } else {
                format!("{n} clean pairs")
            };
            frontier_body.push_str("- merge_ok  : ");
            frontier_body.push_str(&trunc_oneline(&body, 100));
            frontier_body.push('\n');
        }
        if !self.lease_conflicts.is_empty() {
            let shown: Vec<String> = self
                .lease_conflicts
                .iter()
                .take(3)
                .map(|(g, wa, wb)| format!("({wa:?} vs {wb:?} on {})", trunc_oneline(g, 60)))
                .collect();
            let extra = self.lease_conflicts.len().saturating_sub(3);
            if extra > 0 {
                frontier_body.push_str(&format!(
                    "- conflicts : {{{}, (+{extra} more)}}\n",
                    shown.join(", ")
                ));
            } else {
                frontier_body.push_str(&format!("- conflicts : {{{}}}\n", shown.join(", ")));
            }
        }
        if !self.active_leases.is_empty() {
            let shown: Vec<String> = self
                .active_leases
                .iter()
                .take(4)
                .map(|(w, g)| format!("{w:?}: {:?}", trunc_oneline(g, 48)))
                .collect();
            let extra = self.active_leases.len().saturating_sub(4);
            if extra > 0 {
                frontier_body.push_str(&format!(
                    "- leases    : {{{}, (+{extra} more)}}\n",
                    shown.join(", ")
                ));
            } else {
                frontier_body.push_str(&format!("- leases    : {{{}}}\n", shown.join(", ")));
            }
        }
        if !self.orphaned_workers.is_empty() {
            let shown: Vec<String> = self
                .orphaned_workers
                .iter()
                .take(4)
                .map(|w| format!("{w:?}"))
                .collect();
            let extra = self.orphaned_workers.len().saturating_sub(4);
            if extra > 0 {
                frontier_body.push_str(&format!(
                    "- orphans   : {{{}, (+{extra} more)}}\n",
                    shown.join(", ")
                ));
            } else {
                frontier_body.push_str(&format!("- orphans   : {{{}}}\n", shown.join(", ")));
            }
        }
        let has_frontier_body = !frontier_body.is_empty()
            || !self.lease_conflicts.is_empty()
            || !self.orphaned_workers.is_empty();
        if has_frontier_body {
            out.push_str("\n## Active Frontier\n");
            out.push_str(&frontier_body);
        }

        // Priority 3: SLAs, Proven Interfaces, Watched Provenance
        if !self.perf_slas_failed.is_empty()
            || !self.unmet_slas.is_empty()
            || !self.perf_slas_achieved.is_empty()
        {
            out.push_str("\n## SLAs\n");
            for (m, t_lo, t_hi, a, l, h) in self.perf_slas_failed.iter().take(3) {
                let need = format_sla_bound(*t_lo, *t_hi);
                let line = trunc_oneline(
                    &format!("FAIL `{m}`=[{l:.2}..{h:.2}] (need {need}) by `{a}`"),
                    110,
                );
                out.push_str(&format!("- {line}\n"));
            }
            if self.perf_slas_failed.len() > 3 {
                out.push_str(&format!(
                    "- (+{} more failed SLAs)\n",
                    self.perf_slas_failed.len() - 3
                ));
            }
            if !self.unmet_slas.is_empty() {
                let items: Vec<String> = self
                    .unmet_slas
                    .iter()
                    .map(|(m, lo, hi)| format!("`{m}` {}", format_sla_bound(*lo, *hi)))
                    .collect();
                let line = trunc_oneline(&format!("Unmet: {}", items.join(", ")), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if !self.perf_slas_achieved.is_empty() {
                let norm_bits = |x: f64| -> u64 {
                    if x == 0.0 {
                        0.0_f64.to_bits()
                    } else {
                        x.to_bits()
                    }
                };
                let mut grouped: BTreeMap<(String, u64, u64), (f64, f64, BTreeSet<String>)> =
                    BTreeMap::new();
                for (m, lo, hi, a) in &self.perf_slas_achieved {
                    let key = (m.clone(), norm_bits(*lo), norm_bits(*hi));
                    grouped
                        .entry(key)
                        .or_insert_with(|| (*lo, *hi, BTreeSet::new()))
                        .2
                        .insert(a.clone());
                }
                let items: Vec<String> = grouped
                    .into_iter()
                    .map(|((m, _, _), (lo, hi, arts))| {
                        let bound = format_sla_bound(lo, hi);
                        if arts.len() == 1 {
                            let art = arts.iter().next().unwrap();
                            format!("`{m}` {bound} by `{art}`")
                        } else {
                            format!("`{m}` {bound} ({})", arts.len())
                        }
                    })
                    .collect();
                let line = trunc_oneline(&format!("Met: {}", items.join(", ")), 180);
                out.push_str(&format!("- {line}\n"));
            }
        }

        if !self.proven_interfaces.is_empty() {
            out.push_str("\n## Proven Interfaces\n");
            let shown_count = self.proven_interfaces.len().min(4);
            let extra_bytes = if self.proven_interfaces.len() > 4 { 16 } else { 0 };
            let remaining = max_chars.saturating_sub(out.len().saturating_add(extra_bytes));
            let iface_line_cap = if remaining >= shown_count * 144 {
                140
            } else {
                (remaining / shown_count.max(1))
                    .saturating_sub(4)
                    .clamp(72, 140)
            };
            for (spec_name, card) in self.proven_interfaces.iter().take(4) {
                let exports = if card.exports.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", card.exports.join(", "))
                };
                let files_display = compact_interface_files(&card.file);
                let sig = if card.signature.is_empty() {
                    String::new()
                } else {
                    format!(" :: {}", card.signature)
                };
                let line = trunc_oneline(
                    &format!(
                        "`{spec_name}` ({}){exports}: `{files_display}`{sig}",
                        card.art_id
                    ),
                    iface_line_cap,
                );
                out.push_str(&format!("- {line}\n"));
            }
            if self.proven_interfaces.len() > 4 {
                out.push_str(&format!(
                    "- (+{} more)\n",
                    self.proven_interfaces.len() - 4
                ));
            }
        }

        if !self.ds_warnings.is_empty() && out.len().saturating_add(40) < max_chars {
            out.push_str("\n## DS Warnings\n");
            for w in self.ds_warnings.iter().take(2) {
                let line = trunc_oneline(w, 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.ds_warnings.len() > 2 {
                out.push_str(&format!("- (+{} more)\n", self.ds_warnings.len() - 2));
            }
        }

        if !self.resolved_hyps.is_empty() && out.len().saturating_add(40) < max_chars {
            out.push_str("\n## Resolved Hypotheses\n");
            for (hyp, outcome) in self.resolved_hyps.iter().take(4) {
                let line = trunc_oneline(&format!("`{hyp}` -> {outcome}"), 110);
                out.push_str(&format!("- {line}\n"));
            }
            if self.resolved_hyps.len() > 4 {
                out.push_str(&format!("- (+{} more)\n", self.resolved_hyps.len() - 4));
            }
        }

        if !self.term_provenance.is_empty() && out.len().saturating_add(40) < max_chars {
            out.push_str("\n## Watched Provenance\n");
            for (name, pv) in self.term_provenance.iter().take(3) {
                out.push_str(&format!(
                    "- `{name}`: tier={}, conf={:.2}, zero={}\n",
                    pv.tier, pv.confidence, pv.poisoned_zero
                ));
            }
            if self.term_provenance.len() > 3 {
                out.push_str(&format!("- (+{} more)\n", self.term_provenance.len() - 3));
            }
        }

        if out.len() > max_chars && max_chars > 20 {
            let mut cut = max_chars - 16;
            while cut > 0 && !out.is_char_boundary(cut) {
                cut -= 1;
            }
            out.truncate(cut);
            out.push_str("\n…(truncated)");
        }
        (out, rendered_mask)
    }
}

// ============================================================================
// 3. Direct Typed Interning Helpers (matching `unified.rs`)
// ============================================================================

fn intern_ty(fs: &mut FullState<'_, '_>, ty: &TyExpr) -> Result<Value, EggError> {
    match ty {
        TyExpr::Unit => fs.add("TUnit", egglog::RawValues(vec![])),
        TyExpr::Schema(s) => fs.add("TSchema", s.as_str()),
    }
}

fn intern_term(fs: &mut FullState<'_, '_>, term: &TermExpr) -> Result<Value, EggError> {
    match term {
        TermExpr::SpecAtom(s) => {
            let atom = fs.add("Atom", s.as_str())?;
            fs.add("Spec", atom)
        }
        TermExpr::And(a, b) => {
            let va = intern_term(fs, a)?;
            let vb = intern_term(fs, b)?;
            fs.add("And", (va, vb))
        }
        TermExpr::Compose(a, b) => {
            let va = intern_term(fs, a)?;
            let vb = intern_term(fs, b)?;
            fs.add("Compose", (va, vb))
        }
        TermExpr::App(f, x) => {
            let vf = intern_term(fs, f)?;
            let vx = intern_term(fs, x)?;
            fs.add("App", (vf, vx))
        }
        TermExpr::Impl(n) => fs.add("Impl", n.as_str()),
        TermExpr::Tested(n) => fs.add("Tested", n.as_str()),
        TermExpr::TestedVal(v) => fs.add("TestedVal", v.as_str()),
        TermExpr::Proven(n) => fs.add("Proven", n.as_str()),
        TermExpr::Val(v) => fs.add("Val", v.as_str()),
        TermExpr::Id(ty) => {
            let vt = intern_ty(fs, ty)?;
            fs.add("Id", vt)
        }
    }
}

fn intern_pred(fs: &mut FullState<'_, '_>, pred: &Pred) -> Result<Value, EggError> {
    match pred {
        Pred::Ge(m, v) => fs.add("Ge", (m.as_str(), *v)),
        Pred::Lt(m, v) => fs.add("Lt", (m.as_str(), *v)),
        Pred::Le(m, v) => fs.add("Le", (m.as_str(), *v)),
        Pred::MinSeeds(m, n) => fs.add("MinSeeds", (m.as_str(), *n)),
        Pred::MaxSpread(m, d) => fs.add("MaxSpread", (m.as_str(), *d)),
        Pred::And(a, b) => {
            let va = intern_pred(fs, a)?;
            let vb = intern_pred(fs, b)?;
            fs.add("PAndPred", (va, vb))
        }
    }
}

fn intern_goal(fs: &mut FullState<'_, '_>, goal: &UnifiedGoal) -> Result<Value, EggError> {
    match goal {
        UnifiedGoal::Done => fs.add("Done", egglog::RawValues(vec![])),
        UnifiedGoal::Dead => fs.add("Dead", egglog::RawValues(vec![])),
        UnifiedGoal::Explore(topic) => fs.add("Explore", topic.as_str()),
        UnifiedGoal::HtnTask(hid) => fs.add("HtnTask", hid.as_str()),
        UnifiedGoal::RefineTerm(t) => {
            let vt = intern_term(fs, t)?;
            fs.add("RefineTerm", vt)
        }
        UnifiedGoal::RequireTerm { term, tag, pred } => {
            let vt = intern_term(fs, term)?;
            let vp = intern_pred(fs, pred)?;
            fs.add("RequireTerm", (vt, tag.as_str(), vp))
        }
        UnifiedGoal::WantDepTerm { term, slot } => {
            let vt = intern_term(fs, term)?;
            fs.add("WantDepTerm", (vt, slot.as_str()))
        }
        UnifiedGoal::Gate { hyp, min_tier } => {
            let vh = fs.add("ScopedHyp", (hyp.claim.as_str(), hyp.scope.as_str()))?;
            fs.add("Gate", (vh, *min_tier))
        }
        UnifiedGoal::ResolveHyp { hyp, min_tier } => {
            let vh = fs.add("ScopedHyp", (hyp.claim.as_str(), hyp.scope.as_str()))?;
            fs.add("ResolveHyp", (vh, *min_tier))
        }
        UnifiedGoal::And(a, b) => {
            let va = intern_goal(fs, a)?;
            let vb = intern_goal(fs, b)?;
            fs.add("GAnd", (va, vb))
        }
        UnifiedGoal::Or(a, b) => {
            let va = intern_goal(fs, a)?;
            let vb = intern_goal(fs, b)?;
            fs.add("GOr", (va, vb))
        }
        UnifiedGoal::Fallback(a, b) => {
            let va = intern_goal(fs, a)?;
            let vb = intern_goal(fs, b)?;
            fs.add("Fallback", (va, vb))
        }
        UnifiedGoal::OpenBestOf {
            dir,
            metric,
            slot,
            choice,
        } => {
            let vd = match dir {
                Dir::Max => fs.add("Max", egglog::RawValues(vec![]))?,
                Dir::Min => fs.add("Min", egglog::RawValues(vec![]))?,
            };
            let vc = fs.add("ChoiceId", choice.as_str())?;
            fs.add("OpenBestOf", (vd, metric.as_str(), slot.as_str(), vc))
        }
        UnifiedGoal::Then(a, b) => {
            let va = intern_goal(fs, a)?;
            let vb = intern_goal(fs, b)?;
            fs.add("Then", (va, vb))
        }
    }
}

fn assert_rel<K: egglog::IntoValues>(
    fs: &mut FullState<'_, '_>,
    name: &str,
    key: K,
) -> Result<(), EggError> {
    fs.add(name, key)?;
    Ok(())
}

struct DecomposedAwareCostModel {
    composite_terms: HashSet<Value>,
}

impl CostModel<DefaultCost> for DecomposedAwareCostModel {
    fn fold(
        &self,
        head: &str,
        children_cost: &[DefaultCost],
        head_cost: DefaultCost,
    ) -> DefaultCost {
        TreeAdditiveCostModel::default().fold(head, children_cost, head_cost)
    }

    fn enode_cost(&self, egraph: &EGraph, func: &Function, enode: &Enode<'_>) -> DefaultCost {
        if func.name() == "Spec" && self.composite_terms.contains(&enode.eclass) {
            1_000_000
        } else {
            TreeAdditiveCostModel::default().enode_cost(egraph, func, enode)
        }
    }
}

fn term_contains_spec_atom(term: &TermExpr, target: &str) -> bool {
    match term {
        TermExpr::SpecAtom(s) => s == target,
        TermExpr::And(a, b) | TermExpr::Compose(a, b) | TermExpr::App(a, b) => {
            term_contains_spec_atom(a, target) || term_contains_spec_atom(b, target)
        }
        TermExpr::Impl(_)
        | TermExpr::Tested(_)
        | TermExpr::TestedVal(_)
        | TermExpr::Proven(_)
        | TermExpr::Val(_)
        | TermExpr::Id(_) => false,
    }
}

fn collect_spec_atoms<'a>(term: &'a TermExpr, out: &mut Vec<&'a str>) {
    match term {
        TermExpr::SpecAtom(s) => out.push(s.as_str()),
        TermExpr::And(a, b) | TermExpr::Compose(a, b) | TermExpr::App(a, b) => {
            collect_spec_atoms(a, out);
            collect_spec_atoms(b, out);
        }
        TermExpr::Impl(_)
        | TermExpr::Tested(_)
        | TermExpr::TestedVal(_)
        | TermExpr::Proven(_)
        | TermExpr::Val(_)
        | TermExpr::Id(_) => {}
    }
}

fn format_term_dsl(term: &TermExpr) -> String {
    match term {
        TermExpr::SpecAtom(s) => format!("spec:{s}"),
        TermExpr::And(a, b) => format!("and({}, {})", format_term_dsl(a), format_term_dsl(b)),
        TermExpr::Compose(a, b) => {
            format!("compose({}, {})", format_term_dsl(a), format_term_dsl(b))
        }
        TermExpr::App(f, x) => format!("app({}, {})", format_term_dsl(f), format_term_dsl(x)),
        TermExpr::Impl(n) => format!("impl:{n}"),
        TermExpr::Tested(n) => format!("tested:{n}"),
        TermExpr::TestedVal(v) => format!("testedval:{v}"),
        TermExpr::Proven(n) => format!("proven:{n}"),
        TermExpr::Val(v) => format!("val:{v}"),
        TermExpr::Id(TyExpr::Unit) => "id:Unit".to_string(),
        TermExpr::Id(TyExpr::Schema(s)) => format!("id:{s}"),
    }
}

fn extract_unsolved_specs(extracted: &str) -> Vec<String> {
    let mut out = Vec::new();
    let needle = "(Spec (Atom \"";
    let mut rest = extracted;
    while let Some(idx) = rest.find(needle) {
        let after = &rest[idx + needle.len()..];
        if let Some(end) = after.find("\"))") {
            let name = &after[..end];
            if !out.iter().any(|x| x == name) {
                out.push(name.to_string());
            }
            rest = &after[end + 3..];
        } else {
            break;
        }
    }
    out
}

fn validate_art_id(field: &str, id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err(format!("invalid {field}: artifact ID must not be empty"));
    }
    if let Some(bad) = id
        .chars()
        .find(|c| c.is_control() || c.is_whitespace() || *c == '<' || *c == '>')
    {
        return Err(format!(
            "invalid {field} {id:?}: contains forbidden character {bad:?} (control, whitespace, '<', and '>' are not allowed in artifact IDs)"
        ));
    }
    Ok(())
}

/// Validates event fields before writing to JSONL (not enforced during `load_jsonl` replay
/// so historical logs with legacy malformed IDs remain readable).
pub fn validate_event_for_append(ev: &EggEvent) -> Result<(), String> {
    match ev {
        EggEvent::V4 { inner } => match inner {
            UnifiedEvent::RegisterArtifact { record } => {
                validate_art_id("id", &record.id)?;
                for (parent_id, _) in &record.uses {
                    validate_art_id("uses.parent_art_id", parent_id)?;
                }
                Ok(())
            }
            UnifiedEvent::RecordCheckPass {
                art_id,
                harness_art,
                ..
            } => {
                validate_art_id("art_id", art_id)?;
                validate_art_id("harness_art", harness_art)?;
                Ok(())
            }
            UnifiedEvent::RecordEvalPerf {
                art_id,
                harness_art,
                ..
            } => {
                validate_art_id("art_id", art_id)?;
                validate_art_id("harness_art", harness_art)?;
                Ok(())
            }
            UnifiedEvent::RejectReview { art_id, .. }
            | UnifiedEvent::ObserveEval { art_id, .. }
            | UnifiedEvent::RecordEvidence { art_id, .. }
            | UnifiedEvent::FlagFlaw { art_id, .. } => validate_art_id("art_id", art_id),
            UnifiedEvent::RecordExploreDone { report_art, .. } => {
                validate_art_id("report_art", report_art)
            }
            UnifiedEvent::RecordAdjudication { meta_art, .. } => {
                validate_art_id("meta_art", meta_art)
            }
            UnifiedEvent::SupersedeArtifact {
                old_art, new_art, ..
            } => {
                validate_art_id("old_art", old_art)?;
                validate_art_id("new_art", new_art)?;
                Ok(())
            }
            UnifiedEvent::AddRefinement { support_art, .. }
            | UnifiedEvent::AddCandidate { support_art, .. } => {
                validate_art_id("support_art", support_art)
            }
            _ => Ok(()),
        },
        EggEvent::RegisterHunk { art_id, .. }
        | EggEvent::AssertSection { art_id, .. }
        | EggEvent::SetArtConfidence { art_id, .. }
        | EggEvent::RetractArtifact { art_id, .. }
        | EggEvent::TagExploreArtifact { art_id, .. }
        | EggEvent::RegisterInterface { art_id, .. } => validate_art_id("art_id", art_id),
        EggEvent::DeclareMergePair { art1, art2 } => {
            validate_art_id("art1", art1)?;
            validate_art_id("art2", art2)?;
            Ok(())
        }
        EggEvent::RecordReplicateEval {
            art_id,
            metric,
            value,
            replicate_key,
            harness_art,
            ..
        } => {
            validate_art_id("art_id", art_id)?;
            validate_art_id("harness_art", harness_art)?;
            if metric.trim().is_empty() {
                return Err("RecordReplicateEval requires non-empty metric".into());
            }
            if !value.is_finite() {
                return Err(format!(
                    "invalid RecordReplicateEval value {value}: must be finite"
                ));
            }
            if replicate_key.trim().is_empty() {
                return Err("RecordReplicateEval requires non-empty replicate_key".into());
            }
            Ok(())
        }
        EggEvent::DeclareMetric {
            metric,
            noise_floor,
            min_sweep_points,
            ..
        } => {
            if metric.trim().is_empty() {
                return Err("DeclareMetric requires non-empty metric".into());
            }
            if !noise_floor.is_finite() || *noise_floor < 0.0 {
                return Err(format!(
                    "invalid DeclareMetric noise_floor {noise_floor}: must be finite and >= 0"
                ));
            }
            if *min_sweep_points < 0 {
                return Err(format!(
                    "invalid DeclareMetric min_sweep_points {min_sweep_points}: must be >= 0"
                ));
            }
            Ok(())
        }
        EggEvent::AcquireResource {
            worker_id,
            pool,
            capacity,
        } => {
            if worker_id.trim().is_empty() || pool.trim().is_empty() {
                return Err("AcquireResource requires non-empty worker_id and pool".into());
            }
            if *capacity < 1 {
                return Err(format!(
                    "invalid AcquireResource capacity {capacity}: must be >= 1"
                ));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn collect_unproven_leaf_specs(
    fs: &mut FullState<'_, '_>,
    term: &TermExpr,
    decompositions: &[(String, TermExpr)],
    visiting: &mut HashSet<String>,
    out: &mut BTreeSet<String>,
) -> Result<(), EggError> {
    match term {
        TermExpr::SpecAtom(s) => {
            let sv = intern_term(fs, term)?;
            let is_comp = fs.contains("term-is-composite", sv)?;
            let bodies: Vec<&TermExpr> = if is_comp {
                decompositions
                    .iter()
                    .filter(|(lhs, _)| lhs == s)
                    .map(|(_, rhs)| rhs)
                    .collect()
            } else {
                Vec::new()
            };
            if !bodies.is_empty() && visiting.insert(s.clone()) {
                for body in bodies {
                    collect_unproven_leaf_specs(fs, body, decompositions, visiting, out)?;
                }
                visiting.remove(s);
            } else {
                let lst = fs
                    .lookup("status", sv)?
                    .map(|v| fs.value_to_base::<i64>(v))
                    .unwrap_or(0);
                let lbad = fs
                    .lookup("epistemic-bad", sv)?
                    .map(|v| fs.value_to_base::<i64>(v))
                    .unwrap_or(0);
                if lst < 2 || lbad > 0 {
                    out.insert(s.clone());
                }
            }
            Ok(())
        }
        TermExpr::And(a, b) | TermExpr::Compose(a, b) | TermExpr::App(a, b) => {
            collect_unproven_leaf_specs(fs, a, decompositions, visiting, out)?;
            collect_unproven_leaf_specs(fs, b, decompositions, visiting, out)
        }
        _ => Ok(()),
    }
}

fn diagnose_pred_failures(
    art: &str,
    pred: &Pred,
    perf_lo: &HashMap<(String, String), f64>,
    perf_hi: &HashMap<(String, String), f64>,
    rep_envelopes: &BTreeMap<(String, String), (f64, f64, i64, i64)>,
    metric_specs: &BTreeMap<String, (MetricRole, f64, i64)>,
    out: &mut Vec<String>,
) {
    let push_unique = |out: &mut Vec<String>, s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    match pred {
        Pred::And(a, b) => {
            diagnose_pred_failures(art, a, perf_lo, perf_hi, rep_envelopes, metric_specs, out);
            diagnose_pred_failures(art, b, perf_lo, perf_hi, rep_envelopes, metric_specs, out);
        }
        Pred::Ge(m, thresh) => {
            let key = (art.to_string(), m.clone());
            match (perf_lo.get(&key), perf_hi.get(&key)) {
                (Some(&lo), Some(&hi)) => {
                    if lo > hi || lo < *thresh {
                        push_unique(
                            out,
                            format!("fails Ge({m}, {thresh:?}): perf=[{lo}..{hi}]"),
                        );
                    }
                }
                _ => push_unique(out, format!("missing eval_perf: {m}")),
            }
        }
        Pred::Lt(m, thresh) => {
            let key = (art.to_string(), m.clone());
            match (perf_lo.get(&key), perf_hi.get(&key)) {
                (Some(&lo), Some(&hi)) => {
                    if lo > hi || hi >= *thresh {
                        push_unique(
                            out,
                            format!("fails Lt({m}, {thresh:?}): perf=[{lo}..{hi}]"),
                        );
                    }
                }
                _ => push_unique(out, format!("missing eval_perf: {m}")),
            }
        }
        Pred::Le(m, thresh) => {
            let key = (art.to_string(), m.clone());
            match (perf_lo.get(&key), perf_hi.get(&key)) {
                (Some(&lo), Some(&hi)) => {
                    if lo > hi || hi > *thresh {
                        push_unique(
                            out,
                            format!("fails Le({m}, {thresh:?}): perf=[{lo}..{hi}]"),
                        );
                    }
                }
                _ => push_unique(out, format!("missing eval_perf: {m}")),
            }
        }
        Pred::MinSeeds(m, min_n) => {
            let key = (art.to_string(), m.clone());
            match rep_envelopes.get(&key) {
                Some(&(_lo, _hi, seeds, _runs)) => {
                    if seeds < *min_n {
                        push_unique(
                            out,
                            format!("fails MinSeeds({m}, {min_n}): seeds={seeds}"),
                        );
                    }
                }
                None => push_unique(out, format!("fails MinSeeds({m}, {min_n}): seeds=0")),
            }
        }
        Pred::MaxSpread(m, max_d) => {
            let key = (art.to_string(), m.clone());
            match rep_envelopes.get(&key) {
                Some(&(lo, hi, _seeds, _runs)) => {
                    let spread = hi - lo;
                    if spread > *max_d {
                        push_unique(
                            out,
                            format!("fails MaxSpread({m}, {max_d:?}): spread={spread:.4}"),
                        );
                    }
                }
                None => push_unique(out, format!("missing replicate_eval: {m}")),
            }
        }
    }
    if let Pred::Ge(m, _) | Pred::Lt(m, _) | Pred::Le(m, _) = pred {
        if let Some(&(_, _, min_sp)) = metric_specs.get(m) {
            if min_sp > 0 {
                let key = (art.to_string(), m.clone());
                if let Some(&(_, _, seeds, _)) = rep_envelopes.get(&key) {
                    if seeds < min_sp {
                        push_unique(
                            out,
                            format!("replicates({m})={seeds} < min_sweep_points({min_sp})"),
                        );
                    }
                }
            }
        }
    }
}

// ============================================================================
// 4. EggMind Engine
// ============================================================================

pub struct EggMind {
    pub base: BaseState,
    // Plane 4: Explicit choreographies
    proto_steps: Vec<(String, String, String, String, String)>,
    proto_branch_projs: Vec<(String, String, String, String)>,
    proto_waits: Vec<(String, String, String)>,
    proto_ends: BTreeSet<String>,
    // Plane 5: Patch hunks, explicit merge pairs, Sheaf local sections
    hunks: Vec<(String, String, String, i64, i64)>,
    merge_pairs: Vec<(String, String)>,
    sections: Vec<(String, String, String, String)>,
    // Plane 6a & 6b: Provenance confidences & Liquid interval bounds/SLAs
    art_confs: BTreeMap<String, f64>,
    term_bounds: Vec<(TermExpr, f64, f64, f64, f64, f64, f64)>,
    liquid_slas: Vec<(TermExpr, f64, f64, f64)>,
    // Plane 7: Mid-run algebraic spec decompositions
    decompositions: Vec<(String, TermExpr)>,
    // v6 Cycle Algebra: superseded plans, retracted artifacts, explore tags
    superseded_plans: BTreeSet<(String, String)>,
    retracted_artifacts: BTreeMap<String, String>,
    explore_tags: BTreeSet<(String, String)>,
    // v6 Proven Interface Map (keyed by (art_id, file))
    interfaces: BTreeMap<(String, String), InterfaceCard>,
    // Plane 8: Empirical Data-Science & Replicate Algebra
    replicate_evals: Vec<(String, String, f64, String, Option<String>, String, String)>,
    metric_specs: BTreeMap<String, (MetricRole, f64, i64)>,
    worker_resources: BTreeMap<String, BTreeMap<String, i64>>,
}

impl EggMind {
    pub fn new(root_idea: impl Into<String>) -> Self {
        let idea = root_idea.into();
        Self {
            base: BaseState::new(idea),
            proto_steps: Vec::new(),
            proto_branch_projs: Vec::new(),
            proto_waits: Vec::new(),
            proto_ends: BTreeSet::new(),
            hunks: Vec::new(),
            merge_pairs: Vec::new(),
            sections: Vec::new(),
            art_confs: BTreeMap::new(),
            term_bounds: Vec::new(),
            liquid_slas: Vec::new(),
            decompositions: Vec::new(),
            superseded_plans: BTreeSet::new(),
            retracted_artifacts: BTreeMap::new(),
            explore_tags: BTreeSet::new(),
            interfaces: BTreeMap::new(),
            replicate_evals: Vec::new(),
            metric_specs: BTreeMap::new(),
            worker_resources: BTreeMap::new(),
        }
    }

    pub fn apply(&mut self, ev: EggEvent) -> Result<(), String> {
        match ev {
            EggEvent::V4 { inner } => {
                if let UnifiedEvent::Init { root_idea } = &inner {
                    *self = Self::new(root_idea.clone());
                    return Ok(());
                }
                if let UnifiedEvent::ReleaseWorker { worker_id } = &inner {
                    self.worker_resources.remove(worker_id);
                }
                self.base.apply(inner)
            }
            EggEvent::ProtoStep {
                pid,
                from_role,
                to_role,
                msg_kind,
                payload,
            } => {
                self.proto_steps
                    .push((pid, from_role, to_role, msg_kind, payload));
                Ok(())
            }
            EggEvent::ProtoBranchProj {
                pid,
                role,
                branch_a_obs,
                branch_b_obs,
            } => {
                self.proto_branch_projs
                    .push((pid, role, branch_a_obs, branch_b_obs));
                Ok(())
            }
            EggEvent::ProtoWait {
                pid,
                waiter_role,
                waited_role,
            } => {
                self.proto_waits.push((pid, waiter_role, waited_role));
                Ok(())
            }
            EggEvent::ProtoEnd { pid } => {
                self.proto_ends.insert(pid);
                Ok(())
            }
            EggEvent::RegisterHunk {
                art_id,
                file,
                symbol,
                start,
                end,
            } => {
                if start >= end {
                    return Err(format!("invalid hunk [{start}, {end}) on {file}:{symbol}"));
                }
                self.hunks.push((art_id, file, symbol, start, end));
                Ok(())
            }
            EggEvent::DeclareMergePair { art1, art2 } => {
                self.merge_pairs.push((art1, art2));
                Ok(())
            }
            EggEvent::AssertSection {
                art_id,
                region,
                key,
                val,
            } => {
                self.sections.push((art_id, region, key, val));
                Ok(())
            }
            EggEvent::SetArtConfidence { art_id, confidence } => {
                if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
                    return Err(format!("confidence must be in [0, 1], got {confidence}"));
                }
                self.art_confs.insert(art_id, confidence);
                Ok(())
            }
            EggEvent::SetTermBounds {
                term,
                lat_lo,
                lat_hi,
                mem_lo,
                mem_hi,
                tput_lo,
                tput_hi,
            } => {
                if lat_lo > lat_hi || mem_lo > mem_hi || tput_lo > tput_hi {
                    return Err("invalid term interval bounds (lo > hi)".into());
                }
                self.term_bounds
                    .push((term, lat_lo, lat_hi, mem_lo, mem_hi, tput_lo, tput_hi));
                Ok(())
            }
            EggEvent::SetLiquidSla {
                term,
                max_lat,
                max_mem,
                min_tput,
            } => {
                self.liquid_slas.push((term, max_lat, max_mem, min_tput));
                Ok(())
            }
            EggEvent::DecomposeSpec { spec_name, body } => {
                if spec_name.trim().is_empty() {
                    return Err("spec_name must not be empty".into());
                }
                if !self.base.atom_sigs.contains_key(&spec_name) {
                    return Err(format!(
                        "undefined target spec '{spec_name}' in DecomposeSpec (call DefineSpec first)"
                    ));
                }
                let mut child_atoms: Vec<&str> = Vec::new();
                collect_spec_atoms(&body, &mut child_atoms);
                for child in &child_atoms {
                    if !self.base.atom_sigs.contains_key(*child) {
                        return Err(format!(
                            "undefined child spec '{child}' in DecomposeSpec body for '{spec_name}' (call DefineSpec first)"
                        ));
                    }
                }
                if term_contains_spec_atom(&body, &spec_name) {
                    return Err(format!(
                        "direct self-cycle in decomposition: spec '{spec_name}' appears in its own body"
                    ));
                }
                // Check indirect cycles through existing decompositions (excluding any prior entry for `spec_name` being replaced)
                let mut stack: Vec<&str> = child_atoms;
                let mut visited: HashSet<&str> = HashSet::new();
                while let Some(cur) = stack.pop() {
                    if cur == spec_name.as_str() {
                        return Err(format!(
                            "indirect cycle in decomposition: spec '{spec_name}' transitively references itself"
                        ));
                    }
                    if visited.insert(cur) {
                        for (lhs, rhs) in &self.decompositions {
                            if lhs == cur && lhs != spec_name.as_str() {
                                collect_spec_atoms(rhs, &mut stack);
                            }
                        }
                    }
                }
                // Replace any prior decomposition for `spec_name` (last-write-wins) so unioning two
                // overlapping bodies for the same spec can never form an infinite e-class cycle.
                self.decompositions.retain(|(lhs, _)| lhs != &spec_name);
                self.decompositions.push((spec_name, body));
                Ok(())
            }
            EggEvent::SupersedePlan {
                htn_id,
                old_plan_id,
                new_plan_id,
            } => {
                if htn_id.trim().is_empty()
                    || old_plan_id.trim().is_empty()
                    || new_plan_id.trim().is_empty()
                {
                    return Err(
                        "SupersedePlan requires non-empty htn_id, old_plan_id, and new_plan_id"
                            .into(),
                    );
                }
                if old_plan_id == new_plan_id {
                    return Err(format!(
                        "SupersedePlan old_plan_id and new_plan_id must differ (got '{old_plan_id}')"
                    ));
                }
                self.superseded_plans.insert((htn_id, old_plan_id));
                Ok(())
            }
            EggEvent::RetractArtifact { art_id, reason } => {
                if !self.base.artifacts.contains_key(&art_id) {
                    return Err(format!(
                        "RetractArtifact unknown artifact '{art_id}' (register artifact first)"
                    ));
                }
                self.retracted_artifacts.insert(art_id, reason);
                Ok(())
            }
            EggEvent::TagExploreArtifact { art_id, topic } => {
                if art_id.trim().is_empty() || topic.trim().is_empty() {
                    return Err("TagExploreArtifact requires non-empty art_id and topic".into());
                }
                if !self.base.artifacts.contains_key(&art_id) {
                    return Err(format!(
                        "TagExploreArtifact unknown artifact '{art_id}' (register artifact first)"
                    ));
                }
                self.explore_tags.insert((art_id, topic));
                Ok(())
            }
            EggEvent::RegisterInterface {
                art_id,
                spec_name,
                file,
                exports,
                signature,
            } => {
                if art_id.trim().is_empty()
                    || spec_name.trim().is_empty()
                    || file.trim().is_empty()
                {
                    return Err(
                        "RegisterInterface requires non-empty art_id, spec_name, and file".into(),
                    );
                }
                if !self.base.artifacts.contains_key(&art_id) {
                    return Err(format!(
                        "RegisterInterface unknown artifact '{art_id}' (register artifact first)"
                    ));
                }
                self.interfaces.insert(
                    (art_id.clone(), file.clone()),
                    InterfaceCard {
                        art_id,
                        spec_name,
                        file,
                        exports,
                        signature,
                    },
                );
                Ok(())
            }
            EggEvent::RecordReplicateEval {
                art_id,
                metric,
                value,
                replicate_key,
                run_id,
                actor,
                harness_art,
            } => {
                if metric.trim().is_empty() {
                    return Err("RecordReplicateEval requires non-empty metric".into());
                }
                if !value.is_finite() {
                    return Err(format!("invalid replicate eval value {value}: must be finite"));
                }
                if replicate_key.trim().is_empty() {
                    return Err("RecordReplicateEval requires non-empty replicate_key".into());
                }
                self.replicate_evals.push((
                    art_id,
                    metric,
                    value,
                    replicate_key,
                    run_id,
                    actor,
                    harness_art,
                ));
                Ok(())
            }
            EggEvent::DeclareMetric {
                metric,
                role,
                noise_floor,
                min_sweep_points,
            } => {
                if metric.trim().is_empty() {
                    return Err("DeclareMetric requires non-empty metric".into());
                }
                if !noise_floor.is_finite() || noise_floor < 0.0 {
                    return Err(format!(
                        "invalid DeclareMetric noise_floor {noise_floor}: must be finite and >= 0"
                    ));
                }
                if min_sweep_points < 0 {
                    return Err(format!(
                        "invalid DeclareMetric min_sweep_points {min_sweep_points}: must be >= 0"
                    ));
                }
                self.metric_specs
                    .insert(metric, (role, noise_floor, min_sweep_points));
                Ok(())
            }
            EggEvent::AcquireResource {
                worker_id,
                pool,
                capacity,
            } => {
                if worker_id.trim().is_empty() || pool.trim().is_empty() {
                    return Err("AcquireResource requires non-empty worker_id and pool".into());
                }
                if capacity < 1 {
                    return Err(format!(
                        "invalid AcquireResource capacity {capacity}: must be >= 1"
                    ));
                }
                self.worker_resources
                    .entry(worker_id)
                    .or_default()
                    .insert(pool, capacity);
                Ok(())
            }
        }
    }

    fn lock_path(path: &Path) -> std::path::PathBuf {
        let mut os = path.as_os_str().to_os_string();
        os.push(".lock");
        std::path::PathBuf::from(os)
    }

    fn open_lock(path: &Path) -> Result<File, String> {
        let lp = Self::lock_path(path);
        OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(&lp)
            .map_err(|e| format!("open lock {}: {e}", lp.display()))
    }

    fn parse_line(t: &str, idx: usize) -> Result<EggEvent, String> {
        if let Ok(ev) = serde_json::from_str::<EggEvent>(t) {
            return Ok(ev);
        }
        let v4: UnifiedEvent =
            serde_json::from_str(t).map_err(|e| format!("parse line {}: {e}", idx + 1))?;
        Ok(EggEvent::V4 { inner: v4 })
    }

    fn load_jsonl_unlocked(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
        let mut mem: Option<Self> = None;
        for (idx, line) in BufReader::new(file).lines().enumerate() {
            let line = line.map_err(|e| format!("line {}: {e}", idx + 1))?;
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            let ev = Self::parse_line(t, idx)?;
            match &ev {
                EggEvent::V4 {
                    inner: UnifiedEvent::Init { root_idea },
                } => mem = Some(Self::new(root_idea.clone())),
                _ => {
                    let m = mem.as_mut().ok_or("log must begin with Init")?;
                    m.apply(ev)?;
                }
            }
        }
        mem.ok_or_else(|| "empty event log".into())
    }

    fn is_readonly_lock_error(e: &std::io::Error) -> bool {
        matches!(
            e.kind(),
            std::io::ErrorKind::PermissionDenied
                | std::io::ErrorKind::ReadOnlyFilesystem
                | std::io::ErrorKind::NotFound
        )
    }

    pub fn load_jsonl(path: &Path) -> Result<Self, String> {
        let lp = Self::lock_path(path);
        match OpenOptions::new().create(true).read(true).write(true).open(&lp) {
            Ok(lock_file) => {
                lock_file
                    .lock_shared()
                    .map_err(|e| format!("lock_shared {}: {e}", path.display()))?;
                let res = Self::load_jsonl_unlocked(path);
                let _ = lock_file.unlock();
                res
            }
            Err(e) if Self::is_readonly_lock_error(&e) => {
                if let Ok(ro_lock) = File::open(&lp) {
                    if ro_lock.lock_shared().is_ok() {
                        let res = Self::load_jsonl_unlocked(path);
                        let _ = ro_lock.unlock();
                        return res;
                    }
                }
                Self::load_jsonl_unlocked(path)
            }
            Err(e) => Err(format!("open lock {}: {e}", lp.display())),
        }
    }

    /// Atomic single-event append: delegates to [`Self::append_batch_jsonl`].
    pub fn append_jsonl(path: &Path, ev: &EggEvent) -> Result<(), String> {
        Self::append_batch_jsonl(path, std::slice::from_ref(ev))
    }

    /// Atomic batch append: acquires OS lock ONCE, validates every event in order, and flushes all lines.
    pub fn append_batch_jsonl(path: &Path, events: &[EggEvent]) -> Result<(), String> {
        for ev in events {
            validate_event_for_append(ev)?;
        }
        let lock_file = Self::open_lock(path)?;
        lock_file
            .lock()
            .map_err(|e| format!("lock {}: {e}", path.display()))?;
        let res = (|| {
            let mut mem = if path.exists() {
                Some(Self::load_jsonl_unlocked(path)?)
            } else {
                None
            };
            for ev in events {
                match ev {
                    EggEvent::V4 {
                        inner: UnifiedEvent::Init { root_idea },
                    } => mem = Some(Self::new(root_idea.clone())),
                    other => {
                        let m = mem.as_mut().ok_or("log must begin with Init")?;
                        m.apply(other.clone())?;
                    }
                }
            }
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("open {}: {e}", path.display()))?;
            for ev in events {
                let line = match ev {
                    EggEvent::V4 { inner } => {
                        serde_json::to_string(inner).map_err(|e| format!("serialize: {e}"))?
                    }
                    other => serde_json::to_string(other).map_err(|e| format!("serialize: {e}"))?,
                };
                writeln!(file, "{line}").map_err(|e| format!("write: {e}"))?;
            }
            file.flush().map_err(|e| format!("flush: {e}"))?;
            Ok(())
        })();
        let _ = lock_file.unlock();
        res
    }

    pub fn tick(&self) -> Result<EggSnapshot, String> {
        let t0 = Instant::now();
        let mut eg = EGraph::default();
        eg.parse_and_run_program(None, KERNEL_EGG)
            .map_err(|e| format!("kernel/egg_mind.egg load error: {e}"))?;

        let revision_pairs: HashSet<(String, String)> = self
            .base
            .supersedes
            .iter()
            .map(|(old_a, new_a, _)| (new_a.clone(), old_a.clone()))
            .collect();

        // v0.7.1: Build non-breaking supersede successor map (old_art -> latest valid non-retracted replacement)
        let mut nb_direct: HashMap<&str, &str> = HashMap::new();
        let mut breaking_superseded: HashSet<&str> = HashSet::new();
        for (old_a, new_a, breaking) in &self.base.supersedes {
            if *breaking {
                breaking_superseded.insert(old_a.as_str());
                nb_direct.remove(old_a.as_str());
            } else if !breaking_superseded.contains(old_a.as_str()) {
                nb_direct.insert(old_a.as_str(), new_a.as_str());
            }
        }
        let mut non_breaking_successor: HashMap<String, String> = HashMap::new();
        for &start in nb_direct.keys() {
            let mut cur = start;
            let mut visited: HashSet<&str> = HashSet::new();
            visited.insert(cur);
            let mut cycle = false;
            while let Some(&next) = nb_direct.get(cur) {
                if !visited.insert(next) {
                    cycle = true;
                    break;
                }
                cur = next;
            }
            if !cycle
                && cur != start
                && self.base.artifacts.contains_key(cur)
                && !self.retracted_artifacts.contains_key(cur)
                && !breaking_superseded.contains(cur)
            {
                non_breaking_successor.insert(start.to_string(), cur.to_string());
            }
        }

        let mut art_facets: HashMap<String, HashSet<String>> = HashMap::new();
        for id in self.base.artifacts.keys() {
            art_facets.entry(id.clone()).or_default().insert("*".into());
        }
        for ev in &self.base.evidence {
            art_facets
                .entry(ev.art_id.clone())
                .or_default()
                .insert(ev.facet.clone());
        }
        for (art_id, f, _) in &self.base.flaws {
            art_facets
                .entry(art_id.clone())
                .or_default()
                .insert(f.clone());
        }
        for (art_id, m, _, _, _, _) in &self.base.eval_perfs {
            art_facets
                .entry(art_id.clone())
                .or_default()
                .insert(m.clone());
        }
        for (art_id, m, _, _, _, _, _) in &self.replicate_evals {
            art_facets
                .entry(art_id.clone())
                .or_default()
                .insert(m.clone());
        }

        let mut all_htn_ids: BTreeSet<String> = BTreeSet::new();
        all_htn_ids.insert(self.base.root_idea.clone());
        for (hid, _, _, _) in &self.base.refinements {
            all_htn_ids.insert(hid.clone());
        }

        let mut root_val: Option<Value> = None;
        let mut art_id_to_val: HashMap<String, Value> = HashMap::new();
        let mut val_to_art_id: HashMap<Value, String> = HashMap::new();
        let mut art_ranks: HashMap<String, i64> = HashMap::new();
        let mut hyp_val_map: HashMap<Value, (String, String)> = HashMap::new();

        // --- Phase 0: Direct Typed Insertion (Planes 1–7 + v6) ---
        eg.update(|mut fs| {
            let rv = intern_goal(&mut fs, &UnifiedGoal::htn(self.base.root_idea.clone()))?;
            root_val = Some(rv);
            assert_rel(&mut fs, "root-goal", rv)?;

            for (name, (d, c)) in &self.base.atom_sigs {
                let vd = intern_ty(&mut fs, d)?;
                let vc = intern_ty(&mut fs, c)?;
                assert_rel(&mut fs, "atom-sig", (name.as_str(), vd, vc))?;
            }
            for (name, ty) in &self.base.val_types {
                let vt = intern_ty(&mut fs, ty)?;
                assert_rel(&mut fs, "val-type", (name.as_str(), vt))?;
            }
            for term in self.base.watched_terms.values() {
                intern_term(&mut fs, term)?;
            }
            for (m, lo_v, hi_v) in &self.base.slas {
                assert_rel(&mut fs, "want-sla", (m.as_str(), *lo_v, *hi_v))?;
            }

            for (rank, rec) in self.base.artifacts.values().enumerate() {
                let is_retracted = self.retracted_artifacts.contains_key(&rec.id);
                let av = fs.add("ArtId", rec.id.as_str())?;
                art_id_to_val.insert(rec.id.clone(), av);
                val_to_art_id.insert(av, rec.id.clone());
                art_ranks.insert(rec.id.clone(), rank as i64);
                assert_rel(&mut fs, "artifact-rank", (av, rank as i64))?;
                assert_rel(
                    &mut fs,
                    "artifact-meta",
                    (av, rec.author.as_str(), rec.content_sha.as_str()),
                )?;
                let conf = self.art_confs.get(&rec.id).copied().unwrap_or(1.0);
                assert_rel(&mut fs, "art-conf", (rec.id.as_str(), conf))?;
                if !is_retracted {
                    if let (Some(d), Some(c)) = (&rec.dom, &rec.cod) {
                        let vd = intern_ty(&mut fs, d)?;
                        let vc = intern_ty(&mut fs, c)?;
                        assert_rel(&mut fs, "fn-sig", (rec.id.as_str(), vd, vc))?;
                    }
                    if let Some(target) = &rec.implements {
                        let vt = intern_term(&mut fs, target)?;
                        assert_rel(&mut fs, "implements", (vt, av))?;
                    }
                }
                for (parent_id, facet) in &rec.uses {
                    let pv = fs.add("ArtId", parent_id.as_str())?;
                    assert_rel(&mut fs, "uses", (av, pv, facet.as_str()))?;
                    let is_same_spec_revision = rec.implements.is_some()
                        && self
                            .base
                            .artifacts
                            .get(parent_id)
                            .and_then(|p| p.implements.as_ref())
                            == rec.implements.as_ref();
                    if !revision_pairs.contains(&(rec.id.clone(), parent_id.clone()))
                        && !is_same_spec_revision
                    {
                        let parent_flawed_on_facet = self
                            .base
                            .flaws
                            .iter()
                            .any(|(a, f, _)| a == parent_id && (f == "*" || f == facet));
                        if !parent_flawed_on_facet {
                            if let Some(rep) = non_breaking_successor.get(parent_id) {
                                if rep != &rec.id {
                                    let rpv = fs.add("ArtId", rep.as_str())?;
                                    assert_rel(&mut fs, "dep-uses", (av, rpv, facet.as_str()))?;
                                }
                            } else {
                                assert_rel(&mut fs, "dep-uses", (av, pv, facet.as_str()))?;
                            }
                        } else {
                            assert_rel(&mut fs, "dep-uses", (av, pv, facet.as_str()))?;
                        }
                    }
                }
            }

            for (art_id, reason) in &self.retracted_artifacts {
                let av = fs.add("ArtId", art_id.as_str())?;
                assert_rel(&mut fs, "flawed", (av, "*", reason.as_str()))?;
            }

            for (art_id, kind, actor, harness) in &self.base.checks {
                if self.retracted_artifacts.contains_key(art_id) {
                    continue;
                }
                let av = fs.add("ArtId", art_id.as_str())?;
                let hv = fs.add("ArtId", harness.as_str())?;
                let ks = match kind {
                    CheckKind::Mech => "mech",
                    CheckKind::Critic => "critic",
                };
                assert_rel(&mut fs, "check-pass", (av, ks, actor.as_str(), hv))?;
            }
            for (art_id, m, lo_v, hi_v, actor, harness) in &self.base.eval_perfs {
                if self.retracted_artifacts.contains_key(art_id) {
                    continue;
                }
                let av = fs.add("ArtId", art_id.as_str())?;
                let hv = fs.add("ArtId", harness.as_str())?;
                assert_rel(
                    &mut fs,
                    "eval-perf",
                    (av, m.as_str(), *lo_v, *hi_v, actor.as_str(), hv),
                )?;
            }
            for (art_id, target, fb) in &self.base.rejections {
                if self.retracted_artifacts.contains_key(art_id) {
                    continue;
                }
                let av = fs.add("ArtId", art_id.as_str())?;
                let vt = intern_term(&mut fs, target)?;
                assert_rel(&mut fs, "review-rejected", (av, vt, fb.as_str()))?;
            }
            for (topic, rep) in &self.base.explores_done {
                if self.retracted_artifacts.contains_key(rep) {
                    continue;
                }
                let av = fs.add("ArtId", rep.as_str())?;
                assert_rel(&mut fs, "explore-done", (topic.as_str(), av))?;
            }
            for (art_id, topic) in &self.explore_tags {
                if self.retracted_artifacts.contains_key(art_id) {
                    continue;
                }
                let av = fs.add("ArtId", art_id.as_str())?;
                assert_rel(&mut fs, "explore-done", (topic.as_str(), av))?;
            }
            for (term, m, lo_v, hi_v) in &self.base.ext_intervals {
                let vt = intern_term(&mut fs, term)?;
                let obs = fs.add("Metric", (m.as_str(), vt))?;
                fs.set("lo", obs, *lo_v)?;
                fs.set("hi", obs, *hi_v)?;
            }
            for (art_id, x, y) in &self.base.eval_obs {
                if self.retracted_artifacts.contains_key(art_id) {
                    continue;
                }
                assert_rel(&mut fs, "eval-obs", (art_id.as_str(), x.as_str(), y.as_str()))?;
            }
            for (a, b) in &self.base.active_commutes {
                let va = intern_term(&mut fs, a)?;
                let vb = intern_term(&mut fs, b)?;
                assert_rel(&mut fs, "assume-commute", (va, vb))?;
            }
            for ev in &self.base.evidence {
                if self.retracted_artifacts.contains_key(&ev.art_id) {
                    continue;
                }
                let hv = fs.add(
                    "ScopedHyp",
                    (ev.hyp.claim.as_str(), ev.hyp.scope.as_str()),
                )?;
                hyp_val_map.insert(hv, (ev.hyp.claim.clone(), ev.hyp.scope.clone()));
                let av = fs.add("ArtId", ev.art_id.as_str())?;
                assert_rel(
                    &mut fs,
                    "raw-evidence",
                    (
                        ev.ev_id.as_str(),
                        hv,
                        ev.polarity as i64,
                        ev.tier,
                        av,
                        ev.facet.as_str(),
                    ),
                )?;
            }
            for (hyp, outcome, meta) in &self.base.adjudications {
                if self.retracted_artifacts.contains_key(meta) {
                    continue;
                }
                let hv = fs.add("ScopedHyp", (hyp.claim.as_str(), hyp.scope.as_str()))?;
                hyp_val_map.insert(hv, (hyp.claim.clone(), hyp.scope.clone()));
                let mv = fs.add("ArtId", meta.as_str())?;
                assert_rel(&mut fs, "adjudicated", (hv, *outcome as i64, mv))?;
            }
            for (art_id, f, r) in &self.base.flaws {
                let av = fs.add("ArtId", art_id.as_str())?;
                assert_rel(&mut fs, "flawed", (av, f.as_str(), r.as_str()))?;
            }
            for (old_a, new_a, breaking) in &self.base.supersedes {
                let ov = fs.add("ArtId", old_a.as_str())?;
                let nv = fs.add("ArtId", new_a.as_str())?;
                assert_rel(
                    &mut fs,
                    "superseded-by",
                    (ov, nv, if *breaking { 1_i64 } else { 0_i64 }),
                )?;
            }
            for (hid, pid, sub, sup) in &self.base.refinements {
                if self.superseded_plans.contains(&(hid.clone(), pid.clone())) {
                    continue;
                }
                let sg = intern_goal(&mut fs, sub)?;
                let sa = fs.add("ArtId", sup.as_str())?;
                assert_rel(&mut fs, "refines", (hid.as_str(), pid.as_str(), sg, sa))?;
            }
            for (ch, aid, sub, tag, sup) in &self.base.candidates {
                let vc = fs.add("ChoiceId", ch.as_str())?;
                let sg = intern_goal(&mut fs, sub)?;
                let sa = fs.add("ArtId", sup.as_str())?;
                assert_rel(&mut fs, "candidate", (vc, aid.as_str(), sg, tag.as_str(), sa))?;
            }
            for hid in &self.base.closed_htns {
                assert_rel(&mut fs, "htn-closed", hid.as_str())?;
            }
            for ch in &self.base.closed_choices {
                let vc = fs.add("ChoiceId", ch.as_str())?;
                assert_rel(&mut fs, "choice-closed", vc)?;
            }
            for g in &self.base.capped_branches {
                let vg = intern_goal(&mut fs, g)?;
                assert_rel(&mut fs, "branch-capped", vg)?;
            }
            for (w_id, wg) in &self.base.workers {
                let vg = intern_goal(&mut fs, wg)?;
                assert_rel(&mut fs, "worker-goal", (w_id.as_str(), vg))?;
            }

            // --- Planes 4–6 inputs ---
            for (pid, fr, tr, mk, pl) in &self.proto_steps {
                assert_rel(
                    &mut fs,
                    "proto-step",
                    (pid.as_str(), fr.as_str(), tr.as_str(), mk.as_str(), pl.as_str()),
                )?;
            }
            for (pid, role, oa, ob) in &self.proto_branch_projs {
                assert_rel(
                    &mut fs,
                    "proto-branch-proj",
                    (pid.as_str(), role.as_str(), oa.as_str(), ob.as_str()),
                )?;
            }
            for (pid, w, wd) in &self.proto_waits {
                assert_rel(&mut fs, "proto-wait", (pid.as_str(), w.as_str(), wd.as_str()))?;
            }
            for pid in &self.proto_ends {
                assert_rel(&mut fs, "proto-ends", pid.as_str())?;
            }
            for (art_id, file, sym, s, e) in &self.hunks {
                if self.retracted_artifacts.contains_key(art_id) {
                    continue;
                }
                let av = fs.add("ArtId", art_id.as_str())?;
                val_to_art_id.entry(av).or_insert_with(|| art_id.clone());
                assert_rel(&mut fs, "art-hunk", (av, file.as_str(), sym.as_str(), *s, *e))?;
            }
            for (a1, a2) in &self.merge_pairs {
                if self.retracted_artifacts.contains_key(a1)
                    || self.retracted_artifacts.contains_key(a2)
                {
                    continue;
                }
                let v1 = fs.add("ArtId", a1.as_str())?;
                let v2 = fs.add("ArtId", a2.as_str())?;
                val_to_art_id.entry(v1).or_insert_with(|| a1.clone());
                val_to_art_id.entry(v2).or_insert_with(|| a2.clone());
                assert_rel(&mut fs, "merge-pair", (v1, v2))?;
            }
            for (art_id, reg, k, v) in &self.sections {
                if self.retracted_artifacts.contains_key(art_id) {
                    continue;
                }
                let av = fs.add("ArtId", art_id.as_str())?;
                val_to_art_id.entry(av).or_insert_with(|| art_id.clone());
                assert_rel(
                    &mut fs,
                    "worktree-section",
                    (av, reg.as_str(), k.as_str(), v.as_str()),
                )?;
            }
            for (term, l0, l1, m0, m1, t0, t1) in &self.term_bounds {
                let vt = intern_term(&mut fs, term)?;
                fs.set("t-lat-lo", vt, *l0)?;
                fs.set("t-lat-hi", vt, *l1)?;
                fs.set("t-mem-lo", vt, *m0)?;
                fs.set("t-mem-hi", vt, *m1)?;
                fs.set("t-tput-lo", vt, *t0)?;
                fs.set("t-tput-hi", vt, *t1)?;
            }
            for (term, ml, mm, mt) in &self.liquid_slas {
                let vt = intern_term(&mut fs, term)?;
                assert_rel(&mut fs, "liquid-sla", (vt, *ml, *mm, *mt))?;
            }
            // --- Plane 7 inputs ---
            for (spec_name, body) in &self.decompositions {
                let _sp = intern_term(&mut fs, &TermExpr::SpecAtom(spec_name.clone()))?;
                let vb = intern_term(&mut fs, body)?;
                assert_rel(&mut fs, "spec-decomposed", (spec_name.as_str(), vb))?;
            }
            // --- Plane 8 inputs: metric roles & noise floors ---
            for (metric, (role, nf, _min_sp)) in &self.metric_specs {
                assert_rel(&mut fs, "metric-role", (metric.as_str(), role.as_str()))?;
                assert_rel(&mut fs, "metric-noise-floor", (metric.as_str(), *nf))?;
            }
            Ok(())
        })
        .map_err(|e| format!("insert error: {e}"))?;

        // --- Phase 1: Pre-Spawn Protocol + Base Taint/Staleness ---
        eg.parse_and_run_program(
            None,
            "(run-schedule (saturate proto) (saturate taint))",
        )
        .map_err(|e| format!("phase1 error: {e}"))?;

        // Stratified complements for Plane 4 (`slot-unbound`, `proto-missing-mech-cand`),
        // and initial Plane 1 (`valid-artifact`/`valid-facet`/`not-stale`) so `patch_sheaf`
        // filters out already-retracted/tainted/stale artifacts from `merge-pair`.
        let mut bound_slots: HashSet<String> = HashSet::new();
        eg.constructor_enodes("slot-bound", |e| {
            bound_slots.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read slot-bound: {e}"))?;

        let mut wanted_slots: HashSet<String> = HashSet::new();
        eg.constructor_enodes("slot-wanted", |e| {
            wanted_slots.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read slot-wanted: {e}"))?;

        let mut has_mech_protos: HashSet<String> = HashSet::new();
        eg.constructor_enodes("proto-has-mech", |e| {
            has_mech_protos.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read proto-has-mech: {e}"))?;

        let mut tainted_all: BTreeSet<String> = BTreeSet::new();
        eg.constructor_enodes("tainted-all", |e| {
            if let Some(id) = val_to_art_id.get(&e.children[0]) {
                tainted_all.insert(id.clone());
            }
        })
        .map_err(|e| format!("read tainted-all: {e}"))?;

        let mut tainted_facets: BTreeSet<(String, String)> = BTreeSet::new();
        eg.constructor_enodes("tainted-facet", |e| {
            let f = eg.value_to_base::<egglog::sort::S>(e.children[1]).0;
            if let Some(id) = val_to_art_id.get(&e.children[0]) {
                tainted_facets.insert((id.clone(), f));
            }
        })
        .map_err(|e| format!("read tainted-facet: {e}"))?;

        let mut stale_artifacts: BTreeSet<String> = BTreeSet::new();
        eg.constructor_enodes("stale", |e| {
            if let Some(id) = val_to_art_id.get(&e.children[0]) {
                stale_artifacts.insert(id.clone());
            }
        })
        .map_err(|e| format!("read stale: {e}"))?;

        let superseded_old_arts: HashSet<&str> = self
            .base
            .supersedes
            .iter()
            .filter(|(_, new_a, _)| !self.retracted_artifacts.contains_key(new_a))
            .map(|(old_a, _, _)| old_a.as_str())
            .collect();

        eg.update(|mut fs| {
            for s in &wanted_slots {
                if !bound_slots.contains(s) {
                    assert_rel(&mut fs, "slot-unbound", s.as_str())?;
                }
            }
            for pid in &self.proto_ends {
                if !has_mech_protos.contains(pid) {
                    assert_rel(&mut fs, "proto-missing-mech-cand", pid.as_str())?;
                }
            }
            for (art_id, av) in &art_id_to_val {
                if !superseded_old_arts.contains(art_id.as_str()) {
                    assert_rel(&mut fs, "not-superseded", *av)?;
                }
                if !tainted_all.contains(art_id) {
                    assert_rel(&mut fs, "valid-artifact", *av)?;
                    if !stale_artifacts.contains(art_id) {
                        assert_rel(&mut fs, "not-stale", *av)?;
                    }
                    if let Some(facets) = art_facets.get(art_id) {
                        for f in facets {
                            if !tainted_facets.contains(&(art_id.clone(), f.clone()))
                                && !tainted_facets.contains(&(art_id.clone(), "*".to_string()))
                            {
                                assert_rel(&mut fs, "valid-facet", (*av, f.as_str()))?;
                            }
                        }
                    }
                }
            }
            Ok(())
        })
        .map_err(|e| format!("phase2a error: {e}"))?;

        // --- Phase 2b: Patch/Sheaf Obstructions (over valid non-stale artifacts) + Taint Cleanup ---
        eg.parse_and_run_program(
            None,
            "(run-schedule (saturate patch_sheaf) (saturate taint) (saturate taint_cleanup))",
        )
        .map_err(|e| format!("phase2b error: {e}"))?;

        let mut all_merge_pairs: Vec<(Value, Value)> = Vec::new();
        eg.constructor_enodes("merge-pair", |e| {
            all_merge_pairs.push((e.children[0], e.children[1]));
        })
        .map_err(|e| format!("read merge-pair: {e}"))?;

        let mut conflicted_pairs: HashSet<(Value, Value)> = HashSet::new();
        eg.constructor_enodes("patch-pair-conflicted", |e| {
            conflicted_pairs.insert((e.children[0], e.children[1]));
        })
        .map_err(|e| format!("read patch-pair-conflicted: {e}"))?;

        let mut obstructed_pairs: HashSet<(Value, Value)> = HashSet::new();
        eg.constructor_enodes("sheaf-pair-obstructed", |e| {
            obstructed_pairs.insert((e.children[0], e.children[1]));
        })
        .map_err(|e| format!("read sheaf-pair-obstructed: {e}"))?;

        tainted_all.clear();
        eg.constructor_enodes("tainted-all", |e| {
            if let Some(id) = val_to_art_id.get(&e.children[0]) {
                tainted_all.insert(id.clone());
            }
        })
        .map_err(|e| format!("re-read tainted-all: {e}"))?;

        tainted_facets.clear();
        eg.constructor_enodes("tainted-facet", |e| {
            let f = eg.value_to_base::<egglog::sort::S>(e.children[1]).0;
            if let Some(id) = val_to_art_id.get(&e.children[0]) {
                tainted_facets.insert((id.clone(), f));
            }
        })
        .map_err(|e| format!("re-read tainted-facet: {e}"))?;

        // Plane 8: Aggregate valid, independent (actor != author), untainted replicate evals
        // deduplicated by replicate_key (latest value per unique (art_id, metric, replicate_key)).
        let mut rep_by_key: BTreeMap<(String, String), BTreeMap<String, (f64, Option<String>)>> =
            BTreeMap::new();
        for (art_id, metric, value, replicate_key, run_id, actor, harness_art) in
            &self.replicate_evals
        {
            let Some(art) = self.base.artifacts.get(art_id) else {
                continue;
            };
            if self.retracted_artifacts.contains_key(art_id) || tainted_all.contains(art_id) {
                continue;
            }
            if tainted_facets.contains(&(art_id.clone(), metric.clone()))
                || tainted_facets.contains(&(art_id.clone(), "*".to_string()))
            {
                continue;
            }
            if actor == &art.author {
                continue;
            }
            if !self.base.artifacts.contains_key(harness_art)
                || self.retracted_artifacts.contains_key(harness_art)
                || tainted_all.contains(harness_art)
            {
                continue;
            }
            rep_by_key
                .entry((art_id.clone(), metric.clone()))
                .or_default()
                .insert(replicate_key.clone(), (*value, run_id.clone()));
        }

        let mut replicate_envelopes: BTreeMap<(String, String), (f64, f64, i64, i64)> =
            BTreeMap::new();
        for ((art_id, metric), entries) in rep_by_key {
            if entries.is_empty() {
                continue;
            }
            let mut rep_lo = f64::INFINITY;
            let mut rep_hi = f64::NEG_INFINITY;
            let mut distinct_runs: HashSet<&str> = HashSet::new();
            for (val, run_id) in entries.values() {
                if *val < rep_lo {
                    rep_lo = *val;
                }
                if *val > rep_hi {
                    rep_hi = *val;
                }
                if let Some(rid) = run_id.as_deref() {
                    let trimmed = rid.trim();
                    if !trimmed.is_empty() {
                        distinct_runs.insert(trimmed);
                    }
                }
            }
            let rep_count = entries.len() as i64;
            let unique_runs = if distinct_runs.is_empty() {
                rep_count
            } else {
                distinct_runs.len() as i64
            };
            replicate_envelopes.insert((art_id, metric), (rep_lo, rep_hi, rep_count, unique_runs));
        }

        eg.update(|mut fs| {
            for &(v1, v2) in &all_merge_pairs {
                if !conflicted_pairs.contains(&(v1, v2)) {
                    assert_rel(&mut fs, "patch-merge-clean", (v1, v2))?;
                }
                if !obstructed_pairs.contains(&(v1, v2)) {
                    assert_rel(&mut fs, "sheaf-glued", (v1, v2))?;
                }
            }
            for ((art_id, metric), &(rep_lo, rep_hi, rep_count, unique_runs)) in
                &replicate_envelopes
            {
                assert_rel(
                    &mut fs,
                    "rep-envelope",
                    (
                        art_id.as_str(),
                        metric.as_str(),
                        rep_lo,
                        rep_hi,
                        rep_count,
                        unique_runs,
                    ),
                )?;
            }
            Ok(())
        })
        .map_err(|e| format!("phase2c error: {e}"))?;

        // --- Phase 3: Trust + Refinement E-Graph + Semiring, Liquid Types & Divide-and-Conquer ---
        eg.parse_and_run_program(
            None,
            "(run-schedule
               (saturate proto_strat)
               (saturate merge_strat)
               (saturate trust)
               (repeat 6
                 (seq (saturate typing) (saturate decompose) (saturate algebra) (saturate typing)
                      (saturate verify) (saturate typing) (saturate epistemic)
                      peval (saturate typing) (saturate lattice)
                      (saturate liquid) (saturate semiring)))
               (saturate planning))",
        )
        .map_err(|e| format!("phase3 error: {e}"))?;

        let mut verified_ids: BTreeSet<String> = BTreeSet::new();
        eg.constructor_enodes("artifact-verified", |e| {
            if let Some(id) = val_to_art_id.get(&e.children[0]) {
                verified_ids.insert(id.clone());
            }
        })
        .map_err(|e| format!("read artifact-verified: {e}"))?;
        let rejected_ids: HashSet<String> = self
            .base
            .rejections
            .iter()
            .filter(|(a, _, _)| !self.retracted_artifacts.contains_key(a))
            .map(|(a, _, _)| a.clone())
            .collect();

        eg.update(|mut fs| {
            for (art_id, av) in &art_id_to_val {
                if !tainted_all.contains(art_id) {
                    if !verified_ids.contains(art_id) {
                        assert_rel(&mut fs, "artifact-unverified", *av)?;
                    }
                    if !rejected_ids.contains(art_id) {
                        assert_rel(&mut fs, "artifact-not-rejected", *av)?;
                    }
                }
            }
            Ok(())
        })
        .map_err(|e| format!("phase3b error: {e}"))?;

        // --- Phase 4 & 5: Branch Capping, then Multi-Level HTN + OpenBestOf Fixed-Point Loop ---
        eg.parse_and_run_program(None, "(run-schedule (saturate cap_branches))")
            .map_err(|e| format!("cap_branches error: {e}"))?;
        let mut last_pass: i64 = 0;
        for pass in 0_i64..8_i64 {
            last_pass = pass;
            eg.parse_and_run_program(None, "(run-schedule (saturate reduce))")
                .map_err(|e| format!("reduce error: {e}"))?;
            eg.update(|mut fs| assert_rel(&mut fs, "rollup-pass", pass))
                .map_err(|e| format!("rollup-pass error: {e}"))?;
            eg.parse_and_run_program(None, "(run-schedule (saturate rollup))")
                .map_err(|e| format!("rollup error: {e}"))?;
            let close_outs = eg
                .parse_and_run_program(None, "(run-schedule (saturate close))")
                .map_err(|e| format!("close error: {e}"))?;
            let updated = close_outs.iter().any(|o| match o {
                egglog::CommandOutput::RunSchedule(rep) => rep.updated,
                _ => false,
            });
            if !updated {
                break;
            }
        }
        eg.parse_and_run_program(None, "(run-schedule (saturate reduce))")
            .map_err(|e| format!("final reduce error: {e}"))?;

        // --- Phase 5b: Leasing, Frontier, Plane 7 Stratification & v5 Galois Hazard Bitmask ---
        let mut leased_goals: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("worker-goal", |e| {
            leased_goals.insert(e.children[1]);
        })
        .map_err(|e| format!("read worker-goal: {e}"))?;

        let mut done_val: Option<Value> = None;
        eg.constructor_enodes("Done", |e| {
            done_val = Some(e.eclass);
        })
        .map_err(|e| format!("read Done: {e}"))?;
        let mut dead_val: Option<Value> = None;
        eg.constructor_enodes("Dead", |e| {
            dead_val = Some(e.eclass);
        })
        .map_err(|e| format!("read Dead: {e}"))?;
        if done_val.is_some() && done_val == dead_val {
            return Err("internal e-graph invariant violated: $DONE == $DEAD".into());
        }

        let active_leased_goals: HashSet<Value> = leased_goals
            .iter()
            .copied()
            .filter(|g| Some(*g) != done_val && Some(*g) != dead_val)
            .collect();

        let mut composite_terms: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("term-is-composite", |e| {
            composite_terms.insert(e.children[0]);
        })
        .map_err(|e| format!("read term-is-composite: {e}"))?;

        let mut spec_terms: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("Spec", |e| {
            spec_terms.insert(e.eclass);
        })
        .map_err(|e| format!("read Spec: {e}"))?;

        let mut leased_terms: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("RefineTerm", |e| {
            if active_leased_goals.contains(&e.eclass) {
                leased_terms.insert(e.children[0]);
            }
        })
        .map_err(|e| format!("read RefineTerm for term-leased: {e}"))?;
        for ctor in ["RequireTerm", "WantDepTerm"] {
            eg.constructor_enodes(ctor, |e| {
                if active_leased_goals.contains(&e.eclass)
                    && !composite_terms.contains(&e.children[0])
                {
                    leased_terms.insert(e.children[0]);
                }
            })
            .map_err(|e| format!("read {ctor} for term-leased: {e}"))?;
        }

        let mut all_goal_eclasses: HashSet<Value> = HashSet::new();
        for ctor in [
            "Explore",
            "HtnTask",
            "RefineTerm",
            "RequireTerm",
            "WantDepTerm",
            "Gate",
            "ResolveHyp",
            "GAnd",
            "GOr",
            "Fallback",
            "OpenBestOf",
            "Then",
        ] {
            eg.constructor_enodes(ctor, |e| {
                all_goal_eclasses.insert(e.eclass);
            })
            .map_err(|e| format!("read {ctor}: {e}"))?;
        }

        let mut valid_arts_5b: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("valid-artifact", |e| {
            valid_arts_5b.insert(e.children[0]);
        })
        .map_err(|e| format!("read valid-artifact for phase5b: {e}"))?;
        let mut not_stale_arts_5b: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("not-stale", |e| {
            not_stale_arts_5b.insert(e.children[0]);
        })
        .map_err(|e| format!("read not-stale for phase5b: {e}"))?;
        let mut unverified_arts_5b: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("artifact-unverified", |e| {
            unverified_arts_5b.insert(e.children[0]);
        })
        .map_err(|e| format!("read artifact-unverified for phase5b: {e}"))?;
        let mut not_rejected_arts_5b: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("artifact-not-rejected", |e| {
            not_rejected_arts_5b.insert(e.children[0]);
        })
        .map_err(|e| format!("read artifact-not-rejected for phase5b: {e}"))?;
        let mut pending_verify_terms: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("implements", |e| {
            let t = e.children[0];
            let a = e.children[1];
            if valid_arts_5b.contains(&a)
                && not_stale_arts_5b.contains(&a)
                && unverified_arts_5b.contains(&a)
                && not_rejected_arts_5b.contains(&a)
            {
                pending_verify_terms.insert(t);
            }
        })
        .map_err(|e| format!("read implements for phase5b: {e}"))?;

        let final_p = last_pass + 1;
        eg.update(|mut fs| {
            assert_rel(&mut fs, "rollup-pass", final_p)?;
            assert_rel(&mut fs, "final-pass", final_p)?;
            for gv in &all_goal_eclasses {
                if !leased_goals.contains(gv) {
                    assert_rel(&mut fs, "goal-unleased", *gv)?;
                }
            }
            for hid in &all_htn_ids {
                if !self.base.closed_htns.contains(hid) {
                    assert_rel(&mut fs, "htn-open", hid.as_str())?;
                }
            }
            for tv in &leased_terms {
                assert_rel(&mut fs, "term-leased", *tv)?;
            }
            for tv in &spec_terms {
                if !composite_terms.contains(tv) {
                    assert_rel(&mut fs, "term-is-atomic", *tv)?;
                }
                if !leased_terms.contains(tv) {
                    assert_rel(&mut fs, "term-unleased", *tv)?;
                }
                if !pending_verify_terms.contains(tv) {
                    assert_rel(&mut fs, "term-no-pending-verify", *tv)?;
                }
            }
            Ok(())
        })
        .map_err(|e| format!("phase5b error: {e}"))?;

        eg.parse_and_run_program(
            None,
            "(run-schedule (saturate rollup) (saturate frontier) (saturate dc_frontier) (saturate plan_reach))",
        )
        .map_err(|e| format!("frontier/plan_reach error: {e}"))?;

        // --- Phase 5c: Loud proto-error for inactive-goal-lease & inactive-spec-submit ---
        let mut active_goals_5c: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("active", |e| {
            active_goals_5c.insert(e.children[0]);
        })
        .map_err(|e| format!("read active for phase5c: {e}"))?;

        let mut plan_goals_5c: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("plan-goal", |e| {
            plan_goals_5c.insert(e.children[0]);
        })
        .map_err(|e| format!("read plan-goal for phase5c: {e}"))?;

        eg.update(|mut fs| {
            for &g in &plan_goals_5c {
                if !active_goals_5c.contains(&g) && Some(g) != done_val && Some(g) != dead_val {
                    assert_rel(&mut fs, "inactive-goal", g)?;
                }
            }
            Ok(())
        })
        .map_err(|e| format!("assert inactive-goal error: {e}"))?;

        eg.parse_and_run_program(None, "(run-schedule (saturate inactive))")
            .map_err(|e| format!("inactive error: {e}"))?;

        let mut inactive_terms_5c: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("inactive-term", |e| {
            inactive_terms_5c.insert(e.children[0]);
        })
        .map_err(|e| format!("read inactive-term for phase5c: {e}"))?;

        let mut active_terms_5c: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("active-term", |e| {
            active_terms_5c.insert(e.children[0]);
        })
        .map_err(|e| format!("read active-term for phase5c: {e}"))?;

        let mut live_workers_5c: HashSet<String> = HashSet::new();
        eg.constructor_enodes("worker-live", |e| {
            live_workers_5c.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read worker-live for phase5c: {e}"))?;

        let mut worker_goals_5c: Vec<(String, Value)> = Vec::new();
        eg.constructor_enodes("worker-goal", |e| {
            let w = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
            worker_goals_5c.push((w, e.children[1]));
        })
        .map_err(|e| format!("read worker-goal for phase5c: {e}"))?;

        let mut implements_5c: Vec<(Value, Value)> = Vec::new();
        eg.constructor_enodes("implements", |e| {
            implements_5c.push((e.children[0], e.children[1]));
        })
        .map_err(|e| format!("read implements for phase5c: {e}"))?;

        // Plane 8: Exclusive compute-pool leasing & contention check
        let mut active_resources: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut pool_capacity: BTreeMap<String, i64> = BTreeMap::new();
        for (worker_id, pools) in &self.worker_resources {
            for (pool, &cap) in pools {
                active_resources
                    .entry(pool.clone())
                    .or_default()
                    .push(worker_id.clone());
                pool_capacity
                    .entry(pool.clone())
                    .and_modify(|c| *c = (*c).min(cap))
                    .or_insert(cap);
            }
        }

        eg.update(|mut fs| {
            for (w, g) in &worker_goals_5c {
                if Some(*g) != done_val
                    && Some(*g) != dead_val
                    && !live_workers_5c.contains(w)
                {
                    assert_rel(
                        &mut fs,
                        "proto-error",
                        (
                            "inactive-goal-lease",
                            w.as_str(),
                            "Worker leased inactive goal (gated behind unfinished Then/Explore or retired plan)",
                        ),
                    )?;
                }
            }
            for &(t, a) in &implements_5c {
                if let Some(art_id) = val_to_art_id.get(&a) {
                    if !tainted_all.contains(art_id)
                        && !stale_artifacts.contains(art_id)
                        && inactive_terms_5c.contains(&t)
                        && !active_terms_5c.contains(&t)
                    {
                        assert_rel(
                            &mut fs,
                            "proto-error",
                            (
                                "inactive-spec-submit",
                                art_id.as_str(),
                                "Artifact submitted against spec in inactive/gated goal",
                            ),
                        )?;
                    }
                }
            }
            for (pool, holders) in &active_resources {
                let cap = pool_capacity.get(pool).copied().unwrap_or(1);
                let n = holders.len() as i64;
                if cap >= 1 && n > cap {
                    let detail = format!(
                        "{n} active workers exceed pool capacity {cap} (compute/wall-clock parity violated)"
                    );
                    assert_rel(
                        &mut fs,
                        "proto-error",
                        ("resource-contention", pool.as_str(), detail.as_str()),
                    )?;
                }
            }
            Ok(())
        })
        .map_err(|e| format!("phase5c proto-error assert: {e}"))?;

        eg.parse_and_run_program(None, "(run-schedule (saturate hazards))")
            .map_err(|e| format!("hazards error: {e}"))?;

        // --- Phase 6: Direct Typed Extraction ---
        let goal_sort = eg.get_sort_by_name("Goal").ok_or("missing Goal sort")?.clone();
        let term_sort = eg.get_sort_by_name("Term").ok_or("missing Term sort")?.clone();
        let ty_sort = eg.get_sort_by_name("Ty").ok_or("missing Ty sort")?.clone();
        let hyp_sort = eg.get_sort_by_name("Hyp").ok_or("missing Hyp sort")?.clone();

        let mut watched_meta: Vec<(String, Value, i64, bool, bool, Option<(i64, f64, bool)>)> =
            Vec::new();
        for (name, term) in &self.base.watched_terms {
            let mut st: i64 = 0;
            let mut wt = false;
            let mut bad = false;
            let mut cv: Option<Value> = None;
            let mut prov_info: Option<(i64, f64, bool)> = None;
            eg.update(|mut fs| {
                let v = intern_term(&mut fs, term)?;
                cv = Some(v);
                if let Some(sv) = fs.lookup("status", v)? {
                    st = fs.value_to_base::<i64>(sv);
                }
                wt = fs.contains("well-typed", v)?;
                if let Some(bv) = fs.lookup("epistemic-bad", v)? {
                    bad = fs.value_to_base::<i64>(bv) > 0;
                }
                if let Some(kv) = fs.lookup("prov", v)? {
                    let kt = fs
                        .lookup("k-tier", kv)?
                        .map(|x| fs.value_to_base::<i64>(x))
                        .unwrap_or(0);
                    let kc = fs
                        .lookup("k-conf", kv)?
                        .map(|x| fs.value_to_base::<egglog::sort::F>(x).0.0)
                        .unwrap_or(0.0);
                    let pz = fs.contains("term-prov-zero", v)?;
                    prov_info = Some((kt, kc, pz));
                }
                Ok(())
            })
            .map_err(|e| format!("read watched {name}: {e}"))?;
            watched_meta.push((name.clone(), cv.unwrap(), st, wt, bad, prov_info));
        }

        let term_extractor = Extractor::compute_costs_from_rootsorts(
            Some(vec![term_sort.clone()]),
            &eg,
            DecomposedAwareCostModel { composite_terms },
        );
        let fmt_goal = |v: Value| -> String {
            eg.extract_value_to_string(&goal_sort, v)
                .map(|(s, _)| s)
                .unwrap_or_else(|_| format!("{v:?}"))
        };
        let fmt_term = |v: Value| -> String {
            let mut td = TermDag::default();
            term_extractor
                .extract_best(&eg, &mut td, v)
                .map(|(_, tid)| td.to_string(tid))
                .unwrap_or_else(|| format!("{v:?}"))
        };
        let fmt_ty = |v: Value| -> String {
            eg.extract_value_to_string(&ty_sort, v)
                .map(|(s, _)| s)
                .unwrap_or_else(|_| format!("{v:?}"))
        };

        let mut canon_root = root_val.ok_or("missing root_val")?;
        eg.constructor_enodes("root-goal", |e| {
            canon_root = e.children[0];
        })
        .map_err(|e| format!("read root-goal: {e}"))?;
        let root_expr = fmt_goal(canon_root);
        let root_status = match root_expr.as_str() {
            "(Done)" => RootStatus::Done,
            "(Dead)" => RootStatus::Dead,
            _ => RootStatus::Active,
        };

        let mut watched_terms = BTreeMap::new();
        let mut term_provenance = BTreeMap::new();
        for (name, cv, st, wt, bad, prov_info) in watched_meta {
            let extracted_plan = fmt_term(cv);
            let unsolved_specs = extract_unsolved_specs(&extracted_plan);
            if let Some((kt, kc, pz)) = prov_info {
                term_provenance.insert(
                    name.clone(),
                    TermProvView {
                        term: extracted_plan.clone(),
                        tier: kt,
                        confidence: kc,
                        poisoned_zero: pz,
                    },
                );
            }
            watched_terms.insert(
                name.clone(),
                WatchedTermView {
                    name,
                    status: st,
                    well_typed: wt,
                    epistemic_bad: bad,
                    extracted_plan,
                    unsolved_specs,
                },
            );
        }

        let mut artifact_statuses = BTreeMap::new();
        eg.function_entries("artifact-status", |e| {
            let name = eg.value_to_base::<egglog::sort::S>(e.inputs[0]).0;
            let st = eg.value_to_base::<i64>(e.output);
            artifact_statuses.insert(name, st);
        })
        .map_err(|e| format!("read artifact-status: {e}"))?;

        eg.constructor_enodes("ScopedHyp", |e| {
            let claim = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
            let scope = eg.value_to_base::<egglog::sort::S>(e.children[1]).0;
            hyp_val_map.insert(e.eclass, (claim, scope));
        })
        .map_err(|e| format!("read ScopedHyp: {e}"))?;

        let resolve_hyp = |hv: Value| -> (String, String) {
            hyp_val_map.get(&hv).cloned().unwrap_or_else(|| {
                let s = eg
                    .extract_value_to_string(&hyp_sort, hv)
                    .map(|(x, _)| x)
                    .unwrap_or_else(|_| format!("{hv:?}"));
                (s, String::new())
            })
        };

        let mut hyp_tiers: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        eg.function_entries("sup-tier", |e| {
            let (c, s) = resolve_hyp(e.inputs[0]);
            let key = format!("{c}@{s}");
            hyp_tiers.entry(key).or_insert((0, 0)).0 = eg.value_to_base::<i64>(e.output);
        })
        .map_err(|e| format!("read sup-tier: {e}"))?;
        eg.function_entries("ref-tier", |e| {
            let (c, s) = resolve_hyp(e.inputs[0]);
            let key = format!("{c}@{s}");
            hyp_tiers.entry(key).or_insert((0, 0)).1 = eg.value_to_base::<i64>(e.output);
        })
        .map_err(|e| format!("read ref-tier: {e}"))?;

        let mut valid_adjudications: HashMap<Value, i64> = HashMap::new();
        eg.constructor_enodes("valid-adjudicated", |e| {
            valid_adjudications.insert(e.children[0], eg.value_to_base::<i64>(e.children[1]));
        })
        .map_err(|e| format!("read valid-adjudicated: {e}"))?;

        let mut resolved_hyps: BTreeMap<String, String> = BTreeMap::new();
        eg.constructor_enodes("ResolveHyp", |e| {
            if Some(e.eclass) == done_val {
                let hv = e.children[0];
                let min_tier = eg.value_to_base::<i64>(e.children[1]);
                let (c, s) = resolve_hyp(hv);
                let key = format!("{c}@{s}");
                let (sup, ref_t) = hyp_tiers.get(&key).copied().unwrap_or((0, 0));
                let verdict = match valid_adjudications.get(&hv).copied() {
                    Some(1) => format!("SUPPORTED (tier={})", sup.max(min_tier)),
                    Some(2) => format!("REFUTED (tier={})", ref_t.max(min_tier)),
                    _ if sup >= min_tier && ref_t < min_tier => format!("SUPPORTED (tier={sup})"),
                    _ if ref_t >= min_tier && sup < min_tier => format!("REFUTED (tier={ref_t})"),
                    _ => format!("RESOLVED (tier={min_tier})"),
                };
                resolved_hyps.insert(key, verdict);
            }
        })
        .map_err(|e| format!("read ResolveHyp: {e}"))?;

        let mut selected_winners = BTreeMap::new();
        eg.constructor_enodes("selected-winner", |e| {
            let slot = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
            if let Some(art) = val_to_art_id.get(&e.children[1]) {
                selected_winners.insert(slot, art.clone());
            }
        })
        .map_err(|e| format!("read selected-winner: {e}"))?;

        let mut type_errors = Vec::new();
        eg.constructor_enodes("type-error", |e| {
            type_errors.push(format!(
                "{} : {} vs {}",
                fmt_term(e.children[0]),
                fmt_ty(e.children[1]),
                fmt_ty(e.children[2])
            ));
        })
        .map_err(|e| format!("read type-error: {e}"))?;

        let mut sig_mismatches = Vec::new();
        eg.constructor_enodes("sig-mismatch", |e| {
            sig_mismatches.push(format!(
                "{} vs {}",
                fmt_term(e.children[0]),
                fmt_term(e.children[1])
            ));
        })
        .map_err(|e| format!("read sig-mismatch: {e}"))?;

        let mut contradicted_terms = Vec::new();
        eg.constructor_enodes("contradicted", |e| {
            contradicted_terms.push(fmt_term(e.children[0]));
        })
        .map_err(|e| format!("read contradicted: {e}"))?;
        contradicted_terms.sort();
        contradicted_terms.dedup();

        let mut perf_contradicted = BTreeSet::new();
        eg.constructor_enodes("perf-contradicted", |e| {
            perf_contradicted.insert((
                eg.value_to_base::<egglog::sort::S>(e.children[0]).0,
                eg.value_to_base::<egglog::sort::S>(e.children[1]).0,
            ));
        })
        .map_err(|e| format!("read perf-contradicted: {e}"))?;

        let mut suspect_impls = BTreeSet::new();
        eg.constructor_enodes("suspect-impl", |e| {
            suspect_impls.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read suspect-impl: {e}"))?;

        let mut suspect_commutes = BTreeSet::new();
        eg.constructor_enodes("suspect-commute", |e| {
            suspect_commutes.insert((fmt_term(e.children[0]), fmt_term(e.children[1])));
        })
        .map_err(|e| format!("read suspect-commute: {e}"))?;

        let mut perf_slas_achieved = Vec::new();
        eg.constructor_enodes("perf-sla-achieved", |e| {
            perf_slas_achieved.push((
                eg.value_to_base::<egglog::sort::S>(e.children[0]).0,
                eg.value_to_base::<egglog::sort::F>(e.children[1]).0.0,
                eg.value_to_base::<egglog::sort::F>(e.children[2]).0.0,
                eg.value_to_base::<egglog::sort::S>(e.children[3]).0,
            ));
        })
        .map_err(|e| format!("read perf-sla-achieved: {e}"))?;

        let mut perf_slas_failed = Vec::new();
        eg.constructor_enodes("perf-sla-failed", |e| {
            perf_slas_failed.push((
                eg.value_to_base::<egglog::sort::S>(e.children[0]).0,
                eg.value_to_base::<egglog::sort::F>(e.children[1]).0.0,
                eg.value_to_base::<egglog::sort::F>(e.children[2]).0.0,
                eg.value_to_base::<egglog::sort::S>(e.children[3]).0,
                eg.value_to_base::<egglog::sort::F>(e.children[4]).0.0,
                eg.value_to_base::<egglog::sort::F>(e.children[5]).0.0,
            ));
        })
        .map_err(|e| format!("read perf-sla-failed: {e}"))?;

        let mut unmet_slas = Vec::new();
        for (m, t_lo, t_hi) in &self.base.slas {
            let met = perf_slas_achieved.iter().any(|(am, al, ah, _)| {
                am == m && (*al - *t_lo).abs() < 1e-12 && (*ah - *t_hi).abs() < 1e-12
            });
            if !met {
                unmet_slas.push((m.clone(), *t_lo, *t_hi));
            }
        }

        let mut frontier = UnifiedFrontier::default();
        eg.constructor_enodes("frontier-explore", |e| {
            frontier.explore.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read frontier-explore: {e}"))?;
        eg.constructor_enodes("frontier-decompose", |e| {
            frontier.decompose.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read frontier-decompose: {e}"))?;
        eg.constructor_enodes("frontier-pivot", |e| {
            frontier.pivot.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read frontier-pivot: {e}"))?;
        eg.constructor_enodes("frontier-refine", |e| {
            frontier.refine_terms.insert(fmt_term(e.children[0]));
        })
        .map_err(|e| format!("read frontier-refine: {e}"))?;
        eg.constructor_enodes("frontier-verify", |e| {
            if let Some(art) = val_to_art_id.get(&e.children[0]) {
                frontier.verify.insert((art.clone(), fmt_term(e.children[1])));
            }
        })
        .map_err(|e| format!("read frontier-verify: {e}"))?;
        eg.constructor_enodes("frontier-verify-explore", |e| {
            if let Some(art) = val_to_art_id.get(&e.children[0]) {
                let topic = eg.value_to_base::<egglog::sort::S>(e.children[1]).0;
                frontier.verify.insert((art.clone(), format!("(Explore \"{topic}\")")));
            }
        })
        .map_err(|e| format!("read frontier-verify-explore: {e}"))?;
        eg.constructor_enodes("frontier-revise", |e| {
            if let Some(art) = val_to_art_id.get(&e.children[0]) {
                let fb = eg.value_to_base::<egglog::sort::S>(e.children[2]).0;
                frontier.revise.insert((art.clone(), fmt_term(e.children[1]), fb));
            }
        })
        .map_err(|e| format!("read frontier-revise: {e}"))?;
        eg.constructor_enodes("frontier-test", |e| {
            let (c, s) = resolve_hyp(e.children[0]);
            frontier
                .test
                .insert((c, s, eg.value_to_base::<i64>(e.children[1])));
        })
        .map_err(|e| format!("read frontier-test: {e}"))?;
        eg.constructor_enodes("frontier-reconcile", |e| {
            let (c, s) = resolve_hyp(e.children[0]);
            frontier
                .reconcile
                .insert((c, s, eg.value_to_base::<i64>(e.children[1])));
        })
        .map_err(|e| format!("read frontier-reconcile: {e}"))?;
        eg.constructor_enodes("frontier-escalate", |_| {
            frontier.escalated = true;
        })
        .map_err(|e| format!("read frontier-escalate: {e}"))?;

        let mut verify_missing_checks = BTreeMap::new();
        for (art_id, target) in &frontier.verify {
            if target.starts_with("(Explore ") {
                verify_missing_checks.insert(art_id.clone(), "critic".to_string());
                continue;
            }
            let author = self.base.artifacts.get(art_id).map(|r| r.author.as_str()).unwrap_or("");
            let has_mech = self.base.checks.iter().any(|(a, k, _, h)| {
                a == art_id && matches!(k, CheckKind::Mech) && !tainted_all.contains(h)
            });
            let has_critic = self.base.checks.iter().any(|(a, k, actor, _)| {
                a == art_id && matches!(k, CheckKind::Critic) && actor != author
            });
            let need = match (has_mech, has_critic) {
                (false, false) => "mech+critic",
                (false, true) => "mech",
                (true, false) => "critic",
                (true, true) => "clean_deps",
            };
            verify_missing_checks.insert(art_id.clone(), need.to_string());
        }

        let mut live_workers = BTreeSet::new();
        eg.constructor_enodes("worker-live", |e| {
            live_workers.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read worker-live: {e}"))?;
        let mut active_leases = BTreeMap::new();
        eg.constructor_enodes("worker-goal", |e| {
            let w = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
            if live_workers.contains(&w) {
                active_leases.insert(w, fmt_goal(e.children[1]));
            }
        })
        .map_err(|e| format!("read active worker-goal: {e}"))?;
        let mut orphaned_workers = BTreeSet::new();
        for w in self.base.workers.keys() {
            if !live_workers.contains(w) {
                orphaned_workers.insert(w.clone());
            }
        }
        let mut lease_conflicts = BTreeSet::new();
        eg.constructor_enodes("lease-conflict", |e| {
            let g = fmt_goal(e.children[0]);
            let w1 = eg.value_to_base::<egglog::sort::S>(e.children[1]).0;
            let w2 = eg.value_to_base::<egglog::sort::S>(e.children[2]).0;
            let (wa, wb) = if w1 <= w2 { (w1, w2) } else { (w2, w1) };
            lease_conflicts.insert((g, wa, wb));
        })
        .map_err(|e| format!("read lease-conflict: {e}"))?;

        // --- Extract v5 Planes ---
        let mut proto_errors = BTreeSet::new();
        eg.constructor_enodes("proto-error", |e| {
            proto_errors.insert((
                eg.value_to_base::<egglog::sort::S>(e.children[0]).0,
                eg.value_to_base::<egglog::sort::S>(e.children[1]).0,
                eg.value_to_base::<egglog::sort::S>(e.children[2]).0,
            ));
        })
        .map_err(|e| format!("read proto-error: {e}"))?;

        let mut patch_conflicts = BTreeSet::new();
        eg.constructor_enodes("patch-conflict", |e| {
            if let (Some(a1), Some(a2)) =
                (val_to_art_id.get(&e.children[0]), val_to_art_id.get(&e.children[1]))
            {
                let (x, y) = if a1 <= a2 { (a1.clone(), a2.clone()) } else { (a2.clone(), a1.clone()) };
                patch_conflicts.insert((
                    x,
                    y,
                    eg.value_to_base::<egglog::sort::S>(e.children[2]).0,
                    eg.value_to_base::<egglog::sort::S>(e.children[3]).0,
                    eg.value_to_base::<i64>(e.children[4]),
                    eg.value_to_base::<i64>(e.children[5]),
                ));
            }
        })
        .map_err(|e| format!("read patch-conflict: {e}"))?;

        let mut gluing_obstructions = BTreeSet::new();
        eg.constructor_enodes("gluing-obstruction", |e| {
            if let (Some(a1), Some(a2)) =
                (val_to_art_id.get(&e.children[1]), val_to_art_id.get(&e.children[2]))
            {
                let reg = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
                let k = eg.value_to_base::<egglog::sort::S>(e.children[3]).0;
                let v1 = eg.value_to_base::<egglog::sort::S>(e.children[4]).0;
                let v2 = eg.value_to_base::<egglog::sort::S>(e.children[5]).0;
                if a1 <= a2 {
                    gluing_obstructions.insert((reg, a1.clone(), a2.clone(), k, v1, v2));
                } else {
                    gluing_obstructions.insert((reg, a2.clone(), a1.clone(), k, v2, v1));
                }
            }
        })
        .map_err(|e| format!("read gluing-obstruction: {e}"))?;

        let mut merge_ready = BTreeSet::new();
        eg.constructor_enodes("merge-ready", |e| {
            if let (Some(a1), Some(a2)) =
                (val_to_art_id.get(&e.children[0]), val_to_art_id.get(&e.children[1]))
            {
                let (x, y) = if a1 <= a2 { (a1.clone(), a2.clone()) } else { (a2.clone(), a1.clone()) };
                merge_ready.insert((x, y));
            }
        })
        .map_err(|e| format!("read merge-ready: {e}"))?;

        let mut merge_blocked = BTreeSet::new();
        eg.constructor_enodes("merge-blocked", |e| {
            if let (Some(a1), Some(a2)) =
                (val_to_art_id.get(&e.children[0]), val_to_art_id.get(&e.children[1]))
            {
                let (x, y) = if a1 <= a2 { (a1.clone(), a2.clone()) } else { (a2.clone(), a1.clone()) };
                merge_blocked.insert((x, y, eg.value_to_base::<egglog::sort::S>(e.children[2]).0));
            }
        })
        .map_err(|e| format!("read merge-blocked: {e}"))?;

        let mut sla_infeasible = BTreeSet::new();
        eg.constructor_enodes("sla-infeasible", |e| {
            sla_infeasible.insert((
                fmt_term(e.children[0]),
                eg.value_to_base::<egglog::sort::S>(e.children[1]).0,
            ));
        })
        .map_err(|e| format!("read sla-infeasible: {e}"))?;

        let mut liquid_subty_ok = BTreeSet::new();
        eg.constructor_enodes("liquid-subty-ok", |e| {
            liquid_subty_ok.insert(fmt_term(e.children[0]));
        })
        .map_err(|e| format!("read liquid-subty-ok: {e}"))?;

        let mut choice_val_to_name: HashMap<Value, String> = HashMap::new();
        eg.constructor_enodes("ChoiceId", |e| {
            choice_val_to_name.insert(
                e.eclass,
                eg.value_to_base::<egglog::sort::S>(e.children[0]).0,
            );
        })
        .map_err(|e| format!("read ChoiceId: {e}"))?;

        let mut blocked_choices = BTreeSet::new();
        eg.constructor_enodes("choice-blocked", |e| {
            if let Some(name) = choice_val_to_name.get(&e.children[0]) {
                blocked_choices.insert(name.clone());
            }
        })
        .map_err(|e| format!("read choice-blocked: {e}"))?;

        let mut atom_val_to_name: HashMap<Value, String> = HashMap::new();
        eg.constructor_enodes("Atom", |e| {
            let name = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
            atom_val_to_name
                .entry(e.eclass)
                .and_modify(|cur| {
                    if name < *cur {
                        *cur = name.clone();
                    }
                })
                .or_insert(name);
        })
        .map_err(|e| format!("read Atom: {e}"))?;

        let mut eclass_to_spec_name: HashMap<Value, String> = HashMap::new();
        eg.constructor_enodes("Spec", |e| {
            if let Some(name) = atom_val_to_name.get(&e.children[0]) {
                eclass_to_spec_name
                    .entry(e.eclass)
                    .and_modify(|cur| {
                        if name < cur {
                            *cur = name.clone();
                        }
                    })
                    .or_insert_with(|| name.clone());
            }
        })
        .map_err(|e| format!("read Spec: {e}"))?;

        let mut frontier_refine_leaves = BTreeSet::new();
        eg.constructor_enodes("frontier-refine-leaf", |e| {
            let s = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
            frontier_refine_leaves.insert(format!("spec:{s}"));
        })
        .map_err(|e| format!("read frontier-refine-leaf: {e}"))?;

        let mut frontier_integrate = BTreeSet::new();
        eg.constructor_enodes("frontier-integrate", |e| {
            if let Some(s) = eclass_to_spec_name.get(&e.children[0]) {
                frontier_integrate.insert(format!("spec:{s}"));
            } else {
                frontier_integrate.insert(fmt_term(e.children[0]));
            }
        })
        .map_err(|e| format!("read frontier-integrate: {e}"))?;

        let mut undecomposed_contenders = BTreeSet::new();
        eg.constructor_enodes("undecomposed-contender", |e| {
            let s = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
            undecomposed_contenders.insert(format!("spec:{s}"));
        })
        .map_err(|e| format!("read undecomposed-contender: {e}"))?;

        let mut session_hazards: i64 = 0;
        eg.function_entries("session-hazards", |e| {
            session_hazards |= eg.value_to_base::<i64>(e.output);
        })
        .map_err(|e| format!("read session-hazards: {e}"))?;

        let mut blocked_choice_details: BTreeMap<String, Vec<String>> = BTreeMap::new();
        if !blocked_choices.is_empty() {
            let mut implements_map: HashMap<Value, BTreeSet<String>> = HashMap::new();
            eg.constructor_enodes("implements", |e| {
                if let Some(art_id) = val_to_art_id.get(&e.children[1]) {
                    if !tainted_all.contains(art_id) && !stale_artifacts.contains(art_id) {
                        implements_map
                            .entry(e.children[0])
                            .or_default()
                            .insert(art_id.clone());
                    }
                }
            })
            .map_err(|e| format!("read implements for blocked_choice_details: {e}"))?;

            let mut meets_pred_set: HashSet<(String, Value)> = HashSet::new();
            eg.constructor_enodes("meets-pred", |e| {
                let art_name = eg.value_to_base::<egglog::sort::S>(e.children[0]).0;
                meets_pred_set.insert((art_name, e.children[1]));
            })
            .map_err(|e| format!("read meets-pred for blocked_choice_details: {e}"))?;

            let mut perf_lo_map: HashMap<(String, String), f64> = HashMap::new();
            eg.function_entries("perf-lo", |e| {
                let art = eg.value_to_base::<egglog::sort::S>(e.inputs[0]).0;
                let metric = eg.value_to_base::<egglog::sort::S>(e.inputs[1]).0;
                let val = eg.value_to_base::<egglog::sort::F>(e.output).0.0;
                perf_lo_map.insert((art, metric), val);
            })
            .map_err(|e| format!("read perf-lo for blocked_choice_details: {e}"))?;

            let mut perf_hi_map: HashMap<(String, String), f64> = HashMap::new();
            eg.function_entries("perf-hi", |e| {
                let art = eg.value_to_base::<egglog::sort::S>(e.inputs[0]).0;
                let metric = eg.value_to_base::<egglog::sort::S>(e.inputs[1]).0;
                let val = eg.value_to_base::<egglog::sort::F>(e.output).0.0;
                perf_hi_map.insert((art, metric), val);
            })
            .map_err(|e| format!("read perf-hi for blocked_choice_details: {e}"))?;

            eg.update(|mut fs| {
                let done_v = fs.add("Done", egglog::RawValues(vec![]))?;
                let dead_v = fs.add("Dead", egglog::RawValues(vec![]))?;
                for c in &blocked_choices {
                    let mut details: Vec<String> = Vec::new();
                    for (ch, aid, subgoal, _tag, support_art) in &self.base.candidates {
                        if ch != c
                            || tainted_all.contains(support_art)
                            || !art_id_to_val.contains_key(support_art)
                        {
                            continue;
                        }
                        let gv = intern_goal(&mut fs, subgoal)?;
                        if gv == done_v || gv == dead_v {
                            continue;
                        }
                        let msg = match subgoal {
                            UnifiedGoal::RequireTerm { term, pred, .. } => {
                                let tv = intern_term(&mut fs, term)?;
                                let pv = intern_pred(&mut fs, pred)?;
                                let st = fs
                                    .lookup("status", tv)?
                                    .map(|sv| fs.value_to_base::<i64>(sv))
                                    .unwrap_or(0);
                                if st < 2 {
                                    let mut visiting = HashSet::new();
                                    let mut unproven_leaves = BTreeSet::new();
                                    collect_unproven_leaf_specs(
                                        &mut fs,
                                        term,
                                        &self.decompositions,
                                        &mut visiting,
                                        &mut unproven_leaves,
                                    )?;
                                    if unproven_leaves.is_empty() {
                                        format!("{aid}: leaves unproven")
                                    } else {
                                        let shown: Vec<&str> = unproven_leaves
                                            .iter()
                                            .take(3)
                                            .map(String::as_str)
                                            .collect();
                                        let extra = unproven_leaves.len().saturating_sub(3);
                                        if extra > 0 {
                                            format!(
                                                "{aid}: leaves unproven: {} (+{extra} more)",
                                                shown.join(", ")
                                            )
                                        } else {
                                            format!("{aid}: leaves unproven: {}", shown.join(", "))
                                        }
                                    }
                                } else {
                                    let impl_arts: Vec<&String> = implements_map
                                        .get(&tv)
                                        .map(|s| s.iter().collect())
                                        .unwrap_or_default();
                                    if impl_arts.is_empty() {
                                        let short_target = eclass_to_spec_name
                                            .get(&tv)
                                            .map(|s| format!("spec:{s}"))
                                            .unwrap_or_else(|| format_term_dsl(term));
                                        format!(
                                            "{aid}: leaves proven, missing artifact with implements=\"{short_target}\""
                                        )
                                    } else {
                                        let mut verified_arts: Vec<&String> = impl_arts
                                            .iter()
                                            .copied()
                                            .filter(|a| verified_ids.contains(*a))
                                            .collect();
                                        if verified_arts.is_empty() {
                                            format!("{aid}: artifact {} needs verification", impl_arts[0])
                                        } else {
                                            verified_arts.sort_by(|a, b| {
                                                let ra = art_ranks.get(*a).copied().unwrap_or(-1);
                                                let rb = art_ranks.get(*b).copied().unwrap_or(-1);
                                                rb.cmp(&ra).then_with(|| a.cmp(b))
                                            });
                                            let art = verified_arts
                                                .iter()
                                                .copied()
                                                .find(|a| !meets_pred_set.contains(&((*a).clone(), pv)))
                                                .unwrap_or(verified_arts[0]);
                                            let mut failures = Vec::new();
                                            diagnose_pred_failures(
                                                art,
                                                pred,
                                                &perf_lo_map,
                                                &perf_hi_map,
                                                &replicate_envelopes,
                                                &self.metric_specs,
                                                &mut failures,
                                            );
                                            if failures.is_empty() {
                                                format!(
                                                    "{aid}: verified artifact {art} missing/failing SLA eval_perf"
                                                )
                                            } else {
                                                let shown: Vec<&str> = failures
                                                    .iter()
                                                    .take(2)
                                                    .map(String::as_str)
                                                    .collect();
                                                let extra = failures.len().saturating_sub(2);
                                                if extra > 0 {
                                                    format!(
                                                        "{aid}: verified artifact {art} {} (+{extra} more)",
                                                        shown.join(", ")
                                                    )
                                                } else {
                                                    format!(
                                                        "{aid}: verified artifact {art} {}",
                                                        shown.join(", ")
                                                    )
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            _ => format!("{aid}: subgoal still active"),
                        };
                        if !details.contains(&msg) {
                            details.push(msg);
                        }
                    }
                    if !details.is_empty() {
                        blocked_choice_details.insert(c.clone(), details);
                    }
                }
                Ok(())
            })
            .map_err(|e| format!("compute blocked_choice_details: {e}"))?;
        }

        let mut winning_iface_art: BTreeMap<String, (i64, String)> = BTreeMap::new();
        for ((art_id, _file), card) in &self.interfaces {
            let status = artifact_statuses.get(art_id).copied().unwrap_or(0);
            if status >= 2
                && !tainted_all.contains(art_id)
                && !stale_artifacts.contains(art_id)
                && !self.retracted_artifacts.contains_key(art_id)
            {
                let rank = art_ranks.get(art_id).copied().unwrap_or(-1);
                let replace = match winning_iface_art.get(&card.spec_name) {
                    Some((prev_rank, _)) => rank > *prev_rank,
                    None => true,
                };
                if replace {
                    winning_iface_art.insert(card.spec_name.clone(), (rank, art_id.clone()));
                }
            }
        }

        let mut proven_interfaces: BTreeMap<String, InterfaceCard> = BTreeMap::new();
        for (spec_name, (_rank, win_art_id)) in &winning_iface_art {
            let mut files: Vec<&str> = Vec::new();
            let mut exports: Vec<String> = Vec::new();
            let mut seen_exports: HashSet<&str> = HashSet::new();
            let mut sigs: Vec<&str> = Vec::new();
            let mut seen_sigs: HashSet<&str> = HashSet::new();

            for ((art_id, _file), card) in &self.interfaces {
                if art_id != win_art_id || &card.spec_name != spec_name {
                    continue;
                }
                if !files.contains(&card.file.as_str()) {
                    files.push(card.file.as_str());
                }
                for sym in &card.exports {
                    if seen_exports.insert(sym.as_str()) {
                        exports.push(sym.clone());
                    }
                }
                let sig_trimmed = card.signature.trim();
                if !sig_trimmed.is_empty() && seen_sigs.insert(sig_trimmed) {
                    sigs.push(card.signature.as_str());
                }
            }

            proven_interfaces.insert(
                spec_name.clone(),
                InterfaceCard {
                    art_id: win_art_id.clone(),
                    spec_name: spec_name.clone(),
                    file: files.join(", "),
                    exports,
                    signature: sigs.join("; "),
                },
            );
        }

        // Plane 8: Extract DS diagnostics (noise-floor & sweep points)
        let mut choice_metric: HashMap<Value, String> = HashMap::new();
        eg.constructor_enodes("OpenBestOf", |e| {
            let metric = eg.value_to_base::<egglog::sort::S>(e.children[1]).0;
            choice_metric.insert(e.children[3], metric);
        })
        .map_err(|e| format!("read OpenBestOf for ds_warnings: {e}"))?;

        let mut choice_art_scores: HashMap<Value, BTreeMap<String, f64>> = HashMap::new();
        eg.constructor_enodes("candidate-score", |e| {
            let cv = e.children[0];
            if let Some(art_id) = val_to_art_id.get(&e.children[1]) {
                let sc = eg.value_to_base::<egglog::sort::F>(e.children[2]).0.0;
                choice_art_scores
                    .entry(cv)
                    .or_default()
                    .entry(art_id.clone())
                    .and_modify(|cur| {
                        if sc > *cur {
                            *cur = sc;
                        }
                    })
                    .or_insert(sc);
            }
        })
        .map_err(|e| format!("read candidate-score for ds_warnings: {e}"))?;

        let mut ds_warnings: Vec<String> = Vec::new();
        let mut choice_warnings: BTreeMap<String, String> = BTreeMap::new();
        for (cv, art_scores) in &choice_art_scores {
            if art_scores.len() < 2 {
                continue;
            }
            let Some(choice_name) = choice_val_to_name.get(cv) else {
                continue;
            };
            let Some(metric) = choice_metric.get(cv) else {
                continue;
            };
            let Some(&(_role, nf, _min_sp)) = self.metric_specs.get(metric) else {
                continue;
            };
            if nf <= 0.0 {
                continue;
            }
            let mut scores: Vec<f64> = art_scores.values().copied().collect();
            scores.sort_by(|a, b| b.total_cmp(a));
            let gap = scores[0] - scores[1];
            if gap < nf {
                choice_warnings.insert(
                    choice_name.clone(),
                    format!(
                        "Choice '{choice_name}' margin ({gap:.4}) on '{metric}' is below noise_floor ({nf:.4})"
                    ),
                );
            }
        }
        ds_warnings.extend(choice_warnings.into_values());

        for ((art_id, metric), &(_lo, _hi, rep_count, _runs)) in &replicate_envelopes {
            if let Some(&(_role, _nf, min_sp)) = self.metric_specs.get(metric) {
                if min_sp > 0 && rep_count < min_sp {
                    ds_warnings.push(format!(
                        "Artifact '{art_id}' on '{metric}' has {rep_count} replicate(s) < min_sweep_points ({min_sp})"
                    ));
                }
            }
        }

        let metric_specs = self.metric_specs.clone();

        Ok(EggSnapshot {
            root_status,
            root_expr,
            watched_terms,
            artifact_statuses,
            tainted_all,
            tainted_facets,
            stale_artifacts,
            hyp_tiers,
            selected_winners,
            verify_missing_checks,
            type_errors,
            sig_mismatches,
            contradicted_terms,
            perf_contradicted,
            suspect_impls,
            suspect_commutes,
            perf_slas_achieved,
            perf_slas_failed,
            unmet_slas,
            frontier,
            active_leases,
            orphaned_workers,
            lease_conflicts,
            proto_errors,
            patch_conflicts,
            gluing_obstructions,
            merge_ready,
            merge_blocked,
            sla_infeasible,
            liquid_subty_ok,
            term_provenance,
            blocked_choices,
            blocked_choice_details,
            frontier_refine_leaves,
            frontier_integrate,
            undecomposed_contenders,
            proven_interfaces,
            replicate_envelopes,
            metric_specs,
            ds_warnings,
            resolved_hyps,
            active_resources,
            session_hazards,
            elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
        })
    }
}

#[cfg(test)]
mod plane7_tests {
    use super::*;
    use crate::base::UnifiedArtifact;

    fn spec(name: &str) -> TermExpr {
        TermExpr::SpecAtom(name.to_string())
    }

    fn compose(a: TermExpr, b: TermExpr) -> TermExpr {
        TermExpr::Compose(Box::new(a), Box::new(b))
    }

    fn schema(name: &str) -> TyExpr {
        TyExpr::Schema(name.to_string())
    }

    fn reg_art(
        mem: &mut EggMind,
        id: &str,
        author: &str,
        dom: Option<TyExpr>,
        cod: Option<TyExpr>,
        implements: Option<TermExpr>,
        uses: Vec<(&str, &str)>,
    ) {
        mem.apply(
            UnifiedEvent::RegisterArtifact {
                record: UnifiedArtifact {
                    id: id.to_string(),
                    author: author.to_string(),
                    content_sha: format!("sha-{id}"),
                    dom,
                    cod,
                    implements,
                    uses: uses
                        .into_iter()
                        .map(|(p, f)| (p.to_string(), f.to_string()))
                        .collect(),
                    perf_metrics: vec![],
                },
            }
            .into(),
        )
        .unwrap();
    }

    fn prove_art(mem: &mut EggMind, id: &str, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Mech,
                actor: "ci".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Critic,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    #[test]
    fn plane7_cycle_rejection_direct_and_indirect() {
        let mut mem = EggMind::new("root");
        for (n, d, c) in [
            ("a", "A", "C"),
            ("b", "A", "C"),
            ("c", "B", "C"),
            ("d", "C", "C"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        // Empty spec name rejected
        assert!(mem
            .apply(EggEvent::DecomposeSpec {
                spec_name: "  ".into(),
                body: compose(spec("a"), spec("b")),
            })
            .is_err());
        // Direct self-cycle rejected
        assert!(mem
            .apply(EggEvent::DecomposeSpec {
                spec_name: "a".into(),
                body: compose(spec("a"), spec("b")),
            })
            .is_err());
        // Valid decomposition b = compose(a, c)
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "b".into(),
            body: compose(spec("a"), spec("c")),
        })
        .unwrap();
        // Indirect cycle a = compose(b, d) rejected
        assert!(mem
            .apply(EggEvent::DecomposeSpec {
                spec_name: "a".into(),
                body: compose(spec("b"), spec("d")),
            })
            .is_err());
    }

    #[test]
    fn plane7_undefined_spec_in_decompose_rejected() {
        let mut mem = EggMind::new("root");
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "parent".into(),
                dom: schema("A"),
                cod: schema("C"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "child1".into(),
                dom: schema("A"),
                cod: schema("B"),
            }
            .into(),
        )
        .unwrap();

        // Undefined target spec
        let err_target = mem
            .apply(EggEvent::DecomposeSpec {
                spec_name: "no_such_target".into(),
                body: compose(spec("child1"), spec("child1")),
            })
            .expect_err("undefined target spec must be rejected");
        assert!(err_target.contains("undefined target spec"));

        // Undefined child spec
        let err_child = mem
            .apply(EggEvent::DecomposeSpec {
                spec_name: "parent".into(),
                body: compose(spec("child1"), spec("no_such_child")),
            })
            .expect_err("undefined child spec must be rejected");
        assert!(err_child.contains("undefined child spec"));
    }

    #[test]
    fn plane7_and_type_mismatch_emits_type_error_and_hazard_bit4() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        for (n, d, c) in [
            ("left", "A", "B"),
            ("right_bad_dom", "X", "B"),
            ("right_bad_cod", "A", "Y"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::WatchTerm {
                name: "bad_and_dom".into(),
                term: TermExpr::And(Box::new(spec("left")), Box::new(spec("right_bad_dom"))),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::WatchTerm {
                name: "bad_and_cod".into(),
                term: TermExpr::And(Box::new(spec("left")), Box::new(spec("right_bad_cod"))),
            }
            .into(),
        )
        .unwrap();

        let snap = mem.tick().unwrap();
        assert!(
            snap.type_errors.len() >= 2,
            "expected type_errors for And dom and cod mismatches, got: {:?}",
            snap.type_errors
        );
        assert_ne!(snap.session_hazards & 4, 0, "hazard bit 4 must be set");
        let (_, mask) = snap.render_compact(1500);
        assert_eq!(mask & snap.session_hazards, snap.session_hazards);
    }

    #[test]
    fn plane7_cap_branch_on_leaf_lease_no_dead_resurrection_or_contagion() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        for (n, d, c) in [
            ("pipe", "A", "C"),
            ("leaf1", "A", "B"),
            ("leaf2", "B", "C"),
            ("other_dead", "A", "B"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(compose(spec("leaf1"), spec("leaf2"))),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

        // Worker w_leaf leases RefineTerm(leaf1); worker w_other leases RefineTerm(other_dead)
        let leaf1_goal = UnifiedGoal::refine(spec("leaf1"));
        let other_goal = UnifiedGoal::refine(spec("other_dead"));
        mem.apply(
            UnifiedEvent::AssignWorker {
                worker_id: "w_leaf".into(),
                goal: leaf1_goal.clone(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AssignWorker {
                worker_id: "w_other".into(),
                goal: other_goal.clone(),
            }
            .into(),
        )
        .unwrap();
        // Cap both goals -> both merge into $DEAD
        mem.apply(UnifiedEvent::CapBranch { goal: leaf1_goal }.into())
            .unwrap();
        mem.apply(UnifiedEvent::CapBranch { goal: other_goal }.into())
            .unwrap();

        let snap = mem.tick().unwrap();
        assert!(
            !snap.active_leases.contains_key("w_leaf"),
            "capped leaf worker must NOT be resurrected as live"
        );
        assert!(
            !snap.active_leases.contains_key("w_other"),
            "other $DEAD worker must NOT be contaminated as live"
        );
        assert!(snap.orphaned_workers.contains("w_leaf"));
        assert!(snap.orphaned_workers.contains("w_other"));
    }

    #[test]
    fn plane7_render_compact_multibyte_utf8_truncation_no_panic() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "s1".into(),
                dom: schema("A"),
                cod: schema("B"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "score", "slot", "ch_utf8"),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "ch_utf8".into(),
                approach_id: "a1".into(),
                subgoal: UnifiedGoal::require(spec("s1"), "t1", Pred::Ge("score".into(), 1.0)),
                target_tag: "t1".into(),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        // Close choice while contender is active -> emits blocked choice line containing em-dash `—` (3-byte UTF-8)
        mem.apply(
            UnifiedEvent::CloseChoice {
                choice: "ch_utf8".into(),
            }
            .into(),
        )
        .unwrap();

        let snap = mem.tick().unwrap();
        let (full, _) = snap.render_compact(10_000);
        assert!(full.contains('—'), "expected em-dash in blocked choice text");
        // Sweep every possible max_chars around the em-dash and throughout the string
        for limit in 21..=full.len() {
            let (clipped, _) = snap.render_compact(limit);
            assert!(clipped.len() <= limit);
        }
    }

    #[test]
    fn plane7_sig_mismatch_rejected_without_nomerge_panic() {
        let mut mem = EggMind::new("root");
        for (n, d, c) in [
            ("pipe", "A", "C"),
            ("step1", "A", "B"),
            ("step2_wrong", "B", "D"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "pipe".into(),
            body: compose(spec("step1"), spec("step2_wrong")),
        })
        .unwrap();

        let snap = mem.tick().unwrap();
        assert!(
            !snap.sig_mismatches.is_empty(),
            "expected sig-mismatch when decomposed body cod != spec cod"
        );
        assert_ne!(snap.session_hazards & 4, 0);
        let (_, mask) = snap.render_compact(1500);
        assert_eq!(mask & snap.session_hazards, snap.session_hazards);
    }

    #[test]
    fn plane7_end_to_end_divide_and_conquer_frontier_verify_lease_integrate() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);

        // Specs: contender : Raw -> Out decomposed into step1 : Raw -> Mid ; step2 : Mid -> Out
        for (n, d, c) in [
            ("contender", "Raw", "Out"),
            ("step1", "Raw", "Mid"),
            ("step2", "Mid", "Out"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }

        // OpenBestOf with candidate RequireTerm(spec:contender, tag="c1", Ge("score", 0.9))
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "score", "best", "ch1"),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "ch1".into(),
                approach_id: "a1".into(),
                subgoal: UnifiedGoal::require(
                    spec("contender"),
                    "c1",
                    Pred::Ge("score".into(), 0.9),
                ),
                target_tag: "c1".into(),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

        // 1) Before decomposition: contender is atomic -> appears in undecomposed_contenders & frontier_refine_leaves
        let s0 = mem.tick().unwrap();
        assert!(s0.undecomposed_contenders.contains("spec:contender"));
        assert!(s0.frontier_refine_leaves.contains("spec:contender"));
        assert!(s0.frontier_integrate.is_empty());
        let (txt0, mask0) = s0.render_compact(1500);
        assert_eq!(mask0 & s0.session_hazards, s0.session_hazards);
        assert!(txt0.contains("undecomposed contenders"));

        // 2) Mid-run decompose contender = compose(step1, step2)
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "contender".into(),
            body: compose(spec("step1"), spec("step2")),
        })
        .unwrap();
        let s1 = mem.tick().unwrap();
        assert!(s1.undecomposed_contenders.is_empty());
        assert_eq!(
            s1.frontier_refine_leaves,
            BTreeSet::from(["spec:step1".to_string(), "spec:step2".to_string()])
        );
        assert!(s1.frontier_integrate.is_empty());

        // 3) Lease leaf step1 via RefineTerm(spec:step1) -> step1 leaves frontier_refine_leaves, worker is live
        mem.apply(
            UnifiedEvent::AssignWorker {
                worker_id: "w1".into(),
                goal: UnifiedGoal::refine(spec("step1")),
            }
            .into(),
        )
        .unwrap();
        let s2 = mem.tick().unwrap();
        assert_eq!(
            s2.frontier_refine_leaves,
            BTreeSet::from(["spec:step2".to_string()])
        );
        assert!(s2.active_leases.contains_key("w1"));
        assert!(!s2.orphaned_workers.contains("w1"));

        // 4) Submit unverified artifact for step1 -> v4 gap fixed: appears in frontier.verify!
        reg_art(
            &mut mem,
            "art_s1_bad",
            "w1",
            Some(schema("Raw")),
            Some(schema("Mid")),
            Some(spec("step1")),
            vec![],
        );
        let s3 = mem.tick().unwrap();
        assert!(
            s3.frontier.verify.iter().any(|(a, _)| a == "art_s1_bad"),
            "sub-term artifact must appear in frontier.verify: {:?}",
            s3.frontier.verify
        );

        // Reject art_s1_bad -> appears in frontier.revise!
        mem.apply(
            UnifiedEvent::RejectReview {
                art_id: "art_s1_bad".into(),
                target: spec("step1"),
                feedback: "edge case bug".into(),
            }
            .into(),
        )
        .unwrap();
        let s3b = mem.tick().unwrap();
        assert!(
            s3b.frontier
                .revise
                .iter()
                .any(|(a, _, fb)| a == "art_s1_bad" && fb == "edge case bug"),
            "rejected sub-term artifact must appear in frontier.revise: {:?}",
            s3b.frontier.revise
        );

        // 5) Prove step1 & step2 -> w1 becomes orphaned, leaves empty, frontier_integrate fires!
        reg_art(
            &mut mem,
            "art_s1",
            "w1",
            Some(schema("Raw")),
            Some(schema("Mid")),
            Some(spec("step1")),
            vec![],
        );
        prove_art(&mut mem, "art_s1", "harness");
        reg_art(
            &mut mem,
            "art_s2",
            "w2",
            Some(schema("Mid")),
            Some(schema("Out")),
            Some(spec("step2")),
            vec![],
        );
        prove_art(&mut mem, "art_s2", "harness");

        let s4 = mem.tick().unwrap();
        assert!(s4.orphaned_workers.contains("w1"));
        assert!(!s4.active_leases.contains_key("w1"));
        assert!(s4.frontier_refine_leaves.is_empty());
        assert!(
            !s4.frontier_integrate.is_empty(),
            "expected frontier_integrate once all leaves are Proven"
        );
        let (txt4, mask4) = s4.render_compact(1500);
        assert_eq!(mask4 & s4.session_hazards, s4.session_hazards);
        assert!(txt4.contains("- integrate :"));

        // 6) Submit integrated contender artifact + prove + eval_perf + close choice -> Root Done!
        reg_art(
            &mut mem,
            "art_integ",
            "integrator",
            Some(schema("Raw")),
            Some(schema("Out")),
            Some(spec("contender")),
            vec![("art_s1", "*"), ("art_s2", "*")],
        );
        prove_art(&mut mem, "art_integ", "harness");
        mem.apply(
            UnifiedEvent::RecordEvalPerf {
                art_id: "art_integ".into(),
                metric: "score".into(),
                lo: 0.95,
                hi: 0.96,
                actor: "bench-ind".into(),
                harness_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::CloseChoice {
                choice: "ch1".into(),
            }
            .into(),
        )
        .unwrap();

        let s5 = mem.tick().unwrap();
        assert_eq!(s5.root_status, RootStatus::Done);
        assert!(s5.frontier_integrate.is_empty());
        assert!(s5.frontier_refine_leaves.is_empty());
        assert_eq!(
            s5.selected_winners.get("best").map(String::as_str),
            Some("art_integ")
        );
    }

    #[test]
    fn v51_non_breaking_supersede_clears_frontier_verify_and_proven_leaf_clears_revise() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [
            ("pipe", "A", "C"),
            ("leaf1", "A", "B"),
            ("leaf2", "B", "C"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(spec("pipe")),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "pipe".into(),
            body: compose(spec("leaf1"), spec("leaf2")),
        })
        .unwrap();

        // 1) Register draft_old on leaf1 -> appears in frontier.verify
        reg_art(
            &mut mem,
            "draft_old",
            "w1",
            Some(schema("A")),
            Some(schema("B")),
            Some(spec("leaf1")),
            vec![],
        );
        let s0 = mem.tick().unwrap();
        assert!(s0.frontier.verify.iter().any(|(a, _)| a == "draft_old"));

        // 2) Supersede draft_old -> draft_new (non-breaking) -> draft_old vanishes immediately!
        reg_art(
            &mut mem,
            "draft_new",
            "w1",
            Some(schema("A")),
            Some(schema("B")),
            Some(spec("leaf1")),
            vec![("draft_old", "*")],
        );
        mem.apply(
            UnifiedEvent::SupersedeArtifact {
                old_art: "draft_old".into(),
                new_art: "draft_new".into(),
                breaking: false,
            }
            .into(),
        )
        .unwrap();
        let s1 = mem.tick().unwrap();
        assert!(
            !s1.frontier.verify.iter().any(|(a, _)| a == "draft_old"),
            "non-breaking superseded draft_old must NOT ghost frontier.verify: {:?}",
            s1.frontier.verify
        );
        assert!(
            s1.frontier.verify.iter().any(|(a, _)| a == "draft_new"),
            "fresh draft_new must appear in frontier.verify: {:?}",
            s1.frontier.verify
        );

        // 3) Reject draft_new, then prove a separate fresh replacement draft_v3 WITHOUT superseding:
        //    once leaf1 reaches status==2, old rejected draft_new must NOT ghost frontier.revise!
        mem.apply(
            UnifiedEvent::RejectReview {
                art_id: "draft_new".into(),
                target: spec("leaf1"),
                feedback: "missing bounds check".into(),
            }
            .into(),
        )
        .unwrap();
        let s2 = mem.tick().unwrap();
        assert!(s2.frontier.revise.iter().any(|(a, _, _)| a == "draft_new"));

        reg_art(
            &mut mem,
            "draft_v3",
            "w1",
            Some(schema("A")),
            Some(schema("B")),
            Some(spec("leaf1")),
            vec![],
        );
        prove_art(&mut mem, "draft_v3", "harness");
        let s3 = mem.tick().unwrap();
        assert!(
            s3.frontier.revise.is_empty(),
            "proven leaf must clear ghost frontier.revise entries: {:?}",
            s3.frontier.revise
        );
    }

    #[test]
    fn v51_short_spec_integrate_and_actionable_blocked_choice_diagnostics() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [
            ("choice__a", "Raw", "Out"),
            ("a_leaf1", "Raw", "Mid"),
            ("a_leaf2", "Mid", "Out"),
            ("choice__b", "Raw", "Out"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "score", "winner_slot", "bakeoff"),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "bakeoff".into(),
                approach_id: "arch_a".into(),
                subgoal: UnifiedGoal::require(
                    spec("choice__a"),
                    "tag_a",
                    Pred::Ge("score".into(), 0.9),
                ),
                target_tag: "tag_a".into(),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "bakeoff".into(),
                approach_id: "arch_b".into(),
                subgoal: UnifiedGoal::require(
                    spec("choice__b"),
                    "tag_b",
                    Pred::Ge("score".into(), 0.9),
                ),
                target_tag: "tag_b".into(),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "choice__a".into(),
            body: compose(spec("a_leaf1"), spec("a_leaf2")),
        })
        .unwrap();

        // Prove both leaves of choice__a
        reg_art(
            &mut mem,
            "art_l1",
            "w1",
            Some(schema("Raw")),
            Some(schema("Mid")),
            Some(spec("a_leaf1")),
            vec![],
        );
        prove_art(&mut mem, "art_l1", "harness");
        reg_art(
            &mut mem,
            "art_l2",
            "w2",
            Some(schema("Mid")),
            Some(schema("Out")),
            Some(spec("a_leaf2")),
            vec![],
        );
        prove_art(&mut mem, "art_l2", "harness");

        // Submit an artifact for arch_a with implements: None (common LLM mistake!) and close choice
        reg_art(
            &mut mem,
            "art_a_no_impl",
            "integrator",
            Some(schema("Raw")),
            Some(schema("Out")),
            None,
            vec![("art_l1", "*"), ("art_l2", "*")],
        );
        mem.apply(
            UnifiedEvent::CloseChoice {
                choice: "bakeoff".into(),
            }
            .into(),
        )
        .unwrap();

        let s1 = mem.tick().unwrap();
        // Short spec name in frontier_integrate!
        assert_eq!(
            s1.frontier_integrate,
            BTreeSet::from(["spec:choice__a".to_string()]),
            "decomposed named spec must surface as spec:choice__a in frontier_integrate: {:?}",
            s1.frontier_integrate
        );
        let details = s1
            .blocked_choice_details
            .get("bakeoff")
            .expect("expected blocked_choice_details for bakeoff");
        assert!(
            details
                .iter()
                .any(|d| d == "arch_a: leaves proven, missing artifact with implements=\"spec:choice__a\""),
            "expected actionable missing implements diagnostic, got: {details:?}"
        );
        assert!(
            details
                .iter()
                .any(|d| d == "arch_b: leaves unproven: choice__b"),
            "expected leaves unproven diagnostic for arch_b, got: {details:?}"
        );
        let (txt1, mask1) = s1.render_compact(2000);
        assert_eq!(mask1 & s1.session_hazards, s1.session_hazards);
        assert!(
            txt1.contains("missing artifact with implements=\"spec:choice__a\""),
            "render_compact must show actionable diagnostic:\n{txt1}"
        );
        assert!(
            txt1.contains("only cap_branch contenders you want to disqualify"),
            "render_compact must guide LLM not to blindly cap_branch:\n{txt1}"
        );
        assert!(
            !txt1.contains("revise or call cap_branch"),
            "render_compact must never emit old blind cap_branch hint:\n{txt1}"
        );

        // Now register art_a_impl with implements=spec:choice__a (unverified) -> needs verification
        reg_art(
            &mut mem,
            "art_a_impl",
            "integrator",
            Some(schema("Raw")),
            Some(schema("Out")),
            Some(spec("choice__a")),
            vec![("art_l1", "*"), ("art_l2", "*")],
        );
        let s2 = mem.tick().unwrap();
        let details2 = &s2.blocked_choice_details["bakeoff"];
        assert!(
            details2
                .iter()
                .any(|d| d == "arch_a: artifact art_a_impl needs verification"),
            "expected needs verification diagnostic, got: {details2:?}"
        );

        // Now prove art_a_impl without eval_perf -> exact missing eval_perf diagnostic
        prove_art(&mut mem, "art_a_impl", "harness");
        let s3 = mem.tick().unwrap();
        let details3 = &s3.blocked_choice_details["bakeoff"];
        assert!(
            details3
                .iter()
                .any(|d| d == "arch_a: verified artifact art_a_impl missing eval_perf: score"),
            "expected missing eval_perf diagnostic, got: {details3:?}"
        );
    }

    #[test]
    fn v51_render_compact_suppresses_composite_refine_noise_galois_sound() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [
            ("comp_spec", "Raw", "Out"),
            ("step1", "Raw", "Mid"),
            ("step2", "Mid", "Out"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "score", "best", "ch1"),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "ch1".into(),
                approach_id: "a1".into(),
                subgoal: UnifiedGoal::require(
                    spec("comp_spec"),
                    "c1",
                    Pred::Ge("score".into(), 0.9),
                ),
                target_tag: "c1".into(),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "comp_spec".into(),
            body: compose(spec("step1"), spec("step2")),
        })
        .unwrap();

        // Phase A: leaves unproven -> frontier.refine_terms kept in snapshot, raw (Compose ...) suppressed in render_compact
        let s_leaves = mem.tick().unwrap();
        assert!(
            s_leaves
                .frontier
                .refine_terms
                .iter()
                .any(|t| t.starts_with("(Compose ")),
            "snapshot frontier.refine_terms must stay backwards-compatible: {:?}",
            s_leaves.frontier.refine_terms
        );
        let (txt_leaves, mask_leaves) = s_leaves.render_compact(1500);
        assert_eq!(mask_leaves & s_leaves.session_hazards, s_leaves.session_hazards);
        assert!(txt_leaves.contains("- leaves    :"));
        assert!(
            !txt_leaves.contains("- refine    :"),
            "redundant composite - refine line must be omitted when leaves is shown:\n{txt_leaves}"
        );
        assert!(
            !txt_leaves.contains("(Compose "),
            "raw (Compose ...) must not clutter render_compact:\n{txt_leaves}"
        );

        // Phase B: leaves proven -> frontier_integrate has spec:comp_spec, raw (Compose ...) suppressed in render_compact
        reg_art(
            &mut mem,
            "s1_art",
            "w1",
            Some(schema("Raw")),
            Some(schema("Mid")),
            Some(spec("step1")),
            vec![],
        );
        prove_art(&mut mem, "s1_art", "harness");
        reg_art(
            &mut mem,
            "s2_art",
            "w2",
            Some(schema("Mid")),
            Some(schema("Out")),
            Some(spec("step2")),
            vec![],
        );
        prove_art(&mut mem, "s2_art", "harness");

        let s_integ = mem.tick().unwrap();
        assert_eq!(
            s_integ.frontier_integrate,
            BTreeSet::from(["spec:comp_spec".to_string()])
        );
        assert!(!s_integ.frontier.refine_terms.is_empty());
        let (txt_integ, mask_integ) = s_integ.render_compact(1500);
        assert_eq!(mask_integ & s_integ.session_hazards, s_integ.session_hazards);
        assert!(txt_integ.contains("- integrate : {\"spec:comp_spec\"}"));
        assert!(
            !txt_integ.contains("- refine    :"),
            "redundant composite - refine line must be omitted when integrate is shown:\n{txt_integ}"
        );
        assert!(
            !txt_integ.contains("(Compose "),
            "raw (Compose ...) must not clutter render_compact:\n{txt_integ}"
        );
    }
}

#[cfg(test)]
mod v6_tests {
    use super::*;
    use crate::base::UnifiedArtifact;

    fn spec(name: &str) -> TermExpr {
        TermExpr::SpecAtom(name.to_string())
    }

    fn schema(name: &str) -> TyExpr {
        TyExpr::Schema(name.to_string())
    }

    fn reg_art(
        mem: &mut EggMind,
        id: &str,
        author: &str,
        dom: Option<TyExpr>,
        cod: Option<TyExpr>,
        implements: Option<TermExpr>,
        uses: Vec<(&str, &str)>,
    ) {
        mem.apply(
            UnifiedEvent::RegisterArtifact {
                record: UnifiedArtifact {
                    id: id.to_string(),
                    author: author.to_string(),
                    content_sha: format!("sha-{id}"),
                    dom,
                    cod,
                    implements,
                    uses: uses
                        .into_iter()
                        .map(|(p, f)| (p.to_string(), f.to_string()))
                        .collect(),
                    perf_metrics: vec![],
                },
            }
            .into(),
        )
        .unwrap();
    }

    fn prove_art(mem: &mut EggMind, id: &str, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Mech,
                actor: "ci".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Critic,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    #[test]
    fn v6_draft_inclusive_perf_sla_failed_and_render_budget_no_starvation() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [
            ("leaf_a", "A", "B"),
            ("leaf_b", "B", "C"),
            ("leaf_c", "A", "B"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "p99_ms".into(),
                min_lo: 0.0,
                max_hi: 50.0,
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "rps".into(),
                min_lo: 100.0,
                max_hi: 10000.0,
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::and(
                    UnifiedGoal::refine(spec("leaf_a")),
                    UnifiedGoal::and(
                        UnifiedGoal::refine(spec("leaf_b")),
                        UnifiedGoal::refine(spec("leaf_c")),
                    ),
                ),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

        // Draft artifact (status=0, no mech/critic) failing both SLAs
        reg_art(
            &mut mem,
            "draft_slow",
            "builder",
            Some(schema("A")),
            Some(schema("B")),
            Some(spec("leaf_a")),
            vec![],
        );
        mem.apply(
            UnifiedEvent::RecordEvalPerf {
                art_id: "draft_slow".into(),
                metric: "p99_ms".into(),
                lo: 80.0,
                hi: 95.0,
                actor: "bench".into(),
                harness_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::RecordEvalPerf {
                art_id: "draft_slow".into(),
                metric: "rps".into(),
                lo: 40.0,
                hi: 45.0,
                actor: "bench".into(),
                harness_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();

        // Flood revise with 6 giant multiline feedbacks (>300 chars each)
        for i in 0..6 {
            let aid = format!("bad_rev_{i}");
            reg_art(
                &mut mem,
                &aid,
                "builder",
                Some(schema("A")),
                Some(schema("B")),
                Some(spec("leaf_a")),
                vec![],
            );
            let huge_fb = format!("line1\n\tline2\r\n{}", "verbose_feedback_é_".repeat(25));
            mem.apply(
                UnifiedEvent::RejectReview {
                    art_id: aid,
                    target: spec("leaf_a"),
                    feedback: huge_fb,
                }
                .into(),
            )
            .unwrap();
        }

        // Also register a proven interface on leaf_c so we verify interfaces aren't starved
        reg_art(
            &mut mem,
            "art_c",
            "builder_c",
            Some(schema("A")),
            Some(schema("B")),
            Some(spec("leaf_c")),
            vec![],
        );
        prove_art(&mut mem, "art_c", "harness");
        mem.apply(EggEvent::RegisterInterface {
            art_id: "art_c".into(),
            spec_name: "leaf_c".into(),
            file: "src/leaf_c.rs".into(),
            exports: vec!["run_c".into()],
            signature: "fn run_c(A) -> B".into(),
        })
        .unwrap();

        let snap = mem.tick().unwrap();
        assert_eq!(snap.artifact_statuses.get("draft_slow"), Some(&0));
        assert_eq!(
            snap.perf_slas_failed.len(),
            2,
            "draft artifact violating both SLAs must emit perf_slas_failed: {:?}",
            snap.perf_slas_failed
        );
        assert!(snap.perf_slas_achieved.is_empty());
        // No new hazard bit added for perf_slas_failed (only bit 1 open frontier)
        assert_eq!(snap.session_hazards, 1);

        let (txt, mask) = snap.render_compact(1500);
        assert_eq!(mask & snap.session_hazards, snap.session_hazards);
        assert!(txt.len() <= 1500);
        assert!(txt.contains("- leaves    :"), "leaves must not be starved:\n{txt}");
        assert!(txt.contains("- verify    :"), "verify must not be starved:\n{txt}");
        assert!(txt.contains("- revise    :"), "revise must still be shown:\n{txt}");
        assert!(txt.contains("## SLAs"), "SLAs must not be starved:\n{txt}");
        assert!(txt.contains("FAIL `p99_ms`"), "failed SLA must render first:\n{txt}");
        assert!(
            txt.contains("## Proven Interfaces"),
            "Proven Interfaces must not be starved:\n{txt}"
        );
        // Verify revise line is hard-capped <= 220 chars
        let revise_line = txt
            .lines()
            .find(|l| l.starts_with("- revise    :"))
            .expect("revise line present");
        assert!(
            revise_line.chars().count() <= 220,
            "revise line exceeded 220 chars ({}): {revise_line}",
            revise_line.chars().count()
        );
    }

    #[test]
    fn v6_supersede_plan_retires_old_plan_and_clears_ghost_blocked_choice() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [("old_s", "A", "B"), ("new_s", "A", "B")] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        // Validation guards
        assert!(mem
            .apply(EggEvent::SupersedePlan {
                htn_id: "".into(),
                old_plan_id: "p1".into(),
                new_plan_id: "p2".into(),
            })
            .is_err());
        assert!(mem
            .apply(EggEvent::SupersedePlan {
                htn_id: "root".into(),
                old_plan_id: "p1".into(),
                new_plan_id: "p1".into(),
            })
            .is_err());

        // Plan p1 has a closed OpenBestOf choice that is blocked
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "score", "slot1", "old_choice"),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "old_choice".into(),
                approach_id: "a1".into(),
                subgoal: UnifiedGoal::require(spec("old_s"), "t1", Pred::Ge("score".into(), 1.0)),
                target_tag: "t1".into(),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::CloseChoice {
                choice: "old_choice".into(),
            }
            .into(),
        )
        .unwrap();

        let s_before = mem.tick().unwrap();
        assert!(s_before.blocked_choices.contains("old_choice"));
        assert_ne!(s_before.session_hazards & 32, 0);

        // Supersede p1 -> p2 with a fresh plan RefineTerm(spec:new_s)
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p2".into(),
                subgoal: UnifiedGoal::refine(spec("new_s")),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(EggEvent::SupersedePlan {
            htn_id: "root".into(),
            old_plan_id: "p1".into(),
            new_plan_id: "p2".into(),
        })
        .unwrap();

        let s_after = mem.tick().unwrap();
        assert_eq!(s_after.root_status, RootStatus::Active);
        assert!(
            s_after.blocked_choices.is_empty(),
            "retired closed choice must not emit ghost choice-blocked: {:?}",
            s_after.blocked_choices
        );
        assert_eq!(s_after.session_hazards & 32, 0);
        assert!(s_after.frontier_refine_leaves.contains("spec:new_s"));
        assert!(!s_after.frontier_refine_leaves.contains("spec:old_s"));
    }

    #[test]
    fn v6_retract_artifact_clears_sig_mismatch_and_taints_dependents() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "s1".into(),
                dom: schema("A"),
                cod: schema("B"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(spec("s1")),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

        // Unknown artifact rejected
        assert!(mem
            .apply(EggEvent::RetractArtifact {
                art_id: "missing".into(),
                reason: "oops".into(),
            })
            .is_err());

        // Register bad_art with wrong codomain (triggers sig-mismatch) and a dependent
        reg_art(
            &mut mem,
            "bad_art",
            "w1",
            Some(schema("A")),
            Some(schema("WRONG")),
            Some(spec("s1")),
            vec![],
        );
        reg_art(
            &mut mem,
            "child_art",
            "w2",
            None,
            None,
            None,
            vec![("bad_art", "*")],
        );

        let s0 = mem.tick().unwrap();
        assert!(!s0.sig_mismatches.is_empty());
        assert_ne!(s0.session_hazards & 4, 0);

        // Retract bad_art -> sig_mismatches clears, and child_art is tainted!
        mem.apply(EggEvent::RetractArtifact {
            art_id: "bad_art".into(),
            reason: "wrong codomain".into(),
        })
        .unwrap();
        let s1 = mem.tick().unwrap();
        assert!(
            s1.sig_mismatches.is_empty(),
            "retracting bad_art must clear sig_mismatches: {:?}",
            s1.sig_mismatches
        );
        assert_eq!(s1.session_hazards & 4, 0);
        assert!(s1.tainted_all.contains("bad_art"));
        assert!(s1.tainted_all.contains("child_art"));
    }

    #[test]
    fn v6_tag_explore_artifact_and_loud_inactive_proto_errors() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "build_step".into(),
                dom: schema("A"),
                cod: schema("B"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::then(
                    UnifiedGoal::explore("eda_phase"),
                    UnifiedGoal::refine(spec("build_step")),
                ),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

        // Worker leases gated RefineTerm(build_step) while Explore("eda_phase") is still open
        mem.apply(
            UnifiedEvent::AssignWorker {
                worker_id: "eager_w".into(),
                goal: UnifiedGoal::refine(spec("build_step")),
            }
            .into(),
        )
        .unwrap();
        // And submits an artifact against the gated spec
        reg_art(
            &mut mem,
            "premature_art",
            "eager_w",
            Some(schema("A")),
            Some(schema("B")),
            Some(spec("build_step")),
            vec![],
        );

        let s_gated = mem.tick().unwrap();
        assert!(
            s_gated
                .proto_errors
                .iter()
                .any(|(k, t, _)| k == "inactive-goal-lease" && t == "eager_w"),
            "expected inactive-goal-lease proto-error: {:?}",
            s_gated.proto_errors
        );
        assert!(
            s_gated
                .proto_errors
                .iter()
                .any(|(k, t, _)| k == "inactive-spec-submit" && t == "premature_art"),
            "expected inactive-spec-submit proto-error: {:?}",
            s_gated.proto_errors
        );
        assert_ne!(s_gated.session_hazards & 16, 0);
        let (_, mask_g) = s_gated.render_compact(1500);
        assert_eq!(mask_g & s_gated.session_hazards, s_gated.session_hazards);

        // Tag an explore report -> surfaces in frontier.verify with [needs: critic]
        reg_art(&mut mem, "eda_rep", "researcher", None, None, None, vec![]);
        mem.apply(EggEvent::TagExploreArtifact {
            art_id: "eda_rep".into(),
            topic: "eda_phase".into(),
        })
        .unwrap();
        let s_tag = mem.tick().unwrap();
        assert!(s_tag
            .frontier
            .verify
            .contains(&("eda_rep".into(), "(Explore \"eda_phase\")".into())));
        assert_eq!(
            s_tag.verify_missing_checks.get("eda_rep").map(String::as_str),
            Some("critic")
        );

        // Independent Critic pass closes Explore -> build_step becomes active -> proto_errors clear!
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: "eda_rep".into(),
                kind: CheckKind::Critic,
                actor: "critic-ind".into(),
                harness_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        let s_open = mem.tick().unwrap();
        assert!(
            s_open.proto_errors.is_empty(),
            "once Explore closes, gated lease & submit become active and proto_errors must clear: {:?}",
            s_open.proto_errors
        );
        assert_eq!(s_open.session_hazards & 16, 0);
        assert!(s_open.active_leases.contains_key("eager_w"));
    }

    #[test]
    fn v6_proven_interface_map_filters_and_picks_highest_rank() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "auth".into(),
                dom: schema("Req"),
                cod: schema("Tok"),
            }
            .into(),
        )
        .unwrap();

        // Validation guards
        assert!(mem
            .apply(EggEvent::RegisterInterface {
                art_id: "unknown".into(),
                spec_name: "auth".into(),
                file: "src/auth.rs".into(),
                exports: vec![],
                signature: "".into(),
            })
            .is_err());

        // Draft artifact -> excluded
        reg_art(
            &mut mem,
            "auth_draft",
            "b1",
            Some(schema("Req")),
            Some(schema("Tok")),
            Some(spec("auth")),
            vec![],
        );
        mem.apply(EggEvent::RegisterInterface {
            art_id: "auth_draft".into(),
            spec_name: "auth".into(),
            file: "src/auth_draft.rs".into(),
            exports: vec!["login".into()],
            signature: "fn login()".into(),
        })
        .unwrap();
        assert!(mem.tick().unwrap().proven_interfaces.is_empty());

        // Prove auth_v1 -> appears
        reg_art(
            &mut mem,
            "auth_v1",
            "b1",
            Some(schema("Req")),
            Some(schema("Tok")),
            Some(spec("auth")),
            vec![],
        );
        prove_art(&mut mem, "auth_v1", "harness");
        mem.apply(EggEvent::RegisterInterface {
            art_id: "auth_v1".into(),
            spec_name: "auth".into(),
            file: "src/auth_v1.rs".into(),
            exports: vec!["login".into()],
            signature: "fn login(Req) -> Tok".into(),
        })
        .unwrap();
        let s1 = mem.tick().unwrap();
        assert_eq!(
            s1.proven_interfaces.get("auth").map(|c| c.art_id.as_str()),
            Some("auth_v1")
        );

        // Prove auth_v2 (higher artifact_rank) -> supersedes auth_v1 in proven_interfaces
        reg_art(
            &mut mem,
            "auth_v2",
            "b2",
            Some(schema("Req")),
            Some(schema("Tok")),
            Some(spec("auth")),
            vec![],
        );
        prove_art(&mut mem, "auth_v2", "harness");
        mem.apply(EggEvent::RegisterInterface {
            art_id: "auth_v2".into(),
            spec_name: "auth".into(),
            file: "src/auth_v2.rs".into(),
            exports: vec!["login".into(), "verify".into()],
            signature: "fn login(Req) -> Tok".into(),
        })
        .unwrap();
        let s2 = mem.tick().unwrap();
        assert_eq!(
            s2.proven_interfaces.get("auth").map(|c| c.art_id.as_str()),
            Some("auth_v2")
        );

        // Retract auth_v2 -> falls back cleanly to auth_v1!
        mem.apply(EggEvent::RetractArtifact {
            art_id: "auth_v2".into(),
            reason: "reverted".into(),
        })
        .unwrap();
        let s3 = mem.tick().unwrap();
        assert_eq!(
            s3.proven_interfaces.get("auth").map(|c| c.art_id.as_str()),
            Some("auth_v1")
        );
    }

    #[test]
    fn v6_pending_verify_leaf_excluded_from_leaves_until_rejected_or_retracted() {
        let mut mem = EggMind::new("pending_verify_test");
        for (name, dom, cod) in [
            ("pipe", TyExpr::Unit, schema("Out")),
            ("leaf_a", TyExpr::Unit, schema("Mid")),
            ("leaf_b", schema("Mid"), schema("Out")),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: name.into(),
                    dom,
                    cod,
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "pipe".into(),
            body: TermExpr::Compose(Box::new(spec("leaf_a")), Box::new(spec("leaf_b"))),
        })
        .unwrap();
        reg_art(&mut mem, "harness", "tool", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "pending_verify_test".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(spec("pipe")),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();

        // 1) Initially both leaves are open
        let s0 = mem.tick().unwrap();
        assert!(s0.frontier_refine_leaves.contains("spec:leaf_a"));
        assert!(s0.frontier_refine_leaves.contains("spec:leaf_b"));

        // 2) Builder submits Tested artifact for leaf_a and releases lease -> leaf_a is in verify, NOT leaves!
        reg_art(
            &mut mem,
            "art_a1",
            "builder1",
            Some(TyExpr::Unit),
            Some(schema("Mid")),
            Some(spec("leaf_a")),
            vec![],
        );
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: "art_a1".into(),
                kind: CheckKind::Mech,
                actor: "ci".into(),
                harness_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        let s1 = mem.tick().unwrap();
        assert!(
            !s1.frontier_refine_leaves.contains("spec:leaf_a"),
            "leaf_a with pending verify artifact must not re-enter leaves: {:?}",
            s1.frontier_refine_leaves
        );
        assert!(s1.frontier_refine_leaves.contains("spec:leaf_b"));
        assert!(s1.frontier.verify.iter().any(|(a, _)| a == "art_a1"));
        assert_ne!(s1.session_hazards & 1, 0, "open frontier bit must remain set");

        // 3) Critic rejects art_a1 -> leaf_a moves to revise AND re-enters leaves for builder dispatch!
        mem.apply(
            UnifiedEvent::RejectReview {
                art_id: "art_a1".into(),
                target: spec("leaf_a"),
                feedback: "edge case missing".into(),
            }
            .into(),
        )
        .unwrap();
        let s2 = mem.tick().unwrap();
        assert!(
            s2.frontier_refine_leaves.contains("spec:leaf_a"),
            "rejected leaf_a must re-enter leaves: {:?}",
            s2.frontier_refine_leaves
        );
        assert!(s2.frontier.revise.iter().any(|(a, _, _)| a == "art_a1"));

        // 4) Builder submits art_a2 superseding art_a1 -> leaf_a leaves `leaves` again while awaiting verify!
        reg_art(
            &mut mem,
            "art_a2",
            "builder1",
            Some(TyExpr::Unit),
            Some(schema("Mid")),
            Some(spec("leaf_a")),
            vec![("art_a1".into(), "revision".into())],
        );
        mem.apply(
            UnifiedEvent::SupersedeArtifact {
                old_art: "art_a1".into(),
                new_art: "art_a2".into(),
                breaking: false,
            }
            .into(),
        )
        .unwrap();
        let s3 = mem.tick().unwrap();
        assert!(
            !s3.frontier_refine_leaves.contains("spec:leaf_a"),
            "leaf_a with fresh art_a2 in verify must stay out of leaves: {:?}",
            s3.frontier_refine_leaves
        );
        assert!(s3.frontier.verify.iter().any(|(a, _)| a == "art_a2"));

        // 5) Retracting art_a2 -> leaf_a cleanly re-enters leaves!
        mem.apply(EggEvent::RetractArtifact {
            art_id: "art_a2".into(),
            reason: "accidental submission".into(),
        })
        .unwrap();
        let s4 = mem.tick().unwrap();
        assert!(
            s4.frontier_refine_leaves.contains("spec:leaf_a"),
            "retracted art_a2 must re-open leaf_a in leaves: {:?}",
            s4.frontier_refine_leaves
        );
    }

    #[test]
    fn v61_render_compact_surfaces_lease_conflicts_and_orphaned_workers() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [("leaf_a", "A", "B"), ("leaf_b", "B", "C")] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: schema(d),
                    cod: schema(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::and(
                    UnifiedGoal::refine(spec("leaf_a")),
                    UnifiedGoal::refine(spec("leaf_b")),
                ),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

        // Two workers lease the exact same leaf spec -> lease conflict!
        mem.apply(
            UnifiedEvent::AssignWorker {
                worker_id: "worker_a".into(),
                goal: UnifiedGoal::refine(spec("leaf_a")),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AssignWorker {
                worker_id: "worker_b".into(),
                goal: UnifiedGoal::refine(spec("leaf_a")),
            }
            .into(),
        )
        .unwrap();

        // Third worker leases leaf_b, which then becomes Proven -> orphaned worker!
        mem.apply(
            UnifiedEvent::AssignWorker {
                worker_id: "worker_done".into(),
                goal: UnifiedGoal::refine(spec("leaf_b")),
            }
            .into(),
        )
        .unwrap();
        reg_art(
            &mut mem,
            "art_b",
            "worker_done",
            Some(schema("B")),
            Some(schema("C")),
            Some(spec("leaf_b")),
            vec![],
        );
        prove_art(&mut mem, "art_b", "harness");

        let snap = mem.tick().unwrap();
        assert!(
            !snap.lease_conflicts.is_empty(),
            "expected lease_conflicts when two workers lease leaf_a"
        );
        assert!(
            snap.orphaned_workers.contains("worker_done"),
            "expected worker_done in orphaned_workers: {:?}",
            snap.orphaned_workers
        );

        let (txt, mask) = snap.render_compact(1500);
        assert!(txt.len() <= 1500, "rendered snapshot exceeded 1500 chars: {}", txt.len());
        assert_eq!(
            mask & snap.session_hazards,
            snap.session_hazards,
            "render_compact must remain Galois-sound"
        );
        assert!(
            txt.contains("## Active Frontier"),
            "Active Frontier header must be rendered:\n{txt}"
        );
        assert!(
            txt.contains("- conflicts :") && txt.contains("\"worker_a\" vs \"worker_b\" on"),
            "lease conflict must be surfaced under - conflicts:\n{txt}"
        );
        assert!(
            txt.contains("- orphans   :") && txt.contains("\"worker_done\""),
            "orphaned worker must be surfaced under - orphans:\n{txt}"
        );

        // Also prove leaf_a so no open frontier or active leases remain, only orphaned workers:
        // ## Active Frontier must still appear so orphans are never dropped!
        reg_art(
            &mut mem,
            "art_a",
            "worker_a",
            Some(schema("A")),
            Some(schema("B")),
            Some(spec("leaf_a")),
            vec![],
        );
        prove_art(&mut mem, "art_a", "harness");
        let snap_done = mem.tick().unwrap();
        assert_eq!(snap_done.root_status, RootStatus::Done);
        assert!(snap_done.active_leases.is_empty());
        assert!(snap_done.lease_conflicts.is_empty());
        assert_eq!(snap_done.orphaned_workers.len(), 3);
        let (txt_done, mask_done) = snap_done.render_compact(1500);
        assert!(txt_done.len() <= 1500);
        assert_eq!(mask_done & snap_done.session_hazards, snap_done.session_hazards);
        assert!(
            txt_done.contains("## Active Frontier") && txt_done.contains("- orphans   :"),
            "Active Frontier must still render when only orphans are present:\n{txt_done}"
        );
    }

    #[test]
    fn v61_register_interface_multi_file_preserves_all_files_and_exports() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "telemetry".into(),
                dom: schema("Raw"),
                cod: schema("Metrics"),
            }
            .into(),
        )
        .unwrap();

        reg_art(
            &mut mem,
            "art_tel",
            "builder_a",
            Some(schema("Raw")),
            Some(schema("Metrics")),
            Some(spec("telemetry")),
            vec![],
        );
        prove_art(&mut mem, "art_tel", "harness");

        // Register 3 files for the same proven art_id in unsorted order
        for (file, exports, sig) in [
            (
                "arch_a/telemetry.py",
                vec!["TelemetryEngine", "emit"],
                "class TelemetryEngine",
            ),
            (
                "arch_a/__init__.py",
                vec!["TelemetryEngine", "init_telemetry"],
                "def init_telemetry() -> TelemetryEngine",
            ),
            (
                "arch_a/collector.py",
                vec!["Collector", "scrape"],
                "def scrape() -> dict",
            ),
        ] {
            mem.apply(EggEvent::RegisterInterface {
                art_id: "art_tel".into(),
                spec_name: "telemetry".into(),
                file: file.into(),
                exports: exports.into_iter().map(String::from).collect(),
                signature: sig.into(),
            })
            .unwrap();
        }

        let snap = mem.tick().unwrap();
        let card = snap
            .proven_interfaces
            .get("telemetry")
            .expect("proven_interfaces must contain telemetry");
        assert_eq!(card.art_id, "art_tel");
        assert_eq!(
            card.file,
            "arch_a/__init__.py, arch_a/collector.py, arch_a/telemetry.py",
            "all 3 files must be preserved in deterministic sorted order"
        );
        for sym in [
            "TelemetryEngine",
            "init_telemetry",
            "Collector",
            "scrape",
            "emit",
        ] {
            assert!(
                card.exports.iter().any(|e| e == sym),
                "missing exported symbol '{sym}' in {:?}",
                card.exports
            );
        }
        assert_eq!(
            card.exports.len(),
            5,
            "exports must be deduplicated union of all 5 symbols: {:?}",
            card.exports
        );
        assert_eq!(
            card.signature,
            "def init_telemetry() -> TelemetryEngine; def scrape() -> dict; class TelemetryEngine"
        );

        let (txt, mask) = snap.render_compact(1500);
        assert!(txt.len() <= 1500);
        assert_eq!(mask & snap.session_hazards, snap.session_hazards);
        assert!(txt.contains("## Proven Interfaces"));
    }
}

#[cfg(test)]
mod v62_tests {
    use super::*;
    use crate::base::UnifiedArtifact;

    fn spec(name: &str) -> TermExpr {
        TermExpr::SpecAtom(name.to_string())
    }

    fn schema(name: &str) -> TyExpr {
        TyExpr::Schema(name.to_string())
    }

    fn reg_art(
        mem: &mut EggMind,
        id: &str,
        author: &str,
        dom: Option<TyExpr>,
        cod: Option<TyExpr>,
        implements: Option<TermExpr>,
        uses: Vec<(&str, &str)>,
    ) {
        mem.apply(
            UnifiedEvent::RegisterArtifact {
                record: UnifiedArtifact {
                    id: id.to_string(),
                    author: author.to_string(),
                    content_sha: format!("sha-{id}"),
                    dom,
                    cod,
                    implements,
                    uses: uses
                        .into_iter()
                        .map(|(p, f)| (p.to_string(), f.to_string()))
                        .collect(),
                    perf_metrics: vec![],
                },
            }
            .into(),
        )
        .unwrap();
    }

    fn prove_art(mem: &mut EggMind, id: &str, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Mech,
                actor: "ci".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Critic,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    fn record_perf(mem: &mut EggMind, art_id: &str, metric: &str, lo: f64, hi: f64, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordEvalPerf {
                art_id: art_id.to_string(),
                metric: metric.to_string(),
                lo,
                hi,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    #[test]
    fn v62_cap_branch_on_proven_refine_and_require_never_collapses_done_dead() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [
            ("cand_a", TyExpr::Unit, schema("Router")),
            ("cand_b", TyExpr::Unit, schema("Router")),
            ("final_app", TyExpr::Unit, schema("App")),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: d,
                    cod: c,
                }
                .into(),
            )
            .unwrap();
        }
        let pred = Pred::Ge("speedup".into(), 1.25);
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::then(
                    UnifiedGoal::open_best_of(Dir::Max, "speedup", "best_router", "arch"),
                    UnifiedGoal::want_dep(spec("final_app"), "best_router"),
                ),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "arch".into(),
                approach_id: "a".into(),
                subgoal: UnifiedGoal::require(spec("cand_a"), "tag_a", pred.clone()),
                target_tag: "tag_a".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "arch".into(),
                approach_id: "b".into(),
                subgoal: UnifiedGoal::require(spec("cand_b"), "tag_b", pred.clone()),
                target_tag: "tag_b".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();

        // Prove both contenders with perf metrics and close choice
        reg_art(
            &mut mem,
            "art_a",
            "builder_a",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("cand_a")),
            vec![],
        );
        prove_art(&mut mem, "art_a", "harness");
        record_perf(&mut mem, "art_a", "speedup", 1.5, 1.5, "harness");

        reg_art(
            &mut mem,
            "art_b",
            "builder_b",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("cand_b")),
            vec![],
        );
        prove_art(&mut mem, "art_b", "harness");
        record_perf(&mut mem, "art_b", "speedup", 2.0, 2.0, "harness");

        mem.apply(
            UnifiedEvent::CloseChoice {
                choice: "arch".into(),
            }
            .into(),
        )
        .unwrap();

        let s0 = mem.tick().unwrap();
        assert_eq!(s0.root_status, RootStatus::Active);
        assert_eq!(
            s0.selected_winners.get("best_router").map(String::as_str),
            Some("art_b")
        );

        // 1) CapBranch on already-proven RefineTerm(cand_b) — exact q-fleet [271] collapse trigger!
        //    Must NOT equate $DONE == $DEAD, must NOT flip root_status to Done, must NOT wipe selected_winners!
        mem.apply(
            UnifiedEvent::CapBranch {
                goal: UnifiedGoal::refine(spec("cand_b")),
            }
            .into(),
        )
        .unwrap();
        let s1 = mem.tick().expect("tick must preserve $DONE != $DEAD");
        assert_eq!(
            s1.root_status,
            RootStatus::Active,
            "capping proven RefineTerm must NOT falsely flip root_status to Done"
        );
        assert!(!s1.frontier.escalated, "frontier must NOT falsely escalate");
        assert_eq!(
            s1.selected_winners.get("best_router").map(String::as_str),
            Some("art_b"),
            "capping unrelated RefineTerm must NOT wipe selected_winners"
        );

        // 2) Now CapBranch on the actual RequireTerm contender `b` -> cleanly disqualifies `b`, `a` wins!
        mem.apply(
            UnifiedEvent::CapBranch {
                goal: UnifiedGoal::require(spec("cand_b"), "tag_b", pred),
            }
            .into(),
        )
        .unwrap();
        let s2 = mem.tick().expect("tick must preserve $DONE != $DEAD on capped RequireTerm");
        assert_eq!(s2.root_status, RootStatus::Active);
        assert!(!s2.frontier.escalated);
        assert_eq!(
            s2.selected_winners.get("best_router").map(String::as_str),
            Some("art_a"),
            "disqualifying b must select art_a as best_router"
        );

        // 3) Also cap an already-satisfied Explore and composite GOr -> still no $DONE == $DEAD!
        reg_art(&mut mem, "eda_doc", "researcher", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::RecordExploreDone {
                topic: "eda".into(),
                report_art: "eda_doc".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: "eda_doc".into(),
                kind: CheckKind::Critic,
                actor: "critic-ind".into(),
                harness_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::CapBranch {
                goal: UnifiedGoal::explore("eda"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::CapBranch {
                goal: UnifiedGoal::or(UnifiedGoal::refine(spec("cand_a")), UnifiedGoal::Done),
            }
            .into(),
        )
        .unwrap();
        let s3 = mem.tick().expect("tick must preserve $DONE != $DEAD on Explore/GOr caps");
        assert_eq!(s3.root_status, RootStatus::Active);
        assert_eq!(
            s3.selected_winners.get("best_router").map(String::as_str),
            Some("art_a")
        );
    }

    #[test]
    fn v62_metric_facet_flag_flaw_invalidates_eval_perf_and_stale_excluded_from_sla_met() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for n in ["cand_a", "cand_b"] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: TyExpr::Unit,
                    cod: schema("Router"),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "timeout_rate_pct".into(),
                min_lo: -1_000_000_000.0,
                max_hi: 0.0,
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "routing_speedup".into(),
                min_lo: 1.25,
                max_hi: 1_000_000_000.0,
            }
            .into(),
        )
        .unwrap();

        let pred = Pred::And(
            Box::new(Pred::Lt("timeout_rate_pct".into(), 0.0001)),
            Box::new(Pred::Ge("routing_speedup".into(), 1.25)),
        );
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "routing_speedup", "best", "arch"),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "arch".into(),
                approach_id: "a".into(),
                subgoal: UnifiedGoal::require(spec("cand_a"), "tag_a", pred.clone()),
                target_tag: "tag_a".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "arch".into(),
                approach_id: "b".into(),
                subgoal: UnifiedGoal::require(spec("cand_b"), "tag_b", pred.clone()),
                target_tag: "tag_b".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();

        // Register a separate stale Proven artifact (like mock_fleet_harness_r1 -> r2)
        // to verify stale artifacts are excluded from `perf_slas_achieved`.
        reg_art(&mut mem, "helper_old", "builder_h", None, None, None, vec![]);
        prove_art(&mut mem, "helper_old", "harness");
        record_perf(&mut mem, "helper_old", "timeout_rate_pct", 0.0, 0.0, "harness");
        record_perf(&mut mem, "helper_old", "routing_speedup", 1.3, 1.3, "harness");

        reg_art(
            &mut mem,
            "helper_new",
            "builder_h",
            None,
            None,
            None,
            vec![("helper_old", "*")],
        );
        mem.apply(
            UnifiedEvent::SupersedeArtifact {
                old_art: "helper_old".into(),
                new_art: "helper_new".into(),
                breaking: false,
            }
            .into(),
        )
        .unwrap();

        reg_art(
            &mut mem,
            "art_a",
            "builder_a",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("cand_a")),
            vec![],
        );
        prove_art(&mut mem, "art_a", "harness");
        record_perf(&mut mem, "art_a", "timeout_rate_pct", 0.0, 0.0, "harness");
        record_perf(&mut mem, "art_a", "routing_speedup", 2.5, 2.5, "harness");

        reg_art(
            &mut mem,
            "art_b",
            "builder_b",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("cand_b")),
            vec![],
        );
        prove_art(&mut mem, "art_b", "harness");
        record_perf(&mut mem, "art_b", "timeout_rate_pct", 0.0, 0.0, "harness");
        record_perf(&mut mem, "art_b", "routing_speedup", 1.6, 1.6, "harness");

        mem.apply(
            UnifiedEvent::CloseChoice {
                choice: "arch".into(),
            }
            .into(),
        )
        .unwrap();

        let s0 = mem.tick().unwrap();
        assert_eq!(s0.root_status, RootStatus::Done);
        assert_eq!(s0.selected_winners.get("best").map(String::as_str), Some("art_a"));
        // Stale helper_old must NOT pollute perf_slas_achieved
        assert!(
            !s0.perf_slas_achieved.iter().any(|(_, _, _, a)| a == "helper_old"),
            "stale artifact helper_old must be excluded from perf_slas_achieved: {:?}",
            s0.perf_slas_achieved
        );
        assert!(s0
            .perf_slas_achieved
            .iter()
            .any(|(m, _, _, a)| m == "timeout_rate_pct" && a == "art_a"));

        // FlagFlaw on facet="timeout_rate_pct" for art_a -> invalidates timeout_rate_pct ONLY!
        mem.apply(
            UnifiedEvent::FlagFlaw {
                art_id: "art_a".into(),
                facet: "timeout_rate_pct".into(),
                reason: "timeout timer not enforced in harness".into(),
            }
            .into(),
        )
        .unwrap();

        let s1 = mem.tick().unwrap();
        assert_eq!(
            s1.root_status,
            RootStatus::Active,
            "flagging timeout_rate_pct must reopen cand_a RequireTerm and block closed choice"
        );
        assert!(s1.blocked_choices.contains("arch"));
        assert!(s1.selected_winners.is_empty());
        assert!(
            !s1.perf_slas_achieved
                .iter()
                .any(|(m, _, _, a)| m == "timeout_rate_pct" && a == "art_a"),
            "flagged metric timeout_rate_pct must be removed from perf_slas_achieved: {:?}",
            s1.perf_slas_achieved
        );
        assert!(
            s1.perf_slas_achieved
                .iter()
                .any(|(m, _, _, a)| m == "routing_speedup" && a == "art_a"),
            "untainted metric routing_speedup must remain intact in perf_slas_achieved: {:?}",
            s1.perf_slas_achieved
        );
        assert!(
            s1.perf_slas_achieved
                .iter()
                .any(|(m, _, _, a)| m == "timeout_rate_pct" && a == "art_b"),
            "other artifact art_b must stay unaffected: {:?}",
            s1.perf_slas_achieved
        );
    }

    #[test]
    fn v62_merge_pair_filters_retracted_and_stale_artifacts() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "wt1", "b1", None, None, None, vec![]);
        reg_art(&mut mem, "wt2", "b2", None, None, None, vec![]);
        reg_art(
            &mut mem,
            "integ_v1",
            "m1",
            None,
            None,
            None,
            vec![("wt1", "*"), ("wt2", "*")],
        );

        let s0 = mem.tick().unwrap();
        assert!(
            s0.merge_ready.contains(&("wt1".into(), "wt2".into())),
            "valid fresh pair must appear in merge_ready: {:?}",
            s0.merge_ready
        );

        // Supersede wt2 -> wt3 and integ_v1 -> integ_v2 (non-breaking -> wt2 & integ_v1 become stale)
        reg_art(&mut mem, "wt3", "b2", None, None, None, vec![("wt2", "*")]);
        mem.apply(
            UnifiedEvent::SupersedeArtifact {
                old_art: "wt2".into(),
                new_art: "wt3".into(),
                breaking: false,
            }
            .into(),
        )
        .unwrap();
        reg_art(
            &mut mem,
            "integ_v2",
            "m1",
            None,
            None,
            None,
            vec![("wt1", "*"), ("wt3", "*"), ("integ_v1", "*")],
        );
        mem.apply(
            UnifiedEvent::SupersedeArtifact {
                old_art: "integ_v1".into(),
                new_art: "integ_v2".into(),
                breaking: false,
            }
            .into(),
        )
        .unwrap();

        let s1 = mem.tick().unwrap();
        assert!(
            !s1.merge_ready.contains(&("wt1".into(), "wt2".into())),
            "stale pair (wt1, wt2) must be filtered out of merge_ready: {:?}",
            s1.merge_ready
        );
        assert!(
            s1.merge_ready.contains(&("wt1".into(), "wt3".into())),
            "fresh pair (wt1, wt3) must appear in merge_ready: {:?}",
            s1.merge_ready
        );

        // Retract integ_v2 -> no valid integrating artifact left -> merge_ready empty
        mem.apply(EggEvent::RetractArtifact {
            art_id: "integ_v2".into(),
            reason: "retracted".into(),
        })
        .unwrap();
        let s2 = mem.tick().unwrap();
        assert!(
            s2.merge_ready.is_empty(),
            "retracted integrator must not produce merge_ready pairs: {:?}",
            s2.merge_ready
        );
    }

    #[test]
    fn v62_render_compact_readability_slas_merge_ok_interfaces_and_blocked_choice() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for n in ["cand_a", "cand_b"] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: TyExpr::Unit,
                    cod: schema("Router"),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "tests_passed".into(),
                min_lo: 10.0,
                max_hi: 1_000_000_000.0,
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "timeout_rate_pct".into(),
                min_lo: -1_000_000_000.0,
                max_hi: 0.0,
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "p95_overhead_ms".into(),
                min_lo: -1_000_000_000.0,
                max_hi: 25.0,
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "routing_speedup".into(),
                min_lo: 1.25,
                max_hi: 1_000_000_000.0,
            }
            .into(),
        )
        .unwrap();

        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "routing_speedup", "best", "arch"),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "arch".into(),
                approach_id: "alpha".into(),
                subgoal: UnifiedGoal::require(
                    spec("cand_a"),
                    "tag_a",
                    Pred::Ge("routing_speedup".into(), 1.25),
                ),
                target_tag: "tag_a".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "arch".into(),
                approach_id: "beta".into(),
                subgoal: UnifiedGoal::require(
                    spec("cand_b"),
                    "tag_b",
                    Pred::Ge("routing_speedup".into(), 1.25),
                ),
                target_tag: "tag_b".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::CloseChoice {
                choice: "arch".into(),
            }
            .into(),
        )
        .unwrap();

        // Create 3 clean merge pairs (>2) via 3 leaf deps used by art_a
        for dep in ["d1", "d2", "d3"] {
            reg_art(&mut mem, dep, "b", None, None, None, vec![]);
        }
        reg_art(
            &mut mem,
            "art_a",
            "builder_a",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("cand_a")),
            vec![("d1", "*"), ("d2", "*"), ("d3", "*")],
        );
        prove_art(&mut mem, "art_a", "harness");
        record_perf(&mut mem, "art_a", "tests_passed", 15.0, 15.0, "harness");
        record_perf(&mut mem, "art_a", "routing_speedup", 1.8, 1.8, "harness");
        record_perf(&mut mem, "art_a", "p95_overhead_ms", 40.0, 40.0, "harness");

        // Register multi-file interface with long paths
        for (f, exps) in [
            ("very/long/nested/directory/path/router_core.py", vec!["RouterCore", "dispatch"]),
            ("very/long/nested/directory/path/router_cli.py", vec!["main"]),
            ("very/long/nested/directory/path/router_metrics.py", vec!["collect_metrics"]),
        ] {
            mem.apply(EggEvent::RegisterInterface {
                art_id: "art_a".into(),
                spec_name: "cand_a".into(),
                file: f.into(),
                exports: exps.into_iter().map(String::from).collect(),
                signature: "def dispatch(req) -> resp".into(),
            })
            .unwrap();
        }

        let s_open = mem.tick().unwrap();
        assert_eq!(s_open.root_status, RootStatus::Active);
        let (txt, mask) = s_open.render_compact(1500);
        assert_eq!(mask & s_open.session_hazards, s_open.session_hazards);
        assert!(txt.len() <= 1500);

        // One-sided SLAs: no raw 1000000000
        assert!(!txt.contains("1000000000"), "raw 1e9 sentinel leaked:\n{txt}");
        assert!(txt.contains("(need <= 25)"), "expected one-sided FAIL bound:\n{txt}");
        assert!(txt.contains("`timeout_rate_pct` <= 0"), "expected one-sided Unmet bound:\n{txt}");
        assert!(txt.contains("`tests_passed` >= 10 by `art_a`"), "expected one-sided Met bound:\n{txt}");

        // Collapsed merge_ok when open and > 2 pairs
        assert!(
            txt.contains("- merge_ok  : 3 clean pairs"),
            "expected collapsed merge_ok:\n{txt}"
        );

        // Actionable blocked choice contender handle
        assert!(
            txt.contains("`contender:arch:beta`"),
            "expected contender handle in Blocked Closed Choices:\n{txt}"
        );

        // Proven Interfaces: [exports] BEFORE filenames and basenames for multi-file
        let iface_line = txt
            .lines()
            .find(|l| l.starts_with("- `cand_a` (art_a)"))
            .unwrap_or_else(|| panic!("expected cand_a interface line in:\n{txt}"));
        let bracket_pos = iface_line.find('[').expect("exports '[' must appear before clipping");
        let file_pos = iface_line
            .find("router_cli.py")
            .expect("multi-file paths should shorten to basenames");
        assert!(
            bracket_pos < file_pos,
            "exports must appear before filenames: {iface_line}"
        );
        assert!(!iface_line.contains("very/long/nested"), "multi-file paths must use basenames: {iface_line}");

        // Now cap beta so root becomes Done -> merge_ok must be omitted!
        mem.apply(
            UnifiedEvent::CapBranch {
                goal: UnifiedGoal::require(
                    spec("cand_b"),
                    "tag_b",
                    Pred::Ge("routing_speedup".into(), 1.25),
                ),
            }
            .into(),
        )
        .unwrap();
        let s_done = mem.tick().unwrap();
        assert_eq!(s_done.root_status, RootStatus::Done);
        assert!(!s_done.merge_ready.is_empty());
        let (txt_done, mask_done) = s_done.render_compact(1500);
        assert_eq!(mask_done & s_done.session_hazards, s_done.session_hazards);
        assert!(
            !txt_done.contains("merge_ok"),
            "merge_ok must be omitted when root_status == Done and merge_blocked is empty:\n{txt_done}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn v62_readonly_directory_load_jsonl_fallback() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!(
            "egg_mind_ro_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let log_path = dir.join("state.jsonl");
        let lock_path = dir.join("state.jsonl.lock");

        EggMind::append_jsonl(
            &log_path,
            &EggEvent::V4 {
                inner: UnifiedEvent::Init {
                    root_idea: "ro_idea".into(),
                },
            },
        )
        .unwrap();
        let _ = std::fs::remove_file(&lock_path);

        // Make directory read-only (0555) so creating `.lock` fails with PermissionDenied
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();

        let load_res = EggMind::load_jsonl(&log_path);
        let append_res = EggMind::append_jsonl(
            &log_path,
            &EggEvent::V4 {
                inner: UnifiedEvent::DefineSpec {
                    name: "s1".into(),
                    dom: TyExpr::Unit,
                    cod: TyExpr::Unit,
                },
            },
        );

        // Restore permissions before asserting so cleanup always happens
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
        let _ = std::fs::remove_dir_all(&dir);

        let mem = load_res.expect("read-only load_jsonl must fall back cleanly without .lock");
        let snap = mem.tick().expect("tick on loaded RO log");
        assert_eq!(snap.root_status, RootStatus::Active);
        assert!(
            append_res.is_err(),
            "mutating append_jsonl must still fail on read-only directory"
        );
    }
}

#[cfg(test)]
mod v63_tests {
    use super::*;
    use crate::base::UnifiedArtifact;

    fn spec(name: &str) -> TermExpr {
        TermExpr::SpecAtom(name.to_string())
    }

    fn compose(a: TermExpr, b: TermExpr) -> TermExpr {
        TermExpr::Compose(Box::new(a), Box::new(b))
    }

    fn schema(name: &str) -> TyExpr {
        TyExpr::Schema(name.to_string())
    }

    fn reg_art(
        mem: &mut EggMind,
        id: &str,
        author: &str,
        dom: Option<TyExpr>,
        cod: Option<TyExpr>,
        implements: Option<TermExpr>,
        uses: Vec<(&str, &str)>,
    ) {
        mem.apply(
            UnifiedEvent::RegisterArtifact {
                record: UnifiedArtifact {
                    id: id.to_string(),
                    author: author.to_string(),
                    content_sha: format!("sha-{id}"),
                    dom,
                    cod,
                    implements,
                    uses: uses
                        .into_iter()
                        .map(|(p, f)| (p.to_string(), f.to_string()))
                        .collect(),
                    perf_metrics: vec![],
                },
            }
            .into(),
        )
        .unwrap();
    }

    fn prove_art(mem: &mut EggMind, id: &str, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Mech,
                actor: "ci".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Critic,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    fn record_perf(mem: &mut EggMind, art_id: &str, metric: &str, lo: f64, hi: f64, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordEvalPerf {
                art_id: art_id.to_string(),
                metric: metric.to_string(),
                lo,
                hi,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    #[test]
    fn v63_pred_le_satisfies_zero_bound_and_rejects_above() {
        // Verify serde representation matches {"Le":["timeout_rate_pct",0.0]}
        let p = Pred::le("timeout_rate_pct", 0.0);
        let serialized = serde_json::to_string(&p).unwrap();
        assert_eq!(serialized, r#"{"Le":["timeout_rate_pct",0.0]}"#);
        let roundtrip: Pred = serde_json::from_str(&serialized).unwrap();
        assert_eq!(roundtrip, p);

        // Case 1: hi == 0.0 satisfies Pred::Le("timeout_rate_pct", 0.0)
        let mut mem_ok = EggMind::new("root");
        reg_art(&mut mem_ok, "harness", "qa", None, None, None, vec![]);
        mem_ok
            .apply(
                UnifiedEvent::DefineSpec {
                    name: "router_a".into(),
                    dom: TyExpr::Unit,
                    cod: schema("Router"),
                }
                .into(),
            )
            .unwrap();
        mem_ok
            .apply(
                UnifiedEvent::AddRefinement {
                    htn_id: "root".into(),
                    plan_id: "p1".into(),
                    subgoal: UnifiedGoal::open_best_of(Dir::Max, "speedup", "best", "arch"),
                    support_art: "harness".into(),
                }
                .into(),
            )
            .unwrap();
        mem_ok
            .apply(
                UnifiedEvent::AddCandidate {
                    choice: "arch".into(),
                    approach_id: "a".into(),
                    subgoal: UnifiedGoal::require(
                        spec("router_a"),
                        "tag_a",
                        Pred::and(Pred::le("timeout_rate_pct", 0.0), Pred::ge("speedup", 1.25)),
                    ),
                    target_tag: "tag_a".into(),
                    support_art: "harness".into(),
                }
                .into(),
            )
            .unwrap();
        mem_ok
            .apply(UnifiedEvent::CloseChoice { choice: "arch".into() }.into())
            .unwrap();
        reg_art(
            &mut mem_ok,
            "art_zero",
            "builder",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("router_a")),
            vec![],
        );
        prove_art(&mut mem_ok, "art_zero", "harness");
        record_perf(&mut mem_ok, "art_zero", "timeout_rate_pct", 0.0, 0.0, "harness");
        record_perf(&mut mem_ok, "art_zero", "speedup", 2.0, 2.0, "harness");

        let s_ok = mem_ok.tick().unwrap();
        assert_eq!(s_ok.root_status, RootStatus::Done);
        assert_eq!(
            s_ok.selected_winners.get("best").map(String::as_str),
            Some("art_zero")
        );
        assert_eq!(s_ok.session_hazards, 0);

        // Case 2: hi == 0.1 (> 0.0) is rejected by Pred::Le("timeout_rate_pct", 0.0)
        let mut mem_bad = EggMind::new("root");
        reg_art(&mut mem_bad, "harness", "qa", None, None, None, vec![]);
        mem_bad
            .apply(
                UnifiedEvent::DefineSpec {
                    name: "router_a".into(),
                    dom: TyExpr::Unit,
                    cod: schema("Router"),
                }
                .into(),
            )
            .unwrap();
        mem_bad
            .apply(
                UnifiedEvent::AddRefinement {
                    htn_id: "root".into(),
                    plan_id: "p1".into(),
                    subgoal: UnifiedGoal::open_best_of(Dir::Max, "speedup", "best", "arch"),
                    support_art: "harness".into(),
                }
                .into(),
            )
            .unwrap();
        mem_bad
            .apply(
                UnifiedEvent::AddCandidate {
                    choice: "arch".into(),
                    approach_id: "a".into(),
                    subgoal: UnifiedGoal::require(
                        spec("router_a"),
                        "tag_a",
                        Pred::and(Pred::le("timeout_rate_pct", 0.0), Pred::ge("speedup", 1.25)),
                    ),
                    target_tag: "tag_a".into(),
                    support_art: "harness".into(),
                }
                .into(),
            )
            .unwrap();
        mem_bad
            .apply(UnifiedEvent::CloseChoice { choice: "arch".into() }.into())
            .unwrap();
        reg_art(
            &mut mem_bad,
            "art_above",
            "builder",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("router_a")),
            vec![],
        );
        prove_art(&mut mem_bad, "art_above", "harness");
        record_perf(&mut mem_bad, "art_above", "timeout_rate_pct", 0.0, 0.1, "harness");
        record_perf(&mut mem_bad, "art_above", "speedup", 2.0, 2.0, "harness");

        let s_bad = mem_bad.tick().unwrap();
        assert_eq!(s_bad.root_status, RootStatus::Active);
        assert!(s_bad.selected_winners.is_empty());
        assert!(s_bad.blocked_choices.contains("arch"));
        let details = &s_bad.blocked_choice_details["arch"];
        assert!(
            details
                .iter()
                .any(|d| d.contains("fails Le(timeout_rate_pct, 0.0): perf=[0..0.1]")),
            "expected exact Le failure detail, got: {details:?}"
        );
    }

    #[test]
    fn v63_blocked_choice_details_shows_exact_failing_pred_and_unproven_leaves() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (n, d, c) in [
            ("cand_sidecar", TyExpr::Unit, schema("Router")),
            ("sp_telemetry", TyExpr::Unit, schema("T")),
            ("sp_scheduler", schema("T"), schema("S")),
            ("sp_gateway", schema("S"), schema("Router")),
            ("cand_native", TyExpr::Unit, schema("Router")),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: d,
                    cod: c,
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "cand_sidecar".into(),
            body: compose(
                spec("sp_telemetry"),
                compose(spec("sp_scheduler"), spec("sp_gateway")),
            ),
        })
        .unwrap();

        let pred = Pred::and(
            Pred::lt("timeout_rate_pct", 0.0),
            Pred::ge("routing_speedup", 1.25),
        );
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "routing_speedup", "best", "fleet_arch"),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "fleet_arch".into(),
                approach_id: "sidecar".into(),
                subgoal: UnifiedGoal::require(spec("cand_sidecar"), "tag_s", pred.clone()),
                target_tag: "tag_s".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "fleet_arch".into(),
                approach_id: "native".into(),
                subgoal: UnifiedGoal::require(spec("cand_native"), "tag_n", pred),
                target_tag: "tag_n".into(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(UnifiedEvent::CloseChoice { choice: "fleet_arch".into() }.into())
            .unwrap();

        // Sidecar: sp_scheduler proven, sp_telemetry only Mech-tested (status=1), sp_gateway missing
        reg_art(
            &mut mem,
            "sched_r1",
            "b1",
            Some(schema("T")),
            Some(schema("S")),
            Some(spec("sp_scheduler")),
            vec![],
        );
        prove_art(&mut mem, "sched_r1", "harness");
        reg_art(
            &mut mem,
            "telem_r1",
            "b2",
            Some(TyExpr::Unit),
            Some(schema("T")),
            Some(spec("sp_telemetry")),
            vec![],
        );
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: "telem_r1".into(),
                kind: CheckKind::Mech,
                actor: "ci".into(),
                harness_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();

        // Native: verified artifact with timeout_rate_pct=[0..0] (fails Lt 0.0) and missing routing_speedup
        reg_art(
            &mut mem,
            "native_r1",
            "b3",
            Some(TyExpr::Unit),
            Some(schema("Router")),
            Some(spec("cand_native")),
            vec![],
        );
        prove_art(&mut mem, "native_r1", "harness");
        record_perf(&mut mem, "native_r1", "timeout_rate_pct", 0.0, 0.0, "harness");

        let snap = mem.tick().unwrap();
        let details = snap
            .blocked_choice_details
            .get("fleet_arch")
            .expect("expected blocked_choice_details for fleet_arch");
        assert!(
            details
                .iter()
                .any(|d| d == "sidecar: leaves unproven: sp_gateway, sp_telemetry"),
            "expected specific unproven leaf names (excluding proven sp_scheduler), got: {details:?}"
        );
        assert!(
            details.iter().any(|d| {
                d == "native: verified artifact native_r1 fails Lt(timeout_rate_pct, 0.0): perf=[0..0], missing eval_perf: routing_speedup"
            }),
            "expected exact failing pred + missing eval_perf, got: {details:?}"
        );

        let (rendered, mask) = snap.render_compact(1500);
        assert_eq!(mask & snap.session_hazards, snap.session_hazards);
        assert!(
            rendered.contains("`contender:fleet_arch:sidecar`: leaves unproven: sp_gateway, sp_telemetry"),
            "missing contender sidecar detail in:\n{rendered}"
        );
        assert!(
            rendered.contains("`contender:fleet_arch:native`: verified artifact native_r1 fails Lt(timeout_rate_pct, 0.0): perf=[0..0], missing eval_perf: routing_speedup"),
            "missing contender native detail in:\n{rendered}"
        );
    }

    #[test]
    fn v63_append_rejects_control_chars_in_art_id() {
        let dir = std::env::temp_dir().join(format!(
            "egg_mind_v63_artid_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let log_path = dir.join("state.jsonl");

        EggMind::append_jsonl(
            &log_path,
            &EggEvent::V4 {
                inner: UnifiedEvent::Init {
                    root_idea: "validate_root".into(),
                },
            },
        )
        .unwrap();

        let bad_ids = [
            "sp_gateway_r1\n</parameter>",
            "",
            "bad id with space",
            "bad\tid",
            "bad\rid",
            "bad<tag>",
        ];
        for bad in bad_ids {
            let reg_ev = EggEvent::V4 {
                inner: UnifiedEvent::RegisterArtifact {
                    record: UnifiedArtifact {
                        id: bad.to_string(),
                        author: "builder".into(),
                        content_sha: "sha".into(),
                        dom: None,
                        cod: None,
                        implements: None,
                        uses: vec![],
                        perf_metrics: vec![],
                    },
                },
            };
            let err = EggMind::append_jsonl(&log_path, &reg_ev)
                .expect_err(&format!("expected RegisterArtifact to reject {bad:?}"));
            if !bad.is_empty() {
                assert!(
                    err.contains(&format!("{bad:?}")),
                    "error must mention offending ID {bad:?}, got: {err}"
                );
            }

            let check_ev = EggEvent::V4 {
                inner: UnifiedEvent::RecordCheckPass {
                    art_id: "valid_art".into(),
                    kind: CheckKind::Mech,
                    actor: "ci".into(),
                    harness_art: bad.to_string(),
                },
            };
            assert!(
                EggMind::append_jsonl(&log_path, &check_ev).is_err(),
                "expected RecordCheckPass to reject bad harness_art {bad:?}"
            );

            let sup_ev = EggEvent::V4 {
                inner: UnifiedEvent::SupersedeArtifact {
                    old_art: bad.to_string(),
                    new_art: "valid_art".into(),
                    breaking: false,
                },
            };
            assert!(
                EggMind::append_jsonl(&log_path, &sup_ev).is_err(),
                "expected SupersedeArtifact to reject bad old_art {bad:?}"
            );
        }

        // Historical log compatibility: a legacy line with newline/angle-bracket in art_id still loads via load_jsonl!
        {
            let mut f = OpenOptions::new().append(true).open(&log_path).unwrap();
            let legacy = serde_json::to_string(&UnifiedEvent::RecordCheckPass {
                art_id: "sp_gateway_r1\n</parameter>".into(),
                kind: CheckKind::Mech,
                actor: "ci".into(),
                harness_art: "ci_harness".into(),
            })
            .unwrap();
            writeln!(f, "{legacy}").unwrap();
        }
        let loaded = EggMind::load_jsonl(&log_path)
            .expect("load_jsonl must remain backward-compatible with legacy malformed art_id lines");
        assert_eq!(loaded.base.checks.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn v63_render_compact_groups_sla_met_and_caps_leases() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "harness", "qa", None, None, None, vec![]);
        for (m, lo, hi) in [
            ("tests_passed", 10.0, 1_000_000_000.0),
            ("timeout_rate_pct", -1_000_000_000.0, 0.0),
            ("p95_overhead_ms", -1_000_000_000.0, 25.0),
            ("routing_speedup", 1.25, 1_000_000_000.0),
        ] {
            mem.apply(
                UnifiedEvent::SetSla {
                    metric: m.into(),
                    min_lo: lo,
                    max_hi: hi,
                }
                .into(),
            )
            .unwrap();
        }

        // 3 proven artifacts each passing all 4 SLAs (12 total perf_slas_achieved rows)
        for i in 1..=3 {
            let aid = format!("proven_router_r{i}");
            let sname = format!("done_spec_{i}");
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: sname.clone(),
                    dom: TyExpr::Unit,
                    cod: schema("Router"),
                }
                .into(),
            )
            .unwrap();
            reg_art(
                &mut mem,
                &aid,
                "builder",
                Some(TyExpr::Unit),
                Some(schema("Router")),
                Some(spec(&sname)),
                vec![],
            );
            prove_art(&mut mem, &aid, "harness");
            record_perf(&mut mem, &aid, "tests_passed", 25.0, 25.0, "harness");
            record_perf(&mut mem, &aid, "timeout_rate_pct", 0.0, 0.0, "harness");
            record_perf(&mut mem, &aid, "p95_overhead_ms", 8.0, 8.0, "harness");
            record_perf(&mut mem, &aid, "routing_speedup", 2.5, 2.5, "harness");
        }
        mem.apply(EggEvent::RegisterInterface {
            art_id: "proven_router_r1".into(),
            spec_name: "done_spec_1".into(),
            file: "src/router.py".into(),
            exports: vec!["build_router".into()],
            signature: "build_router() -> Router".into(),
        })
        .unwrap();

        // 6 active leases with long compound RequireTerm goals (> 120 chars each)
        let mut active_goal: Option<UnifiedGoal> = None;
        let long_pred = Pred::and(
            Pred::and(
                Pred::le("timeout_rate_pct", 0.0),
                Pred::lt("p95_overhead_ms", 25.0),
            ),
            Pred::ge("routing_speedup", 1.25),
        );
        for i in 1..=6 {
            let sname = format!("very_long_contender_specification_name_number_{i}");
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: sname.clone(),
                    dom: TyExpr::Unit,
                    cod: schema("Router"),
                }
                .into(),
            )
            .unwrap();
            let g = UnifiedGoal::require(spec(&sname), format!("tag_{sname}"), long_pred.clone());
            mem.apply(
                UnifiedEvent::AssignWorker {
                    worker_id: format!("worker_{i}"),
                    goal: g.clone(),
                }
                .into(),
            )
            .unwrap();
            active_goal = Some(match active_goal {
                None => g,
                Some(acc) => UnifiedGoal::and(acc, g),
            });
        }
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: active_goal.unwrap(),
                support_art: "harness".into(),
            }
            .into(),
        )
        .unwrap();

        let snap = mem.tick().unwrap();
        assert_eq!(snap.active_leases.len(), 6);
        assert_eq!(snap.perf_slas_achieved.len(), 12);

        let (rendered, mask) = snap.render_compact(1500);
        assert_eq!(mask & snap.session_hazards, snap.session_hazards);
        assert!(
            rendered.len() <= 1500,
            "render_compact(1500) exceeded budget: {}",
            rendered.len()
        );

        // Leases capped at 4 + (+2 more), each truncated to <= 48 chars
        let leases_line = rendered
            .lines()
            .find(|l| l.starts_with("- leases"))
            .unwrap_or_else(|| panic!("expected - leases line in:\n{rendered}"));
        assert!(
            leases_line.contains("(+2 more)"),
            "expected 6 leases capped to 4 + (+2 more): {leases_line}"
        );
        assert!(
            !leases_line.contains("worker_5") && !leases_line.contains("worker_6"),
            "leases beyond 4 must be hidden: {leases_line}"
        );
        assert!(
            leases_line.contains('…'),
            "long lease goals must be truncated with ellipsis: {leases_line}"
        );

        // All 4 SLAs visible on grouped Met line!
        let met_line = rendered
            .lines()
            .find(|l| l.starts_with("- Met:"))
            .unwrap_or_else(|| panic!("expected - Met: line in:\n{rendered}"));
        for expected in [
            "`tests_passed` >= 10 (3)",
            "`timeout_rate_pct` <= 0 (3)",
            "`p95_overhead_ms` <= 25 (3)",
            "`routing_speedup` >= 1.25 (3)",
        ] {
            assert!(
                met_line.contains(expected),
                "expected grouped SLA {expected} in Met line:\n{met_line}"
            );
        }

        // Proven Interfaces must remain visible (not pushed past 1500 chars by leases!)
        assert!(
            rendered.contains("## Proven Interfaces") && rendered.contains("build_router"),
            "Proven Interfaces must remain visible within 1500-char budget:\n{rendered}"
        );
    }
}

#[cfg(test)]
mod v71_tests {
    use super::*;
    use crate::base::UnifiedArtifact;

    fn spec(name: &str) -> TermExpr {
        TermExpr::SpecAtom(name.to_string())
    }

    fn schema(name: &str) -> TyExpr {
        TyExpr::Schema(name.to_string())
    }

    fn reg_art(
        mem: &mut EggMind,
        id: &str,
        author: &str,
        dom: Option<TyExpr>,
        cod: Option<TyExpr>,
        implements: Option<TermExpr>,
        uses: Vec<(&str, &str)>,
    ) {
        mem.apply(
            UnifiedEvent::RegisterArtifact {
                record: UnifiedArtifact {
                    id: id.to_string(),
                    author: author.to_string(),
                    content_sha: format!("sha-{id}"),
                    dom,
                    cod,
                    implements,
                    uses: uses
                        .into_iter()
                        .map(|(p, f)| (p.to_string(), f.to_string()))
                        .collect(),
                    perf_metrics: vec![],
                },
            }
            .into(),
        )
        .unwrap();
    }

    fn prove_art(mem: &mut EggMind, id: &str, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Mech,
                actor: "ci".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.to_string(),
                kind: CheckKind::Critic,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    fn record_perf(mem: &mut EggMind, art_id: &str, metric: &str, lo: f64, hi: f64, harness: &str) {
        mem.apply(
            UnifiedEvent::RecordEvalPerf {
                art_id: art_id.to_string(),
                metric: metric.to_string(),
                lo,
                hi,
                actor: "critic-ind".to_string(),
                harness_art: harness.to_string(),
            }
            .into(),
        )
        .unwrap();
    }

    #[test]
    fn v71_retract_prior_same_spec_revision_does_not_taint_new_revision_or_dependents() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "ci_harness", "qa", None, None, None, vec![]);
        for (name, dom, cod) in [
            ("harness_spec", TyExpr::Unit, schema("EvalEnv")),
            ("child_spec", schema("EvalEnv"), schema("Out")),
            ("other_spec", TyExpr::Unit, schema("Mid")),
            ("other_child_spec", schema("Mid"), schema("Out")),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: name.into(),
                    dom,
                    cod,
                }
                .into(),
            )
            .unwrap();
        }

        // Same-spec revision WITHOUT an explicit SupersedeArtifact:
        // h_r1 -> h_r2 (both implement SpecAtom("harness_spec")), child uses h_r2.
        reg_art(
            &mut mem,
            "h_r1",
            "builder",
            Some(TyExpr::Unit),
            Some(schema("EvalEnv")),
            Some(spec("harness_spec")),
            vec![],
        );
        reg_art(
            &mut mem,
            "h_r2",
            "builder",
            Some(TyExpr::Unit),
            Some(schema("EvalEnv")),
            Some(spec("harness_spec")),
            vec![("h_r1", "*")],
        );
        prove_art(&mut mem, "h_r2", "ci_harness");

        reg_art(
            &mut mem,
            "child",
            "builder2",
            Some(schema("EvalEnv")),
            Some(schema("Out")),
            Some(spec("child_spec")),
            vec![("h_r2", "*")],
        );
        prove_art(&mut mem, "child", "ci_harness");

        // Cross-spec dependency with NO replacement: other_child uses other_r1
        reg_art(
            &mut mem,
            "other_r1",
            "builder3",
            Some(TyExpr::Unit),
            Some(schema("Mid")),
            Some(spec("other_spec")),
            vec![],
        );
        prove_art(&mut mem, "other_r1", "ci_harness");
        reg_art(
            &mut mem,
            "other_child",
            "builder4",
            Some(schema("Mid")),
            Some(schema("Out")),
            Some(spec("other_child_spec")),
            vec![("other_r1", "*")],
        );
        prove_art(&mut mem, "other_child", "ci_harness");

        // Retract h_r1: h_r1 is tainted, but h_r2 (same-spec revision) and child stay Proven & untainted!
        mem.apply(EggEvent::RetractArtifact {
            art_id: "h_r1".into(),
            reason: "obsolete r1".into(),
        })
        .unwrap();

        // Retract other_r1 (different spec from other_child, no non-breaking replacement):
        // MUST still taint other_child!
        mem.apply(EggEvent::RetractArtifact {
            art_id: "other_r1".into(),
            reason: "broken cross-spec dependency".into(),
        })
        .unwrap();

        let snap = mem.tick().unwrap();
        assert!(snap.tainted_all.contains("h_r1"));
        assert!(
            !snap.tainted_all.contains("h_r2"),
            "same-spec revision h_r2 must NOT be tainted by retracting h_r1: {:?}",
            snap.tainted_all
        );
        assert!(
            !snap.tainted_all.contains("child"),
            "downstream child of h_r2 must NOT be tainted by retracting h_r1: {:?}",
            snap.tainted_all
        );
        assert_eq!(snap.artifact_statuses.get("h_r2"), Some(&2));
        assert_eq!(snap.artifact_statuses.get("child"), Some(&2));

        // Cross-spec retract with no replacement STILL taints dependents
        assert!(snap.tainted_all.contains("other_r1"));
        assert!(
            snap.tainted_all.contains("other_child"),
            "cross-spec dependent other_child must STILL be tainted when other_r1 is retracted without replacement: {:?}",
            snap.tainted_all
        );
        assert_eq!(snap.artifact_statuses.get("other_child"), Some(&0));
    }

    #[test]
    fn v71_non_breaking_supersede_rebinds_dep_uses_against_retracted_predecessor() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "ci_harness", "qa", None, None, None, vec![]);
        for (name, dom, cod) in [
            ("dep_spec", TyExpr::Unit, schema("Mid")),
            ("child_spec", schema("Mid"), schema("Out")),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: name.into(),
                    dom,
                    cod,
                }
                .into(),
            )
            .unwrap();
        }

        reg_art(
            &mut mem,
            "a_r1",
            "b1",
            Some(TyExpr::Unit),
            Some(schema("Mid")),
            Some(spec("dep_spec")),
            vec![],
        );
        reg_art(
            &mut mem,
            "a_r2",
            "b1",
            Some(TyExpr::Unit),
            Some(schema("Mid")),
            Some(spec("dep_spec")),
            vec![("a_r1", "*")],
        );
        mem.apply(
            UnifiedEvent::SupersedeArtifact {
                old_art: "a_r1".into(),
                new_art: "a_r2".into(),
                breaking: false,
            }
            .into(),
        )
        .unwrap();
        prove_art(&mut mem, "a_r2", "ci_harness");

        // child was registered referencing a_r1 (different spec from dep_spec)
        reg_art(
            &mut mem,
            "child",
            "b2",
            Some(schema("Mid")),
            Some(schema("Out")),
            Some(spec("child_spec")),
            vec![("a_r1", "*")],
        );
        prove_art(&mut mem, "child", "ci_harness");

        // Retract a_r1 -> dep-uses rebinds to non-breaking successor a_r2, so child stays untainted & Proven!
        mem.apply(EggEvent::RetractArtifact {
            art_id: "a_r1".into(),
            reason: "retracted after non-breaking replacement".into(),
        })
        .unwrap();

        let s1 = mem.tick().unwrap();
        assert!(s1.tainted_all.contains("a_r1"));
        assert!(!s1.tainted_all.contains("a_r2"));
        assert!(
            !s1.tainted_all.contains("child"),
            "child must stay untainted via non-breaking successor a_r2: {:?}",
            s1.tainted_all
        );
        assert!(
            !s1.stale_artifacts.contains("child"),
            "child must stay non-stale when rebound to fresh a_r2: {:?}",
            s1.stale_artifacts
        );
        assert_eq!(s1.artifact_statuses.get("child"), Some(&2));

        // Now FlagFlaw on the live successor a_r2 -> MUST propagate taint to child via rebound dep-uses!
        mem.apply(
            UnifiedEvent::FlagFlaw {
                art_id: "a_r2".into(),
                facet: "*".into(),
                reason: "regression in a_r2".into(),
            }
            .into(),
        )
        .unwrap();

        let s2 = mem.tick().unwrap();
        assert!(s2.tainted_all.contains("a_r2"));
        assert!(
            s2.tainted_all.contains("child"),
            "FlagFlaw(a_r2) must taint child via rebound dep-uses: {:?}",
            s2.tainted_all
        );
        assert_eq!(s2.artifact_statuses.get("child"), Some(&0));
    }

    #[test]
    fn v71_set_sla_replaces_prior_bounds_per_metric() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "ci_harness", "qa", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "s1".into(),
                dom: TyExpr::Unit,
                cod: schema("Out"),
            }
            .into(),
        )
        .unwrap();

        mem.apply(
            UnifiedEvent::SetSla {
                metric: "runtime_s".into(),
                min_lo: 0.0,
                max_hi: 100.0,
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "tests_passed".into(),
                min_lo: 10.0,
                max_hi: 1_000_000_000.0,
            }
            .into(),
        )
        .unwrap();
        // Tighten runtime_s SLA: must update in place (preserving insertion order), never stack!
        mem.apply(
            UnifiedEvent::SetSla {
                metric: "runtime_s".into(),
                min_lo: 0.0,
                max_hi: 50.0,
            }
            .into(),
        )
        .unwrap();

        assert_eq!(
            mem.base.slas,
            vec![
                ("runtime_s".to_string(), 0.0, 50.0),
                ("tests_passed".to_string(), 10.0, 1_000_000_000.0),
            ],
            "SetSla must update existing metric bounds in place without stacking"
        );

        // Verify engine evaluates ONLY the latest bound [0, 50]: a value of 60 must fail, not also pass old [0, 100]!
        reg_art(
            &mut mem,
            "art_1",
            "builder",
            Some(TyExpr::Unit),
            Some(schema("Out")),
            Some(spec("s1")),
            vec![],
        );
        prove_art(&mut mem, "art_1", "ci_harness");
        record_perf(&mut mem, "art_1", "runtime_s", 60.0, 60.0, "ci_harness");
        record_perf(&mut mem, "art_1", "tests_passed", 20.0, 20.0, "ci_harness");

        let snap = mem.tick().unwrap();
        assert!(
            !snap
                .perf_slas_achieved
                .iter()
                .any(|(m, _, _, a)| m == "runtime_s" && a == "art_1"),
            "old runtime_s [0..100] SLA must not survive replacement: {:?}",
            snap.perf_slas_achieved
        );
        assert!(
            snap.perf_slas_failed
                .iter()
                .any(|(m, _, _, a, _, _)| m == "runtime_s" && a == "art_1"),
            "new runtime_s [0..50] SLA must flag 60.0 as failed: {:?}",
            snap.perf_slas_failed
        );
        assert_eq!(
            snap.unmet_slas,
            vec![("runtime_s".to_string(), 0.0, 50.0)],
            "unmet_slas must contain single deduplicated runtime_s [0..50]"
        );
    }

    #[test]
    fn v72_duplicate_decompose_spec_replaces_without_cycle_hang() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "ci_harness", "qa", None, None, None, vec![]);
        for name in ["mt_tensor_ops", "simple_ops", "numba_ops", "cuda_ops"] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: name.into(),
                    dom: TyExpr::Unit,
                    cod: schema("Artifact"),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(spec("mt_tensor_ops")),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        // First decomposition: And(simple_ops, numba_ops)
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "mt_tensor_ops".into(),
            body: TermExpr::And(Box::new(spec("simple_ops")), Box::new(spec("numba_ops"))),
        })
        .unwrap();
        // Second decomposition on the SAME spec containing the first body as a subterm —
        // previously created `mt_tensor_ops == And(mt_tensor_ops, cuda_ops)` and hung forever!
        mem.apply(EggEvent::DecomposeSpec {
            spec_name: "mt_tensor_ops".into(),
            body: TermExpr::And(
                Box::new(TermExpr::And(
                    Box::new(spec("simple_ops")),
                    Box::new(spec("numba_ops")),
                )),
                Box::new(spec("cuda_ops")),
            ),
        })
        .unwrap();
        assert_eq!(mem.decompositions.len(), 1, "DecomposeSpec must replace prior entry");

        // Prove all 3 leaves — previously triggered infinite e-class saturation at the 3rd leaf
        for leaf in ["simple_ops", "numba_ops", "cuda_ops"] {
            let aid = format!("{leaf}_r1");
            reg_art(
                &mut mem,
                &aid,
                "builder",
                Some(TyExpr::Unit),
                Some(schema("Artifact")),
                Some(spec(leaf)),
                vec![],
            );
            prove_art(&mut mem, &aid, "ci_harness");
        }

        let snap = mem.tick().unwrap();
        assert_eq!(
            snap.root_status,
            RootStatus::Done,
            "duplicate DecomposeSpec must terminate cleanly and reach Done, got: {:?}",
            snap.root_status
        );
        assert_eq!(
            snap.session_hazards, 0,
            "expected 0 hazards, got {:#b}",
            snap.session_hazards
        );
    }

    #[test]
    fn v72_superseding_sig_mismatch_artifact_clears_hazard() {
        let mut mem = EggMind::new("root");
        reg_art(&mut mem, "plan_art", "planner", None, None, None, vec![]);
        reg_art(&mut mem, "ci_harness", "qa", None, None, None, vec![]);
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: "vm_integration".into(),
                dom: TyExpr::Unit,
                cod: schema("Artifact"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(spec("vm_integration")),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

        // Submit r1 with mismatched signature -> triggers sig-mismatch hazard
        reg_art(
            &mut mem,
            "vm_integration_r1",
            "builder",
            Some(schema("Artifact")),
            Some(schema("VerifiedVm")),
            Some(spec("vm_integration")),
            vec![],
        );
        let s0 = mem.tick().unwrap();
        assert!(!s0.sig_mismatches.is_empty(), "active mismatched r1 must report sig-mismatch");

        // Supersede r1 with matching r2 and prove r2 -> sig-mismatch clears cleanly!
        reg_art(
            &mut mem,
            "vm_integration_r2",
            "builder",
            Some(TyExpr::Unit),
            Some(schema("Artifact")),
            Some(spec("vm_integration")),
            vec![],
        );
        mem.apply(
            UnifiedEvent::SupersedeArtifact {
                old_art: "vm_integration_r1".into(),
                new_art: "vm_integration_r2".into(),
                breaking: false,
            }
            .into(),
        )
        .unwrap();
        prove_art(&mut mem, "vm_integration_r2", "ci_harness");

        let s1 = mem.tick().unwrap();
        assert!(
            s1.sig_mismatches.is_empty(),
            "superseded r1 must not leave stale sig-mismatch: {:?}",
            s1.sig_mismatches
        );
        assert_eq!(s1.root_status, RootStatus::Done);
        assert_eq!(
            s1.session_hazards, 0,
            "expected 0 hazards after supersede, got {:#b}",
            s1.session_hazards
        );
    }
}
