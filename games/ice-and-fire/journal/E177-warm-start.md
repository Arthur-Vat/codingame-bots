---
id: E177
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: Each turn's search starts cold, though in game turns 5 to 15 the position changes little from one turn to the next and last turn's search already found which actions pay and, in its lean deep step, a plan for this very turn. Starting warm from that work lets the 50 ms go further where E117 found the search short of good starts rather than of time, and beats ice-and-fire-v044.
change: In game turns 5 to 15 (`WARM_TURNS`), `WARM_HINTS` starts the climbs from the gains the actions had in last turn's search (`WARM_POSITIVE`: only those above 0), and `WARM_PLAN` starts the first climb with the plan the lean deep step's leaf search found for this turn after the played plan, under the reply whose position is the nearest to this turn's, its commands that no longer apply dropped.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) for work on game turns 5 to 15 at several levels, among them reusing last turn's work. E117 found that the search mostly stops for want of first actions to start from (at the climb cap or out of forced starts), not for want of time.

In one local pair (seed 7) with both switches on, the leaf plan was there in every warm turn but the first, and its commands still applied in most of them (for example 5 of 5, 6 of 6, 5 of 12); the gains carried over numbered 41 to 212.

## Variants

All against v044, 800 pairs each over 2 shards, the run's own maps; game turns 5 to 15.

| Variant | `WARM_HINTS` | `WARM_POSITIVE` | `WARM_PLAN` |
|---|---|---|---|
| wh | yes | no | no |
| whp | yes | yes | no |
| wp | no | no | yes |
| wpwh | yes | yes | yes |
