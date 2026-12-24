---
id: E183
date: 2026-12-19
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: A small network added to the evaluation, fitted so that the search's scores rank the deep teacher's candidate plans as the teacher does, corrects what the hand-made terms miss and beats `ice-and-fire-v044`.
short: "A small network added to the evaluation, fitted so that the search's scores rank the deep teacher's candidate plans as the teacher does, corrects what the hand-made terms miss and beats `ice-and-fire-v044`"
change: None in the bot: an offline fit on E155's candidate rows decided against building it.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "offline, the best network ranks 0.623 of held-out candidate pairs as the teacher against 0.605 without it, and the teacher's plan first no more often (0.351 against 0.350)"
decision: dropped
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) for work at several levels on game turns 5 to 15, with this as
the third direction (D3). E155 fitted the evaluation's weights to the deep teacher's
values and its candidate rankings and lost; one reading was that a weighted sum of the terms
cannot express what the teacher sees, and that a small non-linear correction of the same
terms could. Before writing any bot code, an offline fit asks whether such a correction ranks
the teacher's candidates better than the evaluation does.

## Offline fit

- Data: E155's candidate rows (branch `claude/ice-and-fire-e155-teacher-fit`): for each
  middle-game position of v042's self-play, today's candidate plans with today's score, the
  teacher's value and the terms of each plan's worst leaf. Positions of game turns 7 to 15
  with at least two candidates, one teacher's choice and teacher values that differ: 12,977
  positions to fit, 3,255 held out, split by game.
- Features: 13 of the terms (all but standing, debt, Voronoi and flank: of the 131,163
  candidate rows of these game turns, standing is not 0 in 5.1%, debt in 0.12%, Voronoi and
  flank never), the fixed part and the game turn, standardised.
- Target: every pair of candidates of a position whose teacher values differ (149,153
  pairs to fit), as a logistic loss on today's score plus the correction, each position
  weighing the same.
- Models: no correction; networks of 8, 16 and 32 tanh units, with and without a small
  penalty on the weights.

| Model | Held-out pairs ranked as the teacher | Held-out positions where the teacher's plan ranks first |
|---|---|---|
| no correction | 0.605 | 0.350 |
| 8 units | 0.617 to 0.618 | 0.349 to 0.350 |
| 16 units | 0.615 to 0.623 | 0.347 to 0.351 |
| 32 units | 0.619 | 0.343 |

The best network ranks 1.8 points more pairs as the teacher does and the teacher's plan first
no more often. The networks fit their own data only slightly better (0.628 to 0.651 of
pairs), so the terms do not hold what the teacher knows, whatever function of them is used:
the teacher's knowledge is in its next turn, not in the leaf's terms. Not built.
