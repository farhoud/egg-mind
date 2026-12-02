//! Protocol verification, patch commutation, sheaf multi-worktree gluing,
//! liquid compositional SLAs, conservative provenance semiring `K`, and
//! Galois-sound hazard diagnostics (Planes 4–6) on [`EggMind`].
//!
//! Scenarios:
//!   1. Pre-spawn protocol & slot-mismatch detection + choreography edge cases
//!   2. Pre-merge Patch commutation & Sheaf boundary gluing (blocks incompatible merges!)
//!   3. Compositional Liquid SLA infeasibility across `Compose` & `And` pre-test
//!   4. Conservative idempotent K-semiring provenance survival (no noisy-OR over-counting!)
//!   5. Blocked-choice diagnostic + Galois-sound hazard preservation + atomic batch I/O benchmark

use std::time::Instant;

use egg_mind::{
    parse_term, CheckKind, Dir, EggEvent, EggMind, Pred, RootStatus, TyExpr, UnifiedArtifact,
    UnifiedEvent, UnifiedGoal,
};

fn harness_event() -> UnifiedEvent {
    UnifiedEvent::RegisterArtifact {
        record: UnifiedArtifact {
            id: "ci_harness".into(),
            author: "ci".into(),
            content_sha: "sha_ci".into(),
            dom: None,
            cod: None,
            implements: None,
            uses: vec![],
            perf_metrics: vec![],
        },
    }
}

#[test]
fn scenario_1_pre_spawn_slot_mismatch_and_critic_protocol_edge_cases() {
    // OpenBestOf binds `best_design`, WantDep waits on `integrated`!
    let mut mind = EggMind::new("overnight_bug");

    let setup = vec![
        harness_event(),
        UnifiedEvent::DefineSpec {
            name: "integrated_memory".into(),
            dom: TyExpr::parse("Unit"),
            cod: TyExpr::parse("Engine"),
        },
        UnifiedEvent::AddRefinement {
            htn_id: "overnight_bug".into(),
            plan_id: "p1".into(),
            subgoal: UnifiedGoal::then(
                UnifiedGoal::open_best_of(Dir::Max, "tests_passed", "best_design", "best_arch"),
                UnifiedGoal::want_dep(parse_term("spec:integrated_memory").unwrap(), "integrated"),
            ),
            support_art: "ci_harness".into(),
        },
    ];
    for ev in setup {
        mind.apply(ev.into()).unwrap();
    }

    // Choreography edge cases:
    //  (a) unprojectable branch emits explicit `unprojectable-branch` error
    mind.apply(EggEvent::ProtoBranchProj {
        pid: "p_bad_branch".into(),
        role: "explorer".into(),
        branch_a_obs: "recv_a".into(),
        branch_b_obs: "recv_b".into(),
    })
    .unwrap();
    //  (b) self-approval role violation + missing PassMech
    mind.apply(EggEvent::ProtoStep {
        pid: "p_bad_role".into(),
        from_role: "builder".into(),
        to_role: "critic".into(),
        msg_kind: "pass_critic".into(),
        payload: "art_1".into(),
    })
    .unwrap();
    mind.apply(EggEvent::ProtoEnd {
        pid: "p_bad_role".into(),
    })
    .unwrap();
    //  (c) genuine head-of-line wait cycle -> deadlock; sequential protocol -> NO false deadlock!
    mind.apply(EggEvent::ProtoWait {
        pid: "p_deadlock".into(),
        waiter_role: "builder".into(),
        waited_role: "critic".into(),
    })
    .unwrap();
    mind.apply(EggEvent::ProtoWait {
        pid: "p_deadlock".into(),
        waiter_role: "critic".into(),
        waited_role: "builder".into(),
    })
    .unwrap();
    // Sequential non-deadlock protocol: A->B then B->A with PassMech
    mind.apply(EggEvent::ProtoStep {
        pid: "p_seq_ok".into(),
        from_role: "builder".into(),
        to_role: "critic".into(),
        msg_kind: "artifact".into(),
        payload: "v1".into(),
    })
    .unwrap();
    mind.apply(EggEvent::ProtoStep {
        pid: "p_seq_ok".into(),
        from_role: "critic".into(),
        to_role: "builder".into(),
        msg_kind: "pass_mech".into(),
        payload: "v1".into(),
    })
    .unwrap();
    mind.apply(EggEvent::ProtoEnd {
        pid: "p_seq_ok".into(),
    })
    .unwrap();

    let snap = mind.tick().unwrap();

    // Catches slot-mismatch + all protocol bugs at t=0, with ZERO false positives on `p_seq_ok`!
    assert!(snap
        .proto_errors
        .iter()
        .any(|(k, t, _)| k == "slot-mismatch" && t == "integrated"));
    assert!(snap
        .proto_errors
        .iter()
        .any(|(k, t, _)| k == "unprojectable-branch" && t == "p_bad_branch"));
    assert!(snap
        .proto_errors
        .iter()
        .any(|(k, t, _)| k == "role-violation" && t == "p_bad_role"));
    assert!(snap
        .proto_errors
        .iter()
        .any(|(k, t, _)| k == "missing-pass" && t == "p_bad_role"));
    assert!(snap
        .proto_errors
        .iter()
        .any(|(k, t, _)| k == "deadlock" && t == "p_deadlock"));
    assert!(!snap.proto_errors.iter().any(|(_, t, _)| t == "p_seq_ok"));
    assert_ne!(snap.session_hazards & 16, 0);
}

#[test]
fn scenario_2_pre_merge_patch_commutation_and_sheaf_obstruction_gating() {
    // Two worktrees wt_a and wt_b pass local tests, touch disjoint hunks in auth.rs,
    // BUT disagree on shared boundary `schema.user_id` (`uuid` vs `i64`).
    let mut mind = EggMind::new("merge_idea");

    let common = vec![
        harness_event(),
        UnifiedEvent::DefineSpec {
            name: "integrated".into(),
            dom: TyExpr::parse("Unit"),
            cod: TyExpr::parse("App"),
        },
        UnifiedEvent::AddRefinement {
            htn_id: "merge_idea".into(),
            plan_id: "p1".into(),
            subgoal: UnifiedGoal::refine(parse_term("spec:integrated").unwrap()),
            support_art: "ci_harness".into(),
        },
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "wt_a".into(),
                author: "builder_a".into(),
                content_sha: "sha_a".into(),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        },
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "wt_b".into(),
                author: "builder_b".into(),
                content_sha: "sha_b".into(),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        },
        // Integrating artifact blindly merges wt_a + wt_b and passes local tests!
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "integ_bad".into(),
                author: "merger".into(),
                content_sha: "sha_ib".into(),
                dom: Some(TyExpr::parse("Unit")),
                cod: Some(TyExpr::parse("App")),
                implements: Some(parse_term("spec:integrated").unwrap()),
                uses: vec![("wt_a".into(), "*".into()), ("wt_b".into(), "*".into())],
                perf_metrics: vec![],
            },
        },
        UnifiedEvent::RecordCheckPass {
            art_id: "integ_bad".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        },
        UnifiedEvent::RecordCheckPass {
            art_id: "integ_bad".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        },
    ];
    for ev in common {
        mind.apply(ev.into()).unwrap();
    }

    // Attach hunks (disjoint in auth.rs!) + Sheaf sections (disagree on schema.user_id!)
    // + self-merge (wt_a, wt_a) idempotence check!
    mind.apply(EggEvent::RegisterHunk {
        art_id: "wt_a".into(),
        file: "auth.rs".into(),
        symbol: "parse_jwt".into(),
        start: 10,
        end: 30,
    })
    .unwrap();
    mind.apply(EggEvent::RegisterHunk {
        art_id: "wt_b".into(),
        file: "auth.rs".into(),
        symbol: "rate_limit".into(),
        start: 80,
        end: 100,
    })
    .unwrap();
    mind.apply(EggEvent::DeclareMergePair {
        art1: "wt_a".into(),
        art2: "wt_a".into(),
    })
    .unwrap();
    mind.apply(EggEvent::AssertSection {
        art_id: "wt_a".into(),
        region: "schema".into(),
        key: "user_id".into(),
        val: "uuid".into(),
    })
    .unwrap();
    mind.apply(EggEvent::AssertSection {
        art_id: "wt_b".into(),
        region: "schema".into(),
        key: "user_id".into(),
        val: "i64".into(),
    })
    .unwrap();

    let snap = mind.tick().unwrap();

    // Proves auth.rs hunks don't conflict, catches the Sheaf obstruction,
    // AUTOMATICALLY taints `integ_bad` inside egglog, and blocks premature Done!
    assert!(snap.patch_conflicts.is_empty());
    assert!(snap.merge_ready.contains(&("wt_a".into(), "wt_a".into()))); // self-merge idempotent!
    assert_eq!(snap.gluing_obstructions.len(), 1);
    assert!(snap.tainted_all.contains("integ_bad"));
    assert_eq!(snap.root_status, RootStatus::Active);
    assert_ne!(snap.session_hazards & 8, 0);

    // Now align wt_b_v2 (`user_id = "uuid"`) and integrate cleanly -> merge_ready & Done!
    mind.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "wt_b_v2".into(),
                author: "builder_b".into(),
                content_sha: "sha_b2".into(),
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
    mind.apply(EggEvent::RegisterHunk {
        art_id: "wt_b_v2".into(),
        file: "auth.rs".into(),
        symbol: "rate_limit".into(),
        start: 80,
        end: 100,
    })
    .unwrap();
    mind.apply(EggEvent::AssertSection {
        art_id: "wt_b_v2".into(),
        region: "schema".into(),
        key: "user_id".into(),
        val: "uuid".into(),
    })
    .unwrap();
    mind.apply(
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "integ_ok".into(),
                author: "merger".into(),
                content_sha: "sha_io".into(),
                dom: Some(TyExpr::parse("Unit")),
                cod: Some(TyExpr::parse("App")),
                implements: Some(parse_term("spec:integrated").unwrap()),
                uses: vec![("wt_a".into(), "*".into()), ("wt_b_v2".into(), "*".into())],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
    mind.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "integ_ok".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();
    mind.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: "integ_ok".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        }
        .into(),
    )
    .unwrap();

    let snap_ok = mind.tick().unwrap();
    assert!(snap_ok.merge_ready.contains(&("wt_a".into(), "wt_b_v2".into())));
    assert_eq!(snap_ok.root_status, RootStatus::Done);
}

#[test]
fn scenario_3_liquid_compositional_sla_infeasibility_pre_test() {
    let mut mind = EggMind::new("liquid_idea");

    let slow_pipe = parse_term("compose(spec:stage_a, spec:stage_b_slow)").unwrap();
    let fast_pipe = parse_term("compose(spec:stage_a, spec:stage_b_fast)").unwrap();

    for (n, d, c) in [
        ("stage_a", "Raw", "Mid"),
        ("stage_b_slow", "Mid", "Out"),
        ("stage_b_fast", "Mid", "Out"),
    ] {
        mind.apply(
            UnifiedEvent::DefineSpec {
                name: n.into(),
                dom: TyExpr::parse(d),
                cod: TyExpr::parse(c),
            }
            .into(),
        )
        .unwrap();
    }
    for (name, term) in [("slow", slow_pipe.clone()), ("fast", fast_pipe.clone())] {
        mind.apply(
            UnifiedEvent::WatchTerm {
                name: name.into(),
                term,
            }
            .into(),
        )
        .unwrap();
    }

    // Seed Liquid bounds on leaf specs + target SLA (lat <= 20ms, mem <= 1000, tput >= 100)
    mind.apply(EggEvent::SetTermBounds {
        term: parse_term("spec:stage_a").unwrap(),
        lat_lo: 12.0,
        lat_hi: 14.0,
        mem_lo: 300.0,
        mem_hi: 400.0,
        tput_lo: 150.0,
        tput_hi: 200.0,
    })
    .unwrap();
    mind.apply(EggEvent::SetTermBounds {
        term: parse_term("spec:stage_b_slow").unwrap(),
        lat_lo: 9.0,
        lat_hi: 11.0,
        mem_lo: 200.0,
        mem_hi: 300.0,
        tput_lo: 120.0,
        tput_hi: 140.0,
    })
    .unwrap();
    mind.apply(EggEvent::SetTermBounds {
        term: parse_term("spec:stage_b_fast").unwrap(),
        lat_lo: 4.0,
        lat_hi: 5.0,
        mem_lo: 400.0,
        mem_hi: 500.0,
        tput_lo: 120.0,
        tput_hi: 150.0,
    })
    .unwrap();
    mind.apply(EggEvent::SetLiquidSla {
        term: slow_pipe,
        max_lat: 20.0,
        max_mem: 1000.0,
        min_tput: 100.0,
    })
    .unwrap();
    mind.apply(EggEvent::SetLiquidSla {
        term: fast_pipe,
        max_lat: 20.0,
        max_mem: 1000.0,
        min_tput: 100.0,
    })
    .unwrap();

    let snap = mind.tick().unwrap();

    // Derives slow lat [21, 25] > 20 -> sla-infeasible pre-test, while fast [16, 19] passes subty!
    assert!(snap.watched_terms["slow"].epistemic_bad);
    assert!(!snap.watched_terms["fast"].epistemic_bad);
    assert!(snap.sla_infeasible.iter().any(|(_, r)| r == "latency"));
    assert_eq!(snap.liquid_subty_ok.len(), 1);
    assert_ne!(snap.session_hazards & 4, 0);
}

#[test]
fn scenario_4_conservative_k_semiring_multipath_survival() {
    let mut mind = EggMind::new("k_semiring_idea");
    mind.apply(harness_event().into()).unwrap();
    mind.apply(
        UnifiedEvent::DefineSpec {
            name: "parse".into(),
            dom: TyExpr::parse("Raw"),
            cod: TyExpr::parse("Ast"),
        }
        .into(),
    )
    .unwrap();
    let spec = parse_term("spec:parse").unwrap();
    mind.apply(
        UnifiedEvent::WatchTerm {
            name: "parse".into(),
            term: spec.clone(),
        }
        .into(),
    )
    .unwrap();

    // Two independent implementations of `spec:parse`: `fast_v1` (conf=0.80) and `safe_v1` (conf=0.70)
    for (id, conf) in [("fast_v1", 0.80), ("safe_v1", 0.70)] {
        mind.apply(
            UnifiedEvent::RegisterArtifact {
                record: UnifiedArtifact {
                    id: id.into(),
                    author: "builder".into(),
                    content_sha: format!("sha_{id}"),
                    dom: Some(TyExpr::parse("Raw")),
                    cod: Some(TyExpr::parse("Ast")),
                    implements: Some(spec.clone()),
                    uses: vec![],
                    perf_metrics: vec![],
                },
            }
            .into(),
        )
        .unwrap();
        mind.apply(EggEvent::SetArtConfidence {
            art_id: id.into(),
            confidence: conf,
        })
        .unwrap();
        mind.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.into(),
                kind: CheckKind::Mech,
                actor: "ci".into(),
                harness_art: "ci_harness".into(),
            }
            .into(),
        )
        .unwrap();
        mind.apply(
            UnifiedEvent::RecordCheckPass {
                art_id: id.into(),
                kind: CheckKind::Critic,
                actor: "critic".into(),
                harness_art: "ci_harness".into(),
            }
            .into(),
        )
        .unwrap();
    }

    let s1 = mind.tick().unwrap();
    let pv1 = &s1.term_provenance["parse"];
    // Conservative idempotent semiring: max(0.80, 0.70) = 0.80 (NO noisy-OR over-counting to 0.94!)
    assert_eq!(pv1.tier, 2);
    assert!((pv1.confidence - 0.80).abs() < 1e-9);
    assert!(!pv1.poisoned_zero);

    // Poison `fast_v1` -> KTok("fast_v1") annihilates to KZero, `safe_v1` survives with exact 0.70!
    mind.apply(
        UnifiedEvent::FlagFlaw {
            art_id: "fast_v1".into(),
            facet: "*".into(),
            reason: "edge-case bug".into(),
        }
        .into(),
    )
    .unwrap();

    let s2 = mind.tick().unwrap();
    let pv2 = &s2.term_provenance["parse"];
    assert_eq!(pv2.tier, 2);
    assert!((pv2.confidence - 0.70).abs() < 1e-9);
    assert!(!pv2.poisoned_zero);
}

#[test]
fn scenario_5_and_6_blocked_choice_galois_soundness_and_batch_io_bench() {
    let mut mind = EggMind::new("dogfood_bakeoff");

    let sla_pred = Pred::and(Pred::ge("tests_passed", 6.0), Pred::ge("novelty", 7.0));
    let mut events: Vec<UnifiedEvent> = vec![
        harness_event(),
        UnifiedEvent::DefineSpec {
            name: "final_pkg".into(),
            dom: TyExpr::parse("Unit"),
            cod: TyExpr::parse("Pkg"),
        },
        UnifiedEvent::SetSla {
            metric: "tests_passed".into(),
            min_lo: 6.0,
            max_hi: 1000.0,
        },
    ];

    // 10 parallel explores (closed + critic-approved) -> OpenBestOf(3 contenders) -> WantDep
    let mut exp_all = UnifiedGoal::explore("idea_10");
    for i in (1..10).rev() {
        exp_all = UnifiedGoal::and(UnifiedGoal::explore(format!("idea_{i:02}")), exp_all);
    }
    events.push(UnifiedEvent::AddRefinement {
        htn_id: "dogfood_bakeoff".into(),
        plan_id: "p1".into(),
        subgoal: UnifiedGoal::then(
            exp_all,
            UnifiedGoal::then(
                UnifiedGoal::open_best_of(Dir::Max, "novelty", "best_slot", "bakeoff"),
                UnifiedGoal::want_dep(parse_term("spec:final_pkg").unwrap(), "best_slot"),
            ),
        ),
        support_art: "ci_harness".into(),
    });
    for i in 1..=10 {
        let topic = format!("idea_{i:02}");
        let art = format!("rep_{i:02}");
        events.push(UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: art.clone(),
                author: format!("exp_{i:02}"),
                content_sha: format!("sha_{i:02}"),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        });
        events.push(UnifiedEvent::RecordExploreDone {
            topic,
            report_art: art.clone(),
        });
        events.push(UnifiedEvent::RecordCheckPass {
            art_id: art,
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        });
    }

    let c_goal = UnifiedGoal::require(
        parse_term("spec:cand_c").unwrap(),
        "cand_c",
        sla_pred.clone(),
    );
    for (cid, score, pass) in [("cand_a", 8.1, true), ("cand_b", 8.4, true), ("cand_c", 6.2, false)]
    {
        events.push(UnifiedEvent::DefineSpec {
            name: cid.into(),
            dom: TyExpr::parse("Unit"),
            cod: TyExpr::parse("Pkg"),
        });
        let g = UnifiedGoal::require(
            parse_term(&format!("spec:{cid}")).unwrap(),
            cid,
            sla_pred.clone(),
        );
        events.push(UnifiedEvent::AddCandidate {
            choice: "bakeoff".into(),
            approach_id: cid.into(),
            subgoal: g,
            target_tag: cid.into(),
            support_art: "ci_harness".into(),
        });
        let art = format!("impl_{cid}");
        events.push(UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: art.clone(),
                author: format!("builder_{cid}"),
                content_sha: format!("sha_{cid}"),
                dom: Some(TyExpr::parse("Unit")),
                cod: Some(TyExpr::parse("Pkg")),
                implements: Some(parse_term(&format!("spec:{cid}")).unwrap()),
                uses: vec![],
                perf_metrics: vec![],
            },
        });
        events.push(UnifiedEvent::RecordEvalPerf {
            art_id: art.clone(),
            metric: "tests_passed".into(),
            lo: 8.0,
            hi: 8.0,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        });
        events.push(UnifiedEvent::RecordEvalPerf {
            art_id: art.clone(),
            metric: "novelty".into(),
            lo: score,
            hi: score,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        });
        events.push(UnifiedEvent::RecordCheckPass {
            art_id: art.clone(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        });
        if pass {
            events.push(UnifiedEvent::RecordCheckPass {
                art_id: art,
                kind: CheckKind::Critic,
                actor: "critic".into(),
                harness_art: "ci_harness".into(),
            });
        } else {
            events.push(UnifiedEvent::RejectReview {
                art_id: art,
                target: parse_term("spec:cand_c").unwrap(),
                feedback: "unsound over-merge".into(),
            });
        }
    }
    events.push(UnifiedEvent::CloseChoice {
        choice: "bakeoff".into(),
    });

    // Benchmark JSONL persistence: per-event append (N locks) vs atomic append_batch (1 lock)!
    let tmp_single =
        std::env::temp_dir().join(format!("bench_single_{}.jsonl", std::process::id()));
    let tmp_batch = std::env::temp_dir().join(format!("bench_batch_{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&tmp_single);
    let _ = std::fs::remove_file(&tmp_batch);

    let mut batch_events: Vec<EggEvent> = Vec::with_capacity(events.len() + 1);
    batch_events.push(
        UnifiedEvent::Init {
            root_idea: "dogfood_bakeoff".into(),
        }
        .into(),
    );
    for ev in &events {
        batch_events.push(ev.clone().into());
    }

    let t_single_io = Instant::now();
    for ev in &batch_events {
        EggMind::append_jsonl(&tmp_single, ev).unwrap();
    }
    let single_io_ms = t_single_io.elapsed().as_secs_f64() * 1000.0;

    let t_batch_io = Instant::now();
    EggMind::append_batch_jsonl(&tmp_batch, &batch_events).unwrap();
    let batch_io_ms = t_batch_io.elapsed().as_secs_f64() * 1000.0;

    let _ = std::fs::remove_file(&tmp_single);
    let _ = std::fs::remove_file(format!("{}.lock", tmp_single.display()));
    let _ = std::fs::remove_file(&tmp_batch);
    let _ = std::fs::remove_file(format!("{}.lock", tmp_batch.display()));

    for ev in events {
        mind.apply(ev.into()).unwrap();
    }

    // Before capping rejected `cand_c`: explicitly explains the blocked closed choice!
    let snap_blocked = mind.tick().unwrap();
    assert_eq!(snap_blocked.root_status, RootStatus::Active);
    assert!(snap_blocked.blocked_choices.contains("bakeoff"));
    assert_ne!(snap_blocked.session_hazards & 32, 0);

    // Galois soundness invariant on render_compact: rendered_mask covers every session_hazards bit!
    let (snap_text, rendered_mask) = snap_blocked.render_compact(1500);
    assert_eq!(
        rendered_mask & snap_blocked.session_hazards,
        snap_blocked.session_hazards
    );
    assert!(snap_text.contains("Blocked Closed Choices"));
    assert!(snap_text.len() <= 1500);

    // Cap rejected `cand_c` + integrate winner `impl_cand_b` -> settles to Done!
    let finish = vec![
        UnifiedEvent::CapBranch { goal: c_goal },
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "final_v1".into(),
                author: "integrator".into(),
                content_sha: "sha_fin".into(),
                dom: Some(TyExpr::parse("Unit")),
                cod: Some(TyExpr::parse("Pkg")),
                implements: Some(parse_term("spec:final_pkg").unwrap()),
                uses: vec![("impl_cand_b".into(), "*".into())],
                perf_metrics: vec![],
            },
        },
        UnifiedEvent::RecordCheckPass {
            art_id: "final_v1".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "ci_harness".into(),
        },
        UnifiedEvent::RecordCheckPass {
            art_id: "final_v1".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "ci_harness".into(),
        },
    ];
    for ev in finish {
        mind.apply(ev.into()).unwrap();
    }

    let snap_done = mind.tick().unwrap();
    assert_eq!(snap_done.root_status, RootStatus::Done);
    assert_eq!(
        snap_done.selected_winners.get("best_slot").map(String::as_str),
        Some("impl_cand_b")
    );
    assert!(snap_done.blocked_choices.is_empty());
    assert_eq!(snap_done.session_hazards, 0);

    let (done_text, _) = snap_done.render_compact(1500);
    println!(
        "\n=== EGG-MIND BATCH I/O & BAKEOFF BENCHMARK ({} events) ===\n\
         JSONL ingest : single={:.2} ms (per-event locks) | batch={:.2} ms (atomic batch) -> {:.1}x faster\n\
         Tick latency : {:.2} ms\n\
         Snapshot     : {} chars (Galois hazards={:#08b}, blocked_choices_detected=true)\n",
        batch_events.len(),
        single_io_ms,
        batch_io_ms,
        single_io_ms / batch_io_ms.max(0.001),
        snap_done.elapsed_ms,
        done_text.len(),
        snap_done.session_hazards
    );
}
