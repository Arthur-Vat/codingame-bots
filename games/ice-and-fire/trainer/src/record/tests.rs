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
