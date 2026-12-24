---
id: E212
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: A step along E210's main effects (the weights of cells, income and gold up, `KILL_THREAT_PCT` up), with one reply climb, beats `ice-and-fire-v045` by more than v046 does, alone and with E211's leads.
short: "A step along E210's effects (more weight on cells, income and gold, a larger kill threat), with one reply climb, beats `ice-and-fire-v045` by more than v046"
change: "With `REPLY_CLIMBS` 1: full (gold 94, income 127, cells 143, `KILL_THREAT_PCT` 35), half (88, 118, 133, 30), full6 (full with units 73, wall 101), each alone and with `KILLABLE_MOVER_PCT` 50 and `REPLY_MACRO_CUTS` (7, 8) (ko); kt35 alone; c the base."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "Every step below its control (+33.8): full +28.1, half +23.9, kt35 +28.9 (1,600 pairs each)"
decision: dropped
cg_rank: none
---
## Why

E210's design, against v045, found four main effects beyond two standard
errors: more weight on cells (+10.3 over the design's ±15%), on income
(+9.6) and on gold (+7.7), and a kill threat of 35% rather than 15% (+9.8).
The factors interact, so the step is screened: the full step of the design
(+15% and 35%), half of it, and the full step with the next two effects
(units −15%, wall +15%); each alone and with E211's leads.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045`, on the
same maps (seed 212), 1,600 pairs each.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50570357896 | c | v046a's settings (`REPLY_CLIMBS` 1) | 1,600 | +33.8 [+24.0, +43.6] |
| | full | gold 94, income 127, cells 143, `KILL_THREAT_PCT` 35 | 1,600 | +28.1 [+18.0, +38.2] |
| | half | 88, 118, 133, 30 | 1,600 | +23.9 [+13.6, +34.3] |
| | full6 | full, units 73, wall 101 | 1,600 | +18.9 [+8.4, +29.5] |
| | fullko | full, `KILLABLE_MOVER_PCT` 50, `REPLY_MACRO_CUTS` (7, 8) | 1,600 | +32.0 [+21.9, +42.2] |
| | halfko | half, the same | 1,600 | +24.1 [+14.2, +34.2] |
| | full6ko | full6, the same | 1,600 | +15.2 [+4.8, +25.6] |
| | kt35 | `KILL_THREAT_PCT` 35 alone | 1,600 | +28.9 [+18.9, +39.1] |

`full` timed out once in its 3,200 games; no other faults. Every step lies
below its control: the design's main effects, measured with 15 factors
moved at once, do not hold when only a few move (their interactions, which
the design's spread showed, undo them). Dropped.
