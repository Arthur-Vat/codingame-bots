# Ultimate Tic-Tac-Toe

Start with [README.md](README.md). The root `CLAUDE.md` still applies.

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
| Plan, current status | [ROADMAP.md](ROADMAP.md), [README.md](README.md) |
| What was tried | [journal/README.md](journal/README.md) |
| What worked and what cost more | [RETROSPECTIVE.md](RETROSPECTIVE.md) |
| Arena, training, analysis | [README.md](README.md) |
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

- Compare speeds only with Rust 1.90.0 and with the baseline in [README.md](README.md), "Engine speed". Compare a release's iterations per millisecond only at the same iteration count ("Determinism").
- `analysis/` reuses the bot's network file and the latest release's settings; a test fails when they differ.
- Weights reach a bot only through an experiment and its SPRT ([README.md](README.md), "Training").
- The `timing` bot times out on purpose ([ci.sh](ci.sh)); the arena must report it lost on time, not crashed.
