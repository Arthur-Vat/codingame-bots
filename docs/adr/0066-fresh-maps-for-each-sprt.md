# 0066. Each SPRT on maps of its own, screenings on others

- Status: accepted (owner, 2026-12-02)
- Date: 2026-12-02
- Completes: [0049](0049-parallel-evaluations-and-nightly-league.md), decisions 1 and 2
- Scope: framework

## Context

Every SPRT and every screening dispatched without a seed played with the game's `SEED` in `evaluation.env` (1 in both games). ADR 0049's shards derive their seeds from it and their shard number. So every SPRT played the same games' seeds, in the same order, and so did every screening on the default seed. Since an SPRT counts only complete rounds, its verdict always rested on the first pairs of each runner's stream.

E130's candidate, A Code of Ice and Fire's opening with tie-breaks kept by the half-turn, read +3.7, +6.6, +16.1 and +12.7 Elo in four screenings against `ice-and-fire-v037`. Its SPRT on pull request #435 then rejected it at −2.4 [−12.1, +7.3] after 2,320 pairs, on 2026-12-02. The study of that gap ([E130](../../games/ice-and-fire/journal/E130-hq-spot.md), "The gap between the screenings and the SPRT") found:
- The SPRT counted 29 rounds, the first 290 pairs of each runner. The runners had played 4,620 pairs, which read +11.4 [+4.5, +18.4].
- The opening's effect depended on the map. On the same map, its pair results in two runs correlated 0.31 to 0.41, against 0.00 for two bots that play alike.
- The screenings on the default seed had played the same maps as each other and as the SPRT's first runners. Two of the three also read low on the maps the SPRT counted.
- Pooled over the 8,870 distinct maps of the five runs, the opening read +10.5 [+6.0, +15.0].

A screening and the SPRT that follows it were therefore not independent tests. A change whose effect depends on the map was judged on the same maps every time, and variants were chosen on the maps of the test that judged them.

The owner chose (2026-12-02, "Fresh-map SPRTs, then retest") to give each SPRT maps of its own, a seed from the candidate's name, and screenings a default seed other than the SPRT's.

## Decision

1. **An SPRT's seed comes from its candidate's name.** The SPRT and its smoke test take their seed from the candidate release's name (`<game>-vNNN`), by a fixed hash, in place of the game's `SEED`. ADR 0049's shards derive theirs from it as before. A test run again for the same candidate replays the same games; another candidate plays other maps. The SPRT's report states the seed.
2. **A screening without a seed plays maps of its own run.** A screening dispatched with an empty seed takes one from the workflow run's identifier, so that its variants share their maps and two runs share none. A seed given at dispatch is used as before. The report states the seed, as it already does.
3. **The game's `SEED` stays for everything else.** A screening planned outside a workflow run with no seed, and every evaluation whose seed this record does not set, keep reading it. `SPRT_SEED` in the environment replaces the candidate's seed, so that a test can be played again on chosen maps.

## Consequences

- An SPRT no longer replays a screening's maps unless the screening was dispatched with that seed, so a screening's choice and the SPRT's verdict rest on separate samples of maps.
- Different candidates' SPRTs no longer share their maps. A small difference between two releases' results may come from their maps.
- The seed of a past SPRT or screening is read from its report, not from `evaluation.env`.
- The SPRT workflows, `scripts/sprt-blocks.sh`, `scripts/sprt.sh` and `scripts/screen.sh` change, with their tests, and so do `docs/WORKFLOW.md`, the games' `evaluation.env` comments and the skill `run-experiment` where they name the seed.
