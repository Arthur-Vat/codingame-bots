use super::*;
use serde_json::json;

fn label(pid: &str, source: Source, kind: Kind, choice: &str, round: u32, at: &str) -> Label {
    Label {
        pid: pid.to_string(),
        theme_version: 1,
        source,
        kind,
        choice: Choice::Proposal(choice.to_string()),
        comment: String::new(),
        round,
        at: at.to_string(),
        confident: None,
        flag: None,
        mistakes: Vec::new(),
        provenance: Value::Null,
    }
}

fn file(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cg-bank-labels-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("labels.jsonl");
    let _ = std::fs::remove_file(&p);
    p
}

fn pick(pid: &str, source: Source, choice: &str, at: &str) -> Label {
    label(pid, source, Kind::Pick, choice, 1, at)
}

fn choice_of<'a>(m: &BTreeMap<String, &'a Label>, pid: &str) -> &'a Choice {
    &m[pid].choice
}

#[test]
fn precedence_owner_panel_rule_auto() {
    let ls = vec![
        pick("p", Source::Auto, "auto", "1"),
        pick("p", Source::Rule, "rule", "2"),
        pick("p", Source::Panel, "panel", "3"),
        pick("p", Source::Owner, "owner", "4"),
        pick("p", Source::Owner, "owner-late-other", "5"),
        pick("q", Source::Panel, "panel", "3"),
        pick("q", Source::Rule, "rule", "4"),
        pick("r", Source::Auto, "auto", "1"),
    ];
    let m = effective(&ls, true, None);
    assert_eq!(
        choice_of(&m, "p"),
        &Choice::Proposal("owner-late-other".into())
    );
    assert_eq!(choice_of(&m, "q"), &Choice::Proposal("panel".into()));
    assert_eq!(choice_of(&m, "r"), &Choice::Proposal("auto".into()));
    let m = effective(&ls, false, None);
    assert_eq!(choice_of(&m, "q"), &Choice::Proposal("rule".into()));
    assert_eq!(m.len(), 3);
}

#[test]
fn an_owner_label_is_not_overridden_by_a_later_lower_source() {
    let ls = vec![
        pick("p", Source::Owner, "o", "1"),
        pick("p", Source::Rule, "r", "2"),
    ];
    assert_eq!(
        choice_of(&effective(&ls, true, None), "p"),
        &Choice::Proposal("o".into())
    );
}

#[test]
fn verdicts_are_never_picks() {
    let ls = vec![
        label("p", Source::Owner, Kind::Verdict, "v", 1, "1"),
        pick("p", Source::Auto, "a", "2"),
        label("q", Source::Owner, Kind::Verdict, "v", 1, "1"),
    ];
    let m = effective(&ls, true, None);
    assert_eq!(choice_of(&m, "p"), &Choice::Proposal("a".into()));
    assert!(!m.contains_key("q"));
}

#[test]
fn append_and_read_roundtrip_every_field() {
    let p = file("roundtrip");
    let mut l = pick("p", Source::Panel, "x", "t");
    l.choice = Choice::Edited(json!({"cells": [1, 2]}));
    l.confident = Some(true);
    l.flag = Some(false);
    l.mistakes.push(Mistake {
        proposal: "x".into(),
        taxonomy: "t".into(),
        guidelines: vec!["g".into()],
        cells: json!([3]),
        fact: "f".into(),
        holds: Some(true),
    });
    l.provenance = json!({"model": "m"});
    append(&p, &l).unwrap();
    let mut none = pick("q", Source::Owner, "", "t");
    none.choice = Choice::None;
    append(&p, &none).unwrap();
    assert_eq!(read(&p).unwrap(), vec![l, none]);
}

#[test]
fn import_adds_only_new_labels_and_never_touches_existing_lines() {
    let p = file("import");
    let owner = pick("p", Source::Owner, "mine", "1");
    append(&p, &owner).unwrap();
    // A raw line with a field this version does not know and odd spacing.
    let mut raw = std::fs::read_to_string(&p).unwrap();
    raw.push_str(&format!(
        "{}\n",
        serde_json::to_string(&pick("z", Source::Rule, "r", "9")).unwrap()
    ));
    std::fs::write(&p, &raw).unwrap();
    let before = std::fs::read(&p).unwrap();

    // The same owner label with another choice and the same identity: not added.
    let altered = pick("p", Source::Owner, "changed", "1");
    let fresh = pick("p", Source::Panel, "panel", "2");
    let n = import(&p, &[altered, fresh.clone(), fresh.clone()]).unwrap();
    assert_eq!(n, 1);
    let after = std::fs::read(&p).unwrap();
    assert!(after.starts_with(&before));
    let ls = read(&p).unwrap();
    assert_eq!(ls.len(), 3);
    assert_eq!(ls[0], owner);
    assert_eq!(import(&p, &[owner.clone(), fresh]).unwrap(), 0);
    assert_eq!(std::fs::read(&p).unwrap(), after);
}

#[test]
fn owner_records_survive_any_import() {
    let p = file("survive");
    let owners: Vec<Label> = (0..5)
        .map(|i| pick(&format!("p{i}"), Source::Owner, "o", &format!("{i}")))
        .collect();
    for l in &owners {
        append(&p, l).unwrap();
    }
    // An import full of other sources, and of owner labels that clash.
    let mut incoming: Vec<Label> = (0..5)
        .map(|i| pick(&format!("p{i}"), Source::Panel, "x", "9"))
        .collect();
    incoming.extend((0..5).map(|i| {
        pick(
            &format!("p{i}"),
            Source::Owner,
            "different",
            &format!("{i}"),
        )
    }));
    import(&p, &incoming).unwrap();
    let ls = read(&p).unwrap();
    for l in &owners {
        assert!(ls.contains(l));
    }
    let m = effective(&ls, true, None);
    for i in 0..5 {
        assert_eq!(
            choice_of(&m, &format!("p{i}")),
            &Choice::Proposal("o".into())
        );
    }
}

#[test]
fn a_missing_file_is_empty_and_a_bad_line_is_an_error() {
    let p = file("bad");
    assert!(read(&p).unwrap().is_empty());
    std::fs::write(&p, "not json\n").unwrap();
    assert!(read(&p).is_err());
    assert!(import(&p, &[pick("p", Source::Owner, "o", "1")]).is_err());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "not json\n");
}

#[test]
fn import_keeps_a_verdict_and_a_pick_that_share_the_rest_of_their_identity() {
    let p = file("kinds");
    let pick_label = pick("p", Source::Panel, "a", "1");
    let verdict = label("p", Source::Panel, Kind::Verdict, "a", 1, "1");
    assert_eq!(import(&p, std::slice::from_ref(&pick_label)).unwrap(), 1);
    assert_eq!(
        import(&p, &[verdict.clone(), pick_label.clone()]).unwrap(),
        1
    );
    assert_eq!(read(&p).unwrap(), vec![pick_label, verdict]);
}

#[test]
fn an_older_owner_label_imported_late_does_not_override_a_newer_one() {
    let p = file("late");
    let new = pick("p", Source::Owner, "new", "2026-12-10T09:00:00Z");
    let old = pick("p", Source::Owner, "old", "2026-12-01T09:00:00Z");
    append(&p, &new).unwrap();
    assert_eq!(import(&p, &[old]).unwrap(), 1);
    let ls = read(&p).unwrap();
    assert_eq!(ls.len(), 2);
    assert_eq!(
        choice_of(&effective(&ls, true, None), "p"),
        &Choice::Proposal("new".into())
    );
}

#[test]
fn equal_times_go_by_file_order() {
    let ls = vec![
        pick("p", Source::Owner, "first", "2026-12-10T09:00:00Z"),
        pick("p", Source::Owner, "second", "2026-12-10T09:00:00Z"),
    ];
    assert_eq!(
        choice_of(&effective(&ls, true, None), "p"),
        &Choice::Proposal("second".into())
    );
}

#[test]
fn theme_version_filter() {
    let mut v2 = pick("p", Source::Owner, "v2", "2");
    v2.theme_version = 2;
    let v1 = pick("p", Source::Owner, "v1", "3");
    let ls = vec![v2, v1];
    assert_eq!(
        choice_of(&effective(&ls, true, None), "p"),
        &Choice::Proposal("v1".into())
    );
    assert_eq!(
        choice_of(&effective(&ls, true, Some(2)), "p"),
        &Choice::Proposal("v2".into())
    );
    assert!(effective(&ls, true, Some(3)).is_empty());
}
