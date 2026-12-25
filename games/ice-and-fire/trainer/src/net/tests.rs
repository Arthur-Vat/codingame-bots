use super::*;
use crate::samples;

/// The slope of a sum of losses along the gradient of each part of the
/// weights is the gradient's length there, by finite differences.
fn check_gradient<const H: usize>() {
    let records = samples::records(BLOCK, 5);
    let block: [&Record; BLOCK] = std::array::from_fn(|i| &records[i]);
    let weights = Weights::random(2 * H, 6).values;
    // A loss that bends, so that each position has a slope of its own.
    let loss = |i: usize, z: f32| {
        let off = z - i as f32 / 40.0;
        (off * off, 2.0 * off)
    };
    let mut gradient = vec![0.0; weights.len()];
    let total = accumulate::<H>(&weights, &block, loss, &mut gradient, 0.0);
    let sum = |values: &[f32]| -> f64 {
        let out = |i: usize| f64::from(forward::<H>(values, block[i]).out);
        (0..BLOCK).map(|i| (out(i) - i as f64 / 40.0).powi(2)).sum()
    };
    assert!((f64::from(total) - sum(&weights)).abs() < 1e-3);
    let shape = Shape::new(H);
    let ends = [
        ("planes", shape.numbers),
        ("numbers", shape.base),
        ("base", shape.cells),
        ("cells", shape.dense),
        ("dense", shape.given),
        ("given", shape.out),
        ("out", shape.bias),
        ("bias", shape.decided),
        ("decided", shape.len),
    ];
    let mut from = 0;
    for (name, to) in ends {
        let part = &gradient[from..to];
        let length = part
            .iter()
            .map(|x| f64::from(*x).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(length > 0.0, "{name}");
        // Short: along a longer one, units pass the bends of their clip.
        let step = 3e-4 / length;
        let moved = |sign: f64| {
            let mut values = weights.clone();
            for (value, slope) in values[from..to].iter_mut().zip(part) {
                *value += (sign * step * f64::from(*slope)) as f32;
            }
            sum(&values)
        };
        let slope = (moved(1.0) - moved(-1.0)) / 6e-4;
        assert!(
            (slope / length - 1.0).abs() < 0.02,
            "{name}: slope {slope}, gradient {length}"
        );
        from = to;
    }
}

#[test]
fn the_gradient_is_the_slope_of_the_loss() {
    check_gradient::<32>();
    check_gradient::<64>();
}

#[test]
fn a_network_read_back_is_the_same() {
    let path = std::env::temp_dir().join(format!("iaf-net-{}.net", std::process::id()));
    let net = Weights::random(64, 7);
    net.save(&path).expect("a file");
    assert_eq!(Weights::load(&path), Ok(net));
    std::fs::write(&path, b"IAFNET02\x40\0\0\0\0\0\0\0").expect("a file");
    let error = Weights::load(&path).expect_err("one weight only");
    assert!(error.ends_with("64 units, 1 weights"), "{error}");
    std::fs::remove_file(&path).expect("the file");
}

/// Every bitboard of a record is read off its boards by rules that the mirror
/// image keeps, so that the mirrored record gives the same output.
#[test]
fn a_position_and_its_mirror_image_have_the_same_score() {
    let net = Weights::random(64, 8);
    let mut told = 0;
    for record in samples::records(20, 9) {
        let mirrored = record.mirrored(mirror);
        let (one, other) = (net.output(&record), net.output(&mirrored));
        assert!((one - other).abs() < 1e-4, "{one} {other}");
        let pass = forward::<32>(&net.values, &record);
        told += usize::from(pass.first[0] != pass.first[1]);
    }
    assert!(told > 0, "the twins see the same map");
}
