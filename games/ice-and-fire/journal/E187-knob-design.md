---
id: E187
date: 2026-12-19
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: A designed experiment on 15 of the search's limits and the evaluation's constants, all moved at once, measures each one's effect on game results, and the constants moved along the measured effects beat `ice-and-fire-v044`.
change: Each run of the design sets 15 constants of the plan bot to a low or a high level around v044's.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

The companion of E186 (the evaluation's weights by the same method), for the constants that
are not weights: the search's caps and time shares, the lean deep step's size (E119, E120),
the near ties (E152), the cuts offered, the credit for removed units (E145), and three of the
evaluation's constants. Most were set by one-at-a-time screenings years of releases ago, at
other speeds of the search (E157 made it about 30% faster), and the search is limited by its
caps in many turns (E117).

## Design

| Factor | Constant | Low | v044 | High |
|---|---|---|---|---|
| 1 | `MAX_CLIMBS` | 24 | 32 | 44 |
| 2 | `REPLY_EVALS` | 220 | 300 | 400 |
| 3 | `MEMORY_CAP` | 6 | 8 | 11 |
| 4 | `REPLY_CUTS` | 2 | 3 | 4 |
| 5 | `CLIMB_SHARE` | 0.65 | 0.75 | 0.85 |
| 6 | `MIN_THINK_US` | 700 | 1,000 | 1,400 |
| 7 | `LEAN_DEPTH` candidates | 2 | 2 | 3 |
| 8 | `LEAN_DEPTH` replies | 1 | 2 | 3 |
| 9 | `NEAR_TIE` width | 8 | 15 | 25 |
| 10 | `MACRO_CUTS` | 3 | 4 | 6 |
| 11 | `CUT_LENGTH` | 4 | 5 | 6 |
| 12 | `PREY_SHARE` | 15 | 25 | 35 |
| 13 | `L3_FRONT` | 12 | 20 | 28 |
| 14 | `LEVEL2_DISCOUNT` | 8 | 15 | 22 |
| 15 | `UPKEEP_TURNS` of a level 2 | 2 | 3 | 4 |

32 runs: columns 1 to 15 of the 16 × 16 Sylvester Hadamard matrix, then the same 16 runs with
every sign reversed, so that each main effect is clear of the two-factor interactions
(resolution IV). Two controls at v044. Each run plays 400 pairs against `ice-and-fire-v044`
on one runner, on the same maps (seed 187). The analysis is E186's.
