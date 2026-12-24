---
id: E177
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: Each turn's search starts cold, though in game turns 5 to 15 the position changes little from one turn to the next and last turn's search already found which actions pay and, in its lean deep step, a plan for this very turn. Starting warm from that work lets the 50 ms go further where E117 found the search short of good starts rather than of time, and beats ice-and-fire-v044.
short: "Starting each search of game turns 5 to 15 from last turn's gains and next-turn plan beats `ice-and-fire-v044`"
change: In game turns 5 to 15 (`WARM_TURNS`), `WARM_HINTS` starts the climbs from the gains the actions had in last turn's search (`WARM_POSITIVE`: only those above 0), and `WARM_PLAN` starts the first climb with the plan the lean deep step's leaf search found for this turn after the played plan, under the reply whose position is the nearest to this turn's, its commands that no longer apply dropped.
release: none
sprt: not run
elo: pending
pairs: pending
full_time: pending
screening: "level in screening (wpwh +13.0 then −3.0 on fresh maps over 1,600 pairs, wall +0.9; wh +0.9, whp −2.6, wp −3.0)"
decision: dropped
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

## Screening

[Run 50403526235](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50403526235), 800 pairs per variant, 2 shards, no faults on either side.

| Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|
| wh | +0.9 [−12.0, +13.8] |
| whp | −2.6 [−16.0, +10.8] |
| wp | −3.0 [−16.4, +10.3] |
| wpwh | +13.0 [−0.3, +26.5] |

Only wpwh, both switches on, is above zero, and its interval touches zero; each switch alone is level. Among four variants one this high can come by chance, so wpwh is screened again on fresh maps (below), beside `wall`: the same switches from game turn 5 to the end of the game.

## Confirmation

[Run 50408265042](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50408265042), 1,600 pairs per variant over 4 shards, the run's own maps (new ones), no faults on either side.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E177 | wpwh | −3.0 [−12.7, +6.6] |
| E177 | wall | +0.9 [−8.7, +10.5] |

The first screening's +13.0 did not hold: on fresh maps wpwh is level, and so is the same warm start from game turn 5 to the end. Last turn's plan, carried over as hints or as a start, does not make the search stronger. Dropped.
