# A Code of Ice and Fire

Start with [README.md](README.md). The root `CLAUDE.md` still applies.

## Folders

- `bots/`: one crate a bot. Releases since v002 come from `plan` ([code map](bots/plan/README.md)); the others are league bots, ladder references and probes of CodinGame.
- `referee/`, `engine/`: the rules (readable; fast for bots). `tactics/`, `policy/`, `opening/`, `early/`: code the bots share. `ladder/`: the reference ladder.
- `arena/`, `review/`, `studio/`: the arena, the analysis tool, the studio's adapter.
- `journal/`: one entry an experiment. `research/`, `reviews/`, `capabilities/`, `openings/`: studies and their data. `calibration/`: the frozen speed workload.
- `releases/`, `readable/`, `probes/`: frozen bots. Never edit them.

`.ignore` hides the frozen copies and bulky data from searches. To search them on purpose, name the folder or file as the path, or run `rg --no-ignore-dot` (its comments say more).

## Where to look

| Question | Document |
| --- | --- |
| Rules, maps | [RULES.md](RULES.md), [MAP_GENERATOR.md](MAP_GENERATOR.md) |
| The game as a search problem | [MODEL.md](MODEL.md) |
| Plan, current status | [ROADMAP.md](ROADMAP.md), [README.md](README.md) |
| What was tried | [journal/README.md](journal/README.md) |
| What strong bots do | [research/README.md](research/README.md) |
| Arena, review tool, analysis modes | [README.md](README.md), "Arena" and "Game reviews" |
| CodinGame's game logs | [docs/GAME_ANALYSIS.md](../../docs/GAME_ANALYSIS.md) |
| Running an experiment | [docs/WORKFLOW.md](../../docs/WORKFLOW.md) |

## Commands

```sh
cargo build --release -p ice-and-fire-arena -p ice-and-fire-bot-random -p ice-and-fire-bot-bronze
target/release/ice-and-fire-arena --help
cargo run --release -p ice-and-fire-review -- games --out BATCH DIR/*.json
cargo +1.90.0 run --release -p ice-and-fire-bot-plan --features analysis -- \
  speed --positions games/ice-and-fire/bots/plan/speed-bank.txt
scripts/sprt.sh ice-and-fire CANDIDATE.rs
```

## Traps

- The workspace's tests do not build the plan bot's `--features analysis` tests (`analysis::`, `types::`); [ci.sh](ci.sh) and `scripts/check.sh` run them.
- The speed calibration uses a frozen file, not today's sources ([ADR 0070](../../docs/adr/0070-ice-and-fire-frozen-calibration-workload.md)). The evaluations play at CodinGame's speed: [README.md](README.md), "Evaluation at CodinGame's speed".
- The play of `ladder/` does not change once merged, and the reference bots also use `tactics/`: add a new function or module there, do not change what one does ([tactics/src/lib.rs](tactics/src/lib.rs)).
- Many switches in `bots/plan` are off, kept from experiments. Read a constant's comment before you rely on the code behind it.
