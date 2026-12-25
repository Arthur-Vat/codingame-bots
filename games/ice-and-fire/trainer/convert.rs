//! Old records (308 bytes) to the new ones (206 bytes), dropping those the training left out (k != 0).
//! E223, this branch only: `convert IN OUT` for a run of E222's scratch pipeline.
use std::io::{BufReader, BufWriter, Read, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut input = BufReader::with_capacity(1 << 20, std::fs::File::open(&args[1]).unwrap());
    let mut out = BufWriter::with_capacity(1 << 20, std::fs::File::create(&args[2]).unwrap());
    let (mut old, mut count) = ([0u8; 308], 0);
    while input.read_exact(&mut old).is_ok() {
        // 15 planes of 18 bytes, 8 numbers (270), turn 286, seat 287, ev 288, score 292, game 296, res 300, exp 301, left 302, fl 304, k 305, m 306.
        if old[305] != 0 {
            continue;
        }
        let mut new = [0u8; 206];
        for i in 0..18 {
            let p = |plane: usize| old[plane * 18 + i];
            let units = p(6) | p(7);
            let planes = [
                p(0),
                p(1),
                p(2),
                p(4),
                p(3) | p(5),
                (units & (p(8) | p(10))) | p(12),
                units & (p(9) | p(10)),
                p(11) | p(12),
                p(13),
                p(14),
            ];
            for (plane, byte) in planes.into_iter().enumerate() {
                new[plane * 18 + i] = byte;
            }
        }
        new[180..196].copy_from_slice(&old[270..286]);
        let score = i32::from_le_bytes(old[292..296].try_into().unwrap()).clamp(-30000, 30000);
        new[196..198].copy_from_slice(&(score as i16).to_le_bytes());
        new[198..202].copy_from_slice(&old[296..300]);
        new[202] = old[286];
        let flags = old[304];
        new[203] = (old[287] & 1) | (flags & 1) << 1 | (flags & 2) << 1;
        new[204] = old[300];
        out.write_all(&new).unwrap();
        count += 1;
    }
    println!("{count} positions");
}
