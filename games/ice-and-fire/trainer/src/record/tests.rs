use super::*;
use crate::samples;

#[test]
fn a_record_read_back_is_the_same() {
    for record in samples::records(200, 1) {
        let mut bytes = Vec::new();
        record.write(&mut bytes);
        assert_eq!(bytes.len(), BYTES);
        assert_eq!(Record::read(bytes.first_chunk().expect("a record")), record);
    }
}

#[test]
fn the_side_to_act_is_seen_from_its_own_corner() {
    let mut blue = 0;
    for record in samples::records(200, 2) {
        let [_, _, ours, theirs, ..] = record.boards();
        assert_eq!(ours[0] & 1, 1, "our HQ is on cell 0");
        assert_eq!(theirs[2] >> 47, 1, "theirs is on cell 143");
        blue += u32::from(record.flags & flag::BLUE);
    }
    assert!((50..150).contains(&blue), "{blue} of 200 are blue's");
}

#[test]
fn a_board_turned_twice_is_the_same() {
    let board = [0x1234_5678_9abc, 0x0f0f_0000_ffff, 0x8000_0000_0001];
    assert_eq!(turned(turned(board)), board);
    assert_eq!(turned([1 << 5, 0, 0]), [0, 0, 1 << (47 - 5)]);
    assert_eq!(to_board(&to_bytes(board)), board);
}

/// Twice is no change, and the bitboards of the exchanged position are those of
/// each side's counterpart on the turned map.
#[test]
fn an_exchanged_position_is_the_other_side_s_view() {
    use crate::inputs::{numbers, planes, PLANES};
    // The bitboards of x and of y that are each other's counterpart.
    let pairs = [
        (1, 3),
        (2, 4),
        (5, 8),
        (6, 9),
        (7, 10),
        (11, 12),
        (13, 14),
        (16, 17),
        (18, 19),
        (20, 21),
        (22, 23),
        (24, 25),
        (26, 27),
        (28, 29),
        (30, 31),
        (32, 34),
        (33, 35),
        (37, 38),
        (39, 42),
        (40, 43),
        (41, 44),
        (45, 46),
        (47, 48),
        (49, 50),
        (75, 76),
        (78, 79),
        (81, 82),
    ];
    let more = (51..75).step_by(2).map(|i| (i, i + 1));
    let mut to: [usize; PLANES] = std::array::from_fn(|i| i);
    for (a, b) in pairs.into_iter().chain(more) {
        (to[a], to[b]) = (b, a);
    }
    let turned = |board: Board| {
        let mut out = [0; 3];
        for cell in (0..144).filter(|cell| board[cell / 48] >> (cell % 48) & 1 == 1) {
            let cell = 143 - cell;
            out[cell / 48] |= 1 << (cell % 48);
        }
        out
    };
    for record in samples::records(60, 12) {
        let exchanged = record.exchanged();
        assert_eq!(exchanged.exchanged(), record);
        let (ours, theirs) = (planes(&record), planes(&exchanged));
        for plane in 0..PLANES {
            assert_eq!(theirs[plane], turned(ours[to[plane]]), "{plane}");
        }
        let (n, m) = (numbers(&record), numbers(&exchanged));
        assert_eq!(
            [m[0], m[1], m[2], m[3], m[4]],
            [n[1], n[0], n[3], n[2], n[4]]
        );
        assert_eq!(
            [m[5], m[6], m[7], m[8], m[9], m[10]],
            [1.0 - n[5], 1.0, n[8], n[7], n[10], n[9]]
        );
    }
}
