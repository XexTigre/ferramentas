use designcraft_review_lab::{Experiment, Judgment, Policy, packet};
use serde::{Deserialize, Serialize};
use std::{env, path::Path, process::ExitCode};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Round {
    a: String,
    b: String,
    judgment: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    policy: Policy,
    brief: String,
    baseline: String,
    rounds: Vec<Round>,
}
#[derive(Serialize)]
struct Summary<'a> {
    status: &'static str,
    original_sha256: String,
    final_sha256: String,
    decisions: &'a [designcraft_review_lab::Decision],
    reported_tokens: u64,
    rating_limitation: &'static str,
}
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("prepare") if args.len() == 4 => {
            let pdf = args.get(2).ok_or("PDF missing")?;
            let out = args.get(3).ok_or("output missing")?;
            let p = packet::prepare(Path::new(pdf), Path::new(out))?;
            println!("Captured {} pages and {} macro/micro views in {} ms", p.geometry.len(), p.views.len(), p.capture_millis);
        }
        Some("evaluate") if args.len() == 3 => {
            let path = Path::new(args.get(2).ok_or("manifest missing")?);
            let root = path.parent().unwrap_or(Path::new("."));
            let input: Run = serde_json::from_slice(&packet::read_bounded(path, 4 * 1024 * 1024)?).map_err(|e| e.to_string())?;
            input.policy.validate()?;
            if input.rounds.is_empty() || input.rounds.len() > input.policy.max_rounds {
                return Err("require 1..max_rounds closed comparisons".into());
            }
            let brief = packet::read_bounded(&packet::absolute(root, &input.brief), 1024 * 1024)?;
            if designcraft_review_lab::digest(&brief) != input.policy.brief_sha256 {
                return Err("brief differs from preregistered digest".into());
            }
            let baseline = packet::load(&packet::absolute(root, &input.baseline))?;
            let original_sha256 = baseline.pdf_sha256.clone();
            let mut experiment = Experiment::new(input.policy, baseline)?;
            for round in input.rounds {
                let a = packet::load(&packet::absolute(root, &round.a))?;
                let b = packet::load(&packet::absolute(root, &round.b))?;
                let j: Judgment = serde_json::from_slice(&packet::read_bounded(&packet::absolute(root, &round.judgment), 1024 * 1024)?)
                    .map_err(|e| e.to_string())?;
                experiment.review(&a, &b, &j)?;
            }
            let fixtures = experiment.decisions.iter().any(|d| d.origin == designcraft_review_lab::Origin::Fixture);
            let summary = Summary {
                status: if fixtures { "fixture_simulation_not_quality_proof" } else { "conditional_on_unverified_judge_ratings" },
                original_sha256,
                final_sha256: experiment.incumbent.pdf_sha256.clone(),
                decisions: &experiment.decisions,
                reported_tokens: experiment.reported_tokens,
                rating_limitation: "View citations do not prove a model saw or understood images. Reported tokens are not audited billing. No universal optimality or quality guarantee is inferred.",
            };
            println!("{}", serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?);
        }
        _ => return Err("usage: designcraft-review-lab prepare INPUT.pdf NEW_EVIDENCE_DIR | evaluate RUN.json".into()),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("review-lab: {e}");
            ExitCode::FAILURE
        }
    }
}
