---
id: E134
date: 2026-12-03
pull_request: "none: the dropped entry lands from a branch of main (ADR 0062)"
parent: ice-and-fire-v038
hypothesis: E116's fit gained a quarter of the way from v034's weights; fitted again on the outcomes of v038's games against itself, the evaluation's weights still point the same way (land, income and the standing threat up; gold, units, towers and the wall down), and part of the way from v038's weights beats ice-and-fire-v037 by more than E133 alone.
short: "The evaluation's weights fitted again on the outcomes of v038's games against itself, part of the way from v038's, beat `ice-and-fire-v037` by more than E133 alone"
change: On E133's branch (`claude/ice-and-fire-e133-tie-pick`, candidate ice-and-fire-v038, waiting under ADR 0062), the 17 weights of `WEIGHTS` (`bots/plan/src/eval.rs`) moved 15%, 25% or 50% of the way from v038's to a joint logistic fit on 158,584 positions of 4,741 games of v038 against itself.
release: none
sprt: "not run: every variant level with or below v038 in the screening"
elo: none
pairs: none
full_time: none
screening: "level or below in screening against v038 (15% −1.4, 25% −4.3, 50% −17.4; control −0.9; 3,200 pairs each)"
decision: dropped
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
E116, both on E134's branch and in the pull request that lands this entry:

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
15%, 25% and 50% of the way. On the branch `claude/ice-and-fire-e134-weight-fit-2`:
`control` `49e2ca6`, `p15` `707ed3e`, `p25` `aad8f31`, `p50` `288e39b`.
Locally, 200 pairs each against v038 (±30 Elo): `p15` +5.2, `p25` 0.0,
`p50` −29.6, no crash and a timeout each.

## Screening

The owner chose (2026-12-03, "Screen against v038") to screen against
E133's release, so that each variant reads its own gain: 3,200 pairs a
variant, 4 shards, at CodinGame's speed, on the run's own maps (ADR 0066)
([run 47086870473](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47086870473)):

| Experiment | Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- | --- |
| E134 | control | −0.9 [−6.2, +4.5] |
| E134 | p15 | −1.4 [−9.1, +6.3] |
| E134 | p25 | −4.3 [−12.1, +3.4] |
| E134 | p50 | −17.4 [−25.3, −9.5] |

Faults: 2, 2, 0 and 1 timeouts of `control`, `p15`, `p25` and `p50`, 1 to
7 of v038 per variant; no crash or invalid answer.

## What was learned

- The fit still predicts the outcomes better than v038's weights (held-out
  log-loss 0.4084 against v038's 0.4184), along nearly the same direction as
  E116's, but moving along it no longer wins: 15% and 25% are level, 50%
  loses. E116's step took the gain there was; a better predictor of
  self-play outcomes is not a stronger evaluation for the search.
- `terms` flagged the threat to the HQ wrongly at weights other than 100
  (fixed with this entry). E116's fit was made at weights of 100, so it
  was not affected; E132's fit, at v037's weights, likely counted
  positions with the threat among the others.
- The owner chose (2026-12-03, "Drop E134, land the fixes") to drop E134.
  The entry lands from a branch of main with the `terms` fix and
  `fit.py`'s `--base-weights` and `--with-fixed` (ADR 0062); E133 keeps
  waiting.
