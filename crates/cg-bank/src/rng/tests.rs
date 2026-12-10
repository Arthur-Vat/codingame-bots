use super::*;

#[test]
fn splitmix_reference_values() {
    // The reference implementation's first outputs for seed 0.
    let mut r = SplitMix64::new(0);
    assert_eq!(r.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(r.next_u64(), 0x6E78_9E6A_A1B9_65F4);
}

#[test]
fn streams_are_named_and_independent() {
    let a = stream(7, "draw").next_u64();
    assert_eq!(a, stream(7, "draw").next_u64());
    assert_ne!(a, stream(7, "repeats").next_u64());
    assert_ne!(a, stream(8, "draw").next_u64());
    assert_eq!(
        stream(7, "x").next_u64(),
        SplitMix64::new(7 ^ fnv64(b"x")).next_u64()
    );
}

#[test]
fn shuffle_is_a_seeded_permutation() {
    let mut v: Vec<u32> = (0..20).collect();
    shuffle(&mut v, &mut stream(1, "s"));
    let mut w: Vec<u32> = (0..20).collect();
    shuffle(&mut w, &mut stream(1, "s"));
    assert_eq!(v, w);
    assert_ne!(v, (0..20).collect::<Vec<u32>>());
    v.sort();
    assert_eq!(v, (0..20).collect::<Vec<u32>>());
}

#[test]
fn below_and_unit_stay_in_range() {
    let mut r = SplitMix64::new(3);
    for _ in 0..1000 {
        assert!(r.below(7) < 7);
        let u = r.unit();
        assert!((0.0..1.0).contains(&u));
    }
}
