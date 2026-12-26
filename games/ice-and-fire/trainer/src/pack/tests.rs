use super::*;
use crate::net::Kind;
use crate::samples;

/// Reads what a [`Writer`] wrote, as the bot's `Reader` does.
struct Reader {
    digits: std::vec::IntoIter<u64>,
    code: u64,
    range: u64,
    odds: Vec<(i32, i32)>,
}

impl Reader {
    fn new(text: &str) -> Reader {
        let alphabet: Vec<u32> = (0..0x10000).filter(|&c| in_alphabet(c)).collect();
        assert_eq!(alphabet.len(), BASE as usize);
        let digit = |c| alphabet.binary_search(&u32::from(c)).expect("a digit") as u64;
        let digits: Vec<u64> = text.chars().map(digit).collect();
        Reader {
            digits: digits.into_iter(),
            code: 0,
            range: 1,
            odds: Writer::default().odds,
        }
    }

    fn bit(&mut self, model: usize) -> bool {
        while self.range < 1 << 32 {
            self.range *= u64::from(BASE);
            self.code = self.code * u64::from(BASE) + self.digits.next().expect("a digit");
        }
        let (odds, seen) = &mut self.odds[model];
        let bound = (self.range >> 16) * *odds as u64;
        let bit = self.code < bound;
        if bit {
            self.range = bound;
        } else {
            self.code -= bound;
            self.range -= bound;
        }
        *odds += ((i32::from(bit) << 16) - *odds) / (*seen + 2);
        *odds = (*odds).clamp(32, 65_504);
        *seen += i32::from(*seen < 160);
        bit
    }

    fn number(&mut self, context: usize) -> i32 {
        let digits = (0..15).take_while(|i| self.bit(16 * context + i)).count();
        if digits == 0 {
            return 0;
        }
        let mut number = 1;
        for i in 1..digits {
            let model = if i < 3 {
                1024 + 16 * digits + number
            } else {
                1024
            };
            number = 2 * number + usize::from(self.bit(model));
        }
        number as i32 * if self.bit(1024) { -1 } else { 1 }
    }

    /// The rows of the next part.
    fn rows(&mut self, rows: usize, width: usize) -> Vec<f32> {
        let exponents: Vec<i32> = (0..rows).map(|_| self.number(63)).collect();
        let mut sizes = vec![1f32; width];
        let mut mean = 8f32;
        let mut out = Vec::new();
        for exponent in exponents {
            let (mut sum, mut of) = (4.0 * mean, 4.0);
            for size in &mut sizes {
                let context = (sum / of * *size + 0.1).to_bits() >> 22;
                let number = self.number(context as usize - 247);
                out.push(number as f32 / (1u32 << exponent) as f32);
                let seen = number.abs() as f32;
                sum += seen;
                of += *size;
                *size = (0.9 * *size + 0.1 * seen * of / sum.max(0.1)).clamp(0.05, 20.0);
            }
            mean = sum / of;
        }
        out
    }
}

/// Numbers of every size, the largest and the smallest ones included.
#[test]
fn a_reader_reads_the_numbers_written() {
    let mut numbers: Vec<i32> = (0..15)
        .flat_map(|k| [1 << k, -(1 << k), (2 << k) - 1])
        .collect();
    numbers.extend([0, 0, 0, -32_767, 32_767, 0]);
    numbers.extend((0..5001).map(|i| (i * 7919 % 65_535 - 32_767) >> (i % 17)));
    let width = 4;
    let rows = numbers.len() / width;
    numbers.truncate(rows * width);
    let mut writer = Writer::default();
    writer.rows(&vec![0; rows], &numbers, width);
    let mut reader = Reader::new(&writer.finish());
    let read = reader.rows(rows, width);
    assert!(numbers.iter().zip(read).all(|(&x, y)| x as f32 == y));
    assert_eq!(reader.digits.next(), None);
}

const BOTH: Kind = Kind {
    squared: false,
    both: true,
};

#[test]
fn the_module_holds_the_rounded_networks() {
    let records = samples::records(500, 16);
    let nets = [
        Weights::random(128, 17, Kind::default()),
        Weights::random(64, 18, Kind::default()),
        Weights::random(64, 19, BOTH),
    ];
    let mut writer = Writer::default();
    let mut rounded = Vec::new();
    for net in &nets {
        let round =
            write(net, 0.0025, net.units / 2, &records, &mut writer).expect("weights that fit");
        assert!(
            blur(net, &round, &records) < 2.0,
            "{}",
            blur(net, &round, &records)
        );
        rounded.push(round);
    }
    let all = writer.finish();
    let module = module(&all, "a test");
    let text = module.split('"').nth(1).expect("a string");
    assert_eq!(text, all);
    let mut reader = Reader::new(text);
    for net in &rounded {
        let (pairs, shape) = (net.units / 2, Shape::of(net.units / 2, net.kind));
        let expect = |from: usize, to: usize| net.values[from..to].to_vec();
        let halvings = reader.rows(1, pairs);
        assert!(halvings.iter().all(|x| (0.0..8.0).contains(x)));
        assert_eq!(reader.rows(PLANES * RANKS, pairs), expect(0, shape.numbers));
        let cells = reader.rows(RANKS, CELLS);
        for (i, x) in expect(shape.cells, shape.dense).into_iter().enumerate() {
            assert_eq!(cells[i % RANKS * CELLS + i / RANKS], x);
        }
        let mut dense = expect(shape.dense, shape.given);
        dense.extend(expect(shape.theirs, shape.len));
        assert_eq!(reader.rows(dense.len() / DENSE, DENSE), dense);
        assert_eq!(reader.rows(GLOBALS, PAIRS), expect(shape.given, shape.out));
        assert_eq!(
            reader.rows(GLOBALS, pairs),
            expect(shape.numbers, shape.base)
        );
        assert_eq!(reader.rows(1, pairs), expect(shape.base, shape.cells));
        assert_eq!(reader.rows(1, PAIRS), expect(shape.out, shape.bias));
        assert_eq!(reader.rows(1, BIASES), expect(shape.bias, shape.decided));
    }
    assert_eq!(reader.digits.next(), None);
}

#[test]
fn a_weight_out_of_range_is_an_error() {
    let mut out = Writer::default();
    assert!(part(&mut [100.0], 1, &[9], &mut out).is_err());
    assert_eq!(part(&mut [60.0], 1, &[9], &mut out), Ok(()));
}

/// Units that stay at 0 or at 1, the three made here and six others of this
/// random network, are left out, and the output stays the same.
#[test]
fn units_that_never_change_are_left_out() {
    let records = samples::records(200, 19);
    let mut net = Weights::random(64, 20, Kind::default());
    let shape = Shape::new(PAIRS * 2);
    for (k, base) in [(3, 50.0), (17, -50.0), (30, 50.0)] {
        net.values[shape.base + k] = base;
    }
    let mut pruned = net.clone();
    let kept = prune(&mut pruned, &records, 23);
    assert_eq!(kept.len(), 23);
    assert!([3, 17, 30].iter().all(|k| !kept.contains(k)));
    assert!(blur(&net, &pruned, &records) < 0.0001);
    // The next ones are not free.
    prune(&mut pruned, &records, 21);
    assert!(blur(&net, &pruned, &records) > 0.001);
}

/// A training that goes on from a network with pairs left out moves the others
/// and leaves these at 0.
#[test]
fn pairs_left_out_stay_out_of_the_training() {
    let records = samples::records(400, 23);
    let mut start = Weights::random(64, 20, BOTH);
    keep(&mut start, &records, 20);
    let settings = crate::fit::Settings {
        steps: 20,
        batch: 64,
        threads: 1,
        ..Default::default()
    };
    let (net, _) =
        crate::fit::train(start.clone(), &records, None, &[], &settings, |_| {}).unwrap();
    let shape = Shape::of(PAIRS * 2, BOTH);
    let used = |net: &Weights| -> Vec<bool> {
        let rows = net.values[shape.planes..shape.cells].chunks_exact(PAIRS * 2);
        let rows: Vec<_> = rows.collect();
        (0..PAIRS * 2)
            .map(|k| rows.iter().any(|row| row[k] != 0.0))
            .collect()
    };
    assert_eq!(used(&start).iter().filter(|used| **used).count(), 20);
    assert_eq!(used(&net), used(&start));
    assert!(net != start);
}

/// A unit that says what another says is left out, and the other takes its
/// weights over.
#[test]
fn units_that_say_the_same_are_kept_once() {
    let records = samples::records(200, 19);
    let mut net = Weights::random(64, 20, BOTH);
    let shape = Shape::of(PAIRS * 2, BOTH);
    let mut pruned = net.clone();
    let kept = prune(&mut pruned, &records, 12);
    let (one, gone) = (kept[0], kept[1]);
    for row in net.values[shape.planes..shape.cells].chunks_exact_mut(PAIRS * 2) {
        row[gone] = row[one];
    }
    let mut pruned = net.clone();
    let kept = prune(&mut pruned, &records, 22);
    assert!(kept.contains(&one) != kept.contains(&gone));
    assert!(blur(&net, &pruned, &records) < 0.01);
}

/// A pair of the second layer that hardly counts is left out, and the output
/// keeps its mean; one that counts stays.
#[test]
fn outputs_that_count_for_nothing_are_left_out() {
    let records = samples::records(200, 19);
    let mut net = Weights::random(64, 20, BOTH);
    let shape = Shape::of(PAIRS * 2, BOTH);
    let out = &mut net.values[shape.out..shape.bias];
    out.iter_mut().for_each(|x| *x = 1.0);
    (out[2], out[5], out[7]) = (0.019, -0.019, 0.021);
    let mut left = net.clone();
    drop_weak(&mut left, &records);
    let out = &left.values[shape.out..shape.bias];
    assert_eq!((out[2], out[5], out[7]), (0.0, 0.0, 0.021));
    assert_eq!(out.iter().filter(|&&x| x == 0.0).count(), 2);
    let open: Vec<_> = records.iter().filter(|record| !record.decided()).collect();
    let mean = |net: &Weights| {
        open.iter().map(|record| net.output(record)).sum::<f32>() / open.len() as f32
    };
    assert!((mean(&net) - mean(&left)).abs() < 1e-4);
    // Closer than with these weights at 0 alone.
    let mut cut = left.clone();
    cut.values[shape.bias..shape.decided].copy_from_slice(&net.values[shape.bias..shape.decided]);
    let (kept, cut) = (blur(&net, &left, &records), blur(&net, &cut, &records));
    assert!(kept < cut, "{kept} {cut}");
}
