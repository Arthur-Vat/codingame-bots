# The arena

Playing bots against each other on this machine, and how strength is measured.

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

With the settings of [evaluation.env](../evaluation.env):

- `scripts/sprt.sh uttt CANDIDATE.rs [BASELINE.rs]`: smoke test against random, then SPRT against the baseline (by default the newest release older than the candidate, or `greedy`).
  - **Limits:** both play at CodinGame's speed and real limit, calibrated on the machine that plays ([evaluation.env](../evaluation.env) says how; [ADR 0048](../../../docs/adr/0048-ice-and-fire-codingame-speed.md), [ADR 0049](../../../docs/adr/0049-parallel-evaluations-and-nightly-league.md) decision 8). CodinGame's speed is 296 of the `timing` bot's search iterations a millisecond (`CG_SPEED`), and it allows 12 ms beyond its 100 (`CG_EXTRA_MS`, [how it was measured](codingame.md#measuring-the-time-on-codingame)).
  - **On a session's machine** (4 CPUs), with four games at a time, it has measured 287 to 362 iterations a millisecond: a scale of about 0.8 to 1.03 and 10 to 12 ms.
  - **On a release's pull request** the SPRT plays in blocks over 8 calibrated runners (`SPRT_RUNNERS`).
  - **Local screening:** `scripts/calibrate.sh uttt` prints the scale and tolerance to give the arena. Numbers given in the environment replace `auto`, for a look at other limits, never for a result that decides.
- **League:** it runs every night (`LEAGUE_NIGHTLY=true`). A release's pull request plays none and merges on its SPRT; the nightly workflow adds the games to the branch `league-results`, and a weekly pull request brings them to `league.jsonl` and the game's [LEADERBOARD.md](../LEADERBOARD.md), which can therefore lag the branch by up to a week ([ADR 0049](../../../docs/adr/0049-parallel-evaluations-and-nightly-league.md), [workflow](../../../docs/WORKFLOW.md)).
  - `scripts/league.sh uttt vNNN...` still plays a release's league locally and prints the new result lines ([ADR 0038](../../../docs/adr/0038-incremental-league.md); its header and the `LEAGUE_` settings of [evaluation.env](../evaluation.env) give the opponents and pairs).
  - `scripts/league-check.sh uttt` checks that the results file and `LEADERBOARD.md` agree.
- `scripts/new-release.sh uttt BOT`: freezes a bot as the next release. The whole experiment flow is in [docs/WORKFLOW.md](../../../docs/WORKFLOW.md).
