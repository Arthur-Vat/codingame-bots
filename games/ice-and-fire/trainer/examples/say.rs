//! Scratch (E226). say FILE.bin OUT NET[@CUTS]:SHARE...: the mean, by these shares, of what the networks say of each record, as f32
use ice_and_fire_trainer::{
    fit,
    net::Weights,
    record::{Record, BYTES, SEEN},
};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bytes = std::fs::read(&args[0]).unwrap();
    // With SEEN, files that `reknow` wrote.
    let records: Vec<Record> = if std::env::var("SEEN").is_ok() {
        let (chunks, rest) = bytes.as_chunks::<SEEN>();
        assert!(rest.is_empty());
        chunks.iter().map(Record::read_seen).collect()
    } else {
        let (chunks, rest) = bytes.as_chunks::<BYTES>();
        assert!(rest.is_empty());
        chunks.iter().map(Record::read).collect()
    };
    let mut sums = vec![0f32; records.len()];
    let mut whole = 0.0;
    for part in &args[2..] {
        let (net, share) = part.rsplit_once(':').unwrap();
        let share: f32 = share.parse().unwrap();
        let (file, cuts) = net.split_once('@').unwrap_or((net, ""));
        let mut seen = records.clone();
        if let Ok(cuts) = cuts.parse::<i16>() {
            for r in &mut seen {
                r.numbers[6] = cuts;
                r.numbers[7] = cuts;
            }
        }
        let net = Weights::load(std::path::Path::new(file)).unwrap();
        for (sum, said) in sums.iter_mut().zip(fit::taught(&seen, &[net], 4)) {
            *sum += share * said;
        }
        whole += share;
    }
    let out: Vec<u8> = sums.iter().flat_map(|s| (s / whole).to_le_bytes()).collect();
    std::fs::write(&args[1], out).unwrap();
}
