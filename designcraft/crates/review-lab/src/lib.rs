//! Offline experiment policy. This verifies evidence and decisions, not the truth of aesthetic ratings.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub mod packet;

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub brief_sha256: String,
    /// User fit, identity, distinctiveness, hierarchy, execution. Provisional, not an optimum.
    pub weights: [f64; 5],
    pub minimum_gain: f64,
    pub max_rounds: usize,
    pub token_budget: u64,
    pub max_file_growth: f64,
}
impl Policy {
    pub fn validate(&self) -> Result<(), String> {
        if self.brief_sha256.len() != 64 || !self.brief_sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("brief hash must be SHA-256".into());
        }
        if self.weights.iter().any(|v| !v.is_finite() || *v < 0.0) || (self.weights.iter().sum::<f64>() - 1.0).abs() > 1e-9 {
            return Err("weights must be finite, nonnegative and sum to one".into());
        }
        if !(1..=10).contains(&self.max_rounds)
            || !self.minimum_gain.is_finite()
            || self.minimum_gain <= 0.0
            || self.minimum_gain > 100.0
            || self.token_budget == 0
            || !self.max_file_growth.is_finite()
            || self.max_file_growth < 1.0
        {
            return Err("invalid round, gain or budget limits".into());
        }
        Ok(())
    }
    pub fn score(&self, ratings: &[f64; 5]) -> f64 {
        self.weights.iter().zip(ratings).map(|(w, v)| w * v).sum()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rating {
    pub dimensions: [f64; 5],
    pub macro_quality: f64,
    pub micro_quality: f64,
}
impl Rating {
    fn valid(&self) -> bool {
        self.dimensions.iter().chain([&self.macro_quality, &self.micro_quality]).all(|x| x.is_finite() && (0.0..=100.0).contains(x))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Fixture,
    Human,
    Model,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Judgment {
    pub origin: Origin,
    /// An identifier supplied by the operator; not cryptographic authentication of a judge.
    pub judge_id: String,
    pub brief_sha256: String,
    pub a_pdf_sha256: String,
    pub b_pdf_sha256: String,
    pub a: Rating,
    pub b: Rating,
    /// Every macro and micro view from both packets must be cited as PDF_HASH:VIEW_ID.
    pub seen_views: Vec<String>,
    pub macro_observation: String,
    pub micro_observation: String,
    pub user_tradeoff: String,
    /// Reported usage, not an independent billing measurement.
    pub reported_tokens: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Decision {
    pub round: usize,
    pub accepted: bool,
    pub incumbent_sha256: String,
    pub candidate_sha256: String,
    pub gain: f64,
    pub reasons: Vec<String>,
    pub origin: Origin,
}

pub struct Experiment {
    pub policy: Policy,
    original_text: String,
    original_geometry: Vec<[f64; 2]>,
    original_bytes: u64,
    seen_visuals: BTreeSet<String>,
    pub incumbent: packet::Packet,
    pub decisions: Vec<Decision>,
    pub reported_tokens: u64,
}
impl Experiment {
    pub fn new(policy: Policy, baseline: packet::Packet) -> Result<Self, String> {
        policy.validate()?;
        baseline.validate()?;
        Ok(Self {
            policy,
            original_text: baseline.text_sha256.clone(),
            original_geometry: baseline.geometry.clone(),
            original_bytes: baseline.bytes,
            seen_visuals: [baseline.visual_signature()].into_iter().collect(),
            incumbent: baseline,
            decisions: vec![],
            reported_tokens: 0,
        })
    }
    /// A or B can be incumbent, allowing a seeded blinded order outside this evaluator.
    pub fn review(&mut self, a: &packet::Packet, b: &packet::Packet, j: &Judgment) -> Result<&Decision, String> {
        if self.decisions.len() >= self.policy.max_rounds {
            return Err("round limit reached".into());
        }
        a.validate()?;
        b.validate()?;
        if j.brief_sha256 != self.policy.brief_sha256
            || j.a_pdf_sha256 != a.pdf_sha256
            || j.b_pdf_sha256 != b.pdf_sha256
            || j.judge_id.trim().is_empty()
            || !j.a.valid()
            || !j.b.valid()
        {
            return Err("invalid judgment binding or ratings".into());
        }
        if [&j.macro_observation, &j.micro_observation, &j.user_tradeoff].iter().any(|s| s.trim().len() < 20) {
            return Err("specific macro, micro and user observations are required".into());
        }
        let expected: BTreeSet<_> = a.citations().into_iter().chain(b.citations()).collect();
        let seen: BTreeSet<_> = j.seen_views.iter().cloned().collect();
        if seen != expected || seen.len() != j.seen_views.len() {
            return Err("every macro and micro evidence view must be cited exactly once".into());
        }
        let (candidate, old, new) = if a.pdf_sha256 == self.incumbent.pdf_sha256 && b.pdf_sha256 != a.pdf_sha256 {
            (b, &j.a, &j.b)
        } else if b.pdf_sha256 == self.incumbent.pdf_sha256 && a.pdf_sha256 != b.pdf_sha256 {
            (a, &j.b, &j.a)
        } else {
            return Err("pair must contain current incumbent and a different candidate".into());
        };
        let tokens = self.reported_tokens.checked_add(j.reported_tokens).ok_or("token counter overflow")?;
        if tokens > self.policy.token_budget {
            return Err("reported token budget exceeded".into());
        }
        let gain = self.policy.score(&new.dimensions) - self.policy.score(&old.dimensions);
        let mut reasons = vec![];
        if candidate.text_sha256 != self.original_text {
            reasons.push("content_changed".into());
        }
        if candidate.geometry != self.original_geometry {
            reasons.push("page_geometry_changed".into());
        }
        if candidate.bytes as f64 > self.original_bytes as f64 * self.policy.max_file_growth {
            reasons.push("file_growth_exceeded".into());
        }
        if new.macro_quality < old.macro_quality || new.micro_quality < old.micro_quality {
            reasons.push("macro_or_micro_regression".into());
        }
        if new.dimensions.iter().zip(old.dimensions).any(|(n, o)| *n < o) {
            reasons.push("rubric_dimension_regression".into());
        }
        if gain + 1e-9 < self.policy.minimum_gain {
            reasons.push("insufficient_gain".into());
        }
        let old_images: BTreeSet<_> = self.incumbent.views.iter().map(|v| v.sha256.as_str()).collect();
        if candidate.views.iter().all(|v| old_images.contains(v.sha256.as_str())) {
            reasons.push("no_visual_change".into());
        }
        if self.seen_visuals.contains(&candidate.visual_signature()) {
            reasons.push("visual_state_already_evaluated".into());
        }
        let accepted = reasons.is_empty();
        let decision = Decision {
            round: self.decisions.len() + 1,
            accepted,
            incumbent_sha256: self.incumbent.pdf_sha256.clone(),
            candidate_sha256: candidate.pdf_sha256.clone(),
            gain,
            reasons,
            origin: j.origin.clone(),
        };
        self.reported_tokens = tokens;
        self.seen_visuals.insert(candidate.visual_signature());
        if accepted {
            self.incumbent = candidate.clone();
        }
        self.decisions.push(decision);
        self.decisions.last().ok_or_else(|| "decision not recorded".into())
    }
}

/// Exact one-sided sign test. One independent held-out document per win/loss, not one revision.
/// Ties excluded; use Bonferroni or a preregistered correction for multiple configurations.
pub fn sign_test(wins: u32, losses: u32) -> Result<f64, String> {
    let n = wins.checked_add(losses).ok_or("sample overflow")?;
    if n == 0 || n > 512 {
        return Err("require 1..512 independent non-tied document pairs".into());
    }
    let mut p = 2.0_f64.powi(-(n as i32));
    let mut tail = 0.0;
    for k in 0..=n {
        if k >= wins {
            tail += p;
        }
        if k < n {
            p *= f64::from(n - k) / f64::from(k + 1);
        }
    }
    Ok(tail.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests;
