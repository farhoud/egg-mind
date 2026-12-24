//! Core event, goal, frontier data structures, and validated [`BaseState`] log
//! for the unified `egg-mind` engine.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::types::{CheckKind, Dir, Hyp, Polarity, Pred, TermExpr, TyExpr};

/// Backwards-compatible alias for [`BaseState`].
pub type UnifiedMemory = BaseState;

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
    ResolveHyp {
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
    pub fn resolve_hyp(hyp: Hyp, min_tier: i64) -> Self {
        Self::ResolveHyp { hyp, min_tier }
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        run_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seed: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        split_hash: Option<String>,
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
// 2. Snapshot View Types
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
// 3. Validated BaseState (Planes 1–3 Event State)
// ============================================================================

#[derive(Debug, Clone)]
pub(crate) struct EvidenceEntry {
    pub ev_id: String,
    pub hyp: Hyp,
    pub polarity: Polarity,
    pub tier: i64,
    pub art_id: String,
    pub facet: String,
    #[allow(dead_code)]
    pub run_id: Option<String>,
    #[allow(dead_code)]
    pub seed: Option<String>,
    #[allow(dead_code)]
    pub split_hash: Option<String>,
}

pub struct BaseState {
    pub root_idea: String,
    pub atom_sigs: BTreeMap<String, (TyExpr, TyExpr)>,
    pub val_types: BTreeMap<String, TyExpr>,
    pub watched_terms: BTreeMap<String, TermExpr>,
    pub slas: Vec<(String, f64, f64)>,
    pub artifacts: BTreeMap<String, UnifiedArtifact>,
    pub(crate) checks: Vec<(String, CheckKind, String, String)>,
    pub(crate) eval_perfs: Vec<(String, String, f64, f64, String, String)>,
    pub(crate) rejections: Vec<(String, TermExpr, String)>,
    pub(crate) explores_done: Vec<(String, String)>,
    pub(crate) ext_intervals: Vec<(TermExpr, String, f64, f64)>,
    pub(crate) eval_obs: Vec<(String, String, String)>,
    pub(crate) active_commutes: BTreeSet<(TermExpr, TermExpr)>,
    pub(crate) evidence: Vec<EvidenceEntry>,
    pub(crate) adjudications: Vec<(Hyp, Polarity, String)>,
    pub(crate) flaws: Vec<(String, String, String)>,
    pub(crate) supersedes: Vec<(String, String, bool)>,
    pub(crate) refinements: Vec<(String, String, UnifiedGoal, String)>,
    pub(crate) candidates: Vec<(String, String, UnifiedGoal, String, String)>,
    pub(crate) closed_htns: BTreeSet<String>,
    pub(crate) closed_choices: BTreeSet<String>,
    pub(crate) capped_branches: Vec<UnifiedGoal>,
    pub(crate) workers: BTreeMap<String, UnifiedGoal>,
}

impl BaseState {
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
                if let Some(existing) = self.slas.iter_mut().find(|(m, _, _)| m == &metric) {
                    existing.1 = min_lo;
                    existing.2 = max_hi;
                } else {
                    self.slas.push((metric, min_lo, max_hi));
                }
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
                run_id,
                seed,
                split_hash,
            } => {
                self.evidence.push(EvidenceEntry {
                    ev_id,
                    hyp,
                    polarity,
                    tier,
                    art_id,
                    facet,
                    run_id,
                    seed,
                    split_hash,
                });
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
}
