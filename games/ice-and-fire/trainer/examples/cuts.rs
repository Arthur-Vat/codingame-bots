//! Scratch (E226). cuts FILE.bin OUT: for each record, 4 boards of 18 bytes: the cells of the side to act whose loss would cut off at least 2 others, at least 6, then the other side's
fn board(b: &[u8]) -> [bool; 144] {
    std::array::from_fn(|c| b[c / 8] >> (c % 8) & 1 != 0)
}
/// For each cell of `land`, how many others are cut off from `root` without it.
fn losses(land: &[bool; 144], root: usize) -> [u8; 144] {
    let mut out = [0u8; 144];
    if !land[root] {
        return out;
    }
    let (mut order, mut low, mut size) = ([0u16; 144], [0u16; 144], [1u8; 144]);
    let mut stack: Vec<(usize, usize, usize)> = vec![(root, 144, 0)];
    let mut n = 1;
    order[root] = 1;
    low[root] = 1;
    while let Some(top) = stack.last_mut() {
        let (c, parent, k) = *top;
        if k == 4 {
            stack.pop();
            if parent < 144 {
                low[parent] = low[parent].min(low[c]);
                size[parent] += size[c];
                if low[c] >= order[parent] {
                    out[parent] += size[c];
                }
            }
            continue;
        }
        top.2 += 1;
        let (y, x) = (c / 12, c % 12);
        let next = match k {
            0 if y > 0 => c - 12,
            1 if y < 11 => c + 12,
            2 if x > 0 => c - 1,
            3 if x < 11 => c + 1,
            _ => continue,
        };
        if !land[next] || next == parent {
            continue;
        }
        if order[next] > 0 {
            low[c] = low[c].min(order[next]);
        } else {
            n += 1;
            order[next] = n;
            low[next] = n;
            stack.push((next, c, 0));
        }
    }
    out[root] = 0;
    out
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bytes = std::fs::read(&args[0]).unwrap();
    let records = bytes.len() / 206;
    let mut out = vec![0u8; records * 72];
    let threads = 4;
    let size = records.div_ceil(threads);
    std::thread::scope(|scope| {
        for (from, to) in bytes.chunks(size * 206).zip(out.chunks_mut(size * 72)) {
            scope.spawn(move || {
                for (r, o) in from.chunks(206).zip(to.chunks_mut(72)) {
                    let at = |k: usize| board(&r[18 * k..18 * k + 18]);
                    let (ox, oy, active) = (at(2), at(3), at(4));
                    for (side, (own, root)) in [(ox, 0), (oy, 143)].into_iter().enumerate() {
                        let land = std::array::from_fn(|c| own[c] && active[c]);
                        for (c, loss) in losses(&land, root).into_iter().enumerate() {
                            for (level, least) in [2, 6].into_iter().enumerate() {
                                if loss >= least {
                                    o[18 * (2 * side + level) + c / 8] |= 1 << (c % 8);
                                }
                            }
                        }
                    }
                }
            });
        }
    });
    std::fs::write(&args[1], out).unwrap();
}
