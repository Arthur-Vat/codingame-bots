use super::*;

fn picks(v: &[&[&str]]) -> Vec<Vec<String>> {
    v.iter()
        .map(|p| p.iter().map(|s| s.to_string()).collect())
        .collect()
}

#[test]
fn adoption_thresholds() {
    assert_eq!(adoption(20, 20, 8, 10), Adoption::Adopt);
    assert_eq!(adoption(17, 20, 8, 10), Adoption::Adopt);
    assert_eq!(adoption(16, 20, 10, 10), Adoption::SecondRound);
    assert_eq!(adoption(14, 20, 10, 10), Adoption::SecondRound);
    assert_eq!(adoption(13, 20, 10, 10), Adoption::Explainer);
    assert_eq!(adoption(0, 20, 0, 0), Adoption::Explainer);
}

#[test]
fn adoption_needs_the_mistakes_to_hold() {
    assert_eq!(adoption(18, 20, 7, 10), Adoption::SecondRound);
    assert_eq!(adoption(18, 20, 0, 0), Adoption::SecondRound);
    assert_eq!(adoption(12, 20, 7, 10), Adoption::Explainer);
    assert_eq!(adoption(17, 20, 4, 5), Adoption::Adopt);
}

#[test]
fn adoption_scales_when_fewer_were_confident() {
    assert_eq!(adoption(0, 0, 5, 5), Adoption::Explainer);
    assert_eq!(adoption(9, 10, 5, 5), Adoption::Adopt);
    assert_eq!(adoption(8, 10, 5, 5), Adoption::SecondRound);
    assert_eq!(adoption(6, 10, 5, 5), Adoption::Explainer);
}

#[test]
fn constants_are_the_plans() {
    assert_eq!(
        (ROUND, ADOPT_CONFIDENT, DEFAULT_SOURCE, DEFAULT_MARGIN),
        (20, 17, 12, 4)
    );
    assert_eq!(SECOND_ROUND, 14..=16);
    assert_eq!(ADOPT_MISTAKES_HOLD, 0.80);
}

#[test]
fn merged_proposals_count_for_each_source_and_exclusive_alone() {
    let c = pick_counts(&picks(&[&["a"], &["a", "b"], &["b", "a", "a"], &["c"]]));
    assert_eq!(
        c["a"],
        PickCount {
            picked: 3,
            exclusive: 1
        }
    );
    assert_eq!(
        c["b"],
        PickCount {
            picked: 2,
            exclusive: 0
        }
    );
    assert_eq!(
        c["c"],
        PickCount {
            picked: 1,
            exclusive: 1
        }
    );
}

fn many(n_a: usize, n_ab: usize, n_b: usize) -> BTreeMap<String, PickCount> {
    let mut v: Vec<Vec<String>> = Vec::new();
    v.extend((0..n_a).map(|_| vec!["a".to_string()]));
    v.extend((0..n_ab).map(|_| vec!["a".to_string(), "b".to_string()]));
    v.extend((0..n_b).map(|_| vec!["b".to_string()]));
    pick_counts(&v)
}

#[test]
fn default_source_needs_count_and_margin() {
    assert_eq!(default_source(&many(12, 0, 8)), Some("a".to_string()));
    assert_eq!(default_source(&many(11, 0, 9)), None);
    assert_eq!(default_source(&many(13, 0, 10)), None);
    assert_eq!(default_source(&many(16, 0, 4)), Some("a".to_string()));
    assert_eq!(default_source(&BTreeMap::new()), None);
}

#[test]
fn merged_picks_do_not_make_a_default_by_themselves() {
    // 14 picks of a proposal both sources made: a tie, so no default.
    assert_eq!(default_source(&many(0, 14, 0)), None);
    // The exclusive count is reported beside.
    assert_eq!(
        many(2, 14, 2)["a"],
        PickCount {
            picked: 16,
            exclusive: 2
        }
    );
    assert_eq!(default_source(&many(2, 14, 2)), None);
}
