//! hold DATA NET[+NET...]...: the loss of the results of unseen games by each network or mean of networks, a logistic fit for each turn; with the difference from the first and twice its standard error, by game start.
use ice_and_fire_trainer::{fit, net::Weights};
use std::collections::HashMap;
use std::path::Path;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut records = fit::read(&[&args[0]], 1.0).unwrap();
    records.retain(|r| !r.decided() && r.result != 0 && r.turn >= 2);
    println!("{} positions", records.len());
    let mut names: Vec<&str> = args[1..].iter().flat_map(|a| a.split('+')).collect();
    names.sort_unstable();
    names.dedup();
    let outs: HashMap<&str, Vec<f32>> = names
        .iter()
        .map(|&n| {
            let (file, cuts) = n.split_once('@').unwrap_or((n, ""));
            let net = Weights::load(Path::new(file)).unwrap();
            let mut seen = records.clone();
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
    let bins = [(2, 5), (6, 9), (10, 14), (15, 20), (21, 60), (2, 99)];
    let short = |n: &str| {
        n.split('+')
            .map(|p| {
                Path::new(p)
                    .parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .chars()
                    .skip(7)
                    .collect::<String>()
                    + p.split_once('@').map_or("", |x| x.1)
            })
            .collect::<Vec<_>>()
            .join("+")
    };
    let mut first: Option<Vec<f64>> = None;
    println!(
        "{:<26}{}",
        "",
        bins.map(|(a, b)| format!("{:>18}", format!("turns {a}-{b}")))
            .concat()
    );
    for arg in &args[1..] {
        let parts: Vec<&Vec<f32>> = arg.split('+').map(|p| &outs[p]).collect();
        let z: Vec<f64> = (0..records.len())
            .map(|i| parts.iter().map(|p| f64::from(p[i])).sum::<f64>() / parts.len() as f64)
            .collect();
        let mut loss = vec![0f64; records.len()];
        for turn in 2..=100u8 {
            let at: Vec<usize> = (0..records.len())
                .filter(|&i| records[i].turn == turn)
                .collect();
            if at.is_empty() {
                continue;
            }
            let x = |i: usize| {
                [
                    z[i],
                    1.0,
                    if records[i].flags & 1 != 0 { 1.0 } else { -1.0 },
                ]
            };
            let mut w = [1.0, 0.0, 0.0];
            for _ in 0..12 {
                let mut g = [0f64; 3];
                let mut h = [[1e-3f64; 3]; 3];
                for (k, row) in h.iter_mut().enumerate() {
                    for (l, v) in row.iter_mut().enumerate() {
                        *v = if k == l { 1.0 } else { 0.0 };
                    }
                }
                for &i in &at {
                    let v = x(i);
                    let p = 1.0 / (1.0 + (-(v[0] * w[0] + v[1] * w[1] + v[2] * w[2])).exp());
                    let y = if records[i].result > 0 { 1.0 } else { 0.0 };
                    for k in 0..3 {
                        g[k] += (y - p) * v[k];
                        for l in 0..3 {
                            h[k][l] += p * (1.0 - p) * v[k] * v[l];
                        }
                    }
                }
                // Gauss
                let mut m = [[0f64; 4]; 3];
                for k in 0..3 {
                    m[k][..3].copy_from_slice(&h[k]);
                    m[k][3] = g[k];
                }
                for k in 0..3 {
                    let d = m[k][k];
                    for l in 0..4 {
                        m[k][l] /= d;
                    }
                    for j in 0..3 {
                        if j != k {
                            let f = m[j][k];
                            for l in 0..4 {
                                m[j][l] -= f * m[k][l];
                            }
                        }
                    }
                }
                for k in 0..3 {
                    w[k] += m[k][3];
                }
            }
            for &i in &at {
                let v = x(i);
                let s = v[0] * w[0] + v[1] * w[1] + v[2] * w[2];
                let y = records[i].result > 0;
                loss[i] = (1.0 + (if y { -s } else { s }).exp()).ln();
            }
        }
        let mut line = format!("{:<26}", short(arg));
        for (a, b) in bins {
            let at: Vec<usize> = (0..records.len())
                .filter(|&i| (a..=b).contains(&records[i].turn))
                .collect();
            let mean = at.iter().map(|&i| loss[i]).sum::<f64>() / at.len() as f64;
            if let Some(base) = &first {
                let mut by: HashMap<u32, f64> = HashMap::new();
                let diff = at.iter().map(|&i| loss[i] - base[i]).sum::<f64>() / at.len() as f64;
                for &i in &at {
                    *by.entry(records[i].start).or_default() += loss[i] - base[i] - diff;
                }
                let se = by.values().map(|v| v * v).sum::<f64>().sqrt() / at.len() as f64;
                line += &format!("{:>18}", format!("{:+.4} ±{:.4}", diff, 2.0 * se));
            } else {
                line += &format!("{:>18}", format!("{mean:.4}"));
            }
        }
        println!("{line}");
        if first.is_none() {
            first = Some(loss);
        }
    }
}
