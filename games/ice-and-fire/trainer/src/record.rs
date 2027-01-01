//! A position of a playout, as the generator writes it and the training
//! keeps it in memory: 208 bytes, seen from the side to act with its HQ on
//! cell 0.

use ice_and_fire_engine::{Bits, State};

use crate::Board;

/// The bytes of a record in a file.
pub const BYTES: usize = 206;
/// The same with the cells that are cheap to take (E229).
pub const SEEN: usize = BYTES + 2 * BOARD;
/// The bytes of a board.
const BOARD: usize = 18;
/// The boards kept.
const BOARDS: usize = 10;
/// The numbers kept.
const NUMBERS: usize = 8;
/// The leaves of a search that are kept ([`flag::LEAF`]).
pub const GROUP: usize = 16;

/// Bits of [`Record::flags`].
pub mod flag {
    /// Blue is to act.
    pub const BLUE: u8 = 1;
    /// The side to act can take the HQ now.
    pub const WINS: u8 = 2;
    /// The other side could take the HQ if the side to act passed.
    pub const THREATENED: u8 = 4;
    /// A position that a search asked the score of, [`super::GROUP`] of each
    /// search one after the other: it has no score and no result, only the
    /// teachers say what it is worth.
    pub const LEAF: u8 = 8;
    /// What the bot knows of it was found again (E229): the boards of
    /// [`crate::inputs::DROPPED`] are empty.
    pub const AGAIN: u8 = 16;
}

/// Scratch: how much of the bot's formula, in percent of its usual share, is added to a
/// network's output while it learns. The records then hold the formula's points in place
/// of the search's score.
pub static FORMULA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A position, the score its search found, and the result of its game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    /// The map's cells and its mine spots; the cells of the side to act and
    /// of the other; the active ones, of both; the occupant's number, bit by
    /// bit (1 to 3 a unit's level, 4 a tower, 5 a mine); what the side to act
    /// can take at its next turn, then the other.
    pub(crate) boards: [[u8; BOARD]; BOARDS],
    /// What the side to act can take cheaply, then the other.
    pub(crate) cheap: [[u8; BOARD]; 2],
    /// Both sides' gold, income, margin and largest loss to one cut, the side
    /// to act first.
    pub numbers: [i16; NUMBERS],
    /// The search's score, in points, for the side to act.
    pub score: i16,
    /// The search that drew the start of the game: the positions of its games
    /// are trained on together or kept aside together.
    pub start: u32,
    pub turn: u8,
    pub flags: u8,
    /// 1 when the side to act won, -1 when it lost, 0 for a draw.
    pub result: i8,
}

/// What the generator knows of a position besides its state, the side to act
/// first in each pair.
#[derive(Clone, Copy, Debug, Default)]
pub struct Known {
    /// The cells each side can take at its next turn.
    pub reaches: [Bits; 2],
    /// Those it can take cheaply.
    pub cheap: [Bits; 2],
    pub margins: [i64; 2],
    /// The most each side can lose to one cut.
    pub cuts: [i64; 2],
    pub wins: bool,
    pub threatened: bool,
}

/// The cells seen from the other corner: cell `c` becomes `143 - c`.
fn turned(board: Board) -> Board {
    let [a, b, c] = board.map(|word| word.reverse_bits() >> 16);
    [c, b, a]
}

fn to_bytes(board: Board) -> [u8; BOARD] {
    std::array::from_fn(|i| (board[i / 6] >> (8 * (i % 6))) as u8)
}

fn to_board(bytes: &[u8; BOARD]) -> Board {
    std::array::from_fn(|i| (0..6).fold(0, |word, j| word | u64::from(bytes[6 * i + j]) << (8 * j)))
}

impl Record {
    /// Scratch: what the formula adds to the output ([`FORMULA`]).
    pub fn formula(&self) -> f32 {
        let share = FORMULA.load(std::sync::atomic::Ordering::Relaxed);
        if share == 0 {
            return 0.0;
        }
        let usual = if self.turn > 8 { 0.25 } else { 0.8 };
        share as f32 / 100.0 * usual * f32::from(self.score) / 80.0
    }

    /// The position with each cell moved by `to`, for the tests.
    #[cfg(test)]
    pub fn mirrored(&self, to: impl Fn(usize) -> usize) -> Record {
        let boards = self.boards.map(|board| {
            let mut image = [0; BOARD];
            for cell in (0..8 * BOARD).filter(|cell| board[cell / 8] >> (cell % 8) & 1 == 1) {
                image[to(cell) / 8] |= 1 << (to(cell) % 8);
            }
            image
        });
        Record {
            boards,
            cheap: [[0; BOARD]; 2],
            ..*self
        }
    }

    /// The same position as the other side sees it, the map turned so that its
    /// own HQ is where the side to act has its own here. Its score, its result
    /// and what its HQ risks stay those of the side to act.
    pub fn exchanged(&self) -> Record {
        let [valid, spots, ox, oy, active, b0, b1, b2, rx, ry] = self.boards.map(|mut board| {
            board.reverse();
            board.map(u8::reverse_bits)
        });
        let [gx, gy, ix, iy, mx, my, cx, cy] = self.numbers;
        let [qx, qy] = self.cheap.map(|mut board| {
            board.reverse();
            board.map(u8::reverse_bits)
        });
        Record {
            cheap: [qy, qx],
            boards: [valid, spots, oy, ox, active, b0, b1, b2, ry, rx],
            numbers: [gy, gx, iy, ix, my, mx, cy, cx],
            flags: self.flags ^ flag::BLUE,
            ..*self
        }
    }

    /// The record of `state`, the start of a turn, without a result yet.
    pub fn new(state: &State, known: &Known, score: i64, start: u32) -> Record {
        let me = state.to_act();
        let you = 1 - me;
        let [one, two, three] = [1, 2, 3].map(|level| state.units_of_level(level));
        let (towers, mines) = (state.towers(), state.mines());
        let boards = [
            state.map().valid,
            state.map().spots,
            state.owned(me),
            state.owned(you),
            state.active(me) | state.active(you),
            one | three | mines,
            two | three,
            towers | mines,
            known.reaches[0],
            known.reaches[1],
        ];
        let short = |value: i64| value.clamp(-30_000, 30_000) as i16;
        let flag = |on: bool, bit: u8| if on { bit } else { 0 };
        Record {
            boards: boards.map(|bits| {
                let words = bits.words();
                to_bytes(if me == 1 { turned(words) } else { words })
            }),
            numbers: [
                state.gold(me),
                state.gold(you),
                state.income(me),
                state.income(you),
                known.margins[0],
                known.margins[1],
                known.cuts[0],
                known.cuts[1],
            ]
            .map(short),
            cheap: [[0; BOARD]; 2],
            score: short(score),
            start,
            turn: state.game_turn() as u8,
            flags: flag(me == 1, flag::BLUE)
                | flag(known.wins, flag::WINS)
                | flag(known.threatened, flag::THREATENED),
            result: 0,
        }
    }

    /// The same position with what `known` says of it.
    pub fn with(&self, known: &Known) -> Record {
        let blue = self.flags & flag::BLUE != 0;
        let mut out = *self;
        let sets = known.reaches.into_iter().chain(known.cheap);
        for (board, reach) in out.boards[8..].iter_mut().chain(&mut out.cheap).zip(sets) {
            let words = reach.words();
            *board = to_bytes(if blue { turned(words) } else { words });
        }
        let values = known.margins.iter().chain(&known.cuts);
        for (number, value) in out.numbers[4..].iter_mut().zip(values) {
            *number = (*value).clamp(-30_000, 30_000) as i16;
        }
        out.flags &= !(flag::WINS | flag::THREATENED);
        out.flags |= if known.wins { flag::WINS } else { 0 };
        out.flags |= if known.threatened {
            flag::THREATENED
        } else {
            0
        };
        out
    }

    /// The boards as the map lies, not turned for blue.
    pub fn laid(&self) -> [Board; BOARDS] {
        let blue = self.flags & flag::BLUE != 0;
        self.boards()
            .map(|board| if blue { turned(board) } else { board })
    }

    /// The boards, in the order of the field.
    pub fn boards(&self) -> [Board; BOARDS] {
        self.boards.each_ref().map(to_board)
    }

    /// Whether the side to act can take the other's HQ now: the bot scores those
    /// positions itself, so the network does not learn them. Those where its own
    /// is threatened were left out too before E228.
    pub fn decided(&self) -> bool {
        self.flags & flag::WINS != 0
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend(self.boards.as_flattened());
        for value in self.numbers.iter().chain([&self.score]) {
            out.extend(value.to_le_bytes());
        }
        out.extend(self.start.to_le_bytes());
        out.extend([self.turn, self.flags, self.result as u8, 0]);
    }

    /// What can be taken cheaply, by the side to act then the other.
    pub fn cheap(&self) -> [Board; 2] {
        self.cheap.each_ref().map(to_board)
    }

    /// [`Record::write`], then the cells that are cheap to take.
    pub fn write_seen(&self, out: &mut Vec<u8>) {
        self.write(out);
        out.extend(self.cheap.as_flattened());
    }

    /// What [`Record::write_seen`] wrote.
    pub fn read_seen(bytes: &[u8; SEEN]) -> Record {
        let (record, cheap) = bytes.split_first_chunk::<BYTES>().expect("longer");
        Record {
            cheap: std::array::from_fn(|i| std::array::from_fn(|j| cheap[i * BOARD + j])),
            flags: bytes[BYTES - 3] | flag::AGAIN,
            ..Record::read(record)
        }
    }

    pub fn read(bytes: &[u8; BYTES]) -> Record {
        let at = BOARDS * BOARD;
        let short = |i: usize| i16::from_le_bytes([bytes[at + 2 * i], bytes[at + 2 * i + 1]]);
        let rest = at + 2 * (NUMBERS + 1);
        Record {
            cheap: [[0; BOARD]; 2],
            boards: std::array::from_fn(|i| std::array::from_fn(|j| bytes[i * BOARD + j])),
            numbers: std::array::from_fn(short),
            score: short(NUMBERS),
            start: u32::from_le_bytes(std::array::from_fn(|i| bytes[rest + i])),
            turn: bytes[rest + 4],
            flags: bytes[rest + 5],
            result: bytes[rest + 6] as i8,
        }
    }
}

#[cfg(test)]
mod tests;
