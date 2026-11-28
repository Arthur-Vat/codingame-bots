//! Scratch (level-one study): replays CodinGame logs with our engine and writes
//! per-unit-turn events, per-unit summaries, per-training rows and per-ply rows
//! as CSV. Usage: levelone OUTDIR THREADS LOG.json...
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;

use ice_and_fire_engine::{Bits, Command, League, Outcome, State, CELLS, HQ, SIZE};
use ice_and_fire_referee::map::generate;

const FAR: u8 = 99;

fn parse(part: &str) -> Option<Command> {
    let w: Vec<&str> = part.split_whitespace().collect();
    let num = |i: usize| w.get(i).and_then(|x| x.parse::<u32>().ok());
    let small = |i: usize| num(i).and_then(|n| u8::try_from(n).ok());
    match w.first().copied()? {
        "MOVE" => Some(Command::Move { id: num(1)?, x: small(2)?, y: small(3)? }),
        "TRAIN" => Some(Command::Train { level: small(1)?, x: small(2)?, y: small(3)? }),
        "BUILD" => {
            let (x, y) = (small(2)?, small(3)?);
            match w.get(1).copied()? {
                "MINE" => Some(Command::BuildMine { x, y }),
                "TOWER" => Some(Command::BuildTower { x, y }),
                _ => None,
            }
        }
        _ => None,
    }
}

fn flood(cells: Bits, root: usize) -> Bits {
    if !cells.test(root) {
        return Bits::EMPTY;
    }
    let mut r = Bits::cell(root);
    loop {
        let n = (r | r.neighbours()) & cells;
        if n == r {
            return r;
        }
        r = n;
    }
}

/// Steps from every cell to the nearest cell of `set`, over valid cells.
fn dist_set(set: Bits, valid: Bits) -> [u8; CELLS] {
    let mut d = [FAR; CELLS];
    let mut seen = set & valid;
    let mut ring = seen;
    let mut k = 0u8;
    while !ring.is_empty() && k < 60 {
        for c in ring.iter() {
            d[c] = k;
        }
        let next = ((ring | ring.neighbours()) & valid).and_not(seen);
        seen = seen | next;
        ring = next;
        k += 1;
    }
    d
}

fn ball(c: usize, k: usize, valid: Bits) -> Bits {
    let mut r = Bits::cell(c);
    for _ in 0..k {
        r = (r | r.neighbours()) & valid;
    }
    r
}

fn band(d: u8) -> usize {
    match d {
        0 | 1 => 0,
        2 | 3 => 1,
        4 | 5 => 2,
        _ => 3,
    }
}

/// Distances and sets of `s` in `st`.
struct View {
    d_en: [u8; CELLS],
    d_front: [u8; CELLS],
    d_neu: [u8; CELLS],
    joints: Bits,
}

fn view(st: &State, s: usize) -> View {
    let o = 1 - s;
    let valid = st.map().valid;
    let active = st.active(s);
    let en_active = st.active(o);
    let front = active & st.owned(o).neighbours();
    let neutral = valid.and_not(st.owned(0) | st.owned(1));
    let total = active.count();
    let mut joints = Bits::EMPTY;
    for v in active.iter() {
        if v != HQ[s] && flood(active.and_not(Bits::cell(v)), HQ[s]).count() + 1 < total {
            joints.set(v);
        }
    }
    View {
        d_en: dist_set(en_active, valid),
        d_front: dist_set(front, valid),
        d_neu: dist_set(neutral, valid),
        joints,
    }
}

#[derive(Default, Clone)]
struct Ev {
    seat: usize,
    gt: u32,
    uid: u32,
    age: u32,
    act: u8,
    dir: i8,
    kill: u8,
    d_en: u8,
    d_front: u8,
    d_hq: u8,
    nneu: u32,
    ncap: u32,
    own1: u32,
    own2: u32,
    joint: u8,
    en_u2: u32,
    en_hi2: u32,
    en_t2: u32,
    lead: i32,
    gold: i64,
    from: usize,
    to: usize,
}

#[derive(Default, Clone)]
struct Unit {
    seat: usize,
    born: u32,
    level: u8,
    kind: u8,
    lived: u32,
    neu: u32,
    enemy: u32,
    kills: u32,
    idle: u32,
    death: u8,
    death_gt: u32,
    inactive_last: u8,
    front_ever: u8,
    alive: bool,
}

struct Out {
    events: String,
    units: String,
    trains: String,
    plies: String,
    game: String,
    problems: Vec<String>,
}

fn cell_of(st: &State, seat: usize, id: u32) -> Option<usize> {
    st.units(seat).iter().find(|&c| st.unit_id(c) == Some(id))
}

fn process(gid: u64, path: &str) -> Result<Out, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let opts = v["game_options"].as_str().unwrap_or("");
    let seed: i64 = opts
        .lines()
        .find_map(|l| l.trim().strip_prefix("seed="))
        .ok_or("no seed")?
        .trim()
        .parse()
        .map_err(|_| "bad seed")?;
    // Answers.
    let mut answers: Vec<(usize, String)> = Vec::new();
    for f in v["frames"].as_array().ok_or("no frames")? {
        let late = f["summary"]
            .as_str()
            .is_some_and(|t| t.lines().any(|l| l.trim().ends_with(" timeout!")));
        if late {
            continue;
        }
        if let Some(s) = f["stdout"].as_str() {
            let seat = f["agent"].as_u64().ok_or("no agent")? as usize;
            if seat != answers.len() % 2 {
                return Err("answer order".into());
            }
            answers.push((seat, s.to_string()));
        }
    }
    let map = generate(seed as u64, ice_and_fire_referee::League::Bronze);
    let mut st = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut reference = st.clone();
    let mut out = Out {
        events: String::new(),
        units: String::new(),
        trains: String::new(),
        plies: String::new(),
        game: String::new(),
        problems: Vec::new(),
    };
    let mut units: HashMap<u32, Unit> = HashMap::new();
    let mut tracked: Vec<u32> = Vec::new();
    let valid = st.map().valid;
    let mut last_gt = 0;
    let mut plies = 0;
    for (seat_expected, line) in &answers {
        if st.outcome().is_some() {
            break;
        }
        let s = st.to_act();
        if s != *seat_expected {
            return Err("seat mismatch".into());
        }
        let o = 1 - s;
        let gt = st.game_turn();
        last_gt = gt;
        plies += 1;
        let cmds: Vec<Command> = line.split(';').filter_map(|p| parse(p.trim())).collect();
        // Context at the start of the turn.
        let vw = view(&st, s);
        let lead = st.owned(s).count() as i32 - st.owned(o).count() as i32;
        let gold0 = st.gold(s);
        let income0 = st.income(s);
        let own_units = st.units(s);
        let en_units = st.units(o);
        let en_towers = st.towers() & st.owned(o);
        let own_tow = st.towers() & st.owned(s);
        let neutral = valid.and_not(st.owned(0) | st.owned(1));
        let enter1 = st.enterable(s, 1);
        let _l1_start = (own_units & {
            let mut b = Bits::EMPTY;
            for c in own_units.iter() {
                if st.unit_level(c) == Some(1) {
                    b.set(c);
                }
            }
            b
        })
        .count();
        let mut evs: HashMap<u32, Ev> = HashMap::new();
        let mut n_units = [0u32; 3];
        let mut n_en = [0u32; 3];
        for c in own_units.iter() {
            n_units[usize::from(st.unit_level(c).unwrap_or(1)) - 1] += 1;
        }
        for c in en_units.iter() {
            n_en[usize::from(st.unit_level(c).unwrap_or(1)) - 1] += 1;
        }
        for c in own_units.iter() {
            if st.unit_level(c) != Some(1) {
                continue;
            }
            let Some(id) = st.unit_id(c) else { continue };
            let Some(u) = units.get_mut(&id) else {
                out.problems.push(format!("untracked unit {id}"));
                continue;
            };
            u.lived += 1;
            let nb = Bits::cell(c).neighbours() & valid;
            let b1 = ball(c, 1, valid);
            let b2 = ball(c, 2, valid);
            let mut hi = 0;
            for e in (en_units & b2).iter() {
                if st.unit_level(e).unwrap_or(1) >= 2 {
                    hi += 1;
                }
            }
            let ev = Ev {
                seat: s,
                gt,
                uid: id,
                age: u.lived,
                act: 0,
                dir: 0,
                kill: 0,
                d_en: vw.d_en[c],
                d_front: vw.d_front[c],
                d_hq: st.map().distance(c, HQ[s]),
                nneu: (nb & neutral).count(),
                ncap: (nb & st.owned(o) & enter1).count(),
                own1: (own_units & b1).count() - 1,
                own2: (own_units & b2).count() - 1,
                joint: u8::from(vw.joints.test(c)),
                en_u2: (en_units & b2).count(),
                en_hi2: hi,
                en_t2: (en_towers & b2).count(),
                lead,
                gold: gold0,
                from: c,
                to: c,
            };
            let _ = own_tow;
            if ev.d_front == 0 {
                u.front_ever = 1;
            }
            evs.insert(id, ev);
        }
        if std::env::var("DUMP").ok().and_then(|v| v.parse::<u64>().ok()) == Some(gid) {
            eprintln!("== game turn {gt} seat {s} gold {} answer: {line}", st.gold(s));
            eprint!("{}", st.turn_input(s));
        }
        // Commands, one by one.
        let mut trains_this = [0u32; 3];
        let mut order = 0;
        let first_new = st.next_unit_id();
        let _ = first_new;
        for &cmd in &cmds {
            if st.outcome().is_some() {
                break;
            }
            match cmd {
                Command::Train { level, x, y } => {
                    let cell = usize::from(y) * SIZE + usize::from(x);
                    let pre = st.clone();
                    let gold_before = pre.gold(s);
                    let uid = pre.next_unit_id();
                    if st.apply(cmd) {
                        let kind = if pre.owned(o).test(cell) {
                            2
                        } else if pre.owned(s).test(cell) {
                            1
                        } else {
                            0
                        };
                        let v2 = view(&pre, s);
                        // Legal cells for this level.
                        let legal = pre.near_active(s) & pre.enterable(s, level);
                        let mut a = [0u32; 4];
                        let mut ak = [0u32; 3];
                        for c in legal.iter() {
                            a[band(v2.d_en[c])] += 1;
                            let k = if pre.owned(o).test(c) {
                                2
                            } else if pre.owned(s).test(c) {
                                1
                            } else {
                                0
                            };
                            ak[k] += 1;
                        }
                        let b2 = ball(cell, 2, valid);
                        let own2 = (pre.units(s) & b2).count();
                        order += 1;
                        let _ = writeln!(
                            out.trains,
                            "{gid},{s},{gt},{order},{uid},{level},{kind},{},{},{},{},{own2},{gold0},{gold_before},{},{lead},{},{},{},{},{},{},{}",
                            v2.d_en[cell],
                            v2.d_front[cell],
                            st.map().distance(cell, HQ[s]),
                            v2.d_neu[cell],
                            st.gold(s),
                            a[0],
                            a[1],
                            a[2],
                            a[3],
                            ak[0],
                            ak[1],
                            ak[2]
                        );
                        trains_this[usize::from(level) - 1] += 1;
                        units.insert(
                            uid,
                            Unit {
                                seat: s,
                                born: gt,
                                level,
                                kind,
                                alive: true,
                                front_ever: u8::from(v2.d_front[cell] == 0 || kind == 2),
                                ..Default::default()
                            },
                        );
                        tracked.push(uid);
                    }
                }
                Command::Move { id, .. } => {
                    let from = cell_of(&st, s, id);
                    let pre = st.clone();
                    let applied = st.apply(cmd);
                    if let (Some(ev), Some(from)) = (evs.get_mut(&id), from) {
                        if applied {
                            if let Some(to) = cell_of(&st, s, id) {
                                if to != from {
                                    ev.to = to;
                                    let was_enemy = pre.owned(o).test(to);
                                    let was_own = pre.owned(s).test(to);
                                    ev.act = if was_enemy {
                                        4
                                    } else if was_own {
                                        2
                                    } else {
                                        3
                                    };
                                    ev.kill = u8::from(was_enemy && pre.units(o).test(to));
                                    ev.dir = match vw.d_en[to].cmp(&vw.d_en[from]) {
                                        std::cmp::Ordering::Less => -1,
                                        std::cmp::Ordering::Equal => 0,
                                        std::cmp::Ordering::Greater => 1,
                                    };
                                }
                            }
                        } else if ev.act == 0 {
                            ev.act = 1;
                        }
                    }
                }
                _ => {
                    st.apply(cmd);
                }
            }
        }
        // Finish events.
        let mut ids: Vec<u32> = evs.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let ev = &evs[&id];
            let u = units.get_mut(&id).unwrap();
            match ev.act {
                0 | 1 => u.idle += 1,
                3 => u.neu += 1,
                4 => {
                    u.enemy += 1;
                    u.kills += u32::from(ev.kill);
                    u.front_ever = 1;
                }
                _ => {}
            }
            let _ = writeln!(
                out.events,
                "{gid},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                ev.seat, ev.gt, ev.uid, ev.age, ev.act, ev.dir, ev.kill, ev.d_en, ev.d_front,
                ev.d_hq, ev.nneu, ev.ncap, ev.own1, ev.own2, ev.joint, ev.en_u2, ev.en_hi2,
                ev.en_t2, ev.lead, ev.from, ev.to
            );
            let _ = ev.gold;
        }
        // Observations at the end of this turn (state E).
        // Enemy units killed during this turn.
        for &id in &tracked {
            let u = units.get_mut(&id).unwrap();
            if !u.alive {
                continue;
            }
            let c = cell_of(&st, u.seat, id);
            if u.seat == o {
                match c {
                    None => {
                        u.alive = false;
                        u.death = 1;
                        u.death_gt = gt;
                    }
                    Some(c) => u.inactive_last = u8::from(!st.active(o).test(c)),
                }
            } else if let Some(c) = c {
                u.inactive_last = u8::from(!st.active(s).test(c));
            }
        }
        let units_after_cmds_active = st.active(o);
        let _ = units_after_cmds_active;
        let _ = writeln!(
            out.plies,
            "{gid},{s},{gt},{gold0},{income0},{lead},{},{},{},{},{},{},{},{},{},{},{},{}",
            n_units[0],
            n_units[1],
            n_units[2],
            n_en[0],
            n_en[1],
            n_en[2],
            trains_this[0],
            trains_this[1],
            trains_this[2],
            st.gold(s),
            vw.d_en[HQ[s]].min(99),
            (st.mines() & st.active(s)).count()
        );
        // Reference replay with the engine's own turn.
        reference.play_turn(&cmds);
        // Our turn's end.
        if st.outcome().is_none() {
            st.end_turn();
        }
        // Start of the next turn: units of `o` that vanished died by a cut.
        for &id in &tracked {
            let u = units.get_mut(&id).unwrap();
            if !u.alive || u.seat != o {
                continue;
            }
            if st.outcome().is_some() {
                break;
            }
            if cell_of(&st, o, id).is_none() {
                u.alive = false;
                u.death_gt = if o == 1 { gt } else { gt + 1 };
                u.death = if u.inactive_last == 1 { 2 } else { 3 };
            }
        }
        // Check the replays agree.
        if st.gold(0) != reference.gold(0)
            || st.gold(1) != reference.gold(1)
            || st.owned(0) != reference.owned(0)
            || st.owned(1) != reference.owned(1)
            || st.units(0) != reference.units(0)
            || st.units(1) != reference.units(1)
        {
            out.problems.push(format!("replay differs at game turn {gt} seat {s}"));
            reference = st.clone();
        }
    }
    // Ends.
    for &id in &tracked {
        let u = &units[&id];
        if u.level != 1 {
            continue;
        }
        let _ = writeln!(
            out.units,
            "{gid},{},{id},{},{},{},{},{},{},{},{},{},{},{}",
            u.seat, u.born, u.kind, u.lived, u.neu, u.enemy, u.kills, u.idle, u.death,
            u.death_gt, u.inactive_last, u.front_ever
        );
    }
    let outcome = match st.outcome() {
        Some(Outcome::Win(w)) => format!("{w}"),
        Some(Outcome::Draw) => "d".into(),
        None => "n".into(),
    };
    let hq = u8::from(st.owned(0).test(HQ[1]) || st.owned(1).test(HQ[0]));
    let _ = writeln!(out.game, "{gid},{outcome},{last_gt},{plies},{hq},{}", answers.len());
    Ok(out)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args[1].clone();
    let threads: usize = args[2].parse().unwrap();
    let paths: Vec<String> = args[3..].to_vec();
    fs::create_dir_all(&dir).unwrap();
    let mut results: Vec<(u64, Result<Out, String>)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                let paths = &paths;
                sc.spawn(move || {
                    let mut v = Vec::new();
                    for p in paths.iter().skip(t).step_by(threads) {
                        let gid: u64 = std::path::Path::new(p)
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(0);
                        v.push((gid, process(gid, p)));
                    }
                    v
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    results.sort_by_key(|r| r.0);
    let mut files: HashMap<&str, String> = HashMap::new();
    let mut bad = String::new();
    for (gid, r) in results {
        match r {
            Ok(o) => {
                files.entry("events").or_default().push_str(&o.events);
                files.entry("units").or_default().push_str(&o.units);
                files.entry("trains").or_default().push_str(&o.trains);
                files.entry("plies").or_default().push_str(&o.plies);
                files.entry("games").or_default().push_str(&o.game);
                for p in o.problems {
                    let _ = writeln!(bad, "{gid} problem {p}");
                }
            }
            Err(e) => {
                let _ = writeln!(bad, "{gid} error {e}");
            }
        }
    }
    for (name, text) in &files {
        fs::write(format!("{dir}/{name}.csv"), text).unwrap();
    }
    fs::write(format!("{dir}/problems.txt"), bad).unwrap();
}
