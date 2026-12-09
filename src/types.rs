//! Shared domain types, algebraic term expressions, and term DSL parser.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

// ============================================================================
// 1. Coordination, Verification & Epistemic Enums
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Hyp {
    pub claim: String,
    pub scope: String,
}

impl Hyp {
    pub fn scoped(claim: impl Into<String>, scope: impl Into<String>) -> Self {
        Self {
            claim: claim.into(),
            scope: scope.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dir {
    Max,
    Min,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum MetricRole {
    #[default]
    Gold,
    Proxy,
    Diagnostic,
}

impl MetricRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            MetricRole::Gold => "gold",
            MetricRole::Proxy => "proxy",
            MetricRole::Diagnostic => "diagnostic",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Pred {
    Ge(String, f64),
    Lt(String, f64),
    Le(String, f64),
    MinSeeds(String, i64),
    MaxSpread(String, f64),
    And(Box<Pred>, Box<Pred>),
}

impl Pred {
    pub fn ge(metric: impl Into<String>, thresh: f64) -> Self {
        Self::Ge(metric.into(), thresh)
    }
    pub fn lt(metric: impl Into<String>, thresh: f64) -> Self {
        Self::Lt(metric.into(), thresh)
    }
    pub fn le(metric: impl Into<String>, thresh: f64) -> Self {
        Self::Le(metric.into(), thresh)
    }
    pub fn min_seeds(metric: impl Into<String>, n: i64) -> Self {
        Self::MinSeeds(metric.into(), n)
    }
    pub fn max_spread(metric: impl Into<String>, max_delta: f64) -> Self {
        Self::MaxSpread(metric.into(), max_delta)
    }
    pub fn and(a: Pred, b: Pred) -> Self {
        Self::And(Box::new(a), Box::new(b))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Polarity {
    Supports = 1,
    Refutes = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckKind {
    Mech,
    Critic,
}

impl CheckKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            CheckKind::Mech => "mech",
            CheckKind::Critic => "critic",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RootStatus {
    Active,
    Done,
    Dead,
}

// ============================================================================
// 2. Functorial Types & Refinement Term AST + Human/LLM-Friendly DSL Parser
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TyExpr {
    Unit,
    Schema(String),
}

impl TyExpr {
    pub fn parse(s: &str) -> Self {
        let t = s.trim();
        if t.eq_ignore_ascii_case("unit") || t == "()" {
            Self::Unit
        } else {
            Self::Schema(t.to_string())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TermExpr {
    SpecAtom(String),
    And(Box<TermExpr>, Box<TermExpr>),
    Compose(Box<TermExpr>, Box<TermExpr>),
    App(Box<TermExpr>, Box<TermExpr>),
    Impl(String),
    Tested(String),
    TestedVal(String),
    Proven(String),
    Val(String),
    Id(TyExpr),
}

/// Parses clean LLM-friendly expressions:
///   `spec:clean`, `impl:zscore`, `proven:fast_clean`, `val:raw_csv`, `id:Metrics`,
///   `goal:batch_detector` (expands using `goals` map), `and(a, b)`, `compose(a, b)`, `app(f, x)`
pub fn parse_term(input: &str) -> Result<TermExpr, String> {
    parse_term_with_goals(input, &BTreeMap::new())
}

pub fn parse_term_with_goals(
    input: &str,
    goals: &BTreeMap<String, TermExpr>,
) -> Result<TermExpr, String> {
    let mut p = Parser::new(input, goals);
    let expr = p.parse_expr()?;
    p.skip_ws();
    if p.pos < p.bytes.len() {
        return Err(format!(
            "unexpected trailing input at byte {}: '{}'",
            p.pos,
            &input[p.pos..]
        ));
    }
    Ok(expr)
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    goals: &'a BTreeMap<String, TermExpr>,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str, goals: &'a BTreeMap<String, TermExpr>) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            goals,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_ident(&mut self) -> Result<String, String> {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/') {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(format!("expected identifier at byte {}", self.pos));
        }
        Ok(self.src[start..self.pos].to_string())
    }

    fn expect_char(&mut self, ch: char) -> Result<(), String> {
        self.skip_ws();
        if self.pos < self.bytes.len() && self.bytes[self.pos] as char == ch {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("expected '{ch}' at byte {}", self.pos))
        }
    }

    fn peek_char(&mut self) -> Option<char> {
        self.skip_ws();
        self.bytes.get(self.pos).map(|&b| b as char)
    }

    fn parse_expr(&mut self) -> Result<TermExpr, String> {
        let head = self.parse_ident()?;
        match self.peek_char() {
            Some(':') => {
                self.pos += 1; // consume ':'
                let name = self.parse_ident()?;
                match head.as_str() {
                    "spec" => Ok(TermExpr::SpecAtom(name)),
                    "impl" => Ok(TermExpr::Impl(name)),
                    "tested" => Ok(TermExpr::Tested(name)),
                    "testedval" => Ok(TermExpr::TestedVal(name)),
                    "proven" => Ok(TermExpr::Proven(name)),
                    "val" => Ok(TermExpr::Val(name)),
                    "id" => Ok(TermExpr::Id(TyExpr::parse(&name))),
                    "goal" => self.goals.get(&name).cloned().ok_or_else(|| {
                        format!(
                            "unknown goal alias 'goal:{name}' (defined goals: {:?})",
                            self.goals.keys().collect::<Vec<_>>()
                        )
                    }),
                    other => Err(format!(
                        "unknown prefix '{other}:' (use spec:, impl:, tested:, proven:, val:, id:, goal:)"
                    )),
                }
            }
            Some('(') => {
                self.pos += 1; // consume '('
                let mut args = vec![self.parse_expr()?];
                while self.peek_char() == Some(',') {
                    self.pos += 1;
                    args.push(self.parse_expr()?);
                }
                self.expect_char(')')?;
                if args.len() < 2 {
                    return Err(format!("'{head}(...)' requires at least 2 arguments"));
                }
                match head.as_str() {
                    "and" => Ok(args
                        .into_iter()
                        .reduce(|a, b| TermExpr::And(Box::new(a), Box::new(b)))
                        .unwrap()),
                    "compose" | "seq" => Ok(args
                        .into_iter()
                        .reduce(|a, b| TermExpr::Compose(Box::new(a), Box::new(b)))
                        .unwrap()),
                    "app" => {
                        if args.len() != 2 {
                            return Err("app(fn, arg) requires exactly 2 arguments".into());
                        }
                        let mut it = args.into_iter();
                        let f = it.next().unwrap();
                        let x = it.next().unwrap();
                        Ok(TermExpr::App(Box::new(f), Box::new(x)))
                    }
                    other => Err(format!(
                        "unknown combinator '{other}(...)' (use and, compose, app)"
                    )),
                }
            }
            _ => Err(format!(
                "bare identifier '{head}' — prefix with spec:/impl:/proven:/val: or call and(...)/compose(...)/app(...)"
            )),
        }
    }
}
