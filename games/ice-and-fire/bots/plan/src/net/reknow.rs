//! `reknow`: what the bot knows of stored positions, found again by this build, so that
//! networks learn from games played before the inputs changed (E229).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use ice_and_fire_engine::{League, State, CELLS, SIZE};
use ice_and_fire_trainer::record::{flag, Record, BYTES};

use super::known::known_as;

/// The position of `record`.
fn state(record: &Record) -> Result<State, String> {
    let [valid, spots, own, other, active, b0, b1, b2, ..] = record.laid();
    let on = |board: [u64; 3], cell: usize| board[cell / 48] >> (cell % 48) & 1 == 1;
    let mut initial = String::new();
    let cells = || 0..CELLS;
    let count = cells().filter(|&cell| on(spots, cell)).count();
    let _ = writeln!(initial, "{count}");
    for cell in cells().filter(|&cell| on(spots, cell)) {
        let _ = writeln!(initial, "{} {}", cell % SIZE, cell / SIZE);
    }
    let [gold, theirs, income, their_income, ..] = record.numbers;
    let mut turn = format!("{gold}\n{income}\n{theirs}\n{their_income}\n");
    let (mut buildings, mut units) = (Vec::new(), Vec::new());
    for cell in cells() {
        let (x, y) = (cell % SIZE, cell / SIZE);
        let mine = on(own, cell);
        turn.push(
            match (on(valid, cell), mine, on(other, cell), on(active, cell)) {
                (false, ..) => '#',
                (_, true, _, true) => 'O',
                (_, true, _, false) => 'o',
                (_, _, true, true) => 'X',
                (_, _, true, false) => 'x',
                _ => '.',
            },
        );
        if x == SIZE - 1 {
            turn.push('\n');
        }
        let owner = u8::from(!mine);
        if (cell == 0 || cell == CELLS - 1) && (mine || on(other, cell)) {
            buildings.push(format!("{owner} 0 {x} {y}"));
        }
        match u8::from(on(b0, cell)) + 2 * u8::from(on(b1, cell)) + 4 * u8::from(on(b2, cell)) {
            0 => {}
            level @ 1..=3 => units.push(format!("{owner} {} {level} {x} {y}", cell + 1)),
            4 => buildings.push(format!("{owner} 2 {x} {y}")),
            _ => buildings.push(format!("{owner} 1 {x} {y}")),
        }
    }
    for lines in [buildings, units] {
        let _ = writeln!(turn, "{}", lines.len());
        for line in lines {
            let _ = writeln!(turn, "{line}");
        }
    }
    State::read(&initial, &turn, League::Bronze, u32::from(record.turn))
}

/// The `.bin` files under `from`.
fn files(from: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(from)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, out)?;
        } else if path.extension().is_some_and(|end| end == "bin") {
            out.push(path);
        }
    }
    Ok(())
}

/// Runs `reknow DATA OUT JOIN ALONE CHEAP THREADS`: the files of DATA with what is known found
/// again, at the same places under OUT; how many positions, and how many changed.
pub fn run(args: &[String]) -> Result<String, String> {
    let [data, out, join, alone, cheap, threads] = args else {
        return Err("reknow DATA OUT JOIN ALONE CHEAP THREADS".into());
    };
    let (join, alone) = (join == "1", alone == "1");
    let cheap: i64 = cheap.parse().map_err(|_| "bad CHEAP")?;
    let threads: usize = threads.parse().map_err(|_| "bad THREADS")?;
    let (data, out) = (Path::new(data), Path::new(out));
    let mut all = Vec::new();
    files(data, &mut all).map_err(|err| err.to_string())?;
    all.sort();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let sums = std::sync::Mutex::new([0usize; 6]);
    let failed = std::sync::Mutex::new(None);
    let work = || -> Result<(), String> {
        ice_and_fire_tactics::chain::REJOIN.set([join; 3]);
        while let Some(path) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let bytes = std::fs::read(path).map_err(|err| err.to_string())?;
            let (chunks, []) = bytes.as_chunks::<BYTES>() else {
                return Err(format!("{}: not whole records", path.display()));
            };
            let mut body = Vec::with_capacity(bytes.len());
            let mut sum = [0usize; 6];
            // Scratch: the formula's points, in a file beside.
            let mut formula = Vec::new();
            for chunk in chunks {
                let old = Record::read(chunk);
                let state = state(&old)?;
                let new = old.with(&known_as(&state, alone, cheap));
                new.write_seen(&mut body);
                let points = crate::net::formula(&state).clamp(-3000, 3000) as i16;
                formula.extend(points.to_le_bytes());
                let (a, b) = (old.boards(), new.boards());
                let flags = |bit: u8| old.flags & bit != new.flags & bit;
                let changed = [
                    true,
                    old != new,
                    a[8] != b[8] || a[9] != b[9],
                    old.numbers != new.numbers,
                    flags(flag::WINS),
                    flags(flag::THREATENED),
                ];
                for (sum, changed) in sum.iter_mut().zip(changed) {
                    *sum += usize::from(changed);
                }
            }
            let to = out.join(path.strip_prefix(data).map_err(|err| err.to_string())?);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
            }
            std::fs::write(&to, body).map_err(|err| err.to_string())?;
            std::fs::write(to.with_extension("form"), formula).map_err(|err| err.to_string())?;
            let mut sums = sums.lock().map_err(|_| "a thread failed")?;
            for (total, sum) in sums.iter_mut().zip(sum) {
                *total += sum;
            }
        }
        Ok(())
    };
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| {
                if let Err(err) = work() {
                    *failed.lock().unwrap() = Some(err);
                }
            });
        }
    });
    if let Some(err) = failed.into_inner().unwrap() {
        return Err(err);
    }
    let [n, changed, reaches, numbers, wins, threats] = sums.into_inner().unwrap();
    Ok(format!("{n} positions, {changed} changed: reaches of {reaches}, numbers of {numbers}, wins of {wins}, threats of {threats}\n"))
}
