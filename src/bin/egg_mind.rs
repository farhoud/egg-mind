//! `egg_mind`: Unified v6 CLI with atomic `append-batch`, Galois-sound `next-step`,
//! proven interface map (`interfaces`), and full JSONL event log compatibility.

use std::env;
use std::path::Path;
use std::process;

use egg_mind::{parse_term_with_goals, EggEvent, EggMind, TyExpr, UnifiedEvent};

fn die(msg: &str) -> ! {
    eprintln!("error: {msg}");
    process::exit(1);
}

fn parse_event(raw: &str) -> Result<EggEvent, String> {
    if let Ok(v5) = serde_json::from_str::<EggEvent>(raw) {
        return Ok(v5);
    }
    let v4: UnifiedEvent = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    Ok(EggEvent::V4 { inner: v4 })
}

fn print_help(topic: Option<&str>) {
    match topic {
        Some("append") | Some("append-batch") => {
            println!(
                "Usage:\n  egg_mind <log.jsonl> append '<json_event>'\n  egg_mind <log.jsonl> append-batch '[<json_event>, ...]'\n\nRun `egg_mind schema` to list all V4/V5/V6 event JSON shapes."
            );
        }
        Some("next-step") => {
            println!(
                "Usage:\n  egg_mind <log.jsonl> next-step [max_chars]\n\nRenders a Galois-sound budgeted snapshot (default max_chars=1500)."
            );
        }
        Some("interfaces") => {
            println!(
                "Usage:\n  egg_mind <log.jsonl> interfaces [--compact]\n\nPrints proven, non-stale, non-retracted InterfaceCards as JSON or compact markdown."
            );
        }
        _ => {
            println!(
                "Usage:\n  egg_mind <log.jsonl> <command> [args...]\n  egg_mind <help [cmd] | schema [event]>\n\nCommands:\n  init <root_idea>                  Initialize a fresh event log\n  define-spec <name> <dom> <cod>    Define a typed spec (Unit or Schema name)\n  decompose-spec <spec> <term_dsl>  Decompose a spec into Compose/And/App leaves\n  watch <name> <term_expr>          Watch a term for provenance extraction\n  set-sla <metric> <min_lo> <max_hi> Set a hard performance SLA interval\n  append '<json_event>'             Atomically validate & append one event\n  append-batch '<json_array>'       Atomically validate & append a batch of events\n  next-step [max_chars]             Render budgeted Galois-sound snapshot (default 1500)\n  interfaces [--compact]            Print proven interface map (JSON or compact lines)\n  tick                              Dump full EggSnapshot JSON\n  schema [event]                    Print V4/V5/V6 event JSON schemas\n  help [cmd]                        Show command help"
            );
        }
    }
}

fn print_schema(filter: Option<&str>) {
    let entries: &[(&str, &str)] = &[
        ("Init", r#"{"event":"Init","root_idea":"<id>"}"#),
        ("DefineSpec", r#"{"event":"DefineSpec","name":"<s>","dom":"Unit"|{"Schema":"T"},"cod":...}"#),
        ("DecomposeSpec", r#"{"event":"DecomposeSpec","spec_name":"<s>","body":{"Compose":[<term>,<term>]}}"#),
        ("WatchTerm", r#"{"event":"WatchTerm","name":"<n>","term":{"SpecAtom":"<s>"}}"#),
        ("SetSla", r#"{"event":"SetSla","metric":"<m>","min_lo":0.0,"max_hi":25.0}"#),
        ("RegisterArtifact", r#"{"event":"RegisterArtifact","record":{"id":"<a>","author":"<w>","content_sha":"<sha>","dom":null,"cod":null,"implements":null,"uses":[],"perf_metrics":[]}}"#),
        ("RecordCheckPass", r#"{"event":"RecordCheckPass","art_id":"<a>","kind":"Mech"|"Critic","actor":"<actor>","harness_art":"<h>"}"#),
        ("RecordEvalPerf", r#"{"event":"RecordEvalPerf","art_id":"<a>","metric":"<m>","lo":1.0,"hi":2.0,"actor":"<actor>","harness_art":"<h>"}"#),
        ("RejectReview", r#"{"event":"RejectReview","art_id":"<a>","target":{"SpecAtom":"<s>"},"feedback":"<=120 chars"}"#),
        ("RecordExploreDone", r#"{"event":"RecordExploreDone","topic":"<t>","report_art":"<a>"}"#),
        ("TagExploreArtifact", r#"{"event":"TagExploreArtifact","art_id":"<a>","topic":"<t>"}"#),
        ("SupersedeArtifact", r#"{"event":"SupersedeArtifact","old_art":"<old>","new_art":"<new>","breaking":false}"#),
        ("SupersedePlan", r#"{"event":"SupersedePlan","htn_id":"<h>","old_plan_id":"<old>","new_plan_id":"<new>"}"#),
        ("RetractArtifact", r#"{"event":"RetractArtifact","art_id":"<a>","reason":"<why>"}"#),
        ("RegisterInterface", r#"{"event":"RegisterInterface","art_id":"<a>","spec_name":"<s>","file":"<path>","exports":["sym"],"signature":"<sig>"}"#),
        ("AddRefinement", r#"{"event":"AddRefinement","htn_id":"<h>","plan_id":"<p>","subgoal":<Goal>,"support_art":"<a>"}"#),
        ("AddCandidate", r#"{"event":"AddCandidate","choice":"<c>","approach_id":"<id>","subgoal":<Goal>,"target_tag":"<t>","support_art":"<a>"}"#),
        ("CloseHtn", r#"{"event":"CloseHtn","htn_id":"<h>"}"#),
        ("CloseChoice", r#"{"event":"CloseChoice","choice":"<c>"}"#),
        ("CapBranch", r#"{"event":"CapBranch","goal":<Goal>}"#),
        ("UncapBranch", r#"{"event":"UncapBranch","goal":<Goal>}"#),
        ("AssignWorker", r#"{"event":"AssignWorker","worker_id":"<w>","goal":<Goal>}"#),
        ("ReleaseWorker", r#"{"event":"ReleaseWorker","worker_id":"<w>"}"#),
        ("FlagFlaw", r#"{"event":"FlagFlaw","art_id":"<a>","facet":"*","reason":"<why>"}"#),
        ("RecordEvidence", r#"{"event":"RecordEvidence","ev_id":"<id>","hyp":{"claim":"<c>","scope":"<s>"},"polarity":"Supports"|"Refutes","tier":2,"art_id":"<a>","facet":"*","run_id":"<opt>","seed":"<opt>","split_hash":"<opt>"}"#),
        ("RecordReplicateEval", r#"{"event":"RecordReplicateEval","art_id":"<a>","metric":"<m>","value":0.985,"replicate_key":"seed=42","run_id":"<opt>","actor":"<actor>","harness_art":"<h>"}"#),
        ("DeclareMetric", r#"{"event":"DeclareMetric","metric":"<m>","role":"Gold"|"Proxy"|"Diagnostic","noise_floor":0.01,"min_sweep_points":3}"#),
        ("AcquireResource", r#"{"event":"AcquireResource","worker_id":"<w>","pool":"gpu:rtx3090","capacity":1}"#),
    ];
    let needle = filter.map(|s| s.to_lowercase());
    let mut matched = 0usize;
    for (name, shape) in entries {
        if let Some(ref q) = needle {
            if !name.to_lowercase().contains(q) {
                continue;
            }
        }
        println!("{name:<20} {shape}");
        matched += 1;
    }
    if matched == 0 {
        die(&format!(
            "no event schema matching '{}'",
            filter.unwrap_or("")
        ));
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 {
        match args[1].as_str() {
            "-h" | "--help" | "help" => {
                print_help(args.get(2).map(|s| s.as_str()));
                return;
            }
            "--schema" | "schema" => {
                print_schema(args.get(2).map(|s| s.as_str()));
                return;
            }
            _ => {}
        }
    }
    if args.len() < 3 {
        eprintln!(
            "Usage: egg_mind <log.jsonl> <init|define-spec|decompose-spec|watch|set-sla|append|append-batch|next-step|interfaces|tick|schema|help> ..."
        );
        process::exit(2);
    }
    let path = Path::new(&args[1]);
    let cmd = args[2].as_str();

    match cmd {
        "help" => {
            print_help(args.get(3).map(|s| s.as_str()));
            return;
        }
        "schema" => {
            print_schema(args.get(3).map(|s| s.as_str()));
            return;
        }
        "init" => {
            if args.len() < 4 {
                die("Usage: init <root_idea>");
            }
            if path.exists() {
                let _ = std::fs::remove_file(path);
            }
            EggMind::append_batch_jsonl(
                path,
                &[EggEvent::V4 {
                    inner: UnifiedEvent::Init {
                        root_idea: args[3].clone(),
                    },
                }],
            )
            .unwrap_or_else(|e| die(&e));
            println!("initialized egg-mind {} with root_idea={}", path.display(), args[3]);
        }
        "define-spec" => {
            if args.len() < 6 {
                die("Usage: define-spec <name> <dom> <cod>");
            }
            let ev = EggEvent::V4 {
                inner: UnifiedEvent::DefineSpec {
                    name: args[3].clone(),
                    dom: TyExpr::parse(&args[4]),
                    cod: TyExpr::parse(&args[5]),
                },
            };
            EggMind::append_batch_jsonl(path, &[ev]).unwrap_or_else(|e| die(&e));
            println!("defined spec {} : {} -> {}", args[3], args[4], args[5]);
        }
        "decompose-spec" => {
            if args.len() < 5 {
                die("Usage: decompose-spec <spec_name> <term_dsl>");
            }
            let watched = EggMind::load_jsonl(path)
                .map(|m| m.base.watched_terms)
                .unwrap_or_default();
            let body = parse_term_with_goals(&args[4], &watched).unwrap_or_else(|e| die(&e));
            let ev = EggEvent::DecomposeSpec {
                spec_name: args[3].clone(),
                body,
            };
            EggMind::append_batch_jsonl(path, &[ev]).unwrap_or_else(|e| die(&e));
            println!("decomposed spec {} = {}", args[3], args[4]);
        }
        "watch" => {
            if args.len() < 5 {
                die("Usage: watch <name> <term_expr>");
            }
            let watched = EggMind::load_jsonl(path)
                .map(|m| m.base.watched_terms)
                .unwrap_or_default();
            let term = parse_term_with_goals(&args[4], &watched).unwrap_or_else(|e| die(&e));
            let ev = EggEvent::V4 {
                inner: UnifiedEvent::WatchTerm {
                    name: args[3].clone(),
                    term,
                },
            };
            EggMind::append_batch_jsonl(path, &[ev]).unwrap_or_else(|e| die(&e));
            println!("watching {} = {}", args[3], args[4]);
        }
        "set-sla" => {
            if args.len() < 6 {
                die("Usage: set-sla <metric> <min_lo> <max_hi>");
            }
            let min_lo: f64 = args[4].parse().unwrap_or_else(|_| die("min_lo must be f64"));
            let max_hi: f64 = args[5].parse().unwrap_or_else(|_| die("max_hi must be f64"));
            let ev = EggEvent::V4 {
                inner: UnifiedEvent::SetSla {
                    metric: args[3].clone(),
                    min_lo,
                    max_hi,
                },
            };
            EggMind::append_batch_jsonl(path, &[ev]).unwrap_or_else(|e| die(&e));
            println!("set SLA {} in [{}, {}]", args[3], min_lo, max_hi);
        }
        "append" => {
            if args.len() < 4 {
                die("Usage: append '<json_event>'");
            }
            let ev = parse_event(&args[3]).unwrap_or_else(|e| die(&e));
            EggMind::append_batch_jsonl(path, &[ev]).unwrap_or_else(|e| die(&e));
            println!("appended ok");
        }
        "append-batch" => {
            if args.len() < 4 {
                die("Usage: append-batch '<json_array_of_events>'");
            }
            let raw_items: Vec<serde_json::Value> =
                serde_json::from_str(&args[3]).unwrap_or_else(|e| die(&e.to_string()));
            let mut events = Vec::with_capacity(raw_items.len());
            for item in raw_items {
                events.push(parse_event(&item.to_string()).unwrap_or_else(|e| die(&e)));
            }
            let n = events.len();
            EggMind::append_batch_jsonl(path, &events).unwrap_or_else(|e| die(&e));
            println!("appended batch ({n} events) ok");
        }
        "tick" => {
            let mem = EggMind::load_jsonl(path).unwrap_or_else(|e| die(&e));
            let snap = mem.tick().unwrap_or_else(|e| die(&e));
            println!("{}", serde_json::to_string_pretty(&snap).unwrap());
        }
        "next-step" => {
            let max_chars: usize = if args.len() >= 4 {
                args[3]
                    .parse()
                    .unwrap_or_else(|_| die("max_chars must be a non-negative integer"))
            } else {
                1500
            };
            let mem = EggMind::load_jsonl(path).unwrap_or_else(|e| die(&e));
            let snap = mem.tick().unwrap_or_else(|e| die(&e));
            let (text, rendered_mask) = snap.render_compact(max_chars);
            debug_assert_eq!(
                rendered_mask & snap.session_hazards,
                snap.session_hazards,
                "Galois soundness violation: rendered_mask={rendered_mask:#b} dropped hazards={:#b}",
                snap.session_hazards
            );
            println!("{text}");
        }
        "interfaces" => {
            let compact = args.iter().skip(3).any(|a| a == "--compact");
            let mem = EggMind::load_jsonl(path).unwrap_or_else(|e| die(&e));
            let snap = mem.tick().unwrap_or_else(|e| die(&e));
            if compact {
                if snap.proven_interfaces.is_empty() {
                    println!("(no proven interfaces)");
                } else {
                    for (spec_name, card) in &snap.proven_interfaces {
                        let exports = if card.exports.is_empty() {
                            String::new()
                        } else {
                            format!(" [{}]", card.exports.join(", "))
                        };
                        let sig = if card.signature.is_empty() {
                            String::new()
                        } else {
                            format!(" :: {}", card.signature)
                        };
                        println!(
                            "- `{spec_name}` ({}): `{}`{exports}{sig}",
                            card.art_id, card.file
                        );
                    }
                }
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&snap.proven_interfaces).unwrap()
                );
            }
        }
        other => die(&format!("unknown command '{other}'")),
    }
}
