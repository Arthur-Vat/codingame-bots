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
    let start = Weights::random(64, 9);
    let (_, aside) = split(&records);
    let before = measure(&start.values, 64, &records, None, &aside, 2);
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
    let start = Weights::random(64, 17);
    let (_, aside) = split(&records);
    let before = measure(&start.values, 64, &records, None, &aside, 2);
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
    let teachers = [Weights::random(64, 11), Weights::random(128, 12)].map(Teacher::Twins);
    let aims = taught(&records, &teachers, 3);
    let mean = |i: usize| (teachers[0].output(&records[i]) + teachers[1].output(&records[i])) / 2.0;
    assert!((0..100).all(|i| (aims[i] - mean(i)).abs() < 1e-6));
    let start = Weights::random(64, 13);
    let (_, aside) = split(&records);
    let before = measure(&start.values, 64, &records, Some(&aims), &aside, 1);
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
