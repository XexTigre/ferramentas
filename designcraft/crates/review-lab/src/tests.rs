use super::*;
use packet::{Packet, View};

fn packet(n: u32) -> Packet {
    Packet {
        version: 1,
        pdf: format!("fixture-{n}.pdf"),
        pdf_sha256: digest(format!("pdf{n}").as_bytes()),
        text_sha256: digest(b"preserved text"),
        bytes: 1000,
        geometry: vec![[612.0, 792.0]],
        views: (0..5)
            .map(|i| View {
                id: if i == 0 { "p1-macro".into() } else { format!("p1-micro-{i}") },
                file: format!("{i}.png"),
                sha256: digest(format!("image{n}-{i}").as_bytes()),
                width: 10,
                height: 10,
            })
            .collect(),
        capture_millis: 1,
    }
}
fn policy() -> Policy {
    Policy {
        brief_sha256: digest(b"specific brand brief"),
        weights: [0.3, 0.25, 0.2, 0.15, 0.1],
        minimum_gain: 2.0,
        max_rounds: 10,
        token_budget: 10000,
        max_file_growth: 1.2,
    }
}
fn judgment(a: &Packet, b: &Packet) -> Judgment {
    Judgment {
        origin: Origin::Fixture,
        judge_id: "simulated_judge_not_model".into(),
        brief_sha256: policy().brief_sha256,
        a_pdf_sha256: a.pdf_sha256.clone(),
        b_pdf_sha256: b.pdf_sha256.clone(),
        a: Rating { dimensions: [50.0; 5], macro_quality: 50.0, micro_quality: 50.0 },
        b: Rating { dimensions: [60.0; 5], macro_quality: 60.0, micro_quality: 60.0 },
        seen_views: a.citations().into_iter().chain(b.citations()).collect(),
        macro_observation: "Fixture macro observation; no visual judgment actually performed.".into(),
        micro_observation: "Fixture micro observation; no model inference performed.".into(),
        user_tradeoff: "Fixture user tradeoff for testing the decision policy only.".into(),
        reported_tokens: 100,
    }
}
#[test]
fn exactly_ten_rounds_and_no_eleventh_with_full_macro_micro_coverage() {
    let mut run = Experiment::new(policy(), packet(0)).unwrap();
    for n in 1..=10 {
        let a = run.incumbent.clone();
        let b = packet(n);
        assert!(run.review(&a, &b, &judgment(&a, &b)).unwrap().accepted);
    }
    let a = run.incumbent.clone();
    let b = packet(11);
    assert!(run.review(&a, &b, &judgment(&a, &b)).is_err());
    assert_eq!(run.decisions.len(), 10);
    assert_eq!(run.reported_tokens, 1000);
}
#[test]
fn high_style_ratings_cannot_override_lost_content_or_page_geometry() {
    let a = packet(0);
    let mut b = packet(1);
    b.text_sha256 = digest(b"deleted content");
    b.geometry = vec![[300.0, 400.0]];
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    let d = run.review(&a, &b, &judgment(&a, &b)).unwrap();
    assert!(!d.accepted);
    assert!(d.reasons.contains(&"content_changed".into()));
    assert!(d.reasons.contains(&"page_geometry_changed".into()));
    assert_eq!(run.incumbent.pdf_sha256, a.pdf_sha256);
}
#[test]
fn generic_style_gain_cannot_override_user_fit_or_micro_regression() {
    let a = packet(0);
    let b = packet(1);
    let mut j = judgment(&a, &b);
    j.b.dimensions = [49.0, 100.0, 100.0, 100.0, 100.0];
    j.b.micro_quality = 49.0;
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    let d = run.review(&a, &b, &j).unwrap();
    assert!(!d.accepted);
    assert!(d.gain > 0.0);
}
#[test]
fn missing_micro_evidence_wrong_brief_and_stale_incumbent_fail_closed() {
    let a = packet(0);
    let b = packet(1);
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    let mut j = judgment(&a, &b);
    j.seen_views.pop();
    assert!(run.review(&a, &b, &j).is_err());
    let mut j = judgment(&a, &b);
    j.brief_sha256 = digest(b"different brand");
    assert!(run.review(&a, &b, &j).is_err());
    assert!(run.review(&a, &b, &judgment(&a, &b)).unwrap().accepted);
    let c = packet(2);
    assert!(run.review(&a, &c, &judgment(&a, &c)).is_err());
}
#[test]
fn image_identical_candidate_cannot_win_on_invented_ratings() {
    let a = packet(0);
    let mut b = packet(1);
    b.views = a.views.clone();
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    let d = run.review(&a, &b, &judgment(&a, &b)).unwrap();
    assert!(!d.accepted);
    assert!(d.reasons.contains(&"no_visual_change".into()));
}
#[test]
fn reversed_blind_order_uses_matching_ratings_and_budget_is_enforced() {
    let a = packet(0);
    let b = packet(1);
    let mut j = judgment(&b, &a);
    std::mem::swap(&mut j.a, &mut j.b);
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    assert!(run.review(&b, &a, &j).unwrap().accepted);
    let c = packet(2);
    let mut j = judgment(&b, &c);
    j.reported_tokens = 10001;
    assert!(run.review(&b, &c, &j).is_err());
    assert_eq!(run.reported_tokens, 100);
}
#[test]
fn malformed_metrics_and_unbounded_configurations_are_rejected() {
    let mut p = policy();
    p.max_rounds = 11;
    assert!(p.validate().is_err());
    let mut p = policy();
    p.weights[0] = f64::NAN;
    assert!(p.validate().is_err());
    let a = packet(0);
    let b = packet(1);
    let mut j = judgment(&a, &b);
    j.b.micro_quality = f64::NAN;
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    assert!(run.review(&a, &b, &j).is_err());
}
#[test]
fn exact_sign_test_does_not_treat_ten_revisions_as_independent_documents() {
    assert!((sign_test(10, 0).unwrap() - 1.0 / 1024.0).abs() < 1e-12);
    assert_eq!(sign_test(0, 10).unwrap(), 1.0);
    assert!(sign_test(0, 0).is_err());
    // The API does not infer independence: the protocol must supply one held-out document per pair.
}

#[test]
fn exhaustive_small_domain_preserves_non_regression_for_2187_rating_combinations() {
    let a = packet(0);
    let b = packet(1);
    for mut code in 0..243 {
        let mut scores = [0.0; 5];
        for s in &mut scores {
            *s = f64::from(code % 3) * 50.0;
            code /= 3;
        }
        for macro_score in [0.0, 50.0, 100.0] {
            for micro_score in [0.0, 50.0, 100.0] {
                let mut j = judgment(&a, &b);
                j.b.dimensions = scores;
                j.b.macro_quality = macro_score;
                j.b.micro_quality = micro_score;
                let mut run = Experiment::new(policy(), a.clone()).unwrap();
                let decision = run.review(&a, &b, &j).unwrap();
                if decision.accepted {
                    assert!(scores.iter().all(|v| *v >= 50.0));
                    assert!(macro_score >= 50.0 && micro_score >= 50.0);
                    assert!(decision.gain >= 2.0);
                }
            }
        }
    }
}

#[test]
fn file_growth_is_bounded_against_original_not_compounded_over_ten_rounds() {
    let a = packet(0);
    let mut b = packet(1);
    b.bytes = 1100;
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    assert!(run.review(&a, &b, &judgment(&a, &b)).unwrap().accepted);
    let mut c = packet(2);
    c.bytes = 1300;
    assert!(run.review(&b, &c, &judgment(&b, &c)).unwrap().reasons.contains(&"file_growth_exceeded".into()));
    assert_eq!(run.incumbent.pdf_sha256, b.pdf_sha256);
}

#[test]
fn model_cannot_claim_progress_by_returning_to_a_previous_visual_state() {
    let a = packet(0);
    let b = packet(1);
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    assert!(run.review(&a, &b, &judgment(&a, &b)).unwrap().accepted);
    let mut c = packet(2);
    c.views = a.views.clone();
    assert!(run.review(&b, &c, &judgment(&b, &c)).unwrap().reasons.contains(&"visual_state_already_evaluated".into()));
    assert_eq!(run.incumbent.pdf_sha256, b.pdf_sha256);
}

#[cfg(feature = "poppler-tests")]
fn pdf(text: &str, size: u32) -> Vec<u8> {
    let stream = format!("BT /F1 {size} Tf 40 100 Td ({text}) Tj ET");
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
        format!("<< /Length {} >>\nstream\n{}\nendstream", stream.len(), stream),
    ];
    let mut output = String::from("%PDF-1.4\n");
    let mut offsets = vec![0];
    for (n, o) in objects.iter().enumerate() {
        offsets.push(output.len());
        output.push_str(&format!("{} 0 obj\n{}\nendobj\n", n + 1, o));
    }
    let xref = output.len();
    output.push_str("xref\n0 6\n0000000000 65535 f \n");
    for n in offsets.iter().skip(1) {
        output.push_str(&format!("{n:010} 00000 n \n"));
    }
    output.push_str(&format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"));
    output.into_bytes()
}
#[cfg(feature = "poppler-tests")]
#[test]
fn real_pdf_capture_ten_rounds_text_loss_and_artifact_tampering() {
    use std::fs;
    let dir = tempfile::tempdir().unwrap();
    let original = dir.path().join("baseline.pdf");
    fs::write(&original, pdf("Human specific brief", 12)).unwrap();
    let a = packet::prepare(&original, &dir.path().join("baseline")).unwrap();
    assert_eq!(a.views.len(), 5);
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    for n in 1..=10 {
        let path = dir.path().join(format!("candidate-{n}.pdf"));
        fs::write(&path, pdf("Human specific brief", 12 + n)).unwrap();
        let b = packet::prepare(&path, &dir.path().join(format!("packet-{n}"))).unwrap();
        let old = run.incumbent.clone();
        assert!(run.review(&old, &b, &judgment(&old, &b)).unwrap().accepted);
    }
    assert_eq!(run.decisions.len(), 10);
    let bad = dir.path().join("loss.pdf");
    fs::write(&bad, pdf("Lost words", 14)).unwrap();
    let b = packet::prepare(&bad, &dir.path().join("bad")).unwrap();
    let mut run = Experiment::new(policy(), a.clone()).unwrap();
    assert!(!run.review(&a, &b, &judgment(&a, &b)).unwrap().accepted);
    let image = dir.path().join("baseline").join(&a.views[0].file);
    fs::write(image, b"tampered").unwrap();
    assert!(a.verify_files(&dir.path().join("baseline")).is_err());
    assert_eq!(fs::read(original).unwrap(), pdf("Human specific brief", 12));
}
