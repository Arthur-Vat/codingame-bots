---
id: E212
date: 2026-12-20
pull_request: "#NN"
parent: ice-and-fire-v046
hypothesis: A step along E210's main effects (the weights of cells, income and gold up, `KILL_THREAT_PCT` up), with one reply climb, beats `ice-and-fire-v045` by more than v046 does, alone and with E211's leads.
change: "With `REPLY_CLIMBS` 1: full (gold 94, income 127, cells 143, `KILL_THREAT_PCT` 35), half (88, 118, 133, 30), full6 (full with units 73, wall 101), each alone and with `KILLABLE_MOVER_PCT` 50 and `REPLY_MACRO_CUTS` (7, 8) (ko); kt35 alone; c the base."
release: none
sprt: none
elo: none
pairs: none
full_time: none
decision: pending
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
