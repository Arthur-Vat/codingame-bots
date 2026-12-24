# Ultimate Tic-Tac-Toe

[README.md](README.md) is the one-page overview; the details are one topic a page in [guides/](guides/). The root `CLAUDE.md` still applies.

## Folders

- `bots/`: one crate a bot; the released bot is `mcts`.
- `referee/`, `engine/`: the rules (readable; fast for bots, with the NNUE). `policy/`, `value/`: earlier learned models, used by the trainer only.
- `arena/`, `analysis/`, `studio/`: the arena, the analysis program, the studio's adapter.
- `trainer/`, `training/`: self-play, fitting, and the reports of the runs used.
- `journal/`: one entry an experiment. `research/`: sources and approaches.
- `releases/`: frozen bots. Never edit them. `.ignore` hides them from searches: name the folder or a file as the path to search them.

## Where to look

| Question | Document |
| --- | --- |
| Rules, protocol, time limits | [RULES.md](RULES.md) |
| The game as a search problem | [MODEL.md](MODEL.md) |
| Plan, current status | [ROADMAP.md](ROADMAP.md), [RELEASES.md](RELEASES.md) |
| What was tried | [journal/README.md](journal/README.md) |
| What worked and what cost more | [RETROSPECTIVE.md](RETROSPECTIVE.md) |
| Arena; training; analysis | [guides/arena.md](guides/arena.md); [guides/training.md](guides/training.md); [guides/analysis.md](guides/analysis.md) |
| Every file; every bot | [guides/files.md](guides/files.md); [guides/bots.md](guides/bots.md) |
| Speed and determinism; bots on CodinGame | [guides/speed.md](guides/speed.md); [guides/codingame.md](guides/codingame.md) |
| Running an experiment | [docs/WORKFLOW.md](../../docs/WORKFLOW.md) |

## Commands

```sh
cargo build --release -p uttt-arena -p uttt-bot-random -p uttt-bot-greedy
target/release/uttt-arena --help
scripts/sprt.sh uttt CANDIDATE.rs
cargo +1.90.0 run --release -p uttt-engine --example speed
scripts/check-determinism.sh uttt
echo '{"moves":["4 4"]}' | cargo run --release -p uttt-analysis
```

## Traps

- Compare speeds only with Rust 1.90.0 and with the baseline in [guides/speed.md](guides/speed.md). Compare a release's iterations per millisecond only at the same iteration count ("Determinism").
- `analysis/` reuses the bot's network file and the latest release's settings; a test fails when they differ.
- Weights reach a bot only through an experiment and its SPRT ([guides/training.md](guides/training.md)).
- The `timing` bot times out on purpose ([ci.sh](ci.sh)); the arena must report it lost on time, not crashed.
