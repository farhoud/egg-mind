//! Plane 8 — Empirical Data-Science & Replicate Algebra Test Suite (`egg-mind` v0.7.0).
//!
//! Covers all five Plane-8 primitives with realistic QFM scenarios:
//!   1. Multi-seed `RecordReplicateEval`, `Pred::MinSeeds`, `Pred::MaxSpread`,
//!      `OpenBestOf`, `SetSla`, deduplication, anti-self-eval, facet taint, and validation.
//!   2. `DeclareMetric` (`Proxy` pre-spawn `proto-error`, `noise_floor` margin warning,
//!      `min_sweep_points` diagnostic).
//!   3. `UnifiedGoal::ResolveHyp` (valid negative / null-result resolution to `$DONE`,
//!      `frontier.test`, `frontier.reconcile`, adjudication, and `resolved_hyps`).
//!   4. `AcquireResource` exclusive compute-pool leasing & `ReleaseWorker` auto-release.
//!   5. `RecordEvidence` lineage (`run_id`, `seed`, `split_hash`) + legacy JSONL compatibility.

use std::time::{SystemTime, UNIX_EPOCH};

use egg_mind::{
    validate_event_for_append, CheckKind, Dir, EggEvent, EggMind, Hyp, MetricRole, Polarity, Pred,
    RootStatus, TermExpr, TyExpr, UnifiedArtifact, UnifiedEvent, UnifiedGoal,
};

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
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
    )
    .unwrap();
}

fn prove_art(mem: &mut EggMind, art_id: &str, harness: &str) {
    mem.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: art_id.to_string(),
            kind: CheckKind::Mech,
            actor: "ci".to_string(),
            harness_art: harness.to_string(),
        }
        .into(),
    )
    .unwrap();
    mem.apply(
        UnifiedEvent::RecordCheckPass {
            art_id: art_id.to_string(),
            kind: CheckKind::Critic,
            actor: "critic_ind".to_string(),
            harness_art: harness.to_string(),
        }
        .into(),
    )
    .unwrap();
}

fn tmp_jsonl_path(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "egg_mind_plane8_{tag}_{}_{nanos}.jsonl",
        std::process::id()
    ))
}

#[test]
fn plane8_multiseed_replicate_envelopes_min_seeds_max_spread_and_bestof() {
    let mut mem = EggMind::new("qfm_loss_selection");
    reg_art(&mut mem, "eval_harness", "ci", None, None, None);
    reg_art(&mut mem, "plan_art", "planner", None, None, None);

    for name in ["loss_semi_hard", "loss_nt_xent"] {
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: name.into(),
                dom: schema("Embeddings"),
                cod: schema("Loss"),
            }
            .into(),
        )
        .unwrap();
    }

    mem.apply(
        UnifiedEvent::SetSla {
            metric: "auc".into(),
            min_lo: 0.95,
            max_hi: 1.0,
        }
        .into(),
    )
    .unwrap();

    // Root plan: OpenBestOf maximizing Gold `auc` across two contenders
    let choice_goal = UnifiedGoal::open_best_of(Dir::Max, "auc", "best_loss", "loss_choice");
    mem.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "qfm_loss_selection".into(),
            plan_id: "p1".into(),
            subgoal: choice_goal,
            support_art: "plan_art".into(),
        }
        .into(),
    )
    .unwrap();

    let strict_pred = Pred::and(
        Pred::ge("auc", 0.95),
        Pred::and(Pred::min_seeds("auc", 3), Pred::max_spread("auc", 0.03)),
    );

    let sub_semi_hard = UnifiedGoal::require(
        spec("loss_semi_hard"),
        "tag_semi_hard",
        strict_pred.clone(),
    );
    let sub_nt_xent =
        UnifiedGoal::require(spec("loss_nt_xent"), "tag_nt_xent", strict_pred);

    mem.apply(
        UnifiedEvent::AddCandidate {
            choice: "loss_choice".into(),
            approach_id: "semi_hard".into(),
            subgoal: sub_semi_hard.clone(),
            target_tag: "tag_semi_hard".into(),
            support_art: "plan_art".into(),
        }
        .into(),
    )
    .unwrap();
    mem.apply(
        UnifiedEvent::AddCandidate {
            choice: "loss_choice".into(),
            approach_id: "nt_xent".into(),
            subgoal: sub_nt_xent,
            target_tag: "tag_nt_xent".into(),
            support_art: "plan_art".into(),
        }
        .into(),
    )
    .unwrap();
    mem.apply(
        UnifiedEvent::CloseChoice {
            choice: "loss_choice".into(),
        }
        .into(),
    )
    .unwrap();

    // Register & prove both implementations
    reg_art(
        &mut mem,
        "semi_hard_v1",
        "builder_a",
        Some(schema("Embeddings")),
        Some(schema("Loss")),
        Some(spec("loss_semi_hard")),
    );
    prove_art(&mut mem, "semi_hard_v1", "eval_harness");

    reg_art(
        &mut mem,
        "nt_xent_v1",
        "builder_b",
        Some(schema("Embeddings")),
        Some(schema("Loss")),
        Some(spec("loss_nt_xent")),
    );
    prove_art(&mut mem, "nt_xent_v1", "eval_harness");

    // Step 1: Single seed on semi_hard (0.9873) -> blocked by MinSeeds(auc, 3): seeds=1
    mem.apply(EggEvent::RecordReplicateEval {
        art_id: "semi_hard_v1".into(),
        metric: "auc".into(),
        value: 0.9873,
        replicate_key: "seed=42".into(),
        run_id: Some("run_sh_1".into()),
        actor: "critic_eval".into(),
        harness_art: "eval_harness".into(),
    })
    .unwrap();

    // Self-evaluation by builder_a MUST be ignored!
    mem.apply(EggEvent::RecordReplicateEval {
        art_id: "semi_hard_v1".into(),
        metric: "auc".into(),
        value: 0.9999,
        replicate_key: "seed=999".into(),
        run_id: Some("run_self".into()),
        actor: "builder_a".into(),
        harness_art: "eval_harness".into(),
    })
    .unwrap();

    let s1 = mem.tick().unwrap();
    assert!(s1.perf_contradicted.is_empty());
    assert!(s1.blocked_choices.contains("loss_choice"));
    assert_eq!(
        s1.replicate_envelopes
            .get(&("semi_hard_v1".into(), "auc".into())),
        Some(&(0.9873, 0.9873, 1, 1))
    );
    let details_1 = s1.blocked_choice_details.get("loss_choice").unwrap();
    assert!(
        details_1
            .iter()
            .any(|d| d.contains("fails MinSeeds(auc, 3): seeds=1")),
        "expected MinSeeds(auc, 3) diagnostic, got: {details_1:?}"
    );

    // Step 2: Add 2 more seeds for semi_hard showing catastrophic collapse:
    //   seed=1530874460: 0.6138, seed=7: 0.6080 -> spread=0.3793, lo=0.6080, hi=0.9873
    // Also test replicate_key deduplication (seed=7 first reports 0.5000, then updated to 0.6080)
    mem.apply(EggEvent::RecordReplicateEval {
        art_id: "semi_hard_v1".into(),
        metric: "auc".into(),
        value: 0.6138,
        replicate_key: "seed=1530874460".into(),
        run_id: Some("run_sh_2".into()),
        actor: "critic_eval".into(),
        harness_art: "eval_harness".into(),
    })
    .unwrap();
    mem.apply(EggEvent::RecordReplicateEval {
        art_id: "semi_hard_v1".into(),
        metric: "auc".into(),
        value: 0.5000,
        replicate_key: "seed=7".into(),
        run_id: Some("run_sh_3_old".into()),
        actor: "critic_eval".into(),
        harness_art: "eval_harness".into(),
    })
    .unwrap();
    mem.apply(EggEvent::RecordReplicateEval {
        art_id: "semi_hard_v1".into(),
        metric: "auc".into(),
        value: 0.6080,
        replicate_key: "seed=7".into(),
        run_id: Some("run_sh_3".into()),
        actor: "critic_eval".into(),
        harness_art: "eval_harness".into(),
    })
    .unwrap();

    // Add 3 tight seeds for nt_xent: 0.9855, 0.9854, 0.9858 (spread=0.0004 <= 0.03, lo=0.9854 >= 0.95)
    for (rk, val) in [
        ("seed=42", 0.9855),
        ("seed=1530874460", 0.9854),
        ("seed=7", 0.9858),
    ] {
        mem.apply(EggEvent::RecordReplicateEval {
            art_id: "nt_xent_v1".into(),
            metric: "auc".into(),
            value: val,
            replicate_key: rk.into(),
            run_id: None,
            actor: "critic_eval".into(),
            harness_art: "eval_harness".into(),
        })
        .unwrap();
    }

    let s2 = mem.tick().unwrap();
    // Multi-seed replicates NEVER trigger false perf_contradicted!
    assert!(
        s2.perf_contradicted.is_empty(),
        "multi-seed replicates must not trigger perf_contradicted: {:?}",
        s2.perf_contradicted
    );

    // Check exact envelopes: (lo, hi, seeds, unique_runs)
    let sh_env = s2
        .replicate_envelopes
        .get(&("semi_hard_v1".into(), "auc".into()))
        .unwrap();
    assert!((sh_env.0 - 0.6080).abs() < 1e-9);
    assert!((sh_env.1 - 0.9873).abs() < 1e-9);
    assert_eq!(sh_env.2, 3);
    assert_eq!(sh_env.3, 3);

    let nt_env = s2
        .replicate_envelopes
        .get(&("nt_xent_v1".into(), "auc".into()))
        .unwrap();
    assert!((nt_env.0 - 0.9854).abs() < 1e-9);
    assert!((nt_env.1 - 0.9858).abs() < 1e-9);
    assert_eq!(nt_env.2, 3);
    assert_eq!(nt_env.3, 3); // no run_id supplied -> falls back to rep_count

    // semi_hard fails both Ge(0.95) and MaxSpread(0.03) -> choice is blocked until semi_hard is capped!
    assert!(s2.blocked_choices.contains("loss_choice"));
    let details_2 = s2.blocked_choice_details.get("loss_choice").unwrap();
    assert!(
        details_2
            .iter()
            .any(|d| d.contains("fails MaxSpread(auc, 0.03): spread=0.3793")),
        "expected exact MaxSpread diagnostic, got: {details_2:?}"
    );
    // nt_xent achieves the hard SLA auc >= 0.95; semi_hard fails it!
    assert!(s2
        .perf_slas_achieved
        .iter()
        .any(|(m, _, _, a)| m == "auc" && a == "nt_xent_v1"));
    assert!(s2
        .perf_slas_failed
        .iter()
        .any(|(m, _, _, a, _, _)| m == "auc" && a == "semi_hard_v1"));

    // Snapshot JSON serialization must succeed with non-empty replicate_envelopes!
    let json = serde_json::to_string(&s2).expect("EggSnapshot JSON serialization must succeed");
    assert!(json.contains("semi_hard_v1:auc"));
    assert!(json.contains("nt_xent_v1:auc"));

    // Step 3: Disqualify semi_hard -> OpenBestOf settles deterministically to nt_xent_v1!
    mem.apply(
        UnifiedEvent::CapBranch {
            goal: sub_semi_hard,
        }
        .into(),
    )
    .unwrap();
    let s3 = mem.tick().unwrap();
    assert_eq!(s3.root_status, RootStatus::Done);
    assert_eq!(
        s3.selected_winners.get("best_loss").map(String::as_str),
        Some("nt_xent_v1")
    );
    assert!(s3.blocked_choices.is_empty());

    // Step 4: Verify deterministic RecordEvalPerf contradiction STILL fires on conflicting critics!
    reg_art(&mut mem, "flaky_det", "builder_c", None, None, None);
    mem.apply(
        UnifiedEvent::RecordEvalPerf {
            art_id: "flaky_det".into(),
            metric: "latency".into(),
            lo: 10.0,
            hi: 10.0,
            actor: "critic_1".into(),
            harness_art: "eval_harness".into(),
        }
        .into(),
    )
    .unwrap();
    mem.apply(
        UnifiedEvent::RecordEvalPerf {
            art_id: "flaky_det".into(),
            metric: "latency".into(),
            lo: 25.0,
            hi: 25.0,
            actor: "critic_2".into(),
            harness_art: "eval_harness".into(),
        }
        .into(),
    )
    .unwrap();
    let s4 = mem.tick().unwrap();
    assert!(s4
        .perf_contradicted
        .contains(&("flaky_det".into(), "latency".into())));

    // Step 5: Verify validate_event_for_append rejects malformed RecordReplicateEval
    assert!(validate_event_for_append(&EggEvent::RecordReplicateEval {
        art_id: "bad<id>".into(),
        metric: "auc".into(),
        value: 0.9,
        replicate_key: "seed=1".into(),
        run_id: None,
        actor: "critic".into(),
        harness_art: "eval_harness".into(),
    })
    .is_err());
    assert!(validate_event_for_append(&EggEvent::RecordReplicateEval {
        art_id: "ok_art".into(),
        metric: "auc".into(),
        value: f64::NAN,
        replicate_key: "seed=1".into(),
        run_id: None,
        actor: "critic".into(),
        harness_art: "eval_harness".into(),
    })
    .is_err());
    assert!(validate_event_for_append(&EggEvent::RecordReplicateEval {
        art_id: "ok_art".into(),
        metric: "auc".into(),
        value: 0.9,
        replicate_key: "   ".into(),
        run_id: None,
        actor: "critic".into(),
        harness_art: "eval_harness".into(),
    })
    .is_err());
}

#[test]
fn plane8_declare_metric_proxy_guard_noise_floor_and_sweep_points() {
    // Part A: Proxy metric blocks OpenBestOf pre-spawn with proto-error & hazard bit 4
    let mut proxy_mem = EggMind::new("proxy_guard_root");
    reg_art(&mut proxy_mem, "plan_art", "planner", None, None, None);
    proxy_mem
        .apply(EggEvent::DeclareMetric {
            metric: "knn_top1".into(),
            role: MetricRole::Proxy,
            noise_floor: 0.0,
            min_sweep_points: 0,
        })
        .unwrap();
    proxy_mem
        .apply(
            UnifiedEvent::AddRefinement {
                htn_id: "proxy_guard_root".into(),
                plan_id: "p1".into(),
                subgoal: UnifiedGoal::open_best_of(
                    Dir::Max,
                    "knn_top1",
                    "best_model",
                    "encoder_choice",
                ),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();

    let sp = proxy_mem.tick().unwrap();
    assert!(
        sp.proto_errors.iter().any(|(k, t, d)| {
            k == "proxy-choice-metric"
                && t == "encoder_choice"
                && d.contains("Proxy metric")
        }),
        "expected proxy-choice-metric proto-error, got: {:?}",
        sp.proto_errors
    );
    assert_ne!(
        sp.session_hazards & 16,
        0,
        "expected hazard bit 4 (16) set, got {:b}",
        sp.session_hazards
    );
    let (compact_p, mask_p) = sp.render_compact(1500);
    assert_eq!(mask_p & sp.session_hazards, sp.session_hazards);
    assert!(compact_p.contains("proxy-choice-metric"));

    // Part B: Gold metric with noise_floor=0.0173 emits within-noise-floor warning when margin=0.0055
    let mut mem = EggMind::new("noise_floor_root");
    reg_art(&mut mem, "harness", "ci", None, None, None);
    reg_art(&mut mem, "plan_art", "planner", None, None, None);

    mem.apply(EggEvent::DeclareMetric {
        metric: "macro_auc".into(),
        role: MetricRole::Gold,
        noise_floor: 0.0173,
        min_sweep_points: 3,
    })
    .unwrap();

    for name in ["model_a", "model_b"] {
        mem.apply(
            UnifiedEvent::DefineSpec {
                name: name.into(),
                dom: schema("Audio"),
                cod: schema("Score"),
            }
            .into(),
        )
        .unwrap();
    }

    mem.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "noise_floor_root".into(),
            plan_id: "p1".into(),
            subgoal: UnifiedGoal::open_best_of(Dir::Max, "macro_auc", "best_model", "auc_choice"),
            support_art: "plan_art".into(),
        }
        .into(),
    )
    .unwrap();

    for (aid, sp_name, tag) in [
        ("a", "model_a", "tag_a"),
        ("b", "model_b", "tag_b"),
    ] {
        mem.apply(
            UnifiedEvent::AddCandidate {
                choice: "auc_choice".into(),
                approach_id: aid.into(),
                subgoal: UnifiedGoal::require(spec(sp_name), tag, Pred::ge("macro_auc", 0.90)),
                target_tag: tag.into(),
                support_art: "plan_art".into(),
            }
            .into(),
        )
        .unwrap();
    }
    mem.apply(
        UnifiedEvent::CloseChoice {
            choice: "auc_choice".into(),
        }
        .into(),
    )
    .unwrap();

    reg_art(
        &mut mem,
        "art_a",
        "builder_a",
        Some(schema("Audio")),
        Some(schema("Score")),
        Some(spec("model_a")),
    );
    prove_art(&mut mem, "art_a", "harness");
    reg_art(
        &mut mem,
        "art_b",
        "builder_b",
        Some(schema("Audio")),
        Some(schema("Score")),
        Some(spec("model_b")),
    );
    prove_art(&mut mem, "art_b", "harness");

    // art_a: 3 seeds -> perf-lo = 0.9855
    for (rk, v) in [("s1", 0.9855), ("s2", 0.9860), ("s3", 0.9862)] {
        mem.apply(EggEvent::RecordReplicateEval {
            art_id: "art_a".into(),
            metric: "macro_auc".into(),
            value: v,
            replicate_key: rk.into(),
            run_id: None,
            actor: "critic".into(),
            harness_art: "harness".into(),
        })
        .unwrap();
    }
    // art_b: only 2 seeds -> perf-lo = 0.9800 (gap = 0.0055 < noise_floor 0.0173, AND < min_sweep_points 3)
    for (rk, v) in [("s1", 0.9800), ("s2", 0.9805)] {
        mem.apply(EggEvent::RecordReplicateEval {
            art_id: "art_b".into(),
            metric: "macro_auc".into(),
            value: v,
            replicate_key: rk.into(),
            run_id: None,
            actor: "critic".into(),
            harness_art: "harness".into(),
        })
        .unwrap();
    }

    let snap = mem.tick().unwrap();
    assert!(snap.proto_errors.is_empty());
    assert_eq!(snap.root_status, RootStatus::Done);
    assert_eq!(
        snap.selected_winners.get("best_model").map(String::as_str),
        Some("art_a")
    );
    assert_eq!(
        snap.metric_specs.get("macro_auc"),
        Some(&(MetricRole::Gold, 0.0173, 3))
    );
    assert!(
        snap.ds_warnings.iter().any(|w| {
            w.contains("Choice 'auc_choice' margin (0.0055) on 'macro_auc' is below noise_floor (0.0173)")
        }),
        "expected noise_floor warning, got: {:?}",
        snap.ds_warnings
    );
    assert!(
        snap.ds_warnings
            .iter()
            .any(|w| w.contains("Artifact 'art_b' on 'macro_auc' has 2 replicate(s) < min_sweep_points (3)")),
        "expected min_sweep_points warning, got: {:?}",
        snap.ds_warnings
    );

    let (compact, mask) = snap.render_compact(1500);
    assert_eq!(mask & snap.session_hazards, snap.session_hazards);
    assert!(compact.contains("## DS Warnings"));
    assert!(compact.contains("noise_floor"));
}

#[test]
fn plane8_resolve_hyp_null_result_refutation_and_reconciliation() {
    let mut mem = EggMind::new("qfm_ablation_hyp");
    reg_art(&mut mem, "harness", "ci", None, None, None);
    reg_art(&mut mem, "plan_art", "planner", None, None, None);

    let hyp = Hyp::scoped("source_scaling_beats_noise", "qfm_v2");
    let resolve_goal = UnifiedGoal::resolve_hyp(hyp.clone(), 2);

    mem.apply(
        UnifiedEvent::AddRefinement {
            htn_id: "qfm_ablation_hyp".into(),
            plan_id: "p1".into(),
            subgoal: resolve_goal,
            support_art: "plan_art".into(),
        }
        .into(),
    )
    .unwrap();

    // Initially unresolved -> frontier.test asks for Tier 2 test
    let s0 = mem.tick().unwrap();
    assert_eq!(s0.root_status, RootStatus::Active);
    assert!(s0
        .frontier
        .test
        .contains(&("source_scaling_beats_noise".into(), "qfm_v2".into(), 2)));
    assert!(s0.resolved_hyps.is_empty());

    // Add Tier-2 REFUTATION on a verified artifact -> ResolveHyp reduces cleanly to $DONE!
    reg_art(&mut mem, "ablation_refute_art", "scientist_a", None, None, None);
    prove_art(&mut mem, "ablation_refute_art", "harness");
    mem.apply(
        UnifiedEvent::RecordEvidence {
            ev_id: "ev_refute_1".into(),
            hyp: hyp.clone(),
            polarity: Polarity::Refutes,
            tier: 2,
            art_id: "ablation_refute_art".into(),
            facet: "*".into(),
            run_id: Some("run_ablation_01".into()),
            seed: Some("42".into()),
            split_hash: Some("sha256:split_v2".into()),
        }
        .into(),
    )
    .unwrap();

    let s1 = mem.tick().unwrap();
    assert_eq!(
        s1.root_status,
        RootStatus::Done,
        "Tier-2 refutation must resolve ResolveHyp to $DONE (not $DEAD!)"
    );
    assert_eq!(
        s1.resolved_hyps
            .get("source_scaling_beats_noise@qfm_v2")
            .map(String::as_str),
        Some("REFUTED (tier=2)")
    );
    assert!(s1.frontier.test.is_empty());
    assert!(s1.frontier.reconcile.is_empty());

    let (compact_1, mask_1) = s1.render_compact(1500);
    assert_eq!(mask_1 & s1.session_hazards, s1.session_hazards);
    assert!(compact_1.contains("## Resolved Hypotheses"));
    assert!(compact_1.contains("REFUTED (tier=2)"));

    // Now add conflicting Tier-2 SUPPORT -> triggers frontier.reconcile!
    reg_art(&mut mem, "ablation_support_art", "scientist_b", None, None, None);
    prove_art(&mut mem, "ablation_support_art", "harness");
    mem.apply(
        UnifiedEvent::RecordEvidence {
            ev_id: "ev_support_1".into(),
            hyp: hyp.clone(),
            polarity: Polarity::Supports,
            tier: 2,
            art_id: "ablation_support_art".into(),
            facet: "*".into(),
            run_id: Some("run_ablation_02".into()),
            seed: Some("7".into()),
            split_hash: Some("sha256:split_v2".into()),
        }
        .into(),
    )
    .unwrap();

    let s2 = mem.tick().unwrap();
    assert_eq!(s2.root_status, RootStatus::Active);
    assert!(s2
        .frontier
        .reconcile
        .contains(&("source_scaling_beats_noise".into(), "qfm_v2".into(), 2)));
    assert!(s2.resolved_hyps.is_empty());

    // Adjudicate as Refutes with a verified meta artifact -> reduces back to $DONE!
    reg_art(&mut mem, "meta_adjudication", "lead_critic", None, None, None);
    prove_art(&mut mem, "meta_adjudication", "harness");
    mem.apply(
        UnifiedEvent::RecordAdjudication {
            hyp: hyp.clone(),
            outcome: Polarity::Refutes,
            meta_art: "meta_adjudication".into(),
        }
        .into(),
    )
    .unwrap();

    let s3 = mem.tick().unwrap();
    assert_eq!(s3.root_status, RootStatus::Done);
    assert_eq!(
        s3.resolved_hyps
            .get("source_scaling_beats_noise@qfm_v2")
            .map(String::as_str),
        Some("REFUTED (tier=2)")
    );
    assert!(s3.frontier.reconcile.is_empty());
}

#[test]
fn plane8_acquire_resource_exclusive_pool_and_release_worker() {
    let mut mem = EggMind::new("gpu_pool_root");

    // 1 worker acquires exclusive RTX 3090 pool -> clean
    mem.apply(EggEvent::AcquireResource {
        worker_id: "w_train_1".into(),
        pool: "gpu:rtx3090".into(),
        capacity: 1,
    })
    .unwrap();
    // Idempotent re-acquire by the same worker -> still 1 worker, no contention
    mem.apply(EggEvent::AcquireResource {
        worker_id: "w_train_1".into(),
        pool: "gpu:rtx3090".into(),
        capacity: 1,
    })
    .unwrap();

    let s1 = mem.tick().unwrap();
    assert_eq!(
        s1.active_resources.get("gpu:rtx3090"),
        Some(&vec!["w_train_1".to_string()])
    );
    assert!(s1.proto_errors.is_empty());
    assert_eq!(s1.session_hazards & 16, 0);

    // 2nd concurrent worker acquires same capacity=1 pool -> resource-contention proto-error + bit 4!
    mem.apply(EggEvent::AcquireResource {
        worker_id: "w_train_2".into(),
        pool: "gpu:rtx3090".into(),
        capacity: 1,
    })
    .unwrap();

    let s2 = mem.tick().unwrap();
    assert_eq!(
        s2.active_resources.get("gpu:rtx3090"),
        Some(&vec!["w_train_1".to_string(), "w_train_2".to_string()])
    );
    assert!(
        s2.proto_errors.iter().any(|(k, t, d)| {
            k == "resource-contention"
                && t == "gpu:rtx3090"
                && d.contains("2 active workers exceed pool capacity 1")
        }),
        "expected resource-contention proto-error, got: {:?}",
        s2.proto_errors
    );
    assert_ne!(s2.session_hazards & 16, 0);
    let (compact_2, mask_2) = s2.render_compact(1500);
    assert_eq!(mask_2 & s2.session_hazards, s2.session_hazards);
    assert!(compact_2.contains("resource-contention"));

    // ReleaseWorker automatically releases all pools held by w_train_1 and clears contention!
    mem.apply(
        UnifiedEvent::ReleaseWorker {
            worker_id: "w_train_1".into(),
        }
        .into(),
    )
    .unwrap();

    let s3 = mem.tick().unwrap();
    assert_eq!(
        s3.active_resources.get("gpu:rtx3090"),
        Some(&vec!["w_train_2".to_string()])
    );
    assert!(s3.proto_errors.is_empty());
    assert_eq!(s3.session_hazards & 16, 0);
}

#[test]
fn plane8_record_evidence_lineage_and_legacy_jsonl_roundtrip() {
    let path = tmp_jsonl_path("lineage_roundtrip");

    // 1. Verify legacy RecordEvidence JSON (no run_id/seed/split_hash) deserializes cleanly
    let legacy_json = r#"{"event":"RecordEvidence","ev_id":"ev_legacy","hyp":{"claim":"legacy_claim","scope":"s1"},"polarity":"Supports","tier":2,"art_id":"art_1","facet":"*"}"#;
    let legacy_ev: UnifiedEvent = serde_json::from_str(legacy_json).unwrap();
    match &legacy_ev {
        UnifiedEvent::RecordEvidence {
            run_id,
            seed,
            split_hash,
            ..
        } => {
            assert!(run_id.is_none());
            assert!(seed.is_none());
            assert!(split_hash.is_none());
        }
        other => panic!("expected RecordEvidence, got {other:?}"),
    }
    // Re-serializing legacy event omits None fields via skip_serializing_if
    let re_ser = serde_json::to_string(&legacy_ev).unwrap();
    assert!(!re_ser.contains("run_id"));
    assert!(!re_ser.contains("seed"));
    assert!(!re_ser.contains("split_hash"));

    // 2. Verify new RecordEvidence WITH lineage serializes and deserializes alongside legacy events
    let lineage_ev = UnifiedEvent::RecordEvidence {
        ev_id: "ev_lineage".into(),
        hyp: Hyp::scoped("lineage_claim", "s1"),
        polarity: Polarity::Refutes,
        tier: 2,
        art_id: "art_1".into(),
        facet: "*".into(),
        run_id: Some("run_2026_09".into()),
        seed: Some("1530874460".into()),
        split_hash: Some("blake3:9f86d081".into()),
    };
    let lineage_json = serde_json::to_string(&lineage_ev).unwrap();
    assert!(lineage_json.contains("\"run_id\":\"run_2026_09\""));
    assert!(lineage_json.contains("\"seed\":\"1530874460\""));
    assert!(lineage_json.contains("\"split_hash\":\"blake3:9f86d081\""));

    // 3. Full JSONL append-batch + reload round-trip covering all Plane-8 events
    let events: Vec<EggEvent> = vec![
        UnifiedEvent::Init {
            root_idea: "plane8_jsonl_root".into(),
        }
        .into(),
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "harness".into(),
                author: "ci".into(),
                content_sha: "sha_h".into(),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
        UnifiedEvent::RegisterArtifact {
            record: UnifiedArtifact {
                id: "art_1".into(),
                author: "builder".into(),
                content_sha: "sha_a1".into(),
                dom: None,
                cod: None,
                implements: None,
                uses: vec![],
                perf_metrics: vec![],
            },
        }
        .into(),
        UnifiedEvent::RecordCheckPass {
            art_id: "art_1".into(),
            kind: CheckKind::Mech,
            actor: "ci".into(),
            harness_art: "harness".into(),
        }
        .into(),
        UnifiedEvent::RecordCheckPass {
            art_id: "art_1".into(),
            kind: CheckKind::Critic,
            actor: "critic".into(),
            harness_art: "harness".into(),
        }
        .into(),
        legacy_ev.into(),
        lineage_ev.into(),
        EggEvent::DeclareMetric {
            metric: "auc".into(),
            role: MetricRole::Gold,
            noise_floor: 0.01,
            min_sweep_points: 2,
        },
        EggEvent::RecordReplicateEval {
            art_id: "art_1".into(),
            metric: "auc".into(),
            value: 0.985,
            replicate_key: "seed=42".into(),
            run_id: Some("r1".into()),
            actor: "critic".into(),
            harness_art: "harness".into(),
        },
        EggEvent::RecordReplicateEval {
            art_id: "art_1".into(),
            metric: "auc".into(),
            value: 0.988,
            replicate_key: "seed=7".into(),
            run_id: Some("r2".into()),
            actor: "critic".into(),
            harness_art: "harness".into(),
        },
        EggEvent::AcquireResource {
            worker_id: "w1".into(),
            pool: "gpu:a100".into(),
            capacity: 1,
        },
        UnifiedEvent::AddRefinement {
            htn_id: "plane8_jsonl_root".into(),
            plan_id: "p1".into(),
            subgoal: UnifiedGoal::and(
                UnifiedGoal::resolve_hyp(Hyp::scoped("legacy_claim", "s1"), 2),
                UnifiedGoal::resolve_hyp(Hyp::scoped("lineage_claim", "s1"), 2),
            ),
            support_art: "art_1".into(),
        }
        .into(),
    ];

    EggMind::append_batch_jsonl(&path, &events).unwrap();
    let loaded = EggMind::load_jsonl(&path).unwrap();
    let snap = loaded.tick().unwrap();

    assert_eq!(snap.root_status, RootStatus::Done);
    assert_eq!(
        snap.resolved_hyps.get("legacy_claim@s1").map(String::as_str),
        Some("SUPPORTED (tier=2)")
    );
    assert_eq!(
        snap.resolved_hyps
            .get("lineage_claim@s1")
            .map(String::as_str),
        Some("REFUTED (tier=2)")
    );
    assert_eq!(
        snap.replicate_envelopes.get(&("art_1".into(), "auc".into())),
        Some(&(0.985, 0.988, 2, 2))
    );
    assert_eq!(
        snap.active_resources.get("gpu:a100"),
        Some(&vec!["w1".to_string()])
    );
    assert!(snap.proto_errors.is_empty());

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.lock", path.display()));
}
