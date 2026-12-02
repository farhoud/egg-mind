//! Core Egglog Algebra — Planes 1–3 (`kernel/core.egg` + Rust `egglog 3.0.0`).
//!
//! Unifies:
//!   - **Plane 1 (v2 Trust & Provenance)**: Immutable artifacts, facet-scoped taint,
//!     revision-safe `dep-uses`, independent two-tier verification (`mech` + `critic != author`)
//!     earning `artifact-status` (0=Draft, 1=Tested, 2=Proven), and independent `eval-perf`.
//!   - **Plane 2 (v3 Cognitive Refinement E-Graph)**: Functorial `:no-merge` `dom`/`cod` typing,
//!     unified `Spec`/`Impl`/`Tested`/`Proven`/`Val` e-classes, sound partial evaluation,
//!     extensional `[lo, hi]` commutation falsification, and intensional per-artifact SLA metrics.
//!   - **Plane 3 (v2 Open Coordination)**: Immutable HTN root, `Explore`, `RefineTerm`,
//!     `RequireTerm`, `WantDepTerm`, graded `Gate(ScopedHyp, k)`, lazy `Fallback`, complete `Then`,
//!     deterministic `OpenBestOf`, canonical e-class leasing, and orphan worker detection.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write as IoWrite};
use std::path::Path;
use std::time::Instant;

use egglog::prelude::{Core, FullState, Read, Write};
use egglog::{EGraph, Error as EggError, Value};
use serde::{Deserialize, Serialize};

use crate::types::{CheckKind, Dir, Hyp, Polarity, Pred, RootStatus, TermExpr, TyExpr};

const KERNEL_CORE: &str = include_str!("../kernel/core.egg");

// ============================================================================
// 1. Unified Goal AST & Event Log
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnifiedGoal {
    Done,
    Dead,
    Explore(String),
    HtnTask(String),
    RefineTerm(TermExpr),
    RequireTerm {
        term: TermExpr,
        tag: String,
        pred: Pred,
    },
    WantDepTerm {
        term: TermExpr,
        slot: String,
    },
    Gate {
        hyp: Hyp,
        min_tier: i64,
    },
    And(Box<UnifiedGoal>, Box<UnifiedGoal>),
    Or(Box<UnifiedGoal>, Box<UnifiedGoal>),
    Fallback(Box<UnifiedGoal>, Box<UnifiedGoal>),
    OpenBestOf {
        dir: Dir,
        metric: String,
        slot: String,
        choice: String,
    },
    Then(Box<UnifiedGoal>, Box<UnifiedGoal>),
}

impl UnifiedGoal {
    pub fn explore(topic: impl Into<String>) -> Self {
        Self::Explore(topic.into())
    }
    pub fn htn(id: impl Into<String>) -> Self {
        Self::HtnTask(id.into())
    }
    pub fn refine(term: TermExpr) -> Self {
        Self::RefineTerm(term)
    }
    pub fn require(term: TermExpr, tag: impl Into<String>, pred: Pred) -> Self {
        Self::RequireTerm {
            term,
            tag: tag.into(),
            pred,
        }
    }
    pub fn want_dep(term: TermExpr, slot: impl Into<String>) -> Self {
        Self::WantDepTerm {
            term,
            slot: slot.into(),
        }
    }
    pub fn gate(hyp: Hyp, min_tier: i64) -> Self {
        Self::Gate { hyp, min_tier }
    }
    pub fn and(a: Self, b: Self) -> Self {
        Self::And(Box::new(a), Box::new(b))
    }
    pub fn or(a: Self, b: Self) -> Self {
        Self::Or(Box::new(a), Box::new(b))
    }
    pub fn fallback(a: Self, b: Self) -> Self {
        Self::Fallback(Box::new(a), Box::new(b))
    }
    pub fn open_best_of(
        dir: Dir,
        metric: impl Into<String>,
        slot: impl Into<String>,
        choice: impl Into<String>,
    ) -> Self {
        Self::OpenBestOf {
            dir,
            metric: metric.into(),
            slot: slot.into(),
            choice: choice.into(),
        }
    }
    pub fn then(a: Self, b: Self) -> Self {
        Self::Then(Box::new(a), Box::new(b))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedArtifact {
    pub id: String,
    pub author: String,
    pub content_sha: String,
    pub dom: Option<TyExpr>,
    pub cod: Option<TyExpr>,
    pub implements: Option<TermExpr>,
    #[serde(default)]
    pub uses: Vec<(String, String)>, // (parent_art_id, facet)
    #[serde(default)]
    pub perf_metrics: Vec<(String, f64, f64)>, // (metric, lo, hi)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event")]
pub enum UnifiedEvent {
    Init { root_idea: String },
    DefineSpec { name: String, dom: TyExpr, cod: TyExpr },
    DefineVal { name: String, ty: TyExpr },
    WatchTerm { name: String, term: TermExpr },
    SetSla { metric: String, min_lo: f64, max_hi: f64 },
    RegisterArtifact { record: UnifiedArtifact },
    RecordCheckPass {
        art_id: String,
        kind: CheckKind,
        actor: String,
        harness_art: String,
    },
    RecordEvalPerf {
        art_id: String,
        metric: String,
        lo: f64,
        hi: f64,
        actor: String,
        harness_art: String,
    },
    RejectReview {
        art_id: String,
        target: TermExpr,
        feedback: String,
    },
    RecordExploreDone { topic: String, report_art: String },
    ObserveExtInterval {
        term: TermExpr,
        metric: String,
        lo: f64,
        hi: f64,
    },
    ObserveEval {
        art_id: String,
        input_val: String,
        output_val: String,
    },
    AssumeCommute { a: TermExpr, b: TermExpr },
    DropCommute { a: TermExpr, b: TermExpr },
    RecordEvidence {
        ev_id: String,
        hyp: Hyp,
        polarity: Polarity,
        tier: i64,
        art_id: String,
        facet: String,
    },
    RecordAdjudication {
        hyp: Hyp,
        outcome: Polarity,
        meta_art: String,
    },
    FlagFlaw {
        art_id: String,
        facet: String,
        reason: String,
    },
    SupersedeArtifact {
        old_art: String,
        new_art: String,
        breaking: bool,
    },
    AddRefinement {
        htn_id: String,
        plan_id: String,
        subgoal: UnifiedGoal,
        support_art: String,
    },
    AddCandidate {
        choice: String,
        approach_id: String,
        subgoal: UnifiedGoal,
        target_tag: String,
        support_art: String,
    },
    CloseHtn { htn_id: String },
    CloseChoice { choice: String },
    CapBranch { goal: UnifiedGoal },
    UncapBranch { goal: UnifiedGoal },
    AssignWorker { worker_id: String, goal: UnifiedGoal },
    ReleaseWorker { worker_id: String },
}

// ============================================================================
// 2. Unified Snapshot
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct WatchedTermView {
    pub name: String,
    pub status: i64, // 0=Unknown, 1=Tested, 2=Proven
    pub well_typed: bool,
    pub epistemic_bad: bool,
    pub extracted_plan: String,
    pub unsolved_specs: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UnifiedFrontier {
    pub explore: BTreeSet<String>,
    pub decompose: BTreeSet<String>,
    pub pivot: BTreeSet<String>,
    pub refine_terms: BTreeSet<String>, // extracted hybrid plans of active unresolved Terms
    pub verify: BTreeSet<(String, String)>, // (art_id, term_expr)
    pub revise: BTreeSet<(String, String, String)>, // (art_id, term_expr, feedback)
    pub test: BTreeSet<(String, String, i64)>, // (claim, scope, min_tier)
    pub reconcile: BTreeSet<(String, String, i64)>,
    pub escalated: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnifiedSnapshot {
    pub root_status: RootStatus,
    pub root_expr: String,
    pub watched_terms: BTreeMap<String, WatchedTermView>,
    pub artifact_statuses: BTreeMap<String, i64>,
    pub tainted_all: BTreeSet<String>,
    pub tainted_facets: BTreeSet<(String, String)>,
    pub stale_artifacts: BTreeSet<String>,
    pub hyp_tiers: BTreeMap<String, (i64, i64)>, // "claim@scope" -> (sup_tier, ref_tier)
    pub selected_winners: BTreeMap<String, String>, // slot -> win_art_id
    pub verify_missing_checks: BTreeMap<String, String>, // art_id -> "mech" | "critic" | "mech+critic"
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
    pub elapsed_ms: f64,
}

fn goal_mentions_choice(goal: &UnifiedGoal, target: &str) -> bool {
    match goal {
        UnifiedGoal::OpenBestOf { choice, .. } => choice == target,
        UnifiedGoal::And(a, b)
        | UnifiedGoal::Or(a, b)
        | UnifiedGoal::Fallback(a, b)
        | UnifiedGoal::Then(a, b) => {
            goal_mentions_choice(a, target) || goal_mentions_choice(b, target)
        }
        _ => false,
    }
}

fn goal_mentions_htn(goal: &UnifiedGoal, target: &str) -> bool {
    match goal {
        UnifiedGoal::HtnTask(hid) => hid == target,
        UnifiedGoal::And(a, b)
        | UnifiedGoal::Or(a, b)
        | UnifiedGoal::Fallback(a, b)
        | UnifiedGoal::Then(a, b) => goal_mentions_htn(a, target) || goal_mentions_htn(b, target),
        _ => false,
    }
}

// ============================================================================
// 3. Direct Typed Egglog 3.0.0 Interning Helpers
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

// ============================================================================
// 4. UnifiedMemory Engine
// ============================================================================

pub struct UnifiedMemory {
    pub root_idea: String,
    pub atom_sigs: BTreeMap<String, (TyExpr, TyExpr)>,
    pub val_types: BTreeMap<String, TyExpr>,
    pub watched_terms: BTreeMap<String, TermExpr>,
    pub slas: Vec<(String, f64, f64)>,
    pub artifacts: BTreeMap<String, UnifiedArtifact>,
    checks: Vec<(String, CheckKind, String, String)>,
    eval_perfs: Vec<(String, String, f64, f64, String, String)>,
    rejections: Vec<(String, TermExpr, String)>,
    explores_done: Vec<(String, String)>,
    ext_intervals: Vec<(TermExpr, String, f64, f64)>,
    eval_obs: Vec<(String, String, String)>,
    active_commutes: BTreeSet<(TermExpr, TermExpr)>,
    evidence: Vec<(String, Hyp, Polarity, i64, String, String)>,
    adjudications: Vec<(Hyp, Polarity, String)>,
    flaws: Vec<(String, String, String)>,
    supersedes: Vec<(String, String, bool)>,
    refinements: Vec<(String, String, UnifiedGoal, String)>,
    candidates: Vec<(String, String, UnifiedGoal, String, String)>,
    closed_htns: BTreeSet<String>,
    closed_choices: BTreeSet<String>,
    capped_branches: Vec<UnifiedGoal>,
    workers: BTreeMap<String, UnifiedGoal>,
}

impl UnifiedMemory {
    pub fn new(root_idea: impl Into<String>) -> Self {
        Self {
            root_idea: root_idea.into(),
            atom_sigs: BTreeMap::new(),
            val_types: BTreeMap::new(),
            watched_terms: BTreeMap::new(),
            slas: Vec::new(),
            artifacts: BTreeMap::new(),
            checks: Vec::new(),
            eval_perfs: Vec::new(),
            rejections: Vec::new(),
            explores_done: Vec::new(),
            ext_intervals: Vec::new(),
            eval_obs: Vec::new(),
            active_commutes: BTreeSet::new(),
            evidence: Vec::new(),
            adjudications: Vec::new(),
            flaws: Vec::new(),
            supersedes: Vec::new(),
            refinements: Vec::new(),
            candidates: Vec::new(),
            closed_htns: BTreeSet::new(),
            closed_choices: BTreeSet::new(),
            capped_branches: Vec::new(),
            workers: BTreeMap::new(),
        }
    }

    pub fn apply(&mut self, ev: UnifiedEvent) -> Result<(), String> {
        match ev {
            UnifiedEvent::Init { root_idea } => {
                self.root_idea = root_idea;
                Ok(())
            }
            UnifiedEvent::DefineSpec { name, dom, cod } => {
                self.atom_sigs.insert(name, (dom, cod));
                Ok(())
            }
            UnifiedEvent::DefineVal { name, ty } => {
                self.val_types.insert(name, ty);
                Ok(())
            }
            UnifiedEvent::WatchTerm { name, term } => {
                self.watched_terms.insert(name, term);
                Ok(())
            }
            UnifiedEvent::SetSla {
                metric,
                min_lo,
                max_hi,
            } => {
                if !min_lo.is_finite() || !max_hi.is_finite() || min_lo > max_hi {
                    return Err(format!("invalid SLA bounds [{min_lo}, {max_hi}]"));
                }
                self.slas.push((metric, min_lo, max_hi));
                Ok(())
            }
            UnifiedEvent::RegisterArtifact { record } => {
                if self.artifacts.contains_key(&record.id) {
                    return Err(format!(
                        "TOCTOU violation: artifact '{}' already registered",
                        record.id
                    ));
                }
                for (m, lo, hi) in &record.perf_metrics {
                    if !lo.is_finite() || !hi.is_finite() || lo > hi {
                        return Err(format!(
                            "invalid perf metric '{m}' [{lo}, {hi}] on artifact '{}'",
                            record.id
                        ));
                    }
                }
                self.artifacts.insert(record.id.clone(), record);
                Ok(())
            }
            UnifiedEvent::RecordCheckPass {
                art_id,
                kind,
                actor,
                harness_art,
            } => {
                self.checks.push((art_id, kind, actor, harness_art));
                Ok(())
            }
            UnifiedEvent::RecordEvalPerf {
                art_id,
                metric,
                lo,
                hi,
                actor,
                harness_art,
            } => {
                if !lo.is_finite() || !hi.is_finite() || lo > hi {
                    return Err(format!("invalid eval perf [{lo}, {hi}]"));
                }
                self.eval_perfs
                    .push((art_id, metric, lo, hi, actor, harness_art));
                Ok(())
            }
            UnifiedEvent::RejectReview {
                art_id,
                target,
                feedback,
            } => {
                self.rejections.push((art_id, target, feedback));
                Ok(())
            }
            UnifiedEvent::RecordExploreDone { topic, report_art } => {
                self.explores_done.push((topic, report_art));
                Ok(())
            }
            UnifiedEvent::ObserveExtInterval {
                term,
                metric,
                lo,
                hi,
            } => {
                if !lo.is_finite() || !hi.is_finite() || lo > hi {
                    return Err(format!("invalid extensional interval [{lo}, {hi}]"));
                }
                self.ext_intervals.push((term, metric, lo, hi));
                Ok(())
            }
            UnifiedEvent::ObserveEval {
                art_id,
                input_val,
                output_val,
            } => {
                self.eval_obs.push((art_id, input_val, output_val));
                Ok(())
            }
            UnifiedEvent::AssumeCommute { a, b } => {
                self.active_commutes.insert((a, b));
                Ok(())
            }
            UnifiedEvent::DropCommute { a, b } => {
                self.active_commutes.remove(&(a.clone(), b.clone()));
                self.active_commutes.remove(&(b, a));
                Ok(())
            }
            UnifiedEvent::RecordEvidence {
                ev_id,
                hyp,
                polarity,
                tier,
                art_id,
                facet,
            } => {
                self.evidence
                    .push((ev_id, hyp, polarity, tier, art_id, facet));
                Ok(())
            }
            UnifiedEvent::RecordAdjudication {
                hyp,
                outcome,
                meta_art,
            } => {
                self.adjudications.push((hyp, outcome, meta_art));
                Ok(())
            }
            UnifiedEvent::FlagFlaw {
                art_id,
                facet,
                reason,
            } => {
                self.flaws.push((art_id, facet, reason));
                Ok(())
            }
            UnifiedEvent::SupersedeArtifact {
                old_art,
                new_art,
                breaking,
            } => {
                self.supersedes.push((old_art, new_art, breaking));
                Ok(())
            }
            UnifiedEvent::AddRefinement {
                htn_id,
                plan_id,
                subgoal,
                support_art,
            } => {
                if goal_mentions_htn(&subgoal, &htn_id) {
                    return Err(format!(
                        "self-recursive refinement rejected: HTN '{htn_id}' cannot directly reference itself"
                    ));
                }
                self.refinements
                    .push((htn_id, plan_id, subgoal, support_art));
                Ok(())
            }
            UnifiedEvent::AddCandidate {
                choice,
                approach_id,
                subgoal,
                target_tag,
                support_art,
            } => {
                if goal_mentions_choice(&subgoal, &choice) {
                    return Err(format!(
                        "self-recursive candidate rejected: choice '{choice}' contender '{approach_id}' cannot contain OpenBestOf('{choice}'); use RequireTerm(spec:<contender>, ...)"
                    ));
                }
                self.candidates
                    .push((choice, approach_id, subgoal, target_tag, support_art));
                Ok(())
            }
            UnifiedEvent::CloseHtn { htn_id } => {
                self.closed_htns.insert(htn_id);
                Ok(())
            }
            UnifiedEvent::CloseChoice { choice } => {
                self.closed_choices.insert(choice);
                Ok(())
            }
            UnifiedEvent::CapBranch { goal } => {
                if !self.capped_branches.contains(&goal) {
                    self.capped_branches.push(goal);
                }
                Ok(())
            }
            UnifiedEvent::UncapBranch { goal } => {
                self.capped_branches.retain(|g| g != &goal);
                Ok(())
            }
            UnifiedEvent::AssignWorker { worker_id, goal } => {
                self.workers.insert(worker_id, goal);
                Ok(())
            }
            UnifiedEvent::ReleaseWorker { worker_id } => {
                self.workers.remove(&worker_id);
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

    fn load_jsonl_unlocked(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
        let mut mem: Option<Self> = None;
        for (idx, line) in BufReader::new(file).lines().enumerate() {
            let line = line.map_err(|e| format!("line {}: {e}", idx + 1))?;
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            let ev: UnifiedEvent =
                serde_json::from_str(t).map_err(|e| format!("parse line {}: {e}", idx + 1))?;
            match ev {
                UnifiedEvent::Init { root_idea } => mem = Some(Self::new(root_idea)),
                other => {
                    let m = mem.as_mut().ok_or("log must begin with Init")?;
                    m.apply(other)?;
                }
            }
        }
        mem.ok_or_else(|| "empty event log".into())
    }

    pub fn load_jsonl(path: &Path) -> Result<Self, String> {
        let lock_file = Self::open_lock(path)?;
        lock_file
            .lock_shared()
            .map_err(|e| format!("lock_shared {}: {e}", path.display()))?;
        let res = Self::load_jsonl_unlocked(path);
        let _ = lock_file.unlock();
        res
    }

    pub fn append_jsonl(path: &Path, ev: &UnifiedEvent) -> Result<(), String> {
        let lock_file = Self::open_lock(path)?;
        lock_file
            .lock()
            .map_err(|e| format!("lock {}: {e}", path.display()))?;
        let res = (|| {
            if !matches!(ev, UnifiedEvent::Init { .. }) && path.exists() {
                let mut mem = Self::load_jsonl_unlocked(path)?;
                mem.apply(ev.clone())?;
            }
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("open {}: {e}", path.display()))?;
            let line = serde_json::to_string(ev).map_err(|e| format!("serialize: {e}"))?;
            writeln!(file, "{line}").map_err(|e| format!("write: {e}"))?;
            file.flush().map_err(|e| format!("flush: {e}"))?;
            Ok(())
        })();
        let _ = lock_file.unlock();
        res
    }

    pub fn tick(&self) -> Result<UnifiedSnapshot, String> {
        let t0 = Instant::now();
        let mut eg = EGraph::default();
        eg.parse_and_run_program(None, KERNEL_CORE)
            .map_err(|e| format!("kernel/core.egg load error: {e}"))?;

        let revision_pairs: HashSet<(String, String)> = self
            .supersedes
            .iter()
            .map(|(old_a, new_a, _)| (new_a.clone(), old_a.clone()))
            .collect();

        let mut art_facets: HashMap<String, HashSet<String>> = HashMap::new();
        for id in self.artifacts.keys() {
            art_facets.entry(id.clone()).or_default().insert("*".into());
        }
        for (_, _, _, _, art_id, f) in &self.evidence {
            art_facets
                .entry(art_id.clone())
                .or_default()
                .insert(f.clone());
        }
        for (art_id, f, _) in &self.flaws {
            art_facets
                .entry(art_id.clone())
                .or_default()
                .insert(f.clone());
        }

        let mut all_htn_ids: BTreeSet<String> = BTreeSet::new();
        all_htn_ids.insert(self.root_idea.clone());
        for (hid, _, _, _) in &self.refinements {
            all_htn_ids.insert(hid.clone());
        }

        let mut root_val: Option<Value> = None;
        let mut art_id_to_val: HashMap<String, Value> = HashMap::new();
        let mut val_to_art_id: HashMap<Value, String> = HashMap::new();
        let mut hyp_val_map: HashMap<Value, (String, String)> = HashMap::new();

        // --- Phase 0: Direct Typed Insertion ---
        eg.update(|mut fs| {
            let rv = intern_goal(&mut fs, &UnifiedGoal::htn(self.root_idea.clone()))?;
            root_val = Some(rv);
            assert_rel(&mut fs, "root-goal", rv)?;

            for (name, (d, c)) in &self.atom_sigs {
                let vd = intern_ty(&mut fs, d)?;
                let vc = intern_ty(&mut fs, c)?;
                assert_rel(&mut fs, "atom-sig", (name.as_str(), vd, vc))?;
            }
            for (name, ty) in &self.val_types {
                let vt = intern_ty(&mut fs, ty)?;
                assert_rel(&mut fs, "val-type", (name.as_str(), vt))?;
            }
            for term in self.watched_terms.values() {
                intern_term(&mut fs, term)?;
            }
            for (m, lo_v, hi_v) in &self.slas {
                assert_rel(&mut fs, "want-sla", (m.as_str(), *lo_v, *hi_v))?;
            }

            for (rank, rec) in self.artifacts.values().enumerate() {
                let av = fs.add("ArtId", rec.id.as_str())?;
                art_id_to_val.insert(rec.id.clone(), av);
                val_to_art_id.insert(av, rec.id.clone());
                assert_rel(&mut fs, "artifact-rank", (av, rank as i64))?;
                assert_rel(
                    &mut fs,
                    "artifact-meta",
                    (av, rec.author.as_str(), rec.content_sha.as_str()),
                )?;
                if let (Some(d), Some(c)) = (&rec.dom, &rec.cod) {
                    let vd = intern_ty(&mut fs, d)?;
                    let vc = intern_ty(&mut fs, c)?;
                    assert_rel(&mut fs, "fn-sig", (rec.id.as_str(), vd, vc))?;
                }
                if let Some(target) = &rec.implements {
                    let vt = intern_term(&mut fs, target)?;
                    assert_rel(&mut fs, "implements", (vt, av))?;
                }
                for (parent_id, facet) in &rec.uses {
                    let pv = fs.add("ArtId", parent_id.as_str())?;
                    assert_rel(&mut fs, "uses", (av, pv, facet.as_str()))?;
                    if !revision_pairs.contains(&(rec.id.clone(), parent_id.clone())) {
                        assert_rel(&mut fs, "dep-uses", (av, pv, facet.as_str()))?;
                    }
                }
                // Note: self-reported `rec.perf_metrics` are intentionally NOT merged into
                // `perf-lo`/`perf-hi` — those are earned exclusively via independent `eval-perf`
                // (`actor != author`), preventing both self-verification loopholes and false
                // `perf-contradicted` jitter collisions with independent critic measurements.
            }

            for (art_id, kind, actor, harness) in &self.checks {
                let av = fs.add("ArtId", art_id.as_str())?;
                let hv = fs.add("ArtId", harness.as_str())?;
                let ks = match kind {
                    CheckKind::Mech => "mech",
                    CheckKind::Critic => "critic",
                };
                assert_rel(&mut fs, "check-pass", (av, ks, actor.as_str(), hv))?;
            }
            for (art_id, m, lo_v, hi_v, actor, harness) in &self.eval_perfs {
                let av = fs.add("ArtId", art_id.as_str())?;
                let hv = fs.add("ArtId", harness.as_str())?;
                assert_rel(
                    &mut fs,
                    "eval-perf",
                    (av, m.as_str(), *lo_v, *hi_v, actor.as_str(), hv),
                )?;
            }
            for (art_id, target, fb) in &self.rejections {
                let av = fs.add("ArtId", art_id.as_str())?;
                let vt = intern_term(&mut fs, target)?;
                assert_rel(&mut fs, "review-rejected", (av, vt, fb.as_str()))?;
            }
            for (topic, rep) in &self.explores_done {
                let av = fs.add("ArtId", rep.as_str())?;
                assert_rel(&mut fs, "explore-done", (topic.as_str(), av))?;
            }
            for (term, m, lo_v, hi_v) in &self.ext_intervals {
                let vt = intern_term(&mut fs, term)?;
                let obs = fs.add("Metric", (m.as_str(), vt))?;
                fs.set("lo", obs, *lo_v)?;
                fs.set("hi", obs, *hi_v)?;
            }
            for (art_id, x, y) in &self.eval_obs {
                assert_rel(&mut fs, "eval-obs", (art_id.as_str(), x.as_str(), y.as_str()))?;
            }
            for (a, b) in &self.active_commutes {
                let va = intern_term(&mut fs, a)?;
                let vb = intern_term(&mut fs, b)?;
                assert_rel(&mut fs, "assume-commute", (va, vb))?;
            }
            for (ev_id, hyp, pol, tier, art_id, f) in &self.evidence {
                let hv = fs.add("ScopedHyp", (hyp.claim.as_str(), hyp.scope.as_str()))?;
                hyp_val_map.insert(hv, (hyp.claim.clone(), hyp.scope.clone()));
                let av = fs.add("ArtId", art_id.as_str())?;
                assert_rel(
                    &mut fs,
                    "raw-evidence",
                    (ev_id.as_str(), hv, *pol as i64, *tier, av, f.as_str()),
                )?;
            }
            for (hyp, outcome, meta) in &self.adjudications {
                let hv = fs.add("ScopedHyp", (hyp.claim.as_str(), hyp.scope.as_str()))?;
                hyp_val_map.insert(hv, (hyp.claim.clone(), hyp.scope.clone()));
                let mv = fs.add("ArtId", meta.as_str())?;
                assert_rel(&mut fs, "adjudicated", (hv, *outcome as i64, mv))?;
            }
            for (art_id, f, r) in &self.flaws {
                let av = fs.add("ArtId", art_id.as_str())?;
                assert_rel(&mut fs, "flawed", (av, f.as_str(), r.as_str()))?;
            }
            for (old_a, new_a, breaking) in &self.supersedes {
                let ov = fs.add("ArtId", old_a.as_str())?;
                let nv = fs.add("ArtId", new_a.as_str())?;
                assert_rel(
                    &mut fs,
                    "superseded-by",
                    (ov, nv, if *breaking { 1_i64 } else { 0_i64 }),
                )?;
            }
            for (hid, pid, sub, sup) in &self.refinements {
                let sg = intern_goal(&mut fs, sub)?;
                let sa = fs.add("ArtId", sup.as_str())?;
                assert_rel(&mut fs, "refines", (hid.as_str(), pid.as_str(), sg, sa))?;
            }
            for (ch, aid, sub, tag, sup) in &self.candidates {
                let vc = fs.add("ChoiceId", ch.as_str())?;
                let sg = intern_goal(&mut fs, sub)?;
                let sa = fs.add("ArtId", sup.as_str())?;
                assert_rel(
                    &mut fs,
                    "candidate",
                    (vc, aid.as_str(), sg, tag.as_str(), sa),
                )?;
            }
            for hid in &self.closed_htns {
                assert_rel(&mut fs, "htn-closed", hid.as_str())?;
            }
            for ch in &self.closed_choices {
                let vc = fs.add("ChoiceId", ch.as_str())?;
                assert_rel(&mut fs, "choice-closed", vc)?;
            }
            for g in &self.capped_branches {
                let vg = intern_goal(&mut fs, g)?;
                assert_rel(&mut fs, "branch-capped", vg)?;
            }
            for (w_id, wg) in &self.workers {
                let vg = intern_goal(&mut fs, wg)?;
                assert_rel(&mut fs, "worker-goal", (w_id.as_str(), vg))?;
            }
            Ok(())
        })
        .map_err(|e| format!("insert error: {e}"))?;

        // --- Phase 1: Facet-Scoped Taint & Revision-Safe Staleness ---
        eg.parse_and_run_program(None, "(run-schedule (saturate taint))")
            .map_err(|e| format!("taint error: {e}"))?;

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

        // --- Phase 2: Exact Stratified Negation (`valid-artifact`, `valid-facet`, `not-stale`) ---
        eg.update(|mut fs| {
            for (art_id, av) in &art_id_to_val {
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
        .map_err(|e| format!("phase2 error: {e}"))?;

        // --- Phase 3: Earned Trust + Cognitive Refinement E-Graph Saturation ---
        eg.parse_and_run_program(
            None,
            "(run-schedule
               (saturate trust)
               (repeat 6
                 (seq (saturate typing) (saturate algebra) (saturate typing)
                      (saturate verify) (saturate typing) (saturate epistemic)
                      peval (saturate typing) (saturate lattice)))
               (saturate planning))",
        )
        .map_err(|e| format!("phase3 error: {e}"))?;

        // Read verified artifacts for stratified `artifact-unverified` & `artifact-not-rejected`
        let mut verified_ids: BTreeSet<String> = BTreeSet::new();
        eg.constructor_enodes("artifact-verified", |e| {
            if let Some(id) = val_to_art_id.get(&e.children[0]) {
                verified_ids.insert(id.clone());
            }
        })
        .map_err(|e| format!("read artifact-verified: {e}"))?;
        let rejected_ids: HashSet<String> =
            self.rejections.iter().map(|(a, _, _)| a.clone()).collect();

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

        // --- Phase 4 & 5: Multi-Level HTN + OpenBestOf Fixed-Point Loop ---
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

        // Phase 5b: Canonical e-class stratified leasing (`goal-unleased`, `htn-open`)
        let mut leased_goals: HashSet<Value> = HashSet::new();
        eg.constructor_enodes("worker-goal", |e| {
            leased_goals.insert(e.children[1]);
        })
        .map_err(|e| format!("read worker-goal: {e}"))?;

        let mut all_goal_eclasses: HashSet<Value> = HashSet::new();
        for ctor in [
            "Explore",
            "HtnTask",
            "RefineTerm",
            "RequireTerm",
            "WantDepTerm",
            "Gate",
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
                if !self.closed_htns.contains(hid) {
                    assert_rel(&mut fs, "htn-open", hid.as_str())?;
                }
            }
            Ok(())
        })
        .map_err(|e| format!("phase5b error: {e}"))?;

        eg.parse_and_run_program(None, "(run-schedule (saturate rollup) (saturate frontier))")
            .map_err(|e| format!("frontier error: {e}"))?;

        // --- Phase 6: Direct Typed Extraction ---
        let goal_sort = eg.get_sort_by_name("Goal").ok_or("missing Goal sort")?.clone();
        let term_sort = eg.get_sort_by_name("Term").ok_or("missing Term sort")?.clone();
        let ty_sort = eg.get_sort_by_name("Ty").ok_or("missing Ty sort")?.clone();
        let hyp_sort = eg.get_sort_by_name("Hyp").ok_or("missing Hyp sort")?.clone();

        // Collect watched Term metadata before borrowing `eg` immutably for extraction
        let mut watched_meta: Vec<(String, Value, i64, bool, bool)> = Vec::new();
        for (name, term) in &self.watched_terms {
            let mut st: i64 = 0;
            let mut wt = false;
            let mut bad = false;
            let mut cv: Option<Value> = None;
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
                Ok(())
            })
            .map_err(|e| format!("read watched term {name}: {e}"))?;
            watched_meta.push((name.clone(), cv.unwrap(), st, wt, bad));
        }

        let fmt_goal = |v: Value| -> String {
            eg.extract_value_to_string(&goal_sort, v)
                .map(|(s, _)| s)
                .unwrap_or_else(|_| format!("{v:?}"))
        };
        let fmt_term = |v: Value| -> String {
            eg.extract_value_to_string(&term_sort, v)
                .map(|(s, _)| s)
                .unwrap_or_else(|_| format!("{v:?}"))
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
        for (name, cv, st, wt, bad) in watched_meta {
            let extracted_plan = fmt_term(cv);
            let unsolved_specs = extract_unsolved_specs(&extracted_plan);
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
        for (m, t_lo, t_hi) in &self.slas {
            let met = perf_slas_achieved.iter().any(|(am, al, ah, _)| {
                am == m && (*al - *t_lo).abs() < 1e-12 && (*ah - *t_hi).abs() < 1e-12
            });
            if !met {
                unmet_slas.push((m.clone(), *t_lo, *t_hi));
            }
        }

        let mut frontier = UnifiedFrontier::default();
        eg.constructor_enodes("frontier-explore", |e| {
            frontier
                .explore
                .insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read frontier-explore: {e}"))?;
        eg.constructor_enodes("frontier-decompose", |e| {
            frontier
                .decompose
                .insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read frontier-decompose: {e}"))?;
        eg.constructor_enodes("frontier-pivot", |e| {
            frontier
                .pivot
                .insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read frontier-pivot: {e}"))?;
        eg.constructor_enodes("frontier-refine", |e| {
            frontier.refine_terms.insert(fmt_term(e.children[0]));
        })
        .map_err(|e| format!("read frontier-refine: {e}"))?;
        eg.constructor_enodes("frontier-verify", |e| {
            if let Some(art) = val_to_art_id.get(&e.children[0]) {
                frontier
                    .verify
                    .insert((art.clone(), fmt_term(e.children[1])));
            }
        })
        .map_err(|e| format!("read frontier-verify: {e}"))?;
        eg.constructor_enodes("frontier-verify-explore", |e| {
            if let Some(art) = val_to_art_id.get(&e.children[0]) {
                let topic = eg.value_to_base::<egglog::sort::S>(e.children[1]).0;
                frontier
                    .verify
                    .insert((art.clone(), format!("(Explore \"{topic}\")")));
            }
        })
        .map_err(|e| format!("read frontier-verify-explore: {e}"))?;
        eg.constructor_enodes("frontier-revise", |e| {
            if let Some(art) = val_to_art_id.get(&e.children[0]) {
                let fb = eg.value_to_base::<egglog::sort::S>(e.children[2]).0;
                frontier
                    .revise
                    .insert((art.clone(), fmt_term(e.children[1]), fb));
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
        eg.constructor_enodes("worker-orphaned", |e| {
            orphaned_workers.insert(eg.value_to_base::<egglog::sort::S>(e.children[0]).0);
        })
        .map_err(|e| format!("read worker-orphaned: {e}"))?;
        for w in self.workers.keys() {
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

        let mut verify_missing_checks = BTreeMap::new();
        for (art_id, target) in &frontier.verify {
            if target.starts_with("(Explore ") {
                verify_missing_checks.insert(art_id.clone(), "critic".to_string());
                continue;
            }
            let author = self
                .artifacts
                .get(art_id)
                .map(|r| r.author.as_str())
                .unwrap_or("");
            let has_mech = self.checks.iter().any(|(a, k, _, h)| {
                a == art_id && matches!(k, CheckKind::Mech) && !tainted_all.contains(h)
            });
            let has_critic = self.checks.iter().any(|(a, k, actor, _)| {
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

        Ok(UnifiedSnapshot {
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
            elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
        })
    }
}
