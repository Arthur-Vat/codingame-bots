use super::*;
use crate::samples;

/// The rows of the next part, as the bot reads them.
fn read(bytes: &mut impl Iterator<Item = u8>, rows: usize, width: usize) -> Vec<f32> {
    let digits: Vec<u8> = bytes.by_ref().take(rows).collect();
    let mut out = Vec::new();
    for digits in digits {
        for _ in 0..width {
            let mut next = || bytes.next().expect("a byte");
            let value = match next() {
                128 => i16::from_le_bytes([next(), next()]),
                byte => i16::from(byte as i8),
            };
            out.push(f32::from(value) / (1u32 << digits) as f32);
        }
    }
    out
}

#[test]
fn the_module_holds_the_rounded_networks() {
    let records = samples::records(500, 16);
    let nets = [Weights::random(128, 17), Weights::random(64, 18)];
    let mut all = Vec::new();
    let mut rounded = Vec::new();
    for net in &nets {
        let (bytes, round) = bytes(net, 0.0025, &records).expect("weights that fit");
        assert!(
            blur(net, &round, &records) < 2.0,
            "{}",
            blur(net, &round, &records)
        );
        all.extend(bytes);
        rounded.push(round);
    }
    let module = module(&all, "a test").expect("a module");
    let text = module.split('"').nth(1).expect("a string");
    let unpacked = cg_pack::unpack_compressed(text).expect("packed bytes");
    assert_eq!(unpacked, all);
    let mut bytes = unpacked.into_iter();
    for net in &rounded {
        let (pairs, shape) = (net.units / 2, Shape::new(net.units / 2));
        let expect = |from: usize, to: usize| net.values[from..to].to_vec();
        assert_eq!(
            read(&mut bytes, PLANES * RANKS, pairs),
            expect(0, shape.numbers)
        );
        let cells = read(&mut bytes, RANKS, CELLS);
        for (i, x) in expect(shape.cells, shape.dense).into_iter().enumerate() {
            assert_eq!(cells[i % RANKS * CELLS + i / RANKS], x);
        }
        assert_eq!(
            read(&mut bytes, pairs, DENSE),
            expect(shape.dense, shape.given)
        );
        assert_eq!(
            read(&mut bytes, GLOBALS, PAIRS),
            expect(shape.given, shape.out)
        );
        assert_eq!(
            read(&mut bytes, GLOBALS, pairs),
            expect(shape.numbers, shape.base)
        );
        assert_eq!(read(&mut bytes, 1, pairs), expect(shape.base, shape.cells));
        assert_eq!(read(&mut bytes, 1, PAIRS), expect(shape.out, shape.bias));
        assert_eq!(
            read(&mut bytes, 1, BIASES),
            expect(shape.bias, shape.decided)
        );
    }
    assert_eq!(bytes.next(), None);
}

#[test]
fn a_weight_out_of_range_is_an_error() {
    let mut out = Vec::new();
    assert!(part(&mut [100.0], 1, &[9], &mut out).is_err());
    assert_eq!(part(&mut [60.0], 1, &[9], &mut out), Ok(()));
}
