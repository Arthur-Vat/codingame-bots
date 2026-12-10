use super::*;
use crate::rng::stream;
use serde_json::json;

fn proposals() -> Vec<PageProposal> {
    (0..5)
        .map(|i| PageProposal {
            proposal: format!("m{i}"),
            facts: json!({"n": i}),
            sources: vec![format!("s{i}"), "shared".to_string()],
        })
        .collect()
}

#[test]
fn slots_follow_a_seeded_shuffle_and_keep_sources_aligned() {
    let ps = proposals();
    let a = PagePosition::build("p1", &ps, json!({"b": 1}), None, &mut stream(1, "page"));
    let b = PagePosition::build("p1", &ps, json!({"b": 1}), None, &mut stream(1, "page"));
    assert_eq!(a, b);
    assert_eq!(
        a.slots.iter().map(|s| s.slot).collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5]
    );
    for s in &a.slots {
        let i: usize = s.proposal[1..].parse().unwrap();
        assert_eq!(a.sources_after_pick[&s.slot][0], format!("s{i}"));
        assert_eq!(s.facts["n"], i);
    }
    let orders: std::collections::BTreeSet<Vec<String>> = (0..20)
        .map(|k| {
            let p = PagePosition::build("p", &ps, Value::Null, None, &mut stream(k, "page"));
            p.slots.into_iter().map(|s| s.proposal).collect()
        })
        .collect();
    assert!(orders.len() > 5);
}

#[test]
fn serde_roundtrip_with_hidden_repeat() {
    let p = PagePosition::build(
        "p#r1",
        &proposals(),
        json!([1]),
        Some("p".to_string()),
        &mut stream(1, "page"),
    );
    let text = serde_json::to_string(&p).unwrap();
    assert_eq!(serde_json::from_str::<PagePosition>(&text).unwrap(), p);
    let plain = PagePosition::build("p", &proposals(), json!([1]), None, &mut stream(1, "page"));
    assert!(!serde_json::to_string(&plain).unwrap().contains("repeat_of"));
}

#[test]
fn up_to_255_proposals_fit_and_256_are_refused() {
    let many = |n: usize| -> Vec<PageProposal> {
        (0..n)
            .map(|i| PageProposal {
                proposal: format!("m{i}"),
                facts: Value::Null,
                sources: vec![],
            })
            .collect()
    };
    let p = PagePosition::build("p", &many(255), Value::Null, None, &mut stream(1, "page"));
    assert_eq!(p.slots.last().unwrap().slot, 255);
    let refused = std::panic::catch_unwind(|| {
        PagePosition::build("p", &many(256), Value::Null, None, &mut stream(1, "page"))
    });
    assert!(refused.is_err());
}
