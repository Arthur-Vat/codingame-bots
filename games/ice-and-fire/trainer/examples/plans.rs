//! plans DATA[,DATA...] NET[+NET...]...: how well networks tell, of two plans for one turn, the one whose game wins, where the two end differently: the cross-entropy, one slope for each network; with the difference from the first and twice its standard error, by game start.
use ice_and_fire_trainer::{fit, net::Weights};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // SKIP=DATA[,DATA...]: the starts on a map of these files are left out; ONLY=DATA...: the others.
    let maps = |name: &str| -> Option<HashSet<[u64; 3]>> {
        let files = std::env::var(name).ok()?;
        let mut maps = HashSet::new();
        for file in files.split(',') {
            maps.extend(
                fit::read(&[file], 1.0)
                    .unwrap()
                    .iter()
                    .map(|r| r.boards()[0]),
            );
        }
        Some(maps)
    };
    let (skip, only) = (maps("SKIP"), maps("ONLY"));
    let mut firsts = Vec::new();
    let mut starts: Vec<Vec<usize>> = Vec::new();
    for file in args[0].split(',') {
        let records = fit::read(&[file], 1.0).unwrap();
        let mut by: BTreeMap<u32, (u8, Vec<usize>)> = BTreeMap::new();
        for (i, r) in records.iter().enumerate() {
            let e = by.entry(r.start).or_insert((r.turn, Vec::new()));
            if r.turn < e.0 {
                *e = (r.turn, Vec::new());
            }
            if r.turn == e.0 {
                e.1.push(i);
            }
        }
        for (_, (_, list)) in by {
            let list: Vec<usize> = list
                .into_iter()
                .filter(|&i| !records[i].decided() && records[i].result != 0)
                .collect();
            let map = list.first().map(|&i| records[i].boards()[0]);
            let on = |maps: &HashSet<[u64; 3]>| map.is_some_and(|map| maps.contains(&map));
            if skip.as_ref().is_some_and(on) || only.as_ref().is_some_and(|maps| !on(maps)) {
                continue;
            }
            let won = list.iter().filter(|&&i| records[i].result > 0).count();
            if won == 0 || won == list.len() {
                continue;
            }
            let from = firsts.len();
            firsts.extend(list.iter().map(|&i| records[i]));
            starts.push((from..firsts.len()).collect());
        }
    }
    let mut pairs: Vec<(usize, usize, usize, f64)> = Vec::new(); // winner, loser (for the side to act), start, weight
    for (s, list) in starts.iter().enumerate() {
        let before = pairs.len();
        for &a in list {
            for &b in list {
                if firsts[a].result > 0 && firsts[b].result < 0 {
                    pairs.push((a, b, s, 0.0));
                }
            }
        }
        let n = (pairs.len() - before) as f64;
        for p in &mut pairs[before..] {
            p.3 = 1.0 / n;
        }
    }
    println!(
        "{} starts, {} positions, {} pairs",
        starts.len(),
        firsts.len(),
        pairs.len()
    );
    let mut names: Vec<&str> = args[1..].iter().flat_map(|a| a.split('+')).collect();
    names.sort_unstable();
    names.dedup();
    let outs: HashMap<&str, Vec<f32>> = names
        .iter()
        .map(|&n| {
            // The score of the generator's search, in place of a network.
            if n == "/score" {
                return (n, fit::scores(&firsts));
            }
            let (file, cuts) = n.split_once('@').unwrap_or((n, ""));
            let net = Weights::load(Path::new(file)).unwrap();
            let mut seen = firsts.clone();
            if !cuts.is_empty() {
                let c: i16 = cuts.parse().unwrap();
                for r in &mut seen {
                    r.numbers[6] = c;
                    r.numbers[7] = c;
                }
            }
            (n, fit::taught(&seen, &[net], 4))
        })
        .collect();
    let bins = [(2u8, 5u8), (6, 9), (10, 14), (15, 20), (21, 60), (2, 99)];
    println!(
        "{:<34}{:>9}{}",
        "",
        "right",
        bins.map(|(a, b)| format!("{:>18}", format!("turns {a}-{b}")))
            .concat()
    );
    let mut first: Option<Vec<f64>> = None;
    for arg in &args[1..] {
        let parts: Vec<&Vec<f32>> = arg.split('+').map(|p| &outs[p]).collect();
        let z = |i: usize| parts.iter().map(|p| f64::from(p[i])).sum::<f64>() / parts.len() as f64;
        let d: Vec<f64> = pairs.iter().map(|&(a, b, ..)| z(a) - z(b)).collect();
        let mut k = 1.0;
        for _ in 0..30 {
            let (mut g, mut h) = (0.0, 0.0);
            for (d, p) in d.iter().zip(&pairs) {
                let q = 1.0 / (1.0 + (k * d).exp());
                g += p.3 * d * q;
                h += p.3 * d * d * q * (1.0 - q);
            }
            k += g / h;
        }
        let mut loss = vec![0f64; starts.len()];
        let mut right = 0.0;
        for (d, p) in d.iter().zip(&pairs) {
            loss[p.2] += p.3 * (1.0 + (-k * d).exp()).ln();
            right += p.3
                * if *d > 0.0 {
                    1.0
                } else if *d == 0.0 {
                    0.5
                } else {
                    0.0
                };
        }
        let short: String = arg
            .split('+')
            .map(|p| {
                Path::new(p)
                    .parent()
                    .and_then(|folder| folder.file_name())
                    .unwrap_or("1234567search".as_ref())
                    .to_string_lossy()
                    .chars()
                    .skip(7)
                    .collect::<String>()
                    + p.split_once('@').map_or("", |x| x.1)
            })
            .collect::<Vec<_>>()
            .join("+");
        let cells = bins
            .map(|(lo, hi)| {
                let at: Vec<usize> = (0..starts.len())
                    .filter(|&s| (lo..=hi).contains(&firsts[starts[s][0]].turn))
                    .collect();
                let n = at.len() as f64;
                match &first {
                    None => format!(
                        "{:>18}",
                        format!(
                            "{:.4} ({})",
                            at.iter().map(|&s| loss[s]).sum::<f64>() / n,
                            at.len()
                        )
                    ),
                    Some(f) => {
                        let v: Vec<f64> = at.iter().map(|&s| loss[s] - f[s]).collect();
                        let m = v.iter().sum::<f64>() / n;
                        let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n / n).sqrt();
                        format!("{:>18}", format!("{m:+.4} ±{:.4}", 2.0 * sd))
                    }
                }
            })
            .concat();
        println!(
            "{short:<34}{:>8.2}%{cells}",
            100.0 * right / starts.len() as f64
        );
        first.get_or_insert(loss);
    }
}
