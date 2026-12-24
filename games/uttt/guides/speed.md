# Speed and determinism

The engine's speed, how to compare a change with a base, and the check that releases replay identically.

## Engine speed

`cargo +1.90.0 run --release -p uttt-engine --example speed` times random and decisive playouts, the MCTS search, an NNUE of width 256 and the parts of the bot's search (the header of [speed.rs](../engine/examples/speed.rs) says what each is). Moves per playout are averaged over 10,000 games played one move at a time.

- **CI** runs it on every pull request and push to `main` with Rust 1.90.0 and shows the table in the job summary of the "Game: bots (uttt)" job (from `ci.sh`); it is a report, not a check.
- **Measure with Rust 1.90.0,** CodinGame's compiler (`rustup toolchain install 1.90.0`): a newer compiler runs the same code at another speed ([E026](../journal/E026-fused-children.md)).

To compare a change with a base on one machine, `scripts/speed-compare.sh uttt [base]` runs the example at both commits in turn and reports each rate's time ratio with its interval (below 1 is faster).

Baseline, measured on 2026-10-16 with Rust 1.90.0 on main at 85c10c4 (the search and network of `uttt-v016`), three runs on one thread of an Intel Xeon at 2.1 GHz in Claude's session (shared: runs vary by 10% to 15%, and one run of the random playouts by 18%):

| Engine benchmark | Result |
| --- | --- |
| Random playouts from the start | about 1,280,000 per second (1,062,347 to 1,296,439 over three runs) |
| Moves per playout | 58.9 |
| Moves per second | about 75,000,000 |
| Decisive playouts from the start | about 1,290,000 per second (1,230,574 to 1,310,291), 54.2 moves each |
| MCTS iterations from the start, 100 ms searches | about 793,000 per second (784,068 to 868,881) |
| NNUE 256: incremental updates (one move) | about 24,800,000 per second (23,302,562 to 27,379,919) |
| NNUE 256: evaluations | about 4,860,000 per second (4,837,051 to 5,408,160) |
| NNUE 256: accumulators from scratch | about 1,250,000 per second (1,242,307 to 1,253,664) |
| NNUE search: the MCTS bot's network, exploration and minimax weight, without its PUCT selection ([E030](../journal/E030-puct.md)), 20 searches of up to 20,000 iterations | about 488,000 iterations per second (443,354 to 500,115) |
| NNUE search: per iteration | 9.4 moves walking down, 0.85 nodes expanded, 6.4 children, 6.2 judged by the network |
| NNUE search: share of the time, updating the accumulators with each move walking down, and the rules | 14.4% to 18.2% |
| NNUE search: share of the time, copying the accumulators for each child | 0.7% to 2.8% |
| NNUE search: share of the time, playing each child's move: its rows, and the rules | 10.0% to 11.3% |
| NNUE search: share of the time, evaluating each child | 45.5% to 47.9% |
| NNUE search: share of the time, the rest: tree, moves, rules | 21.7% to 27.2% |

The three NNUE rows use a random network of width 256, built in the example (`uttt_engine::nnue`).

- **"NNUE search" rows:** they search positions of three games of the bot's search against itself (every eighth position from the fourth ply), with the bot's own network, exploration and minimax weight, 20,000 iterations each, about one turn's worth (searches that prove their position stop earlier; the rates count the iterations run). The positions depend on the bot's network, so these rows change with each new network.
- **A part's share** is measured by doing it 4 more times for nothing, in a copy of `NnueBoard::child_scores` that must find exactly what `NnueBoard` finds: the search builds the same tree, so the time it takes more, divided by 4, is that part's. Repeats find their data in the cache, so these shares lean low, and the rest takes what they miss (E022 below).

One run with Rust 1.97.0 on the same machine and commit, for comparison: random playouts 1,121,786 per second, decisive 1,295,768, MCTS iterations 851,134, NNUE updates 17,086,212, evaluations 5,707,676, accumulators from scratch 1,362,397, NNUE search 454,362 iterations per second, with 29.6% of its time updating the accumulators on the walk and 40.1% evaluating children.

Earlier baselines were most likely measured with a newer compiler than 1.90.0 (sessions did not install 1.90.0 until 2026-10-16), so they compare with each other but not with the rows above.

- **2026-10-08,** on one thread of an Intel Xeon at 2.8 GHz, after E006: about 1,190,000 random and 1,234,000 decisive playouts and 755,000 MCTS iterations per second.
- **2026-10-14 and 15,** in Claude's session: NNUE 256 updates about 12,100,000, evaluations 5,400,000 and accumulators from scratch 907,000 per second; the NNUE search of `uttt-v015` about 381,000 iterations per second (19 searches; per iteration 8.4 moves walking down, 0.99 nodes expanded, 7.8 children, 7.3 judged by the network), with these shares: the walk's updates 19.8% to 22.2%, copies 3.2% to 4.2%, each child's move 19.1% to 19.6%, evaluations 35.7% to 39.2%, the rest 18.3% to 18.4%.
- **Before E022,** the search built a node's accumulators from scratch when it expanded it: about 305,000 iterations per second, with accumulators from scratch 20.9% to 24.8%, copies 2.8% to 5.1%, each child's move 11.4% to 15.5%, evaluations 30.0% to 37.3%, the rest 20.6% to 34.9%. E022 removed the accumulators from scratch and the same searches took 22% to 27% less time, after paying for the walk's updates: the probe had underestimated the share of the accumulators from scratch.

Before E006 (after E005): about 925,000 random and 976,000 decisive playouts, and 620,000 MCTS iterations per second. After E004: about 985,000 random playouts and 578,000 MCTS iterations per second. Before E004: 441,681 playouts and about 350,000 MCTS iterations per second.

`cargo run --release -p uttt-value --example value_speed -- [SECONDS]` measures what a value network would cost the search, with untrained networks of several sizes against `uttt-v008`'s playouts: estimates per second, and iterations of 90 ms searches at several stages of the game. Its last row is `uttt-value`'s own network. Results and their use are in [ADR 0017](../../../docs/adr/0017-value-network.md).

## Determinism

With a fixed seed and a fixed number of iterations (`CG_SEED`, `CG_FIXED_ITERS`), every release replays identically ([ADR 0025](../../../docs/adr/0025-studio.md)). `scripts/check-determinism.sh uttt [ITERS] [RELEASE.rs...]` proves it: it compiles each release as CodinGame does, plays it against itself twice (2 pairs of games, seed 7, 500 iterations by default) with the arena's `--records`, and fails if the two runs differ in the lines answered, the winner or the way a game ended. It also prints the release's iteration rate: the iterations divided by the median time of its answers, leaving out each seat's first. CI runs it on the release a pull request adds.

Measured on 2026-10-10 on the development machine (all ten releases identical; 500 iterations per answer, 4 games per run). Rates depend on the machine, and the studio measures them on the owner's computer. They also depend on the iteration count, because each answer has a fixed cost that weighs more at small counts (`uttt-v010` measured 574 per millisecond at 200 iterations, 789 at 500, 918 at 2,000 and 830 at 10,000): compare rates only at the same count, and take them as rough below a few thousand iterations:

| Release | Iterations per millisecond | Median answer |
| --- | --- | --- |
| `uttt-v001` | 696 | 0.72 ms |
| `uttt-v002` | 631 | 0.79 ms |
| `uttt-v003` | 662 | 0.75 ms |
| `uttt-v004` | 1,198 | 0.42 ms |
| `uttt-v005` | 1,233 | 0.41 ms |
| `uttt-v006` | 1,557 | 0.32 ms |
| `uttt-v007` | 1,409 | 0.35 ms |
| `uttt-v008` | 890 | 0.56 ms |
| `uttt-v009` | 960 | 0.52 ms |
| `uttt-v010` | 789 | 0.63 ms |
