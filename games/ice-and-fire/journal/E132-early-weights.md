---
id: E132
date: 2026-11-30
pull_request: "none: the dropped entry lands from a branch of main (ADR 0062)"
parent: ice-and-fire-v037
hypothesis: In the losses decided at the first contact the search foresees the slide and finds no better plan even with 10 times the time, so the evaluation prefers the wrong positions in game turns 7 to 12; its weights fitted on the outcomes of positions of those turns alone, part of the way from today's, and used only in those turns, beat ice-and-fire-v037.
short: "The evaluation's weights fitted on the outcomes of positions of game turns 7 to 12 alone, part of the way from today's and used only in those turns, beat `ice-and-fire-v037`"
change: In `bots/plan/src/eval.rs`, `EARLY_WEIGHTS`, a weight in percent for each of the evaluation's terms, used instead of `WEIGHTS` when the evaluated position's game turn is within `EARLY_WEIGHTS_TURNS` (7 to 12); the variants set it 15%, 25% and 50% of the way from `WEIGHTS` to a fit on self-play positions of those turns. On E130's branch, whose symmetric opening waits to ship.
release: none
sprt: "not run: every variant lost to the control in the screening"
elo: none
pairs: none
full_time: none
screening: "the control (E130's symmetric opening) +12.7, the fit 15%, 25% and 50% of the way −4.5, −9.3 and −24.3 (3,200 pairs each)"
decision: dropped
cg_rank: none
---

## Why

The owner asked (2026-11-30) whether our opening approaches the first
contact as well as it could. Compared with 34 other openings on the same
maps, in a replay of v037's CodinGame games and in self-play, ours was the
best ([2026-11-30-opening-approach.md](../research/codingame/2026-11-30-opening-approach.md)).
A first proposal numbered E132, a term for units kept back in the opening's
objective, was dropped before any run, and the number passed to this
experiment. The owner chose (2026-11-30, "Drop E132; study first contact")
to look next at game turns 7 to 12, which the search plays.

That study (scratch work of the session, not committed; the figures are
its) took the 20 of v037's 52 lost ranking games decided at the first
contact (class A of [2026-11-30-lost-games.md](../research/codingame/2026-11-30-lost-games.md),
13 of them as blue), against the 113 won games whose first contact came by
game turn 9:

| | Class-A losses | Wins |
| --- | ---: | ---: |
| Cells lead, end of game turn 7 | +1.6 | +2.7 |
| Cells lead, game turn 9 (cuts so far: next to none) | +0.2 | +4.4 |
| Cells lead, game turn 12 | −15.4 | +11.2 |
| Score our search expected, game turns 7 to 9 | −27 | +33 |
| Our plies with a large surprise (−50 or worse) | 4.9% | 1.2% |
| Towers lead, game turn 10 | +1.0 | +0.3 |

The search foresaw most of the slide. A teacher (v037's search with 10
times the tries, caps and reply cuts, as in E117) played another plan in
about half the plies of both groups, for a mean gain of +12.8 in the
evaluation's units (median 0); 4 games had a gain of 53 to 243. In 11 of
the 20 losses neither the teacher nor the reply model changes anything
before the turning point: the evaluation sees the position is worse and has
no better plan. zasmu at its first contact, as blue, holds the cells of our
wins but more mines (1.6 against 0.9 at game turn 10) and more level-2 and
level-3 units (1.3 against 0.5 at game turn 12), and trains fewer level-1
units (0.3 against 0.8 a turn); our losses hold more towers.

E116 fitted the evaluation's weights on the outcomes of positions of every
turn from game turn 7, and gained at every point from 15% to 75% of the way
(the release took 25%). The owner chose (2026-11-30, "E132: refit weights
for turns 7–12") to fit them on the first contact's turns alone.

## The change

On the branch `claude/ice-and-fire-e132-early-weights` (from E130's head
`20648b20`):

- `41f151c9` (`control`): `EARLY_WEIGHTS` and `EARLY_WEIGHTS_TURNS`, with
  `EARLY_WEIGHTS` equal to `WEIGHTS`. `judge --tries 600` on 1,828
  positions from 40 self-play games answers byte for byte as before.
- `465abe22`: `fit.py --turns A-B` keeps the positions of those game turns.
- `11c56af8` (`p15`), `d4d23ae2` (`p25`), `e82adf04` (`p50`): the early
  weights 15%, 25% and 50% of the way to the fit, each weight
  `round(WEIGHTS × (1 + p × (f − 1)))` for the fitted multiplier `f`.

The fit: E130's head against itself, 3,000 pairs at CodinGame's speed,
seed 132 (Elo −1.4; 51 and 35 timeouts). Every ply banked (287,563
positions), the terms printed by the analysis mode `terms`, and `fit.py`
run on game turns 7 to 12 (71,807 positions) and, to compare, on every turn
from 7 (215,488):

| Positions | Held-out log-loss, today's weights | Fitted |
| --- | ---: | ---: |
| Game turns 7 to 12 | 0.59943 | 0.57943 |
| Game turn 7 and later | 0.40600 | 0.39103 |

The fitted multipliers, in percent of today's weights (clamped to 25 to
300, as `fit.py` does), and the variants' early weights:

| Term | Today's | Fit, turns 7 to 12 | Fit, turn 7 and later | p15 | p25 | p50 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| gold | 82 | 114 | 25 | 84 | 85 | 88 |
| income | 110 | 171 | 124 | 122 | 130 | 149 |
| cells | 124 | 224 | 223 | 147 | 162 | 201 |
| units | 86 | 121 | 25 | 89 | 91 | 95 |
| towers | 81 | 77 | 25 | 78 | 76 | 72 |
| pressure | 97 | 80 | 90 | 94 | 92 | 87 |
| standing threat | 123 | 132 | 300 | 129 | 133 | 143 |
| debt | 92 | 100 (not fitted) | 50 | 92 | 92 | 92 |
| shape | 96 | 25 | 77 | 85 | 78 | 60 |
| strong units | 107 | 140 | 131 | 113 | 118 | 128 |
| idle units | 126 | 300 | 192 | 164 | 189 | 252 |
| threatened cells | 121 | 77 | 166 | 117 | 114 | 107 |
| mines | 109 | 162 | 174 | 119 | 126 | 143 |
| wall | 88 | 120 | 49 | 91 | 92 | 97 |
| goal | 100 | 29 | 129 | 89 | 82 | 65 |
| Voronoi, flank | 100 | 100 | 100 | 100 | 100 | 100 |

In the first contact's turns the fit values land, income, mines and idle
units more, and towers, the shape and the goal less. Strong units are
valued more there as in every turn.

## Screening

Against `ice-and-fire-v037`, 3,200 pairs a variant, 4 shards, at
CodinGame's speed ([run 46443223738](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46443223738)):

| Experiment | Variant | Elo over ice-and-fire-v037 [95%] |
| --- | --- | --- |
| E132 | control | +12.7 [+4.4, +21.0] |
| E132 | p15 | −4.5 [−12.9, +4.0] |
| E132 | p25 | −9.3 [−17.6, −1.1] |
| E132 | p50 | −24.3 [−32.6, −15.9] |

Faults: 1, 3, 0 and 3 timeouts of `control`, `p15`, `p25` and `p50`, 0 to
2 of v037 per variant; no crash or invalid answer.

The control is E130's symmetric opening; its screenings against v037 so far
read +3.7, +6.6, +16.1 (E131's control) and +12.7. Every refit lost to it,
by 17, 22 and 37 Elo, the more the further from today's weights.

## What was learned

A fit on the first contact's turns predicts their outcomes better (held-out
log-loss 0.599 to 0.579) but plays worse at every step towards it. E116's
fit on every turn from game turn 7 gained from 15% to 75% of the way, so
the loss belongs to these turns: the positions of game turns 7 to 12 tell
the winner mostly through what both sides already hold (land, income,
mines), which the search cannot change within a turn, while the terms the
fit lowers (the goal, the shape, towers) steer what it does next. A better
predictor of the outcome is not a better guide for the moves.

The owner chose (2026-11-30, "Drop E132; study collapses") to drop E132.
The symmetric opening keeps waiting for the next gain. The variants stay on
`claude/ice-and-fire-e132-early-weights` (archived when this entry lands,
ADR 0065), with `fit.py --turns`.
