# The arena

Playing bots against each other on this machine, and how strength is measured at CodinGame's speed.

```sh
cargo build --release -p ice-and-fire-arena -p ice-and-fire-bot-random -p ice-and-fire-bot-bronze
target/release/ice-and-fire-arena --help
target/release/ice-and-fire-arena match \
  --bot random=target/release/ice-and-fire-bot-random \
  --bot bronze=target/release/ice-and-fire-bot-bronze --pairs 100
```

- The arena plays Bronze games on the map of the pair's seed ([ADR 0039](../../../docs/adr/0039-ice-and-fire-maps-and-studio.md)). A pair plays one seed twice, seats swapped. The referee ignores `--opening-plies`: the maps vary the games.
- `sprt` and `league` take the same options. `scripts/sprt.sh ice-and-fire CANDIDATE.rs` uses [evaluation.env](../evaluation.env): [CodinGame's speed and limit](#evaluation-at-codingames-speed). A release's pull request shares the SPRT's pairs between 4 runners ([ADR 0074](../../../docs/adr/0074-the-sprt-shares-its-pairs-between-runners.md), [ADR 0079](../../../docs/adr/0079-ice-and-fire-sprt-on-four-machines.md)).
- `ci.sh` plays the arena's games at its exact limits, 50 ms a turn and 1,000 ms for the first, but for each bundled bot against `random`: there a bot may answer 13 ms later (`CG_EXTRA_MS`), as CodinGame lets it.
- **Openings:** keep games with `--records DIR`, then `cargo run --release -p ice-and-fire-arena --example opening -- DIR` measures each bot at contact and at the middle game. The [example](../arena/examples/opening.rs)'s header gives the measures; `OPENING_CSV=FILE` writes them per game; `--maps N` prints facts of the maps of seeds 1 to N.
- **Early-game judge:** `target/release/ice-and-fire-arena-early` takes the same commands, stops each game at game turn 12 and gives it to the side with the higher zasmu-likeness (an earlier result stands). A game takes about a tenth of the time ([study](../research/codingame/2026-11-19-zasmu-likeness.md)). It judges the early game only: a candidate it favours still goes through the SPRT on full games.

## Evaluation at CodinGame's speed

Every strength evaluation (smoke test, SPRT, league, local screening) plays at CodinGame's speed and real limit, calibrated on each machine ([ADR 0048](../../../docs/adr/0048-ice-and-fire-codingame-speed.md)). `scripts/sprt.sh`, `scripts/league.sh` and `scripts/league-replay.sh` first run a frozen workload (`CG_WORKLOAD_MS` set; no game) in as many copies as the games they will play, and take the median.

- The workload is the frozen file [`calibration/ice-and-fire-search.rs`](../calibration/ice-and-fire-search.rs): `ice-and-fire-v056` searching eight fixed positions, a unit being a try ([ADR 0083](../../../docs/adr/0083-ice-and-fire-calibrated-on-the-bots-own-search.md)). Not a bundle of today's sources, whose speed-ups would make each machine look faster ([ADR 0070](../../../docs/adr/0070-ice-and-fire-frozen-calibration-workload.md)). Before 2026-12-31 it was a workload of the engine and the first policy.
- Time scale = `CG_SPEED` over the machine's speed. `CG_SPEED` is SPEED tries a millisecond, measured on CodinGame on 2026-12-31 (35 and 11 before, on other workloads).
- Tolerance = `CG_EXTRA_MS` (the 13 ms CodinGame allows beyond its 50) times the scale, rounded, at least `CG_MIN_TOLERANCE_MS`, 6 ms, which absorbs a fast runner's stalls ([ADR 0064](../../../docs/adr/0064-ice-and-fire-tolerance-floor.md)).
- Each report and league line gives them (`time_scale`, `time_tolerance_ms`, `speed`). With four games at a time, GitHub's runners measured about 0.82 and 11 ms in October 2026, and 0.22 to 0.46 on 2026-11-29. Those later figures came from a workload the engine's speed-ups had made faster, so bots had less time than CodinGame gives (ADR 0070). Those of late December gave the bot more time than CodinGame does, some 1.2 to 1.5 times (ADR 0083).
- For a local screening, `scripts/calibrate.sh ice-and-fire [JOBS]` prints the `--time-scale` and `--time-tolerance-ms` to pass to the arena, for JOBS games at a time (default: the number of CPUs).
