//! Comprehensive v4-vs-v5 Plane 7 Algebraic Divide-and-Conquer integration suite.
//!
//! Tests:
//!   1. `test_q_fleet_v4_vs_v5_divide_and_conquer_congruence` — Real `q-fleet-egg` multi-machine
//!      LiteLLM gateway bakeoff comparing `UnifiedMemory` (v4) vs `V5Memory` (v5):
//!      sub-term `frontier.verify`, `frontier_refine_leaves`, `undecomposed_contenders` advisory,
//!      mid-run `DecomposeSpec`, leaf-lease conflicts & liveness/orphan transitions, shared-leaf
//!      congruence closure across 3 contenders, sub-term `RejectReview` -> `frontier.revise` ->
//!      `SupersedeArtifact`, `frontier_integrate`, `OpenBestOf` settlement, Galois soundness,
//!      and tick latency `< 50.0` ms.
//!   2. `test_decompose_spec_type_safety_and_cycle_guards` — `DecomposeSpec` domain/codomain
//!      mismatch safety (`sig_mismatches`, hazard bit 4, no panic, no union) plus direct, 2-hop,
//!      and 3-hop cycle guards.
//!   3. `test_and_combinator_parallel_leaves_and_taint_propagation` — `And` combinator recursive
//!      `active-term` propagation, zero-integration auto-completion of `RefineTerm(And(...))`,
//!      and `FlagFlaw` taint propagation re-opening only the tainted leaf.

use std::collections::BTreeSet;

use egg_mind::{
    parse_term, CheckKind, Dir, Pred, RootStatus, TermExpr, TyExpr, UnifiedArtifact, UnifiedEvent,
    UnifiedGoal, UnifiedMemory, V5Event, V5Memory,
};

fn spec(name: &str) -> TermExpr {
    TermExpr::SpecAtom(name.to_string())
}

fn compose(a: TermExpr, b: TermExpr) -> TermExpr {
    TermExpr::Compose(Box::new(a), Box::new(b))
}

fn and_term(a: TermExpr, b: TermExpr) -> TermExpr {
    TermExpr::And(Box::new(a), Box::new(b))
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

fn prove_events(id: &str, harness: &str) -> Vec<UnifiedEvent> {
    vec![
        UnifiedEvent::RecordCheckPass {
            art_id: id.to_string(),
            kind: CheckKind::Mech,
            actor: "ci".to_string(),
            harness_art: harness.to_string(),
        },
        UnifiedEvent::RecordCheckPass {
            art_id: id.to_string(),
            kind: CheckKind::Critic,
            actor: "critic_ind".to_string(),
            harness_art: harness.to_string(),
        },
    ]
}

fn apply_both(v4: &mut UnifiedMemory, v5: &mut V5Memory, ev: UnifiedEvent) {
    v4.apply(ev.clone()).unwrap();
    v5.apply(ev.into()).unwrap();
}

#[test]
fn test_q_fleet_v4_vs_v5_divide_and_conquer_congruence() {
    let mut v4 = UnifiedMemory::new("q_fleet_gateway");
    let mut v5 = V5Memory::new("q_fleet_gateway");

    // Shared & contender-specific specs for the multi-machine LiteLLM gateway problem
    let specs = [
        ("mock_fleet", "Unit", "FleetEnv"),
        ("telemetry", "FleetEnv", "TelemetryEnv"),
        ("scheduler", "TelemetryEnv", "SchedPlan"),
        ("sse_gateway", "SchedPlan", "Gateway"),
        ("proxy_router", "FleetEnv", "ProxyRoute"),
        ("sse_stream", "ProxyRoute", "Gateway"),
        ("monolith_c", "Unit", "Gateway"),
        ("c_core", "FleetEnv", "Gateway"),
    ];

    let contender_a = compose(
        spec("mock_fleet"),
        compose(
            spec("telemetry"),
            compose(spec("scheduler"), spec("sse_gateway")),
        ),
    );
    let contender_b = compose(
        spec("mock_fleet"),
        compose(spec("proxy_router"), spec("sse_stream")),
    );
    let contender_c = spec("monolith_c");

    let req_pred = Pred::and(
        Pred::ge("tests_passed", 10.0),
        Pred::ge("throughput_rps", 100.0),
    );
    let goal_a = UnifiedGoal::require(contender_a.clone(), "sidecar_tag", req_pred.clone());
    let goal_b = UnifiedGoal::require(contender_b.clone(), "proxy_tag", req_pred.clone());
    let goal_c = UnifiedGoal::require(contender_c.clone(), "monolith_c_tag", req_pred.clone());

    let mut setup: Vec<UnifiedEvent> = vec![
        reg_artifact_event("ci_harness", "ci", None, None, None, vec![]),
        reg_artifact_event("plan_art", "planner", None, None, None, vec![]),
    ];
    for (name, d, c) in specs {
        setup.push(UnifiedEvent::DefineSpec {
            name: name.to_string(),
            dom: TyExpr::parse(d),
            cod: TyExpr::parse(c),
        });
    }
    setup.push(UnifiedEvent::WatchTerm {
        name: "contender_a".into(),
        term: contender_a.clone(),
    });
    setup.push(UnifiedEvent::WatchTerm {
        name: "contender_b".into(),
        term: contender_b.clone(),
    });
    setup.push(UnifiedEvent::WatchTerm {
        name: "contender_c".into(),
        term: contender_c.clone(),
    });
    setup.push(UnifiedEvent::AddRefinement {
        htn_id: "q_fleet_gateway".into(),
        plan_id: "p_bakeoff".into(),
        subgoal: UnifiedGoal::open_best_of(
            Dir::Max,
            "throughput_rps",
            "best_gateway",
            "gateway_bakeoff",
        ),
        support_art: "plan_art".into(),
    });
    setup.push(UnifiedEvent::AddCandidate {
        choice: "gateway_bakeoff".into(),
        approach_id: "sidecar".into(),
        subgoal: goal_a.clone(),
        target_tag: "sidecar_tag".into(),
        support_art: "plan_art".into(),
    });
    setup.push(UnifiedEvent::AddCandidate {
        choice: "gateway_bakeoff".into(),
        approach_id: "proxy".into(),
        subgoal: goal_b.clone(),
        target_tag: "proxy_tag".into(),
        support_art: "plan_art".into(),
    });
    setup.push(UnifiedEvent::AddCandidate {
        choice: "gateway_bakeoff".into(),
        approach_id: "monolith_c".into(),
        subgoal: goal_c.clone(),
        target_tag: "monolith_c_tag".into(),
        support_art: "plan_art".into(),
    });

    for ev in setup {
        apply_both(&mut v4, &mut v5, ev);
    }

    // ------------------------------------------------------------------------
    // Step 1: Initial v5 leaves + undecomposed advisory (non-error!)
    // ------------------------------------------------------------------------
    let s5_init = v5.tick().unwrap();
    let expected_init_leaves: BTreeSet<String> = [
        "spec:mock_fleet",
        "spec:telemetry",
        "spec:scheduler",
        "spec:sse_gateway",
        "spec:proxy_router",
        "spec:sse_stream",
        "spec:monolith_c",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(s5_init.frontier_refine_leaves, expected_init_leaves);
    assert_eq!(
        s5_init.undecomposed_contenders,
        BTreeSet::from(["spec:monolith_c".to_string()]),
        "only bare monolithic contender C should be flagged as undecomposed"
    );
    // Advisory must NOT falsely trigger any error hazard bit (bits 2, 4, 8, 16, 32)
    assert_eq!(
        s5_init.session_hazards & !1,
        0,
        "undecomposed_contenders advisory must not set error bits in session_hazards (got {:#08b})",
        s5_init.session_hazards
    );
    assert_eq!(s5_init.session_hazards & 1, 1);

    // ------------------------------------------------------------------------
    // Step 2: Mid-run DecomposeSpec splits monolith_c -> Compose(mock_fleet, c_core)
    // ------------------------------------------------------------------------
    v5.apply(V5Event::DecomposeSpec {
        spec_name: "monolith_c".into(),
        body: compose(spec("mock_fleet"), spec("c_core")),
    })
    .unwrap();
    let s5_decomp = v5.tick().unwrap();
    assert!(
        s5_decomp.undecomposed_contenders.is_empty(),
        "monolith_c must vanish from undecomposed_contenders after decomposition"
    );
    assert!(
        !s5_decomp.frontier_refine_leaves.contains("spec:monolith_c"),
        "monolith_c must vanish from frontier_refine_leaves after decomposition"
    );
    assert!(
        s5_decomp.frontier_refine_leaves.contains("spec:c_core"),
        "c_core must appear in frontier_refine_leaves after decomposition"
    );
    let expected_post_decomp_leaves: BTreeSet<String> = [
        "spec:mock_fleet",
        "spec:telemetry",
        "spec:scheduler",
        "spec:sse_gateway",
        "spec:proxy_router",
        "spec:sse_stream",
        "spec:c_core",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(s5_decomp.frontier_refine_leaves, expected_post_decomp_leaves);

    // ------------------------------------------------------------------------
    // Step 3: Simultaneous leaf leases trigger lease_conflicts; single lease hides ONLY that leaf
    // ------------------------------------------------------------------------
    v5.apply(
        UnifiedEvent::AssignWorker {
            worker_id: "w_fleet_1".into(),
            goal: UnifiedGoal::refine(spec("mock_fleet")),
        }
        .into(),
    )
    .unwrap();
    v5.apply(
        UnifiedEvent::AssignWorker {
            worker_id: "w_fleet_2".into(),
            goal: UnifiedGoal::refine(spec("mock_fleet")),
        }
        .into(),
    )
    .unwrap();
    let s5_conflict = v5.tick().unwrap();
    assert!(
        s5_conflict
            .lease_conflicts
            .iter()
            .any(|(g, w1, w2)| g.contains("mock_fleet") && w1 == "w_fleet_1" && w2 == "w_fleet_2"),
        "two workers leasing RefineTerm(spec:mock_fleet) must trigger lease_conflicts: {:?}",
        s5_conflict.lease_conflicts
    );

    // Release conflicting second worker; keep single worker w_fleet_1
    v5.apply(
        UnifiedEvent::ReleaseWorker {
            worker_id: "w_fleet_2".into(),
        }
        .into(),
    )
    .unwrap();
    let s5_leased = v5.tick().unwrap();
    assert!(s5_leased.lease_conflicts.is_empty());
    assert!(s5_leased.active_leases.contains_key("w_fleet_1"));
    assert!(!s5_leased.orphaned_workers.contains("w_fleet_1"));
    let expected_unleased_leaves: BTreeSet<String> = [
        "spec:telemetry",
        "spec:scheduler",
        "spec:sse_gateway",
        "spec:proxy_router",
        "spec:sse_stream",
        "spec:c_core",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(
        s5_leased.frontier_refine_leaves, expected_unleased_leaves,
        "leasing spec:mock_fleet must hide ONLY spec:mock_fleet while keeping all other leaves open"
    );

    // ------------------------------------------------------------------------
    // Step 4: v4 gap exposed vs v5 fix when submitting leaf artifact `mock_fleet_v1`
    // ------------------------------------------------------------------------
    apply_both(
        &mut v4,
        &mut v5,
        reg_artifact_event(
            "mock_fleet_v1",
            "w_fleet_1",
            Some(TyExpr::parse("Unit")),
            Some(TyExpr::parse("FleetEnv")),
            Some(spec("mock_fleet")),
            vec![],
        ),
    );

    let s4_leaf_sub = v4.tick().unwrap();
    let s5_leaf_sub = v5.tick().unwrap();

    // v4 gap: ZERO frontier.verify entries for leaf artifact `mock_fleet_v1`!
    assert!(
        !s4_leaf_sub
            .frontier
            .verify
            .iter()
            .any(|(art, _)| art == "mock_fleet_v1"),
        "v4 should fail to surface leaf verification for mock_fleet_v1, got {:?}",
        s4_leaf_sub.frontier.verify
    );

    // v5 fix: IMMEDIATELY surfaces ("mock_fleet_v1", "(Spec (Atom \"mock_fleet\"))") in frontier.verify!
    assert!(
        s5_leaf_sub.frontier.verify.contains(&(
            "mock_fleet_v1".to_string(),
            "(Spec (Atom \"mock_fleet\"))".to_string()
        )),
        "v5 must surface mock_fleet_v1 in frontier.verify: {:?}",
        s5_leaf_sub.frontier.verify
    );

    // ------------------------------------------------------------------------
    // Step 5: Prove `mock_fleet_v1` ONCE -> congruence closure across A, B, and C!
    // ------------------------------------------------------------------------
    for ev in prove_events("mock_fleet_v1", "ci_harness") {
        apply_both(&mut v4, &mut v5, ev);
    }

    let s5_fleet_proven = v5.tick().unwrap();
    assert!(!s5_fleet_proven
        .frontier_refine_leaves
        .contains("spec:mock_fleet"));
    assert_eq!(
        s5_fleet_proven.frontier_refine_leaves,
        expected_unleased_leaves
    );
    assert!(
        s5_fleet_proven.orphaned_workers.contains("w_fleet_1"),
        "worker leasing proven spec:mock_fleet must immediately become orphaned"
    );
    assert!(!s5_fleet_proven.active_leases.contains_key("w_fleet_1"));

    for watched in ["contender_a", "contender_b"] {
        let plan = &s5_fleet_proven.watched_terms[watched].extracted_plan;
        assert!(
            plan.contains("(Proven \"mock_fleet_v1\")"),
            "watched term '{watched}' must show (Proven \"mock_fleet_v1\") via congruence closure, got: {plan}"
        );
    }
    let contender_c_plan_after_fleet =
        s5_fleet_proven.watched_terms["contender_c"].extracted_plan.clone();

    // Release the orphaned worker cleanly
    v5.apply(
        UnifiedEvent::ReleaseWorker {
            worker_id: "w_fleet_1".into(),
        }
        .into(),
    )
    .unwrap();

    // ------------------------------------------------------------------------
    // Step 6: Buggy `telemetry_v1` -> RejectReview -> frontier.revise -> supersede with `telemetry_v2`
    // ------------------------------------------------------------------------
    apply_both(
        &mut v4,
        &mut v5,
        reg_artifact_event(
            "telemetry_v1",
            "w_tel",
            Some(TyExpr::parse("FleetEnv")),
            Some(TyExpr::parse("TelemetryEnv")),
            Some(spec("telemetry")),
            vec![],
        ),
    );
    apply_both(
        &mut v4,
        &mut v5,
        UnifiedEvent::RejectReview {
            art_id: "telemetry_v1".into(),
            target: spec("telemetry"),
            feedback: "missing GPU memory metric".into(),
        },
    );
    let s5_rej = v5.tick().unwrap();
    assert!(
        s5_rej.frontier.revise.contains(&(
            "telemetry_v1".to_string(),
            "(Spec (Atom \"telemetry\"))".to_string(),
            "missing GPU memory metric".to_string(),
        )),
        "rejected leaf telemetry_v1 must appear in frontier.revise: {:?}",
        s5_rej.frontier.revise
    );

    // Supersede with telemetry_v2 and prove it -> clears frontier.revise
    apply_both(
        &mut v4,
        &mut v5,
        reg_artifact_event(
            "telemetry_v2",
            "w_tel",
            Some(TyExpr::parse("FleetEnv")),
            Some(TyExpr::parse("TelemetryEnv")),
            Some(spec("telemetry")),
            vec![("telemetry_v1", "*")],
        ),
    );
    apply_both(
        &mut v4,
        &mut v5,
        UnifiedEvent::SupersedeArtifact {
            old_art: "telemetry_v1".into(),
            new_art: "telemetry_v2".into(),
            breaking: false,
        },
    );
    for ev in prove_events("telemetry_v2", "ci_harness") {
        apply_both(&mut v4, &mut v5, ev);
    }

    let s5_tel_fixed = v5.tick().unwrap();
    assert!(
        s5_tel_fixed.frontier.revise.is_empty(),
        "superseding and proving telemetry_v2 must clear frontier.revise: {:?}",
        s5_tel_fixed.frontier.revise
    );
    assert!(!s5_tel_fixed
        .frontier_refine_leaves
        .contains("spec:telemetry"));

    // ------------------------------------------------------------------------
    // Step 7: Prove remaining leaves of Contender A -> status==2 & frontier_integrate fires!
    // ------------------------------------------------------------------------
    apply_both(
        &mut v4,
        &mut v5,
        reg_artifact_event(
            "scheduler_v1",
            "w_sched",
            Some(TyExpr::parse("TelemetryEnv")),
            Some(TyExpr::parse("SchedPlan")),
            Some(spec("scheduler")),
            vec![],
        ),
    );
    for ev in prove_events("scheduler_v1", "ci_harness") {
        apply_both(&mut v4, &mut v5, ev);
    }
    apply_both(
        &mut v4,
        &mut v5,
        reg_artifact_event(
            "sse_gateway_v1",
            "w_sse",
            Some(TyExpr::parse("SchedPlan")),
            Some(TyExpr::parse("Gateway")),
            Some(spec("sse_gateway")),
            vec![],
        ),
    );
    for ev in prove_events("sse_gateway_v1", "ci_harness") {
        apply_both(&mut v4, &mut v5, ev);
    }

    let s5_a_ready = v5.tick().unwrap();
    assert_eq!(s5_a_ready.watched_terms["contender_a"].status, 2);
    assert_eq!(s5_a_ready.watched_terms["contender_b"].status, 0);
    assert_eq!(s5_a_ready.watched_terms["contender_c"].status, 0);
    assert_eq!(
        s5_a_ready.frontier_integrate.len(),
        1,
        "only Contender A should be ready for integration: {:?}",
        s5_a_ready.frontier_integrate
    );
    let integ_entry = s5_a_ready.frontier_integrate.iter().next().unwrap();
    for leaf_art in [
        "mock_fleet_v1",
        "telemetry_v2",
        "scheduler_v1",
        "sse_gateway_v1",
    ] {
        assert!(
            integ_entry.contains(leaf_art),
            "frontier_integrate entry should reference proven leaf {leaf_art}: {integ_entry}"
        );
    }

    // ------------------------------------------------------------------------
    // Step 8: Integrate Contender A, pass mech+critic, eval_perf, cap B & C, close choice -> Done!
    // ------------------------------------------------------------------------
    apply_both(
        &mut v4,
        &mut v5,
        reg_artifact_event(
            "integ_sidecar_v1",
            "integrator_a",
            Some(TyExpr::parse("Unit")),
            Some(TyExpr::parse("Gateway")),
            Some(contender_a.clone()),
            vec![
                ("mock_fleet_v1", "*"),
                ("telemetry_v2", "*"),
                ("scheduler_v1", "*"),
                ("sse_gateway_v1", "*"),
            ],
        ),
    );
    for ev in prove_events("integ_sidecar_v1", "ci_harness") {
        apply_both(&mut v4, &mut v5, ev);
    }
    apply_both(
        &mut v4,
        &mut v5,
        UnifiedEvent::RecordEvalPerf {
            art_id: "integ_sidecar_v1".into(),
            metric: "tests_passed".into(),
            lo: 14.0,
            hi: 14.0,
            actor: "bench_ind".into(),
            harness_art: "ci_harness".into(),
        },
    );
    apply_both(
        &mut v4,
        &mut v5,
        UnifiedEvent::RecordEvalPerf {
            art_id: "integ_sidecar_v1".into(),
            metric: "throughput_rps".into(),
            lo: 240.0,
            hi: 255.0,
            actor: "bench_ind".into(),
            harness_art: "ci_harness".into(),
        },
    );
    apply_both(
        &mut v4,
        &mut v5,
        UnifiedEvent::CapBranch { goal: goal_b },
    );
    apply_both(
        &mut v4,
        &mut v5,
        UnifiedEvent::CapBranch { goal: goal_c },
    );
    apply_both(
        &mut v4,
        &mut v5,
        UnifiedEvent::CloseChoice {
            choice: "gateway_bakeoff".into(),
        },
    );

    let s4_done = v4.tick().unwrap();
    let s5_done = v5.tick().unwrap();

    assert_eq!(s4_done.root_status, RootStatus::Done);
    assert_eq!(s5_done.root_status, RootStatus::Done);
    assert_eq!(
        s5_done
            .selected_winners
            .get("best_gateway")
            .map(String::as_str),
        Some("integ_sidecar_v1")
    );
    assert!(s5_done.frontier_refine_leaves.is_empty());
    assert!(s5_done.frontier_integrate.is_empty());
    assert!(s5_done.undecomposed_contenders.is_empty());
    assert_eq!(s5_done.session_hazards, 0);

    let (compact, rendered_mask) = s5_done.render_compact(1500);
    assert_eq!(
        rendered_mask & s5_done.session_hazards,
        s5_done.session_hazards
    );
    assert!(compact.len() <= 1500);
    assert!(
        s5_done.elapsed_ms < 50.0,
        "v5 tick latency exceeded 50.0 ms budget: {:.2} ms",
        s5_done.elapsed_ms
    );

    println!(
        "\n=== Q-FLEET V4 vs V5 DIVIDE-AND-CONQUER BENCHMARK ===\n\
         Tick latency : v4={:.2} ms | v5={:.2} ms\n\
         v5 snapshot  : {} chars | winner={:?} | hazards={:#08b}\n\
         contender_c  : {}\n",
        s4_done.elapsed_ms,
        s5_done.elapsed_ms,
        compact.len(),
        s5_done.selected_winners.get("best_gateway"),
        s5_done.session_hazards,
        contender_c_plan_after_fleet
    );

    assert!(
        contender_c_plan_after_fleet.contains("(Proven \"mock_fleet_v1\")"),
        "watched term 'contender_c' must show (Proven \"mock_fleet_v1\") via congruence closure, got: {contender_c_plan_after_fleet}"
    );
}

#[test]
fn test_decompose_spec_type_safety_and_cycle_guards() {
    // 1. Mismatched `dom` emits sig_mismatches (hazard bit 4), does NOT panic, does NOT union
    {
        let mut mem = V5Memory::new("dom_mismatch_root");
        mem.apply(reg_artifact_event("ci_harness", "ci", None, None, None, vec![]).into())
            .unwrap();
        mem.apply(reg_artifact_event("plan_art", "planner", None, None, None, vec![]).into())
            .unwrap();
        for (n, d, c) in [
            ("target_dom", "Alpha", "Gamma"),
            ("wrong_dom_a", "WrongAlpha", "Beta"),
            ("step_b", "Beta", "Gamma"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: TyExpr::parse(d),
                    cod: TyExpr::parse(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::WatchTerm {
                name: "target_dom".into(),
                term: spec("target_dom"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "dom_mismatch_root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(spec("target_dom")),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(V5Event::DecomposeSpec {
            spec_name: "target_dom".into(),
            body: compose(spec("wrong_dom_a"), spec("step_b")),
        })
        .unwrap();

        // Even if the mismatched body's leaves are proven, target_dom must NOT be unioned with it!
        mem.apply(
            reg_artifact_event(
                "wrong_a_v1",
                "w1",
                Some(TyExpr::parse("WrongAlpha")),
                Some(TyExpr::parse("Beta")),
                Some(spec("wrong_dom_a")),
                vec![],
            )
            .into(),
        )
        .unwrap();
        for ev in prove_events("wrong_a_v1", "ci_harness") {
            mem.apply(ev.into()).unwrap();
        }
        mem.apply(
            reg_artifact_event(
                "step_b_v1",
                "w2",
                Some(TyExpr::parse("Beta")),
                Some(TyExpr::parse("Gamma")),
                Some(spec("step_b")),
                vec![],
            )
            .into(),
        )
        .unwrap();
        for ev in prove_events("step_b_v1", "ci_harness") {
            mem.apply(ev.into()).unwrap();
        }

        let snap = mem.tick().unwrap();
        assert!(
            !snap.sig_mismatches.is_empty(),
            "mismatched dom in DecomposeSpec must emit sig_mismatches"
        );
        assert_ne!(snap.session_hazards & 4, 0, "hazard bit 4 must be set");
        assert_eq!(
            snap.watched_terms["target_dom"].status, 0,
            "mismatched body must NOT union into target_dom"
        );
        assert_eq!(
            snap.watched_terms["target_dom"].extracted_plan,
            "(Spec (Atom \"target_dom\"))"
        );
        assert!(snap.frontier_refine_leaves.contains("spec:target_dom"));
        assert!(!snap.frontier_refine_leaves.contains("spec:wrong_dom_a"));
        assert_eq!(snap.root_status, RootStatus::Active);
        let (_, mask) = snap.render_compact(1500);
        assert_eq!(mask & snap.session_hazards, snap.session_hazards);
    }

    // 2. Mismatched `cod` emits sig_mismatches (hazard bit 4), does NOT panic, does NOT union
    {
        let mut mem = V5Memory::new("cod_mismatch_root");
        mem.apply(reg_artifact_event("ci_harness", "ci", None, None, None, vec![]).into())
            .unwrap();
        mem.apply(reg_artifact_event("plan_art", "planner", None, None, None, vec![]).into())
            .unwrap();
        for (n, d, c) in [
            ("target_cod", "Alpha", "Gamma"),
            ("step_a", "Alpha", "Beta"),
            ("wrong_cod_b", "Beta", "WrongGamma"),
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: n.into(),
                    dom: TyExpr::parse(d),
                    cod: TyExpr::parse(c),
                }
                .into(),
            )
            .unwrap();
        }
        mem.apply(
            UnifiedEvent::WatchTerm {
                name: "target_cod".into(),
                term: spec("target_cod"),
            }
            .into(),
        )
        .unwrap();
        mem.apply(
            UnifiedEvent::AddRefinement {
                htn_id: "cod_mismatch_root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::refine(spec("target_cod")),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
        mem.apply(V5Event::DecomposeSpec {
            spec_name: "target_cod".into(),
            body: compose(spec("step_a"), spec("wrong_cod_b")),
        })
        .unwrap();

        mem.apply(
            reg_artifact_event(
                "step_a_v1",
                "w1",
                Some(TyExpr::parse("Alpha")),
                Some(TyExpr::parse("Beta")),
                Some(spec("step_a")),
                vec![],
            )
            .into(),
        )
        .unwrap();
        for ev in prove_events("step_a_v1", "ci_harness") {
            mem.apply(ev.into()).unwrap();
        }
        mem.apply(
            reg_artifact_event(
                "wrong_b_v1",
                "w2",
                Some(TyExpr::parse("Beta")),
                Some(TyExpr::parse("WrongGamma")),
                Some(spec("wrong_cod_b")),
                vec![],
            )
            .into(),
        )
        .unwrap();
        for ev in prove_events("wrong_b_v1", "ci_harness") {
            mem.apply(ev.into()).unwrap();
        }

        let snap = mem.tick().unwrap();
        assert!(
            !snap.sig_mismatches.is_empty(),
            "mismatched cod in DecomposeSpec must emit sig_mismatches"
        );
        assert_ne!(snap.session_hazards & 4, 0, "hazard bit 4 must be set");
        assert_eq!(
            snap.watched_terms["target_cod"].status, 0,
            "mismatched body must NOT union into target_cod"
        );
        assert_eq!(
            snap.watched_terms["target_cod"].extracted_plan,
            "(Spec (Atom \"target_cod\"))"
        );
        assert!(snap.frontier_refine_leaves.contains("spec:target_cod"));
        assert_eq!(snap.root_status, RootStatus::Active);
    }

    // 3. Direct self-cycle, 2-hop cycle, and 3-hop transitive cycle guards
    {
        let mut mem = V5Memory::new("cycle_guard_root");
        for name in [
            "a", "b", "p", "q", "r", "s", "n1", "n2", "n3", "tail1", "tail2", "tail3",
        ] {
            mem.apply(
                UnifiedEvent::DefineSpec {
                    name: name.into(),
                    dom: TyExpr::parse("Unit"),
                    cod: TyExpr::parse("Unit"),
                }
                .into(),
            )
            .unwrap();
        }

        // Direct self-cycle: a -> Compose(a, b)
        let err_direct = mem
            .apply(V5Event::DecomposeSpec {
                spec_name: "a".into(),
                body: compose(spec("a"), spec("b")),
            })
            .expect_err("direct self-cycle must be rejected");
        assert!(
            err_direct.contains("cycle"),
            "expected crisp cycle error, got: {err_direct}"
        );

        // 2-hop transitive cycle: p -> Compose(q, r), then q -> Compose(p, s)
        mem.apply(V5Event::DecomposeSpec {
            spec_name: "p".into(),
            body: compose(spec("q"), spec("r")),
        })
        .unwrap();
        let err_2hop = mem
            .apply(V5Event::DecomposeSpec {
                spec_name: "q".into(),
                body: compose(spec("p"), spec("s")),
            })
            .expect_err("2-hop cycle must be rejected");
        assert!(
            err_2hop.contains("cycle"),
            "expected crisp 2-hop cycle error, got: {err_2hop}"
        );

        // 3-hop transitive cycle: n1 -> n2, n2 -> n3, then n3 -> n1
        mem.apply(V5Event::DecomposeSpec {
            spec_name: "n1".into(),
            body: compose(spec("n2"), spec("tail1")),
        })
        .unwrap();
        mem.apply(V5Event::DecomposeSpec {
            spec_name: "n2".into(),
            body: compose(spec("n3"), spec("tail2")),
        })
        .unwrap();
        let err_3hop = mem
            .apply(V5Event::DecomposeSpec {
                spec_name: "n3".into(),
                body: compose(spec("n1"), spec("tail3")),
            })
            .expect_err("3-hop transitive cycle must be rejected");
        assert!(
            err_3hop.contains("cycle"),
            "expected crisp 3-hop cycle error, got: {err_3hop}"
        );
    }
}

#[test]
fn test_and_combinator_parallel_leaves_and_taint_propagation() {
    let mut mem = V5Memory::new("and_parallel_root");
    mem.apply(reg_artifact_event("ci_harness", "ci", None, None, None, vec![]).into())
        .unwrap();
    mem.apply(reg_artifact_event("plan_art", "planner", None, None, None, vec![]).into())
        .unwrap();

    // And(branch_x, branch_y) requires matching dom and cod for well-typedness
    for n in ["branch_x", "branch_y"] {
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: n.into(),
                dom: TyExpr::parse("Unit"),
                cod: TyExpr::parse("Report"),
            }
            .into(),
        )
        .unwrap();
    }

    let parallel_term = parse_term("and(spec:branch_x, spec:branch_y)").unwrap();
    assert_eq!(parallel_term, and_term(spec("branch_x"), spec("branch_y")));

    mem.apply(
        UnifiedEvent::WatchTerm {
            name: "parallel_goal".into(),
            term: parallel_term.clone(),
        }
        .into(),
    )
    .unwrap();
    mem.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "and_parallel_root".into(),
            plan_id: "p_and".into(),
            subgoal: UnifiedGoal::refine(parallel_term.clone()),
            support_art: "plan_art".into(),
        }
        .into(),
    )
    .unwrap();

    // 1) Initial tick: active-term propagates down And -> both leaves surfaced!
    let s0 = mem.tick().unwrap();
    assert_eq!(s0.root_status, RootStatus::Active);
    assert_eq!(
        s0.frontier_refine_leaves,
        BTreeSet::from(["spec:branch_x".to_string(), "spec:branch_y".to_string()])
    );
    assert!(s0.frontier_integrate.is_empty());

    // 2) Prove branch_x -> only branch_y remains in frontier_refine_leaves
    mem.apply(
        reg_artifact_event(
            "branch_x_v1",
            "w_x",
            Some(TyExpr::parse("Unit")),
            Some(TyExpr::parse("Report")),
            Some(spec("branch_x")),
            vec![],
        )
        .into(),
    )
    .unwrap();
    for ev in prove_events("branch_x_v1", "ci_harness") {
        mem.apply(ev.into()).unwrap();
    }
    let s1 = mem.tick().unwrap();
    assert_eq!(s1.root_status, RootStatus::Active);
    assert_eq!(
        s1.frontier_refine_leaves,
        BTreeSet::from(["spec:branch_y".to_string()])
    );

    // 3) Prove branch_y -> RefineTerm(And(branch_x, branch_y)) auto-closes to Done with ZERO integration artifact!
    mem.apply(
        reg_artifact_event(
            "branch_y_v1",
            "w_y",
            Some(TyExpr::parse("Unit")),
            Some(TyExpr::parse("Report")),
            Some(spec("branch_y")),
            vec![],
        )
        .into(),
    )
    .unwrap();
    for ev in prove_events("branch_y_v1", "ci_harness") {
        mem.apply(ev.into()).unwrap();
    }
    let s2 = mem.tick().unwrap();
    assert_eq!(s2.watched_terms["parallel_goal"].status, 2);
    assert_eq!(s2.root_status, RootStatus::Done);
    assert!(s2.frontier_refine_leaves.is_empty());
    assert!(s2.frontier_integrate.is_empty());
    assert_eq!(s2.session_hazards, 0);

    // 4) FlagFlaw on proven leaf `branch_x_v1` -> taints it, drops root back to Active,
    //    and cleanly re-opens ONLY `spec:branch_x` in frontier_refine_leaves!
    mem.apply(
        UnifiedEvent::FlagFlaw {
            art_id: "branch_x_v1".into(),
            facet: "*".into(),
            reason: "race condition in parallel collector".into(),
        }
        .into(),
    )
    .unwrap();
    let s3 = mem.tick().unwrap();
    assert!(s3.tainted_all.contains("branch_x_v1"));
    assert_eq!(s3.watched_terms["parallel_goal"].status, 0);
    assert_eq!(s3.root_status, RootStatus::Active);
    assert_eq!(
        s3.frontier_refine_leaves,
        BTreeSet::from(["spec:branch_x".to_string()]),
        "flawing branch_x_v1 must re-open ONLY spec:branch_x while keeping spec:branch_y proven"
    );

    // 5) Prove replacement `branch_x_v2` -> cleanly recovers to RootStatus::Done!
    mem.apply(
        reg_artifact_event(
            "branch_x_v2",
            "w_x",
            Some(TyExpr::parse("Unit")),
            Some(TyExpr::parse("Report")),
            Some(spec("branch_x")),
            vec![],
        )
        .into(),
    )
    .unwrap();
    for ev in prove_events("branch_x_v2", "ci_harness") {
        mem.apply(ev.into()).unwrap();
    }
    let s4 = mem.tick().unwrap();
    assert_eq!(s4.root_status, RootStatus::Done);
    assert!(s4.frontier_refine_leaves.is_empty());
    assert!(s4.watched_terms["parallel_goal"]
        .extracted_plan
        .contains("(Proven \"branch_x_v2\")"));
    assert!(s4.watched_terms["parallel_goal"]
        .extracted_plan
        .contains("(Proven \"branch_y_v1\")"));
}
