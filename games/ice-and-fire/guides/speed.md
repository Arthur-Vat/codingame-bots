# Speed

The engine's speed, and how to compare a change with a base.

`cargo +1.90.0 run --release -p ice-and-fire-engine --example speed -- [SECONDS]` plays Bronze games on 64 of the referee's maps with random turns (`State::random_turn`, then `play_turn`), then times `turn_input` and `read` on positions from move 40 of those games. CodinGame compiles with Rust 1.90.0, so measure with it (`rustup toolchain install 1.90.0 --profile minimal`). CI runs it from [`ci.sh`](../ci.sh) and shows the table in the job summary; it is a report, not a check.

To compare a change with a base on one machine, `scripts/speed-compare.sh ice-and-fire [base]` times the plan bot's search (600 tries a position of `bots/plan/speed-bank.txt`) and this example at both commits in turn: time ratios with intervals (below 1 is faster), and whether the choices are the same.

Measured on 2026-10-19 with Rust 1.90.0, one thread of a shared 4-core machine (Intel(R) Xeon(R) Processor @ 2.80GHz; the figures of 2026-10-17 came from a 2.10GHz one; it varies by about 10% between runs), 2 s per row:

| Engine benchmark | Result |
| --- | --- |
| Random turns generated and played | 137,142 per second |
| Random turns generated alone (from move 40 of a game) | 274,449 per second |
| Whole random games (Bronze) | 988 per second |
| Turns per random game | 138.8 |
| `turn_input` | 202,351 per second |
| `read` (a new map every time) | 8,990 per second |
| `read` (the map of the last read) | 283,875 per second |
| `State::new` (builds the distance table) | 9,999 per second |

A turn here is one player's turn, so a game of 138.8 turns is about 69 game turns. A random turn clones the state (about 1 KB and a reference count) to choose commands on a scratch copy. `read` rebuilds the 144 × 144 distance table, about 111 microseconds, only when the map differs from the last one it read on the thread; a bot reads the same map every turn.
