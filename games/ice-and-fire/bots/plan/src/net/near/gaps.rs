//! Scratch (E226): `gaps OUT WIDE.net SMALL.net FILE.bin...`: for each position, with 16 bytes: the
//! networks' mean, the first correction, the longer one, each as f32, and its place in the file.
use super::{Near, Seen, PLANES};
use ice_and_fire_engine::Bits;
use ice_and_fire_trainer::{
    fit,
    net::Weights,
    record::{Record, BYTES},
};
use std::io::Write;

pub fn run(args: &[String]) -> Result<String, String> {
    let nets: Vec<Weights> = args[1..3]
        .iter()
        .map(|f| Weights::load(std::path::Path::new(f)).unwrap())
        .collect();
    let near: [Near<32>; 2] = [0, 1].map(Near::new);
    let mut out = std::io::BufWriter::new(std::fs::File::create(&args[0]).unwrap());
    let mut all = 0;
    for file in &args[3..] {
        let bytes = std::fs::read(file).unwrap();
        let rows = bytes.as_chunks::<BYTES>().0;
        let records: Vec<Record> = rows.iter().map(Record::read).collect();
        let mut bare = records.clone();
        for r in &mut bare {
            r.numbers[6] = 10;
            r.numbers[7] = 10;
        }
        let wide = fit::taught(&records, &nets[..1], 4);
        let small = fit::taught(&bare, &nets[1..], 4);
        let mut seen = [Seen::<32>::NONE, Seen::NONE];
        for (at, row) in rows.iter().enumerate() {
            let board = |i: usize| -> Bits {
                (0..144)
                    .filter(|c| row[18 * i + c / 8] >> (c % 8) & 1 == 1)
                    .fold(Bits::EMPTY, |b, c| b | Bits::cell(c))
            };
            let [v, sp, ox, oy, ac, b0, b1, b2, rx, ry] = std::array::from_fn(board);
            let (l1, l2, l3) = (b0.and_not(b1 | b2), b1.and_not(b0), b0 & b1);
            let (tw, mi) = (b2.and_not(b0), b2 & b0);
            let new: [Bits; PLANES] = [
                v,
                sp,
                ox,
                oy,
                ac & ox,
                ac & oy,
                l1 & ox,
                l2 & ox,
                l3 & ox,
                l1 & oy,
                l2 & oy,
                l3 & oy,
                tw & ox,
                tw & oy,
                mi & ox,
                mi & oy,
                rx,
                ry,
                Bits::cell(0),
                Bits::cell(143),
            ];
            let r = &records[at];
            let n = r.numbers.map(i64::from);
            let turn = usize::from(row[202]);
            let numbers = [
                n[0],
                n[1],
                n[2],
                n[3],
                turn as i64,
                i64::from(row[203] & 1),
                0,
                n[4],
                n[5],
                n[6],
                n[7],
            ];
            let mean = (2.0 * wide[at] + small[at]) / 3.0;
            let said: [f32; 2] =
                std::array::from_fn(|k| near[k].output_of(&mut seen[k], new, 0, turn, &numbers));
            for x in [mean, said[0], said[1], small[at]] {
                out.write_all(&x.to_le_bytes()).unwrap();
            }
        }
        all += rows.len();
    }
    Ok(format!("{all} positions"))
}
