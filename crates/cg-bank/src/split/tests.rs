use super::*;

#[test]
fn definition_matches_fnv_of_salt_and_decimal_game() {
    for game in 0..50u64 {
        let want = fnv64(format!("salt{game}").as_bytes()).is_multiple_of(3);
        assert_eq!(held_out("salt", game), want);
    }
}

#[test]
fn about_a_third_is_held_out_and_stable() {
    let n = (0..3000u64).filter(|&g| held_out("s", g)).count();
    assert!((850..1150).contains(&n), "{n}");
    assert_eq!(held_out("s", 17), held_out("s", 17));
    assert_eq!(split_of("s", 17) == Split::HeldOut, held_out("s", 17));
}

#[test]
fn salt_changes_the_split() {
    assert!((0..200u64).any(|g| held_out("a", g) != held_out("b", g)));
}
