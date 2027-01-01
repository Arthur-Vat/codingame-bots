use super::*;
use crate::samples;

fn settings(threads: usize) -> Settings {
    Settings {
        steps: 60,
        batch: 256,
        mean: 0.9,
        threads,
        ..Settings::default()
    }
}

#[test]
fn a_training_learns_the_same_each_time() {
    let records = samples::records(4000, 8);
    let start = Weights::random(64, 9, Kind::default());
    let (_, aside) = split(&records);
    let before = measure(
        &start.values,
        (64, Kind::default()),
        &records,
        None,
        &aside,
        2,
    );
    let mut lines = Vec::new();
    let run = |say: &mut dyn FnMut(&str)| {
        train(start.clone(), &records, None, &settings(2), say).expect("enough positions")
    };
    let (net, after) = run(&mut |line| lines.push(line.to_string()));
    assert!(after.score < 0.6 * before.score, "{before} then {after}");
    assert!(after.result < before.result, "{before} then {after}");
    assert_eq!(lines.len(), 6, "{lines:?}");
    assert_eq!(run(&mut |_| ()).0, net);
}

#[test]
fn a_short_training_forgets_its_random_start() {
    let records = samples::records(4000, 16);
    let start = Weights::random(64, 17, Kind::default());
    let (_, aside) = split(&records);
    let before = measure(
        &start.values,
        (64, Kind::default()),
        &records,
        None,
        &aside,
        2,
    );
    let settings = Settings {
        mean: 0.9995,
        ..settings(2)
    };
    let (_, after) = train(start, &records, None, &settings, |_| ()).expect("enough positions");
    assert!(after.score < 0.6 * before.score, "{before} then {after}");
}

#[test]
fn a_network_learns_its_teachers_mean() {
    let records = samples::records(4000, 10);
    let teachers = [
        Weights::random(64, 11, Kind::default()),
        Weights::random(128, 12, Kind::default()),
    ];
    let aims = taught(&records, &teachers, 3);
    let mean = |i: usize| (teachers[0].output(&records[i]) + teachers[1].output(&records[i])) / 2.0;
    assert!((0..100).all(|i| (aims[i] - mean(i)).abs() < 1e-6));
    let start = Weights::random(64, 13, Kind::default());
    let (_, aside) = split(&records);
    let before = measure(
        &start.values,
        (64, Kind::default()),
        &records,
        Some(&aims),
        &aside,
        1,
    );
    let (_, after) =
        train(start, &records, Some(&aims), &settings(2), |_| ()).expect("enough positions");
    let points = |measure: Measure| measure.from_teachers.expect("teachers");
    assert!(
        points(after) < 0.6 * points(before),
        "{before} then {after}"
    );
}

#[test]
fn a_start_is_trained_on_or_kept_aside_whole() {
    let records = samples::records(4000, 14);
    let (train, aside) = split(&records);
    assert_eq!(train.len() + aside.len(), records.len());
    assert!(aside.len() >= records.len() / 30, "{}", aside.len());
    let start = |i: &u32| records[*i as usize].start;
    assert!(aside.iter().all(|i| start(i) % ASIDE == 0));
    assert!(train.iter().all(|i| start(i) % ASIDE != 0));
}

#[test]
fn the_slopes_are_those_of_the_losses() {
    let settings = Settings::default();
    for record in samples::records(100, 15) {
        for z in [-3.1, -0.7, 0.2, 1.9f32] {
            let losses: [&dyn Fn(f32) -> (f32, f32); 3] = [
                &|z| loss(z, &record, &settings),
                &|z| taught_loss(z, &record, 0.4, 0.0),
                &|z| taught_loss(z, &record, 0.4, 3.0),
            ];
            for loss in losses {
                let slope = (loss(z + 0.01).0 - loss(z - 0.01).0) / 0.02;
                assert!(
                    (slope - loss(z).1).abs() < 0.02,
                    "{z}: {slope}, {:?}",
                    loss(z)
                );
            }
        }
    }
}

#[test]
fn a_label_takes_its_share_of_the_later_turns() {
    let some = samples::records(1, 16)[0];
    let record = |start: u32, turn: u8, blue: bool, score: i16| {
        let mut record = some;
        record.start = start;
        record.turn = turn;
        record.flags = if blue { flag::BLUE } else { 0 };
        record.score = score;
        record
    };
    // Two playouts of a start, the second from the same turn, then another's.
    let records = [
        record(7, 5, false, 100),
        record(7, 5, true, -300),
        record(7, 6, false, 0),
        record(7, 5, false, 200),
        record(8, 6, false, -50),
    ];
    let flat = |x: f32| (x / 3.0).tanh();
    let mut labels = scores(&records);
    later(&mut labels, &records, 0.0);
    for (label, record) in labels.iter().zip(&records) {
        assert!((100.0 * label - f32::from(record.score)).abs() < 0.01);
    }
    later(&mut labels, &records, 0.5);
    let second = 0.5 * flat(-3.0);
    let first = 0.5 * flat(1.0) - 0.5 * second;
    for (label, wanted) in labels
        .iter()
        .zip([first, second, 0.0, flat(2.0), flat(-0.5)])
    {
        assert!((flat(*label) - wanted).abs() < 1e-4, "{label}, {wanted}");
    }
}

/// The land of an area is read at the last turn within reach, with the same
/// side to act, of the same playout.
#[test]
fn the_land_after_is_that_of_the_same_side_a_few_turns_later() {
    let mut records = samples::records(8, 4);
    for (i, record) in records.iter_mut().enumerate() {
        record.start = 0;
        record.turn = 5 + i as u8 / 2;
        record.flags = if i % 2 == 0 { 0 } else { flag::BLUE };
        record.boards[2] = [0; 18];
        record.boards[3] = [0; 18];
    }
    // The side to act takes the cells 0 and 1 (area 0) at turn 6, 12 (area 0) at 7
    // and 143 (area 15) at 8; the other takes 3 (area 1) at 7.
    let cell = |board: &mut [u8; 18], cell: usize| board[cell / 8] |= 1 << (cell % 8);
    for (i, record) in records.iter_mut().enumerate() {
        let turn = i / 2;
        for (from, seat, at) in [(1, 2, 0), (1, 2, 1), (2, 2, 12), (3, 2, 143), (2, 3, 3)] {
            if turn >= from {
                cell(&mut record.boards[seat], at);
            }
        }
    }
    let mut two = [0.0; AREAS];
    (two[0], two[1]) = (3.0 / 9.0, -1.0 / 9.0);
    assert_eq!(land_after(&records, 0, 2), Some(two));
    let mut three = two;
    three[15] = 1.0 / 9.0;
    assert_eq!(land_after(&records, 0, 3), Some(three));
    // The last one there is, when the playout ends sooner.
    assert_eq!(land_after(&records, 1, 9), Some(three));
    assert_eq!(land_after(&records, 6, 3), None);
    records[2].start = 1;
    assert_eq!(land_after(&records, 0, 3), None);
}

/// A training that also predicts the land gives a network of the usual size.
#[test]
fn the_weights_that_predict_the_land_are_dropped() {
    let records = samples::records(4000, 11);
    let settings = Settings {
        steps: 20,
        batch: 64,
        land: 3.0,
        ..Settings::default()
    };
    let start = Weights::random(64, 1, Kind::default());
    let size = start.values.len();
    let (with, _) = train(start.clone(), &records, None, &settings, |_| ()).expect("positions");
    assert_eq!(with.values.len(), size);
    let without = Settings {
        land: 0.0,
        ..settings
    };
    let (without, _) = train(start, &records, None, &without, |_| ()).expect("positions");
    assert_ne!(with, without);
}

/// `count` groups of leaves, and what a line through their gold says of each.
fn leaves(count: usize, seed: u64) -> (Vec<Record>, Vec<f32>) {
    let mut records = samples::records(count * GROUP, seed);
    for (i, record) in records.iter_mut().enumerate() {
        record.flags = record.flags & flag::BLUE | flag::LEAF;
        record.result = 0;
        record.start = (i / GROUP) as u32;
    }
    let aims = records
        .iter()
        .map(|record| f32::from(record.numbers[0]) / 40.0);
    let aims = aims.collect();
    (records, aims)
}

#[test]
fn the_slopes_of_a_group_s_comparison_are_those_of_its_loss() {
    let (records, aims) = leaves(BLOCK / GROUP, 8);
    let block: [&Record; BLOCK] = std::array::from_fn(|i| &records[i]);
    assert!(block.iter().any(|record| record.flags & flag::BLUE != 0));
    let aims: [f32; BLOCK] = std::array::from_fn(|i| aims[i]);
    let outs: [f32; BLOCK] = std::array::from_fn(|i| (i * 7 % 13) as f32 / 10.0);
    let of = |outs: &[f32; BLOCK]| {
        let mut losses = [(0.0, 0.0); BLOCK];
        compare(&mut losses, &block, (outs, &aims), 2.0);
        losses
    };
    let sum = |outs: &[f32; BLOCK]| of(outs).iter().map(|loss| f64::from(loss.0)).sum::<f64>();
    for (i, (_, expected)) in of(&outs).into_iter().enumerate() {
        let mut near = [outs, outs];
        near[0][i] -= 0.01;
        near[1][i] += 0.01;
        let slope = (sum(&near[1]) - sum(&near[0])) / 0.02;
        assert!(
            (slope - f64::from(expected)).abs() < 2e-2,
            "{i}: {slope} {expected}"
        );
    }
    // What a whole group is off by, for one side, costs nothing.
    let side = |i: usize| {
        if block[i].flags & flag::BLUE == 0 {
            1.0
        } else {
            -1.0
        }
    };
    let shifted = std::array::from_fn(|i| aims[i] + 0.7 * side(i));
    assert!(sum(&shifted) < 1e-9);
}

#[test]
fn leaves_come_in_whole_groups() {
    let (records, _) = leaves(3, 9);
    let mut mixed = samples::records(5, 1);
    mixed.extend(&records);
    assert_eq!(
        groups(&mixed),
        Ok(vec![5, 5 + GROUP as u32, 5 + 2 * GROUP as u32])
    );
    let (train, aside) = split(&mixed);
    assert_eq!(
        train.len() + aside.len(),
        5,
        "leaves are not positions of games"
    );
    mixed.truncate(5 + GROUP - 1);
    assert!(groups(&mixed).is_err());
    let mut mixed = records;
    mixed.remove(3);
    assert!(groups(&mixed).is_err());
}

#[test]
fn a_share_of_the_records_keeps_searches_whole() {
    let path = std::env::temp_dir().join(format!("thin-{}.bin", std::process::id()));
    let (searches, _) = leaves(200, 3);
    let games = samples::records(2000, 4);
    let mut bytes = Vec::new();
    let all: Vec<&Record> = games[..999]
        .iter()
        .chain(&searches)
        .chain(&games[999..])
        .collect();
    all.iter().for_each(|record| record.write(&mut bytes));
    std::fs::write(&path, bytes).unwrap();
    assert!(read(&[&path], 1.0, None).unwrap().iter().eq(all));
    let half = read(&[&path], 0.5, None).unwrap();
    std::fs::remove_file(&path).unwrap();
    let whole = groups(&half).unwrap().len();
    assert!((70..=130).contains(&whole), "{whole} searches of 200");
    let rest = half.len() - whole * GROUP;
    assert!((900..=1100).contains(&rest), "{rest} positions of 2000");
}

#[test]
fn threatened_positions_come_from_the_named_files_alone() {
    let dir = std::env::temp_dir().join(format!("threats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut records = samples::records(200, 5);
    for (at, record) in records.iter_mut().enumerate() {
        record.flags &= !flag::THREATENED;
        if at % 4 == 0 {
            record.flags |= flag::THREATENED;
        }
    }
    let paths = ["old.bin", "new.bin"].map(|name| dir.join(name));
    for path in &paths {
        let mut bytes = Vec::new();
        records.iter().for_each(|record| record.write(&mut bytes));
        std::fs::write(path, bytes).unwrap();
    }
    let every = read(&paths, 1.0, None).unwrap();
    let newest = read(&paths, 1.0, Some("new.bin")).unwrap();
    let both = read(&paths, 1.0, Some("old.bin,new.bin")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(every.len(), 400);
    assert_eq!(newest.len(), 350);
    assert_eq!(both, every);
    assert_eq!(newest[150..], records[..]);
    let threatened = |record: &Record| record.flags & flag::THREATENED != 0;
    assert!(!newest[..150].iter().any(threatened));
}

#[test]
fn the_noise_of_a_gradient_is_what_its_parts_do_not_share() {
    let mut rng = Rng::new(5);
    let mut noise = Noise::default();
    for _ in 0..4000 {
        // Each of four parts: 1 in all of them, and noise of variance 1/3.
        let parts: [f32; 4] = std::array::from_fn(|_| 2.0 * rng.unit() as f32);
        let apart = parts.iter().map(|part| square(&[*part])).sum();
        noise.add(apart, square(&[parts.iter().sum()]), 4.0);
    }
    let share = noise.noise / noise.seen;
    assert!((share - 1.0 / 12.0).abs() < 0.01, "{share}");
}

/// Muon's step has the directions of the slope, none much longer than another, and the
/// length asked for.
#[test]
fn an_even_matrix_has_the_same_directions_all_about_as_long() {
    const COLUMNS: usize = 16;
    let mut rng = Rng::new(3);
    // Columns from long to a thousandth of that.
    let matrix: Vec<f32> = (0..60 * COLUMNS)
        .map(|i| (rng.unit() as f32 - 0.5) * 0.6f32.powi((i % COLUMNS) as i32))
        .collect();
    let even = even(&matrix, COLUMNS);
    let dot = |a: &[f32], i: usize, b: &[f32], j: usize| -> f32 {
        (0..60)
            .map(|row| a[row * COLUMNS + i] * b[row * COLUMNS + j])
            .sum()
    };
    for i in 0..8 {
        let length = dot(&even, i, &even, i).sqrt();
        assert!((0.6..1.3).contains(&length), "column {i}: {length}");
        for j in 0..i {
            let both = dot(&even, i, &even, j);
            assert!(both.abs() < 0.35, "columns {i} and {j}: {both}");
        }
        assert!(dot(&matrix, i, &even, i) > 0.0);
    }
}

/// A short training with Muon lowers the loss too.
#[test]
fn a_short_training_with_muon_learns() {
    let records = samples::records(4000, 11);
    let weights = Weights::random(64, 2, Kind::default());
    let settings = Settings {
        steps: 200,
        batch: 512,
        muon: true,
        ..Settings::default()
    };
    let before = measure(
        &weights.values,
        (64, Kind::default()),
        &records,
        None,
        &split(&records).1,
        1,
    );
    let (_, after) = train(weights, &records, None, &settings, |_| ()).unwrap();
    assert!(after.score < before.score, "{after:?} after {before:?}");
}
