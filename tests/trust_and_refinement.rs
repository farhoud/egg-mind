//! Trust, provenance, facet taint, typed refinement e-graph, epistemics,
//! HTN coordination, OpenBestOf, and locked JSONL persistence tests (Planes 1–3)
//! running directly on the unified [`EggMind`] engine (`kernel/egg_mind.egg`).

use egg_mind::{
    parse_term, CheckKind, Dir, EggEvent, EggMind, Hyp, Polarity, Pred, RootStatus, TyExpr,
    UnifiedArtifact, UnifiedEvent, UnifiedGoal,
};

fn add_harness(m: &mut EggMind, id: &str) {
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: id.into(),
                author: "ci".into(),
                content_sha: format!("sha_{id}"),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
}

#[test]
fn test_end_to_end_trust_refinement_congruence_and_bestof() {
    let mut m = EggMind::new("anomaly_system_idea");
    add_harness(&mut m, "ci_harness");

    // 1. Define typed functorial contracts
    for (name, d, c) in [
        ("load", "Unit", "Raw"),
        ("clean", "Raw", "Clean"),
        ("score", "Clean", "Scored"),
        ("report", "Scored", "Report"),
        ("alerts", "Scored", "Alerts"),
        ("deploy", "Report", "Live"),
    ] {
        m.apply(
            UnifiedEvent::DefineSpec {
                name: name.into(),
                dom: TyExpr::parse(d),
                cod: TyExpr::parse(c),
            }
            .into(),
        )
        .unwrap();
    }

    let batch_term =
        parse_term("compose(spec:load, compose(spec:clean, compose(spec:score, spec:report)))")
            .unwrap();
    let stream_term = parse_term("compose(spec:clean, compose(spec:score, spec:alerts))").unwrap();
    let core_term = parse_term("compose(spec:clean, spec:score)").unwrap();
    let deploy_term = parse_term("spec:deploy").unwrap();

    m.apply(
        UnifiedEvent::WatchTerm {
            name: "batch".into(),
            term: batch_term.clone(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::WatchTerm {
            name: "stream".into(),
            term: stream_term.clone(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::SetSla {
            metric: "f1".into(),
            min_lo: 0.90,
            max_hi: 1.0,
        }
        .into(),
    )
    .unwrap();

    // Tick 0: Immutable HTN root -> frontier.decompose!
    let s0 = m.tick().unwrap();
    assert!(s0.frontier.decompose.contains("anomaly_system_idea"));

    // Tick 1: Dynamic HTN refinement: Explore -> OpenBestOf(Max, f1) -> WantDep(deploy, best_core)
    let plan = UnifiedGoal::then(
        UnifiedGoal::explore("eda_metrics"),
        UnifiedGoal::then(
            UnifiedGoal::open_best_of(Dir::Max, "f1", "best_core", "core_models"),
            UnifiedGoal::want_dep(deploy_term.clone(), "best_core"),
        ),
    );
    m.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "anomaly_system_idea".into(),
            plan_id: "p1".into(),
            subgoal: plan,
            support_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    assert!(m.tick().unwrap().frontier.explore.contains("eda_metrics"));

    // Complete & verify EDA
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "art_eda".into(),
                author: "ds_1".into(),
                content_sha: "sha_eda".into(),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "art_eda".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "art_eda".into(),
            kind: CheckKind::Critic,
            actor: "critic_1".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordExploreDone {
            topic: "eda_metrics".into(),
            report_art: "art_eda".into(),
        }
        .into(),
    )
    .unwrap();

    // Register Proven surrounding components (load, report, alerts)
    for (id, d, c, spec) in [
        ("load_v1", "Unit", "Raw", "spec:load"),
        ("report_v1", "Scored", "Report", "spec:report"),
        ("alerts_v1", "Scored", "Alerts", "spec:alerts"),
    ] {
        m.apply(
            UnifiedEvent::RegisterArtifact {
                record: UnifiedArtifact {
                    id: id.into(),
                    author: "eng_1".into(),
                    content_sha: format!("sha_{id}"),
                    dom: Some(TyExpr::parse(d)),
                    cod: Some(TyExpr::parse(c)),
                    implements: Some(parse_term(spec).unwrap()),
                    uses: vec![],
                    perf_metrics: vec![],
                },
            }
            .into(),
        )
        .unwrap();
        m.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.into(),
                kind: CheckKind::Mech,
                actor: "ci".into(),
                harness_art: "ci_harness".into(),
            }
            .into(),
        )
        .unwrap();
        m.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.into(),
                kind: CheckKind::Critic,
                actor: "critic_1".into(),
                harness_art: "ci_harness".into(),
            }
            .into(),
        )
        .unwrap();
    }

    // Add 2 competing OpenBestOf contenders for `core_term = compose(spec:clean, spec:score)`
    let sla = Pred::and(Pred::ge("f1", 0.90), Pred::lt("runtime_ms", 50.0));
    m.apply(
        UnifiedEvent::AddCandidate {
            choice: "core_models".into(),
            approach_id: "zscore".into(),
            subgoal: UnifiedGoal::require(core_term.clone(), "tag_zscore", sla.clone()),
            target_tag: "tag_zscore".into(),
            support_art: "art_eda".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::AddCandidate {
            choice: "core_models".into(),
            approach_id: "fused".into(),
            subgoal: UnifiedGoal::require(core_term.clone(), "tag_fused", sla.clone()),
            target_tag: "tag_fused".into(),
            support_art: "art_eda".into(),
        }
        .into(),
    )
    .unwrap();

    // Baseline zscore_v1: misses F1 SLA (0.857); self-verification by ds_1 MUST be rejected!
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "zscore_v1".into(),
                author: "ds_1".into(),
                content_sha: "sha_zs".into(),
                dom: Some(TyExpr::parse("Raw")),
                cod: Some(TyExpr::parse("Scored")),
                implements: Some(core_term.clone()),
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "zscore_v1".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    // Self-verification attempt -> stays at status=1 (Tested), NOT 2 (Proven)!
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "zscore_v1".into(),
            kind: CheckKind::Critic,
            actor: "ds_1".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordEvalPerf {
            art_id: "zscore_v1".into(),
            metric: "f1".into(),
            lo: 0.857,
            hi: 0.857,
            actor: "critic_1".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();

    let s2 = m.tick().unwrap();
    assert_eq!(s2.artifact_statuses["zscore_v1"], 1); // Earned Tested, blocked self-Proven!
    assert_eq!(s2.watched_terms["batch"].status, 1);
    assert_eq!(s2.watched_terms["stream"].status, 1); // Congruence propagated Tested to sibling!
    assert!(s2.perf_slas_failed.iter().any(|x| x.3 == "zscore_v1"));

    // Fused upgraded model: Proven (mech + independent critic), F1=0.98, runtime=11ms!
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "fused_v2".into(),
                author: "ds_2".into(),
                content_sha: "sha_fv2".into(),
                dom: Some(TyExpr::parse("Raw")),
                cod: Some(TyExpr::parse("Scored")),
                implements: Some(core_term.clone()),
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "fused_v2".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "fused_v2".into(),
            kind: CheckKind::Critic,
            actor: "critic_1".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordEvalPerf {
            art_id: "fused_v2".into(),
            metric: "f1".into(),
            lo: 0.98,
            hi: 0.98,
            actor: "critic_1".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordEvalPerf {
            art_id: "fused_v2".into(),
            metric: "runtime_ms".into(),
            lo: 10.5,
            hi: 11.7,
            actor: "critic_1".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::CloseChoice {
            choice: "core_models".into(),
        }
        .into(),
    )
    .unwrap();

    let s3 = m.tick().unwrap();
    // ZERO false contradiction between zscore_v1 (0.857) and fused_v2 (0.98) in the same Spec e-class!
    assert!(s3.contradicted_terms.is_empty());
    assert!(s3.perf_contradicted.is_empty());
    // Both batch AND sibling stream retroactively upgraded to Proven(fused_v2)!
    assert_eq!(s3.watched_terms["batch"].status, 2);
    assert_eq!(
        s3.watched_terms["batch"].extracted_plan,
        "(Compose (Proven \"load_v1\") (Compose (Proven \"fused_v2\") (Proven \"report_v1\")))"
    );
    assert_eq!(
        s3.watched_terms["stream"].extracted_plan,
        "(Compose (Proven \"fused_v2\") (Proven \"alerts_v1\"))"
    );
    // OpenBestOf bound fused_v2 to slot `best_core`!
    assert_eq!(
        s3.selected_winners.get("best_core").map(String::as_str),
        Some("fused_v2")
    );
    assert!(s3.unmet_slas.is_empty());

    // Final WantDep(deploy, best_core): must use `fused_v2`!
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "deploy_v1".into(),
                author: "eng_2".into(),
                content_sha: "sha_dep".into(),
                dom: Some(TyExpr::parse("Report")),
                cod: Some(TyExpr::parse("Live")),
                implements: Some(deploy_term),
                uses: vec![("fused_v2".into(), "*".into())],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "deploy_v1".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "deploy_v1".into(),
            kind: CheckKind::Critic,
            actor: "critic_1".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();

    let s4 = m.tick().unwrap();
    assert_eq!(s4.root_status, RootStatus::Done);
    println!("Unified EggMind end-to-end tick saturated in {:.2} ms", s4.elapsed_ms);
}

#[test]
fn test_cross_layer_taint_demotes_proven_term_back_to_spec() {
    let mut m = EggMind::new("taint_idea");
    add_harness(&mut m, "eval_harness_v1");

    m.apply(
        UnifiedEvent::DefineSpec {
            name: "model".into(),
            dom: TyExpr::parse("Raw"),
            cod: TyExpr::parse("Scored"),
        }
        .into(),
    )
    .unwrap();
    let model_term = parse_term("spec:model").unwrap();
    m.apply(
        UnifiedEvent::WatchTerm {
            name: "m".into(),
            term: model_term.clone(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "taint_idea".into(),
            plan_id: "p1".into(),
            subgoal: UnifiedGoal::refine(model_term.clone()),
            support_art: "eval_harness_v1".into(),
        }
        .into(),
    )
    .unwrap();

    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "model_a".into(),
                author: "ds".into(),
                content_sha: "sha_ma".into(),
                dom: Some(TyExpr::parse("Raw")),
                cod: Some(TyExpr::parse("Scored")),
                implements: Some(model_term),
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "model_a".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "eval_harness_v1".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "model_a".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "eval_harness_v1".into(),
        }
        .into(),
    )
    .unwrap();

    let s1 = m.tick().unwrap();
    assert_eq!(s1.root_status, RootStatus::Done);
    assert_eq!(s1.watched_terms["m"].extracted_plan, "(Proven \"model_a\")");

    // Flag eval_harness_v1 flawed -> earned trust drops to 0 -> Proven reverts straight back to Spec!
    m.apply(
        UnifiedEvent::FlagFlaw {
            art_id: "eval_harness_v1".into(),
            facet: "*".into(),
            reason: "target leakage".into(),
        }
        .into(),
    )
    .unwrap();

    let s2 = m.tick().unwrap();
    assert_eq!(s2.root_status, RootStatus::Active);
    assert_eq!(s2.artifact_statuses["model_a"], 0);
    assert_eq!(s2.watched_terms["m"].status, 0);
    assert_eq!(s2.watched_terms["m"].extracted_plan, "(Spec (Atom \"model\"))");
}

#[test]
fn test_extensional_commutation_falsification_and_recovery() {
    let mut m = EggMind::new("commute_idea");
    add_harness(&mut m, "ci");
    for s in ["dedup", "clip"] {
        m.apply(
            UnifiedEvent::DefineSpec {
                name: s.into(),
                dom: TyExpr::parse("Rows"),
                cod: TyExpr::parse("Rows"),
            }
            .into(),
        )
        .unwrap();
    }
    let t_dc = parse_term("compose(spec:dedup, spec:clip)").unwrap();
    let t_cd = parse_term("compose(spec:clip, spec:dedup)").unwrap();
    m.apply(
        UnifiedEvent::WatchTerm {
            name: "dc".into(),
            term: t_dc.clone(),
        }
        .into(),
    )
    .unwrap();

    m.apply(
        UnifiedEvent::AssumeCommute {
            a: parse_term("spec:dedup").unwrap(),
            b: parse_term("spec:clip").unwrap(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::ObserveExtInterval {
            term: t_dc,
            metric: "clipped_max".into(),
            lo: 74.8,
            hi: 74.9,
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::ObserveExtInterval {
            term: t_cd,
            metric: "clipped_max".into(),
            lo: 84.4,
            hi: 84.5,
        }
        .into(),
    )
    .unwrap();

    let s1 = m.tick().unwrap();
    assert!(s1.watched_terms["dc"].epistemic_bad);
    assert!(!s1.suspect_commutes.is_empty());

    // Drop the falsified commutation assumption -> recovers cleanly!
    m.apply(
        UnifiedEvent::DropCommute {
            a: parse_term("spec:dedup").unwrap(),
            b: parse_term("spec:clip").unwrap(),
        }
        .into(),
    )
    .unwrap();
    let s2 = m.tick().unwrap();
    assert!(!s2.watched_terms["dc"].epistemic_bad);
    assert!(s2.suspect_commutes.is_empty());
}

#[test]
fn test_typed_contracts_fallback_and_canonical_leasing() {
    let mut m = EggMind::new("contract_idea");
    add_harness(&mut m, "ci");
    m.apply(
        UnifiedEvent::DefineSpec {
            name: "a".into(),
            dom: TyExpr::parse("A"),
            cod: TyExpr::parse("B"),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::DefineSpec {
            name: "bad_b".into(),
            dom: TyExpr::parse("C"),
            cod: TyExpr::parse("D"),
        }
        .into(),
    )
    .unwrap();
    let bad_compose = parse_term("compose(spec:a, spec:bad_b)").unwrap();
    m.apply(
        UnifiedEvent::WatchTerm {
            name: "bad".into(),
            term: bad_compose,
        }
        .into(),
    )
    .unwrap();

    // Primary gated by hyp -> Fallback to RefineTerm(spec:a)
    let h = Hyp::scoped("fast_path", "global");
    let g_a = UnifiedGoal::refine(parse_term("spec:a").unwrap());
    let plan = UnifiedGoal::fallback(UnifiedGoal::gate(h.clone(), 2), g_a.clone());
    m.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "contract_idea".into(),
            plan_id: "p1".into(),
            subgoal: plan,
            support_art: "ci".into(),
        }
        .into(),
    )
    .unwrap();

    let s1 = m.tick().unwrap();
    assert!(!s1.type_errors.is_empty());
    assert!(!s1.watched_terms["bad"].well_typed);
    assert!(s1.frontier.refine_terms.is_empty()); // Lazy Fallback hasn't activated spec:a yet!

    // Refute hyp -> Fallback activates spec:a!
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "ref_art".into(),
                author: "ds".into(),
                content_sha: "sha_r".into(),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "ref_art".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "ref_art".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordEvidence {
            ev_id: "ev1".into(),
            hyp: h,
            polarity: Polarity::Refutes,
            tier: 2,
            art_id: "ref_art".into(),
            facet: "*".into(),
            run_id: None,
            seed: None,
            split_hash: None,
        }
        .into(),
    )
    .unwrap();

    let s2 = m.tick().unwrap();
    assert!(s2.frontier.refine_terms.contains("(Spec (Atom \"a\"))"));

    // Leasing suppresses frontier-refine AND two workers leasing the same Goal flags lease_conflict!
    m.apply(
        UnifiedEvent::AssignWorker {
            worker_id: "w1".into(),
            goal: g_a.clone(),
        }
        .into(),
    )
    .unwrap();
    assert!(m.tick().unwrap().frontier.refine_terms.is_empty());

    m.apply(
        UnifiedEvent::AssignWorker {
            worker_id: "w2".into(),
            goal: g_a,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(m.tick().unwrap().lease_conflicts.len(), 1);
}

#[test]
fn test_concurrent_locked_jsonl_appends() {
    use std::sync::Arc;
    use std::thread;

    let tmp = std::env::temp_dir().join(format!(
        "egg_mind_lock_test_{}.jsonl",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&tmp);
    EggMind::append_batch_jsonl(
        &tmp,
        &[EggEvent::from(UnifiedEvent::Init {
            root_idea: "concurrent_swarm".into(),
        })],
    )
    .unwrap();

    let path = Arc::new(tmp.clone());
    let mut handles = Vec::new();
    for i in 0..16 {
        let p = Arc::clone(&path);
        handles.push(thread::spawn(move || {
            EggMind::append_jsonl(
                &p,
                &EggEvent::from(UnifiedEvent::RegisterArtifact {
                    record: UnifiedArtifact {
                        id: format!("worker_art_{i:02}"),
                        author: format!("worker_{i}"),
                        content_sha: format!("sha_{i}"),
                        dom: None,
                        cod: None,
                        implements: None,
                        uses: vec![],
                        perf_metrics: vec![],
                    },
                }),
            )
            .unwrap();
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    let loaded = EggMind::load_jsonl(&tmp).unwrap();
    assert_eq!(loaded.base.artifacts.len(), 16);
    let _ = std::fs::remove_file(&tmp);
    let _ = std::fs::remove_file(format!("{}.lock", tmp.display()));
}

#[test]
fn test_explore_critic_only_verification_and_cycle_rejection() {
    let mut m = EggMind::new("design_idea");
    add_harness(&mut m, "ci_harness");

    // Self-recursive refinement and candidate MUST be rejected immediately
    let err_htn = m
        .apply(
            UnifiedEvent::AddRefinement {
                htn_id: "design_idea".into(),
                plan_id: "bad".into(),
                subgoal: UnifiedGoal::htn("design_idea"),
                support_art: "ci_harness".into(),
            }
            .into(),
        )
        .unwrap_err();
    assert!(err_htn.contains("self-recursive"));

    let err_choice = m
        .apply(
            UnifiedEvent::AddCandidate {
                choice: "best_arch".into(),
                approach_id: "loop".into(),
                subgoal: UnifiedGoal::open_best_of(Dir::Max, "score", "slot", "best_arch"),
                target_tag: "loop".into(),
                support_art: "ci_harness".into(),
            }
            .into(),
        )
        .unwrap_err();
    assert!(err_choice.contains("self-recursive"));

    // Explore workflow
    m.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "design_idea".into(),
            plan_id: "p1".into(),
            subgoal: UnifiedGoal::explore("designs"),
            support_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();

    // Explorer submits a design report (no unit tests / mech check!) and marks explore_done
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "design_report_v1".into(),
                author: "explorer".into(),
                content_sha: "sha_dr1".into(),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordExploreDone {
            topic: "designs".into(),
            report_art: "design_report_v1".into(),
        }
        .into(),
    )
    .unwrap();

    // Before critic signs off, design_report_v1 is surfaced in frontier.verify!
    let s1 = m.tick().unwrap();
    assert_eq!(s1.root_status, RootStatus::Active);
    assert!(
        s1.frontier
            .verify
            .contains(&("design_report_v1".into(), "(Explore \"designs\")".into())),
        "unverified explore report should appear in frontier.verify: {:?}",
        s1.frontier.verify
    );

    // Self-approval by explorer MUST NOT close Explore!
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "design_report_v1".into(),
            kind: CheckKind::Critic,
            actor: "explorer".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(m.tick().unwrap().root_status, RootStatus::Active);

    // Independent critic (WITHOUT needing a unit-test `mech` pass) closes Explore -> Done!
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "design_report_v1".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    let s2 = m.tick().unwrap();
    assert_eq!(s2.root_status, RootStatus::Done);
    assert!(s2.frontier.verify.is_empty());
}

#[test]
fn test_tick_json_serialization_self_perf_isolation_uncap_and_missing_checks() {
    let mut m = EggMind::new("hardening_idea");
    add_harness(&mut m, "ci_harness");
    m.apply(
        UnifiedEvent::DefineSpec {
            name: "engine".into(),
            dom: TyExpr::parse("Unit"),
            cod: TyExpr::parse("VerifiedEngine"),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::SetSla {
            metric: "tick_ms".into(),
            min_lo: 0.0,
            max_hi: 50.0,
        }
        .into(),
    )
    .unwrap();

    let goal = UnifiedGoal::refine(parse_term("spec:engine").unwrap());
    m.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "hardening_idea".into(),
            plan_id: "p1".into(),
            subgoal: goal.clone(),
            support_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();

    // Builder submits draft with self-reported tick_ms=[1.14, 1.168]
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "eng_v1".into(),
                author: "builder".into(),
                content_sha: "sha_e1".into(),
                dom: Some(TyExpr::parse("Unit")),
                cod: Some(TyExpr::parse("VerifiedEngine")),
                implements: Some(parse_term("spec:engine").unwrap()),
                uses: vec![],
                perf_metrics: vec![("tick_ms".into(), 1.14, 1.168)],
            },
        }
        .into(),
    )
    .unwrap();
    // Evidence populates hyp_tiers — tick JSON serialization MUST NOT panic!
    m.apply(
        UnifiedEvent::RecordEvidence {
            ev_id: "ev1".into(),
            hyp: Hyp::scoped("fast_enough", "global"),
            polarity: Polarity::Supports,
            tier: 1,
            art_id: "eng_v1".into(),
            facet: "*".into(),
            run_id: None,
            seed: None,
            split_hash: None,
        }
        .into(),
    )
    .unwrap();

    // Critic measures tick_ms=[1.24, 1.24] (disjoint from builder self-report!) and passes Critic ONLY
    m.apply(
        UnifiedEvent::RecordEvalPerf {
            art_id: "eng_v1".into(),
            metric: "tick_ms".into(),
            lo: 1.24,
            hi: 1.24,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "eng_v1".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();

    let s1 = m.tick().unwrap();
    // 1. JSON serialization succeeds with populated hyp_tiers
    let json = serde_json::to_string(&s1).expect("EggSnapshot must serialize to JSON");
    assert!(json.contains("fast_enough@global"));
    // 2. NO false perf_contradicted between self-reported perf_metrics and critic eval_perf!
    assert!(s1.perf_contradicted.is_empty());
    // 3. Missing check is surfaced clearly as "mech" (critic passed, mech missing!)
    assert_eq!(
        s1.verify_missing_checks.get("eng_v1").map(String::as_str),
        Some("mech")
    );

    // 4. CapBranch + UncapBranch recovers cleanly
    m.apply(UnifiedEvent::CapBranch { goal: goal.clone() }.into())
        .unwrap();
    assert_eq!(m.tick().unwrap().root_status, RootStatus::Active);
    m.apply(UnifiedEvent::UncapBranch { goal }.into()).unwrap();

    // 5. Adding Mech pass completes Proven + SLA + Root = Done!
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "eng_v1".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    let s2 = m.tick().unwrap();
    assert_eq!(s2.root_status, RootStatus::Done);
    assert!(s2.unmet_slas.is_empty());
}

#[test]
fn test_stale_proven_fallback_and_fresh_extraction_flip() {
    let mut m = EggMind::new("freshness_idea");
    add_harness(&mut m, "ci_harness");
    m.apply(
        UnifiedEvent::DefineSpec {
            name: "engine".into(),
            dom: TyExpr::parse("Unit"),
            cod: TyExpr::parse("Engine"),
        }
        .into(),
    )
    .unwrap();
    let spec = parse_term("spec:engine").unwrap();
    m.apply(
        UnifiedEvent::WatchTerm {
            name: "eng".into(),
            term: spec.clone(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "freshness_idea".into(),
            plan_id: "p1".into(),
            subgoal: UnifiedGoal::refine(spec.clone()),
            support_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();

    // v1 becomes Proven -> extracts as (Proven "eng_v1")
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "eng_v1".into(),
                author: "builder".into(),
                content_sha: "sha_1".into(),
                dom: Some(TyExpr::parse("Unit")),
                cod: Some(TyExpr::parse("Engine")),
                implements: Some(spec.clone()),
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "eng_v1".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "eng_v1".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    let s1 = m.tick().unwrap();
    assert_eq!(s1.watched_terms["eng"].extracted_plan, "(Proven \"eng_v1\")");

    // Non-breaking supersede by v2 (only Tested so far):
    // stays status=2 / Done, extracts (StaleProven "eng_v1") as safe fallback!
    m.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "eng_v2".into(),
                author: "builder".into(),
                content_sha: "sha_2".into(),
                dom: Some(TyExpr::parse("Unit")),
                cod: Some(TyExpr::parse("Engine")),
                implements: Some(spec),
                uses: vec![("eng_v1".into(), "*".into())],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::SupersedeArtifact {
            old_art: "eng_v1".into(),
            new_art: "eng_v2".into(),
            breaking: false,
        }
        .into(),
    )
    .unwrap();
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "eng_v2".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    let s2 = m.tick().unwrap();
    assert_eq!(s2.root_status, RootStatus::Done);
    assert_eq!(
        s2.watched_terms["eng"].extracted_plan,
        "(StaleProven \"eng_v1\")"
    );

    // Once v2 earns Critic -> Proven (cost 3 < StaleProven cost 8), extraction flips deterministically to v2!
    m.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "eng_v2".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    let s3 = m.tick().unwrap();
    assert_eq!(s3.root_status, RootStatus::Done);
    assert_eq!(s3.watched_terms["eng"].extracted_plan, "(Proven \"eng_v2\")");
}
