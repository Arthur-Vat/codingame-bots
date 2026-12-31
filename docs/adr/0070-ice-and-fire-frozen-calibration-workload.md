# 0070. A Code of Ice and Fire: a frozen calibration workload, measured on CodinGame

- Status: accepted (owner, 2026-12-17); the file of decision 1 and the speed of decision 2 replaced by [0083](0083-ice-and-fire-calibrated-on-the-bots-own-search.md)
- Date: 2026-12-17
- Completes: [0048](0048-ice-and-fire-codingame-speed.md), decision 1 (the calibration's workload and CG_SPEED)
- Scope: ice-and-fire

## Context

[ADR 0048](0048-ice-and-fire-codingame-speed.md) plays every strength evaluation of A Code of Ice and Fire at CodinGame's speed. Each machine runs the `timing` bot's workload, and the time scale is CodinGame's speed on that workload (`CG_SPEED`, 11 units a millisecond, measured on 2026-10-31) over the machine's.

The calibration bundled the workload from the sources of the day. The workload calls the engine and the policy (`greedy_turn`, `chain_to`, `cuts`, `State::apply`), so every speed-up of theirs made it faster while `CG_SPEED` stayed the same. Each machine then looked faster than it was, and the bots got less time than CodinGame gives.

Measured on one machine, one copy at a time, in units a millisecond:

| Sources | Workload |
|---|---|
| when `CG_SPEED` was set in `evaluation.env` (7618533c3, 2026-11-13) | 22 to 24 |
| `ice-and-fire-v033` | 21 to 26 |
| `ice-and-fire-v037`, after E100 and E124 | 52 to 56 |
| main at `ice-and-fire-v042` | 48 to 54 |
| E157's branch (`ice-and-fire-v043`) | 172 to 201 |

The consequences:
- **Since late November,** evaluations played at about a third to two fifths of CodinGame's time, depending on the machine.
- **On E157's branch** (#490, candidate `ice-and-fire-v043`), about a tenth. Its two SPRTs passed the strength bound and were rejected for timeouts: 48 of v043's and 50 of v042's in 2,080 games, then 35 and 40 in 2,880.
- **The "fast runners"** that [ADR 0064](0064-ice-and-fire-tolerance-floor.md) answered on 2026-11-29 (24 to 51 units a millisecond, after E100) were most likely this.
- **Relative results stand,** since both bots of a game had the same scale. Results that depend on the time itself, such as E156's strength by time (screening run 49286652520), were measured at that fraction.

The owner first chose fewer games at a time on fast runners. Shown that the runners were not faster, he chose (2026-12-17, "Yes") to freeze the workload and measure it on CodinGame, then to rerun v043's SPRT.

## Decision

1. **Every calibration compiles one frozen file.** That file is the `timing` bot's minified bundle as main built it on 2026-12-17 (6aa75bcf9), at `games/ice-and-fire/calibration/ice-and-fire-timing.rs`, named by `CALIBRATION_FILE` in the game's `evaluation.env`. It never changes. Engine and policy changes no longer move the calibration. When a game's `evaluation.env` leaves `CALIBRATION_FILE` empty or out, the bot is bundled from the sources, as before (`scripts/lib/evaluation.sh`). The environment can name another file, but cannot clear it.
2. **`CG_SPEED` is that file's speed on CodinGame: 35 units a millisecond.** It comes from three self-play test games through the API on 2026-12-17 (946521107, 946521193 and 946521215). They ran 30.4 to 37.6 units a millisecond, with a median of 34.6 over 129 later turns and 36.2 over the first turns. Answers held to 63 ms were accepted and 64 ms timed out, so `CG_EXTRA_MS` stays 13.
3. **A new workload is a new file.** It comes with its own `CG_SPEED` from new games on CodinGame, cited in its pull request, and a new record.

## Consequences

- **Real CodinGame time.** Evaluations play at CodinGame's time again. On a runner like those of v043's SPRTs, the scale is about 1 rather than 0.07 to 0.13: games last several times longer, and SPRTs with them. This machine (4 copies at once) went from a scale of about 0.2 to 0.52.
- **The tolerance floor.** [ADR 0064](0064-ice-and-fire-tolerance-floor.md)'s floor of 6 ms stays. At scales near 1 the scaled 13 ms is above it.
- **Other games.** Ultimate Tic-Tac-Toe calibrates the same way, from its own `timing` bot bundled from its sources, and keeps doing so. Freezing its workload would need its own games on CodinGame and its own record.
- **Past results.** Results played before this record keep their settings: each report names its scale.
