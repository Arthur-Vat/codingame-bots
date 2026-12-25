use super::*;

#[test]
fn a_run_writes_whole_records_of_its_playouts() {
    let settings = Settings {
        seed: 3,
        tries: 20,
        sure: 200,
        bank: Vec::new(),
        share: 50,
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

/// The text of a bank of these states, each named after its place.
fn bank_text(states: &[State]) -> String {
    let block = |(at, state): (usize, &State)| {
        let seat = state.to_act();
        let (initial, turn) = (state.initial_input(seat), state.turn_input(seat));
        format!(
            "position p{at} 0 {}\n{initial}turn\n{turn}end\n",
            state.game_turn()
        )
    };
    states.iter().enumerate().map(block).collect()
}

/// The positions of the first `turns` turns of a game where nobody plays.
fn a_game(seed: u64, turns: u32) -> Vec<State> {
    let map = referee::map::generate(seed, referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut states = Vec::new();
    while state.game_turn() <= turns && state.outcome().is_none() {
        states.push(state.clone());
        state.end_turn();
    }
    states
}

#[test]
fn a_bank_gives_the_games_their_first_positions() {
    let states = a_game(5, LAST as u32 + 2);
    let early = states.iter().filter(|s| u64::from(s.game_turn()) <= LAST);
    let early = early.count();
    let bank = read_starts(&bank_text(&states)).expect("a bank");
    assert_eq!(bank.len(), early);
    assert!(early < states.len(), "the late turns are left out");
    // One position of turn 4: every start is of the turns just after it.
    let one = states.iter().filter(|s| s.game_turn() == 4).take(1);
    let one: Vec<State> = one.cloned().collect();
    let settings = Settings {
        seed: 1,
        tries: 20,
        sure: 200,
        bank: read_starts(&bank_text(&one)).expect("a bank"),
        share: 100,
    };
    let mut rng = Rng::new(1);
    let mut seen = 0;
    for _ in 0..4 {
        for start in starts(&settings, &mut rng) {
            assert!(
                (4..=6).contains(&start.game_turn()),
                "{}",
                start.game_turn()
            );
            seen += 1;
        }
    }
    assert!(seen > 0);
}

#[test]
fn a_bank_without_an_early_position_is_refused() {
    let late = a_game(5, LAST as u32 + 2);
    let late = late.last().expect("a position");
    assert!(u64::from(late.game_turn()) > LAST);
    assert!(read_starts(&bank_text(std::slice::from_ref(late))).is_err());
}

#[test]
fn a_game_leaves_groups_of_what_its_searches_asked() {
    let settings = Settings {
        seed: 5,
        tries: 60,
        sure: 200,
        bank: Vec::new(),
        share: 0,
    };
    let records = leaves(&settings, 1 << 8, &mut Rng::new(5));
    let (groups, []) = records.as_chunks::<GROUP>() else {
        panic!("{} leaves", records.len());
    };
    assert!(groups.len() >= 10, "{} searches", groups.len());
    for group in groups {
        assert!(group.iter().all(|leaf| leaf.start == group[0].start));
        assert!(group
            .iter()
            .all(|leaf| leaf.flags & flag::LEAF != 0 && !leaf.decided() && leaf.result == 0));
        // Not the same one again and again.
        assert!(group.iter().any(|leaf| leaf != &group[0]));
    }
    assert!(groups
        .windows(2)
        .all(|two| two[0][0].start < two[1][0].start));
    // A search that nothing asked to sample leaves nothing.
    assert!(SAMPLE.with(|cell| cell.borrow().is_none()));
}
