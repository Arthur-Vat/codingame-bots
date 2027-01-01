use super::*;
use crate::samples;

const KINDS: [Kind; 4] = {
    [
        Kind {
            squared: false,
            both: false,
            mixed: false,
            ways: false,
        },
        Kind {
            squared: true,
            both: false,
            mixed: false,
            ways: false,
        },
        Kind {
            squared: false,
            both: true,
            mixed: false,
            ways: false,
        },
        Kind {
            squared: true,
            both: true,
            mixed: false,
            ways: false,
        },
    ]
};

/// The slope of a sum of losses along the gradient of each part of the
/// weights is the gradient's length there, by finite differences.
fn check_gradient<const H: usize>(kind: Kind) {
    let records = samples::records(BLOCK, 5);
    let block: [&Record; BLOCK] = std::array::from_fn(|i| &records[i]);
    let weights = Weights::random(2 * H, 6, kind).values;
    // A loss that bends, so that each position has a slope of its own.
    let loss = |i: usize, z: f32| {
        let off = z - i as f32 / 40.0;
        (off * off, 2.0 * off)
    };
    let mut gradient = vec![0.0; weights.len()];
    let losses = |outs: &[f32; BLOCK]| std::array::from_fn(|i| loss(i, outs[i]));
    let total = accumulate::<H>(
        (&weights, kind),
        &block,
        losses,
        |_| None,
        &mut gradient,
        0.0,
    );
    let sum = |values: &[f32]| -> f64 {
        let out = |i: usize| f64::from(forward::<H>(values, kind, block[i]).out);
        (0..BLOCK).map(|i| (out(i) - i as f64 / 40.0).powi(2)).sum()
    };
    assert!((f64::from(total) - sum(&weights)).abs() < 1e-3);
    let shape = Shape::of(H, kind);
    let ends = [
        ("planes", shape.numbers),
        ("numbers", shape.base),
        ("base", shape.cells),
        ("cells", shape.dense),
        ("dense", shape.given),
        ("given", shape.out),
        ("out", shape.bias),
        ("bias", shape.decided),
        ("decided", shape.theirs),
        ("theirs", shape.mix),
        ("mix", shape.own),
        ("own", shape.ways),
        ("facts", shape.len.min(shape.ways + WAYS * TURNS)),
        ("turns", shape.len),
    ];
    let mut from = 0;
    for (name, to) in ends {
        if from == to {
            continue;
        }
        let part = &gradient[from..to];
        let length = part
            .iter()
            .map(|x| f64::from(*x).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(length > 0.0, "{name}");
        // Short: along a longer one, units pass the bends of their clip.
        let size = if ["planes", "own", "turns"].contains(&name) {
            1e-4
        } else {
            3e-4
        };
        let step = size / length;
        let moved = |sign: f64| {
            let mut values = weights.clone();
            for (value, slope) in values[from..to].iter_mut().zip(part) {
                *value += (sign * step * f64::from(*slope)) as f32;
            }
            sum(&values)
        };
        let slope = (moved(1.0) - moved(-1.0)) / (2.0 * size);
        println!("{name}: {slope:.4} {length:.4}");
        assert!(
            (slope / length - 1.0).abs() < 0.02,
            "{name}: slope {slope}, gradient {length}"
        );
        from = to;
    }
}

#[test]
fn the_gradient_is_the_slope_of_the_loss() {
    for kind in KINDS {
        check_gradient::<32>(kind);
    }
    check_gradient::<64>(Kind::default());
}

/// The same for a network that makes boards of its own.
#[test]
fn the_gradient_of_the_boards_it_makes_is_their_slope() {
    check_gradient::<32>(Kind {
        both: true,
        mixed: true,
        ..Kind::default()
    });
}

/// The same for a network whose cells' factors depend on the map, with and without
/// boards of its own.
#[test]
fn the_gradient_of_the_map_s_facts_is_their_slope() {
    for mixed in [false, true] {
        let both = true;
        check_gradient::<32>(Kind {
            both,
            mixed,
            ways: true,
            ..Kind::default()
        });
    }
}

/// A network given boards of its own keeps its other weights, and one saved with
/// them reads back the same.
#[test]
fn a_network_given_its_own_boards_keeps_its_weights() {
    let old = Weights::random(64, 9, KINDS[2]);
    let new = old.clone().grown(
        Kind {
            mixed: true,
            ..KINDS[2]
        },
        4,
    );
    assert!(new.kind.mixed && new.values.starts_with(&old.values));
    for record in &samples::records(BLOCK, 5) {
        let outs = [&old, &new].map(|net| forward::<32>(&net.values, net.kind, record).out);
        assert_eq!(outs[0], outs[1]);
    }
    let path = std::env::temp_dir().join(format!("mixed-{}.net", std::process::id()));
    new.save(&path).unwrap();
    assert_eq!(Weights::load(&path).unwrap(), new);
    std::fs::remove_file(&path).unwrap();
}

/// The same for the land predicted beside: the slope of both losses, along the
/// gradient of the first layer and along that of the predicting weights.
/// The first layer's factors are `scale` times random ones.
fn check_land(kind: Kind, scale: f32, step: f64, off: f64) {
    const H: usize = 32;
    let records = samples::records(BLOCK, 5);
    let block: [&Record; BLOCK] = std::array::from_fn(|i| &records[i]);
    let size = Shape::of(H, kind).len;
    let mut weights = Weights::random(2 * H, 6, kind).values;
    let factors = Shape::of(H, kind).base;
    weights[..factors].iter_mut().for_each(|x| *x *= scale);
    let mut rng = Rng::new(3);
    weights.extend((0..land_len(H)).map(|_| rng.unit() as f32 / 10.0 - 0.05));
    let aims = |i: usize| -> [f32; AREAS] {
        std::array::from_fn(|area| ((i * 7 + area * 5) % 11) as f32 / 11.0 - 0.5)
    };
    // A slope other than 0, which is what a decided position has.
    let losses = |outs: &[f32; BLOCK]| outs.map(|z| (0.01 * z, 0.01));
    let land = |i: usize| (!i.is_multiple_of(4)).then(|| (aims(i), 6.0));
    let mut gradient = vec![0.0; weights.len()];
    accumulate::<H>((&weights, kind), &block, losses, land, &mut gradient, 0.0);
    let sum = |values: &[f32]| -> f64 {
        let mut sum = 0.0;
        for (i, record) in block.iter().enumerate() {
            let pass = forward::<H>(values, kind, record);
            sum += 0.01 * f64::from(pass.out);
            let Some((aims, share)) = land(i) else {
                continue;
            };
            for (area, aim) in aims.iter().enumerate() {
                let mut out = 0.0;
                for (units, at) in pass.first.iter().zip([area, mirror_area(area)]) {
                    let row = &values[size + at * H..][..H];
                    let units = units.iter().map(|sum| unit(*sum, kind.squared));
                    out += units
                        .zip(row)
                        .map(|(unit, weight)| unit * weight)
                        .sum::<f32>();
                    out += values[size + AREAS * H + at];
                }
                sum += f64::from(share * (out - aim).powi(2)) / AREAS as f64;
            }
        }
        sum
    };
    let shape = Shape::of(H, kind);
    for (from, to) in [
        (0, shape.dense),
        (size, size + AREAS * H),
        (size + AREAS * H, weights.len()),
    ] {
        let part = &gradient[from..to];
        let length = part
            .iter()
            .map(|x| f64::from(*x).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(length > 0.0);
        let moved = |sign: f64| {
            let mut values = weights.clone();
            for (value, slope) in values[from..to].iter_mut().zip(part) {
                *value += (sign * step / length * f64::from(*slope)) as f32;
            }
            sum(&values)
        };
        let slope = (moved(1.0) - moved(-1.0)) / (2.0 * step);
        assert!(
            (slope / length - 1.0).abs() < off,
            "from {from}: slope {slope}, gradient {length}"
        );
    }
}

#[test]
fn the_gradient_of_the_land_is_the_slope_of_its_loss() {
    // No unit is near a bend of its clip, then many are, and the step is short.
    for kind in KINDS {
        check_land(kind, 0.05, 1e-4, 1e-3);
        check_land(kind, 1.0, 1e-4, 0.02);
    }
}

#[test]
fn a_network_read_back_is_the_same() {
    let path = std::env::temp_dir().join(format!("iaf-net-{}.net", std::process::id()));
    for kind in KINDS {
        for units in UNITS {
            let net = Weights::random(units, 7, kind);
            net.save(&path).expect("a file");
            // Not `assert_eq`, which would print a million weights.
            assert!(Weights::load(&path).as_ref() == Ok(&net), "{units} units");
        }
    }
    std::fs::write(&path, b"IAFNET02\x40\0\0\0\0\0\0\0").expect("a file");
    let error = Weights::load(&path).expect_err("one weight only");
    assert!(error.ends_with("64 units, 1 weights"), "{error}");
    std::fs::remove_file(&path).expect("the file");
}

/// Every bitboard of a record is read off its boards by rules that the mirror
/// image keeps, so that the mirrored record gives the same output.
#[test]
fn a_position_and_its_mirror_image_have_the_same_score() {
    let nets = KINDS.map(|kind| Weights::random(64, 8, kind));
    let mut told = 0;
    for record in samples::records(20, 9) {
        let mirrored = record.mirrored(mirror);
        for net in &nets {
            let (one, other) = (net.output(&record), net.output(&mirrored));
            assert!((one - other).abs() < 1e-4, "{one} {other}");
        }
        let pass = forward::<32>(&nets[0].values, nets[0].kind, &record);
        told += usize::from(pass.first[0] != pass.first[1]);
    }
    assert!(told > 0, "the twins see the same map");
}
