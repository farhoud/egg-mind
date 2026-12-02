//! Comprehensive v6 Leaf Replay & Budgeted Snapshot Test Suite.
//!
//! Covers:
//!   1. Self-contained unit/integration tests (no external file dependency):
//!      - `unit_budgeted_render_compact_never_starves_frontier_or_slas`
//!      - `unit_inactive_goal_assign_and_submit_emit_proto_error`
//!      - `unit_supersede_plan_retires_old_cycle_without_ghost_pollution`
//!      - `unit_retract_artifact_clears_sig_mismatch`
//!      - `unit_draft_eval_perf_surfaces_perf_slas_failed_and_unmet_slas`
//!   2. Real 235-prefix replay comparison on `q-fleet-egg/.egg-memory/state.jsonl` (read-only):
//!      - `replay_q_fleet_235_prefixes_zero_starvation_and_v6_diagnostics`
//!      - Includes Synthetic Augmentation A (`SupersedePlan` on prefix `0..=186`)
//!      - Includes Synthetic Augmentation B (`RetractArtifact` on prefix `0..=212`)

use std::collections::BTreeSet;
use std::path::Path;

use egg_mind::{
    CheckKind, Dir, Pred, TermExpr, TyExpr, UnifiedArtifact, UnifiedEvent, UnifiedGoal, V5Event,
    V5Memory,
};

const Q_FLEET_STATE_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/q_fleet_235.jsonl"
);

fn spec(name: &str) -> TermExpr {
    TermExpr::SpecAtom(name.to_string())
}

fn compose(a: TermExpr, b: TermExpr) -> TermExpr {
    TermExpr::Compose(Box::new(a), Box::new(b))
}

fn schema(name: &str) -> TyExpr {
    TyExpr::Schema(name.to_string())
}

fn apply_v4(mem: &mut V5Memory, ev: UnifiedEvent) {
    mem.apply(V5Event::V4 { inner: ev }).unwrap();
}

fn reg_artifact_event(
    id: &str,
    author: &str,
    dom: Option<TyExpr>,
    cod: Option<TyExpr>,
    implements: Option<TermExpr>,
    uses: Vec<(&str, &str)>,
) -> UnifiedEvent {
    UnifiedEvent::RegisterArtifact {
        record: UnifiedArtifact {
            id: id.to_string(),
            author: author.to_string(),
            content_sha: format!("sha_{id}"),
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
}

fn prove_both(mem: &mut V5Memory, art_id: &str, harness: &str) {
    apply_v4(
        mem,
        UnifiedEvent::RecordCheckPass {
            art_id: art_id.to_string(),
            kind: CheckKind::Mech,
            actor: "ci".to_string(),
            harness_art: harness.to_string(),
        },
    );
    apply_v4(
        mem,
        UnifiedEvent::RecordCheckPass {
            art_id: art_id.to_string(),
            kind: CheckKind::Critic,
            actor: "critic_ind".to_string(),
            harness_art: harness.to_string(),
        },
    );
}

fn parse_v5_line(line: &str, idx: usize) -> Result<V5Event, String> {
    if let Ok(v5) = serde_json::from_str::<V5Event>(line) {
        return Ok(v5);
    }
    let v4: UnifiedEvent =
        serde_json::from_str(line).map_err(|e| format!("parse line {}: {e}", idx + 1))?;
    Ok(V5Event::V4 { inner: v4 })
}

fn build_memory_from_events(events: &[V5Event]) -> Result<V5Memory, String> {
    let mut mem: Option<V5Memory> = None;
    for ev in events {
        match ev {
            V5Event::V4 {
                inner: UnifiedEvent::Init { root_idea },
            } => {
                mem = Some(V5Memory::new(root_idea.clone()));
            }
            other => {
                let m = mem.as_mut().ok_or("event log must begin with Init")?;
                m.apply(other.clone())?;
            }
        }
    }
    mem.ok_or_else(|| "empty event slice".to_string())
}

// ============================================================================
// 1. Self-Contained Unit / Integration Tests (No External File Dependency)
// ============================================================================

#[test]
fn unit_budgeted_render_compact_never_starves_frontier_or_slas() {
    let mut mem = V5Memory::new("budget_root");
    apply_v4(
        &mut mem,
        reg_artifact_event("ci_harness", "ci", None, None, None, vec![]),
    );

    // Define specs for:
    // - comp_ab = Compose(leaf_a, leaf_b) where leaf_a & leaf_b are proven -> comp_ab in frontier_integrate
    // - comp_cd = Compose(leaf_c, leaf_d) where leaf_c is unproven -> leaf_c in frontier_refine_leaves
    // - leaf_verify has a draft artifact -> frontier.verify
    // - leaf_leased is assigned to a worker -> active_leases
    // - leaf_rev1/2/3 each have 3,000+ char RejectReview feedback -> frontier.revise
    for (name, dom, cod) in [
        ("leaf_a", TyExpr::Unit, schema("MidA")),
        ("leaf_b", schema("MidA"), schema("Out")),
        ("comp_ab", TyExpr::Unit, schema("Out")),
        ("leaf_c", TyExpr::Unit, schema("MidC")),
        ("leaf_d", schema("MidC"), schema("Out")),
        ("comp_cd", TyExpr::Unit, schema("Out")),
        ("leaf_verify", TyExpr::Unit, schema("Out")),
        ("leaf_leased", TyExpr::Unit, schema("Out")),
        ("leaf_rev1", TyExpr::Unit, schema("Out")),
        ("leaf_rev2", TyExpr::Unit, schema("Out")),
        ("leaf_rev3", TyExpr::Unit, schema("Out")),
    ] {
        apply_v4(
            &mut mem,
            UnifiedEvent::DefineSpec {
                name: name.into(),
                dom,
                cod,
            },
        );
    }

    apply_v4(
        &mut mem,
        UnifiedEvent::SetSla {
            metric: "p95_ms".into(),
            min_lo: 0.0,
            max_hi: 25.0,
        },
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::SetSla {
            metric: "speedup".into(),
            min_lo: 1.5,
            max_hi: 100.0,
        },
    );

    // Combine all goals into one active plan via And
    let g_all = UnifiedGoal::And(
        Box::new(UnifiedGoal::And(
            Box::new(UnifiedGoal::RequireTerm {
                term: compose(spec("leaf_a"), spec("leaf_b")),
                tag: "comp_ab".into(),
                pred: Pred::Ge("tests_passed".into(), 1.0),
            }),
            Box::new(UnifiedGoal::RefineTerm(compose(spec("leaf_c"), spec("leaf_d")))),
        )),
        Box::new(UnifiedGoal::And(
            Box::new(UnifiedGoal::And(
                Box::new(UnifiedGoal::RefineTerm(spec("leaf_verify"))),
                Box::new(UnifiedGoal::RefineTerm(spec("leaf_leased"))),
            )),
            Box::new(UnifiedGoal::And(
                Box::new(UnifiedGoal::RefineTerm(spec("leaf_rev1"))),
                Box::new(UnifiedGoal::And(
                    Box::new(UnifiedGoal::RefineTerm(spec("leaf_rev2"))),
                    Box::new(UnifiedGoal::RefineTerm(spec("leaf_rev3"))),
                )),
            )),
        )),
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::AddRefinement {
            htn_id: "budget_root".into(),
            plan_id: "plan_1".into(),
            subgoal: g_all,
            support_art: "ci_harness".into(),
        },
    );

    // Prove leaf_a & leaf_b so Compose(leaf_a, leaf_b) enters frontier_integrate
    apply_v4(
        &mut mem,
        reg_artifact_event(
            "art_a",
            "b1",
            Some(TyExpr::Unit),
            Some(schema("MidA")),
            Some(spec("leaf_a")),
            vec![],
        ),
    );
    prove_both(&mut mem, "art_a", "ci_harness");
    apply_v4(
        &mut mem,
        reg_artifact_event(
            "art_b",
            "b2",
            Some(schema("MidA")),
            Some(schema("Out")),
            Some(spec("leaf_b")),
            vec![],
        ),
    );
    prove_both(&mut mem, "art_b", "ci_harness");

    // Draft artifact for leaf_verify -> enters frontier.verify
    apply_v4(
        &mut mem,
        reg_artifact_event(
            "art_verify",
            "b3",
            Some(TyExpr::Unit),
            Some(schema("Out")),
            Some(spec("leaf_verify")),
            vec![],
        ),
    );

    // Active lease on leaf_leased
    apply_v4(
        &mut mem,
        UnifiedEvent::AssignWorker {
            worker_id: "w_leased".into(),
            goal: UnifiedGoal::RefineTerm(spec("leaf_leased")),
        },
    );

    // Failing SLA measurements on draft artifact
    apply_v4(
        &mut mem,
        UnifiedEvent::RecordEvalPerf {
            art_id: "art_verify".into(),
            metric: "p95_ms".into(),
            lo: 450.0,
            hi: 450.0,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        },
    );

    // 3 RejectReview events with 3,000+ char feedback strings
    for (idx, (art_id, leaf_name)) in [
        ("art_rev1", "leaf_rev1"),
        ("art_rev2", "leaf_rev2"),
        ("art_rev3", "leaf_rev3"),
    ]
    .iter()
    .enumerate()
    {
        apply_v4(
            &mut mem,
            reg_artifact_event(
                art_id,
                "b_rev",
                Some(TyExpr::Unit),
                Some(schema("Out")),
                Some(spec(leaf_name)),
                vec![],
            ),
        );
        let huge_fb = format!("REJECTION_{idx}: ")
            + &"Detailed failure trace with verbose stack frames and diagnostic payload. "
                .repeat(48);
        assert!(huge_fb.len() > 3000, "feedback must exceed 3,000 chars");
        apply_v4(
            &mut mem,
            UnifiedEvent::RejectReview {
                art_id: (*art_id).into(),
                target: spec(leaf_name),
                feedback: huge_fb,
            },
        );
    }

    let snap = mem.tick().expect("tick");
    assert!(!snap.frontier_refine_leaves.is_empty(), "expected active leaves");
    assert!(!snap.frontier_integrate.is_empty(), "expected active integrate");
    assert!(!snap.frontier.verify.is_empty(), "expected active verify");
    assert!(!snap.active_leases.is_empty(), "expected active leases");
    assert!(!snap.perf_slas_failed.is_empty(), "expected perf_slas_failed");
    assert!(!snap.unmet_slas.is_empty(), "expected unmet_slas");
    assert_eq!(snap.frontier.revise.len(), 3, "expected 3 revise items");

    let (rendered, rendered_mask) = snap.render_compact(1500);

    // Galois soundness
    assert_eq!(
        rendered_mask & snap.session_hazards,
        snap.session_hazards,
        "Galois soundness violated: rendered_mask={rendered_mask:#08b}, hazards={:#08b}",
        snap.session_hazards
    );
    assert!(
        rendered.chars().count() <= 1500 && rendered.len() <= 1500,
        "render_compact(1500) exceeded budget: chars={}, bytes={}",
        rendered.chars().count(),
        rendered.len()
    );

    // Feedback capped <= 120 chars and revise line capped <= 220 chars
    let revise_line = rendered
        .lines()
        .find(|l| l.starts_with("- revise"))
        .expect("expected - revise line");
    assert!(
        revise_line.chars().count() <= 220,
        "revise line exceeded 220 chars: {}",
        revise_line.chars().count()
    );
    assert!(
        !revise_line.contains(
            "REJECTION_0: Detailed failure trace with verbose stack frames and diagnostic payload. Detailed failure trace with verbose stack frames"
        ),
        "revise feedback was not capped to <= 120 chars: {revise_line}"
    );

    // Zero starvation for leaves, integrate, verify, leases, and SLAs
    assert!(rendered.contains("- leaves"), "missing - leaves in:\n{rendered}");
    assert!(rendered.contains("- integrate"), "missing - integrate in:\n{rendered}");
    assert!(rendered.contains("- verify"), "missing - verify in:\n{rendered}");
    assert!(rendered.contains("- leases"), "missing - leases in:\n{rendered}");
    assert!(rendered.contains("## SLAs"), "missing ## SLAs in:\n{rendered}");
    assert!(rendered.contains("FAIL `p95_ms`"), "missing SLA FAIL line in:\n{rendered}");
    assert!(rendered.contains("Unmet:"), "missing Unmet SLA line in:\n{rendered}");
}

#[test]
fn unit_inactive_goal_assign_and_submit_emit_proto_error() {
    let mut mem = V5Memory::new("seq_root");
    apply_v4(
        &mut mem,
        reg_artifact_event("ci_harness", "ci", None, None, None, vec![]),
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::DefineSpec {
            name: "leaf_1".into(),
            dom: TyExpr::Unit,
            cod: schema("Out"),
        },
    );

    // Sequential plan: Explore("e1") THEN OpenBestOf("c1")
    apply_v4(
        &mut mem,
        UnifiedEvent::AddRefinement {
            htn_id: "seq_root".into(),
            plan_id: "plan_1".into(),
            subgoal: UnifiedGoal::Then(
                Box::new(UnifiedGoal::Explore("e1".into())),
                Box::new(UnifiedGoal::OpenBestOf {
                    dir: Dir::Max,
                    metric: "score".into(),
                    slot: "best_s".into(),
                    choice: "c1".into(),
                }),
            ),
            support_art: "ci_harness".into(),
        },
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::AddCandidate {
            choice: "c1".into(),
            approach_id: "cand_1".into(),
            subgoal: UnifiedGoal::RefineTerm(spec("leaf_1")),
            target_tag: "leaf_1".into(),
            support_art: "ci_harness".into(),
        },
    );

    // Do NOT close Explore("e1") — assign worker & register artifact on inactive leaf_1!
    apply_v4(
        &mut mem,
        UnifiedEvent::AssignWorker {
            worker_id: "w_early".into(),
            goal: UnifiedGoal::RefineTerm(spec("leaf_1")),
        },
    );
    apply_v4(
        &mut mem,
        reg_artifact_event(
            "art_early",
            "builder_early",
            Some(TyExpr::Unit),
            Some(schema("Out")),
            Some(spec("leaf_1")),
            vec![],
        ),
    );

    let snap = mem.tick().expect("tick");
    let kinds: BTreeSet<&str> = snap.proto_errors.iter().map(|(k, _, _)| k.as_str()).collect();
    assert!(
        kinds.contains("inactive-goal-lease"),
        "expected inactive-goal-lease in proto_errors, got {:?}",
        snap.proto_errors
    );
    assert!(
        kinds.contains("inactive-spec-submit"),
        "expected inactive-spec-submit in proto_errors, got {:?}",
        snap.proto_errors
    );
    assert_ne!(
        snap.session_hazards & 16,
        0,
        "expected hazard bit 16 set, got {:#08b}",
        snap.session_hazards
    );

    let (rendered, rendered_mask) = snap.render_compact(1500);
    assert_eq!(rendered_mask & snap.session_hazards, snap.session_hazards);
    assert_ne!(rendered_mask & 16, 0);

    let proto_pos = rendered
        .find("## Protocol Errors (Pre-Spawn)")
        .expect("expected Protocol Errors section");
    let frontier_pos = rendered
        .find("## Active Frontier")
        .expect("expected Active Frontier section");
    assert!(
        proto_pos < frontier_pos,
        "Protocol Errors must be rendered in Priority 1 before Active Frontier"
    );
    assert!(rendered.contains("inactive-goal-lease"));
    assert!(rendered.contains("inactive-spec-submit"));
}

#[test]
fn unit_supersede_plan_retires_old_cycle_without_ghost_pollution() {
    let mut mem = V5Memory::new("cycle_root");
    apply_v4(
        &mut mem,
        reg_artifact_event("ci_harness", "ci", None, None, None, vec![]),
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::DefineSpec {
            name: "old_leaf_1".into(),
            dom: TyExpr::Unit,
            cod: schema("Out"),
        },
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::DefineSpec {
            name: "old_leaf_2".into(),
            dom: TyExpr::Unit,
            cod: schema("Out"),
        },
    );

    // Cycle 1 with unresolved leaves + long RejectReview
    apply_v4(
        &mut mem,
        UnifiedEvent::AddRefinement {
            htn_id: "cycle_root".into(),
            plan_id: "plan_1".into(),
            subgoal: UnifiedGoal::And(
                Box::new(UnifiedGoal::RefineTerm(spec("old_leaf_1"))),
                Box::new(UnifiedGoal::RefineTerm(spec("old_leaf_2"))),
            ),
            support_art: "ci_harness".into(),
        },
    );
    apply_v4(
        &mut mem,
        reg_artifact_event(
            "old_art_1",
            "b1",
            Some(TyExpr::Unit),
            Some(schema("Out")),
            Some(spec("old_leaf_1")),
            vec![],
        ),
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::RejectReview {
            art_id: "old_art_1".into(),
            target: spec("old_leaf_1"),
            feedback: "Cycle 1 failure: ".to_string() + &"very long rejection feedback ".repeat(60),
        },
    );

    let snap_before = mem.tick().expect("tick before supersede");
    assert!(!snap_before.frontier_refine_leaves.is_empty());
    assert!(!snap_before.frontier.revise.is_empty());

    // Cycle 2 + SupersedePlan
    apply_v4(
        &mut mem,
        UnifiedEvent::AddRefinement {
            htn_id: "cycle_root".into(),
            plan_id: "plan_2".into(),
            subgoal: UnifiedGoal::Explore("cycle2_explore".into()),
            support_art: "ci_harness".into(),
        },
    );
    mem.apply(V5Event::SupersedePlan {
        htn_id: "cycle_root".into(),
        old_plan_id: "plan_1".into(),
        new_plan_id: "plan_2".into(),
    })
    .unwrap();

    let snap_after = mem.tick().expect("tick after supersede");
    assert!(
        snap_after.frontier.revise.is_empty(),
        "Cycle 1 revise ghosts must vanish, got {:?}",
        snap_after.frontier.revise
    );
    assert!(
        snap_after.frontier_refine_leaves.is_empty(),
        "Cycle 1 unresolved leaves must vanish, got {:?}",
        snap_after.frontier_refine_leaves
    );
    assert_eq!(
        snap_after.frontier.explore,
        BTreeSet::from(["cycle2_explore".to_string()]),
        "Cycle 2 explore must be active"
    );
}

#[test]
fn unit_retract_artifact_clears_sig_mismatch() {
    let mut mem = V5Memory::new("retract_root");
    apply_v4(
        &mut mem,
        reg_artifact_event("ci_harness", "ci", None, None, None, vec![]),
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::DefineSpec {
            name: "integrated_router".into(),
            dom: TyExpr::Unit,
            cod: schema("VerifiedRouter"),
        },
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::AddRefinement {
            htn_id: "retract_root".into(),
            plan_id: "plan_1".into(),
            subgoal: UnifiedGoal::RefineTerm(spec("integrated_router")),
            support_art: "ci_harness".into(),
        },
    );

    // Mis-typed artifact: Report instead of VerifiedRouter
    apply_v4(
        &mut mem,
        reg_artifact_event(
            "art_wrong_cod",
            "orchestrator",
            Some(TyExpr::Unit),
            Some(schema("Report")),
            Some(spec("integrated_router")),
            vec![],
        ),
    );

    let snap_bad = mem.tick().expect("tick with mismatch");
    assert!(
        !snap_bad.sig_mismatches.is_empty(),
        "expected sig_mismatches to be non-empty"
    );
    assert_ne!(
        snap_bad.session_hazards & 4,
        0,
        "expected hazard bit 4 set on sig_mismatch"
    );

    // Retract mis-typed artifact
    mem.apply(V5Event::RetractArtifact {
        art_id: "art_wrong_cod".into(),
        reason: "wrong codomain Report vs VerifiedRouter".into(),
    })
    .unwrap();

    let snap_clean = mem.tick().expect("tick after retract");
    assert!(
        snap_clean.sig_mismatches.is_empty(),
        "expected sig_mismatches cleared after RetractArtifact, got {:?}",
        snap_clean.sig_mismatches
    );
    assert_eq!(
        snap_clean.session_hazards & 4,
        0,
        "expected hazard bit 4 cleared after RetractArtifact, got {:#08b}",
        snap_clean.session_hazards
    );
}

#[test]
fn unit_draft_eval_perf_surfaces_perf_slas_failed_and_unmet_slas() {
    let mut mem = V5Memory::new("sla_root");
    apply_v4(
        &mut mem,
        reg_artifact_event("ci_harness", "ci", None, None, None, vec![]),
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::DefineSpec {
            name: "impl_a".into(),
            dom: TyExpr::Unit,
            cod: schema("Out"),
        },
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::SetSla {
            metric: "p95_ms".into(),
            min_lo: 0.0,
            max_hi: 25.0,
        },
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::SetSla {
            metric: "speedup".into(),
            min_lo: 1.5,
            max_hi: 100.0,
        },
    );
    apply_v4(
        &mut mem,
        UnifiedEvent::AddRefinement {
            htn_id: "sla_root".into(),
            plan_id: "plan_1".into(),
            subgoal: UnifiedGoal::RefineTerm(spec("impl_a")),
            support_art: "ci_harness".into(),
        },
    );

    // Emit independent RecordEvalPerf BEFORE RegisterArtifact (exact q-fleet-egg pattern)
    apply_v4(
        &mut mem,
        UnifiedEvent::RecordEvalPerf {
            art_id: "draft_a".into(),
            metric: "p95_ms".into(),
            lo: 1200.0,
            hi: 1200.0,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        },
    );

    // Register artifact (remains Draft: status == 0)
    apply_v4(
        &mut mem,
        reg_artifact_event(
            "draft_a",
            "builder",
            Some(TyExpr::Unit),
            Some(schema("Out")),
            Some(spec("impl_a")),
            vec![],
        ),
    );

    // Also emit RecordEvalPerf AFTER RegisterArtifact
    apply_v4(
        &mut mem,
        UnifiedEvent::RecordEvalPerf {
            art_id: "draft_a".into(),
            metric: "speedup".into(),
            lo: 1.0,
            hi: 1.0,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        },
    );

    let snap = mem.tick().expect("tick");
    assert_eq!(
        snap.artifact_statuses.get("draft_a").copied(),
        Some(0),
        "draft_a must remain Draft (status == 0)"
    );
    let failed_metrics: BTreeSet<&str> = snap
        .perf_slas_failed
        .iter()
        .map(|(m, _, _, _, _, _)| m.as_str())
        .collect();
    assert!(
        failed_metrics.contains("p95_ms") && failed_metrics.contains("speedup"),
        "expected both p95_ms and speedup in perf_slas_failed, got {:?}",
        snap.perf_slas_failed
    );
    let unmet_metrics: BTreeSet<&str> = snap
        .unmet_slas
        .iter()
        .map(|(m, _, _)| m.as_str())
        .collect();
    assert!(
        unmet_metrics.contains("p95_ms") && unmet_metrics.contains("speedup"),
        "expected both p95_ms and speedup in unmet_slas, got {:?}",
        snap.unmet_slas
    );

    let (rendered, rendered_mask) = snap.render_compact(1500);
    assert_eq!(rendered_mask & snap.session_hazards, snap.session_hazards);
    assert!(rendered.contains("## SLAs"), "expected ## SLAs in:\n{rendered}");
    assert!(rendered.contains("FAIL `p95_ms`"), "expected FAIL `p95_ms` in:\n{rendered}");
    assert!(rendered.contains("FAIL `speedup`"), "expected FAIL `speedup` in:\n{rendered}");
    assert!(rendered.contains("Unmet:"), "expected Unmet: in:\n{rendered}");
}

// ============================================================================
// 2. Real 235-Prefix Replay Comparison on q-fleet-egg (Read-Only)
// ============================================================================

#[test]
fn replay_q_fleet_235_prefixes_zero_starvation_and_v6_diagnostics() {
    let state_path = Path::new(Q_FLEET_STATE_PATH);
    assert!(
        state_path.exists(),
        "portable fixture missing: {Q_FLEET_STATE_PATH}"
    );

    // Strictly read-only read (no locks, no writes in q-fleet-egg)
    let raw = std::fs::read_to_string(state_path).expect("read q-fleet-egg state.jsonl");
    let events: Vec<V5Event> = raw
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(idx, l)| parse_v5_line(l.trim(), idx).expect("parse event"))
        .collect();
    assert_eq!(events.len(), 235, "expected 235 events in q-fleet-egg state.jsonl");

    let mut galois_violations = 0usize;
    let mut leaves_starvations = 0usize;
    let mut integrate_starvations = 0usize;
    let mut verify_starvations = 0usize;
    let mut max_rendered_chars = 0usize;
    let mut truncated_prefixes = 0usize;
    let mut non_truncated_prefixes = 0usize;

    let mut mem: Option<V5Memory> = None;

    for (idx0, ev) in events.iter().enumerate() {
        let k = idx0 + 1;
        match ev {
            V5Event::V4 {
                inner: UnifiedEvent::Init { root_idea },
            } => {
                mem = Some(V5Memory::new(root_idea.clone()));
            }
            other => {
                mem.as_mut()
                    .expect("Init must be first")
                    .apply(other.clone())
                    .unwrap_or_else(|e| panic!("apply failed at prefix k={k} (idx0={idx0}): {e}"));
            }
        }

        let snap = mem
            .as_ref()
            .unwrap()
            .tick()
            .unwrap_or_else(|e| panic!("tick failed at prefix k={k}: {e}"));
        let (rendered, rendered_mask) = snap.render_compact(1500);
        let char_len = rendered.chars().count();
        if char_len > max_rendered_chars {
            max_rendered_chars = char_len;
        }
        assert!(
            char_len <= 1500 && rendered.len() <= 1500,
            "prefix k={k} exceeded 1500 chars: chars={char_len}, bytes={}",
            rendered.len()
        );

        if rendered.ends_with("…(truncated)") {
            truncated_prefixes += 1;
        } else {
            non_truncated_prefixes += 1;
        }

        if (rendered_mask & snap.session_hazards) != snap.session_hazards {
            galois_violations += 1;
        }
        if !snap.frontier_refine_leaves.is_empty() && !rendered.contains("- leaves") {
            leaves_starvations += 1;
        }
        if !snap.frontier_integrate.is_empty() && !rendered.contains("- integrate") {
            integrate_starvations += 1;
        }
        if !snap.frontier.verify.is_empty() && !rendered.contains("- verify") {
            verify_starvations += 1;
        }

        // Checkpoint assertions on exact real q-fleet-egg prefixes:
        if matches!(k, 140 | 141 | 156) {
            let revise_line = rendered
                .lines()
                .find(|l| l.starts_with("- revise"))
                .unwrap_or_else(|| panic!("k={k}: expected - revise line in:\n{rendered}"));
            assert!(
                revise_line.chars().count() <= 220,
                "k={k}: revise line exceeded 220 chars: {}",
                revise_line.chars().count()
            );
            if !snap.frontier_refine_leaves.is_empty() {
                assert!(rendered.contains("- leaves"), "k={k}: leaves starved!");
            }
            if !snap.frontier_integrate.is_empty() {
                assert!(rendered.contains("- integrate"), "k={k}: integrate starved!");
            }
            if !snap.frontier.verify.is_empty() {
                assert!(rendered.contains("- verify"), "k={k}: verify starved!");
            }
            eprintln!(
                "[checkpoint k={k}] chars={char_len}, revise_len={}, leaves={}, integrate={}, verify={}",
                revise_line.chars().count(),
                snap.frontier_refine_leaves.len(),
                snap.frontier_integrate.len(),
                snap.frontier.verify.len()
            );
        }

        if matches!(k, 155 | 170 | 186) {
            assert!(
                !snap.perf_slas_failed.is_empty(),
                "k={k}: expected perf_slas_failed non-empty"
            );
            assert!(
                !snap.unmet_slas.is_empty(),
                "k={k}: expected unmet_slas non-empty"
            );
            assert!(
                rendered.contains("## SLAs") && rendered.contains("FAIL "),
                "k={k}: expected SLAs FAIL rendered in:\n{rendered}"
            );
            eprintln!(
                "[checkpoint k={k}] chars={char_len}, perf_slas_failed={}, unmet_slas={}",
                snap.perf_slas_failed.len(),
                snap.unmet_slas.len()
            );
        }

        if k == 213 {
            assert!(
                !snap.sig_mismatches.is_empty(),
                "k=213: expected sig_mismatches non-empty after art_cycle2_design"
            );
            assert_ne!(snap.session_hazards & 4, 0, "k=213: expected hazard bit 4");
            eprintln!(
                "[checkpoint k=213] chars={char_len}, sig_mismatches={:?}, hazards={:#08b}",
                snap.sig_mismatches, snap.session_hazards
            );
        }

        if k == 214 {
            let has_inactive_lease = snap
                .proto_errors
                .iter()
                .any(|(kind, _, _)| kind == "inactive-goal-lease");
            assert!(
                has_inactive_lease,
                "k=214: expected inactive-goal-lease in proto_errors, got {:?}",
                snap.proto_errors
            );
            assert_ne!(
                snap.session_hazards & 16,
                0,
                "k=214: expected hazard bit 16 set"
            );
            assert!(
                rendered.contains("inactive-goal-lease"),
                "k=214: expected inactive-goal-lease in render_compact(1500):\n{rendered}"
            );
            eprintln!(
                "[checkpoint k=214] chars={char_len}, proto_errors={:?}, hazards={:#08b}",
                snap.proto_errors, snap.session_hazards
            );
        }
    }

    eprintln!(
        "\n=== q-fleet-egg 235-Prefix Replay Summary ===\n\
         - Total prefixes tested       : {}\n\
         - Galois soundness violations : {}\n\
         - leaves starvation count     : {}\n\
         - integrate starvation count  : {}\n\
         - verify starvation count     : {}\n\
         - Max rendered char length    : {} (budget 1500)\n\
         - Truncated prefixes          : {}\n\
         - Non-truncated prefixes      : {}",
        events.len(),
        galois_violations,
        leaves_starvations,
        integrate_starvations,
        verify_starvations,
        max_rendered_chars,
        truncated_prefixes,
        non_truncated_prefixes
    );

    assert_eq!(galois_violations, 0, "Galois soundness violations must be 0");
    assert_eq!(leaves_starvations, 0, "leaves starvation count must be 0");
    assert_eq!(integrate_starvations, 0, "integrate starvation count must be 0");
    assert_eq!(verify_starvations, 0, "verify starvation count must be 0");
    assert!(max_rendered_chars <= 1500, "max rendered chars must be <= 1500");

    // ------------------------------------------------------------------------
    // Synthetic Augmentation A: SupersedePlan on prefix 0..=186 (fix_v2)
    // ------------------------------------------------------------------------
    let mut mem_aug_a = build_memory_from_events(&events[0..=186]).expect("prefix 0..=186");
    mem_aug_a
        .apply(V5Event::SupersedePlan {
            htn_id: "q_fleet_litellm_router".into(),
            old_plan_id: "plan_1".into(),
            new_plan_id: "fix_v2".into(),
        })
        .expect("SupersedePlan");
    let snap_aug_a = mem_aug_a.tick().expect("tick aug A");
    assert!(
        snap_aug_a.frontier.revise.is_empty(),
        "Aug A: Cycle-1 revise ghosts must vanish, got {:?}",
        snap_aug_a.frontier.revise
    );
    assert!(
        snap_aug_a.frontier_refine_leaves.is_empty(),
        "Aug A: Cycle-1 leaves must vanish, got {:?}",
        snap_aug_a.frontier_refine_leaves
    );
    let expected_explores = BTreeSet::from([
        "spread_algorithm".to_string(),
        "live_control_plane".to_string(),
        "honest_integration".to_string(),
    ]);
    assert_eq!(
        snap_aug_a.frontier.explore, expected_explores,
        "Aug A: only Cycle-2 explores should remain in frontier.explore"
    );
    eprintln!(
        "[Augmentation A (prefix 0..=186 + SupersedePlan)] revise={}, leaves={}, explore={:?}",
        snap_aug_a.frontier.revise.len(),
        snap_aug_a.frontier_refine_leaves.len(),
        snap_aug_a.frontier.explore
    );

    // ------------------------------------------------------------------------
    // Synthetic Augmentation B: RetractArtifact on prefix 0..=212 (art_cycle2_design)
    // ------------------------------------------------------------------------
    let mut mem_aug_b = build_memory_from_events(&events[0..=212]).expect("prefix 0..=212");
    let snap_aug_b_before = mem_aug_b.tick().expect("tick aug B before");
    assert!(
        !snap_aug_b_before.sig_mismatches.is_empty(),
        "Aug B: expected sig_mismatches before retract"
    );
    assert_ne!(snap_aug_b_before.session_hazards & 4, 0);

    mem_aug_b
        .apply(V5Event::RetractArtifact {
            art_id: "art_cycle2_design".into(),
            reason: "wrong codomain Report vs VerifiedRouter".into(),
        })
        .expect("RetractArtifact");
    let snap_aug_b_after = mem_aug_b.tick().expect("tick aug B after");
    assert!(
        snap_aug_b_after.sig_mismatches.is_empty(),
        "Aug B: expected sig_mismatches empty after retract, got {:?}",
        snap_aug_b_after.sig_mismatches
    );
    assert_eq!(
        snap_aug_b_after.session_hazards & 4,
        0,
        "Aug B: expected hazard bit 4 cleared after retract, got {:#08b}",
        snap_aug_b_after.session_hazards
    );
    eprintln!(
        "[Augmentation B (prefix 0..=212 + RetractArtifact)] sig_mismatches={}, hazards={:#08b}",
        snap_aug_b_after.sig_mismatches.len(),
        snap_aug_b_after.session_hazards
    );
}
