# Studying games

The review tool and the plan bot's analysis modes: on games of the arena, on banks of positions, and on CodinGame games.

## Reviews of games

```sh
target/release/ice-and-fire-arena match --bot A=... --bot B=... --pairs 10 --records DIR
cargo run --release -p ice-and-fire-review -- games --out BATCH [--text TEXT] DIR/*.json
cargo run --release -p ice-and-fire-review -- summary BATCH
```

- `games` writes per record the file a reviewer reads (`NAME.md`: rules in short, every ply with board, metrics and commands, the meaning of each metric and of the board's characters), `NAME.csv` and `NAME.summary.json`. It refuses to write over a record. `--text` puts the large game files elsewhere.
- Phases: the early game until a side can pay a chain of trainings to an enemy cell; the endgame once a side has twice the other's active cells (so its `cells` go with the winner partly by construction) or can pay a chain to the enemy HQ with its gold and one turn of income. Decisive moments and their thresholds: [trace.rs](../review/src/trace.rs).
- `summary` also reads the reviewers' notes, `NAME.review.md` (the last fenced `json` block: a list of `{"ply", "side", "verdict", "note"}`).

### Metrics reports

A large batch measured by code and read by one model ([ADR 0044](../../../docs/adr/0044-metrics-reports.md)). It answers from which turn each metric tells the winner, over all games and by slice.

```sh
target/release/ice-and-fire-arena match --bot A=... --bot B=... --pairs 500 --records DIR
cargo run --release -p ice-and-fire-review -- games --out GAMES --text TEXT DIR/*.json
cargo run --release -p ice-and-fire-review -- report GAMES --curves curves.json > report.md
```

### Towers, threats, position bank, search speed and screening

`cargo run --release -p ice-and-fire-review -- MODE --help` lists a mode's options. Each mode's source file in [review/src/](../review/src/) starts with its definitions.

**On arena records** (`--jobs N` replays N at a time). Below, `review` stands for `cargo run --release -p ice-and-fire-review --`.

| Question | Command |
| --- | --- |
| What happened to each tower, and were HQ threats and cuts carried out? ([first study](../research/towers-and-threats.md)) | `review towers [--csv DIR] DIR/*.json > towers.md` |
| A bank of middle-game positions (`--all-plies`: every ply) | `review bank --out bank.txt --count 5000 --seed 22022 DIR/*.json` |
| Per bot of a match: score by seat, what it built and kept, faults and think times | `review screening DIR/*.json > screening.md` |
| The early-game measures, as CSV | `review early DIR/*.json > early.csv` |
| Does zasmu-likeness at turn 12 predict the winner? | `review early-check DIR/*.json` |

In `screening`, a turn that starts with no gold counts as all kept, and the 99% think time can differ slightly from the arena's figure.

**The plan bot's analysis modes** read a bank. Bots never carry this code. All modes and options: [analysis.rs](../bots/plan/src/analysis.rs).

```sh
cargo +1.90.0 run --release -p ice-and-fire-bot-plan --features analysis -- \
  bank --positions bank.txt --tries 400 [--out bank.tsv] > bank.md
cargo +1.90.0 run --release -p ice-and-fire-bot-plan --features analysis -- \
  speed --positions games/ice-and-fire/bots/plan/speed-bank.txt [--tries 600] [--reps 3] \
  [--answers answers.txt] [--expect answers.txt]
cargo +1.90.0 run --release -p ice-and-fire-bot-plan --features analysis -- \
  judge --positions bank-with-played.txt [--tries 600] > judgements.tsv
cargo +1.90.0 run --release -p ice-and-fire-bot-plan --features analysis -- \
  types --positions bank-with-played.txt > units.jsonl
cargo +1.90.0 run --release -p ice-and-fire-bot-plan --features analysis -- \
  types-table --json table.json --out games/ice-and-fire/bots/plan/src/types/table.rs
```

- `bank` times the hand-made evaluation (not the learned one the bot plays with) and reports how the search's plan changes without some of its terms.
- `speed` times the search alone. The answers do not depend on the machine. To check a change meant only to make the search faster, run the base with `--answers`, then the change with `--expect` (exit status 1 if any answer differs).
- The default of 600 tries is near the 635 plans v011 scored in the median middle-game turn of 40 self-play games at CodinGame's limits (2026-10-30).
- **Speed baseline.** [`speed-bank.txt`](../bots/plan/speed-bank.txt) holds 200 middle-game positions (`bank --count 200 --seed 9101`) of 100 v011 self-play games at CodinGame's limits (`match --pairs 50 --seed 9100`, 2026-10-30). On it, v011's search took 2,598 ms (12.4 ms a position in the median, 41.4 of our tries a millisecond, 10.1 climbs a position) on an Intel Xeon at 2.8 GHz with Rust 1.90.0; two runs differed by 0.3%. Compare times on one machine only.

**On CodinGame games.** `DATA` is a data directory of `scripts/codingame.sh` (for example `data/ice-and-fire`) and `NAME` our nickname; see [docs/GAME_ANALYSIS.md](../../../docs/GAME_ANALYSIS.md). A game that disagrees with our engine is left out.

- `codingame` converts JSON logs into records and reports where our engine disagrees with CodinGame: `review codingame --out RECORDS [--kind ranking] [--strict] LOGS/*.json > check.md`. On 222 ranking games (2026-11-06) all agreed (8,144 plies; 35,475 commands carried out, 786 refused).
- The others are run as `review MODE --data DATA --me NAME OPTIONS` (`codingame-test-day` takes no `--me`).

| Mode | Question | Main options |
| --- | --- | --- |
| `codingame-report` | Who do we meet, and where are we weak? Tables, charts, `signals.md` | `--out DIR`, `[--release R] [--our-seat 0\|1] [--top 10 \| --players A,B]` |
| `codingame-moments` | What decided each loss? | `[--examples 3] [--out DIR]` |
| `codingame-judge` | What would our search play where a top player moved? | `--judge BIN --out DIR` or `--bank FILE`, `[--tries 600] [--limit PLIES]` |
| `codingame-surprise` | Where was our search overconfident? ([study](../research/codingame/2026-11-14-overconfidence.md)) | `--judge BIN --out DIR`, `[--release R] [--limit PLIES]` |
| `codingame-style` | Style of each player: opening, front, economy, strike ([study](../research/codingame/2026-11-18-zasmu-strategy.md)) | `[--players A,B] [--top 6] > style.md` |
| `codingame-opening` | What did each unit turn and training take early? ([study](../research/codingame/2026-11-14-opening-study.md)) | `[--release R] [--turns 12] > opening.md` |
| `codingame-units` | What did each unit do in a turn (E066)? | `> units.csv` |
| `codingame-roles` | Objectives, frontline units, idle units ([results](../research/codingame/2026-11-20-roles-step1.md)) | `[--turns 15] [--min-value 3] > roles.md` |
| `codingame-middle` | How are the middle chokes taken? ([study](../research/codingame/2026-11-19-middle-chokes.md)) | `--players A,B [--releases R,S] [--turns 12]` |
| `codingame-early` | The early game's territory measures ([study](../research/codingame/2026-11-19-early-game.md)) | `[--turns 15] > early.csv` |
| `codingame-incursions` | Units next to enemy land that cannot be killed or cut off this turn | `[--names A,B] [--turns 40]` |
| `codingame-approach` | How far is our opening from better ones on the same map? | `[--release R] --out DIR` |
| `codingame-test-day` | Candidate against release on a test day ([ADR 0067](../../../docs/adr/0067-zasmu-test-days.md)) | `--batch NAME [--turn 14] > test-day.md` |
| `codingame-capability-suite` | Draws [capability tests](../capabilities/README.md) | `[--reference zasmu] [--per 100] [--per-game 2] [--seed S] > suite.tsv` |
| `codingame-capabilities` | What share does each bot pass? | `--suite games/ice-and-fire/capabilities/suite-v1.tsv --bot NAME=BIN > capabilities.md` |
| `early-fit` | Fits the zasmu-likeness score ([study](../research/codingame/2026-11-19-zasmu-likeness.md)) | `[--turn 12] [--reference zasmu] [--weights FILE]` |
| `early-suite` | Writes an [opening suite](../openings/README.md) | `--players A,B > suite.tsv` |

Three modes read no data directory: `early-openings` plays a bot from a suite's starts ([usage](../openings/README.md#running-it)). `opening-proxy --opening NAME --child COMMAND` (an arena bot with another opening) and `opening-study --dir DIR` (its report) study openings in self-play.

`--judge BIN` is the plan bot built with `--features analysis`. Reports made with these modes are under [research/codingame/](../research/codingame/). The latest CodinGame profile there is on [2,177 games](../research/codingame/2026-11-11-v014-against-the-top-10.md) (1,950 test games against the top 10, of which v014 won 403, and 227 ranking games). It corrects the [first one](../research/codingame/2026-11-06-v014-against-the-top-10.md), which mixed the seats.

The second player starts with one more cell, and test games always make us the first player: compare within a seat (`--our-seat`).
