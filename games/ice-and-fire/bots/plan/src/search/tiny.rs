//! Scratch (E228): what the short games say of each plan they compare, beside
//! simple measures of the position where it ends.
use std::fs::File;
use std::io::Write as _;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use ice_and_fire_engine::{State, HQ};

use crate::eval::whole::{idle, weaker_flank, weakness_of};
use crate::eval::{band, exposed_cut, front_threes};
use crate::net::known::known;

thread_local! {
    /// The seed of the plans to compare in the place of the best ones, or 0.
    pub static RANDOM: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// What the formula adds to the score of `state` for `me`, in points at its share.
pub fn beside(state: &State, me: usize) -> i64 {
    if state.outcome().is_some() {
        return 0;
    }
    let share = if state.game_turn() > 8 { 25 } else { 80 };
    let points = crate::net::formula(state) * share / 100;
    if state.to_act() == me {
        points
    } else {
        -points
    }
}

/// The measures of one side.
pub const EACH: usize = 17;

/// The measures of `state`, the start of the turn that follows ours: ours, then theirs.
pub fn measures(state: &State, me: usize) -> [f32; 2 * EACH] {
    let known = known(state);
    let mut out = [0.0; 2 * EACH];
    for (at, side) in [me, 1 - me].into_iter().enumerate() {
        // `known` puts the side to act first.
        let k = usize::from(side != state.to_act());
        let active = state.active(side);
        let count = |bits: ice_and_fire_engine::Bits| i64::from(bits.count());
        let level = |l| count(state.units_of_level(l) & state.units(side) & active);
        let values = [
            state.gold(side),
            state.income(side),
            count(active),
            count(state.owned(side).and_not(active)),
            level(1),
            level(2),
            level(3),
            count(state.towers() & active),
            count(state.mines() & active),
            known.margins[k].clamp(-150, 100),
            count(known.reaches[1 - k] & active),
            exposed_cut(active, HQ[side], known.reaches[1 - k] & active),
            count(band(state) & active),
            front_threes(state, side),
            weakness_of(active, HQ[side]),
            idle(state, side),
            weaker_flank(state, side),
        ];
        for (slot, value) in out[at * EACH..].iter_mut().zip(values) {
            *slot = value as f32;
        }
    }
    out
}

/// Writes one line for each plan compared, when `TINY_OUT` names a file: the turn's
/// number, the game's turn, the formula's part of its score, its score before the games, the three
/// scores after them, then its measures.
pub fn write(me: usize, rows: &[(State, i64, i64, [i64; 3])]) {
    static OUT: OnceLock<Option<Mutex<File>>> = OnceLock::new();
    static TURNS: AtomicU32 = AtomicU32::new(0);
    let Some(out) = OUT.get_or_init(|| {
        let path = std::env::var("TINY_OUT").ok()?;
        Some(Mutex::new(File::create(path).expect("TINY_OUT")))
    }) else {
        return;
    };
    let turn = TURNS.fetch_add(1, Ordering::Relaxed);
    let mut text = String::new();
    for (state, beside, score, said) in rows {
        let [a, b, c] = said;
        text += &format!("{turn},{},{beside},{score},{a},{b},{c}", state.game_turn());
        for value in measures(state, me) {
            text += &format!(",{value}");
        }
        text.push('\n');
    }
    out.lock()
        .expect("lock")
        .write_all(text.as_bytes())
        .expect("write");
}
