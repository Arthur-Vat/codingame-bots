---
id: E134
date: 2026-12-03
pull_request: none yet
parent: ice-and-fire-v038
hypothesis: E116's fit gained a quarter of the way from v034's weights; fitted again on the outcomes of v038's games against itself, the evaluation's weights still point the same way (land, income and the standing threat up; gold, units, towers and the wall down), and part of the way from v038's weights beats ice-and-fire-v037 by more than E133 alone.
change: The 17 weights of `WEIGHTS` (`bots/plan/src/eval.rs`) moved 15%, 25% or 50% of the way from v038's to a joint logistic fit on 158,584 positions of 4,741 games of v038 against itself; on E133's branch, whose gain waits to ship (ADR 0062).
release: none yet
sprt: not run
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---

## Why

E116 fitted the evaluation's weights jointly on the outcomes of v034's
games against itself; every point from 15% to 75% of the way gained in the
screenings and a quarter of the way shipped in v035, while the full fit
lost: the fit gives a direction. Three releases later the search has
changed (E121's charge for stuck units, E124 and E126's speed, E133's tie
pick). The owner chose (2026-12-03, "Second weight fit") to fit again on
v038 and screen steps along the new direction, building on E133's branch.

## The fit

v038 against itself, 2,400 pairs at CodinGame's speed (scale 0.256,
tolerance 6 ms, seed 13401), 4,800 games; the 59 decided by a timeout (25
and 34 of the two copies) left out. `ice-and-fire-review bank --all-plies`
on the other 4,741, then the plan bot's `terms` on all 221,610 positions,
then `research/codingame/2026-11-28-weight-fit/fit.py`. Two changes since
E116, both on this branch:

- `terms` flagged the threat to the HQ by comparing the bot's evaluation
  with the sum of the unweighted terms, which since v035's weights holds at
  weights of 100 only: almost no position was flagged. It now compares at
  weights of 100 (6,134 positions flagged, left out of the fit).
- `fit.py --base-weights` takes each term at v038's weight, so that a
  multiplier of 1 is v038, and `--with-fixed` adds the evaluation's
  unweighted part (E121's charge) to every position's score.

Positions from game turn 7, without the threat: 158,584 (127,102 to fit,
31,482 held out by game). Held-out log-loss: v038's weights 0.41842, the
fit 0.40836 (E116: 0.40315 to 0.38617). Without `--with-fixed` the fit is
close to the same weights but for the idle units (201 rather than 151).

| Term | v038 | Fit | 15% | 25% | 50% |
| --- | ---: | ---: | ---: | ---: | ---: |
| gold | 82 | 26 | 74 | 68 | 54 |
| income | 110 | 151 | 116 | 120 | 130 |
| cells | 124 | 172 | 131 | 136 | 148 |
| units | 86 | 54 | 81 | 78 | 70 |
| towers | 81 | −3 | 68 | 60 | 39 |
| pressure | 97 | 82 | 95 | 93 | 90 |
| standing threat | 123 | 249 | 142 | 154 | 186 |
| debt | 92 | 58 | 87 | 84 | 75 |
| shape | 96 | 119 | 99 | 102 | 108 |
| strong units | 107 | 140 | 112 | 115 | 124 |
| idle units | 126 | 151 | 130 | 132 | 138 |
| threatened cells | 121 | 179 | 130 | 136 | 150 |
| mines | 109 | 141 | 114 | 117 | 125 |
| wall | 88 | 26 | 79 | 72 | 57 |
| goal | 100 | 109 | 101 | 102 | 104 |
| Voronoi, flank | 100 | never nonzero | 100 | 100 | 100 |

Every term but the shape moves the way E116's fit moved it from 100 (the
shape: E116 84, here 119 of 96): the evaluation is still short of the fit
along the same direction.

## The variants

Each one constant from `control`, the branch's head with v038's weights
(its bundle has v038's code exactly): `p15`, `p25` and `p50`, `WEIGHTS` at
15%, 25% and 50% of the way.
