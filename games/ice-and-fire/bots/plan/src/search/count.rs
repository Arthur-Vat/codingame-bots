//! Scratch (E229): what the tries of a climb ask, and how far their order is from the best.
use std::cell::{Cell, RefCell};

thread_local! {
    pub static ASKED: Cell<u64> = const { Cell::new(0) };
    static SUMS: RefCell<[[f64; 16]; 2]> = const { RefCell::new([[0.0; 16]; 2]) };
}

pub struct Pass {
    side: usize,
    lazy: bool,
    tries: Vec<(bool, u64, bool)>,
}

impl Pass {
    pub fn new(opponent: bool, lazy: bool, _: usize) -> Pass {
        Pass { side: usize::from(opponent), lazy, tries: Vec::new() }
    }
    pub fn add(&mut self, old: i64, asked: u64, passed: bool, _gain: i64) {
        self.tries.push((old == i64::MAX, asked, passed));
    }
}

impl Drop for Pass {
    fn drop(&mut self) {
        SUMS.with_borrow_mut(|sums| {
            let s = &mut sums[self.side];
            let winner = self.tries.iter().rposition(|t| t.2);
            s[0] += 1.0;
            s[1] += f64::from(u8::from(winner.is_some()));
            for (i, &(new, asked, passed)) in self.tries.iter().enumerate() {
                let asked = asked as f64;
                let kind = if Some(i) == winner { 0 } else if passed { 1 } else { 2 };
                s[2 + 2 * kind] += 1.0;
                s[3 + 2 * kind] += asked;
                if new { s[8] += 1.0; s[9] += asked; if passed { s[10] += 1.0; } }
                // The others with the winner first: at most one score each.
                s[11] += if kind == 0 { asked } else { asked.min(1.0) };
            }
            let _ = self.lazy;
        });
    }
}

pub fn beam(opponent: bool, asked: u64, kept: bool) {
    SUMS.with_borrow_mut(|sums| {
        let s = &mut sums[usize::from(opponent)];
        let at = if kept { 12 } else { 14 };
        s[at] += 1.0;
        s[at + 1] += asked as f64;
    });
}

pub fn report() -> String {
    let all = ASKED.get() as f64;
    SUMS.with_borrow(|sums| {
        let mut out = format!("scores asked against replies {all}\n");
        for (name, s) in ["ours", "theirs"].iter().zip(sums) {
            let share = |x: f64| 100.0 * x / all;
            out += &format!("{name}: passes {} with a winner {}; winners {} ask {:.1}% ({:.2} each); passed then beaten {} ask {:.1}% ({:.2}); refused {} ask {:.1}% ({:.2}); new ones {} ask {:.1}%, passed {}; with the winner first {:.1}% in place of {:.1}%; beam kept {} ask {:.1}% ({:.2}), refused {} ask {:.1}% ({:.2})\n",
                s[0], s[1], s[2], share(s[3]), s[3]/s[2], s[4], share(s[5]), s[5]/s[4], s[6], share(s[7]), s[7]/s[6], s[8], share(s[9]), s[10], share(s[11]), share(s[3]+s[5]+s[7]), s[12], share(s[13]), s[13]/s[12], s[14], share(s[15]), s[15]/s[14]);
        }
        out
    })
}
