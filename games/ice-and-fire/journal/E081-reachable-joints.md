---
id: E081
date: 2026-11-21
pull_request: "#384"
parent: ice-and-fire-v031
hypothesis: A shape term that counts only the joints the enemy can reach soon (or weighs them down with their distance from it) stops the search from training units behind its own lines at the start of the middle game, keeps that gold for the front, and beats ice-and-fire-v031 (candidate ice-and-fire-v032).
short: "A shape term that counts only the joints the enemy can reach soon, or weighs them by their distance from it, stops the trainings behind our lines at game turn 7 and beats `ice-and-fire-v031` (candidate `ice-and-fire-v032`)"
change: The shape term's joints are counted only within `SHAPE_NEAR` steps of the enemy's active land (`eval::SHAPE_REACH = 1`), or weighted down from `SHAPE_NEAR` to nothing at `SHAPE_FAR` steps (`SHAPE_REACH = 2`); 0, every joint, in v031.
release: ice-and-fire-v032
sprt: accepted
elo: +51.4 [+26.8, +76.5]
pairs: 320
full_time: +51.4 [+26.8, +76.5]
screening: none
decision: promoted
cg_rank: Legend, 2nd of 91 (2nd of 935 overall), score 31.22, ranking ended by 2026-11-25: submitted through the API on the owner's approval, without test games (submission 41775684)
---

## Why

The owner saw trainings in the back line on E080's boards (2026-11-21)
and asked for a diagnosis and solutions. With the bot's analysis mode
`explain` (each training of the search's plan against the same plan
without it, term by term of the evaluation) on the 800 positions of game
turns 7 and 8 of 200 games of v031 against itself (the local look of E080, on its branch):
266 of the 764 trainings (35%) are 6 or more steps from the enemy's land,
(0, 1) as red 160 times, (10, 11) and (11, 9) as blue 84 times; each gains
+31.8, of which the shape term (E010: twice the side's joints plus the
most cells one capture cuts off) gives +39.2 and the rest of the
evaluation −7.4; 258 of the 266 would not pay without it. Our land joins
the HQ through one cell, which then "cuts off" everything; a unit beside
the HQ closes a loop. v031 plays `TRAIN 1 0 1` at game turn 7 in 80 of 100
games as red.

E012 (2026-10-23, on v005) tried a shape term counting only the cuts the
enemy can reach, rather than the joints, and was weaker in local
screening; the bot, the opening and the evaluation have changed much
since, and here the joints and the cut-off cells are both kept, only
weighted by the enemy's distance.

The owner chose (form, 2026-11-21) to build two fixes, "Reachable joints
only" and "Distance-weighted joints", and to judge them offline first,
then on GitHub.

## Change

In `games/ice-and-fire/bots/plan/src/eval.rs`, all off in v031:

- `SHAPE_REACH`: 0, every joint (v031); 1, only the joints at most
  `SHAPE_NEAR` steps (over valid cells) from the enemy's active land; 2,
  each joint weighted fully up to `SHAPE_NEAR` steps, then linearly less to
  nothing at `SHAPE_FAR` (`eval::joint_weight`, in quarters). A joint's
  weight applies to its count and to the cells it cuts off
  (`eval::weakness_weighted`); the cache of the weakness then also keys on
  the enemy's active land.
- The analysis mode `explain` (`bots/plan/src/analysis/explain.rs`,
  its `terms`), made for E080's diagnosis.

## Offline

The analysis mode `explain` with each variant's search (1,000 tries) on the
same 800 positions of game turns 7 and 8; trainings of the plans by their
steps from the enemy's active land:

| Variant | Switches | Trainings | 6+ steps | 3 to 5 steps | 1 or 2 steps | Shape gain of the 6+ ones |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| v031 | `SHAPE_REACH = 0` | 764 | 266 | 27 | 471 | +39.2 |
| k3 | 1, near 3 | 671 | 12 | 78 | 581 | 0.0 |
| k4 | 1, near 4 | 711 | 14 | 77 | 620 | 0.0 |
| k6 | 1, near 6 | 686 | 24 | 56 | 606 | +5.7 |
| w26 | 2, near 2, far 6 | 688 | 14 | 60 | 614 | 0.0 |
| w38 | 2, near 3, far 8 | 690 | 14 | 57 | 619 | −0.3 |

Every variant removes about 95% of the trainings behind our lines and
trains more near the enemy instead.

## Local full games

100 pairs a variant against v031 (`ice-and-fire-arena match`, seed
2026112106, time scale 1, tolerance 20 ms, 4 games at once):

| Variant | Elo over v031 [95%] | Answers after the first, median / 99% / 99.9% (v031 in the same games) | Timeouts |
| --- | --- | --- | ---: |
| v031 (control) | +6.9 [−14.6, +28.5] | 32.5 / 44.1 / 48.5 ms (31.3 / 44.2 / 48.3) | 0 |
| k3 | +63.2 [+19.1, +109.5] | 35.3 / 44.3 / 47.2 ms (27.4 / 43.9 / 45.8) | 0 |
| k4 | +59.6 [+15.9, +105.3] | 35.6 / 44.7 / 46.8 ms (28.9 / 44.4 / 46.9) | 1 |
| k6 | +34.9 [−6.7, +77.4] | 36.8 / 44.2 / 46.9 ms (30.5 / 44.1 / 47.0) | 0 |
| w26 | +45.4 [+8.3, +83.6] | 35.9 / 44.5 / 48.2 ms (29.0 / 44.3 / 45.8) | 0 |
| w38 | +34.9 [−10.9, +81.9] | 37.4 / 44.4 / 46.3 ms (31.2 / 44.0 / 47.1) | 0 |

The variants' median answer is a few milliseconds longer (the distances
from the enemy's land, one breadth-first search an evaluated side when the
cache misses), within the turn's 45 ms.

## Screening

The owner approved (form, 2026-11-21) one GitHub run of full games, 8
variants, 800 pairs each against v031 over 2 calibrated runners, seed
2026112107 (run 44889254786; a first run, 44888882551, failed to bundle: the analysis-only `eval::terms` broke the bundler's rule, fixed by moving it into the analysis module). `k` variants count a joint only within that
many steps of the enemy's active land (`SHAPE_REACH = 1`); `w` variants
weight it fully up to the first number of steps, then less to nothing at
the second (`SHAPE_REACH = 2`).

| Variant | Rule | Elo over v031 [95%] | Faults (variant / v031) |
| --- | --- | --- | ---: |
| k2 | ≤ 2 steps | +74.5 [+58.5, +90.8] | 1 / 0 |
| k3 | ≤ 3 steps | +75.4 [+59.2, +92.0] | 0 / 0 |
| k4 | ≤ 4 steps | +80.9 [+64.7, +97.5] | 0 / 0 |
| k5 | ≤ 5 steps | +57.9 [+41.8, +74.1] | 0 / 0 |
| k6 | ≤ 6 steps | +28.3 [+12.7, +44.0] | 0 / 0 |
| w26 | full ≤ 2, none from 6 | +80.9 [+65.1, +97.0] | 0 / 0 |
| w36 | full ≤ 3, none from 6 | +59.2 [+43.3, +75.4] | 0 / 0 |
| w38 | full ≤ 3, none from 8 | +53.0 [+36.8, +69.4] | 0 / 0 |

Every variant beats v031; the nearest cuts (2 to 4 steps) and the steep
weighting (full to 2 steps, none from 6) lead at +75 to +81, and the
further a joint may be from the enemy and still count, the less the gain
(k5 +57.9, k6 +28.3; w36 +59.2, w38 +53.0). The leaders, w26 and k4, and
k3 go on a second seed.

### Second seed

The leaders again, seed 2026112108 (run 44890220155), 800 pairs each:

| Variant | Elo over v031 [95%] | Faults (variant / v031) | Mean of the two seeds |
| --- | --- | ---: | ---: |
| k3 | +67.7 [+51.1, +84.6] | 0 / 0 | +71.6 |
| w26 | +53.0 [+37.2, +68.9] | 0 / 0 | +67.0 |
| k4 | +52.5 [+37.1, +68.2] | 0 / 0 | +66.7 |

k3, the steadiest over both seeds, is the candidate: `SHAPE_REACH = 1`,
`SHAPE_NEAR = 3`, frozen as `ice-and-fire-v032` (67,369 characters). The
screening chose the best of 11 readings, which overstates the winner; the
SPRT judges it.

## SPRT

The SPRT on #384 (run 44892149727), against v031 at CodinGame's speed and
real limit over 8 calibrated runners:

```
ice-and-fire-v032 vs ice-and-fire-v031: 640 games, 320 complete pairs
  ice-and-fire-v032: 367 wins, 0 draws, 273 losses (score 57.3%)
  Elo of ice-and-fire-v032 over ice-and-fire-v031: +51.4 [+26.8, +76.5] (95%, from pairs)
  pairs by ice-and-fire-v032's points (0, 1/2, 1, 3/2, 2): [45, 0, 183, 0, 92]
  ice-and-fire-v032 faults: 2 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v031 faults: 1 timeouts, 0 crashes, 0 invalid answers
  slowest answer: ice-and-fire-v032 643.3 ms, ice-and-fire-v031 644.2 ms
Checked 4 rounds of 8 blocks (32 blocks counted, 48 left out)
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 3.00 (bounds -2.94, 2.94) after 320 pairs
Verdict: ACCEPTED: ice-and-fire-v032 is stronger than ice-and-fire-v031
```

Accepted at +51.4, below the screening's +71.6 for k3 (the best of 11
readings), as usual.

## On CodinGame

Submitted through the API on the owner's approval (form, 2026-11-21),
without test games: submission 41775684 (file SHA-256
759ae4e6b622263bcd7a9c93afeacbf1d5e04fa84dd2b7b1812e1fa50acbc725),
replacing v031 (5th of 90 in Legend). Its ranking ended 2nd of 91 in
Legend (score 31.22, behind zasmu's 37.81), 2nd of 935 overall: our best
rank so far.
