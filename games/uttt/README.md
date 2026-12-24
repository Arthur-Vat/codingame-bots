# Ultimate Tic-Tac-Toe

CodinGame's [Ultimate Tic-Tac-Toe](https://www.codingame.com/multiplayer/bot-programming/tic-tac-toe) is the first game of this framework ([ADR 0005](../../docs/adr/0005-first-game-uttt.md)). The rules, protocol and time limits are in [RULES.md](RULES.md).

**Status:** Legend league on CodinGame since 2026-10-07; 59th with `uttt-v008` on 2026-10-08, the last rank recorded. **Current release:** [`uttt-v018`](releases/uttt-v018.rs) (E032: E018's "jacekmax", where the NNUE judges all the children of a node at once with incremental updates, selection weighing each child's minimax value and its average half and half since E020, exploration 0.2 since E021, accumulators updated move by move as the search walks down its tree since E022, a network fitted on `uttt-v015`'s own games and their side games since E024, and AlphaZero's selection rule (PUCT) with priors from the children's own estimates since E030, its temperature and weight tuned by E032). Strength work resumed on 2026-10-14 with the NNUE plan of [ROADMAP.md](ROADMAP.md).

## Layout

| Path | What it is |
| --- | --- |
| [RULES.md](RULES.md) | The rules in our own words, with sources |
| [MODEL.md](MODEL.md) | The game as a search problem: numbers, a formal model, what follows for bots |
| [ROADMAP.md](ROADMAP.md) | The game's stages in the new-game lifecycle ([playbook](../../docs/NEW_GAME.md)) |
| [research/](research/README.md) | Sources and approaches, set beside what the journal learned |
| [RETROSPECTIVE.md](RETROSPECTIVE.md) | What worked, what cost more, and changes proposed for the next game |
| [referee/](referee/) | Readable reference implementation of the rules, driven by the arena |
| [engine/](engine/) | Fast implementation of the rules for bots: bitboards, no allocation, random and decisive playouts, and the NNUE (`nnue`); the class and pattern policies are in [policy/](policy/) |
| [analysis/](analysis/) | `uttt-analysis`: the analysis program (see "Analysis" below): a JSON request in, JSON lines of reports out, natively or as WebAssembly for the studio ([ADR 0032](../../docs/adr/0032-analysis-engine.md)) |
| [arena/](arena/) | `uttt-arena`: plays bots against each other through the referee |
| [trainer/](trainer/) | `uttt-trainer`: self-play data, and training of the playout policy, the value network and the move models ([ADR 0016](../../docs/adr/0016-self-play-training.md), [ADR 0017](../../docs/adr/0017-value-network.md)) |
| [policy/](policy/) | `uttt-policy`: E011's class policy (`PlayoutPolicy`, 32 move classes) and E015's pattern policy (`PatternPolicy`), their methods on `Board` (the trait `PolicyMoves`) and the searches that use them (`PolicyBoard`, `PatternBoard`), for the trainer; no bot uses them any more, which keeps their code out of the bundles |
| [value/](value/) | `uttt-value`: E012's value network (its inputs and evaluation) and the searches that use it (`ValueBoard`, `MixBoard`), for the trainer; bots never use it, which keeps its code out of their bundles ([ADR 0017](../../docs/adr/0017-value-network.md)) |
| [studio/](studio/) | `uttt-studio`: the game's adapter for the studio, with no rules of its own: frames come from replaying the referee, a human's legal moves from its turn input ([ADR 0025](../../docs/adr/0025-studio.md)) |
| [bots/](bots/) | One crate per bot |
| [evaluation.env](evaluation.env) | Settings of the SPRT, the league (opponents, pairs, canary) and the arena for evaluations ([ADR 0012](../../docs/adr/0012-evaluation.md), [ADR 0038](../../docs/adr/0038-incremental-league.md)) |
| [releases/](releases/) | Frozen paste-ready file of each version |
| [journal/](journal/) | One entry per experiment, with an index |
| [training/](training/) | Reports of the training runs used, one folder per run ([ADR 0021](../../docs/adr/0021-prune-finished-branches.md)) |

## Bots

| Bot | Strategy | Purpose |
| --- | --- | --- |
| [first-valid](bots/first-valid/) | Plays the first valid action listed. CodinGame shuffles that list, so this plays randomly there. | Proved the paste-to-CodinGame path (Phase 0, 2026-10-07) |
| [random](bots/random/) | Plays a uniformly random valid action, seeded | Baseline for every rating; first bot built from shared crates |
| [greedy](bots/greedy/) | Looks one move ahead: wins the game or a small board when it can, avoids handing the opponent either, or a free choice; random among equals | Fixed baseline about 500 Elo above random: the first release's opponent, and the arena's controls in CI |
| [mcts](bots/mcts/) | Monte Carlo tree search (UCT, no playouts: since E018 the first visit to a node creates all its children and gives each the estimate of an NNUE, updated incrementally from the node's accumulators, a game-winning move scoring a win; selection uses each node's minimax value and its average, half and half since E020, plus since E030 a bias toward children the network rates highly, PUCT with priors `softmax(estimate / 0.05)` and weight 0.5 since E032) for 90 ms of 100, keeping its tree from turn to turn and proving wins and losses; plays a forced or game-winning action at once | The real bot: released as `uttt-v001`, then improved by experiments (see the journal) |
| [wood](bots/wood/) | Perfect 3×3 tic-tac-toe; among moves that never lose, the one that wins most against random play | Promotion out of Wood league, whose boss plays randomly. Expected score against random play: 99.7% moving first, 95.8% moving second. On the 9×9 board it plays randomly. |
| [rules-check](bots/rules-check/) | Plays randomly; every turn, compares CodinGame's valid actions with the engine's | Checking the engine against real CodinGame games, from Bronze league |
| [timing](bots/timing/) | Plays a random valid action that wins no small board, holds each answer back from 95 ms on turn 2, one more millisecond each turn while it times a fixed workload (`uttt-v018`'s search), and prints each turn one line with all it measured in the game | Measuring CodinGame's time limit as a bot's clock sees it and CodinGame's speed against ours, in test games only ([below](#measuring-the-time-on-codingame)) |

## Playing matches locally

```sh
cargo build --release -p uttt-arena -p uttt-bot-random -p uttt-bot-greedy
target/release/uttt-arena match \
  --bot greedy=target/release/uttt-bot-greedy \
  --bot random=target/release/uttt-bot-random \
  --pairs 100 --opening-plies 4 --out target/uttt-results.jsonl
```

Each pair plays the same seed twice with seats swapped; `--opening-plies 4` starts the pair with 4 random moves imposed by the referee. Two more commands use the same options: `sprt` plays a candidate against a baseline until the test decides, and `league` rates several bots. See `uttt-arena <command> --help`. `--records DIR` also writes each game, with every answer, as a JSON file in `DIR` for the studio to replay; `--records-sample 10` keeps about 10 games per pair of bots (each matchup of a league) plus every game lost by a fault. A record is never overwritten: use a new or empty directory.

## Evaluating a bot

With the settings of [evaluation.env](evaluation.env):

- `scripts/sprt.sh uttt CANDIDATE.rs [BASELINE.rs]`: smoke test against random, then SPRT against the baseline (by default the newest release older than the candidate, or `greedy`). Both play at CodinGame's speed and real limit, calibrated on the machine that plays ([ADR 0048](../../docs/adr/0048-ice-and-fire-codingame-speed.md), [ADR 0049](../../docs/adr/0049-parallel-evaluations-and-nightly-league.md) decision 8): the script first runs the `timing` bot's workload as many times at once as the games it plays, then sets the time scale to CodinGame's speed (`CG_SPEED`, 296 of the workload's search iterations a millisecond) over the machine's, and the tolerance to the 12 ms CodinGame allows beyond its 100 (`CG_EXTRA_MS`, [above](#measuring-the-time-on-codingame)) at that scale. On a session's machine (4 CPUs) with four games at a time, it has measured 287 to 362 iterations a millisecond: a scale of about 0.8 to 1.03 and 10 to 12 ms. On a release's pull request the SPRT plays in blocks over 8 calibrated runners (`SPRT_RUNNERS`). For a local screening, `scripts/calibrate.sh uttt` prints the scale and tolerance to give the arena. Numbers given in the environment replace `auto`, for a look at other limits, never for a result that decides.
- The league runs every night (`LEAGUE_NIGHTLY=true`, since its history was replayed at the calibrated settings in #258): a release's pull request plays none and merges on its SPRT, the nightly workflow adds the games to the branch `league-results`, and a weekly pull request brings them to `league.jsonl` and `LEADERBOARD.md` here, which can therefore lag the branch by up to a week ([ADR 0049](../../docs/adr/0049-parallel-evaluations-and-nightly-league.md), [workflow](../../docs/WORKFLOW.md)). `scripts/league.sh uttt vNNN...` still plays a release's league locally: the previous release, `greedy`, `uttt-v001` and the 5 bots nearest in rating, 800 pairs each at the SPRT's limits, and prints the new result lines ([ADR 0038](../../docs/adr/0038-incremental-league.md)). `scripts/league-check.sh uttt` checks that the results file and `LEADERBOARD.md` agree.
- `scripts/new-release.sh uttt BOT`: freezes a bot as the next release. The whole experiment flow is in [docs/WORKFLOW.md](../../docs/WORKFLOW.md).

## Training

Learned knowledge comes from self-play ([ADR 0016](../../docs/adr/0016-self-play-training.md)). The playout policy (`uttt_policy::PlayoutPolicy`) draws each move with a weight that depends on its class: which of a few features it has (wins its small board, blocks the opponent's line, gives the opponent a free choice, sends it to a board it can win, takes the centre cell).

From E015 to E017, the bot's policy was a pattern policy (`uttt_policy::PatternPolicy`, `uttt_policy::PatternBoard`): one weight for each pattern of the small board a move is played in (its 9 cells seen by the player to move), the move's cell, and one of 5 kinds of destination (a free choice, or a board where either side can or cannot win a small board at once). Symmetric patterns share a weight, which leaves 26,275 weights. A weight is a 6-bit digit, a log-weight in quarter steps from -8 to 7.75. The trainer writes the weights as text, one base64 character per weight, which `PatternPolicy::decode` reads (the releases up to `uttt-v010` hold them so); `uttt-v011` and `uttt-v012` hold them packed, the 19,707 bytes of the digits one after the other (`PatternPolicy::decode_packed`) in 9,984 characters by `cg-pack`, which is 16,291 fewer than the text. The packed weights are the same as `uttt-v010`'s, bit for bit (a test of the trainer reads them from the release). Since E018 the bot asks for no priors, so the weights left it: they are in [`training/pattern_weights.rs`](training/pattern_weights.rs), for the trainer and the Train workflow.

The value network (`uttt_value`, [ADR 0017](../../docs/adr/0017-value-network.md)) gives the side to move's expected score from 217 inputs that describe the position from its view, through 64 and 16 hidden units. `ValueBoard` searches with it: a new leaf gets its estimate instead of a playout. Its weights come from the trainer as base64 text, 8 bits each with one scale per group, which `ValueNetwork::decode` reads.

- `uttt-trainer selfplay --games N --iterations K --out FILE`: plays self-play games with the bot's search and records, for every searched position, the root's average score and how many visits each move got. `--policy games/uttt/training/class_weights.rs` searches with the class policy's playouts instead of decisive ones, `--patterns games/uttt/training/pattern_weights.rs` as `uttt-v010` did (pattern playouts, from E015 to E016, and children ordered by the same policy, from E015 to E017), and `--no-visits` leaves the visits out. `--network games/uttt/bots/mcts/src/nnue_weights.rs --exploration 0.2 --expand-all --minimax-weight 0.5 --value-temperature 0.05 --prior-weight 0.5` searches as the newest release does, its network judging the new nodes (the Train workflow's `nnue` stage plays so, and a test checks these settings against the newest file in `releases/`). `--opening-plies N` moves open each game, uniformly random and unrecorded (`--opening random`, the default) or searched, recorded and each drawn in proportion to the root's visits (`--opening sampled`), raised to `1 / T` with `--opening-temperature T` (flatter above 1); `--balance 0.9` drops a game whose first search after the opening expects above 0.9 or below 0.1 for the side to move. `--side-games N` plays N side games from each game kept: each leaves it at one of its searched positions after the opening, drawn uniformly, by a legal move other than the one played, drawn uniformly, then plays on as the game does, with new search trees, and records only the positions after that move, each with its own game's result (the Train workflow's `side_games` input); `fit-nnue` holds a game out with its side games. `--name "core 2"` starts each progress line, such as `core 2: 10,800 of 25,000 games (43%), 528,079 positions, 5,649 s`, so that the processes sharing a log can be told apart.
- `uttt-trainer fit-policy --data FILE... --weights-out weights.rs --report-out report.md`: fits the class weights to those visits, holding a quarter of the positions out to check the fit, and writes them as Rust source with a report.
- `uttt-trainer fit-patterns --data FILE... --models all --temperature T --weights-dir DIR --report-out report.md`: fits move models to the same visits, holding every 20th game out, and compares them in the report: the 32 classes, E015's patterns, and larger models for E016 (more kinds of destination, two game phases, the pattern of the board the opponent is sent to, the roles of both boards in the big board). Each model's weights are written divided by `T` (sharper below 1) to `DIR/<model>.rs` as a Rust module of packed characters (`PATTERN_PACKED`); `patterns.rs` is `training/pattern_weights.rs`. The report gives each model's size as base64 text, as packed characters, and about what an entropy coder would make of the text.
- `uttt-trainer fit-value --data FILE... --policy games/uttt/training/class_weights.rs --weights-out value_weights.rs --report-out report.md`: trains the value network (`--size 64-16` or `128-32`) on the games' results (or the root scores, `--target`), each position in a random symmetry, holding every 20th game out. The report plays pairs of games between a search with the network and one with the bot's playouts, at the bot's time budgets (900 ms on the first move, then 90 ms), for the network alone and half network, half playout: the gate of [ADR 0019](../../docs/adr/0019-value-network-gate-at-time.md). It also compares the network's predictions with averages of playouts on held-out positions.
- `uttt-trainer fit-nnue --data FILE... --width 256 --weights-out nnue_weights.rs --report-out report.md`: trains the NNUE of `uttt_engine::nnue` (`--width 128`, `256` or `512`) on the games' results (or the root scores, `--target`), each position in a random symmetry, holding every 20th game out as `fit-value` does. A game whose moves are those of a game read before, from any file, is dropped first and counted in the report: with the network, self-play is deterministic after its sampled opening, so games that open alike are copies. It writes the network quantized and packed as a Rust module (`NNUE_WEIGHTS`, for `cg_pack::unpack`) and a report whose first table compares, on the held-out positions, the average result, the float network and the quantized one (measured by the engine's own arithmetic), and the network of `--compare-network FILE` (width 256, such as the bot's, which the Train workflow passes). On an even sample of the held-out positions it then gives, for the quantized networks, the error and the share of moves played that the network would choose (the child it scores best) by ply, the calibration (average prediction against average result by tenth of the prediction), and the first layer's units that never rise above 0 (dead) or never fall below full scale. The report ends with the fitted positions by ply: how far the root scores are from even, the shares beyond 0.3 or 0.7 and beyond 0.1 or 0.9, the first player's results and how many distinct positions there are at plies 4, 8 and 12. Its threads live as long as the training: each sums the gradient of its part of a batch, then the batch's gradient and Adam's step over its share of the parameters, so the result depends on the number of threads (`--threads`, one per core by default) and not on their timing. The Train workflow builds the trainer for the runner's own processor (`-C target-cpu=native`).
- The [Train workflow](../../.github/workflows/train.yml), started by hand from the Actions tab, runs these on GitHub: self-play in up to 20 parallel jobs, then the fit of the chosen stage (`policy`, `value`, `patterns` or `nnue`), whose results it commits to a new branch `claude/train/<run id>`. Weights reach a bot only through an experiment and its SPRT. Reports of the runs used are kept in [training/runs/](training/runs/), after which the Prune branches workflow deletes the run's branch ([ADR 0021](../../docs/adr/0021-prune-finished-branches.md)).

On one core, a game at 10,000 iterations per move takes about a quarter of a second with decisive playouts (0.37 s with the bot's playouts, measured on a slower processor) and gives about 42 positions.

## Analysis

`uttt-analysis` ([analysis/](analysis/)) is the game's analysis program ([ADR 0032](../../docs/adr/0032-analysis-engine.md)): it searches a position with the current engine and the settings of the latest release (exploration 0.2, all the children of a node judged at once by the NNUE, minimax values and averages in selection, PUCT with priors from the children's estimates; the bot's own network weights file is reused, and a test fails when the settings or the network differ from the newest file in `releases/`), counts draws, and streams, as JSON lines, the best moves with their visits, win, draw and loss chances and expected lines. Since `uttt-v011` a leaf gets the network's expected score, which is never exactly a draw, so the draw chances count only the games the search plays to their end: in the middle game they are 0 and the win and loss chances share the draws. The protocol is in [studio/README.md](../../studio/README.md), "The analysis program". Try it:

```sh
echo '{"moves":["4 4"]}' | cargo run --release -p uttt-analysis
```

It counts iterations, not time, so the same request gives the same lines. Speed, measured on 2026-10-13 with `uttt-v010`'s settings (playouts; the network's search answers the default request below in about 1.6 s instead of 2.3) from the start position on one thread of the shared machine (it varies by about 10% between runs): about 360,000 iterations per second natively from the start (500,000 iterations in 1.4 s). For the default request (1,000,000 iterations, a report every 20,000) on a mid-game position (`["4 4","4 3","3 1","1 5"]`), the whole answer takes about 2.3 s natively (2,068,686 nodes, 76 MB resident). The tree stops at its limit of 8,000,000 nodes, which that position reaches after 3,886,000 iterations in about 9.7 s natively, at a peak of 284 MB resident (a node then took 36 bytes, 40 since E018; the limit stays under 2^23 nodes so that the nodes' vector never doubles to 2^24, which would now take 671 MB and a copy peak of about 1 GB). With `uttt-v012`'s settings (E018, measured on 2026-10-14 on Claude's session), every iteration creates all the children of a node, so the tree grows far faster: the default request on that mid-game position takes about 3.5 s and ends with 7,877,979 nodes, just under the limit, at a peak of 309 MB resident; from the start, 500,000 iterations take 2.0 s and 4,185,151 nodes (165 MB). In the browser, about 200,000 to 260,000 per second as WebAssembly under Node (V8) through the studio's own WASI layer, so roughly 1.4 to 1.8 times slower. `scripts/build-studio-wasm.sh` builds it as `analysis.wasm` for the browser engine. The test that compares the settings with the newest release checks the constants it knows (exploration, expanding all children, the minimax weight, PUCT's temperature and weight, no priors, the network) only: it does not catch a setting that a later release adds, so whoever makes a release must check that the analysis program still searches as the bot does.

## Engine speed

`cargo +1.90.0 run --release -p uttt-engine --example speed` runs random playouts from the start position for a few seconds, then decisive playouts (a move that wins the game when there is one, as the search plays them), then 100 ms MCTS searches from there, then the cost of an NNUE of width 256 (updates, evaluations, accumulators from scratch), then where the time of the MCTS bot's search goes. Moves per playout are averaged over 10,000 games played one move at a time. CI runs it on every pull request and push to `main` with Rust 1.90.0 and shows the table in the job summary of the "Game: bots (uttt)" job (from `ci.sh`); it is a report, not a check. Measure with Rust 1.90.0, CodinGame's compiler (`rustup toolchain install 1.90.0`): a newer compiler runs the same code at another speed ([E026](journal/E026-fused-children.md)).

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
| NNUE search: the MCTS bot's network and settings, 20 searches of up to 20,000 iterations | about 488,000 iterations per second (443,354 to 500,115) |
| NNUE search: per iteration | 9.4 moves walking down, 0.85 nodes expanded, 6.4 children, 6.2 judged by the network |
| NNUE search: share of the time, updating the accumulators with each move walking down, and the rules | 14.4% to 18.2% |
| NNUE search: share of the time, copying the accumulators for each child | 0.7% to 2.8% |
| NNUE search: share of the time, playing each child's move: its rows, and the rules | 10.0% to 11.3% |
| NNUE search: share of the time, evaluating each child | 45.5% to 47.9% |
| NNUE search: share of the time, the rest: tree, moves, rules | 21.7% to 27.2% |

The three NNUE rows use a random network of width 256, built in the example (`uttt_engine::nnue`). The "NNUE search" rows search positions of three games of the bot's search against itself (every eighth position from the fourth ply), with the bot's own network, exploration and minimax weight, 20,000 iterations each, about one turn's worth (searches that prove their position stop earlier; the rates count the iterations run). The positions depend on the bot's network, so these rows change with each new network. A part's share is measured by doing it 4 more times for nothing, in a copy of `NnueBoard::child_scores` that must find exactly what `NnueBoard` finds: the search builds the same tree, so the time it takes more, divided by 4, is that part's. Repeats find their data in the cache, so these shares lean low, and the rest takes what they miss (E022 below).

One run with Rust 1.97.0 on the same machine and commit, for comparison: random playouts 1,121,786 per second, decisive 1,295,768, MCTS iterations 851,134, NNUE updates 17,086,212, evaluations 5,707,676, accumulators from scratch 1,362,397, NNUE search 454,362 iterations per second, with 29.6% of its time updating the accumulators on the walk and 40.1% evaluating children.

Earlier baselines were most likely measured with a newer compiler than 1.90.0 (sessions did not install 1.90.0 until 2026-10-16), so they compare with each other but not with the rows above. On 2026-10-08, on one thread of an Intel Xeon at 2.8 GHz, after E006: about 1,190,000 random and 1,234,000 decisive playouts and 755,000 MCTS iterations per second. On 2026-10-14 and 15, in Claude's session: NNUE 256 updates about 12,100,000, evaluations 5,400,000 and accumulators from scratch 907,000 per second; the NNUE search of `uttt-v015` about 381,000 iterations per second (19 searches; per iteration 8.4 moves walking down, 0.99 nodes expanded, 7.8 children, 7.3 judged by the network), with these shares: the walk's updates 19.8% to 22.2%, copies 3.2% to 4.2%, each child's move 19.1% to 19.6%, evaluations 35.7% to 39.2%, the rest 18.3% to 18.4%. Before E022, the search built a node's accumulators from scratch when it expanded it: about 305,000 iterations per second, with accumulators from scratch 20.9% to 24.8%, copies 2.8% to 5.1%, each child's move 11.4% to 15.5%, evaluations 30.0% to 37.3%, the rest 20.6% to 34.9%. E022 removed the accumulators from scratch and the same searches took 22% to 27% less time, after paying for the walk's updates: the probe had underestimated the share of the accumulators from scratch.

Before E006 (after E005): about 925,000 random and 976,000 decisive playouts, and 620,000 MCTS iterations per second. After E004: about 985,000 random playouts and 578,000 MCTS iterations per second. Before E004: 441,681 playouts and about 350,000 MCTS iterations per second.

`cargo run --release -p uttt-value --example value_speed -- [SECONDS]` measures what a value network would cost the search, with untrained networks of several sizes against `uttt-v008`'s playouts: estimates per second, and iterations of 90 ms searches at several stages of the game. Its last row is `uttt-value`'s own network. Results and their use are in [ADR 0017](../../docs/adr/0017-value-network.md).

## Determinism

With a fixed seed and a fixed number of iterations (`CG_SEED`, `CG_FIXED_ITERS`), every release replays identically ([ADR 0025](../../docs/adr/0025-studio.md)). `scripts/check-determinism.sh uttt [ITERS] [RELEASE.rs...]` proves it: it compiles each release as CodinGame does, plays it against itself twice (2 pairs of games, seed 7, 500 iterations by default) with the arena's `--records`, and fails if the two runs differ in the lines answered, the winner or the way a game ended. It also prints the release's iteration rate: the iterations divided by the median time of its answers, leaving out each seat's first. CI runs it on the release a pull request adds.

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

## Checking the rules on CodinGame

The parity tests prove the engine and the referee agree with each other, not that both agree with CodinGame. To check that, once in Bronze league or above:

1. Paste the bundled `rules-check` bot into the IDE and click **Play my code** a few times.
2. In the console, every turn prints a line ending with `N turns checked, M with differences`. Any difference is printed on a line starting with `rules-check: DIFFERENCE`, with the actions only one side listed.
3. When the bot's own move ends the game, it prints the result the engine expects, to compare with CodinGame's.

## Measuring the time on CodinGame

A bot times a turn from the moment the turn's first line arrives; CodinGame times it from when it sends the input. The `timing` bot measures how long CodinGame lets a bot think by its own clock, CodinGame's overhead between turns, and CodinGame's speed against ours, as A Code of Ice and Fire's does ([ADR 0048](../../docs/adr/0048-ice-and-fire-codingame-speed.md), [ADR 0049](../../docs/adr/0049-parallel-evaluations-and-nightly-league.md) decision 8). It plays test games against itself (opponent `me`) through CodinGame's API ([ADR 0047](../../docs/adr/0047-codingame-api.md)), or in the IDE; it loses its games on purpose, so it is never submitted. Each side's last line in a test game's log holds that side's whole game.

From turn 2 the bot holds each answer until 95 ms after the turn's first line, then one more millisecond each turn (100 ms on turn 7, 134 ms on a side's 41st and last possible answer). Its actions win no small board while another action remains, so most games against itself last 60 plies or more. While it holds, it runs units of a fixed workload: a new search of `uttt-v018`'s (its network, copied into the bot, and its settings) of 2,000 iterations from one middle-game position written in the bot; on the first turn it runs them for 500 ms. Each turn, before its hold, it prints one line:

```text
timing v1 first | turn:target/read/gap/policy/answer/speed | 1:-/0.01/-/0.01/500.12/331.5 2:95/0.01/503.2/0.01/95.00/340.2 ... 7:100/0.01/97.9/0.01/-/-
```

For each turn, by the bot's clock in ms: the target it holds to, when the rest of its input had been read, the gap from its previous answer to this turn's first line, the time to choose its action, when its answer left (`-` for the turn in progress) and the workload's speed in search iterations a millisecond. Reading a game:

- **The limit.** The last turn of the side CodinGame cut off has a target and no answer: the limit by the bot's clock lies between that target and the answer of the turn before. If the game ends before a cut, raise `RAMP_START_MS` for the next game.
- **The overhead.** Against itself, a side's gap is the other side's hold plus what CodinGame spends between the two: the referee and the input and output.
- **The speed.** The workload's iterations a millisecond, against ours with the same file: `CG_WORKLOAD_MS=1000 target/release/uttt-bot-timing` prints 10 stretches.

In our arena at time scale 1 the bot is cut off on turn 7, when its hold first passes 100 ms. On a session's machine (4 CPUs, Rust 1.90.0, 2026-11-05) its workload ran about 300 to 390 iterations a millisecond, one copy at a time; the machine was as unsteady on Ice and Fire's workload. A line is about 50 characters, then about 30 a turn.

## Putting a bot on CodinGame

Each release has a GitHub release with its paste-ready file attached; the same file is in `releases/`. For any other bot:

1. Bundle it into one file: `scripts/bundle-bots.sh` writes `target/cg/uttt-<bot>.rs` for every bot. CI also publishes these files as the `paste-ready-bots-uttt` artifact of each run. The steps of CI that only this game needs (the arena games, the evaluation controls, the engine speed) are in [`ci.sh`](ci.sh) ([ADR 0029](../../docs/adr/0029-ci-scoped-by-area-and-game.md)).
2. In the CodinGame IDE for this game, select **Rust**, replace the editor content with the file, then click **Play my code** or **Submit**.
