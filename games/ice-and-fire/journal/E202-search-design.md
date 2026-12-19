---
id: E202
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v046
hypothesis: Around `ice-and-fire-v046`, whose turns are bound by the time and whose evaluation gained the cut and kill threats, some of the search's limits, the turn's time split and the threat constants have better values, and a screening design over 15 of them at once finds which way each should move, more precisely than E201's one-at-a-time screenings.
change: None in the bot by itself; 32 design runs, each a commit of the branch with the 15 constants at their low or high level, from v046's values.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

E200 and E201 screened single changes around `ice-and-fire-v046` and found
none clear of the noise (about ±10 Elo over 1,200 pairs), with several small
leads (a memory of 10 replies +9.8, the replies' cuts 2 cells longer +6.9).
E187 and E190 found, from designs of 15 constants in 32 runs, steps that
one-at-a-time screenings had missed, and v045 shipped them.

## Design

From v046's values, on the branch `claude/ice-and-fire-e200-time`:

| Factor | Constant | Low | v046 | High |
|---|---|---|---|---|
| 1 | `CUT_THREAT_QUARTERS` | 3 | 4 | 5 |
| 2 | `KILL_THREAT_PCT` | 15 | 25 | 35 |
| 3 | `MAX_CLIMBS` | 48 | 56 | 64 |
| 4 | `ROOT_CUTS` | (6, 6) | (7, 8) | (8, 12) |
| 5 | `REPLY_CUTS` | 2 | 3 | 4 |
| 6 | `MEMORY_CAP` | 6 | 8 | 10 |
| 7 | `REPLY_CUT_EXTRA` | 0 | 0 | 2 |
| 8 | `THREAT_QUARTERS` | 5 | 6 | 7 |
| 9 | `LEVEL2_DISCOUNT` | 10 | 15 | 20 |
| 10 | `CLIMB_SHARE` | 0.7 | 0.75 | 0.8 |
| 11 | `NEAR_TIE` (its margin) | 10 | 15 | 20 |
| 12 | `PREY_SHARE` | 15 | 25 | 35 |
| 13 | `REPLY_EVALS` | 200 | 300 | 400 |
| 14 | `SOFT_SHARE` | 0.65 | 0.7 | 0.75 |
| 15 | `CUT_THREAT_IDLE_PCT` | 0 | 0 | 25 |

32 runs: E190's matrix (columns 1 to 15 of the 16 × 16 Sylvester Hadamard
matrix, then the same 16 runs with every sign reversed, so that each main
effect is clear of the two-factor interactions). Two controls at v046's
values. Each run plays 400 pairs against `ice-and-fire-v046` on one runner,
on the same maps (seed 202).
