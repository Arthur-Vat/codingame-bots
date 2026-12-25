use super::*;

#[test]
fn a_run_writes_whole_records_of_its_playouts() {
    let settings = Settings {
        seed: 3,
        tries: 20,
        sure: 200,
    };
    let mut rng = Rng::new(settings.seed);
    let mut played = 0;
    let mut results = 0;
    for _ in 0..6 {
        for start in starts(&settings, &mut rng) {
            assert!(start.outcome().is_none());
            let (turn, side) = (start.game_turn(), start.to_act());
            let records = play_out(&settings, start, 7, &mut rng);
            played += 1;
            results += i32::from(records[0].result).abs();
            for (i, record) in records.iter().enumerate() {
                // Each side in turn, for the same winner.
                assert_eq!(usize::from(record.flags & 1), (side + i) % 2);
                assert_eq!(u32::from(record.turn), turn + ((side + i) / 2) as u32);
                let sign = if i % 2 == 0 { 1 } else { -1 };
                assert_eq!(record.result, sign * records[0].result);
                assert_eq!(record.start, 7);
            }
        }
    }
    assert!(played >= 10, "{played} starts of 6 games");
    assert!(results >= played - 2, "{results} won or lost of {played}");
}

#[test]
fn nothing_is_drawn_out_of_a_draw() {
    let mut rng = Rng::new(4);
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let state = State::new(&map.void, &map.mine_spots, League::Bronze);
    think(&state, limit(20));
    assert!(DRAW.with(RefCell::take).is_none());
}
