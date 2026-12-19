use super::*;
use crate::test_util::{random_record, temp_dir};
use cg_arena::runner::{EndReason, MatchRecord};

fn played(scores: &[(Key, f64)]) -> BTreeMap<Key, Played> {
    scores
        .iter()
        .map(|&(key, score)| (key, Played { score }))
        .collect()
}

#[test]
fn wilson_brackets_the_rate() {
    let (low, high) = wilson(50.0, 100.0);
    assert!(low < 0.5 && 0.5 < high);
    assert!((high - low) < 0.21 && (high - low) > 0.18);
    assert_eq!(wilson(0.0, 0.0), (0.0, 1.0));
}

#[test]
fn paired_counts_by_seat() {
    let a = played(&[((1, 0), 1.0), ((1, 1), 0.0), ((2, 0), 1.0), ((2, 1), 0.5)]);
    let b = played(&[((1, 0), 0.0), ((1, 1), 1.0), ((2, 0), 1.0), ((3, 1), 0.0)]);
    assert_eq!(paired(&a, &b), [[1, 0], [0, 1]]);
}

fn sample(key: Key, won: bool, values: [f64; 6]) -> Sample {
    Sample { key, won, values }
}

#[test]
fn discordant_pairs_are_within_a_map_and_seat() {
    let samples = vec![
        // Same map and seat: the won game has the better first value.
        sample((1, 0), true, [2.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
        sample((1, 0), false, [1.0, 0.0, 0.0, 0.0, 0.0, 2.0]),
        // Same results: not discordant.
        sample((1, 0), false, [9.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
        // Another seat: never compared.
        sample((1, 1), true, [0.0; 6]),
    ];
    let tally = discordant(&samples);
    // Won (2) against two lost: first values 1 and 9.
    assert_eq!(tally[0], (1, 2));
    // The second values: 0 against 0 and 1.
    assert_eq!(tally[1], (0, 1));
    assert_eq!(tally[5], (1, 2));
}

/// A study directory with a control and one alternative, from random games.
#[test]
fn the_report_reads_a_directory() {
    let dir = temp_dir("opening-study");
    for name in ["pass", "pf01-sym"] {
        let records = dir.join(format!("records-{name}"));
        std::fs::create_dir_all(&records).expect("a directory");
        let mut lines = String::new();
        for pair in 0..2u32 {
            for swapped in [false, true] {
                let seed = 10 + u64::from(pair);
                let names = if swapped {
                    ["v037", name]
                } else {
                    [name, "v037"]
                };
                let record = random_record(seed, names);
                let line = GameRecord {
                    pair,
                    swapped,
                    game: MatchRecord {
                        seed,
                        seats: names.map(str::to_string),
                        winner: record.winner,
                        end: EndReason::Finished,
                        turns: record.turns.len() as u32,
                        max_answer_ms: [0.0; 2],
                        mean_answer_ms: [0.0; 2],
                        later_answer_ms: Default::default(),
                        recorded_turns: Vec::new(),
                    },
                };
                lines.push_str(&serde_json::to_string(&line).expect("json"));
                lines.push('\n');
                let file = records.join(format!("g-{pair}-{swapped}.json"));
                std::fs::write(file, serde_json::to_vec(&record).expect("json")).expect("a file");
            }
        }
        std::fs::write(dir.join(format!("{name}.jsonl")), lines).expect("a file");
    }
    let text = run(&dir, 2).expect("a report");
    assert!(text.contains("| pass | 4 |"), "{text}");
    assert!(text.contains("| pf01-sym | 4 |"), "{text}");
    assert!(text.contains("Against the control"));
    assert!(dir.join("README.md").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
